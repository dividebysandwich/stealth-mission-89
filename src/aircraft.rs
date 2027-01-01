//! Flyable aircraft: the exterior model, the cockpit(s), where the pilot's eye sits in the model
//! and the flight model constants of each type.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cockpit3d::layout::PanelStyle;
use crate::flight::FlightConstants;
use crate::player::AIRCRAFT_MODEL_SCALE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AircraftKind {
    #[default]
    F117,
    F16,
    UH60,
    AH1Z,
    Tornado,
    A10,
    RAH66,
    AV8B,
    OH58,
    CH47,
    F22,
    C5,
    AC130,
    AH64,
    MH60R,
    FA18E,
    EA18G,
    A6,
    F14,
    F111,
    F4E,
    F15E,
    /// The F-35C Lightning II: the carriers' stealth fighter, its weapons in two bays.
    F35C,
    /// The F-117A of the classic game: the classic cockpit, four bays with a cannon and
    /// air-to-air missiles, and a larger radar return than the real one's.
    F117Retro,
    /// The Rafale (C): the French canard delta, its MICAs and Hammers, its touchscreens.
    Rafale,
    /// The Eurofighter Typhoon: the European canard delta, its Meteors and ASRAAMs, its keys
    /// with dot-matrix legends.
    Typhoon,
    /// The HMMWV M1151 (an up-armoured Humvee): the first ground vehicle, driven
    /// (`flight::ground`) from the driver's seat, its M2 fired from the gunner's turret.
    Humvee,
}

/// The exterior model drawn from the cockpit: without its canopy glass, and without the parts
/// reaching into the cockpit.
pub struct CockpitView {
    /// Palette colours of the canopy glass.
    pub canopy_colours: &'static [u8],
    /// Box around the eye (aircraft frame, metres from the eye point, -Z forward): triangles
    /// with a corner or their centre inside are left out.
    pub cut: (Vec3, Vec3),
    /// Also drawn from inside (back faces): a cabin without an interior model of its own.
    pub two_sided: bool,
    /// The model's articulated parts are drawn too: the rotors overhead, the swing wings.
    pub parts: bool,
}

pub struct AircraftSpec {
    /// Aircraft model node of the exterior.
    pub model: &'static str,
    /// Height of the model origin above the aircraft position (the ground contact point), m.
    pub model_lift: f32,
    /// Design eye point in the aircraft frame (-Z forward, +Y up), m.
    pub eye: Vec3,
    /// The exterior model as seen from the cockpit: the pilot looks out over its nose and wings.
    pub cockpit_view: Option<CockpitView>,
    /// The cockpit's style and model (glb stem under `models/`).
    pub cockpit: (PanelStyle, &'static str),
    /// How much larger than life the cockpit models are built (the F-117A's, after the classic
    /// one): drawn at life size, in the exterior model's canopy.
    pub cockpit_size: f32,
    /// VR cockpit size at 100% (rig scale: the fraction of life size the cockpit looks in the
    /// headset), what felt right in each.
    pub vr_scale: f32,
    /// Height of the real aircraft's eye above the runway (m), kept in VR: the rig scale makes
    /// the world look as much smaller as the cockpit, so the cockpit is raised until the ground
    /// looks this far below (None: never raised).
    pub vr_eye_height: Option<f32>,
    /// Modern HUD scale: canvas pixels per unit of the tangent plane (`hud::modern`), set by
    /// the combiner's size.
    pub hud_scale: f32,
    /// The modern HUD scale in VR, where the symbology filling the combiner on a screen looks
    /// far too large.
    pub vr_hud_scale: f32,
    /// Weapons in a bay (else on pylons: always "open", seen by radars as the F-117A's open bay).
    pub bomb_bay: bool,
    /// Flown by the helicopter flight model (`flight::heli`): lands anywhere flat, no ejection
    /// seat, and no gun unless it has a turret.
    pub helicopter: bool,
    /// A turret cannon aimed with the targeting pod, and no troops (the AH-1Z, the RAH-66).
    pub turret: bool,
    /// A mast-mounted sight (aircraft frame, m): the targeting pod looks from there, always up
    /// and slaved as a turret's sight is (the OH-58D's).
    pub sight: Option<Vec3>,
    /// A targeting pod hung off the centre (aircraft frame, m): the F-14's LANTIRN under its
    /// right glove. It looks from there but is not slaved as a `sight` is.
    pub pod: Option<Vec3>,
    /// A helmet-mounted display (`hmd.rs`).
    pub hmd: Hmd,
    /// The cannon's muzzle (aircraft frame, m), where it is not at the nose.
    pub muzzle: Option<Vec3>,
    /// Where the damage smoke and fire come out, the contrails either side of it (aircraft
    /// frame, m).
    pub exhaust: Vec3,
    /// The afterburning engines' nozzle exits (aircraft frame, m) and their radius (m), where
    /// the afterburner plumes start (`afterburner_flame.rs`).
    pub nozzles: &'static [Vec3],
    pub nozzle_radius: f32,
    /// Rectangular (2D) nozzles instead: the exhaust's half width and half height (m), the
    /// plumes boxes of that section.
    pub nozzle_rect: Option<Vec2>,
    /// A swing wing (`flight::modern::SwingWing`): the model's outer wings are parts turning
    /// about their pivots with state slots `WING_SLOTS`, drawn at the forward sweep.
    pub swing_wing: bool,
    /// Vectored thrust (`flight::modern::Vtol`): the model's nozzles are parts turning down
    /// about their pivots with state slot `NOZZLE_SLOT`, the HUD shows their angle.
    pub vtol: bool,
    /// An air-to-ground radar: the ground map format (`crate::ground_radar`).
    pub ground_radar: bool,
    /// A second cockpit for the gunner (multi-crew): the AH-64's front seat, the OH-58D's left
    /// one.
    pub gunner_seat: Option<CrewSeat>,
    /// A crew console of its own in the cabin (the MH-60R's sensor operator's): its model and
    /// the operator's eye (aircraft frame, m).
    pub console: Option<ConsoleSeat>,
    /// Anti-submarine warfare (the MH-60R): sonobuoys, dipping sonar, MAD and torpedoes
    /// (`crate::asw`); not a troop helicopter.
    pub asw: bool,
    flight: fn() -> FlightConstants,
}

/// A cabin console's model (glb stem under `models/`) and the operator's eye point (aircraft
/// frame, m).
pub struct ConsoleSeat {
    pub model: &'static str,
    pub eye: Vec3,
}

/// A crew seat's own cockpit: its style, model (glb stem under `models/`) and eye point (aircraft
/// frame, m, as `AircraftSpec::eye`).
pub struct CrewSeat {
    pub style: PanelStyle,
    pub model: &'static str,
    pub eye: Vec3,
}

/// The model state slots of a swing wing's right and left outer wing: their angle back from
/// the forward sweep (16-bit binary angle; the left one negative).
pub const WING_SLOTS: (usize, usize) = (21, 22);

/// The state slot values of a swing wing at `at` (0 fully forward .. 1 fully back, the
/// leading edge from `forward` to `back` rad).
pub fn wing_slot_values(at: f32, forward: f32, back: f32) -> (i16, i16) {
    let bam = ((back - forward) * at.clamp(0.0, 1.0) / std::f32::consts::TAU * 65536.0) as i16;
    (bam, -bam)
}

/// The model state slots of the OH-58D's left and right weapons pylon (`Sim::pylon_looks`).
pub const PYLON_SLOTS: (usize, usize) = (26, 27);

/// The AH-64's model state slots (tools/models/apache.py) by station (`loadout` order: left
/// wingtip, the four wing pylons from the left, right wingtip).
pub const APACHE_STORE_SLOTS: [usize; 6] = [26, 21, 22, 23, 24, 27];
/// The AH-64's chin gun in azimuth and elevation, and its TADS turret in azimuth.
pub const APACHE_GUN_SLOTS: (usize, usize) = (30, 31);
pub const APACHE_TADS_SLOT: usize = 9;
/// The AH-64 model's fuselage datum is this far nose up of the aircraft frame (rad): its
/// turrets turn square to it.
pub const APACHE_TILT: f32 = 0.0876;
/// The AH-64's chin gun turns about this point (apache.py `GUN_PIVOT`, placed) and its barrel
/// reaches this far out of it (m, to the muzzle brake's end).
const APACHE_GUN_PIVOT: Vec3 = ah64_point(0.0, 2.572, 0.779);
const APACHE_BARREL: f32 = 1.41;

/// The AH-64's muzzle (aircraft frame, as `AircraftSpec::muzzle`) with the chin gun pointing
/// along `azimuth`, `elevation` (as [`apache_gun_values`]).
pub fn apache_muzzle(azimuth: f32, elevation: f32) -> Vec3 {
    APACHE_GUN_PIVOT + crate::avionics::pod_dir(azimuth, elevation) * APACHE_BARREL
}

/// The AH-64's store slot values for its stations' (weapon type, rounds left; a negative type
/// none): 0 nothing on a station, 1 its empty launcher, 1 + n with n rounds on it, 6 a rocket
/// pod (full or empty); on a wingtip 4 a Sidearm's empty rail, 5 the rail with its Sidearm.
pub fn apache_store_values(stations: impl Iterator<Item = (i32, i32)>) -> [i16; 6] {
    let mut v = [0; 6];
    for (s, (w, n)) in v.iter_mut().zip(stations) {
        if stealth_sim::rockets::rocket_weapon(w) {
            *s = 6;
        } else if w == stealth_sim::SIDEARM_WEAPON {
            *s = 4 + n.clamp(0, 1) as i16;
        } else if w >= 0 {
            *s = 1 + n.clamp(0, 4) as i16;
        }
    }
    v
}

/// The MH-60R's store slots (tools/models/seahawk.py): the left outer station's Hellfires left
/// on the launcher, the left and right inner stations' torpedoes (1 hung).
pub const SEAHAWK_STORE_SLOTS: [usize; 3] = [26, 21, 22];
/// The MH-60R's MAD towed body (0 stowed, 1 towed) and dipping sonar (1 in the water).
pub const SEAHAWK_MAD_SLOT: usize = 30;
pub const SEAHAWK_DIP_SLOT: usize = 31;

/// The MH-60R's store slot values of its stations (weapon type, rounds; -1 none), in loadout
/// order.
pub fn seahawk_store_values(stations: impl Iterator<Item = (i32, i32)>) -> [i16; 3] {
    let mut v = [0; 3];
    for (k, (s, (w, n))) in v.iter_mut().zip(stations).enumerate() {
        *s = match k {
            0 if w == crate::loadout::HELLFIRE as i32 => n.clamp(0, 4) as i16,
            1 | 2 if w >= 0 && n > 0 => 1,
            _ => 0,
        };
    }
    v
}

/// The slot values of the AH-64's chin gun pointing along `d` (azimuth right, elevation up from
/// the aircraft frame, rad): turned square to the fuselage's datum.
pub fn apache_gun_values(azimuth: f32, elevation: f32) -> (i16, i16) {
    let bam = |a: f32| (a / std::f32::consts::TAU * 65536.0) as i32 as i16;
    (bam(azimuth), bam(-(elevation - APACHE_TILT)))
}

/// The model state slot of a V/STOL type's nozzles: their angle down from aft.
pub const NOZZLE_SLOT: usize = 25;

/// The nozzles' state slot value at `angle` (rad down from aft): the model turns a part by minus
/// its slot angle about its x axis, which turns the exits (aft, +Z) down for a negative value.
pub fn nozzle_slot_value(angle: f32) -> i16 {
    -((angle / std::f32::consts::TAU * 65536.0) as i16)
}

/// The model state slot of the C-5's flaps (tools/models/aircraft.py `C5_FLAP_SLOT`): their
/// angle down.
pub const FLAP_SLOT: usize = 29;
/// The C-5's flaps fully down (rad).
pub const C5_FLAP_ANGLE: f32 = 0.70;

/// The flaps' state slot value at `angle` (rad down): each flap turns about its hinge by minus
/// its slot angle about its x axis, which lowers its trailing edge for a negative value.
pub fn flap_slot_value(angle: f32) -> i16 {
    -((angle / std::f32::consts::TAU * 65536.0) as i16)
}

/// A helmet-mounted display's symbology (`hmd.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hmd {
    None,
    /// The AH-1Z's: the sight reticle, the turret gun and the targeting pod as well.
    Full,
    /// The F-16's HMCS: only the horizon, the route, the lock and the Sidewinder seeker.
    Hmcs,
    /// The F-35's helmet mounted display system: the full helmet's symbols and, the aircraft
    /// having no HUD, the HUD's own where the HUD would be (a virtual HUD fixed to the nose).
    Hmds,
}

impl Hmd {
    /// The full set of helmet symbols (the reticle, the gun, the pod): the AH-1Z's and the F-35's.
    pub fn full(self) -> bool {
        matches!(self, Hmd::Full | Hmd::Hmds)
    }
}

impl AircraftSpec {
    /// The exterior model's number (`model`: "aircraft_NNN", a vehicle's "vehicles_NNN").
    pub fn model_number(&self) -> i32 {
        self.model.rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(-1)
    }

    /// A ground vehicle (driven by `flight::ground`): no ejection seat, no flying.
    pub fn vehicle(&self) -> bool {
        self.flight().ground.is_some()
    }

    /// Height (m, aircraft frame) over the aircraft position, the ground contact point, of the
    /// point it turns about in the air and the external views centre on: a jet's model origin
    /// on its fuselage, a helicopter's middle (its model origin is on the ground under it).
    pub fn pivot_height(&self) -> f32 {
        if self.helicopter {
            self.model_lift + stealth_sim::aircraft_middle_m(self.model_number()).unwrap_or(1.5)
        } else {
            self.model_lift
        }
    }

    /// Size of the cockpit model against the F-16's (life size): the units of the cockpit
    /// frame (`cockpit3d::CockpitRoot`) per metre.
    pub fn cockpit_model_scale(&self) -> f32 {
        self.cockpit_size
    }

    pub fn flight(&self) -> FlightConstants {
        (self.flight)()
    }

    /// A troop helicopter: its missions are insertions.
    pub fn transport(&self) -> bool {
        self.helicopter && !self.turret && self.sight.is_none() && !self.asw
    }

    /// The targeting pod is a turret on the airframe (an attack helicopter's sight, a
    /// mast-mounted sight): always up, slaved to the lock or the helmet sight.
    pub fn slaved_pod(&self) -> bool {
        self.turret || self.sight.is_some()
    }

    /// Where the targeting pod looks from (aircraft frame, m from the aircraft's position).
    pub fn pod_origin(&self) -> Vec3 {
        self.sight.or(self.pod).unwrap_or(Vec3::ZERO)
    }
}

/// A point of the aircraft model (model units, -Z forward) in the aircraft frame, m.
const fn model_point(lift: f32, x: f32, y: f32, z: f32) -> Vec3 {
    let s = AIRCRAFT_MODEL_SCALE as f32;
    Vec3::new(x * s, lift + y * s, z * s)
}

