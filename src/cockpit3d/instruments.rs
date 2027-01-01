//! The analog instruments placed in the cockpits by reference: physical 3D instruments from one
//! shared library (`assets/models/instruments.glb`, built by `tools/models/build_instruments.py`
//! from `tools/models/instrument_spec.py`), each a case with its bezel round a bore, the dial face
//! at the bottom of it, needles over the face, counter drums and flags behind its windows and a
//! cover glass. The faces' picture is `assets/textures/instruments.png`
//! (`tools/models/instrument_faces.py`): its colour, and in alpha the share that glows when the
//! instrument lighting is on.
//!
//! [`model_for`] says which library model shows a dial in a cockpit; the layout JSON names it
//! (`instrument`) and the cockpit builders put an empty with that `instrument` extra where the
//! dial's face is (`tools/models/instrument_ref.py`). Spawning the cockpit, the library model's
//! parts go under that empty (`model::Spawner`); its needles, drums and flags
//! ([`InstrumentPart`]) turn and slide with the dial's value ([`animate`]). Dials without a
//! library model are still drawn on the instrument atlas.

use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::layout::{Dial, PanelStyle};
use crate::panel::{PanelParams, dial_aux_of, dial_value_of};

/// The library's file stem (`assets/models/instruments.glb`).
pub const LIBRARY: &str = "instruments";
/// The faces' picture.
const TEXTURE: &str = "textures/instruments.png";
/// Its mip levels: down to a sixteenth (a face 32 texels), the smallest a dial is seen.
const TEXTURE_MIPS: usize = 6;

/// The library model showing `dial` in `style`'s cockpit (the real instrument it carried), or
/// None: drawn on the instrument atlas.
pub fn model_for(style: PanelStyle, dial: Dial) -> Option<&'static str> {
    use PanelStyle as P;
    match (dial, style) {
        // The classic panel is a picture; the HMMWV has its own gauges (`vehicle`), no flight
        // instrument.
        (_, P::Classic | P::Humvee) => None,
        // The Tornado's altimeter set in millibars.
        (Dial::Altimeter, P::Tornado | P::TornadoWso) => Some("alt_mb"),
        // The AAU-34/A counter-drum-pointer altimeter and its kin (the same face and drums).
        (Dial::Altimeter, _) => Some("alt_aau34"),
        // AN/APN-194's height indicator (the A-6E, the F-14, the F-4E's APN-155 alike).
        (Dial::RadarAlt, _) => Some("radalt_apn194"),
        // Airspeed: the helicopters' 0-200 knots, the A-10's and the transports' plain one, the
        // fighters' airspeed / Mach indicator.
        (
            Dial::Airspeed,
            P::Ah1z
            | P::Ah64
            | P::Ah64Cpg
            | P::Ch47
            | P::Mh60r
            | P::Oh58
            | P::Oh58Cpg
            | P::Rah66
            | P::Rah66Cpg,
        ) => Some("asi_heli"),
        (Dial::Airspeed, P::A10 | P::C5 | P::C130) => Some("asi_kts"),
        // The F-15E's standby airspeed indicator (knots x100).
        (Dial::Airspeed, P::F15e | P::F15eWso) => Some("asi_x100"),
        (Dial::Airspeed | Dial::Mach, _) => Some("asi_mach"),
        (Dial::Climb, _) => Some("vvi"),
        // The F-15's angle of attack indicator: 0-45 units round from 9 o'clock.
        (Dial::AoaUnits, P::F15e | P::F15eWso) => Some("aoa_f15"),
        (Dial::AoaUnits, _) => Some("aoa_units"),
        (Dial::GMeter, _) => Some("g_meter"),
        (Dial::Clock, _) => Some("clock"),
        (Dial::TurnSlip, _) => Some("turn_slip"),
        // The engine and fuel instruments.
        (Dial::Rpm | Dial::EngRpm(_) | Dial::EngFan(_) | Dial::ApuRpm, _) => Some("eng_rpm"),
        (Dial::Ftit | Dial::EngTbt(_) | Dial::EngEgt(_) | Dial::ApuEgt, _) => Some("eng_temp"),
        (Dial::Oil | Dial::EngOil(_), _) => Some("oil_press"),
        (Dial::Nozzle | Dial::EngNozzle(_), _) => Some("nozzle"),
        (Dial::EngFlow(_), _) => Some("fuel_flow"),
        (Dial::NozzleAngle, _) => Some("nozzle_angle"),
        (Dial::Fuel, _) => Some("fuel_qty"),
        // The attitude indicators: none where the layout's is a screen (the F-22A's, the
        // transports' standby flight displays, the Tornado pilot's digital attitude display, the
        // RAH-66's); the large ADI in the panels built round it, a standby ball in the others.
        (
            Dial::Adi,
            P::F22
            | P::F35c
            | P::Rafale
            | P::Typhoon
            | P::C5
            | P::C130
            | P::Tornado
            | P::Rah66
            | P::Rah66Cpg,
        ) => None,
        // The F-16's and the A-10's: two-axis balls (no heading on them) in their own colours.
        (Dial::Adi, P::F16) => Some("adi_f16"),
        // (The A-10C's standby attitude indicator has the same two-axis ball as its ADI; the
        // F-15E's standby attitude indicators in both seats are the same instrument.)
        (Dial::Adi | Dial::StbyAttitude, P::A10 | P::F15e | P::F15eWso) => Some("adi_a10"),
        (Dial::Adi, P::A6 | P::A6Bn | P::F111 | P::F111Wso | P::F14 | P::F4e | P::F4eWso) => {
            Some("adi")
        }
        (Dial::Adi | Dial::StbyAttitude, _) => Some("adi_stby"),
        (Dial::Hsi, _) => Some("hsi"),
        // The tapes: the F-16-style angle of attack and vertical velocity drums, the A-6's and
        // the F-14's engine bars, the F-111's tape instruments.
        (Dial::Aoa, _) => Some("tape_aoa"),
        (Dial::Vvi, _) => Some("tape_vvi"),
        (Dial::TapeRpm, _) => Some("tape_rpm"),
        (Dial::TapeEgt, _) => Some("tape_egt"),
        (Dial::TapeFlow, _) => Some("tape_flow"),
        (Dial::TapeOil, _) => Some("tape_oil"),
        (Dial::SpeedTapes, _) => Some("f111_speed"),
        (Dial::AltTapes, _) => Some("f111_alt"),
        // The F-14's pointer scales, the A-6's slip tube.
        (Dial::Sweep, _) => Some("scale_sweep"),
        (Dial::AoaTape, _) => Some("scale_aoa"),
        (Dial::AntennaEl, _) => Some("scale_antenna"),
        (Dial::Slip, _) => Some("slip_tube"),
        // The fuel quantity panels (the F-117A's taller, the F-15E's FUEL QTY: the internal
        // fuel's pointer over the total's and the feed tanks' counters).
        (Dial::FuelQuantity, P::Modern) => Some("fuel_panel_tall"),
        (Dial::FuelQuantity, P::F15e) => Some("fuel_f15e"),
        (Dial::FuelQuantity, _) => Some("fuel_panel"),
        // The F-117A's engine counters stay on the atlas.
        (Dial::Engines, _) => None,
        // The F-15E's hydraulic pressure indicators (psi x1000) and cabin pressure altimeter.
        (Dial::Hydraulic(_), _) => Some("hyd_press"),
        (Dial::CabinAlt, _) => Some("cabin_alt"),
    }
}

