//! The realistic F-117's optical tracker. Generic targeting pods keep their own state.

use crate::avionics::{Format, POD_RANGE, pod_dir, pod_terrain, unit_near, vehicle_at};
use crate::avionics::{LockRequest, PodDesignate, PodTrack};
use crate::avionics::{Snap, Terrain, ground_distance, ground_hit, slew_gain};
use crate::flight::{Aircraft, Player};
use crate::hud::{HudMode, HudState};
use crate::input::{Action, ActionEvent, FlightControls};
use crate::mfd::ContactRef;
use crate::mfd::MfdState;
use crate::world::WorldPos;
use bevy::{math::DVec3, prelude::*};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Mode {
    /// At the locked target (else ahead and down, or the camera key's direction).
    Slaved,
    /// IRADS search: a unit direction in aircraft axes, without a ground or target track.
    Search(Vec3),
    /// Ground-stabilized area (Bevy world position).
    Area(DVec3),
    /// Holding a ground point (Bevy world position).
    Point(DVec3),
    /// Snowplow: fixed along the selected aperture's boresight, without a ground track.
    #[default]
    Snowplow,
    /// IRADS preset: straight along the aircraft's nose, following pitch.
    Horizon,
}

#[derive(Debug, Clone, Default)]
pub struct IradsState {
    pub mode: Mode,
    pub(super) pages: super::pages::State,
    /// Selected physical aperture.
    pub sensor: crate::f117::aperture::Sensor,
    pub sensor_status: crate::f117::aperture::Status,
    /// Stabilization selected for manual slewing, independent of the SP/HRZ preset.
    pub sensor_slew: crate::f117::aperture::SlewMode,
    pub(super) sensor_slew_changed: bool,
    /// Last visible aim point, retained if the airframe masks a moving target.
    pub sensor_memory: Option<DVec3>,
    /// Tracking was interrupted: a fixed remembered point, until slewed or reacquired.
    pub sensor_hold: bool,
    /// The designation actually covered during the last optical update. A new simulation
    /// lock must first be covered by DLIR before it can inherit illumination or collection.
    pub(super) sensor_target: stealth_sim::LaserDesignation,
    /// Dedicated IRADS LOCK bezel request, consumed by the optical update.
    pub(super) sensor_lock: bool,
    /// Seconds the current slew has been held.
    held: f32,
    /// The ground point on the pod's line of sight (Bevy world position), when it is up.
    pub los_ground: Option<DVec3>,
    /// Constrained optical direction in world coordinates.
    pub los: Option<Vec3>,
    /// SP pressed: the simulation is to drop its locks.
    pub(super) clear: bool,
    /// CZ pressed: the pod is to hold the current steerpoint (resolved during the optical update).
    pub(super) cz: bool,
    /// The gun or vehicle (`Sim::units` index) the point track follows.
    pub track: Option<usize>,
    pub(super) before_ils: Option<crate::avionics::Format>,
    pub lasing: bool,
    pub sigint: Option<(stealth_sim::sigint::Cue, Option<f32>)>,
}

impl IradsState {
    /// Both terrain intersection and the rendered camera use this optical centre.
    pub fn origin(&self) -> Vec3 {
        let [x, south, z] = self.sensor.mount();
        crate::aircraft::f117_point(x, south, z)
    }

    /// Recheck the controls in case they changed since the optical step.
    pub(crate) fn lgb_laser(&self) -> Option<stealth_sim::LaserDesignation> {
        Some(self.irads_target(self.sensor_target, self.los_ground))
    }

    /// SIGINT uses the optical track even with the laser off and no weapon in flight.
    pub(crate) fn sigint_track(&self) -> Option<stealth_sim::sigint::Track> {
        use stealth_sim::sigint::Track;
        Some({
            let sensor = self.sensor;
            if sensor != crate::f117::aperture::Sensor::Dlir {
                Track::None
            } else if self.sensor_status != crate::f117::aperture::Status::Clear {
                Track::Masked
            } else if self.sensor_hold {
                Track::Memory
            } else {
                match self.irads_target(self.sensor_target, self.los_ground) {
                    stealth_sim::LaserDesignation::Object(o) => Track::Object(o as u16),
                    _ => Track::None,
                }
            }
        })
    }

    fn irads_target(
        &self,
        designation: stealth_sim::LaserDesignation,
        at: Option<DVec3>,
    ) -> stealth_sim::LaserDesignation {
        use stealth_sim::LaserDesignation;
        if self.sensor != crate::f117::aperture::Sensor::Dlir
            || self.sensor_status != crate::f117::aperture::Status::Clear
            || self.sensor_hold
            || at.is_none()
        {
            return LaserDesignation::Off;
        }
        match self.mode {
            Mode::Slaved => designation,
            Mode::Point(_) if self.track.is_some() => match designation {
                LaserDesignation::Unit(k) if self.track == Some(k as usize) => designation,
                _ => LaserDesignation::Off,
            },
            _ => LaserDesignation::Off,
        }
    }
}

impl Mode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Mode::Slaved => "SLV",
            Mode::Search(_) => "SRCH",
            Mode::Area(_) => "AREA",
            Mode::Point(_) => "PNT",
            Mode::Snowplow => "SP",
            Mode::Horizon => "HRZ",
        }
    }
}

pub(super) fn irads_preset(tgp: &mut IradsState, preset: crate::f117::aperture::Preset) {
    use crate::f117::aperture::{Preset, Sensor};
    if preset == Preset::Horizon && tgp.sensor != Sensor::Flir {
        return;
    }
    *tgp = IradsState {
        sensor: tgp.sensor,
        sensor_slew: tgp.sensor_slew,
        before_ils: tgp.before_ils,
        pages: tgp.pages,
        mode: match preset {
            Preset::Snowplow => Mode::Snowplow,
            Preset::Horizon => Mode::Horizon,
        },
        clear: preset == Preset::Snowplow,
        ..default()
    };
}