/// The F-117A's model origin is under its underside's lowest facets, the wheels 1.25 m below
/// it (tools/models/f117.py `GROUND`).
const F117_LIFT: f32 = 1.25;
/// A point of the F-117A's builder (tools/models/f117.py: metres, x right, s aft of the nose, z
/// above the underside) in the aircraft frame.
pub(crate) const fn f117_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F117_LIFT, x * K, z * K, -(10.6 - s) * K)
}
/// The F-16's wheels are 1.75 m below its model origin (tools/models/aircraft.py `F16_GROUND`).
const F16_LIFT: f32 = 1.75;

/// How far below its origin an aircraft model's gear reaches (metres, tools/models/aircraft.py
/// `*_GROUND`, f117.py), for the models that have a landing gear.
pub fn gear_depth(model: i32) -> Option<f32> {
    match model {
        3 | 26 => Some(1.65),
        7 => Some(1.7),
        21 => Some(1.92),
        23 => Some(F16_LIFT),
        45 => Some(TORNADO_LIFT),
        32 => Some(A10_LIFT),
        47 => Some(HARRIER_LIFT),
        75 => Some(F22_LIFT),
        37 => Some(F35C_LIFT),
        200 => Some(RAFALE_LIFT),
        205 => Some(TYPHOON_LIFT),
        // The A-4E (tools/models/aircraft.py `A4_GROUND`).
        211 => Some(2.45),
        79 | 81 => Some(FA18E_LIFT),
        27 => Some(A6_LIFT),
        5 => Some(F14_LIFT),
        29 => Some(F111_LIFT),
        8 => Some(F4_LIFT),
        34 => Some(F15E_LIFT),
        30 => Some(C5_LIFT),
        76 => Some(C130_LIFT),
        24 => Some(F117_LIFT),
        // The eras' MiG-19, Il-28, Su-22, Su-24 and Su-25 (tools/models/aircraft.py `*_GROUND`).
        2 => Some(1.27),
        4 => Some(2.20),
        17 => Some(1.85),
        31 => Some(1.95),
        33 => Some(1.71),
        _ => None,
    }
}

/// Where an aircraft model's landing light is (metres from its model origin, -Z forward): on
/// the nose gear's leg just under the body, a helicopter's under its nose (the builders in
/// tools/models), else a little under and ahead of the origin.
pub fn landing_light(model: i32) -> Vec3 {
    match model {
        3 | 26 => Vec3::new(0.0, -0.62, -4.0),
        7 => Vec3::new(0.0, -0.57, -4.6),
        21 => Vec3::new(0.0, -0.55, -3.2),
        23 => f16_point(0.0, 2.20, -1.04) - Vec3::Y * F16_LIFT,
        24 => f117_point(0.0, 4.45, -0.02) - Vec3::Y * F117_LIFT,
        25 | 78 => uh60_point(0.0, 3.0, 0.53) - Vec3::Y * UH60_LIFT,
        32 => a10_point(0.30, 5.10, -0.66) - Vec3::Y * A10_LIFT,
        43 => ah1z_point(0.0, 2.5, 0.70) - Vec3::Y * AH1Z_LIFT,
        45 => tornado_point(0.0, 3.85, -0.90) - Vec3::Y * TORNADO_LIFT,
        46 => rah66_point(0.0, 2.5, 0.57) - Vec3::Y * RAH66_LIFT,
        47 => harrier_point(0.0, 2.30, -0.78) - Vec3::Y * HARRIER_LIFT,
        48 => oh58_point(0.0, 2.3, 0.55) - Vec3::Y * OH58_LIFT,
        77 => ah64_point(0.0, 4.05, 1.35) - Vec3::Y * AH64_LIFT,
        49 => ch47_point(0.0, 6.4, 1.38) - Vec3::Y * CH47_LIFT,
        75 => f22_point(0.0, 5.30, -1.05) - Vec3::Y * F22_LIFT,
        37 => f35c_point(0.0, 4.0, -0.80) - Vec3::Y * F35C_LIFT,
        200 => rafale_point(0.0, 3.6, -1.15) - Vec3::Y * RAFALE_LIFT,
        205 => typhoon_point(0.0, 5.75, -1.55) - Vec3::Y * TYPHOON_LIFT,
        211 => Vec3::new(0.0, -1.15, -3.6),
        79 | 81 => fa18e_point(0.0, 5.75, -0.50) - Vec3::Y * FA18E_LIFT,
        27 => a6_point(0.0, 2.25, -1.00) - Vec3::Y * A6_LIFT,
        5 => f14_point(0.0, 4.95, -0.85) - Vec3::Y * F14_LIFT,
        29 => f111_point(0.0, 6.60, -0.62) - Vec3::Y * F111_LIFT,
        8 => f4_point(0.0, 3.45, -0.80) - Vec3::Y * F4_LIFT,
        34 => f15e_point(0.0, 6.40, -0.75) - Vec3::Y * F15E_LIFT,
        30 => c5_point(0.0, 27.0, -3.9) - Vec3::Y * C5_LIFT,
        76 => c130_point(0.0, 11.35, -2.0) - Vec3::Y * C130_LIFT,
        // The Hind (tools/models/mi24.py, its origin on the ground).
        102 => Vec3::new(0.0, 0.92, -3.6),
        // The eras' MiG-19, Il-28, Su-22, Su-24 and Su-25: their nose legs (the builders'
        // nose gear stations, the models centred on their lengths), the Mi-8's under its nose.
        2 => Vec3::new(0.0, -0.62, -3.8),
        4 => Vec3::new(0.0, -0.86, -5.9),
        17 => Vec3::new(0.0, -0.62, -4.5),
        31 => Vec3::new(0.0, -0.74, -6.4),
        33 => Vec3::new(0.0, -0.72, -2.7),
        107 => Vec3::new(0.0, 0.95, -5.2),
        _ => Vec3::new(0.0, -1.0, -4.0),
    }
}

/// A point of the F-16's builder (metres: x right, y forward, z up) in the aircraft frame: the
/// model is centred on its length, 0.09 m behind the builder's origin.
const fn f16_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F16_LIFT, x * K, z * K, -(y + 0.09) * K)
}

/// Behind the middle, at the engines (the helicopters').
const EXHAUST: Vec3 = Vec3::new(0.0, 0.3, 8.0);
/// The F-117A's exhaust slots, 15.8 m behind the nose (10.6 m ahead of the model origin).
const F117_EXHAUST: Vec3 = Vec3::new(0.0, F117_LIFT + 0.55, 5.2);

/// The F-117A's HUD's pixels per unit: the modern HUD's field (`hud::modern::field`, 780
/// pixels across) in its glass, 0.11 across per unit ahead at its narrow top, as the seat's eye
/// sees it (VR); on the screen as the 2D camera does, leaning in to it
/// (`settings::F117_DESK_VIEW`: the glass is as much wider from there).
const F117_VR_HUD_SCALE: f32 = 3500.0;
const F117_HUD_SCALE: f32 = 2150.0;

static F117: AircraftSpec = F117_SPEC;

/// The Retro F-117: the same jet in the classic cockpit.
static F117_RETRO: AircraftSpec =
    AircraftSpec { cockpit: (PanelStyle::Classic, "cockpit_classic"), ..F117_SPEC };

const F117_SPEC: AircraftSpec = AircraftSpec {
    model: "aircraft_024",
    model_lift: F117_LIFT,
    // The contributed model's pilot's (tools/models/f117_source.py `EYE`, under the canopy's
    // apex, where its cockpit is built round), 0.10 m lower to look through the HUD's glass
    // (tools/models/build_cockpit_f117.py `EYE_DROP`).
    eye: f117_point(0.0, 4.9, 1.76),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Nothing is cut: the modern cockpit is the same contributed model's, inside its
        // canopy at life size, the classic one's (the Retro F-117's) walls stand outside the
        // canopy, and the canopy's own faces look away from the pilot.
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::Modern, "cockpit_modern"),
    // tools/models/build_cockpit_f117.py SCALE.
    cockpit_size: 1.4706,
    // Life size, as the F-16's.
    vr_scale: 1.25 * 0.7,
    vr_eye_height: Some(2.7),
    // The symbology's field fits the contributed model's small HUD glass (about 13 degrees
    // across), as seen from the eye, in VR too.
    hud_scale: F117_HUD_SCALE,
    vr_hud_scale: F117_VR_HUD_SCALE,
    bomb_bay: true,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    muzzle: None,
    sight: None,
    exhaust: F117_EXHAUST,
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::f117,
};

static F16: AircraftSpec = AircraftSpec {
    model: "aircraft_023",
    model_lift: F16_LIFT,
    // Under the canopy bubble (y 2.1..5.0 m, z 0.5..1.25 m), a little ahead of the helmet in the
    // three-view and 0.3 m under the bubble's top.
    eye: f16_point(0.0, 3.25, 0.93),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.40, -1.15, -0.85), Vec3::new(0.40, 0.40, 0.80)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::F16, "cockpit_f16"),
    cockpit_size: 1.0,
    // The symbology (about 920 x 470 canvas pixels) inside the combiner (x +-0.1675, z -0.12 ..
    // 0.095 at 0.70 m in front of the eye, tools/models/build_cockpit_f16.py).
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::Hmcs,
    muzzle: None,
    // The nozzle.
    sight: None,
    exhaust: f16_point(0.0, -7.2, 0.04),
    nozzles: &[f16_point(0.0, -7.2, 0.04)],
    nozzle_radius: 0.45,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::f16,
};

/// A point of the UH-60A model (tools/models/uh60.py: metres, x right, y forward, z up, origin
/// on the ground under the mast, `K` model units per metre) in the aircraft frame.
const fn uh60_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.38;
    model_point(UH60_LIFT, x * K, z * K, -y * K)
}

/// The UH-60A's model origin is on the ground under its wheels.
const UH60_LIFT: f32 = 0.0;

static UH60: AircraftSpec = AircraftSpec {
    model: "aircraft_025",
    model_lift: UH60_LIFT,
    // The pilot's (right) seat, behind the windshield top (y 3.05) and ahead of the door post
    // (y 2.40), head under the roof.
    eye: uh60_point(0.52, 2.62, 1.90),
    cockpit_view: Some(CockpitView {
        // The windshield, the door and the cabin windows: open from inside.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    // The MH-60R's glass cockpit (no HUD: the helmet display).
    cockpit: (PanelStyle::Mh60r, "cockpit_mh60r"),
    cockpit_size: 1.0,
    // Life size, as the F-16's.
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: true,
    turret: false,
    pod: None,
    hmd: Hmd::Full,
    muzzle: None,
    sight: None,
    exhaust: EXHAUST,
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::uh60,
};

/// The MH-60R Seahawk (tools/models/seahawk.py): the UH-60's airframe and stations, so its
/// points are `uh60_point`s.
static MH60R: AircraftSpec = AircraftSpec {
    model: "aircraft_078",
    model_lift: UH60_LIFT,
    eye: uh60_point(0.52, 2.62, 1.90),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::Mh60r, "cockpit_mh60r"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: true,
    turret: false,
    pod: None,
    hmd: Hmd::Full,
    muzzle: None,
    sight: None,
    exhaust: EXHAUST,
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: true,
    gunner_seat: None,
    // The sensor operator in the cabin behind the cockpit, on the left, facing forward at his
    // console against the cockpit's rear bulkhead (tools/models/build_console_asw.py).
    console: Some(ConsoleSeat { model: "cockpit_asw", eye: uh60_point(-0.45, 1.05, 1.75) }),
    flight: FlightConstants::mh60r,
};

/// A point of the AH-1Z model (tools/models/ah1z.py, as `uh60_point`) in the aircraft frame.
const fn ah1z_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.38;
    model_point(AH1Z_LIFT, x * K, z * K, -y * K)
}

/// The AH-1Z's model origin is on the ground under its skids.
const AH1Z_LIFT: f32 = 0.0;

static AH1Z: AircraftSpec = AircraftSpec {
    model: "aircraft_043",
    model_lift: AH1Z_LIFT,
    // The pilot's (rear) seat: behind the step of the canopy (y 2.30) and ahead of its aft end
    // (y 1.10), the head under the roof (z 2.50), the sills (z 1.5) at the elbows.
    eye: ah1z_point(0.0, 1.70, 2.12),
    cockpit_view: Some(CockpitView {
        // The canopy: open from inside; the hull drawn from inside round the tandem cockpits.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::Ah1z, "cockpit_ah1z"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: true,
    turret: true,
    pod: None,
    hmd: Hmd::Full,
    // The chin turret's barrels.
    muzzle: Some(ah1z_point(0.0, 5.30, 0.58)),
    sight: None,
    exhaust: EXHAUST,
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::ah1z,
};

/// A point of the HMMWV model (tools/models/humvee.py: metres, x right, y forward, z up, the
/// origin on the ground midway between the axles) in the aircraft frame.
const fn humvee_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(HUMVEE_LIFT, x * K, z * K, -y * K)
}

/// The HMMWV's model origin is on the ground under its wheels.
const HUMVEE_LIFT: f32 = 0.0;

/// The HMMWV's model state slots (tools/models/humvee.py): the gunner's turret in azimuth and
/// its M2 in elevation, the wheels' roll (the helicopters' rotor slot).
pub const HUMVEE_TURRET_SLOTS: (usize, usize) = (30, 31);
pub const HUMVEE_WHEEL_SLOT: usize = 17;
/// The HMMWV's turret ring's centre (aircraft frame) and the M2's trunnion over it, its barrel's length from
/// the trunnion to the muzzle and its axis' height over it (humvee.py `RING`, `TRUNNION`: the
/// origins of the turret and the gun in assets-src/blend/humvee_m1151.blend).
pub const HUMVEE_RING: Vec3 = humvee_point(0.0, -0.18, 1.856);
const HUMVEE_TRUNNION: Vec3 = humvee_point(0.0, -0.18 + 0.662, 1.856 + 0.353);
const HUMVEE_BARREL: f32 = 1.14;
const HUMVEE_BARREL_UP: f32 = 0.097;

/// The HMMWV's M2 muzzle (aircraft frame) with the turret turned to `azimuth` and the gun
/// raised to `elevation` (rad, from the vehicle's frame).
pub fn humvee_muzzle(azimuth: f32, elevation: f32) -> Vec3 {
    let along = |el: f32| crate::avionics::pod_dir(azimuth, el);
    HUMVEE_TRUNNION
        + along(elevation) * HUMVEE_BARREL
        + along(elevation + std::f32::consts::FRAC_PI_2) * HUMVEE_BARREL_UP
}

/// The slot values of the HMMWV's turret turned to `azimuth` (right +) and its M2 raised to
/// `elevation` (up +, rad): the turret turns about the model's z (clockwise seen from above for
/// a right turn), the gun about its x.
pub fn humvee_turret_values(azimuth: f32, elevation: f32) -> (i16, i16) {
    let bam = |a: f32| (a / std::f32::consts::TAU * 65536.0) as i32 as i16;
    (bam(azimuth), bam(-elevation))
}

static HUMVEE: AircraftSpec = AircraftSpec {
    model: "vehicles_300",
    model_lift: HUMVEE_LIFT,
    // The driver's (left front) seat, behind the steering wheel: the empty `cockpit` of
    // assets-src/blend/humvee_m1151.blend.
    eye: humvee_point(-0.602, -0.12, 1.62),
    cockpit_view: Some(CockpitView {
        // The windshield's and the doors' armoured glass: the cockpit model's own glass instead;
        // the body drawn from inside round the cab. Nothing of the exterior in the cab itself
        // (within 0.95 m of the centre line, up to the windshield, under the roof): it is the
        // cockpit model's.
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.35, -1.09, -0.84), Vec3::new(1.55, 0.14, 0.86)),
        two_sided: true,
        // The turret and its M2 are the cockpit models' (with their see-through armoured
        // glass); the wheels unseen from the seats.
        parts: false,
    }),
    cockpit: (PanelStyle::Humvee, "cockpit_humvee"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: false,
    // The M2 in the gunner's turret, aimed by the gunner.
    turret: true,
    pod: None,
    hmd: Hmd::None,
    muzzle: Some(humvee_point(0.0, 1.622, 2.306)),
    // The gunner's eye over the ring: the turret's sight looks from there.
    sight: Some(humvee_point(0.0, -0.42, 2.47)),
    // The exhaust under the right side, ahead of the rear wheel.
    exhaust: humvee_point(0.95, -0.80, 0.45),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    // The gunner stands in the turret ring behind the M2.
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::Humvee,
        model: "cockpit_humvee_gunner",
        eye: humvee_point(0.0, -0.42, 2.47),
    }),
    console: None,
    flight: FlightConstants::humvee,
};