/// The dial of a library instrument placed in a screen's place (an `atlas_face` of
/// `Screen(Adi)` or `Screen(Hsi)`: the layout's `adi` and `hsi`).
pub fn screen_dial(key: &str) -> Option<Dial> {
    match key {
        "Screen(Adi)" => Some(Dial::Adi),
        "Screen(Hsi)" => Some(Dial::Hsi),
        _ => None,
    }
}

/// The library model in an atlas face's place, if any (`model_for`).
pub fn face_model(style: PanelStyle, face: super::displays::Face) -> Option<&'static str> {
    match face {
        super::displays::Face::Item(super::layout::Elem::Dial(d)) => model_for(style, d),
        _ => None,
    }
}

/// What a moving part of an instrument shows (its `role` extra).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The altimeter's pointer: hundreds of feet, a turn a thousand.
    Alt100,
    /// The altimeter's drums: ten thousands (0 the striped flag), thousands, hundreds.
    Alt10k,
    Alt1k,
    AltDrum100,
    /// The altimeter's standby flag.
    Stby,
    /// The radar altimeter's needle (parked under its mask without a height), and its OFF flag.
    RadAlt,
    Off,
    /// The dial's value (`PanelParams::dial_value`), its second value (`dial_aux`: the slip
    /// ball, the right engine's bar, the second pointer), the most and least it has shown (the
    /// G meter's memory pointers).
    Value,
    Aux,
    Max,
    Min,
    /// The clock's hands.
    Hours,
    Minutes,
    Seconds,
    /// The airspeed / Mach indicator's Mach card: the speed of sound (knots) on its scale.
    Sound,
    /// The attitude ball (the aircraft's attitude) and its bank pointer (the roll, degrees).
    Attitude,
    /// A two-axis attitude ball (the F-16's, the A-10's): the pitch and the roll, no heading.
    PitchRoll,
    Roll,
    /// The HSI's: the heading (degrees: the card), the bearing to the waypoint off the nose
    /// (the bearing pointer and the course arrow), the distance to it (km) and its bearing
    /// (degrees) on the counters.
    Heading,
    Bearing,
    Course,
    Range,
    CourseDegrees,
    /// The angle of attack (degrees: the F-111's tape).
    Aoa,
}

/// How a moving part shows what it reads (its `part` extra).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// A needle or a card turning about the face's normal to its scale's angle.
    Turn,
    /// A counter drum turning about its axis (across the face) to the digit at its place.
    Counter,
    /// A tape drum turning about its axis to its scale's angle.
    Tape,
    /// A flag sliding out of sight.
    Flag,
    /// A pointer sliding up the face (its scale: model metres).
    Slide,
    /// A bar rising from its foot (its scale: the share of its full height).
    Bar,
    /// A flat tape's run between its rollers: its picture slides along its strip (its scale:
    /// the UVs' slide across the atlas; its own mesh, [`Belt`]).
    Belt,
    /// The attitude ball, turned to the attitude.
    Ball,
}

impl Role {
    fn parse(role: &str) -> Option<Self> {
        Some(match role {
            "alt_100" => Self::Alt100,
            "alt_10k" => Self::Alt10k,
            "alt_1k" => Self::Alt1k,
            "stby" => Self::Stby,
            "radalt" => Self::RadAlt,
            "off" => Self::Off,
            "value" => Self::Value,
            "aux" => Self::Aux,
            "max" => Self::Max,
            "min" => Self::Min,
            "hours" => Self::Hours,
            "minutes" => Self::Minutes,
            "seconds" => Self::Seconds,
            "sound" => Self::Sound,
            "attitude" => Self::Attitude,
            "pitch_roll" => Self::PitchRoll,
            "roll" => Self::Roll,
            "heading" => Self::Heading,
            "bearing" => Self::Bearing,
            "range" => Self::Range,
            "aoa" => Self::Aoa,
            _ => return None,
        })
    }

    /// A part's role and motion from its extras (`part`, `role`).
    pub fn of(extras: &serde_json::Value) -> Option<(Self, Motion)> {
        let role = extras["role"].as_str()?;
        let motion = match extras["part"].as_str()? {
            "needle" => Motion::Turn,
            "drum" => Motion::Counter,
            "tape" => Motion::Tape,
            "flag" => Motion::Flag,
            "slider" => Motion::Slide,
            "bar" => Motion::Bar,
            "belt" => Motion::Belt,
            "ball" => Motion::Ball,
            _ => return None,
        };
        let role = match (motion, role) {
            // The 100 ft drum (the pointer's role is "alt_100" on a needle), the HSI's course
            // counter (the arrow's "course").
            (Motion::Counter, "alt_100") => Self::AltDrum100,
            (Motion::Counter, "course") => Self::CourseDegrees,
            (Motion::Turn, "course") => Self::Course,
            (_, r) => Self::parse(r)?,
        };
        Some((role, motion))
    }

    /// Follows what it shows at once: geared to the altitude's capsule (the altimeter's
    /// pointer and drums), a counter, a clock (its hands step round past 12), the gyro's ball.
    fn direct(self, motion: Motion) -> bool {
        motion == Motion::Counter
            || motion == Motion::Ball
            || matches!(self, Self::Alt100 | Self::Hours | Self::Minutes | Self::Seconds)
    }

    /// Turns round and round (its smoothing takes the short way).
    fn round(self) -> bool {
        matches!(self, Self::Heading | Self::Bearing | Self::Course | Self::Roll)
    }
}

/// A needle's scale: its angle (degrees clockwise from 12 o'clock) at values, linear between,
/// held at its ends (the `scale` extra, from `tools/models/instrument_spec.py`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scale(Vec<(f32, f32)>);