pub(super) fn irads_sensor(tgp: &mut IradsState, sensor: crate::f117::aperture::Sensor) {
    tgp.sensor = sensor;
    // HRZ belongs only to FLIR. Use the downward preset on this handoff, rather than
    // leaving DLIR stuck against its forward stop. Other modes keep their existing aim.
    if sensor == crate::f117::aperture::Sensor::Dlir && tgp.mode == Mode::Horizon {
        tgp.mode = Mode::Snowplow;
    }
}

pub(super) fn irads_free(
    tgp: &mut IradsState,
    orientation: Quat,
    origin: DVec3,
    dir: Vec3,
    ground: &Terrain,
) -> Option<DVec3> {
    let sensor = tgp.sensor;
    let (body, _) = sensor.point((orientation.inverse() * dir).to_array());
    let body = Vec3::from_array(body);
    let at = ground_hit(origin, orientation * body, ground);
    tgp.mode = match (tgp.sensor_slew, at) {
        (crate::f117::aperture::SlewMode::Area, Some(p)) => Mode::Area(p),
        _ => Mode::Search(body),
    };
    tgp.track = None;
    tgp.sensor_memory = None;
    tgp.sensor_hold = false;
    at
}

pub(super) fn irads_drop(
    tgp: &mut IradsState,
    orientation: Quat,
    origin: DVec3,
    looking: Option<Vec3>,
    ground: &Terrain,
) {
    if matches!(tgp.mode, Mode::Snowplow | Mode::Horizon) {
        return;
    }
    let dir = tgp
        .los
        .or_else(|| direction(tgp, orientation, origin))
        .or(looking)
        .unwrap_or(orientation * Vec3::NEG_Z);
    irads_free(tgp, orientation, origin, dir, ground);
}

pub(super) fn irads_lock(
    tgp: &mut IradsState,
    at: Option<DVec3>,
    target: Option<Snap>,
) -> Option<Snap> {
    if tgp.mode == Mode::Slaved || tgp.track.is_some() {
        return None;
    }
    let at = at.filter(|_| tgp.sensor_status == crate::f117::aperture::Status::Clear)?;
    let target = target?;
    tgp.track = None;
    tgp.mode = match target {
        Snap::Object(_) | Snap::Tile(..) => Mode::Slaved,
        Snap::Gun(k, p) => {
            tgp.track = Some(k);
            Mode::Point(p)
        }
    };
    tgp.sensor_hold = false;
    tgp.sensor_memory = Some(at);
    Some(target)
}

pub(super) fn irads_track(
    tgp: &mut IradsState,
    orientation: Quat,
    desired: Vec3,
    at: Option<DVec3>,
) -> Option<DVec3> {
    let sensor = tgp.sensor;
    let (body, status) = sensor.point((orientation.inverse() * desired).to_array());
    tgp.sensor_status = status;
    tgp.los = Some(orientation * Vec3::from_array(body));
    if status == crate::f117::aperture::Status::Clear {
        tgp.sensor_memory = at;
        return at;
    }
    if tgp.mode == Mode::Slaved || tgp.track.is_some() {
        if let Some(p) = tgp.sensor_memory.or(at) {
            tgp.mode = Mode::Point(p);
            tgp.sensor_hold = true;
        }
        tgp.track = None;
    }
    None
}

/// Slew in picture axes and hold ground or gimbal angles according to the selected mode.
#[allow(clippy::too_many_arguments)]
pub fn step(
    tgp: &mut IradsState,
    slew: Vec2,
    dt: f32,
    zoom: u8,
    orientation: Quat,
    origin: DVec3,
    looking: Option<Vec3>,
    ground: &Terrain,
) -> Option<DVec3> {
    let sensor = tgp.sensor;
    let mode_changed = std::mem::take(&mut tgp.sensor_slew_changed);
    if (mode_changed && matches!(tgp.mode, Mode::Search(_) | Mode::Area(_)))
        || (tgp.sensor_slew == super::aperture::SlewMode::Area
            && matches!(tgp.mode, Mode::Search(_)))
    {
        // Changing stabilization preserves the current sight line. AREA looking at sky
        // temporarily holds gimbal angles, then captures the ground when it enters view.
        let dir = direction(tgp, orientation, origin)
            .or(looking)
            .unwrap_or(orientation * Vec3::from_array(sensor.boresight()));
        irads_free(tgp, orientation, origin, dir, ground);
    }
    if slew.length() > 0.05 {
        // Slew in picture axes, then hold either the ground point (AREA) or gimbal angles
        // (SRCH). Neither mode automatically acquires an object.
        let dir = direction(tgp, orientation, origin)
            .or(looking)
            .unwrap_or(orientation * Vec3::from_array(sensor.boresight()));
        let (body, _) = sensor.point((orientation.inverse() * dir).to_array());
        let dir = orientation * Vec3::from_array(body);
        let camera = super::camera::rotation(sensor, orientation, dir);
        let right = camera * Vec3::X;
        let up = camera * Vec3::Y;
        let slew = slew_gain(slew, ground_distance(origin, dir, ground), tgp.held);
        tgp.held += dt;
        let rate = 0.5 / crate::mfd::cam_magnification(zoom) * dt;
        let moved = Quat::from_axis_angle(up, -slew.x * rate)
            * Quat::from_axis_angle(right, slew.y * rate)
            * dir;
        return irads_free(tgp, orientation, origin, moved, ground);
    }
    let area_ground = |p: DVec3| {
        if p.y == ground.at(p.x, p.z) {
            Some(p).filter(|p| (p - origin).length() <= POD_RANGE)
        } else {
            ground_hit(origin, (p - origin).as_vec3(), ground)
        }
    };
    tgp.held = 0.0;
    let search = orientation * Vec3::from_array(sensor.boresight());
    match tgp.mode {
        Mode::Search(body) => ground_hit(origin, orientation * body, ground),
        Mode::Point(p) => Some(p),
        Mode::Area(p) => area_ground(p),
        Mode::Snowplow => ground_hit(origin, search, ground),
        Mode::Horizon => ground_hit(origin, orientation * Vec3::NEG_Z, ground),
        Mode::Slaved => looking.and_then(|d| ground_hit(origin, d, ground)),
    }
}