/// A point of the RAH-66 model (tools/models/comanche.py, as `ah1z_point`) in the aircraft frame.
const fn rah66_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.38;
    model_point(RAH66_LIFT, x * K, z * K, -y * K)
}

/// The RAH-66's model origin is on the ground under its wheels.
const RAH66_LIFT: f32 = 0.0;

static RAH66: AircraftSpec = AircraftSpec {
    model: "aircraft_046",
    model_lift: RAH66_LIFT,
    // The pilot's (front) seat: behind the windshield's bow (y 2.48 at the sill, 2.71 at the
    // roof) and ahead of the gunner's (y 1.84), the head under the flat roof (z 2.51), the sills
    // (z 1.47) at the elbows.
    eye: rah66_point(0.0, 2.10, 2.06),
    cockpit_view: Some(CockpitView {
        // The canopy: open from inside; the hull drawn from inside round the tandem cockpits.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::Rah66, "cockpit_rah66"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: true,
    helicopter: true,
    turret: true,
    pod: None,
    hmd: Hmd::Full,
    // The chin turret's barrels.
    muzzle: Some(rah66_point(0.0, 4.75, 0.56)),
    sight: None,
    exhaust: EXHAUST,
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The copilot/gunner's (rear) seat: behind the pilot's seat back at his canopy bow (y 1.84),
    // ahead of the canopy's end (y 0.82), the head under the flat roof (z 2.58).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::Rah66Cpg,
        model: "cockpit_rah66_cpg",
        eye: rah66_point(0.0, 1.16, 2.14),
    }),
    console: None,
    flight: FlightConstants::rah66,
};

/// A point of the OH-58D model (tools/models/kiowa.py, as `ah1z_point`) in the aircraft frame.
const fn oh58_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.38;
    model_point(OH58_LIFT, x * K, z * K, -y * K)
}

/// The OH-58D's model origin is on the ground under its skids.
const OH58_LIFT: f32 = 0.0;

static OH58: AircraftSpec = AircraftSpec {
    model: "aircraft_048",
    model_lift: OH58_LIFT,
    // The pilot's (right) seat: behind the windshield's top (y 1.44) over the front door
    // (y 0.88..1.48), the head under the roof (z 1.81), the window sills (z 1.1) at the elbows.
    eye: oh58_point(0.36, 1.10, 1.45),
    cockpit_view: Some(CockpitView {
        // The windshield and the door windows: open from inside; the hull drawn from inside.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::Oh58, "cockpit_oh58"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: true,
    turret: false,
    // The mast-mounted sight's ball above the rotor.
    sight: Some(oh58_point(0.0, 0.04, 3.62)),
    pod: None,
    hmd: Hmd::Full,
    // The machine gun pods fire along the nose.
    muzzle: None,
    exhaust: EXHAUST,
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    // The copilot/gunner's (left) seat, the pilot's mirrored.
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::Oh58Cpg,
        model: "cockpit_oh58_cpg",
        eye: oh58_point(-0.36, 1.10, 1.45),
    }),
    console: None,
    flight: FlightConstants::oh58,
};

/// A point of the AH-64 model (tools/models/apache.py, as `ah1z_point`: its origin on the ground
/// under the rotor hub, the fuselage 5 degrees nose up on its wheels) in the aircraft frame.
const fn ah64_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.38;
    model_point(AH64_LIFT, x * K, z * K, -y * K)
}

/// The AH-64's model origin is on the ground under its wheels.
const AH64_LIFT: f32 = 0.0;

static AH64: AircraftSpec = AircraftSpec {
    model: "aircraft_077",
    model_lift: AH64_LIFT,
    // The pilot's (rear, higher) seat: behind the post between the seats (y 2.23) and ahead of
    // the canopy's aft frame, the head under the roof (z 3.07), the sills (z 2.33) at the elbows.
    eye: ah64_point(0.0, 1.74, 2.78),
    cockpit_view: Some(CockpitView {
        // The canopy: open from inside; the hull drawn from inside round the tandem cockpits.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::Ah64, "cockpit_ah64"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: true,
    turret: true,
    pod: None,
    hmd: Hmd::Full,
    // The M230's muzzle under the gunner's seat.
    muzzle: Some(ah64_point(0.0, 3.98, 0.88)),
    sight: None,
    // The engines' exhausts behind the nacelles.
    exhaust: ah64_point(0.0, -2.6, 2.3),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    // The gunner's (front, lower) seat: 0.87 m behind the windshield's base (y 3.67, z 2.41),
    // the head under the roof (z 2.95), the sills (z 2.25).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::Ah64Cpg,
        model: "cockpit_ah64_cpg",
        eye: ah64_point(0.0, 2.80, 2.63),
    }),
    console: None,
    flight: FlightConstants::ah64,
};

/// A point of the CH-47 model (tools/models/chinook.py, as `uh60_point`: its origin on the ground
/// halfway between the rotors) in the aircraft frame.
const fn ch47_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.38;
    model_point(CH47_LIFT, x * K, z * K, -y * K)
}

/// The CH-47's model origin is on the ground under its wheels.
const CH47_LIFT: f32 = 0.0;

static CH47: AircraftSpec = AircraftSpec {
    model: "aircraft_049",
    model_lift: CH47_LIFT,
    // The pilot's (right) seat: behind the windshield (its base y 7.0, z 2.83; its top y 6.64)
    // beside the upper side windows (y 5.9..6.7, z 2.63..3.2), the head under the roof (z 3.66).
    eye: ch47_point(0.62, 6.10, 2.85),
    cockpit_view: Some(CockpitView {
        // The windshield, the chin, side and eyebrow windows: open from inside; the hull drawn
        // from inside round the cockpit.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::Ch47, "cockpit_ch47"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: crate::hud::modern::SCALE,
    vr_hud_scale: 2.0 * crate::hud::modern::SCALE,
    bomb_bay: false,
    helicopter: true,
    turret: false,
    sight: None,
    pod: None,
    hmd: Hmd::None,
    muzzle: None,
    // The engines' exhausts on the aft pylon's sides.
    exhaust: ch47_point(0.0, -6.2, 3.4),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::ch47,
};

/// The Tornado's wheels are 1.90 m below its model origin (tools/models/aircraft.py
/// `TORNADO_GROUND`).
const TORNADO_LIFT: f32 = 1.90;
/// A point of the Tornado's builder (tools/models/aircraft.py `tornado`: metres, x right, y
/// forward, z up) in the aircraft frame: the model is centred on its length, 0.285 m behind
/// the builder's origin (the fin's tip overhangs the nozzles).
const fn tornado_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(TORNADO_LIFT, x * K, z * K, -(y + 0.285) * K)
}

static TORNADO: AircraftSpec = AircraftSpec {
    model: "aircraft_045",
    model_lift: TORNADO_LIFT,
    // The pilot's (front) seat under the canopy (y 1.4..6.15 m, sill z 0.5, top 1.30 m), 0.3 m
    // under its top where the windscreen's ramp still stands over the HUD ahead of him
    // (tools/models/build_cockpit_tornado.py `PILOT_EYE`).
    eye: tornado_point(0.0, 3.75, 0.95),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Round both seats (the weapon systems officer's is 1.4 m aft), inside the canopy's
        // glass.
        cut: (Vec3::new(-0.45, -1.15, -0.95), Vec3::new(0.45, 0.40, 2.25)),
        two_sided: false,
        // The outer wings.
        parts: true,
    }),
    cockpit: (PanelStyle::Tornado, "cockpit_tornado"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // As the F-16's: the symbology (about 920 x 470 canvas pixels) inside the combiner of the
    // same angular size (x +-0.18, z -0.105 .. 0.095 at 0.80 m in front of the eye,
    // tools/models/build_cockpit_tornado.py).
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    muzzle: None,
    // Between the two nozzles.
    sight: None,
    exhaust: tornado_point(0.0, -7.35, -0.10),
    nozzles: &[tornado_point(0.52, -7.35, -0.10), tornado_point(-0.52, -7.35, -0.10)],
    nozzle_radius: 0.38,
    nozzle_rect: None,
    swing_wing: true,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The weapon systems officer's (rear) seat: 1.4 m aft of the pilot's and a little higher
    // (tools/models/build_cockpit_tornado.py `--seat wso`).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::TornadoWso,
        model: "cockpit_tornado_wso",
        eye: tornado_point(0.0, 2.35, 1.00),
    }),
    console: None,
    flight: FlightConstants::tornado,
};

/// The F-111's wheels are 1.53 m below its model origin (tools/models/aircraft.py
/// `F111_GROUND`).
const F111_LIFT: f32 = 1.53;
/// A point of the F-111's builder (tools/models/aircraft.py `f111`: metres, x right, s aft of
/// the radome's tip, z up from it) in the aircraft frame: the model is centred on its length,
/// its middle 10.825 m behind the radome's tip.
const fn f111_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F111_LIFT, x * K, z * K, -(10.825 - s) * K)
}

/// The F-111F Aardvark: the pilot in the left of its two side-by-side seats, the weapon systems
/// officer in the right one, swing wings, the terrain following radar, no gun (the Pave Tack
/// pod's cradle fills the weapons bay).
static F111: AircraftSpec = AircraftSpec {
    model: "aircraft_029",
    model_lift: F111_LIFT,
    // The left seat under the hatches (s 5.95..7.0 m, half width 0.77 m, the glass 1.59 m up
    // over the seat), 0.35 m under the glass and 0.19 m over the sill: low and far enough aft
    // for the HUD's combiner to stand under the shallow windscreen ahead
    // (tools/models/build_cockpit_f111.py `PILOT_EYE`).
    eye: f111_point(-0.36, 6.35, 1.24),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Round both seats (the weapon systems officer's is 0.72 m to the right) from the
        // windscreen's foot to the hatches' rear frame.
        cut: (Vec3::new(-0.40, -1.07, -1.65), Vec3::new(1.12, 0.38, 0.70)),
        two_sided: false,
        // The outer wings.
        parts: true,
    }),
    cockpit: (PanelStyle::F111, "cockpit_f111"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The symbology (about 920 x 470 canvas pixels) inside the combiner (x +-0.15, z -0.115 ..
    // 0.08 at 0.72 m in front of the eye, tools/models/build_cockpit_f111.py): a little
    // smaller than the F-16's, the combiner as high as the windscreen lets it stand.
    hud_scale: 2200.0,
    vr_hud_scale: 2200.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    // No gun.
    muzzle: None,
    sight: None,
    // Between the two nozzles.
    exhaust: f111_point(0.0, 20.95, 0.20),
    nozzles: &[f111_point(0.815, 20.95, 0.20), f111_point(-0.815, 20.95, 0.20)],
    nozzle_radius: 0.42,
    nozzle_rect: None,
    swing_wing: true,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The weapon systems officer's (right) seat: 0.72 m right of the pilot's
    // (tools/models/build_cockpit_f111.py `--seat wso`).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::F111Wso,
        model: "cockpit_f111_wso",
        eye: f111_point(0.36, 6.35, 1.24),
    }),
    console: None,
    flight: FlightConstants::f111,
};

/// The F-4E's wheels are 1.54 m below its model origin (tools/models/aircraft.py `F4_GROUND`).
const F4_LIFT: f32 = 1.54;
/// A point of the F-4E's builder (tools/models/aircraft.py `f4e`: metres, x right, s aft of
/// the radome's tip, z up from it) in the aircraft frame: the model is centred on its length,
/// its middle 8.975 m behind the radome's tip.
const fn f4_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F4_LIFT, x * K, z * K, -(8.975 - s) * K)
}

static F4E: AircraftSpec = AircraftSpec {
    model: "aircraft_008",
    model_lift: F4_LIFT,
    // The front seat under its clamshell canopy (s 4.31..5.66 m, sill z 1.10..1.40, top
    // 1.49..1.79): 0.33 m under the glass; the windscreen's bow 0.43 m ahead at its sills, its
    // top 0.17 m over the eye.
    eye: f4_point(0.0, 4.70, 1.30),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Round both seats (the weapon systems officer's is 1.5 m aft), inside the canopies
        // (half width 0.48 m), from the glare shield's front (s 3.80) back.
        cut: (Vec3::new(-0.45, -1.03, -0.90), Vec3::new(0.45, 0.57, 2.40)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::F4e, "cockpit_f4e"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The lead computing sight's reticle (`hud::lcoss`, in mils: the canvas is angular) on its
    // small combiner on the glare shield (x +-0.088, z -0.100 .. 0.040 at 0.72 m in front of
    // the eye, tools/models/build_cockpit_f4e.py `HUD_GLASS`), caged in the windscreen's oval
    // front pane: the canvas holds the reticle's whole travel at this scale.
    hud_scale: 1300.0,
    vr_hud_scale: 1300.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    // The Pave Spike's head at the front of the left forward Sparrow well (station 3).
    pod: Some(f4_point(-0.68, 7.60, -0.42)),
    hmd: Hmd::None,
    // The M61's muzzle at the front of the gun fairing under the radome.
    muzzle: Some(f4_point(0.0, 0.965, -0.43)),
    sight: None,
    // Between the two nozzles under the tail.
    exhaust: f4_point(0.0, 14.72, 0.28),
    nozzles: &[f4_point(0.63, 14.72, 0.28), f4_point(-0.63, 14.72, 0.28)],
    nozzle_radius: 0.46,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The weapon systems officer's (rear) seat under his own canopy (s 5.75..6.70 m, sill z
    // 1.41..1.59, top 1.79..1.81): 0.23 m under the glass.
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::F4eWso,
        model: "cockpit_f4e_wso",
        eye: f4_point(0.0, 6.20, 1.58),
    }),
    console: None,
    flight: FlightConstants::f4e,
};