impl Scale {
    /// From a flat list v0, a0, v1, a1, ... (None if there is none).
    pub fn of(extra: &serde_json::Value) -> Option<Self> {
        let flat: Vec<f32> =
            extra.as_array()?.iter().filter_map(|v| v.as_f64()).map(|v| v as f32).collect();
        let pairs: Vec<(f32, f32)> = flat.as_chunks::<2>().0.iter().map(|&[v, a]| (v, a)).collect();
        (pairs.len() >= 2).then_some(Self(pairs))
    }

    pub fn angle(&self, v: f32) -> f32 {
        let t = &self.0;
        if v <= t[0].0 {
            return t[0].1;
        }
        for w in t.windows(2) {
            let ((v0, a0), (v1, a1)) = (w[0], w[1]);
            if v <= v1 {
                return a0 + (a1 - a0) * (v - v0) / (v1 - v0).max(1e-6);
            }
        }
        t[t.len() - 1].1
    }

    /// The highest value it shows (its last mark).
    pub fn top(&self) -> f32 {
        self.0[self.0.len() - 1].0
    }
}

/// A needle, drum or flag of an instrument: what it shows and where it stands at rest.
#[derive(Component, Clone, Debug)]
pub struct InstrumentPart {
    pub dial: Dial,
    pub role: Role,
    pub motion: Motion,
    pub rest: Transform,
    /// A flag's way out of sight (model metres down the face, up if negative).
    pub slide: f32,
    /// A needle's scale, and where it parks without a reading (the radar altimeter's).
    pub scale: Option<Scale>,
    pub park: f32,
    /// What a needle reads of its value: value / `divide`, modulo `modulo` (a vernier's;
    /// 0: none); a counter drum's place and its counter's lowest.
    pub divide: f32,
    pub modulo: f32,
    /// The most it reads (the F-15E's internal fuel's pointer and feed tanks' counters read
    /// the total up to what those tanks hold).
    pub limit: f32,
    pub place: f32,
    pub lowest: f32,
    /// What it shows now (smoothed: the needles' and flags' movement); the most / least the
    /// value has been (the memory pointers').
    shown: f32,
    extreme: f32,
}

impl InstrumentPart {
    /// A part from its model extras (`slide`, `scale`, `park`).
    pub fn new(
        dial: Dial,
        (role, motion): (Role, Motion),
        rest: Transform,
        extras: &serde_json::Value,
    ) -> Self {
        Self {
            dial,
            role,
            motion,
            rest,
            slide: extras["slide"].as_f64().unwrap_or(0.0) as f32,
            scale: Scale::of(&extras["scale"]),
            park: extras["park"].as_f64().unwrap_or(0.0) as f32,
            divide: extras["divide"].as_f64().unwrap_or(1.0) as f32,
            modulo: extras["modulo"].as_f64().unwrap_or(0.0) as f32,
            limit: extras["limit"].as_f64().map_or(f32::INFINITY, |v| v as f32),
            place: extras["place"].as_f64().unwrap_or(1.0) as f32,
            lowest: extras["lowest"].as_f64().unwrap_or(1.0) as f32,
            shown: f32::NAN,
            extreme: f32::NAN,
        }
    }
}

/// A flat tape's own mesh and its UVs at rest: its picture slides by changing them.
#[derive(Component, Clone, Debug)]
pub struct Belt {
    pub mesh: Handle<Mesh>,
    pub rest: Vec<[f32; 2]>,
}

impl Belt {
    /// A copy of `mesh` for a part of this motion (None for the others, or no UVs).
    pub fn of(
        extras: &serde_json::Value,
        mesh: &Handle<Mesh>,
        meshes: &mut Assets<Mesh>,
    ) -> Option<Self> {
        if extras["part"].as_str() != Some("belt") {
            return None;
        }
        let m = meshes.get(mesh)?.clone();
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(rest)) =
            m.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            return None;
        };
        let rest = rest.clone();
        Some(Self { mesh: meshes.add(m), rest })
    }
}

/// The radar's attitude limits (degrees of pitch and roll).
const RADALT_LIMITS: (f32, f32) = (45.0, 60.0);
/// The engines' core speed (%) under which the generators are off line: the instruments'
/// flags show.
const POWER_RPM: f32 = 20.0;
/// A G meter's memory pointers at the start (set to 1 g).
const G_SET: f32 = 1.0;

/// A counter drum's position (digits turned from 0) showing `value` at `place` (units a
/// digit) over drums down to the `lowest` place: the lowest drum turns on with the value, a
/// higher one only while the one under it rolls from 9 to 0, carrying as a real counter's does.
pub fn drum_digits(value: f32, place: f32, lowest: f32) -> f32 {
    let v = value.max(0.0) / place;
    if place <= lowest {
        return v % 10.0;
    }
    let below = drum_digits(value, place / 10.0, lowest);
    v.floor() % 10.0 + (below - 9.0).clamp(0.0, 1.0)
}

/// What the flight gives the instruments this frame.
#[derive(Clone, Copy, Default)]
struct Readings {
    feet: f32,
    /// The radar altimeter's height, None out of its attitude limits.
    radar: Option<f32>,
    powered: bool,
    /// The speed of sound (knots).
    sound: f32,
    /// The heading and the roll (degrees, clockwise / right positive).
    heading: f32,
    roll: f32,
    /// The bearing to the waypoint (degrees, true) and its distance (km), if there is one.
    bearing: Option<f32>,
    range: Option<f32>,
    /// The angle of attack (degrees).
    aoa: f32,
}

