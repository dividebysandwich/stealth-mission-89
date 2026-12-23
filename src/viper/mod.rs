//! The F-16's own avionics: its integrated control panel (`icp`, the keys in `keys`) and the
//! data entry display it drives (`ded`, its pages in `pages`).
//!
//! Each frame `update` takes what the DED shows of the aircraft (`pages::DedData`), draws the
//! page into `DedScreen` (the cockpit's DED canvas shows it, a physical ICP's display
//! mirrors it, `mirror`) and carries out what the ICP asked of the game (`icp::Request`). All of it is
//! the cockpit's own: nothing goes over the network.

mod alow;
pub mod checklist;
pub mod cmds;
pub mod ded;
pub mod ded_device;
pub mod hud_panel;
pub mod icp;
pub use crate::ins;
pub mod keys;
mod mirror;
pub mod pages;
pub mod plates;
pub mod power;
pub mod start;

pub use keys::{Key, PressKey};

use crate::aircraft::AircraftKind;
use crate::flight::{Aircraft, Player};
use crate::settings::AppState;
use crate::world::{WU, WorldPos};
use bevy::prelude::*;

pub struct ViperPlugin;

impl Plugin for ViperPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<icp::Icp>()
            .init_resource::<DedScreen>()
            .add_message::<PressKey>()
            .add_systems(OnEnter(AppState::Flight), reset.after(crate::settings::SetupSet::Spawn))
            .init_resource::<cmds::Dispenser>()
            .init_resource::<power::Gates>()
            .init_resource::<ded_device::DedOutput>()
            .add_systems(
                Update,
                (
                    electrics.in_set(crate::power_bus::PowerSet).before(update),
                    update.after(crate::power_bus::PowerSet),
                    alow::monitor.after(update),
                    cmds::dispense.before(crate::input::InputSystemsSet),
                    (
                        mirror::flight.run_if(mirror::flying),
                        mirror::status.run_if(not(mirror::flying)),
                        ded_device::send,
                    )
                        .chain()
                        .after(update)
                        .run_if(ded_device::wanted),
                ),
            );
    }
}

/// What the DED shows now.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct DedScreen(pub ded::Ded);

/// A new flight: the ICP's settings as on the ground crew's hand-over, the CNI page; on a
/// cold start (the aircraft put there with its engine off) the avionics off, the HUD dark.
fn reset(
    mut icp: ResMut<icp::Icp>,
    mut gates: ResMut<power::Gates>,
    player: Query<&Aircraft, With<Player>>,
) {
    *icp = default();
    if player.single().is_ok_and(|a| a.cores[0].is_some()) {
        icp.power = power::Power::cold();
        icp.ins = ins::Ins::off();
        icp.hmcs = icp::HmcsAlign::unaligned();
        icp.start = start::Start::cold();
        icp.sym = 0.0;
    }
    *gates = default();
}

/// The electrical power and the jet fuel starter (`start`): what they give the engine being
/// started, the avionics and the lights.
fn electrics(
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    k: Res<crate::flight::FlightConstants>,
    mut icp: ResMut<icp::Icp>,
    mut player: Query<&mut Aircraft, With<Player>>,
    mut msg: ResMut<crate::hud::HudMessages>,
    mut was: Local<Option<(start::Start, Option<crate::flight::start::Fault>)>>,
    mut bus: ResMut<crate::power_bus::Bus>,
    mut list: ResMut<crate::flight::checklist::StartChecklist>,
) {
    let (true, Ok(mut a)) = (settings.aircraft == AircraftKind::F16, player.single_mut()) else {
        *was = None;
        return;
    };
    // Another jet (a campaign's next sortie) with its engine running: its switches as handed
    // over, not as the last one was left.
    if was.is_none() && a.cores[0].is_none() {
        icp.start = start::Start::warm();
    }
    let flying = start::Flying {
        rpm: a.engine_rpm(0, k.start.as_ref()),
        on_ground: a.on_ground,
        alt_ft: a.altitude,
        knots: a.knots(),
    };
    let supply = icp.start.tick(time.delta_secs(), flying);
    let ac = icp.start.ac();
    icp.power.feed(ac);
    {
        use crate::power_bus::{Bus, Screens};
        let p = &icp.power;
        let screens = if p.mfds_ready() {
            Screens::On
        } else if p.mfd_bit() {
            Screens::Test
        } else {
            Screens::Off
        };
        let now = Bus {
            screens,
            engine_light: icp.start.engine_light(),
            ..Bus::of(icp.start.powered(), p.ac)
        };
        crate::power_bus::set(&mut bus, now);
    }
    if a.secondary_control != icp.start.sec {
        a.secondary_control = icp.start.sec;
    }
    let mut fault = None;
    if let Some(core) = &mut a.cores[0] {
        core.supply = supply;
        core.starter = icp.start.jfs_speed;
        fault = core.fault;
    }
    // A switch moved, a start gone wrong: on the HUD's message line.
    let now = icp.start;
    if let Some((p, was_fault)) = *was {
        if p.main_pwr != now.main_pwr {
            msg.show(now.main_pwr.name());
        }
        if now.jfs_refused {
            msg.show("JFS ACCUMULATORS LOW");
        } else if p.jfs != now.jfs {
            msg.show(match now.jfs {
                start::Jfs::Start1 => "JFS START 1",
                start::Jfs::Off => "JFS OFF",
                start::Jfs::Start2 => "JFS START 2",
            });
        }
        if fault != was_fault {
            match fault {
                Some(crate::flight::start::Fault::Hot) => msg.show("HOT START"),
                Some(crate::flight::start::Fault::Hung) => msg.show("HUNG START"),
                None => {}
            }
        }
    }
    icp.start.jfs_refused = false;
    *was = Some((icp.start, fault));
    list.drive(time.delta_secs(), &checklist::STEPS, &mut *icp, &mut *a);
}