/// The F-15E's wheels are 1.92 m below its model origin (tools/models/aircraft.py `F15_GROUND`).
const F15E_LIFT: f32 = 1.92;
/// A point of the F-15E's builder (tools/models/aircraft.py `f15(strike=True)`: metres, x right,
/// s aft of the radome's tip, z up from it) in the aircraft frame: the model is centred on its
/// length, its middle 9.695 m behind the radome's tip.
const fn f15e_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F15E_LIFT, x * K, z * K, -(9.695 - s) * K)
}

static F15E: AircraftSpec = AircraftSpec {
    model: "aircraft_034",
    model_lift: F15E_LIFT,
    // The pilot under the two-seat canopy (`F15E_CANOPY`: the windscreen's bow at s 4.15, top
    // 1.83 over the seat, sill z 1.07): 0.55 m behind the bow's top as in the DCS F-15E's eye
    // view (tools/models/build_cockpit_f15e.py), 0.38 m under the glass.
    eye: f15e_point(0.0, 4.70, 1.45),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Round both seats (the weapon systems officer's is 1.8 m aft), inside the canopy
        // (half width 0.47 m: its frames and glass too, the cockpit has its own), from the
        // glare shield's middle (s 4.10) back to the canopy's back edge.
        cut: (Vec3::new(-0.50, -1.10, -0.60), Vec3::new(0.50, 0.57, 2.85)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::F15e, "cockpit_f15e"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: 2200.0,
    vr_hud_scale: 2200.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    // The LANTIRN targeting pod's head at the nose of the pod under the left intake
    // (`F15E_TGP`).
    pod: Some(f15e_point(-1.15, 6.55, -0.66)),
    hmd: Hmd::None,
    // The M61's port in the right wing root, over the intake.
    muzzle: Some(f15e_point(1.85, 8.90, 0.85)),
    sight: None,
    // Between the two nozzles (`F15_ENGINE`, their exits at s 17.90).
    exhaust: f15e_point(0.0, 17.90, 0.22),
    nozzles: &[f15e_point(0.69, 17.90, 0.22), f15e_point(-0.69, 17.90, 0.22)],
    nozzle_radius: 0.44,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The weapon systems officer's seat 0.55 m behind the arch between the seats (s 5.75,
    // `tools/models/build_cockpit_f15e_wso.py`): the canopy's top 1.90 over him, 0.38 m above
    // the eye.
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::F15eWso,
        model: "cockpit_f15e_wso",
        eye: f15e_point(0.0, 6.30, 1.52),
    }),
    console: None,
    flight: FlightConstants::f15e,
};

/// The A-10's wheels are 2.06 m below its model origin (tools/models/aircraft.py `A10_GROUND`).
const A10_LIFT: f32 = 2.06;
/// A point of the A-10's builder (tools/models/aircraft.py `a10`: metres, x right, y forward, z
/// up) in the aircraft frame: the model is centred on its length, 0.13 m ahead of the builder's
/// origin.
const fn a10_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(A10_LIFT, x * K, z * K, -(y - 0.13) * K)
}

static A10: AircraftSpec = AircraftSpec {
    model: "aircraft_032",
    model_lift: A10_LIFT,
    // Under the bubble canopy (y 3.05..6.66 m, sill z 0.95, top 1.63 m), 0.38 m under its top.
    eye: a10_point(0.0, 4.55, 1.25),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.50, -1.15, -0.85), Vec3::new(0.50, 0.40, 0.80)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::A10, "cockpit_a10"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The F-16's, scaled to the taller combiner (x +-0.17, z -0.13 .. 0.11 at 0.70 m in front
    // of the eye, tools/models/build_cockpit_a10.py).
    hud_scale: 1700.0,
    vr_hud_scale: 1900.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    // The GAU-8's muzzle under the nose.
    muzzle: Some(a10_point(0.0, 8.36, -0.42)),
    // Between the two engines.
    sight: None,
    exhaust: a10_point(0.0, -5.0, 0.80),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::a10,
};

/// The AV-8B's wheels are 1.56 m below its model origin (tools/models/aircraft.py
/// `HARRIER_GROUND`), on the ground line of its nose-up attitude.
const HARRIER_LIFT: f32 = 1.56;
/// A point of the AV-8B's builder (tools/models/aircraft.py `harrier`: metres, x right, y
/// forward, z up) in the aircraft frame: the model is centred on its length at the builder's
/// origin.
const fn harrier_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(HARRIER_LIFT, x * K, z * K, -y * K)
}

static AV8B: AircraftSpec = AircraftSpec {
    model: "aircraft_047",
    model_lift: HARRIER_LIFT,
    // Under the raised bubble (y 3.15..5.9 m, sill z 0.57, top 1.27 m over the eye), 0.27 m
    // under its top.
    eye: harrier_point(0.0, 4.30, 1.00),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.52, -1.15, -0.97), Vec3::new(0.52, 0.40, 0.80)),
        two_sided: false,
        // The front nozzles show beside the intakes.
        parts: true,
    }),
    cockpit: (PanelStyle::Av8b, "cockpit_av8b"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // As the F-16's: the symbology inside the combiner of about the same angular size (x
    // +-0.15, z -0.13 .. 0.075 at 0.66 m in front of the eye, tools/models/build_cockpit_av8b.py).
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    // The GAU-12 in the left pod.
    muzzle: Some(harrier_point(-0.38, 2.95, -0.85)),
    // Between the hot rear nozzles.
    sight: None,
    exhaust: harrier_point(0.0, -1.10, -0.35),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: true,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::av8b,
};

/// The F-35C's wheels are 2.45 m below its model origin (tools/models/aircraft.py `F35_LIFT`:
/// the origin at the nose tip's height).
const F35C_LIFT: f32 = 2.45;
/// A point of the F-35C's builder (tools/models/aircraft.py `f35c`: metres, x right, s aft of the
/// nose, z up from the nose tip) in the aircraft frame: the model is centred on its length, its
/// middle 7.868 m behind the nose.
const fn f35c_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F35C_LIFT, x * K, z * K, -(7.8684 - s) * K)
}

static F35C: AircraftSpec = AircraftSpec {
    model: "aircraft_037",
    model_lift: F35C_LIFT,
    // Under the one-piece canopy (s 1.9..4.8 m, its top 1.29 m above the nose tip at s 3.2..3.6),
    // 0.30 m under its top.
    eye: f35c_point(0.0, 3.75, 0.98),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.45, -1.15, -1.25), Vec3::new(0.45, 0.40, 0.80)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::F35c, "cockpit_f35c"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: true,
    helicopter: false,
    turret: false,
    // The EOTS under the nose.
    pod: Some(f35c_point(0.0, 1.75, -0.45)),
    hmd: Hmd::Hmds,
    // The 25 mm gun pod on the centreline (the F-35C has no gun of its own).
    muzzle: Some(f35c_point(0.0, 6.4, -1.0)),
    sight: None,
    exhaust: f35c_point(0.0, 13.55, -0.11),
    nozzles: &[f35c_point(0.0, 13.55, -0.11)],
    nozzle_radius: 0.46,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::f35c,
};

/// The Rafale's wheels are 2.718 m below its model origin (tools/models/aircraft.py
/// `RAFALE_LIFT`: the origin at the fuselage's middle). (A measured height, not e.)
#[allow(clippy::approx_constant)]
const RAFALE_LIFT: f32 = 2.718;
/// A point of the Rafale's builder (tools/models/aircraft.py `rafale`: metres, x right, s aft
/// of the nose, z up from the fuselage's middle) in the aircraft frame: the model is centred
/// on its length, its middle 7.672 m behind the nose.
const fn rafale_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(RAFALE_LIFT, x * K, z * K, -(7.6717 - s) * K)
}

static RAFALE: AircraftSpec = AircraftSpec {
    model: "aircraft_200",
    model_lift: RAFALE_LIFT,
    // Under the canopy (its front seat's glass s 2.3..4.7 m, its top 1.03..1.09 m), a head's length in front of the
    // cockpit model's head rest (tools/models/rafale_source.py `COCKPIT_EYE`).
    eye: rafale_point(0.0, 4.04, 0.88),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.50, -1.10, -1.45), Vec3::new(0.50, 0.45, 2.00)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::Rafale, "cockpit_rafale"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    // The Damocles pod on the right forward fuselage station, under the intake.
    pod: Some(rafale_point(0.55, 5.6, -1.35)),
    hmd: Hmd::None,
    // The 30 mm GIAT 30M791 in the right wing root, by the intake.
    muzzle: Some(rafale_point(0.95, 6.6, -0.25)),
    sight: None,
    // The nozzles' exits (tools/models/rafale_source.py `nozzle_exits` prints them).
    exhaust: rafale_point(0.0, 15.15, -0.257),
    nozzles: &[rafale_point(0.984, 15.15, -0.257), rafale_point(-0.984, 15.15, -0.257)],
    nozzle_radius: 0.44,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::rafale,
};

/// The Typhoon's wheels are 2.302 m below its model origin (tools/models/aircraft.py
/// `TYPHOON_LIFT`: the origin at the nose tip's height).
const TYPHOON_LIFT: f32 = 2.3018;
/// A point of the Typhoon's builder (tools/models/aircraft.py `typhoon`: metres, x right, s aft
/// of the nose, z up from the nose tip) in the aircraft frame: the model is centred on its
/// length, its middle 7.98 m behind the nose.
const fn typhoon_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(TYPHOON_LIFT, x * K, z * K, -(7.98 - s) * K)
}

static TYPHOON: AircraftSpec = AircraftSpec {
    model: "aircraft_205",
    model_lift: TYPHOON_LIFT,
    // Under the canopy (its glass s 2.75..6.61 m, its top 1.51 m at s 5.25), where the cockpit
    // model's pilot looks through the HUD (tools/models/typhoon_source.py `COCKPIT_EYE`).
    eye: typhoon_point(0.0, 4.577, 1.218),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.55, -1.10, -1.45), Vec3::new(0.55, 0.60, 2.20)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::Typhoon, "cockpit_typhoon"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    // The Litening pod under the fuselage, right of the centreline.
    pod: Some(typhoon_point(0.30, 7.6, -1.05)),
    // The Striker helmet: its symbols where the pilot looks, the HUD in front.
    hmd: Hmd::Full,
    // The 27 mm Mauser BK-27 in the right wing root.
    muzzle: Some(typhoon_point(0.97, 5.9, -0.35)),
    sight: None,
    // The nozzles' exits: the rings at the tail's end of typhoon.blend's airframe (x 0.194..0.774,
    // z -0.263..0.316 each side), the plume inside their inner lip.
    exhaust: typhoon_point(0.0, 15.96, 0.027),
    nozzles: &[typhoon_point(0.484, 15.96, 0.027), typhoon_point(-0.484, 15.96, 0.027)],
    nozzle_radius: 0.25,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::typhoon,
};

/// The F-22A's wheels are 2.05 m below its model origin (tools/models/aircraft.py `F22_GROUND`).
const F22_LIFT: f32 = 2.05;
/// A point of the F-22A's builder (tools/models/aircraft.py `f22`: metres, x right, s aft of the
/// nose, z up) in the aircraft frame: the model is centred on its length, its middle 9.335 m
/// behind the nose.
const fn f22_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F22_LIFT, x * K, z * K, -(9.335 - s) * K)
}

static F22: AircraftSpec = AircraftSpec {
    model: "aircraft_075",
    model_lift: F22_LIFT,
    // Under the bubble (s 2.6..5.45 m, sill z 0.42..0.92, top 1.22 m), 0.30 m under its top.
    eye: f22_point(0.0, 4.35, 0.92),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.45, -1.15, -1.25), Vec3::new(0.45, 0.40, 0.80)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::F22, "cockpit_f22"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // As the F-16's: the symbology inside the combiner of about the same angular size (x +-0.16,
    // z -0.14 .. 0.08 at 0.66 m in front of the eye, tools/models/build_cockpit_f22.py).
    hud_scale: 2080.0,
    vr_hud_scale: 2080.0,
    bomb_bay: true,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    // The M61 above the right intake, ahead of the wing root.
    muzzle: Some(f22_point(1.55, 7.9, 0.15)),
    sight: None,
    // Between the two 2D nozzles.
    exhaust: f22_point(0.0, 17.7, -0.17),
    nozzles: &[f22_point(0.62, 17.7, -0.17), f22_point(-0.62, 17.7, -0.17)],
    nozzle_radius: 0.35,
    // The exhaust's glow (tools/models/aircraft.py `f22`, its `_s13v1` flames).
    nozzle_rect: Some(Vec2::new(0.40, 0.16)),
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::f22,
};

/// The F/A-18E's wheels are 1.80 m below its model origin (tools/models/aircraft.py
/// `FA18E_GROUND`).
const FA18E_LIFT: f32 = 1.80;
/// A point of the F/A-18E's builder (tools/models/aircraft.py `fa18e`: metres, x right, s aft
/// of the nose, z up from the nose tip) in the aircraft frame: the model is centred on its
/// length, its middle 9.085 m behind the nose.
const fn fa18e_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(FA18E_LIFT, x * K, z * K, -(9.085 - s) * K)
}

static FA18E: AircraftSpec = AircraftSpec {
    model: "aircraft_079",
    model_lift: FA18E_LIFT,
    // Under the bubble (s 3.2..6.4 m, sill z 0.93..1.00, top 1.59 m), 0.34 m under its top.
    eye: fa18e_point(0.0, 5.00, 1.25),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::new(-0.45, -1.10, -1.05), Vec3::new(0.45, 0.40, 0.70)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::Fa18e, "cockpit_fa18e"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The symbology inside the combiner (x +-0.115, z -0.115 .. 0.055 at 0.53 m in front of the
    // eye, tools/models/build_cockpit_fa18e.py): the F-22's scaled by the tangents.
    hud_scale: 2300.0,
    vr_hud_scale: 2300.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::Hmcs,
    // The M61 in the nose's top, ahead of the windscreen.
    muzzle: Some(fa18e_point(0.0, 1.0, 0.42)),
    sight: None,
    // Between the two nozzles.
    exhaust: fa18e_point(0.0, 17.3, 0.24),
    nozzles: &[fa18e_point(0.55, 17.3, 0.24), fa18e_point(-0.55, 17.3, 0.24)],
    nozzle_radius: 0.36,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::fa18e,
};

/// The EA-18G Growler: the F/A-18E's airframe with the two-seat canopy (tools/models/aircraft.py
/// `fa18e(growler=True)`, centred as the E), no gun, the pilot's cockpit the E's.
static EA18G: AircraftSpec = AircraftSpec {
    model: "aircraft_081",
    model_lift: FA18E_LIFT,
    // Under the bubble (s 3.2..6.4 m, sill z 0.93..1.00, top 1.59 m), 0.34 m under its top.
    eye: fa18e_point(0.0, 5.00, 1.25),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Over both cockpits: the back seat's 1.95 m behind the front one.
        cut: (Vec3::new(-0.45, -1.10, -1.05), Vec3::new(0.45, 0.40, 2.60)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::Fa18e, "cockpit_fa18e"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The symbology inside the combiner (x +-0.115, z -0.115 .. 0.055 at 0.53 m in front of the
    // eye, tools/models/build_cockpit_fa18e.py): the F-22's scaled by the tangents.
    hud_scale: 2300.0,
    vr_hud_scale: 2300.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::Hmcs,
    // No gun.
    muzzle: None,
    sight: None,
    // Between the two nozzles.
    exhaust: fa18e_point(0.0, 17.3, 0.24),
    nozzles: &[fa18e_point(0.55, 17.3, 0.24), fa18e_point(-0.55, 17.3, 0.24)],
    nozzle_radius: 0.36,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The electronic warfare officer's (rear) seat under the two-seat canopy (`EA18G_CANOPY`, s
    // 5.70..8.00, top 1.57 m), behind the pilot's (tools/models/build_cockpit_ea18g_ewo.py).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::Ea18gEwo,
        model: "cockpit_ea18g_ewo",
        eye: fa18e_point(0.0, 6.95, 1.18),
    }),
    console: None,
    flight: FlightConstants::fa18e,
};

/// The A-6's wheels are 1.95 m below its model origin (tools/models/aircraft.py `A6_GROUND`).
const A6_LIFT: f32 = 1.95;
/// A point of the A-6's builder (tools/models/aircraft.py `a6`: metres, x right, s aft of the
/// nose, z up from the nose tip) in the aircraft frame: the model is centred on its length, its
/// middle 8.19 m behind the nose.
const fn a6_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(A6_LIFT, x * K, z * K, -(8.19 - s) * K)
}