pub fn direction(tgp: &IradsState, orientation: Quat, origin: DVec3) -> Option<Vec3> {
    match tgp.mode {
        Mode::Slaved => None,
        Mode::Search(body) => Some(orientation * body),
        Mode::Horizon => Some(orientation * Vec3::NEG_Z),
        Mode::Snowplow => Some(orientation * Vec3::from_array(tgp.sensor.boresight())),
        Mode::Area(p) | Mode::Point(p) => (p - origin).as_vec3().try_normalize(),
    }
}

/// Run after bezel input and combat so only this aircraft owns IRADS state transitions.
#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    time: Res<Time>,
    controls: Res<FlightControls>,
    mut actions: MessageReader<ActionEvent>,
    mut state: ResMut<MfdState>,
    info: Res<crate::mfd::TrackCam>,
    mut hud: ResMut<HudState>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut combat: Option<ResMut<crate::combat::Combat>>,
    mut designate: MessageWriter<PodDesignate>,
    mut track: MessageWriter<PodTrack>,
    mut locks: MessageWriter<LockRequest>,
    waypoints: Res<crate::hud::Waypoints>,
    theater: Option<Res<crate::world::Theater>>,
) {
    let (mut lock, mut clear) = (false, false);
    for ActionEvent(a) in actions.read() {
        lock |= *a == Action::LockCursor;
        clear |= *a == Action::ClearTarget;
    }
    if state.av.f117.is_none() {
        return;
    }
    let Ok((a, pos)) = aircraft.single() else { return };
    let shown = state.camera_shown();
    let steerpoint = std::mem::take(&mut state.av.f117.as_mut().unwrap().cz)
        .then(|| waypoints.target())
        .flatten();
    if steerpoint.is_some() && shown {
        state.av.soi = Some(Format::Tgp);
    }
    let soi = state.av.soi_format() == Some(Format::Tgp);
    let zoom = state.cam_zoom.unwrap_or(info.zoom.saturating_sub(1));
    let slew = if soi && shown && !crate::mfd::editing_waypoints(&state, &waypoints) {
        controls.slew
    } else {
        Vec2::ZERO
    };
    let cam_dir = state.cam_dir;
    let Some(tgp) = &mut state.av.f117 else { return };
    lock |= std::mem::take(&mut tgp.sensor_lock);
    let origin = pos.0 + (a.orientation * tgp.origin()).as_dvec3();
    if std::mem::take(&mut tgp.clear)
        && let Some(combat) = &mut combat
    {
        combat.clear_target();
    }
    let sensor_target = slaved_point(combat.as_deref(), theater.as_deref());
    let az = match cam_dir {
        crate::mfd::CamDir::Ahead => 0.0,
        crate::mfd::CamDir::Right => std::f32::consts::FRAC_PI_2,
        crate::mfd::CamDir::Rear => std::f32::consts::PI,
        crate::mfd::CamDir::Left => -std::f32::consts::FRAC_PI_2,
    };
    let search = a.orientation * pod_dir(az, tgp.sensor.boresight()[1].asin());
    let looking = Some(
        sensor_target
            .map_or(search, |p| (p - origin).as_vec3().normalize_or(a.orientation * Vec3::NEG_Z)),
    );
    let ground = pod_terrain(a, pos.0, theater.as_deref());
    let cz = steerpoint.is_some();
    if let Some(wp) = steerpoint {
        let p = crate::world::wu_to_bevy(wp.east, wp.north, a.ground_altitude as f64);
        tgp.mode = Mode::Area(ground.on(p));
    }
    if clear {
        irads_drop(tgp, a.orientation, origin, looking, &ground);
        lock = false;
    }
    if cz || clear || slew.length() > 0.05 {
        tgp.sensor_hold = false;
        tgp.sensor_memory = None;
        if cz {
            tgp.track = None;
        }
    }
    if let Some(k) = tgp.track {
        let at = combat.as_deref().and_then(|c| vehicle_at(c, k, &ground));
        match (tgp.mode, at) {
            (Mode::Point(_), Some(at)) if slew == Vec2::ZERO => tgp.mode = Mode::Point(at),
            _ => tgp.track = None,
        }
    }
    let mut los = step(tgp, slew, time.delta_secs(), zoom, a.orientation, origin, looking, &ground);
    if tgp.mode == Mode::Slaved {
        los = sensor_target.or(los);
    }
    let desired =
        direction(tgp, a.orientation, origin).or(looking).unwrap_or(a.orientation * Vec3::NEG_Z);
    los = irads_track(tgp, a.orientation, desired, los);
    let designation = combat
        .as_deref()
        .map_or(stealth_sim::LaserDesignation::Off, |c| c.sim.ground_designation());
    tgp.sensor_target = tgp.irads_target(designation, los);
    if lock && soi {
        let target =
            los.and_then(|p| combat.as_deref().and_then(|c| unit_near(c, origin, p, &ground)));
        if let Some(pick) = irads_lock(tgp, los, target) {
            hud.mode = HudMode::Gnd;
            match pick {
                Snap::Object(i) => {
                    locks.write(LockRequest(ContactRef::Object(i)));
                }
                Snap::Tile(x, y) => {
                    designate.write(PodDesignate(x, y, false));
                }
                Snap::Gun(k, _) => {
                    track.write(PodTrack(k));
                }
            }
        }
    }
    tgp.los_ground = los.filter(|_| shown);
    tgp.lasing = combat.as_deref().is_some_and(|c| c.sim.lgb_lasing(tgp.lgb_laser()));
    tgp.sigint = combat.as_deref().and_then(|c| c.sim.sigint_display());
}