/// What one part shows: a needle's angle (degrees clockwise), a drum's digits turned, a flag 1
/// shown .. 0 out of sight. `value` / `aux` are its dial's.
fn target(part: &mut InstrumentPart, r: Readings, value: f32, aux: f32) -> f32 {
    // What it reads.
    let reading = match part.role {
        Role::Alt100 => return (r.feet % 1000.0) / 1000.0 * 360.0,
        Role::AltDrum100 => return drum_digits(r.feet, 100.0, 100.0),
        Role::Alt1k => return drum_digits(r.feet, 1000.0, 100.0),
        Role::Alt10k => return drum_digits(r.feet, 10000.0, 100.0),
        Role::Stby | Role::Off => return (!r.powered) as u32 as f32,
        Role::RadAlt => {
            return match (r.radar, &part.scale) {
                (Some(h), Some(s)) if r.powered && h <= s.top() => s.angle(h),
                _ => part.park,
            };
        }
        // (Turned by `animate` itself.)
        Role::Attitude | Role::PitchRoll => return 0.0,
        Role::Bearing | Role::Course => match r.bearing {
            Some(b) => (b - r.heading + 180.0).rem_euclid(360.0) - 180.0,
            None if part.role == Role::Bearing => return part.park,
            None => 0.0,
        },
        Role::Value => value,
        Role::Aux => aux,
        Role::Max | Role::Min => {
            let e = if part.extreme.is_nan() { G_SET } else { part.extreme };
            part.extreme = if part.role == Role::Max { e.max(value) } else { e.min(value) };
            part.extreme
        }
        Role::Hours => (value % 43200.0) / 3600.0,
        Role::Minutes => (value % 3600.0) / 60.0,
        Role::Seconds => value % 60.0,
        Role::Sound => r.sound,
        Role::Roll => r.roll,
        Role::Heading => r.heading,
        Role::Range => r.range.unwrap_or(0.0),
        Role::CourseDegrees => r.bearing.map_or(0.0, |b| b.rem_euclid(360.0)),
        Role::Aoa => r.aoa,
    };
    let v = reading.min(part.limit) / part.divide;
    let v = if part.modulo > 0.0 { v.rem_euclid(part.modulo) } else { v };
    match part.motion {
        Motion::Counter => drum_digits(v, part.place, part.lowest),
        _ => part.scale.as_ref().map_or(0.0, |s| s.angle(v)),
    }
}

/// How fast a needle or a flag follows (1/s): a needle's mechanism lags a little.
const FOLLOW: f32 = 12.0;