/// The A-6C Intruder: the pilot in the left of its two side-by-side seats, the
/// bombardier/navigator in the right one, no gun, no afterburner.
static A6: AircraftSpec = AircraftSpec {
    model: "aircraft_027",
    model_lift: A6_LIFT,
    // The left seat under the wide canopy (s 1.9..4.05 m, half width about 0.85 m, top z 1.72
    // m here), 0.37 m under its top.
    eye: a6_point(-0.36, 3.05, 1.35),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Round both seats: the bombardier/navigator's is 0.72 m to the right, 0.15 m aft.
        cut: (Vec3::new(-0.50, -1.15, -1.05), Vec3::new(1.22, 0.40, 0.95)),
        two_sided: false,
        parts: false,
    }),
    cockpit: (PanelStyle::A6, "cockpit_a6"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The optical sight's small reflector plate (tools/models/build_cockpit_a6.py).
    hud_scale: 1700.0,
    vr_hud_scale: 1900.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    // No gun.
    muzzle: None,
    sight: None,
    // Between the two exhausts on the fuselage's sides, under the wing's trailing edge.
    exhaust: a6_point(0.0, 9.3, -0.25),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The bombardier/navigator's (right) seat: 0.72 m right of the pilot's, 0.15 m aft of it
    // and 0.05 m lower (tools/models/build_cockpit_a6.py `--seat right`).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::A6Bn,
        model: "cockpit_a6_bn",
        eye: a6_point(0.36, 3.20, 1.30),
    }),
    console: None,
    flight: FlightConstants::a6,
};

/// The F-14's wheels are 1.80 m below its model origin (tools/models/aircraft.py `F14_GROUND`).
const F14_LIFT: f32 = 1.80;
/// A point of the F-14's builder (tools/models/aircraft.py `f14`: metres, x right, s aft of the
/// radome's tip, z up from it) in the aircraft frame: the model is centred on its length, its
/// middle 9.265 m behind the radome's tip.
const fn f14_point(x: f32, s: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(F14_LIFT, x * K, z * K, -(9.265 - s) * K)
}

/// The F-14's television camera set, in its pod under the nose.
pub const F14_TCS: Vec3 = f14_point(0.0, 2.2, -0.75);

/// The F-14B Tomcat: the pilot in the front of its two tandem seats, the radar intercept officer
/// in the back one, swing wings, an M61 on the left of the nose.
static F14: AircraftSpec = AircraftSpec {
    model: "aircraft_005",
    model_lift: F14_LIFT,
    // The front seat under the one-piece canopy (s 3.88..7.55 m, sill z 0.97, top 1.79 m), 0.40
    // m under its top.
    eye: f14_point(0.0, 4.75, 1.36),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        // Round both seats (the radar intercept officer's is 1.6 m aft), inside the canopy's
        // glass (half width 0.51 m).
        cut: (Vec3::new(-0.45, -1.15, -0.90), Vec3::new(0.45, 0.40, 2.40)),
        two_sided: false,
        // The outer wings.
        parts: true,
    }),
    cockpit: (PanelStyle::F14, "cockpit_f14"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The combiner on the glare shield is as wide as the oval front pane
    // (tools/models/build_cockpit_f14.py `HUD_*`): `hud::vdig`'s symbols (300 px either side)
    // fit it from the 2D camera's leaned eye, and from the seat's in VR.
    hud_scale: 1700.0,
    vr_hud_scale: 2450.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    // The LANTIRN's turret at the front of its pod on the right glove pylon (station 8B).
    pod: Some(f14_point(2.85, 8.30, 0.05)),
    hmd: Hmd::None,
    // The M61's muzzle low on the left of the nose, ahead of the windscreen.
    muzzle: Some(f14_point(-0.62, 3.30, -0.30)),
    sight: None,
    // Between the two nozzles.
    exhaust: f14_point(0.0, 18.10, -0.28),
    nozzles: &[f14_point(1.24, 18.10, -0.28), f14_point(-1.24, 18.10, -0.28)],
    nozzle_radius: 0.34,
    nozzle_rect: None,
    swing_wing: true,
    vtol: false,
    ground_radar: true,
    asw: false,
    // The radar intercept officer's (rear) seat: 1.6 m aft of the pilot's and a little higher
    // (tools/models/build_cockpit_f14.py `--seat rio`).
    gunner_seat: Some(CrewSeat {
        style: PanelStyle::F14Rio,
        model: "cockpit_f14_rio",
        eye: f14_point(0.0, 6.35, 1.42),
    }),
    console: None,
    flight: FlightConstants::f14b,
};

/// The C-5's wheels are 5.72 m below its model origin (tools/models/aircraft.py `C5_GROUND`).
const C5_LIFT: f32 = 5.72;
/// A point of the C-5's builder (tools/models/aircraft.py `c5`: metres, x right, y forward from
/// the middle, z up from the fuselage's axis) in the aircraft frame: the model is centred on its
/// length, 0.04 m behind the builder's origin.
const fn c5_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(C5_LIFT, x * K, z * K, -(y + 0.04) * K)
}
/// The C-5's four engines' exits (tools/models/aircraft.py `C5_ENGINES`: the core's plug 7.4 m
/// behind the intake).
const C5_EXITS: [Vec3; 4] = [
    c5_point(-18.70, 4.20, -1.38),
    c5_point(-11.95, 7.85, -0.69),
    c5_point(11.95, 7.85, -0.69),
    c5_point(18.70, 4.20, -1.38),
];

static C5: AircraftSpec = AircraftSpec {
    model: "aircraft_030",
    model_lift: C5_LIFT,
    // The pilot's (left) seat on the flight deck: behind the windscreen's band (z 2.58..3.26,
    // its centre pane at y 32.2..33.3), its middle at eye height, under the roof (z 3.7).
    eye: c5_point(-0.62, 31.55, 2.92),
    cockpit_view: Some(CockpitView {
        // The windscreen: open from inside; the nose drawn from inside round the flight deck,
        // its skin the windscreen's frame.
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: false,
    }),
    cockpit: (PanelStyle::C5, "cockpit_c5"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // As the A-10's: the symbology inside the overhead HUD's combiner of about the same angular
    // size (x +-0.075, z -0.065 .. 0.045 at 0.32 m in front of the eye,
    // tools/models/build_cockpit_c5.py).
    hud_scale: 1700.0,
    vr_hud_scale: 1900.0,
    // The cargo inside, airdrop pallets going over the ramp (its "bay" doors).
    bomb_bay: true,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    muzzle: None,
    sight: None,
    // Behind the wing between the inner engines.
    exhaust: c5_point(0.0, 6.0, -0.7),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::c5,
};

/// The AC-130's wheels are 2.74 m below its model origin (tools/models/c130.py `GROUND`).
const C130_LIFT: f32 = 2.74;
/// A point of the AC-130's builder (tools/models/c130.py: metres, x right, y forward (14.8 m
/// minus the station aft of the nose), z up from the fuselage's centre line) in the aircraft
/// frame: the model is centred on its length, 0.255 m ahead of the builder's origin.
const fn c130_point(x: f32, y: f32, z: f32) -> Vec3 {
    const K: f32 = 16.384;
    model_point(C130_LIFT, x * K, z * K, -(y - 0.255) * K)
}
/// The AC-130's four exhausts on the nacelles' outboard flanks (c130.py `nacelle`).
const C130_EXITS: [Vec3; 4] = [
    c130_point(-10.5, 1.85, 1.7),
    c130_point(-5.75, 1.85, 1.6),
    c130_point(5.75, 1.85, 1.6),
    c130_point(10.5, 1.85, 1.7),
];
/// The AC-130's side guns' muzzles (c130.py `gun_muzzle`): the 40 mm, the 105 mm. The sim
/// fires its shells from the same points ([`stealth_sim::gunship::MUZZLE`]).
pub const C130_MUZZLES: [Vec3; 2] =
    [c130_point(-3.05, -2.895, -0.91), c130_point(-3.10, -4.945, -0.58)];
/// The guns' barrels point out of the left side, 20 degrees down (aircraft frame).
pub const C130_BARREL: Vec3 = Vec3::new(-0.9397, -0.3420, 0.0);

static AC130: AircraftSpec = AircraftSpec {
    model: "aircraft_076",
    model_lift: C130_LIFT,
    // The pilot's (left) seat: behind the windscreen (its panes z 0.66..1.24 at stations
    // 1.0..1.6), level with the side windows, under the eyebrow windows.
    eye: c130_point(-0.62, 12.5, 0.95),
    cockpit_view: Some(CockpitView {
        canopy_colours: &[144, 145],
        cut: (Vec3::ZERO, Vec3::ZERO),
        two_sided: true,
        parts: true,
    }),
    cockpit: (PanelStyle::C130, "cockpit_c130"),
    cockpit_size: 1.0,
    vr_scale: 1.25 * 0.7,
    vr_eye_height: None,
    // The overhead HUD's combiner as the C-5's (tools/models/build_cockpit_c130.py).
    hud_scale: 1700.0,
    vr_hud_scale: 1900.0,
    bomb_bay: false,
    helicopter: false,
    turret: false,
    pod: None,
    hmd: Hmd::None,
    muzzle: None,
    sight: None,
    // Behind the wing between the inner engines.
    exhaust: c130_point(0.0, 1.0, 1.0),
    nozzles: &[],
    nozzle_radius: 0.0,
    nozzle_rect: None,
    swing_wing: false,
    vtol: false,
    ground_radar: false,
    asw: false,
    gunner_seat: None,
    console: None,
    flight: FlightConstants::c130,
};

/// The F-117A's exhaust slots: the middle of each, along the foot of the rear deck's wall
/// (tools/models/f117.py `EXHAUST_S`, `EXHAUST_X`; the slot runs from 0.6 to 2.3 m out).
const F117_EXITS: [Vec3; 2] =
    [Vec3::new(-1.45, F117_LIFT + 0.57, 5.3), Vec3::new(1.45, F117_LIFT + 0.57, 5.3)];
/// The A-10's two engines' exits high on the rear fuselage (tools/models/aircraft.py
/// `A10_ENGINE`, the nacelles end at y -5.02).
const A10_EXITS: [Vec3; 2] = [a10_point(-1.44, -5.02, 0.80), a10_point(1.44, -5.02, 0.80)];
/// The A-6's tailpipes' exits on the fuselage's sides (tools/models/aircraft.py `A6_EXHAUST`).
const A6_EXITS: [Vec3; 2] = [a6_point(-0.77, 9.30, -0.27), a6_point(0.77, 9.30, -0.27)];
/// The AV-8B's hot rear nozzles' exits pointing aft (`_part3`, `_part4`).
const HARRIER_EXITS: [Vec3; 2] =
    [harrier_point(-0.94, -1.05, -0.28), harrier_point(0.94, -1.05, -0.28)];

/// Where a flown aircraft's engines exhaust (aircraft frame, m): the afterburning jets' nozzles,
/// the others' exits; none for the helicopters.
pub fn engine_exits(kind: AircraftKind) -> &'static [Vec3] {
    match kind {
        AircraftKind::C5 => &C5_EXITS,
        AircraftKind::AC130 => &C130_EXITS,
        AircraftKind::F117 | AircraftKind::F117Retro => &F117_EXITS,
        AircraftKind::A10 => &A10_EXITS,
        AircraftKind::A6 => &A6_EXITS,
        AircraftKind::AV8B => &HARRIER_EXITS,
        _ => kind.spec().nozzles,
    }
}

/// Where an aircraft's contrails start (aircraft frame, m): behind each engine.
pub fn contrail_emitters(kind: AircraftKind) -> Vec<Vec3> {
    engine_exits(kind).to_vec()
}

/// Mirrored pairs of engine exits (model frame, m: x right, y up, z aft).
const fn pair(x: f32, y: f32, z: f32) -> [Vec3; 2] {
    [Vec3::new(-x, y, z), Vec3::new(x, y, z)]
}
const fn pairs(a: [Vec3; 2], b: [Vec3; 2]) -> [Vec3; 4] {
    [b[0], a[0], a[1], b[1]]
}
const fn single(y: f32, z: f32) -> [Vec3; 1] {
    [Vec3::new(0.0, y, z)]
}

/// The engine exits of the models only the AI flies (model frame, m), measured on the models
/// (tools/models/aircraft.py: their nozzles' `_exhaust` exits and afterburner flames).
fn ai_engine_exits(model: i32) -> &'static [Vec3] {
    match model {
        // MiG-25.
        0 => &const { pair(0.95, 0.10, 9.80) },
        // MiG-19.
        2 => &const { pair(0.29, 0.07, 5.21) },
        // F/A-18D and C.
        3 | 26 => &const { pair(0.40, 0.42, 7.87) },
        // Il-28.
        4 => &const { pair(3.0, 0.10, 3.18) },
        // An-72: over the wing.
        6 => &const { pair(3.2, 2.25, 0.92) },
        // MiG-23.
        7 => &const { single(0.15, 8.10) },
        // A-50 (and the E-767 drawn as one).
        9 => &const { pairs(pair(8.8, 0.6, 1.8), pair(15.5, 0.6, 6.3)) },
        // Yak-38: the lift/cruise engine's nozzles on the fuselage's sides.
        13 => &const { pair(1.15, -0.3, 2.0) },
        // Tu-95: the turboprops' nacelles.
        14 => &const { pairs(pair(6.8, 0.27, 8.04), pair(13.6, 0.73, 12.48)) },
        // MiG-29.
        16 => &const { pair(0.94, -0.22, 7.02) },
        // Su-22.
        17 => &const { single(0.58, 8.10) },
        // MiG-17.
        18 => &const { single(0.15, 5.36) },
        // Mirage F1.
        19 => &const { single(0.15, 7.80) },
        // F-5.
        20 => &const { pair(0.38, 0.05, 7.05) },
        // F-15C.
        21 => &const { pair(0.69, 0.22, 8.06) },
        // Su-27.
        22 => &const { pair(1.18, -0.17, 8.89) },
        // MiG-21.
        28 => &const { single(0.43, 6.0) },
        // Su-24.
        31 => &const { pair(0.62, -0.05, 10.05) },
        // Su-25.
        33 => &const { pair(0.90, -0.05, 4.60) },
        // A-4E.
        211 => &const { single(0.31, 5.40) },
        // Su-35, Su-33, Su-30.
        38 => &const { pair(1.18, -0.17, 8.35) },
        39 => &const { pair(1.18, -0.17, 9.28) },
        40 => &const { pair(1.18, -0.17, 8.79) },
        _ => &[],
    }
}