/// The fuel flow (lbs/h), smoothed from the fuel's fall: the last fuel seen and the flow.
#[derive(Default)]
struct FuelFlow {
    last: Option<f32>,
    flow: f32,
}

#[allow(clippy::too_many_arguments)]
fn update(
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    mut icp: ResMut<icp::Icp>,
    mut screen: ResMut<DedScreen>,
    mut waypoints: ResMut<crate::hud::Waypoints>,
    player: Query<(&Aircraft, &WorldPos), With<Player>>,
    clock: Res<crate::mfd::MissionClock>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut mfd: ResMut<crate::mfd::MfdState>,
    cm: Res<crate::panel::Countermeasures>,
    weather: Res<crate::weather::WeatherState>,
    (mut hud, cues, mut msg): (
        ResMut<crate::hud::HudState>,
        Res<crate::hud::HudCues>,
        ResMut<crate::hud::HudMessages>,
    ),
    (mut fuel_flow, mut gates, mut was): (
        Local<FuelFlow>,
        ResMut<power::Gates>,
        Local<Option<power::Power>>,
    ),
) {
    let f16 = settings.aircraft == AircraftKind::F16;
    // (Another aircraft's electrics set the gates for it, `power_bus`.)
    let open = if f16 { power::Gates::of(&icp.power) } else { *gates };
    if *gates != open {
        *gates = open;
    }
    // The standby reticle with the mission computer down (`viper`): its depression;
    // or chosen on the HUD panel.
    let standby =
        (f16 && (!icp.power.mmc_ready() || icp.hud_panel.standby())).then_some(icp.ret_depr);
    if hud.standby_reticle != standby {
        hud.standby_reticle = standby;
    }
    if hud.radalt_off != !open.radalt {
        hud.radalt_off = !open.radalt;
    }
    if hud.drift_cutout != (f16 && icp.drift_co) {
        hud.drift_cutout = f16 && icp.drift_co;
    }
    if !f16 {
        if hud.panel.is_some() {
            hud.panel = None;
        }
        return;
    }
    let dt = time.delta_secs();
    icp.tick(dt);
    // The radar stays in standby while it is off or testing; it comes up transmitting.
    let radar_was = was.is_some_and(|p| p.radar_ready());
    if !open.radar && mfd.av.radar && !mfd.av.radar_standby {
        mfd.av.radar_standby = true;
    } else if open.radar && !radar_was && was.is_some() && mfd.av.radar_standby {
        mfd.av.radar_standby = false;
    }
    // A knob turned: its position on the HUD's message line.
    if let Some(p) = *was {
        let now = icp.power;
        if p.ins != now.ins {
            msg.show(format!("INS {}", now.ins.name()));
            // An alignment started: its page.
            if matches!(
                now.ins,
                power::InsKnob::Norm | power::InsKnob::StorHdg | power::InsKnob::InfltAlign
            ) && now.ufc_ready()
            {
                icp.show(icp::Page::Ins);
            }
        }
        if p.rdr_alt != now.rdr_alt {
            msg.show(["RDR ALT OFF", "RDR ALT STBY", "RDR ALT ON"][now.rdr_alt.min(2) as usize]);
        }
        if p.mids != now.mids {
            msg.show(["MIDS LVT ZERO", "MIDS LVT OFF", "MIDS LVT ON"][now.mids.min(2) as usize]);
        }
        if p.hmcs != now.hmcs {
            msg.show(if now.hmcs == 0 {
                "HMCS OFF".to_string()
            } else {
                format!("HMCS {}", now.hmcs)
            });
        }
    }
    *was = Some(icp.power);
    let own = player.single().ok();
    let date = mission
        .as_ref()
        .map_or((1990, 1, 1), |m| crate::tacview::briefing_date(&m.0.briefing.date));
    // The GPS: a mission from 1994 on, the receiver powered and found.
    let gps = icp.power.gps_ready() && date.0 >= 1994;
    // The INS: aligning on the ground standing still, its error growing in flight.
    let still = own.is_none_or(|(a, _)| a.on_ground && a.ground_knots() < 1.0);
    // (Without power it is off.)
    let knob = if icp.power.ac { icp.power.ins } else { power::InsKnob::Off };
    icp.ins.tick(dt, knob, still, gps);
    let ins_error = icp.ins.error;
    let align = icp.ins.align.and(icp.ins.ready()).filter(|_| !icp.ins.interrupted);
    if hud.align != align {
        hud.align = align;
    }
    use icp::AlignStage;
    let cross = !matches!(icp.hmcs.stage, AlignStage::Idle | AlignStage::Done);
    if hud.hmcs_cross != cross {
        hud.hmcs_cross = cross;
    }
    if waypoints.nav_lost == icp.ins.navigates() {
        waypoints.nav_lost = !icp.ins.navigates();
    }
    let shift = (ins_error.x / WU, ins_error.y / WU);
    if waypoints.nav_error != shift {
        waypoints.nav_error = shift;
    }
    let a = own.map(|(a, _)| a);
    // The fuel flow from the fuel's fall (a refuelling's rise starts it again).
    if let Some(a) = a {
        if let Some(last) = fuel_flow.last
            && dt > 0.0
            && a.fuel <= last
        {
            let now = (last - a.fuel) / dt * 3600.0;
            let k = (dt / 4.0).min(1.0);
            fuel_flow.flow += (now - fuel_flow.flow) * k;
        }
        fuel_flow.last = Some(a.fuel);
    }
    let theater = mission.as_ref().map_or(String::new(), |m| m.0.theater_code.to_ascii_lowercase());
    let clock_time =
        clock.start_seconds + clock.elapsed.unwrap_or_else(|| a.map_or(0.0, |a| a.time));
    // What the ICP asked.
    let geo = crate::world::geo_origin(&theater);
    let mut d = pages::DedData {
        geo,
        steers: waypoints.points.iter().map(|p| (p.east * WU, p.north * WU)).collect(),
        marks: icp.marks.map(|m| m.map(|m| (m.east, m.north))),
        ..default()
    };
    for r in std::mem::take(&mut icp.requests) {
        match r {
            icp::Request::SelectSteer(n) => {
                let mark = n.checked_sub(icp::FIRST_MARK).filter(|&k| k < icp::MARKS);
                if let Some(k) = mark {
                    // A markpoint taken: flown to instead of the route.
                    if let Some(m) = icp.marks[k] {
                        waypoints.mark =
                            Some(crate::hud::Waypoint { east: m.east / WU, north: m.north / WU });
                        waypoints.mark_number = n;
                        icp.mark_steer = Some(k);
                    } else {
                        icp.error = true;
                    }
                } else if (1..=waypoints.points.len()).contains(&n) {
                    waypoints.current = n - 1;
                    waypoints.mark = None;
                } else {
                    icp.error = true;
                }
            }
            icp::Request::MoveSteer { n, lat, lon } => {
                let Some(&p) = n.checked_sub(1).and_then(|i| d.steers.get(i)) else { continue };
                let (lat0, lon0) = d.latlon(p);
                let (e, north) = d.metres(lat.unwrap_or(lat0), lon.unwrap_or(lon0));
                if let Some(w) = waypoints.points.get_mut(n - 1) {
                    w.east = e / WU;
                    w.north = north / WU;
                }
                d.steers[n - 1] = (e, north);
            }
            icp::Request::SetTime(s) => {
                icp.time_offset = (s as f32 - clock_time).rem_euclid(86_400.0);
            }
            icp::Request::Mark => {
                let taken = own.and_then(|(a, pos)| {
                    let (e, n, _) = crate::world::bevy_to_wu(pos.0);
                    mark_point(icp.mark_sensor, a, (e * WU, n * WU), &mfd, &cues)
                });
                if let (Some((east, north)), Some((a, _))) = (taken, own) {
                    // Kept where the INS puts it.
                    let k = icp.next_mark;
                    icp.marks[k] = Some(icp::Markpoint {
                        east: east + ins_error.x,
                        north: north + ins_error.y,
                        elev_ft: a.ground_altitude,
                        sensor: icp.mark_sensor,
                    });
                    icp.shown_mark = k;
                    icp.next_mark = (k + 1) % icp::MARKS;
                    msg.show(format!("MARK {}", icp::FIRST_MARK + k));
                } else {
                    icp.error = true;
                }
            }
            // A fix: the sensor's point (or the aircraft over it) taken for the steerpoint; what
            // is left is how far off it was.
            icp::Request::Fix(n) => {
                let point = own.and_then(|(a, pos)| {
                    let (e, nn, _) = crate::world::bevy_to_wu(pos.0);
                    mark_point(icp.fix_sensor, a, (e * WU, nn * WU), &mfd, &cues)
                });
                let steer = d.point(&icp, n);
                match (point, steer) {
                    (Some(p), Some(s)) if icp.ins.navigates() => {
                        icp.ins.error = bevy::math::DVec2::new(s.0 - p.0, s.1 - p.1);
                        msg.show("FIX TAKEN");
                    }
                    _ => icp.error = true,
                }
            }
            icp::Request::Acal => {
                if icp.ins.navigates()
                    && (icp.acal_gps && gps || !icp.acal_gps && icp.power.radalt())
                {
                    icp.ins.alt_error = 0.0;
                    msg.show("ACAL TAKEN");
                } else {
                    icp.error = true;
                }
            }
            // The position the INS aligns from: entered (an error if wrong) or confirmed.
            icp::Request::InsPosition { lat, lon } => {
                if let Some((_, pos)) = own {
                    let (e, nn, _) = crate::world::bevy_to_wu(pos.0);
                    let truth = (e * WU, nn * WU);
                    let (lat0, lon0) = d.latlon((truth.0 + ins_error.x, truth.1 + ins_error.y));
                    let (se, sn) = d.metres(lat.unwrap_or(lat0), lon.unwrap_or(lon0));
                    icp.ins.error = bevy::math::DVec2::new(se - truth.0, sn - truth.1);
                }
                icp.ins.confirm();
            }
        }
    }
    // The steerpoint flown to as the game has it (stepping off a markpoint clears it), and the
    // sequencing.
    if waypoints.mark.is_none() {
        icp.mark_steer = None;
    }
    icp.current = match icp.mark_steer {
        Some(k) => icp::FIRST_MARK + k,
        None if waypoints.points.is_empty() => 0,
        None => waypoints.current + 1,
    };
    if waypoints.manual == icp.stpt_auto {
        waypoints.manual = !icp.stpt_auto;
    }
    d.time = (clock_time + icp.time_offset).rem_euclid(86_400.0);
    d.steer = icp.current;
    d.landing = waypoints.land_index() + 1;
    d.marks = icp.marks.map(|m| m.map(|m| (m.east, m.north)));
    if let Some((a, pos)) = own {
        // Where the INS thinks it is (nothing to navigate by without it).
        let (e, n, _) = crate::world::bevy_to_wu(pos.0);
        let sys = (e * WU + ins_error.x, n * WU + ins_error.y);
        d.ins_own = (knob != power::InsKnob::Off).then_some(sys);
        d.own = icp.ins.navigates().then_some(sys);
        if let Some(steer) = d.point(&icp, d.steer)
            && icp.page == icp::Page::Fix
        {
            // The fix's correction if taken now (nm).
            let truth = (e * WU, n * WU);
            d.fix_delta = mark_point(icp.fix_sensor, a, truth, &mfd, &cues).map(|p| {
                let new = bevy::math::DVec2::new(steer.0 - p.0, steer.1 - p.1);
                ((ins_error - new).length() / 1852.0) as f32
            });
        }
        d.alt_ft = a.altitude;
        d.ground_ft = a.ground_altitude;
        d.heading = a.euler().0.to_degrees();
        d.gs = a.ground_knots();
        d.fuel = a.fuel.max(0.0);
    }
    d.fuel_flow = fuel_flow.flow;
    d.bingo = icp.bingo.unwrap_or(settings.aircraft.spec().flight().bingo);
    d.ils = mfd.ils;
    d.magvar = magvar(&theater);
    d.gps = gps;
    d.date = date;
    d.ins = icp.ins;
    d.ins_knob = knob;
    let (we, wn) = weather.wind.velocity();
    d.wind = ((-we).atan2(-wn).to_degrees().rem_euclid(360.0), we.hypot(wn));
    d.chaff = cm.chaff;
    d.flares = cm.flares;
    d.blink = (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    // Unpowered the DED is dark; in its test it says so.
    let ded = if !(icp.power.ufc && icp.power.ac) {
        ded::Ded::default()
    } else if icp.power.ufc_bit() {
        let mut t = ded::Ded::default();
        t.centre(2, "UFC TEST");
        t
    } else {
        pages::render(&icp, &d)
    };
    if screen.0 != ded {
        screen.0 = ded;
    }
    // What the HUD shows by its control panel.
    let faults = a.map_or(Vec::new(), |a| faults(a, &icp));
    let ground_knots = a.map_or(0.0, |a| a.ground_knots());
    let view = icp.hud_panel.view(icp.ret_depr, ground_knots, &screen.0, &faults);
    if hud.panel.as_ref() != Some(&view) {
        hud.panel = Some(view);
    }
}

/// The pilot fault list (the HUD's with DED DATA at PFL): what the damage and the power leave
/// out.
fn faults(a: &Aircraft, icp: &icp::Icp) -> Vec<&'static str> {
    let (d, p) = (&a.damage, &icp.power);
    [
        (d.throttle_cap.is_some(), "ENG THRUST LOW"),
        (icp.start.sec, "ENG SEC"),
        (d.stick_jitter > 0.0 || d.swing_period > 0.0, "FLCS DEGR"),
        (d.autopilot_failed, "FLCS A/P FAIL"),
        (d.fuel_leak > 0.0, "FUEL LEAK"),
        (!p.st_sta, "SMS STA PWR OFF"),
        (p.mids != 2, "MIDS LVT OFF"),
        (!p.gps, "GPS OFF"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect()
}

/// Where a markpoint taken with `sensor` is (metres east and north): over the aircraft (OFLY),
/// where the HUD's boresight meets the ground, the targeting pod's point, where the line to
/// the radar's locked target meets the ground (FCR). The ground is taken as level with the
/// ground under the aircraft.
fn mark_point(
    sensor: icp::Sensor,
    a: &Aircraft,
    own: (f64, f64),
    mfd: &crate::mfd::MfdState,
    cues: &crate::hud::HudCues,
) -> Option<(f64, f64)> {
    let agl = ((a.altitude - a.ground_altitude).max(0.0) * 0.3048) as f64;
    // Where a line of sight (world frame) meets the ground.
    let along = |dir: Vec3| {
        (dir.y < -0.02).then(|| {
            let t = agl / -dir.y as f64;
            (own.0 + dir.x as f64 * t, own.1 - dir.z as f64 * t)
        })
    };
    match sensor {
        icp::Sensor::Ofly => Some(own),
        icp::Sensor::Hud => along(a.orientation * Vec3::NEG_Z),
        icp::Sensor::Tgp => mfd.av.tgp.los_ground.map(|p| (p.x, -p.z)),
        icp::Sensor::Fcr => cues.target_dir.and_then(|d| along(a.orientation * d)),
    }
}

/// The magnetic variation in a theater (deg, east positive): roughly its middle's.
fn magvar(theater: &str) -> f32 {
    match theater {
        "central_europe" => 2.5,
        "cuba" => -6.0,
        "korea" => -8.0,
        "desert_storm" => 4.0,
        "libya" => 2.0,
        "middle_east" => 4.5,
        "north_cape" => 12.0,
        "persian_gulf" => 2.0,
        "ukraine" => 7.5,
        "gulf_of_finland" => 10.5,
        "suwalki" => 7.0,
        "vietnam" => -1.0,
        _ => 0.0,
    }
}