fn slaved_point(
    combat: Option<&crate::combat::Combat>,
    theater: Option<&crate::world::Theater>,
) -> Option<DVec3> {
    // As the tracking camera: the ground lock, else the aircraft or pilot locked.
    combat.and_then(|c| {
        let (sim, t) = (&c.sim, c.sim.targeting());
        let at = if let Some(o) = t.ground.and_then(|g| sim.objects().get(g)) {
            let (e, n) = crate::combat::map_wu(o.x, o.y);
            // On the rolling hills there.
            let p = crate::world::wu_to_bevy(e + 16.0, n - 16.0, 0.0);
            theater.map_or(p, |t| crate::sim_render::on_ground(&t.hills, p))
        } else if let Some((i, u)) = t.air.and_then(|i| sim.flights().get(i).map(|u| (i, *u))) {
            let (e, n, z) = crate::combat::unit_position(c.prev_flights.get(i), &u, c.alpha);
            crate::world::wu_to_bevy(e, n, z)
        } else {
            let ((e, n, z), _, _) = t.pilot.and_then(|k| crate::combat::remote_motion(c, k))?;
            crate::world::wu_to_bevy(e, n, z)
        };
        Some(at)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avionics::{apply, osb};
    use crate::mfd::{MapRaster, MfdCmd, MfdSide, OsbFn};
    fn f117_displays() -> MfdState {
        let mut s = MfdState { modern: true, ..default() };
        s.av.set_mfds(3);
        s.av.set_rcs(true);
        s.av.aircraft = crate::aircraft::AircraftKind::F117;
        crate::f117::configure(&mut s.av, true);
        s
    }

    #[test]
    fn irads_presets_keep_stabilization_and_hrz_follows_pitch() {
        use crate::f117::aperture::{Preset, Sensor, SlewMode};
        let mut s = f117_displays();
        let mut raster = MapRaster::default();
        s.cam_zoom = Some(3);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor_slew, SlewMode::Area);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Snowplow);
        assert_eq!(osb(MfdSide::Right, 3, &s).unwrap().0, "AREA");
        // Clockwise OSBs 20 and 19 are the top two left-edge buttons: HRZ and SP.
        assert!(matches!(crate::mfd::osb_edge(10), (crate::mfd::OsbEdge::Left, 0)));
        assert!(matches!(crate::mfd::osb_edge(11), (crate::mfd::OsbEdge::Left, 1)));
        let ("HRZ", OsbFn::Cmd(hrz), false) = osb(MfdSide::Right, 10, &s).unwrap() else {
            panic!()
        };
        let ("SP", OsbFn::Cmd(sp), true) = osb(MfdSide::Right, 11, &s).unwrap() else { panic!() };
        assert_eq!(hrz, MfdCmd::F117(crate::f117::Command::Preset(Preset::Horizon)));
        assert_eq!(sp, MfdCmd::F117(crate::f117::Command::Preset(Preset::Snowplow)));
        s.av.f117.as_mut().unwrap().sensor = Sensor::Dlir;
        s.av.f117.as_mut().unwrap().sensor_hold = true;
        s.av.f117.as_mut().unwrap().track = Some(7);
        assert!(osb(MfdSide::Right, 10, &s).is_none());
        apply(&mut s, &mut raster, hrz);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Dlir, "HRZ must not switch sensors");
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Snowplow);
        assert!(
            s.av.f117.as_ref().unwrap().sensor_hold && s.av.f117.as_mut().unwrap().track == Some(7)
        );
        apply(&mut s, &mut raster, MfdCmd::F117(crate::f117::Command::Sensor(Sensor::Flir)));
        apply(&mut s, &mut raster, hrz);
        apply(&mut s, &mut raster, hrz); // Repeated presses select HRZ, never cycle away.
        assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Flir);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Horizon);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor_slew, SlewMode::Area);
        assert_eq!(osb(MfdSide::Right, 10, &s).unwrap().0, "HRZ");
        assert_eq!(s.cam_zoom, Some(3));
        assert!(
            !s.av.f117.as_ref().unwrap().sensor_hold && s.av.f117.as_ref().unwrap().track.is_none()
        );
        let eye = DVec3::Y * 1000.0;
        let pose = Quat::from_euler(EulerRot::YXZ, 0.6, -0.15, 0.3);
        let dir = direction(s.av.f117.as_ref().unwrap(), pose, eye).unwrap();
        assert!((dir - pose * Vec3::NEG_Z).length() < 1e-6);
        assert!(dir.y < -0.1, "HRZ follows nose pitch");
        // Even with ground visible and AREA selected, a preset stays aircraft-relative.
        assert!(
            step(
                s.av.f117.as_mut().unwrap(),
                Vec2::ZERO,
                10.0,
                3,
                pose,
                eye,
                None,
                &Terrain::flat(0.0)
            )
            .is_some()
        );
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Horizon);
        let (_, OsbFn::Cmd(toggle), _) = osb(MfdSide::Right, 3, &s).unwrap() else { panic!() };
        apply(&mut s, &mut raster, toggle);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor_slew, SlewMode::Search);
        step(
            s.av.f117.as_mut().unwrap(),
            Vec2::ZERO,
            10.0,
            3,
            pose,
            eye,
            None,
            &Terrain::flat(0.0),
        );
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Horizon);
        apply(&mut s, &mut raster, sp);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Snowplow);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor_slew, SlewMode::Search);
        apply(&mut s, &mut raster, toggle);
        step(
            s.av.f117.as_mut().unwrap(),
            Vec2::ZERO,
            10.0,
            3,
            pose,
            eye,
            None,
            &Terrain::flat(0.0),
        );
        assert_eq!(s.av.f117.as_ref().unwrap().sensor_slew, SlewMode::Area);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Snowplow);
    }

    #[test]
    fn irads_slewing_leaves_either_preset_in_the_selected_mode() {
        use crate::f117::aperture::{Preset, Sensor, SlewMode};
        let ground = Terrain::flat(0.0);
        let eye = DVec3::Y * 1000.0;
        let pose = Quat::from_rotation_x(-0.12);
        for preset in [Preset::Snowplow, Preset::Horizon] {
            for sensor_slew in [SlewMode::Area, SlewMode::Search] {
                let mut tgp = IradsState { sensor: Sensor::Flir, sensor_slew, ..default() };
                irads_preset(&mut tgp, preset);
                let at = step(&mut tgp, Vec2::X, 0.1, 0, pose, eye, None, &ground).unwrap();
                assert_eq!(tgp.mode.label(), sensor_slew.label());
                assert!(tgp.track.is_none());
                let moved = step(
                    &mut tgp,
                    Vec2::ZERO,
                    10.0,
                    0,
                    Quat::from_rotation_y(0.2) * pose,
                    eye + DVec3::X * 100.0,
                    None,
                    &ground,
                )
                .unwrap();
                match sensor_slew {
                    SlewMode::Area => {
                        assert_eq!(moved, at);
                        assert_eq!(tgp.mode, Mode::Area(at));
                    }
                    SlewMode::Search => assert!((moved - at).length() > 100.0),
                }
                assert!(tgp.track.is_none(), "letting go must not automatically acquire a target");
            }
        }
    }

    #[test]
    fn irads_stabilization_toggle_preserves_the_current_sight_line() {
        use crate::f117::aperture::SlewMode;
        let mut s = f117_displays();
        let mut raster = MapRaster::default();
        let eye = DVec3::Y * 1000.0;
        let ground = Terrain::flat(0.0);
        let at = DVec3::new(0.0, 0.0, -6000.0);
        s.av.f117.as_mut().unwrap().mode = Mode::Area(at);
        let before = direction(s.av.f117.as_ref().unwrap(), Quat::IDENTITY, eye).unwrap();
        apply(&mut s, &mut raster, MfdCmd::F117(crate::f117::Command::SlewMode));
        let after = step(
            s.av.f117.as_mut().unwrap(),
            Vec2::ZERO,
            1.0,
            0,
            Quat::IDENTITY,
            eye,
            None,
            &ground,
        )
        .unwrap();
        assert!(matches!(s.av.f117.as_ref().unwrap().mode, Mode::Search(_)));
        assert!((after - at).length() < 0.01);
        assert!(
            (direction(s.av.f117.as_ref().unwrap(), Quat::IDENTITY, eye).unwrap() - before)
                .length()
                < 1e-6
        );
        apply(&mut s, &mut raster, MfdCmd::F117(crate::f117::Command::SlewMode));
        let held = step(
            s.av.f117.as_mut().unwrap(),
            Vec2::ZERO,
            1.0,
            0,
            Quat::IDENTITY,
            eye,
            None,
            &ground,
        )
        .unwrap();
        assert_eq!(s.av.f117.as_ref().unwrap().sensor_slew, SlewMode::Area);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Area(held));
        assert!((held - at).length() < 0.01);
        // A coincident area cue has no direction; changing mode safely uses boresight.
        s.av.f117.as_mut().unwrap().mode = Mode::Area(eye);
        apply(&mut s, &mut raster, MfdCmd::F117(crate::f117::Command::SlewMode));
        step(s.av.f117.as_mut().unwrap(), Vec2::ZERO, 1.0, 0, Quat::IDENTITY, eye, None, &ground);
        let Mode::Search(body) = s.av.f117.as_ref().unwrap().mode else { panic!() };
        assert!(body.is_finite() && (body.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn irads_designate_never_drops_an_existing_track_and_drop_uses_selected_mode() {
        use crate::f117::aperture::{Sensor, SlewMode};
        let eye = DVec3::Y * 1000.0;
        let at = DVec3::new(0.0, 0.0, -6000.0);
        let dir = (at - eye).as_vec3().normalize();
        let ground = Terrain::flat(0.0);
        for sensor_slew in [SlewMode::Area, SlewMode::Search] {
            for target in [Snap::Object(3), Snap::Tile(120, 450), Snap::Gun(7, at)] {
                let mut tgp = IradsState { sensor: Sensor::Flir, sensor_slew, ..default() };
                irads_free(&mut tgp, Quat::IDENTITY, eye, dir, &ground);
                tgp.los = Some(dir);
                let free = tgp.mode;
                assert_eq!(irads_lock(&mut tgp, Some(at), None), None);
                assert_eq!(tgp.mode, free, "empty ground must not change mode");
                assert_eq!(irads_lock(&mut tgp, Some(at), Some(target)), Some(target));
                let tracking = (tgp.mode, tgp.track);
                assert!(matches!(tgp.mode, Mode::Slaved | Mode::Point(_)));
                // Repeated designation neither drops the target nor jumps to a neighbour.
                assert_eq!(irads_lock(&mut tgp, Some(at), Some(Snap::Object(9))), None);
                assert_eq!(irads_lock(&mut tgp, Some(at), None), None);
                assert_eq!((tgp.mode, tgp.track), tracking);
                irads_drop(&mut tgp, Quat::IDENTITY, eye, None, &ground);
                assert_eq!(tgp.mode.label(), sensor_slew.label());
                assert!(tgp.track.is_none() && !tgp.sensor_hold);
                let held = step(&mut tgp, Vec2::ZERO, 10.0, 0, Quat::IDENTITY, eye, None, &ground)
                    .unwrap();
                assert!((held - at).length() < 0.01, "drop must not jump to the steerpoint");
            }
        }
    }

    #[test]
    fn irads_designate_requires_visible_ground() {
        use crate::f117::aperture::{Sensor, Status};
        let at = DVec3::new(0.0, 0.0, -6000.0);
        let mut tgp = IradsState { sensor: Sensor::Flir, ..default() };
        for mode in [Mode::Snowplow, Mode::Horizon, Mode::Search(Vec3::NEG_Z), Mode::Area(at)] {
            tgp.mode = mode;
            for status in [Status::Masked, Status::Limit] {
                tgp.sensor_status = status;
                assert_eq!(irads_lock(&mut tgp, Some(at), Some(Snap::Object(3))), None);
                assert_eq!(tgp.mode, mode);
            }
            tgp.sensor_status = Status::Clear;
            assert_eq!(irads_lock(&mut tgp, None, Some(Snap::Object(3))), None);
            assert_eq!(tgp.mode, mode);
        }
    }

    #[test]
    fn irads_dlir_search_slews_in_picture_axes_through_nadir() {
        for z in [-0.1, 0.0, 0.1] {
            let body = Vec3::new(0.0, -1.0, z).normalize();
            for (slew, axis) in [(Vec2::X, Vec3::X), (Vec2::Y, Vec3::NEG_Z)] {
                let mut tgp = IradsState {
                    sensor: crate::f117::aperture::Sensor::Dlir,
                    sensor_slew: crate::f117::aperture::SlewMode::Search,
                    mode: Mode::Search(body),
                    ..default()
                };
                step(
                    &mut tgp,
                    slew,
                    0.1,
                    0,
                    Quat::IDENTITY,
                    DVec3::Y * 1000.0,
                    None,
                    &Terrain::flat(0.0),
                );
                let Mode::Search(next) = tgp.mode else { panic!() };
                assert!((next - body).dot(axis) > 0.0, "{z}: {slew} moved to {next}");
            }
        }
    }

    #[test]
    fn irads_centre_survives_page_keys_menus_and_master_modes() {
        let mut s = f117_displays();
        let mut raster = MapRaster::default();
        assert_eq!(s.av.formats[..3], [Format::Hsd, Format::Tgp, Format::Sms]);
        assert_eq!(s.av.soi_format(), Some(Format::Tgp));
        assert!(!s.av.available().any(|f| f == Format::Tgp));
        for cmd in [
            MfdCmd::Format(MfdSide::Left, Format::Tgp),
            MfdCmd::Format(MfdSide::Right, Format::Sms),
            MfdCmd::Row(MfdSide::Right, 0),
            MfdCmd::RightPage(crate::mfd::RightMfd::Wpn),
            MfdCmd::RightPage(crate::mfd::RightMfd::Ord),
            MfdCmd::RightPage(crate::mfd::RightMfd::Way),
            MfdCmd::Ils,
            MfdCmd::Ils,
        ] {
            apply(&mut s, &mut raster, cmd);
            assert_eq!(s.av.shown(Format::Tgp), Some(MfdSide::Right), "{cmd:?}");
            assert!(s.camera_on(MfdSide::Right));
            assert_eq!(s.av.menu(MfdSide::Right), None);
        }
        for mode in [HudMode::Nav, HudMode::Gnd, HudMode::Air, HudMode::Nav] {
            s.av.set_master(mode);
            assert_eq!(s.av.shown(Format::Tgp), Some(MfdSide::Right));
        }
        // The side displays retain normal format menus and swapping.
        apply(&mut s, &mut raster, MfdCmd::Format(MfdSide::Third, Format::Hsd));
        assert_eq!(s.av.format(MfdSide::Third), Format::Hsd);
        assert_eq!(s.av.format(MfdSide::Right), Format::Tgp);
        apply(&mut s, &mut raster, MfdCmd::Row(MfdSide::Third, 0));
        apply(&mut s, &mut raster, MfdCmd::Assign(MfdSide::Third, Format::Eng));
        assert_eq!(s.av.formats(MfdSide::Third)[0], Format::Eng);
        assert_eq!(s.av.format(MfdSide::Third), Format::Eng);
        crate::f117::configure(&mut s.av, false);
        s.av.select(MfdSide::Right, Format::Sms);
        assert_eq!(s.av.format(MfdSide::Right), Format::Sms);
        assert!(s.av.f117.is_none());
    }

    #[test]
    fn irads_buttons_handoff_the_same_world_point_and_stay_infrared() {
        use crate::f117::aperture::Sensor;
        let mut s = f117_displays();
        let mut raster = MapRaster::default();
        let target = DVec3::new(0.0, 0.0, -4000.0);
        s.av.f117.as_mut().unwrap().mode = Mode::Point(target);
        s.cam_zoom = Some(2);
        let flir_origin = s.av.f117.as_ref().unwrap().origin();
        let (_, OsbFn::Cmd(cmd), _) = osb(MfdSide::Right, 1, &s).unwrap() else { panic!() };
        apply(&mut s, &mut raster, cmd);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Dlir);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Point(target));
        assert_ne!(s.av.f117.as_ref().unwrap().origin(), flir_origin);
        assert_eq!(s.cam_zoom, Some(2));
        assert!(s.flir_on());
        apply(&mut s, &mut raster, MfdCmd::Flir);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Flir);
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Point(target));
        assert!(s.flir_on());
        for (slot, label) in
            [(0, "FLIR"), (1, "DLIR"), (3, "AREA"), (5, "SLV"), (6, "CZ"), (9, "LOCK")]
        {
            assert_eq!(osb(MfdSide::Right, slot, &s).unwrap().0, label);
        }
        s.av.soi = Some(Format::Hsd);
        apply(&mut s, &mut raster, MfdCmd::F117(crate::f117::Command::Lock));
        assert_eq!(s.av.soi_format(), Some(Format::Tgp));
        assert!(s.av.f117.as_ref().unwrap().sensor_lock);
    }

    #[test]
    fn irads_laser_requires_an_unmasked_dlir_track_of_the_designated_target() {
        use crate::f117::aperture::{Sensor, Status};
        use stealth_sim::LaserDesignation as Laser;
        let at = DVec3::new(0.0, 0.0, -1000.0);
        let mut tgp = IradsState {
            sensor: Sensor::Dlir,
            mode: Mode::Slaved,
            sensor_target: Laser::Object(5),
            los_ground: Some(at),
            ..default()
        };
        assert_eq!(tgp.lgb_laser(), Some(Laser::Object(5)));
        for sensor in [Sensor::Flir, Sensor::Dlir] {
            for status in [Status::Clear, Status::Masked, Status::Limit] {
                tgp.sensor = sensor;
                tgp.sensor_status = status;
                assert_eq!(
                    tgp.lgb_laser(),
                    Some(if sensor == Sensor::Dlir && status == Status::Clear {
                        Laser::Object(5)
                    } else {
                        Laser::Off
                    }),
                );
            }
        }
        tgp.sensor_status = Status::Clear;
        for mode in [
            Mode::Area(at),
            Mode::Search(Vec3::NEG_Y),
            Mode::Snowplow,
            Mode::Horizon,
            Mode::Point(at),
        ] {
            tgp.mode = mode;
            assert_eq!(tgp.lgb_laser(), Some(Laser::Off), "{mode:?}");
        }
        tgp.track = Some(7);
        assert_eq!(tgp.irads_target(Laser::Object(5), Some(at)), Laser::Off);
        assert_eq!(tgp.irads_target(Laser::Unit(8), Some(at)), Laser::Off);
        tgp.sensor_target = tgp.irads_target(Laser::Unit(7), Some(at));
        assert_eq!(tgp.lgb_laser(), Some(Laser::Unit(7)));
        tgp.sensor_hold = true;
        assert_eq!(tgp.lgb_laser(), Some(Laser::Off), "MEM cannot illuminate");
        tgp.sensor_hold = false;
        tgp.los_ground = None;
        assert_eq!(tgp.lgb_laser(), Some(Laser::Off));
    }

    #[test]
    fn sigint_reports_only_a_live_dlir_object_track() {
        use crate::f117::aperture::{Sensor, Status};
        use stealth_sim::{LaserDesignation, sigint::Track};
        let at = DVec3::new(0.0, 0.0, -1000.0);
        let mut tgp = IradsState {
            sensor: Sensor::Dlir,
            mode: Mode::Slaved,
            sensor_target: LaserDesignation::Object(5),
            los_ground: Some(at),
            ..default()
        };
        assert_eq!(tgp.sigint_track(), Some(Track::Object(5)));
        tgp.sensor = Sensor::Flir;
        assert_eq!(tgp.sigint_track(), Some(Track::None));
        tgp.sensor = Sensor::Dlir;
        for status in [Status::Masked, Status::Limit] {
            tgp.sensor_status = status;
            assert_eq!(tgp.sigint_track(), Some(Track::Masked));
        }
        tgp.sensor_status = Status::Clear;
        tgp.sensor_hold = true;
        assert_eq!(tgp.sigint_track(), Some(Track::Memory));
        tgp.sensor_hold = false;
        for mode in [Mode::Area(at), Mode::Search(Vec3::NEG_Y), Mode::Snowplow, Mode::Horizon] {
            tgp.mode = mode;
            assert_eq!(tgp.sigint_track(), Some(Track::None));
        }
        tgp.mode = Mode::Slaved;
        tgp.los_ground = None;
        assert_eq!(tgp.sigint_track(), Some(Track::None));
    }

    #[test]
    fn irads_hrz_handoff_uses_dlir_snowplow_as_the_aircraft_moves() {
        use crate::f117::aperture::{Sensor, Status};
        let mut s = f117_displays();
        let mut raster = MapRaster::default();
        apply(
            &mut s,
            &mut raster,
            MfdCmd::F117(crate::f117::Command::Preset(crate::f117::aperture::Preset::Horizon)),
        );
        assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Horizon);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Flir);
        apply(&mut s, &mut raster, MfdCmd::Flir);
        assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Dlir);
        assert!(osb(MfdSide::Right, 10, &s).is_none());
        let ground = Terrain::flat(0.0);
        let eye = DVec3::Y * 3000.0;
        // HRZ is unavailable on DLIR; the handoff should use its downward preset,
        // with a stable picture and no artificial masking at the forward stop.
        let expected = Quat::from_rotation_x(-70_f32.to_radians());
        for frame in 0..300 {
            let t = frame as f32 * 0.001;
            let pose = Quat::from_euler(EulerRot::YXZ, 0.75 + t, 0.15 + t * 0.1, 0.4 - t);
            let at =
                step(s.av.f117.as_mut().unwrap(), Vec2::ZERO, 0.02, 0, pose, eye, None, &ground);
            let desired = direction(s.av.f117.as_ref().unwrap(), pose, eye).unwrap();
            assert!(irads_track(s.av.f117.as_mut().unwrap(), pose, desired, at).is_some());
            assert_eq!(s.av.f117.as_ref().unwrap().sensor_status, Status::Clear);
            assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Snowplow);
            let camera = crate::f117::camera::rotation(
                Sensor::Dlir,
                pose,
                s.av.f117.as_ref().unwrap().los.unwrap(),
            );
            let body = pose.inverse() * camera;
            for axis in [Vec3::X, Vec3::Y, Vec3::NEG_Z] {
                assert!(
                    (body * axis - expected * axis).length() < 1e-5,
                    "HRZ handoff changed the picture at frame {frame}: {body:?}",
                );
            }
        }
    }

    #[test]
    fn irads_handoff_keeps_the_aim_but_stops_the_camera_at_the_new_sensors_limits() {
        use crate::f117::aperture::{Sensor, Status};
        let aircraft_pos = DVec3::Y * 3000.0;
        for orientation in [Quat::IDENTITY, Quat::from_euler(EulerRot::YXZ, 1.0, -0.15, 0.6)] {
            for (from, depression, expected) in [
                (Sensor::Flir, 3.0_f32, Status::Limit),
                (Sensor::Flir, 7.0, Status::Masked),
                (Sensor::Flir, 15.0, Status::Clear),
                (Sensor::Dlir, 15.0, Status::Clear),
                (Sensor::Dlir, 30.0, Status::Masked),
                (Sensor::Dlir, 70.0, Status::Limit),
                (Sensor::Dlir, 90.0, Status::Limit),
                (Sensor::Dlir, 140.0, Status::Limit),
            ] {
                let mut s = f117_displays();
                s.av.f117.as_mut().unwrap().sensor = from;
                let eye =
                    aircraft_pos + (orientation * s.av.f117.as_ref().unwrap().origin()).as_dvec3();
                let angle = depression.to_radians();
                let dir = orientation * Vec3::new(0.0, -angle.sin(), -angle.cos());
                let aim = eye + dir.as_dvec3() * 5000.0;
                let ground = Terrain::flat(aim.y);
                // AREA, a remembered point, and a live target all hand over the same aim.
                for mode in [Mode::Area(aim), Mode::Point(aim), Mode::Slaved] {
                    *s.av.f117.as_mut().unwrap() = IradsState { sensor: from, mode, ..default() };
                    assert_eq!(
                        irads_track(s.av.f117.as_mut().unwrap(), orientation, dir, Some(aim)),
                        Some(aim)
                    );
                    let to = from.next();
                    apply(
                        &mut s,
                        &mut MapRaster::default(),
                        MfdCmd::F117(crate::f117::Command::Sensor(to)),
                    );
                    let eye = aircraft_pos
                        + (orientation * s.av.f117.as_ref().unwrap().origin()).as_dvec3();
                    let looking = (aim - eye).as_vec3().normalize();
                    // The handoff frame and subsequent frames must use the destination's
                    // mount and stops, while retaining the inaccessible world aim for return.
                    for _ in 0..3 {
                        let at = step(
                            s.av.f117.as_mut().unwrap(),
                            Vec2::ZERO,
                            0.02,
                            0,
                            orientation,
                            eye,
                            Some(looking),
                            &ground,
                        );
                        let at = if s.av.f117.as_mut().unwrap().mode == Mode::Slaved {
                            Some(aim)
                        } else {
                            at
                        };
                        let desired = direction(s.av.f117.as_ref().unwrap(), orientation, eye)
                            .unwrap_or(looking);
                        let at = irads_track(s.av.f117.as_mut().unwrap(), orientation, desired, at);
                        assert_eq!(
                            s.av.f117.as_ref().unwrap().sensor_status,
                            expected,
                            "{from:?} {depression} {mode:?}"
                        );
                        assert_eq!(at.is_some(), expected == Status::Clear);
                        assert_eq!(s.av.f117.as_ref().unwrap().sensor_memory, Some(aim));
                        let camera = crate::f117::camera::rotation(
                            to,
                            orientation,
                            s.av.f117.as_ref().unwrap().los.unwrap(),
                        );
                        let body = orientation.inverse() * (camera * Vec3::NEG_Z);
                        let (local, side, low, high) = match to {
                            Sensor::Flir => (Vec3::new(body.x, body.y, -body.z), 65.0, -40.0, 35.0),
                            Sensor::Dlir => {
                                (Vec3::new(body.x, -body.z, -body.y), 75.0, -75.0, 85.0)
                            }
                        };
                        let az = local.x.atan2(local.z).to_degrees();
                        let el = local.y.atan2(local.x.hypot(local.z)).to_degrees();
                        assert!(
                            az.abs() <= side + 0.001 && el >= low - 0.001 && el <= high + 0.001
                        );
                        assert_eq!(to.visible(body.to_array()), expected == Status::Clear);
                        if expected == Status::Masked {
                            assert!((body - orientation.inverse() * looking).length() < 1e-5);
                        }
                        if mode == Mode::Slaved && expected != Status::Clear {
                            assert_eq!(s.av.f117.as_ref().unwrap().mode, Mode::Point(aim));
                            assert!(s.av.f117.as_ref().unwrap().sensor_hold);
                        } else {
                            assert_eq!(s.av.f117.as_ref().unwrap().mode, mode);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn irads_masks_tracking_in_aircraft_axes_and_retains_last_seen_point() {
        use crate::f117::aperture::{Sensor, Status};
        let mut tgp = IradsState { sensor: Sensor::Flir, mode: Mode::Slaved, ..default() };
        let origin = DVec3::new(0.0, 1000.0, 0.0);
        let seen = DVec3::new(0.0, 0.0, -6000.0);
        let sight = (seen - origin).as_vec3().normalize();
        assert_eq!(irads_track(&mut tgp, Quat::IDENTITY, sight, Some(seen)), Some(seen));
        // A pitch-up buries the previously visible line of sight behind the nose.
        let pitch = Quat::from_rotation_x(25_f32.to_radians());
        let moving = seen + DVec3::X * 100.0;
        let desired = (moving - origin).as_vec3().normalize();
        assert_eq!(irads_track(&mut tgp, pitch, desired, Some(moving)), None);
        assert_ne!(tgp.sensor_status, Status::Clear);
        assert_eq!(tgp.mode, Mode::Point(seen));
        assert!(tgp.sensor_hold);
        assert!(tgp.track.is_none());
        // Level again: the remembered point is visible, but has not followed the vehicle.
        assert_eq!(irads_track(&mut tgp, Quat::IDENTITY, sight, Some(seen)), Some(seen));
        assert_eq!(tgp.mode, Mode::Point(seen));
        // A bank changes masking too, even though the world aim point has not moved.
        let bank = Quat::from_rotation_z(std::f32::consts::PI);
        let down = Vec3::new(0.0, -0.5, -1.0).normalize();
        assert_ne!(Sensor::Flir.point((bank.inverse() * down).to_array()).1, Status::Clear);
    }

    #[test]
    fn irads_ventral_sensor_covers_nadir_without_pointing_singularity() {
        let mut tgp = IradsState {
            sensor: crate::f117::aperture::Sensor::Dlir,
            mode: Mode::Point(DVec3::ZERO),
            ..default()
        };
        let eye = DVec3::Y * 1000.0;
        assert_eq!(
            irads_track(&mut tgp, Quat::IDENTITY, Vec3::NEG_Y, Some(DVec3::ZERO)),
            Some(DVec3::ZERO),
        );
        assert!((tgp.los.unwrap() - Vec3::NEG_Y).length() < 1e-5);
        tgp.mode = Mode::Snowplow;
        let look = direction(&tgp, Quat::IDENTITY, eye).unwrap();
        assert!(look.y < -0.9 && look.z < 0.0);
    }
}