/// Where an aircraft model's engines exhaust, its contrails' start (model frame, m, round the
/// model's origin): a flyable type's as it has them, the AI-only models' from their table; none
/// for helicopters, drones and missiles.
pub fn model_engine_exits(model: i32) -> impl Iterator<Item = Vec3> {
    let flown = AircraftKind::ALL.into_iter().find(|k| k.spec().model_number() == model);
    let (exits, lift) = match flown {
        Some(k) => (engine_exits(k), k.spec().model_lift),
        None => (ai_engine_exits(model), 0.0),
    };
    exits.iter().map(move |&p| p - Vec3::Y * lift)
}

/// The wingtips (aircraft frame, m) of a flown jet, where their vortices trail from: the tips'
/// trailing edges as the models have them (a wingtip rail's or pod's end); a swing wing's (0
/// forward .. 1 back) turned back about its pivot. None for helicopters.
pub fn wingtips(kind: AircraftKind, sweep: f32) -> Option<[Vec3; 2]> {
    use AircraftKind::*;
    let spec = kind.spec();
    // The right tip (model frame), and a swing wing's pivot (x, z), with the wing forward.
    let (tip, pivot) = match kind {
        F117 | F117Retro => (Vec3::new(6.6, 0.27, 6.2), None),
        // The launch rail's end.
        F16 => (Vec3::new(4.8, 0.0, 3.2), None),
        F22 => (Vec3::new(6.78, -0.31, 4.2), None),
        // The launch rail's end, the Growler's pod's.
        FA18E => (Vec3::new(6.6, 0.38, 4.0), None),
        EA18G => (Vec3::new(6.8, 0.42, 4.6), None),
        // The drooped tips.
        A10 => (Vec3::new(8.7, 0.25, 1.35), None),
        A6 => (Vec3::new(8.1, 0.38, 1.05), None),
        AV8B => (Vec3::new(4.49, 0.08, 1.95), None),
        // The outer panels' tips (12 degrees of dihedral).
        F4E => (Vec3::new(5.87, 0.42, 4.6), None),
        // The raked tips.
        F15E => (Vec3::new(6.5, 0.58, 4.25), None),
        F35C => (Vec3::new(6.55, 0.06, 3.85), None),
        // The launch rail's end, the wingtip pod's.
        Rafale => (Vec3::new(5.1, -0.36, 5.6), None),
        Typhoon => (Vec3::new(5.4, -0.31, 5.5), None),
        // The outer wings' pivots (`_part1`).
        F14 => (Vec3::new(9.66, 0.62, 4.55), Some((2.345, 1.951))),
        Tornado => (Vec3::new(6.95, 0.30, 3.0), Some((1.55, 0.365))),
        F111 => (Vec3::new(9.5, 1.05, 4.05), Some((1.764, 1.375))),
        // The high wings.
        C5 => (Vec3::new(34.0, 0.29, 4.7), None),
        AC130 => (Vec3::new(20.2, 2.33, -0.8), None),
        UH60 | MH60R | AH1Z | AH64 | RAH66 | OH58 | CH47 | Humvee => return None,
    };
    let mut tip = tip;
    if let (Some((px, pz)), Some(w)) = (pivot, spec.flight().aero.swing_wing) {
        // The model turns the right wing's tip aft (+z) about up.
        let (s, c) = ((w.back - w.forward) * sweep.clamp(0.0, 1.0)).sin_cos();
        let (dx, dz) = (tip.x - px, tip.z - pz);
        tip.x = px + dx * c - dz * s;
        tip.z = pz + dx * s + dz * c;
    }
    let tip = tip + Vec3::Y * spec.model_lift;
    Some([Vec3::new(-tip.x, tip.y, tip.z), tip])
}

impl AircraftKind {
    /// Its engine can be started and shut down (`flight::start`): the menu offers a cold start.
    pub fn cold_startable(self) -> bool {
        self.spec().flight().start.is_some()
    }

    /// The stealth types (F-117A, F-22A, RAH-66) offer the RCS page on their MFDs.
    /// The cargo jet: its missions are airdrops and deliveries (`stealth_mission::airlift`).
    pub fn airlifter(self) -> bool {
        self == AircraftKind::C5
    }

    /// The AC-130: its side guns fire at where the targeting pod looks; its missions are
    /// close air support against columns (`stealth_mission::gunship`).
    pub fn spectre(self) -> bool {
        self == AircraftKind::AC130
    }

    /// The HMMWV M1151: a ground vehicle, its driver's seat and the gunner's turret.
    pub fn humvee(self) -> bool {
        self == AircraftKind::Humvee
    }

    /// The AH-64: an attack helicopter with a gunner's front cockpit.
    pub fn apache(self) -> bool {
        self == AircraftKind::AH64
    }

    /// The OH-58D: a scout helicopter with a gunner's left seat.
    pub fn kiowa(self) -> bool {
        self == AircraftKind::OH58
    }

    /// The MH-60R: the anti-submarine helicopter with the sensor operator's cabin console.
    pub fn seahawk(self) -> bool {
        self == AircraftKind::MH60R
    }

    /// The RAH-66: an armed scout helicopter with a gunner's rear cockpit.
    pub fn comanche(self) -> bool {
        self == AircraftKind::RAH66
    }

    /// It has a gunner's seat another player can sit in (multi-crew): the AC-130's console, the
    /// AH-64's front cockpit, the OH-58D's left seat, the RAH-66's rear one, the EA-18G's back
    /// seat, the A-6's right seat, the F-14's and the Tornado's back seats.
    pub fn crew_seat(self) -> bool {
        self.spectre()
            || self.humvee()
            || self.apache()
            || self.kiowa()
            || self.comanche()
            || self.seahawk()
            || matches!(
                self,
                AircraftKind::EA18G
                    | AircraftKind::A6
                    | AircraftKind::F14
                    | AircraftKind::Tornado
                    | AircraftKind::F111
                    | AircraftKind::F4E
                    | AircraftKind::F15E
            )
    }

    /// The Tornado's systems: the terrain following radar and its page, the weapon systems
    /// officer's seat with his own sensor of interest and shared buttons (`crate::tornado`),
    /// the low-level penetration under the radars. The F-111F and the F-15E (its LANTIRN
    /// navigation pod's radar) have them too.
    pub fn strike_systems(self) -> bool {
        matches!(
            self,
            AircraftKind::Tornado | AircraftKind::F111 | AircraftKind::F15E | AircraftKind::Rafale
        )
    }

    /// A weapon systems officer in the other seat as the Tornado's: his own sensor of interest,
    /// the crew's shared weapon buttons (`crate::tornado`), and his lock is the order for the AI
    /// pilot's bomb run (`crate::bomb_run`). The F-111F's, the F-4E's and the F-15E's.
    pub fn wso_systems(self) -> bool {
        matches!(
            self,
            AircraftKind::Tornado | AircraftKind::F111 | AircraftKind::F4E | AircraftKind::F15E
        )
    }

    /// The aircraft on the tactical data link (Link 16, the F-22's IFDL, the A-10C's SADL, the
    /// F-14's Link 4; the AV-8B and the RAH-66 too): they know which aircraft their side has
    /// identified as hostile (`stealth_sim::air_picture`), and their own interrogations go to
    /// it as every interrogator's do. The older ones know what they interrogate themselves.
    pub fn datalink(self) -> bool {
        matches!(
            self,
            AircraftKind::F16
                | AircraftKind::F15E
                | AircraftKind::F22
                | AircraftKind::F35C
                | AircraftKind::Rafale
                | AircraftKind::Typhoon
                | AircraftKind::FA18E
                | AircraftKind::EA18G
                | AircraftKind::A10
                | AircraftKind::Tornado
                | AircraftKind::F14
                | AircraftKind::AV8B
                | AircraftKind::RAH66
        )
    }

    pub fn rcs_page(self) -> bool {
        matches!(
            self,
            AircraftKind::F117
                | AircraftKind::F117Retro
                | AircraftKind::F22
                | AircraftKind::F35C
                | AircraftKind::RAH66
        )
    }

    /// The real F-117A's limits (the mission's Lockheed plane): two bays, no cannon, no
    /// air-to-air missiles, and its own, smaller radar return.
    pub fn lockheed(self) -> bool {
        self == AircraftKind::F117
    }

    pub const ALL: [AircraftKind; 27] = [
        AircraftKind::F117,
        AircraftKind::F117Retro,
        AircraftKind::F16,
        AircraftKind::F22,
        AircraftKind::F35C,
        AircraftKind::Rafale,
        AircraftKind::Typhoon,
        AircraftKind::FA18E,
        AircraftKind::EA18G,
        AircraftKind::F14,
        AircraftKind::A6,
        AircraftKind::F111,
        AircraftKind::F4E,
        AircraftKind::F15E,
        AircraftKind::Tornado,
        AircraftKind::A10,
        AircraftKind::AV8B,
        AircraftKind::UH60,
        AircraftKind::MH60R,
        AircraftKind::AH1Z,
        AircraftKind::AH64,
        AircraftKind::RAH66,
        AircraftKind::OH58,
        AircraftKind::CH47,
        AircraftKind::C5,
        AircraftKind::AC130,
        AircraftKind::Humvee,
    ];

    /// What another pilot flies.
    pub fn of_remote(p: &stealth_sim::net::RemotePilot) -> Self {
        if p.seahawk {
            AircraftKind::MH60R
        } else if p.comanche {
            AircraftKind::RAH66
        } else if p.kiowa {
            AircraftKind::OH58
        } else if p.chinook {
            AircraftKind::CH47
        } else if p.apache {
            AircraftKind::AH64
        } else if p.gunship {
            AircraftKind::AH1Z
        } else if p.helicopter {
            AircraftKind::UH60
        } else if p.aardvark {
            AircraftKind::F111
        } else if p.phantom {
            AircraftKind::F4E
        } else if p.strike_eagle {
            AircraftKind::F15E
        } else if p.tornado {
            AircraftKind::Tornado
        } else if p.a10 {
            AircraftKind::A10
        } else if p.harrier {
            AircraftKind::AV8B
        } else if p.raptor {
            AircraftKind::F22
        } else if p.lightning {
            AircraftKind::F35C
        } else if p.rafale {
            AircraftKind::Rafale
        } else if p.typhoon {
            AircraftKind::Typhoon
        } else if p.growler {
            AircraftKind::EA18G
        } else if p.hornet {
            AircraftKind::FA18E
        } else if p.intruder {
            AircraftKind::A6
        } else if p.tomcat {
            AircraftKind::F14
        } else if p.galaxy {
            AircraftKind::C5
        } else if p.spectre {
            AircraftKind::AC130
        } else if p.external_stores {
            AircraftKind::F16
        } else if p.lockheed {
            AircraftKind::F117
        } else {
            AircraftKind::F117Retro
        }
    }