/// The parts `drive` moves.
type Parts<'w, 's> =
    Query<'w, 's, (&'static mut InstrumentPart, &'static mut Transform, Option<&'static Belt>)>;

/// Turns the needles, drums and cards and slides the flags to what their dials show.
pub(super) fn animate(
    panel: PanelParams,
    time: Res<Time>,
    mut parts: Parts,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if parts.is_empty() {
        return;
    }
    let Ok(a) = panel.aircraft.single() else { return };
    let c = panel.dial_context(a);
    let hsi = panel.hsi_values();
    let waypoint = (hsi.and_then(|h| h.1).map(f32::to_degrees), hsi.and_then(|h| h.2));
    let r = readings(a, &c, waypoint);
    drive(parts.iter_mut(), a, &c, r, time.delta_secs(), &mut meshes);
}

/// A menu scene's cockpit (`menu_scene`): its aircraft as it flies there, for its instruments
/// and its night lighting.
#[derive(Resource, Clone)]
pub struct SceneAircraft {
    pub aircraft: crate::flight::Aircraft,
    pub seat: super::scene::Seat,
    /// Seconds of the day.
    pub clock: f32,
    /// The bearing (degrees, true) and distance (km) of a made-up waypoint, for the HSI.
    pub waypoint: (f32, f32),
}

impl SceneAircraft {
    /// The aircraft flown (None at a console).
    pub fn kind(&self) -> Option<crate::aircraft::AircraftKind> {
        match self.seat {
            super::scene::Seat::Cockpit(k) | super::scene::Seat::Crew(k) => Some(k),
            super::scene::Seat::Console(_) => None,
        }
    }
}

/// The menu scene's instruments, as `animate` the flight's.
pub(super) fn animate_scene(
    scene: Option<Res<SceneAircraft>>,
    time: Res<Time>,
    mut parts: Parts,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some((s, kind)) = scene.as_ref().and_then(|s| Some((s, s.kind()?))) else { return };
    if parts.is_empty() {
        return;
    }
    let a = &s.aircraft;
    let c = crate::panel::DialContext {
        kind,
        clock: s.clock,
        antenna: (0.0, 0.0),
        power: true,
        apu: (0.0, crate::flight::start::AMBIENT),
    };
    let r = readings(a, &c, (Some(s.waypoint.0), Some(s.waypoint.1)));
    drive(parts.iter_mut(), a, &c, r, time.delta_secs(), &mut meshes);
}

/// What aircraft `a` gives its instruments (`waypoint`: the bearing in degrees, true, and the
/// distance in km).
fn readings(
    a: &crate::flight::Aircraft,
    c: &crate::panel::DialContext,
    waypoint: (Option<f32>, Option<f32>),
) -> Readings {
    let (heading, pitch, roll) = a.euler();
    Readings {
        feet: dial_value_of(a, c, Dial::Altimeter),
        // The radar's height within its attitude limits.
        radar: (pitch.to_degrees().abs() <= RADALT_LIMITS.0
            && roll.to_degrees().abs() <= RADALT_LIMITS.1)
            .then(|| dial_value_of(a, c, Dial::RadarAlt)),
        powered: {
            let e = crate::panel::engines_of(c.kind, a);
            e.core.iter().take(e.engines.max(1)).any(|&r| r >= POWER_RPM)
        },
        sound: crate::hud::speed_of_sound(a.altitude).1 / KNOT_FT_S,
        heading: heading.to_degrees(),
        roll: roll.to_degrees(),
        bearing: waypoint.0,
        range: waypoint.1,
        aoa: dial_value_of(a, c, Dial::Aoa),
    }
}

/// Moves `parts` to what aircraft `a`'s dials show (`dt`: seconds since the last frame).
fn drive<'a>(
    parts: impl Iterator<Item = (Mut<'a, InstrumentPart>, Mut<'a, Transform>, Option<&'a Belt>)>,
    a: &crate::flight::Aircraft,
    c: &crate::panel::DialContext,
    r: Readings,
    dt: f32,
    meshes: &mut Assets<Mesh>,
) {
    // The ball: the world as the aircraft sees it (`ball_rotation`); a two-axis one without
    // the heading.
    let ball = ball_rotation(a.orientation);
    let ball2 = ball_rotation(without_heading(a.orientation));
    let k = 1.0 - (-FOLLOW * dt).exp();
    for (mut part, mut t, belt) in parts {
        let rest = part.rest;
        if part.motion == Motion::Ball {
            let turn = if part.role == Role::PitchRoll { ball2 } else { ball };
            let want = rest.with_rotation(turn * rest.rotation);
            if *t != want {
                *t = want;
            }
            continue;
        }
        let (value, aux) = match part.role {
            Role::Value | Role::Max | Role::Min | Role::Hours | Role::Minutes | Role::Seconds => {
                (dial_value_of(a, c, part.dial), 0.0)
            }
            Role::Aux => (0.0, dial_aux_of(a, c, part.dial)),
            _ => (0.0, 0.0),
        };
        let want = target(&mut part, r, value, aux);
        // (A vernier wraps round: as it is.)
        let shown = if part.role.direct(part.motion) || part.modulo > 0.0 || part.shown.is_nan() {
            want
        } else if part.role.round() {
            // The short way round.
            let d = (want - part.shown + 180.0).rem_euclid(360.0) - 180.0;
            (part.shown + d * k + 180.0).rem_euclid(360.0) - 180.0
        } else {
            part.shown + (want - part.shown) * k
        };
        if shown == part.shown {
            continue;
        }
        part.shown = shown;
        if part.motion == Motion::Belt {
            if let Some(b) = belt
                && let Some(mut m) = meshes.get_mut(&b.mesh)
            {
                let uv: Vec<[f32; 2]> = b.rest.iter().map(|&[u, v]| [u + shown, v]).collect();
                m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            }
            continue;
        }
        // (glTF frame: the face towards +Z, up +Y; a drum turns about +X.)
        *t = match part.motion {
            Motion::Counter => rest
                .with_rotation(rest.rotation * Quat::from_rotation_x(-(shown * 36.0).to_radians())),
            Motion::Tape => {
                rest.with_rotation(rest.rotation * Quat::from_rotation_x(-shown.to_radians()))
            }
            Motion::Flag => {
                rest.with_translation(rest.translation - Vec3::Y * part.slide * (1.0 - shown))
            }
            Motion::Slide => rest.with_translation(rest.translation + Vec3::Y * shown),
            Motion::Bar => {
                rest.with_scale(rest.scale * Vec3::new(1.0, shown.clamp(1e-3, 1.0), 1.0))
            }
            Motion::Turn | Motion::Ball | Motion::Belt => {
                rest.with_rotation(rest.rotation * Quat::from_rotation_z(-shown.to_radians()))
            }
        };
    }
}

/// The attitude ball's turn in its instrument (glTF frame: x right, y up, z towards the
/// pilot) for the aircraft's orientation (body x right, y up, z aft; world x east, y up, z
/// south): the ball is the world seen from inside it, mirrored front to back (its picture is
/// on the outside, the nose's direction facing the pilot).
pub fn ball_rotation(orientation: Quat) -> Quat {
    Quat::from_xyzw(orientation.x, orientation.y, -orientation.z, orientation.w)
}

/// The aircraft's orientation turned back to north (its pitch and roll alone): what a two-axis
/// attitude ball shows.
pub fn without_heading(orientation: Quat) -> Quat {
    let nose = orientation * Vec3::NEG_Z;
    let yaw = (-nose.x).atan2(-nose.z);
    Quat::from_rotation_y(-yaw) * orientation
}

/// Feet a second in a knot.
const KNOT_FT_S: f32 = 1.6878;

/// The faces' picture while it loads, None once [`prepare_texture`] has made theirs of it.
#[derive(Resource)]
pub struct InstrumentTexture(Option<Handle<Image>>);

impl InstrumentTexture {
    pub fn load(server: &AssetServer) -> Self {
        Self(Some(server.load(TEXTURE)))
    }
}

/// What the faces show until their picture has loaded.
pub fn blank_face(images: &mut Assets<Image>) -> Handle<Image> {
    images.add(Image::new_fill(
        bevy::render::render_resource::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    ))
}

/// Once the faces' picture has loaded, their material shows it: its colour with its mipmaps,
/// and what glows of it (the colour times its alpha).
pub(super) fn prepare_texture(
    mut tex: ResMut<InstrumentTexture>,
    mut images: ResMut<Assets<Image>>,
    mats: Res<super::CockpitMaterials>,
    mut materials: ResMut<Assets<super::shading::CockpitMaterial>>,
) {
    let Some(source) = tex.0.as_ref() else { return };
    let Some(image) = images.get(source) else { return };
    let (w, h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_ref().filter(|d| d.len() == w * h * 4) else {
        warn!("instruments: {TEXTURE} is not 8-bit RGBA");
        tex.0 = None;
        return;
    };
    let mut colour = data.clone();
    let mut glow = data.clone();
    let pixels = colour.as_chunks_mut::<4>().0.iter_mut().zip(glow.as_chunks_mut::<4>().0);
    for (c, g) in pixels {
        let a = c[3] as u32;
        for v in &mut g[..3] {
            *v = ((*v as u32 * a + 127) / 255) as u8;
        }
        c[3] = 255;
        g[3] = 255;
    }
    let base = mipmapped(image, colour, w, h);
    let glow = mipmapped(image, glow, w, h);
    // New images, not new data in the blank ones: a material keeps the textures it was made
    // with, so its dials stayed blank until the light in the cockpit changed. It waits for
    // images it does not have yet.
    if let Some(mut m) = materials.get_mut(&mats.inst_face) {
        m.base.base_color_texture = Some(images.add(base));
        m.base.emissive_texture = Some(images.add(glow));
    }
    tex.0 = None;
}

/// `like` with `data` as its first level and the mip levels after it, sampled trilinear and
/// anisotropic.
fn mipmapped(like: &Image, data: Vec<u8>, w: usize, h: usize) -> Image {
    let levels = crate::canvas::mip_sizes(w, h, TEXTURE_MIPS);
    let mut all = data;
    all.resize(levels.iter().map(|(w, h)| w * h * 4).sum(), 0);
    crate::canvas::build_mips(&mut all, w, h, levels.len());
    let mut image = like.clone();
    image.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.data = Some(all);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        anisotropy_clamp: 16,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// The instruments' ink's glow at full night: their thinner strokes than the atlas dials'
/// read as bright as those.
const INK_GLOW: f32 = 1.4;

/// The instruments' glow at night: their ink in the night lighting's colour, as bright as the
/// atlas dials' (`displays::backlight_table`), fading in with the flood light.
pub(super) fn instrument_light(
    share: Res<super::NightShare>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    mats: Res<super::CockpitMaterials>,
    mut materials: ResMut<Assets<super::shading::CockpitMaterial>>,
    scene: Option<Res<SceneAircraft>>,
) {
    let glow = match super::shown_light(&settings, manning.as_deref(), scene.as_deref()) {
        Some(l) if share.night > 0.0 => l.ink() * (share.night * INK_GLOW),
        _ => LinearRgba::BLACK,
    };
    if materials.get(&mats.inst_face).is_some_and(|m| m.base.emissive != glow)
        && let Some(mut m) = materials.get_mut(&mats.inst_face)
    {
        m.base.emissive = glow;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(role: Role, scale: &[(f32, f32)], park: f32) -> InstrumentPart {
        let flat: Vec<f32> = scale.iter().flat_map(|&(v, a)| [v, a]).collect();
        let extras = serde_json::json!({"scale": flat, "park": park});
        InstrumentPart::new(Dial::Altimeter, (role, Motion::Turn), Transform::IDENTITY, &extras)
    }

    fn readings(feet: f32, radar: Option<f32>, powered: bool) -> Readings {
        Readings { feet, radar, powered, sound: 661.0, ..default() }
    }

    #[test]
    fn the_faces_picture_reaches_their_material() {
        use super::super::{CockpitMaterials, setup_materials, shading::CockpitMaterial};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Image>().init_asset::<CockpitMaterial>();
        app.add_systems(Startup, setup_materials).add_systems(Update, prepare_texture);
        app.update();
        let shown = |app: &App| {
            let mats = app.world().resource::<CockpitMaterials>();
            let m = app.world().resource::<Assets<CockpitMaterial>>().get(&mats.inst_face);
            let m = &m.unwrap().base;
            [m.base_color_texture.clone().unwrap(), m.emissive_texture.clone().unwrap()]
        };
        let blank = shown(&app);

        // The picture loads after the material was first drawn.
        let source = app.world().resource::<InstrumentTexture>().0.clone().unwrap();
        let picture = Image::new_fill(
            bevy::render::render_resource::Extent3d { width: 64, height: 64, ..default() },
            bevy::render::render_resource::TextureDimension::D2,
            &[200, 100, 50, 51],
            TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default(),
        );
        app.world_mut().resource_mut::<Assets<Image>>().insert(&source, picture).unwrap();
        app.update();

        let faces = shown(&app);
        let images = app.world().resource::<Assets<Image>>();
        for (face, first) in faces.iter().zip([[200, 100, 50, 255], [40, 20, 10, 255]]) {
            // Other images than the blank ones: the material is drawn anew with them.
            assert!(!blank.contains(face));
            let face = images.get(face).unwrap();
            assert_eq!(face.data.as_ref().unwrap()[..4], first);
            assert!(face.texture_descriptor.mip_level_count > 1);
        }
        assert!(app.world().resource::<InstrumentTexture>().0.is_none());
    }

    #[test]
    fn altimeter_drums_and_pointer() {
        // 12,345 ft: 1 / 2 / 3.45 on the drums, the pointer at 345/1000 of a turn.
        let mut p = part(Role::Alt100, &[], 0.0);
        assert!((target(&mut p, readings(12345.0, None, true), 0.0, 0.0) - 124.2).abs() < 0.01);
        assert!((drum_digits(12345.0, 100.0, 100.0) - 3.45).abs() < 1e-3);
        assert_eq!(drum_digits(12345.0, 1000.0, 100.0), 2.0);
        assert_eq!(drum_digits(12345.0, 10000.0, 100.0), 1.0);
        // 9,950 ft: the thousands drum half way from 9 to 0, the ten thousands from the striped
        // flag to 1.
        assert!((drum_digits(9950.0, 1000.0, 100.0) - 9.5).abs() < 1e-3);
        assert!((drum_digits(9950.0, 10000.0, 100.0) - 0.5).abs() < 1e-3);
        // Below 10,000 ft the ten thousands drum shows the flag (its cell 0).
        assert_eq!(drum_digits(8000.0, 10000.0, 100.0), 0.0);
        assert_eq!(drum_digits(10000.0, 10000.0, 100.0), 1.0);
    }

    #[test]
    fn radar_altimeter_parks_without_a_height() {
        let scale = [(0.0, 0.0), (100.0, 44.0), (200.0, 86.0), (5000.0, 322.0)];
        let mut p = part(Role::RadAlt, &scale, 344.0);
        assert_eq!(target(&mut p, readings(0.0, Some(150.0), true), 0.0, 0.0), 65.0);
        assert_eq!(target(&mut p, readings(0.0, Some(8000.0), true), 0.0, 0.0), 344.0);
        assert_eq!(target(&mut p, readings(0.0, None, true), 0.0, 0.0), 344.0);
        assert_eq!(target(&mut p, readings(0.0, Some(300.0), false), 0.0, 0.0), 344.0);
    }

    #[test]
    fn flags_show_unpowered() {
        let mut p = part(Role::Stby, &[], 0.0);
        assert_eq!(target(&mut p, readings(0.0, None, false), 0.0, 0.0), 1.0);
        let mut p = part(Role::Off, &[], 0.0);
        assert_eq!(target(&mut p, readings(0.0, None, true), 0.0, 0.0), 0.0);
    }

    #[test]
    fn memory_pointers_keep_the_extremes() {
        let g = [(-4.0, 182.0), (10.0, 490.0)];
        let (mut max, mut min) = (part(Role::Max, &g, 0.0), part(Role::Min, &g, 0.0));
        let r = readings(0.0, None, true);
        for v in [1.0, 5.0, 2.0, -1.5, 1.0] {
            target(&mut max, r, v, 0.0);
            target(&mut min, r, v, 0.0);
        }
        assert_eq!(target(&mut max, r, 1.0, 0.0), 270.0 + 5.0 * 22.0);
        assert_eq!(target(&mut min, r, 1.0, 0.0), 270.0 - 1.5 * 22.0);
    }

    #[test]
    fn clock_hands() {
        let twelve = [(0.0, 0.0), (12.0, 360.0)];
        let sixty = [(0.0, 0.0), (60.0, 360.0)];
        let r = readings(0.0, None, true);
        // 15:30:15.
        let t = 15.0 * 3600.0 + 30.0 * 60.0 + 15.0;
        assert!((target(&mut part(Role::Hours, &twelve, 0.0), r, t, 0.0) - 105.125).abs() < 1e-3);
        assert!((target(&mut part(Role::Minutes, &sixty, 0.0), r, t, 0.0) - 181.5).abs() < 1e-3);
        assert!((target(&mut part(Role::Seconds, &sixty, 0.0), r, t, 0.0) - 90.0).abs() < 1e-3);
    }

    #[test]
    fn vernier_and_total_drums() {
        let r = readings(0.0, None, true);
        // 873 deg C: the vernier's needle at 7 tens (its sub-dial's 0..10 a turn).
        let extras =
            serde_json::json!({"scale": [0.0, 0.0, 10.0, 360.0], "divide": 10.0, "modulo": 10.0});
        let mut v = InstrumentPart::new(
            Dial::Ftit,
            (Role::Value, Motion::Turn),
            Transform::IDENTITY,
            &extras,
        );
        assert!((target(&mut v, r, 873.0, 0.0) - 262.8).abs() < 1e-3);
        // 10,350 lbs on 10,000 / 1000 / 100 lb drums: 1, 0, 3.5.
        let drum = |place: f32| {
            let extras = serde_json::json!({"place": place, "lowest": 100.0});
            InstrumentPart::new(
                Dial::Fuel,
                (Role::Value, Motion::Counter),
                Transform::IDENTITY,
                &extras,
            )
        };
        assert_eq!(target(&mut drum(10000.0), r, 10350.0, 0.0), 1.0);
        assert_eq!(target(&mut drum(1000.0), r, 10350.0, 0.0), 0.0);
        assert!((target(&mut drum(100.0), r, 10350.0, 0.0) - 3.5).abs() < 1e-3);
    }

    /// The Mach card turned by the speed of sound on the logarithmic knots scale puts each Mach
    /// mark under the needle at that Mach number's knots (instrument_spec.py `mach_angle`).
    #[test]
    fn mach_card_reads_true() {
        let k = 330.0 / (850.0f32 / 80.0).ln();
        let scale: Vec<(f32, f32)> =
            (8..=85).map(|i| i as f32 * 10.0).map(|v| (v, k * (v / 80.0).ln())).collect();
        let r = Readings { sound: 590.0, ..readings(0.0, None, true) };
        let card = target(&mut part(Role::Sound, &scale, 0.0), r, 0.0, 0.0);
        for mach in [0.6f32, 0.9, 1.2] {
            let needle = Scale(scale.clone()).angle(mach * 590.0);
            assert!((card + k * mach.ln() - needle).abs() < 0.3, "Mach {mach}");
        }
    }

    /// The ball shows the nose's direction to the pilot: level on north the horizon across
    /// its middle; nose up the sky's mark at its pitch comes to the front; banked right the
    /// horizon's right end rises; turned right the eastern marks come round to the front.
    #[test]
    fn ball_turns_with_the_attitude() {
        use crate::flight::Aircraft;
        // A ball point (glTF frame) showing the world direction at heading, pitch (degrees).
        let mark = |h: f32, p: f32| {
            let (h, p) = (h.to_radians(), p.to_radians());
            Vec3::new(p.cos() * h.sin(), p.sin(), p.cos() * h.cos())
        };
        let front = |q: Quat, h: f32, p: f32| ball_rotation(q) * mark(h, p);
        let level = Aircraft::from_euler(0.0, 0.0, 0.0);
        assert!(front(level, 0.0, 0.0).abs_diff_eq(Vec3::Z, 1e-5));
        let up = Aircraft::from_euler(0.0, 10f32.to_radians(), 0.0);
        assert!(front(up, 0.0, 10.0).abs_diff_eq(Vec3::Z, 1e-5));
        let east = Aircraft::from_euler(90f32.to_radians(), 0.0, 0.0);
        assert!(front(east, 90.0, 0.0).abs_diff_eq(Vec3::Z, 1e-5));
        // Banked right 30 degrees: the horizon's east end (to the right) rises.
        let bank = Aircraft::from_euler(0.0, 0.0, 30f32.to_radians());
        let right = front(bank, 90.0, 0.0);
        assert!(right.y > 0.4 && right.x > 0.8, "{right}");
    }

    /// A two-axis ball shows the pitch and the roll alone, whatever the heading.
    #[test]
    fn two_axis_ball_keeps_its_ladder_in_front() {
        use crate::flight::Aircraft;
        let mark = |p: f32| {
            let p = p.to_radians();
            Vec3::new(0.0, p.sin(), p.cos())
        };
        for heading in [0.0f32, 90.0, 200.0, 315.0] {
            let up = Aircraft::from_euler(heading.to_radians(), 15f32.to_radians(), 0.0);
            let front = ball_rotation(without_heading(up)) * mark(15.0);
            assert!(front.abs_diff_eq(Vec3::Z, 1e-4), "heading {heading}: {front}");
            let banked = Aircraft::from_euler(heading.to_radians(), 0.0, 30f32.to_radians());
            let level =
                ball_rotation(without_heading(Aircraft::from_euler(0.0, 0.0, 30f32.to_radians())));
            // (The same turn: q or -q.)
            let q = ball_rotation(without_heading(banked));
            assert!(q.dot(level).abs() > 1.0 - 1e-5, "heading {heading}");
        }
    }

    #[test]
    fn hsi_parts() {
        let rel = [(-360.0, -360.0), (360.0, 360.0)];
        let r = Readings {
            heading: 350.0,
            bearing: Some(20.0),
            range: Some(42.5),
            ..readings(0.0, None, true)
        };
        // The pointer 30 degrees right of the nose, round past north.
        assert!((target(&mut part(Role::Bearing, &rel, 90.0), r, 0.0, 0.0) - 30.0).abs() < 1e-3);
        // Parked without a waypoint.
        let none = Readings { bearing: None, ..r };
        assert_eq!(target(&mut part(Role::Bearing, &rel, 90.0), none, 0.0, 0.0), 90.0);
        // The card turns against the heading.
        let card = [(0.0, 0.0), (360.0, -360.0)];
        assert_eq!(target(&mut part(Role::Heading, &card, 0.0), r, 0.0, 0.0), -350.0);
        // The range counter: 0 / 4 / 2.5.
        let counter = |place: f32| {
            let e = serde_json::json!({"place": place, "lowest": 1.0});
            InstrumentPart::new(Dial::Hsi, (Role::Range, Motion::Counter), Transform::IDENTITY, &e)
        };
        assert_eq!(target(&mut counter(100.0), r, 0.0, 0.0), 0.0);
        assert_eq!(target(&mut counter(10.0), r, 0.0, 0.0), 4.0);
        assert!((target(&mut counter(1.0), r, 0.0, 0.0) - 2.5).abs() < 1e-3);
    }

    #[test]
    fn tapes_bars_and_pointers() {
        let r = readings(0.0, None, true);
        // A tape drum: its value's mark's angle (higher values above the front).
        let tape = [(-5.0, 140.0), (35.0, -140.0)];
        let mut t = part(Role::Value, &tape, 0.0);
        t.motion = Motion::Tape;
        assert!((target(&mut t, r, 15.0, 0.0)).abs() < 1e-3);
        // A bar: the share of its height.
        let mut b = part(Role::Aux, &[(0.0, 0.0), (110.0, 1.0)], 0.0);
        b.motion = Motion::Bar;
        assert!((target(&mut b, r, 0.0, 55.0) - 0.5).abs() < 1e-5);
        // The F-111's fine altitude tape: its picture slides a period's worth (1000 ft) and
        // starts again, showing the hundreds; at rest it shows 500 ft at the index.
        let e =
            serde_json::json!({"scale": [0.0, 1.0 / 6.0, 1000.0, -1.0 / 6.0], "modulo": 1000.0});
        let mut fine = InstrumentPart::new(
            Dial::AltTapes,
            (Role::Value, Motion::Belt),
            Transform::IDENTITY,
            &e,
        );
        assert!(target(&mut fine, r, 7500.0, 0.0).abs() < 1e-5);
        assert!((target(&mut fine, r, 7750.0, 0.0) + 1.0 / 12.0).abs() < 1e-5);
    }

    const STYLES: [PanelStyle; 31] = [
        PanelStyle::Classic,
        PanelStyle::Modern,
        PanelStyle::F16,
        PanelStyle::Ah1z,
        PanelStyle::Tornado,
        PanelStyle::A10,
        PanelStyle::Rah66,
        PanelStyle::Av8b,
        PanelStyle::Oh58,
        PanelStyle::Ch47,
        PanelStyle::F22,
        PanelStyle::C5,
        PanelStyle::C130,
        PanelStyle::Ah64,
        PanelStyle::Ah64Cpg,
        PanelStyle::Oh58Cpg,
        PanelStyle::Rah66Cpg,
        PanelStyle::Mh60r,
        PanelStyle::Fa18e,
        PanelStyle::Ea18gEwo,
        PanelStyle::A6,
        PanelStyle::A6Bn,
        PanelStyle::F14,
        PanelStyle::F14Rio,
        PanelStyle::TornadoWso,
        PanelStyle::F111,
        PanelStyle::F111Wso,
        PanelStyle::F4e,
        PanelStyle::F4eWso,
        PanelStyle::F15e,
        PanelStyle::F15eWso,
    ];

    /// The JSON part of a .glb file.
    fn gltf_json(path: &std::path::Path) -> serde_json::Value {
        let d = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let len = u32::from_le_bytes(d[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&d[20..20 + len]).unwrap()
    }

    /// Every instrument a cockpit's layout names is placed in its model, every one the models
    /// place is in the library, and every moving part there has a role the game knows.
    #[test]
    fn cockpits_place_library_instruments() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let lib = gltf_json(&root.join(format!("assets/models/{LIBRARY}.glb")));
        let nodes = lib["nodes"].as_array().unwrap();
        let models: Vec<&str> = nodes
            .iter()
            .filter(|n| n["extras"]["instrument_model"].is_string())
            .map(|n| n["name"].as_str().unwrap())
            .collect();
        for n in nodes.iter().filter(|n| n["extras"]["part"].is_string()) {
            assert!(Role::of(&n["extras"]).is_some(), "{}: no role {}", n["name"], n["extras"]);
        }
        // Every library model the table names for a layout's dials and its attitude indicator
        // and HSI is there.
        for style in STYLES {
            let layout = super::super::layout::PanelLayout::for_style(style);
            let faces = super::super::displays::atlas_faces(&layout);
            let named = faces
                .iter()
                .filter_map(|(f, _)| face_model(style, *f))
                .chain([Dial::Adi, Dial::Hsi].into_iter().filter_map(|d| model_for(style, d)));
            for m in named {
                assert!(models.contains(&m), "{style:?}: {m} is not in the library");
            }
        }
        let mut placed = 0;
        for entry in std::fs::read_dir(root.join("assets-src/blend")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let Some(stem) = name.strip_suffix("_layout.json") else { continue };
            let layout: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let mut wanted: Vec<String> = layout["faces"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|f| f["instrument"].as_str().map(|m| format!("{}={m}", f["key"])))
                .collect();
            // The attitude indicator's and the HSI's.
            if let Some(screens) = layout["screen_instruments"].as_object() {
                for (name, m) in screens {
                    let key = if name == "adi" { "Screen(Adi)" } else { "Screen(Hsi)" };
                    wanted.push(format!("\"{key}\"={}", m.as_str().unwrap()));
                }
            }
            let model = gltf_json(&root.join(format!("assets/models/{stem}.glb")));
            let mut found: Vec<String> = model["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|n| {
                    let m = n["extras"]["instrument"].as_str()?;
                    assert!(models.contains(&m), "{stem}: {m} is not in the library");
                    Some(format!("{}={m}", n["extras"]["atlas_face"]))
                })
                .collect();
            // (A copilot's copy of an instrument places it twice.)
            wanted.sort();
            found.sort();
            found.dedup();
            assert_eq!(wanted, found, "{stem}: rebuild it (tools/models/instrument_ref.py)");
            placed += found.len();
        }
        assert!(placed > 0);
    }

    /// The classic F-117A panel (`PanelStyle::Classic`, a picture of the DOS era panel) keeps
    /// every dial on its atlas: no library instrument in its layout or its model.
    #[test]
    fn classic_cockpit_untouched() {
        use super::super::displays::atlas_faces;
        use super::super::layout::PanelLayout;
        for (face, _) in atlas_faces(&PanelLayout::classic()) {
            assert_eq!(face_model(PanelStyle::Classic, face), None, "{face:?}");
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let model = gltf_json(&root.join("assets/models/cockpit_classic.glb"));
        let nodes = model["nodes"].as_array().unwrap();
        assert!(nodes.iter().all(|n| n["extras"]["instrument"].is_null()));
        let materials: Vec<&str> = model["materials"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["name"].as_str())
            .collect();
        assert!(!materials.iter().any(|m| m.starts_with("inst_")), "{materials:?}");
    }

    /// Every needle the library turns on a scale has one, the radar altimeter's its park.
    #[test]
    fn needles_have_scales() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let lib = gltf_json(&root.join(format!("assets/models/{LIBRARY}.glb")));
        for n in lib["nodes"].as_array().unwrap() {
            let e = &n["extras"];
            let Some((role, motion)) = Role::of(e) else { continue };
            let p = InstrumentPart::new(Dial::Altimeter, (role, motion), Transform::IDENTITY, e);
            let scaled = !matches!(motion, Motion::Counter | Motion::Flag | Motion::Ball)
                && !matches!(role, Role::Alt100);
            assert_eq!(p.scale.is_some(), scaled, "{}", n["name"]);
            if role == Role::RadAlt {
                assert!(p.park > 300.0);
            }
        }
    }
}