    pub fn spec(self) -> &'static AircraftSpec {
        match self {
            AircraftKind::F117 => &F117,
            AircraftKind::F117Retro => &F117_RETRO,
            AircraftKind::F16 => &F16,
            AircraftKind::UH60 => &UH60,
            AircraftKind::AH1Z => &AH1Z,
            AircraftKind::Tornado => &TORNADO,
            AircraftKind::A10 => &A10,
            AircraftKind::RAH66 => &RAH66,
            AircraftKind::AV8B => &AV8B,
            AircraftKind::OH58 => &OH58,
            AircraftKind::CH47 => &CH47,
            AircraftKind::F22 => &F22,
            AircraftKind::C5 => &C5,
            AircraftKind::AC130 => &AC130,
            AircraftKind::AH64 => &AH64,
            AircraftKind::MH60R => &MH60R,
            AircraftKind::FA18E => &FA18E,
            AircraftKind::EA18G => &EA18G,
            AircraftKind::A6 => &A6,
            AircraftKind::F14 => &F14,
            AircraftKind::F111 => &F111,
            AircraftKind::F4E => &F4E,
            AircraftKind::F15E => &F15E,
            AircraftKind::F35C => &F35C,
            AircraftKind::Rafale => &RAFALE,
            AircraftKind::Typhoon => &TYPHOON,
            AircraftKind::Humvee => &HUMVEE,
        }
    }

    /// Command-line name (`--aircraft`).
    pub fn id(self) -> &'static str {
        match self {
            AircraftKind::F117 => "f117",
            AircraftKind::F117Retro => "f117retro",
            AircraftKind::F16 => "f16",
            AircraftKind::UH60 => "uh60",
            AircraftKind::AH1Z => "ah1z",
            AircraftKind::Tornado => "tornado",
            AircraftKind::A10 => "a10",
            AircraftKind::RAH66 => "rah66",
            AircraftKind::AV8B => "av8b",
            AircraftKind::OH58 => "oh58",
            AircraftKind::CH47 => "ch47",
            AircraftKind::F22 => "f22",
            AircraftKind::C5 => "c5",
            AircraftKind::AC130 => "ac130",
            AircraftKind::AH64 => "ah64",
            AircraftKind::MH60R => "mh60r",
            AircraftKind::FA18E => "fa18e",
            AircraftKind::EA18G => "ea18g",
            AircraftKind::A6 => "a6",
            AircraftKind::F14 => "f14",
            AircraftKind::F111 => "f111",
            AircraftKind::F4E => "f4e",
            AircraftKind::F15E => "f15e",
            AircraftKind::F35C => "f35c",
            AircraftKind::Rafale => "rafale",
            AircraftKind::Typhoon => "typhoon",
            AircraftKind::Humvee => "humvee",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let s = s.to_ascii_lowercase().replace(['-', '_'], "");
        Self::ALL.into_iter().find(|k| {
            k.id() == s
                || (s == "f117a" && *k == AircraftKind::F117)
                || (matches!(s.as_str(), "retro" | "retrof117" | "f117r")
                    && *k == AircraftKind::F117Retro)
                || (s == "f16c" && *k == AircraftKind::F16)
                || (matches!(s.as_str(), "uh60a" | "blackhawk") && *k == AircraftKind::UH60)
                || (matches!(s.as_str(), "ah1" | "viper") && *k == AircraftKind::AH1Z)
                || (matches!(s.as_str(), "apache" | "ah64d" | "ah64a") && *k == AircraftKind::AH64)
                || (matches!(s.as_str(), "comanche" | "rah66a") && *k == AircraftKind::RAH66)
                || (matches!(s.as_str(), "seahawk" | "mh60" | "sh60" | "sh60b")
                    && *k == AircraftKind::MH60R)
                || (matches!(s.as_str(), "tornadoids" | "ids") && *k == AircraftKind::Tornado)
                || (matches!(s.as_str(), "a10c" | "warthog" | "thunderbolt")
                    && *k == AircraftKind::A10)
                || (matches!(s.as_str(), "harrier" | "av8" | "av8bplus" | "harrierii")
                    && *k == AircraftKind::AV8B)
                || (matches!(s.as_str(), "kiowa" | "oh58d" | "kiowawarrior")
                    && *k == AircraftKind::OH58)
                || (matches!(s.as_str(), "chinook" | "ch47f" | "ch47d") && *k == AircraftKind::CH47)
                || (matches!(s.as_str(), "f22a" | "raptor") && *k == AircraftKind::F22)
                || (matches!(s.as_str(), "f35" | "lightning" | "lightningii" | "f35a" | "f35b")
                    && *k == AircraftKind::F35C)
                || (matches!(
                    s.as_str(),
                    "f18" | "f18e" | "fa18" | "f/a18e" | "superhornet" | "hornet"
                ) && *k == AircraftKind::FA18E)
                || (matches!(s.as_str(), "growler" | "ea18" | "e/a18g")
                    && *k == AircraftKind::EA18G)
                || (matches!(s.as_str(), "intruder" | "a6c" | "a6e" | "a6a")
                    && *k == AircraftKind::A6)
                || (matches!(s.as_str(), "tomcat" | "f14b" | "f14a" | "f14d" | "bombcat")
                    && *k == AircraftKind::F14)
                || (matches!(s.as_str(), "f111f" | "aardvark" | "f111a" | "f111c" | "f111e")
                    && *k == AircraftKind::F111)
                || (matches!(s.as_str(), "f4" | "phantom" | "phantomii" | "f4c" | "f4d" | "f4j")
                    && *k == AircraftKind::F4E)
                || (matches!(
                    s.as_str(),
                    "strikeeagle" | "mudhen" | "f15" | "f15i" | "f15k" | "f15sg"
                ) && *k == AircraftKind::F15E)
                || (matches!(s.as_str(), "galaxy" | "c5a" | "c5b" | "c5m")
                    && *k == AircraftKind::C5)
                || (matches!(s.as_str(), "rafalec" | "rafalem" | "rafaleb")
                    && *k == AircraftKind::Rafale)
                || (matches!(s.as_str(), "eurofighter" | "ef2000" | "fgr4" | "ef")
                    && *k == AircraftKind::Typhoon)
                || (matches!(s.as_str(), "c130" | "gunship" | "spectre" | "ac130h" | "ac130u")
                    && *k == AircraftKind::AC130)
                || (matches!(s.as_str(), "hmmwv" | "m1151" | "m1151a1" | "hummer")
                    && *k == AircraftKind::Humvee)
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            AircraftKind::F117 => "F-117A Nighthawk",
            AircraftKind::F117Retro => "Retro F-117",
            AircraftKind::F16 => "F-16C Fighting Falcon",
            AircraftKind::UH60 => "UH-60A Black Hawk",
            AircraftKind::AH1Z => "AH-1Z Viper",
            AircraftKind::Tornado => "Tornado IDS",
            AircraftKind::A10 => "A-10C Thunderbolt II",
            AircraftKind::RAH66 => "RAH-66 Comanche",
            AircraftKind::AV8B => "AV-8B Harrier II",
            AircraftKind::OH58 => "OH-58D Kiowa Warrior",
            AircraftKind::CH47 => "CH-47F Chinook",
            AircraftKind::F22 => "F-22A Raptor",
            AircraftKind::C5 => "C-5 Galaxy",
            AircraftKind::AC130 => "AC-130 Spectre",
            AircraftKind::AH64 => "AH-64D Apache",
            AircraftKind::MH60R => "MH-60R Seahawk",
            AircraftKind::FA18E => "F/A-18E Super Hornet",
            AircraftKind::EA18G => "EA-18G Growler",
            AircraftKind::A6 => "A-6C Intruder",
            AircraftKind::F14 => "F-14B Tomcat",
            AircraftKind::F111 => "F-111F Aardvark",
            AircraftKind::F4E => "F-4E Phantom II",
            AircraftKind::F15E => "F-15E Strike Eagle",
            AircraftKind::F35C => "F-35C Lightning II",
            AircraftKind::Rafale => "Rafale C",
            AircraftKind::Typhoon => "Eurofighter Typhoon",
            AircraftKind::Humvee => "HMMWV M1151",
        }
    }
}

/// Every cockpit model file of the flyable aircraft.
pub fn cockpit_files() -> Vec<&'static str> {
    let mut v: Vec<&str> = AircraftKind::ALL
        .iter()
        .flat_map(|k| {
            let s = k.spec();
            std::iter::once(s.cockpit.1)
                .chain(s.gunner_seat.as_ref().map(|g| g.model))
                .chain(s.console.as_ref().map(|c| c.model))
        })
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_lift_only_accounts_for_the_gear() {
        for spec in [&F16, &F117, &A10] {
            assert_eq!(Some(spec.model_lift), gear_depth(spec.model_number()));
        }
        assert_eq!(UH60_LIFT, 0.0);
    }

    /// The AH-64's stations show their stores: Stingers and Sidearms on the tips, Hellfires and
    /// rocket pods on the pylons.
    #[test]
    fn apache_stores_show_on_their_stations() {
        let sidearm = stealth_sim::SIDEARM_WEAPON;
        let hellfire = crate::loadout::HELLFIRE as i32;
        let stinger = crate::loadout::STINGER as i32;
        let hydra = crate::loadout::HYDRA as i32;
        let loads = [(sidearm, 1), (hellfire, 3), (hydra, 0), (-1, 0), (stinger, 2), (sidearm, 0)];
        assert_eq!(apache_store_values(loads.into_iter()), [5, 4, 6, 0, 3, 4]);
    }

    /// Accessor bounds of the primitives of `node` drawn in the given palette colours (glTF JSON
    /// chunk only).
    fn primitive_bounds(node: &str, colours: &[u8]) -> (Vec3, Vec3) {
        let path = crate::model_files::glb_of_node(node);
        let data = std::fs::read(&path).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let n = j["nodes"].as_array().unwrap().iter().find(|n| n["name"] == node).unwrap();
        let mesh = &j["meshes"][n["mesh"].as_u64().unwrap() as usize];
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        let mut found = 0;
        for p in mesh["primitives"].as_array().unwrap() {
            let mat =
                j["materials"][p["material"].as_u64().unwrap() as usize]["name"].as_str().unwrap();
            if !colours.iter().any(|c| mat == format!("pal_{c:03}")) {
                continue;
            }
            found += 1;
            let acc = &j["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize];
            let v = |k: &str| {
                let a = acc[k].as_array().unwrap();
                Vec3::new(
                    a[0].as_f64().unwrap() as f32,
                    a[1].as_f64().unwrap() as f32,
                    a[2].as_f64().unwrap() as f32,
                )
            };
            lo = lo.min(v("min"));
            hi = hi.max(v("max"));
        }
        assert!(found > 0, "no canopy primitives in {node}");
        (lo, hi)
    }

    /// The jets' eye inside the bounds of their canopy glass.
    #[test]
    fn eye_under_the_canopy() {
        for kind in [
            AircraftKind::F16,
            AircraftKind::F117,
            AircraftKind::Tornado,
            AircraftKind::A10,
            AircraftKind::AV8B,
            AircraftKind::F22,
            AircraftKind::FA18E,
            AircraftKind::EA18G,
            AircraftKind::A6,
            AircraftKind::F14,
            AircraftKind::F111,
            AircraftKind::F4E,
            AircraftKind::F15E,
            AircraftKind::F35C,
            AircraftKind::Rafale,
            AircraftKind::Typhoon,
        ] {
            let spec = kind.spec();
            let (lo, hi) = primitive_bounds(
                &format!("{}_lod0", spec.model),
                spec.cockpit_view.as_ref().unwrap().canopy_colours,
            );
            let s = AIRCRAFT_MODEL_SCALE as f32;
            let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
            assert!(
                eye.cmpgt(lo).all() && eye.cmplt(hi).all(),
                "{kind:?} eye {eye} outside the canopy {lo}..{hi}"
            );
            // The back seat's (the EA-18G's electronic warfare officer's) too.
            if let Some(g) = &spec.gunner_seat {
                let eye = (g.eye - Vec3::Y * spec.model_lift) / s;
                assert!(
                    eye.cmpgt(lo).all() && eye.cmplt(hi).all(),
                    "{kind:?} back seat's eye {eye} outside the canopy {lo}..{hi}"
                );
            }
        }
    }

    /// The UH-60A's eye: in the cockpit between the windshield top and the door post
    /// (tools/models/uh60.py STATIONS), under the roof, inside the side.
    #[test]
    fn uh60_eye_in_the_cockpit() {
        let spec = AircraftKind::UH60.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.38;
        let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (eye.x, -eye.z, eye.y);
        assert!((2.40..3.05).contains(&y), "eye {y} m from the mast");
        assert!((1.40..2.20).contains(&z), "eye {z} m high");
        assert!(x.abs() < 1.0, "eye {x} m to the side");
    }

    /// The AH-1Z's eye: in the pilot's cockpit between the canopy's step and its aft end
    /// (tools/models/ah1z.py STATIONS), under the roof, above the sills.
    #[test]
    fn ah1z_eye_in_the_cockpit() {
        let spec = AircraftKind::AH1Z.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.38;
        let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (eye.x, -eye.z, eye.y);
        assert!((1.10..2.30).contains(&y), "eye {y} m from the mast");
        assert!((1.60..2.45).contains(&z), "eye {z} m high");
        assert!(x.abs() < 0.3, "eye {x} m to the side");
    }

    /// The AH-64's eyes: the pilot's in the rear cockpit behind the post between the seats, the
    /// gunner's in the front one ahead of it and lower (tools/models/apache.py), each under its
    /// roof and above its sills.
    #[test]
    fn ah64_eyes_in_the_cockpits() {
        let spec = AircraftKind::AH64.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.38;
        let at = |e: Vec3| {
            let eye = (e - Vec3::Y * spec.model_lift) / s;
            (eye.x, -eye.z, eye.y)
        };
        let (x, y, z) = at(spec.eye);
        assert!((1.40..2.20).contains(&y), "pilot's eye {y} m from the mast");
        assert!((2.40..3.00).contains(&z), "pilot's eye {z} m high");
        assert!(x.abs() < 0.3, "pilot's eye {x} m to the side");
        let (x, y, z) = at(spec.gunner_seat.as_ref().unwrap().eye);
        assert!((2.30..3.60).contains(&y), "gunner's eye {y} m from the mast");
        assert!((2.25..2.85).contains(&z), "gunner's eye {z} m high");
        assert!(x.abs() < 0.3, "gunner's eye {x} m to the side");
    }

    /// The RAH-66's eye: in the pilot's front cockpit between the windshield's bow and the
    /// gunner's (tools/models/comanche.py STATIONS), under the flat roof, above the sills.
    #[test]
    fn rah66_eye_in_the_cockpit() {
        let spec = AircraftKind::RAH66.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.38;
        let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (eye.x, -eye.z, eye.y);
        assert!((1.84..2.48).contains(&y), "eye {y} m from the mast");
        assert!((1.60..2.40).contains(&z), "eye {z} m high");
        assert!(x.abs() < 0.3, "eye {x} m to the side");
        let g = (spec.gunner_seat.as_ref().unwrap().eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (g.x, -g.z, g.y);
        assert!((0.82..1.84).contains(&y), "gunner's eye {y} m from the mast");
        assert!((1.80..2.45).contains(&z), "gunner's eye {z} m high");
        assert!(x.abs() < 0.01, "gunner's eye {x} m to the side");
    }

    /// The OH-58D's eye: in the right seat behind the windshield's top, over the front door
    /// (tools/models/kiowa.py STATIONS), under the roof, inside the side, the gunner's in the left
    /// seat; the sight above the rotor.
    #[test]
    fn oh58_eye_in_the_cockpit() {
        let spec = AircraftKind::OH58.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.38;
        let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (eye.x, -eye.z, eye.y);
        assert!((0.88..1.44).contains(&y), "eye {y} m from the mast");
        assert!((1.20..1.70).contains(&z), "eye {z} m high");
        assert!((0.2..0.6).contains(&x), "eye {x} m right");
        let g = (spec.gunner_seat.as_ref().unwrap().eye - Vec3::Y * spec.model_lift) / s;
        assert_eq!((-g.x, g.y, g.z), (eye.x, eye.y, eye.z), "the gunner's eye mirrored");
        let sight = (spec.sight.unwrap() - Vec3::Y * spec.model_lift) / s;
        assert!((3.3..3.9).contains(&sight.y), "sight {} m high", sight.y);
        assert!(!spec.transport() && spec.slaved_pod());
    }

    #[test]
    fn ch47_eye_in_the_cockpit() {
        let spec = AircraftKind::CH47.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.38;
        let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (eye.x, -eye.z, eye.y);
        // Behind the windshield's top, ahead of the cockpit's end; under the roof.
        assert!((5.6..6.64).contains(&y), "eye {y} m ahead of the middle");
        assert!((2.5..3.4).contains(&z), "eye {z} m high");
        assert!((0.4..0.9).contains(&x), "eye {x} m right");
        assert!(spec.transport() && !spec.slaved_pod());
        // Inside the glazed nose (model units).
        let (lo, hi) = primitive_bounds("aircraft_049_lod0", &[144, 145]);
        let eye = eye * 16.38;
        assert!(eye.cmpgt(lo).all() && eye.cmplt(hi).all(), "eye {eye} outside {lo}..{hi}");
    }

    #[test]
    fn names_round_trip() {
        for k in AircraftKind::ALL {
            assert_eq!(AircraftKind::parse(k.id()), Some(k));
        }
        assert_eq!(AircraftKind::parse("F-16"), Some(AircraftKind::F16));
        assert_eq!(AircraftKind::parse("UH-60"), Some(AircraftKind::UH60));
        assert_eq!(AircraftKind::parse("blackhawk"), Some(AircraftKind::UH60));
        assert_eq!(AircraftKind::parse("AH-1Z"), Some(AircraftKind::AH1Z));
        assert_eq!(AircraftKind::parse("viper"), Some(AircraftKind::AH1Z));
        assert_eq!(AircraftKind::parse("AH-64D"), Some(AircraftKind::AH64));
        assert_eq!(AircraftKind::parse("Apache"), Some(AircraftKind::AH64));
        assert_eq!(AircraftKind::parse("Tornado-IDS"), Some(AircraftKind::Tornado));
        assert_eq!(AircraftKind::parse("A-10C"), Some(AircraftKind::A10));
        assert_eq!(AircraftKind::parse("warthog"), Some(AircraftKind::A10));
        assert_eq!(AircraftKind::parse("RAH-66"), Some(AircraftKind::RAH66));
        assert_eq!(AircraftKind::parse("Comanche"), Some(AircraftKind::RAH66));
        assert_eq!(AircraftKind::parse("AV-8B"), Some(AircraftKind::AV8B));
        assert_eq!(AircraftKind::parse("Harrier"), Some(AircraftKind::AV8B));
        assert_eq!(AircraftKind::parse("CH-47"), Some(AircraftKind::CH47));
        assert_eq!(AircraftKind::parse("Chinook"), Some(AircraftKind::CH47));
        assert_eq!(AircraftKind::parse("OH-58D"), Some(AircraftKind::OH58));
        assert_eq!(AircraftKind::parse("Kiowa"), Some(AircraftKind::OH58));
        assert_eq!(AircraftKind::parse("C-5"), Some(AircraftKind::C5));
        assert_eq!(AircraftKind::parse("Galaxy"), Some(AircraftKind::C5));
        assert_eq!(AircraftKind::parse("A-6C"), Some(AircraftKind::A6));
        assert_eq!(AircraftKind::parse("Intruder"), Some(AircraftKind::A6));
        assert_eq!(AircraftKind::parse("F-14B"), Some(AircraftKind::F14));
        assert_eq!(AircraftKind::parse("Tomcat"), Some(AircraftKind::F14));
    }

    /// The C-5's eye: in the left seat behind the windscreen's band, under the flight deck's
    /// roof (tools/models/aircraft.py `C5_BODY`, `C5_SCREEN_Z`), level with the panes.
    #[test]
    fn c5_eye_in_the_cockpit() {
        let spec = AircraftKind::C5.spec();
        let s = AIRCRAFT_MODEL_SCALE as f32 * 16.384;
        let eye = (spec.eye - Vec3::Y * spec.model_lift) / s;
        let (x, y, z) = (eye.x, -eye.z - 0.04, eye.y);
        assert!((30.8..32.2).contains(&y), "eye {y} m ahead of the middle");
        assert!((2.58..3.26).contains(&z), "eye {z} m high");
        assert!((-0.9..-0.4).contains(&x), "eye {x} m left");
        // Under the glazing's highest panes, behind its lowest (model units).
        let (lo, hi) = primitive_bounds("aircraft_030_lod0", &[144, 145]);
        let e = (spec.eye - Vec3::Y * spec.model_lift) / AIRCRAFT_MODEL_SCALE as f32;
        assert!(e.y < hi.y && e.y > lo.y, "eye {e} outside the glazing's heights {lo}..{hi}");
        assert!(e.z > lo.z, "eye {e} ahead of the windscreen {lo}");
        assert!(!spec.transport() && !spec.helicopter);
    }

    /// The C-5's flaps: twelve parts pitching about their hinges on the flap slot; a positive
    /// flap angle lowers their trailing edges.
    #[test]
    fn c5_flaps_are_parts() {
        let path = crate::model_files::glb_of_node(AircraftKind::C5.spec().model);
        let data = std::fs::read(&path).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let model = AircraftKind::C5.spec().model;
        for k in 1..=12 {
            let name = format!("{model}_lod0_part{k}");
            let n = j["nodes"].as_array().unwrap().iter().find(|n| n["name"] == name).unwrap();
            assert_eq!(n["extras"]["state_slot"].as_u64(), Some(FLAP_SLOT as u64), "{name}");
            assert_eq!(n["extras"]["axis"].as_u64(), Some(1), "{name}");
        }
        let v = flap_slot_value(C5_FLAP_ANGLE);
        let angle = -(v as u16 as f32) / 65536.0 * std::f32::consts::TAU;
        // A point aft of the hinge (+Z) goes down.
        let te = Quat::from_rotation_x(angle) * Vec3::Z;
        assert!(te.y < -0.5, "{te}");
    }

    /// The Harrier's four nozzles: parts pitching about x on the nozzle slot, pivoted on the
    /// fuselage's sides; a positive nozzle angle turns their exits down.
    #[test]
    fn harrier_nozzles_are_parts() {
        let path = crate::model_files::glb_of_node(AircraftKind::AV8B.spec().model);
        let data = std::fs::read(&path).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let model = AircraftKind::AV8B.spec().model;
        let mut sides = vec![];
        for k in 1..=4 {
            let name = format!("{model}_lod0_part{k}");
            let n = j["nodes"].as_array().unwrap().iter().find(|n| n["name"] == name).unwrap();
            assert_eq!(n["extras"]["state_slot"].as_u64(), Some(NOZZLE_SLOT as u64), "{name}");
            assert_eq!(n["extras"]["axis"].as_u64(), Some(1), "{name}");
            let x = n["translation"][0].as_f64().unwrap() as f32 / 16.384;
            assert!((0.8..1.3).contains(&x.abs()), "{name} pivot {x} m out");
            sides.push(x.signum());
        }
        assert_eq!(sides.iter().sum::<f32>(), 0.0);
        // As `models::apply_model_state` turns them: the exit, aft, goes straight down at 90.
        let v = nozzle_slot_value(90f32.to_radians());
        let angle = -(v as u16 as f32) / 65536.0 * std::f32::consts::TAU;
        let exit = Quat::from_rotation_x(angle) * Vec3::Z;
        assert!(exit.y < -0.999, "{exit}");
        assert_eq!(nozzle_slot_value(0.0), 0);
    }

    /// The Tornado's outer wings: two parts on the slots the game sweeps them with, pivoted
    /// either side of the centreline in the gloves.
    #[test]
    fn tornado_wings_are_parts() {
        let path = crate::model_files::glb_of_node(AircraftKind::Tornado.spec().model);
        let data = std::fs::read(&path).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let node = |name: &str| {
            j["nodes"].as_array().unwrap().iter().find(|n| n["name"] == name).unwrap().clone()
        };
        let model = AircraftKind::Tornado.spec().model;
        for (part, slot, side) in [("_part1", WING_SLOTS.0, 1.0), ("_part2", WING_SLOTS.1, -1.0)] {
            let n = node(&format!("{model}_lod0{part}"));
            assert_eq!(n["extras"]["state_slot"].as_u64(), Some(slot as u64), "{part}");
            assert_eq!(n["extras"]["axis"].as_u64(), Some(0), "{part}");
            let x = n["translation"][0].as_f64().unwrap() as f32 / 16.384;
            assert!(x * side > 1.0 && x * side < 2.0, "{part} pivot {x} m out");
        }
        // Swept back, the right wing turns its tip aft (the model turns a part by minus its
        // slot angle about up, -Z forward).
        let (r, l) = wing_slot_values(1.0, 25f32.to_radians(), 67f32.to_radians());
        assert_eq!(r, -l);
        let angle = -(r as u16 as f32) / 65536.0 * std::f32::consts::TAU;
        let tip = Quat::from_rotation_y(angle) * Vec3::X;
        assert!(tip.z > 0.6 && (angle.to_degrees() + 42.0).abs() < 0.1, "{tip} {angle}");
    }

    /// The F-14's outer wings are parts on the sweep slots, their pivots in the gloves, and
    /// fully swept they turn back 48.9 degrees (the model's leading edge from 21.6 to 70.5,
    /// in line with the glove's).
    #[test]
    fn f14_wings_are_parts() {
        let path = crate::model_files::glb_of_node(AircraftKind::F14.spec().model);
        let data = std::fs::read(&path).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let node = |name: &str| {
            j["nodes"].as_array().unwrap().iter().find(|n| n["name"] == name).unwrap().clone()
        };
        let spec = AircraftKind::F14.spec();
        assert!(spec.swing_wing);
        for (part, slot, side) in [("_part1", WING_SLOTS.0, 1.0), ("_part2", WING_SLOTS.1, -1.0)] {
            let n = node(&format!("{}_lod0{part}", spec.model));
            assert_eq!(n["extras"]["state_slot"].as_u64(), Some(slot as u64), "{part}");
            let x = n["translation"][0].as_f64().unwrap() as f32 / 16.384;
            assert!((x * side - 2.345).abs() < 0.01, "{part} pivot {x} m out");
        }
        let w = spec.flight().aero.swing_wing.unwrap();
        let (r, _) = wing_slot_values(1.0, w.forward, w.back);
        let angle = (r as f32) / 65536.0 * 360.0;
        assert!((angle - 48.9).abs() < 0.1, "{angle}");
    }

    /// The vertices of every model of a shipped aircraft file as drawn at LOD 0 with its parts
    /// at rest (swing wings forward), by model number (model frame, m): the airframe, without
    /// what its state slots show.
    fn model_vertices(stem: &str) -> Vec<(i32, Vec<Vec3>)> {
        let data = std::fs::read(crate::asset_path::asset(&format!("models/{stem}.glb"))).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        let bin = &data[20 + len + 8..];
        let f = |v: &serde_json::Value, k: usize, d: f32| {
            v.get(k).map_or(d, |x| x.as_f64().unwrap() as f32)
        };
        let local = |n: &serde_json::Value| {
            let t = &n["translation"];
            let r = &n["rotation"];
            let s = &n["scale"];
            Mat4::from_scale_rotation_translation(
                Vec3::new(f(s, 0, 1.0), f(s, 1, 1.0), f(s, 2, 1.0)),
                Quat::from_xyzw(f(r, 0, 0.0), f(r, 1, 0.0), f(r, 2, 0.0), f(r, 3, 1.0)),
                Vec3::new(f(t, 0, 0.0), f(t, 1, 0.0), f(t, 2, 0.0)),
            )
        };
        fn walk(
            j: &serde_json::Value,
            bin: &[u8],
            i: usize,
            m: Mat4,
            local: &dyn Fn(&serde_json::Value) -> Mat4,
            out: &mut Vec<Vec3>,
        ) {
            let n = &j["nodes"][i];
            if let Some(mesh) = n["mesh"].as_u64() {
                for p in j["meshes"][mesh as usize]["primitives"].as_array().unwrap() {
                    let acc =
                        &j["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize];
                    assert_eq!(acc["componentType"], 5126);
                    let view = &j["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
                    let start = view["byteOffset"].as_u64().unwrap_or(0) as usize
                        + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
                    for k in 0..acc["count"].as_u64().unwrap() as usize {
                        let at = |c: usize| {
                            let o = start + 12 * k + 4 * c;
                            f32::from_le_bytes(bin[o..o + 4].try_into().unwrap())
                        };
                        out.push(m.transform_point3(Vec3::new(at(0), at(1), at(2))) / 16.384);
                    }
                }
            }
            for c in n["children"].as_array().into_iter().flatten() {
                let c = c.as_u64().unwrap() as usize;
                // Not what a state slot shows (flames, gear, lights) nor the glowing exits.
                let name = j["nodes"][c]["name"].as_str().unwrap_or_default();
                let state = name.rsplit('_').next().is_some_and(|w| {
                    w.starts_with('s') && w[1..].starts_with(|c: char| c.is_ascii_digit())
                });
                if state || name.ends_with("_exhaust") {
                    continue;
                }
                walk(j, bin, c, m * local(&j["nodes"][c]), local, out);
            }
        }
        let mut models = vec![];
        for (i, n) in j["nodes"].as_array().unwrap().iter().enumerate() {
            let name = n["name"].as_str().unwrap_or_default();
            let Some(num) = name.strip_prefix("aircraft_").and_then(|s| s.strip_suffix("_lod0"))
            else {
                continue;
            };
            let mut v = vec![];
            walk(&j, bin, i, Mat4::IDENTITY, &local, &mut v);
            models.push((num.parse().unwrap(), v));
        }
        models
    }

    fn nearest(v: &[Vec3], p: Vec3) -> f32 {
        v.iter().map(|q| q.distance(p)).fold(f32::MAX, f32::min)
    }

    /// Every jet's and transport's contrails start at its engines: each exit on its model
    /// (within a nozzle's radius of its vertices), at its tail end, mirrored; every
    /// fixed-wing model has them.
    #[test]
    fn contrails_start_at_the_engines() {
        let helicopters: Vec<i32> = AircraftKind::ALL
            .iter()
            .filter(|k| k.spec().helicopter)
            .map(|k| k.spec().model_number())
            .collect();
        let mut checked = 0;
        for stem in ["aircraft_blue", "aircraft_red"] {
            for (model, v) in model_vertices(stem) {
                let exits: Vec<Vec3> = model_engine_exits(model).collect();
                if helicopters.contains(&model) {
                    assert!(exits.is_empty(), "helicopter {model}");
                    continue;
                }
                assert!(!exits.is_empty(), "model {model} has no engine exits");
                let x_sum: f32 = exits.iter().map(|e| e.x).sum();
                assert!(x_sum.abs() < 1e-3, "model {model}: exits not mirrored");
                for &e in &exits {
                    let d = nearest(&v, e);
                    assert!(d < 0.75, "model {model}: exit {e} is {d} m off the model");
                    // Clear air behind it (not inside a nacelle or a wing), but for the
                    // AC-130's exhausts on its nacelles' flanks.
                    let behind = v.iter().find(|p| {
                        model != 76
                            && (p.x - e.x).abs() < 0.1
                            && (p.y - e.y).abs() < 0.1
                            && (0.05..1.5).contains(&(p.z - e.z))
                    });
                    assert!(behind.is_none(), "model {model}: exit {e} in front of {behind:?}");
                }
                checked += 1;
            }
        }
        assert!(checked > 35, "{checked}");
        // The player's are the same.
        for kind in AircraftKind::ALL {
            let model: Vec<Vec3> = model_engine_exits(kind.spec().model_number()).collect();
            let flown: Vec<Vec3> = contrail_emitters(kind)
                .iter()
                .map(|&e| e - Vec3::Y * kind.spec().model_lift)
                .collect();
            assert_eq!(model, flown, "{kind:?}");
        }
    }

    /// The wingtip vortices start at the tips: on each jet's model, as far out as its wing
    /// (its rails and pods) reaches; a swing wing's turn aft and in about the pivot as it
    /// sweeps.
    #[test]
    fn vortices_start_at_the_wingtips() {
        let mut models = model_vertices("aircraft_blue");
        models.extend(model_vertices("aircraft_red"));
        for kind in AircraftKind::ALL {
            let spec = kind.spec();
            let Some([l, r]) = wingtips(kind, 0.0) else {
                assert!(spec.helicopter || spec.vehicle(), "{kind:?}");
                continue;
            };
            assert_eq!(l, Vec3::new(-r.x, r.y, r.z));
            let (_, v) = models.iter().find(|(m, _)| *m == spec.model_number()).unwrap();
            let tip = r - Vec3::Y * spec.model_lift;
            let d = nearest(v, tip);
            assert!(d < 0.3, "{kind:?}: tip {tip} is {d} m off the model");
            // Nothing but the navigation light's dot further out than 0.4 m.
            let span = v.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            assert!(span - tip.x < 0.4, "{kind:?}: tip at {} of {span}", tip.x);
            if spec.swing_wing {
                let [_, back] = wingtips(kind, 1.0).unwrap();
                assert!(back.z > r.z + 2.0 && back.x < r.x - 2.0, "{kind:?}: {r} -> {back}");
                assert_eq!(back.y, r.y);
            }
        }
    }
}
