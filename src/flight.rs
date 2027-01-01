//! Player flight models. The classic one is a frame-based F-117A flight step, integrated per
//! second instead of per frame; the modern one (`jsb`, `modern`) is a six-degree-of-freedom model with
//! fly-by-wire control laws, tuned to the same performance. Both share the engine, fuel and
//! ground contact rules below.
//!
//! Classic model: State is kept in the classic units so the table constants apply directly:
//! velocity = knots * 27, angles in BAM
//! (0x10000 = 360 degrees), altitude and positions in world units ("feet"), thrust 0..100,
//! g in 1/16 g. Per-frame terms that the classic step does not divide by fs (stall nose drop) are
//! scaled with a nominal 15 frames per sim second.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::input::{Action, ActionEvent, FlightControls};
use crate::settings::{Settings, SetupSet};
use crate::world::{Theater, WU, WorldPos, bevy_to_wu, wu_to_bevy};

pub mod apu;
pub mod arrest;
pub mod catapult;
pub mod checklist;
pub mod ground;
pub mod heli;
pub mod jsb;
pub mod modern;
pub mod start;
pub mod terrain_follow;

pub struct FlightPlugin;

impl Plugin for FlightPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(any(target_arch = "wasm32", target_os = "android"))]
        app.add_plugins(jsb::files::plugin);
        app.insert_resource(FlightConstants::default())
            .init_resource::<terrain_follow::TerrainRadar>()
            .add_systems(
                OnEnter(crate::settings::AppState::Flight),
                apply_settings.in_set(SetupSet::Mission),
            )
            .add_systems(
                Update,
                (handle_actions, terrain_follow::scan, step_flight)
                    .chain()
                    .in_set(FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FlightSystems;

/// The flown aircraft's constants; crash protection picks the "no crashes" landing skill (before the combat simulation starts).
fn apply_settings(
    settings: Res<Settings>,
    mut k: ResMut<FlightConstants>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
) {
    // A campaign's rules are its host's (a coop server's).
    let no_crashes = campaign.map_or(settings.no_crashes, |c| c.rules.no_crashes);
    *k = constants_for(settings.aircraft, no_crashes);
}

/// The constants of an aircraft, crash protection picking the "no crashes" landing skill.
pub fn constants_for(aircraft: crate::aircraft::AircraftKind, no_crashes: bool) -> FlightConstants {
    let mut k = aircraft.spec().flight();
    k.landing = if no_crashes { 0 } else { 1 };
    k
}

/// BAM -> radians.
pub fn bam(v: f32) -> f32 {
    v / 65536.0 * TAU
}

/// Radians -> BAM.
pub fn to_bam(r: f32) -> f32 {
    r / TAU * 65536.0
}

/// Flight tables: the load factor of a level turn by bank, and the take-off runway direction per
/// classic theater (assets/sim/units.ron).
#[derive(Resource)]
pub struct SimTables {
    /// Sixteenths of a g by bank in steps of 360/256 degrees (`|roll| >> 8`), mirrored past 90.
    pub roll_gee: Vec<u8>,
    /// Runway direction per theater.
    pub start_dir: Vec<i16>,
}

/// Highest load factor a bank alone asks for (sixteenths of a g).
const MAX_BANK_GEE: f32 = 9.0 * 16.0;
/// One knot in the flight models' world units per second (velocity units are knots * 27, and
/// a speed of `velocity / 16` wu/s).
pub const KNOT_WU: f32 = 27.0 / 16.0;
/// The tightest turn (radius, m) nosewheel steering makes on the ground: the aircraft turns
/// about its wheels only as it rolls, never on the spot.
const TAXI_TURN_RADIUS_M: f32 = 12.0;

/// The fastest a rolling aircraft turns on its wheels (rad/s) at ground speed `wu_s` (world
/// units a second): none standing still.
pub(crate) fn taxi_yaw_limit(wu_s: f32) -> f32 {
    wu_s.abs() * crate::world::WU as f32 / TAXI_TURN_RADIUS_M
}

impl SimTables {
    pub fn load() -> Self {
        let roll_gee = (0..128)
            .map(|i| {
                let bank =
                    (if i < 64 { i } else { 127 - i }) as f32 * std::f32::consts::TAU / 256.0;
                (16.0 / bank.cos().max(1e-3)).min(MAX_BANK_GEE).round() as u8
            })
            .collect();
        let text = crate::asset_path::read_to_string("sim/units.ron").unwrap_or_default();
        let start_dir = match stealth_sim::units::tables(&text) {
            Ok(t) => t.start_dir.to_vec(),
            Err(e) => {
                warn!("sim/units.ron: {e:#}");
                vec![1; 9]
            }
        };
        Self { roll_gee, start_dir }
    }
}

/// Flight model constants of the flown aircraft (F-117A defaults, F-15 SE II values in comments).
#[derive(Resource, Debug, Clone)]
pub struct FlightConstants {
    /// Gravity term in the target speed: sinMul(pitch, 120) (F-15: 80).
    pub gravity_term: f32,
    /// Thrust to knots: *720/100 (F-15: *8; the F-16's dry thrust, its afterburner adds more).
    pub thrust_to_knots: f32,
    pub max_knots: f32,
    /// 1 g stall speed at sea level, knots (F-15: 100).
    pub stall_knots: f32,
    /// Velocity lag time constant (s).
    pub speed_lag: f32,
    /// How its engine starts (None: it always runs, `start`).
    pub start: Option<start::StartSpec>,
    /// Engine spool: thrust += (set - thrust) / spool_div per second.
    pub spool_div: f32,
    /// Fuel burn every 2 s: set^2 / fuel_div + 2 (F-15: 750); at idle `IDLE_FUEL`.
    pub fuel_div: f32,
    /// Nominal frames per sim second, for per-frame terms.
    pub fs: f32,
    /// Landing skill L: 0 no crashes, 1 easy, 2 realistic.
    pub landing: u8,
    /// Starting fuel (lbs).
    pub fuel: f32,
    /// Bingo fuel (lbs): below it the low-fuel light blinks and the LOW FUEL caution shows,
    /// about what gets the aircraft home with a reserve.
    pub bingo: f32,
    /// Classic model: highest load factor (1/16 g) and roll rate factor.
    pub max_gees: f32,
    pub roll_rate: f32,
    /// Modern model airframe.
    pub aero: modern::Aero,
    /// The aircraft's file for the six-degree-of-freedom model (`jsb::airframe`), if it has one.
    pub fdm: &'static str,
    /// Helicopters: the rotor, flown by the helicopter model (`heli`) instead.
    pub heli: Option<heli::Rotor>,
    /// Ground vehicles: the wheels, driven by the ground model (`ground`) instead.
    pub ground: Option<ground::Vehicle>,
    /// The autopilot follows the terrain (`terrain_follow`) instead of holding the altitude.
    pub terrain_following: bool,
    /// Always flies the modern model (the classic one's speed formula has no room for a heavy's
    /// fuel load).
    pub modern_only: bool,
}

impl Default for FlightConstants {
    fn default() -> Self {
        Self {
            gravity_term: 120.0,
            thrust_to_knots: 7.2,
            max_knots: 899.0,
            stall_knots: 120.0,
            speed_lag: 16.0,
            start: None,
            spool_div: 4.0,
            fuel_div: 1000.0,
            fs: 15.0,
            landing: 1,
            fuel: 10000.0,
            bingo: 2000.0,
            max_gees: 128.0,
            roll_rate: 1.0,
            aero: modern::Aero::F117,
            fdm: "f117",
            heli: None,
            ground: None,
            terrain_following: false,
            modern_only: false,
        }
    }
}

impl FlightConstants {
    /// The engine has an afterburner.
    pub fn afterburner(&self) -> bool {
        self.heli.is_none() && self.ground.is_none() && self.aero.ab_thrust_ratio > 0.0
    }

    /// A ground vehicle (it drives, never flies).
    pub fn vehicle(&self) -> bool {
        self.ground.is_some()
    }

    /// F-117A: the classic game's figures.
    pub fn f117() -> Self {
        Self { fdm: "f117", ..default() }
    }

    /// F-16C: the F-15's gravity term, faster, 9 g and a quicker roll.
    pub fn f16() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.0,
            max_knots: 1150.0,
            stall_knots: 110.0,
            fuel_div: 750.0,
            bingo: 2000.0,
            max_gees: 144.0,
            roll_rate: 1.6,
            start: Some(start::StartSpec::F16),
            aero: modern::Aero::F16,
            fdm: "f16",
            ..default()
        }
    }

    /// F-22A: as the F-16's, faster (it cruises supersonic without the afterburner), 18,000 lb
    /// of fuel for its two F119s.
    pub fn f22() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.6,
            max_knots: 1300.0,
            stall_knots: 110.0,
            fuel_div: 750.0,
            fuel: 18000.0,
            bingo: 3000.0,
            max_gees: 144.0,
            roll_rate: 1.6,
            aero: modern::Aero::F22,
            fdm: "f22",
            ..default()
        }
    }

    /// F-35C: one F135, Mach 1.6, 7.5 g, 19,750 lb of fuel inside (the most of the fighters), a
    /// slow carrier approach on its big wing.
    pub fn f35c() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 6.8,
            max_knots: 1050.0,
            stall_knots: 110.0,
            fuel_div: 750.0,
            fuel: 19750.0,
            bingo: 3000.0,
            max_gees: 120.0,
            roll_rate: 1.4,
            aero: modern::Aero::F35C,
            fdm: "f35c",
            ..default()
        }
    }

    /// Rafale C: two M88s, Mach 1.1 on the deck and Mach 1.8 high up, supersonic at altitude
    /// without the afterburners, 9 g, a fast roll, 10,400 lb of fuel inside; its terrain
    /// following.
    pub fn rafale() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.4,
            max_knots: 1150.0,
            stall_knots: 115.0,
            fuel_div: 900.0,
            fuel: 10360.0,
            bingo: 2000.0,
            max_gees: 144.0,
            roll_rate: 1.7,
            aero: modern::Aero::RAFALE,
            fdm: "rafale",
            terrain_following: true,
            ..default()
        }
    }

    /// Typhoon: two EJ200s, Mach 1.25 on the deck and Mach 2 high up, supercruising at altitude,
    /// 9 g, a fast roll, 11,000 lb of fuel inside.
    pub fn typhoon() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.6,
            max_knots: 1250.0,
            stall_knots: 120.0,
            fuel_div: 950.0,
            fuel: 11000.0,
            bingo: 2000.0,
            max_gees: 144.0,
            roll_rate: 1.8,
            aero: modern::Aero::TYPHOON,
            fdm: "typhoon",
            ..default()
        }
    }

    /// F/A-18E: slower than the F-16 (Mach 1.6), 7.5 g, a slower roll, 14,400 lb of fuel for its
    /// two F414s.
    pub fn fa18e() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 6.8,
            max_knots: 1050.0,
            stall_knots: 110.0,
            fuel_div: 750.0,
            fuel: 14400.0,
            bingo: 2500.0,
            max_gees: 120.0,
            roll_rate: 1.4,
            start: Some(crate::cold::hornet::F414),
            aero: modern::Aero::FA18E,
            fdm: "fa18e",
            ..default()
        }
    }

    /// F-14B Tomcat: Mach 1.2 low down and about Mach 1.9 high up with the afterburners, a
    /// slow approach with its wings forward and its flaps out, 6.5-7 g, 16,200 lb of fuel for
    /// its two F110s; its wings sweep back with the Mach number.
    pub fn f14b() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.0,
            max_knots: 1200.0,
            stall_knots: 120.0,
            fuel_div: 900.0,
            fuel: 16200.0,
            bingo: 3000.0,
            max_gees: 120.0,
            roll_rate: 1.2,
            start: Some(crate::cold::tomcat::F110),
            aero: modern::Aero::F14B,
            fdm: "f14b",
            ..default()
        }
    }

    /// F-4E Phantom II: two J79 turbojets, Mach 1.2 low down and past Mach 2 high up with the
    /// afterburners, 12,900 lb of fuel burnt fast, 7.33 g; a fast approach on its blown flaps.
    pub fn f4e() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.0,
            max_knots: 1250.0,
            stall_knots: 135.0,
            fuel_div: 1000.0,
            fuel: 12900.0,
            bingo: 2500.0,
            max_gees: 117.0,
            roll_rate: 1.2,
            start: Some(crate::cold::phantom::J79),
            aero: modern::Aero::F4E,
            fdm: "f4e",
            ..default()
        }
    }

    /// F-15E Strike Eagle: two F100-PW-229s, Mach 1.2 on the deck and past Mach 2 high up with
    /// the afterburners, 9 g, 22,900 lb of fuel in its internal and conformal tanks; its
    /// autopilot follows the terrain (the LANTIRN navigation pod's radar).
    pub fn f15e() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.2,
            max_knots: 1300.0,
            stall_knots: 125.0,
            fuel_div: 1400.0,
            fuel: 22900.0,
            bingo: 4000.0,
            max_gees: 144.0,
            roll_rate: 1.4,
            start: Some(crate::cold::strike_eagle::F100),
            aero: modern::Aero::F15E,
            fdm: "f15e",
            terrain_following: true,
            ..default()
        }
    }

    /// F-111F Aardvark: Mach 1.2 on the deck and about Mach 2 high up with the afterburners,
    /// heavy and slow to turn, 32,000 lb of fuel for its two TF30s; its wings sweep back with
    /// the Mach number and its autopilot follows the terrain.
    pub fn f111() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.0,
            max_knots: 1300.0,
            stall_knots: 130.0,
            fuel_div: 2000.0,
            fuel: 32000.0,
            bingo: 5000.0,
            max_gees: 110.0,
            roll_rate: 1.1,
            aero: modern::Aero::F111,
            fdm: "f111",
            terrain_following: true,
            ..default()
        }
    }

    /// Tornado IDS: as the F-16's, a little slower to roll and pull, 11,000 lb of fuel; the
    /// autopilot follows the terrain.
    pub fn tornado() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 7.0,
            max_knots: 1150.0,
            stall_knots: 125.0,
            fuel_div: 750.0,
            fuel: 11000.0,
            bingo: 2500.0,
            max_gees: 120.0,
            roll_rate: 1.3,
            aero: modern::Aero::TORNADO,
            fdm: "tornado",
            terrain_following: true,
            ..default()
        }
    }

    /// A-10C: slow (the classic model's top speed about 380 kt), 7.3 g, 10,700 lb of fuel burnt
    /// sparingly by its turbofans, started on the APU's air (`cold::a10`).
    pub fn a10() -> Self {
        Self {
            thrust_to_knots: 5.2,
            max_knots: 450.0,
            stall_knots: 115.0,
            fuel_div: 1300.0,
            fuel: 10700.0,
            bingo: 1800.0,
            max_gees: 117.0,
            roll_rate: 1.2,
            start: Some(crate::cold::a10::TF34),
            aero: modern::Aero::A10,
            fdm: "a10",
            ..default()
        }
    }

    /// A-6C Intruder: subsonic (the classic model's top speed about 520 kt with full tanks, 580
    /// kt at most), 6.5 g, a slow roll, 15,800 lb of fuel for its two J52 turbojets; the
    /// autopilot follows the terrain.
    pub fn a6() -> Self {
        Self {
            thrust_to_knots: 8.0,
            max_knots: 580.0,
            stall_knots: 110.0,
            fuel_div: 750.0,
            fuel: 15800.0,
            bingo: 3000.0,
            max_gees: 104.0,
            roll_rate: 1.2,
            aero: modern::Aero::A6,
            fdm: "a6",
            terrain_following: true,
            ..default()
        }
    }

    /// AV-8B Harrier II: vectored thrust, the classic model's top speed about 570 kt, 8 g; it
    /// starts with 6,000 lb of its 7,750 lb of fuel, light enough to take off vertically, and
    /// the Pegasus burns it fast.
    pub fn av8b() -> Self {
        Self {
            gravity_term: 80.0,
            thrust_to_knots: 6.2,
            max_knots: 600.0,
            stall_knots: 120.0,
            fuel_div: 800.0,
            fuel: 6000.0,
            bingo: 1500.0,
            max_gees: 128.0,
            roll_rate: 1.5,
            start: Some(crate::cold::av8b::PEGASUS),
            aero: modern::Aero::AV8B,
            fdm: "av8b",
            ..default()
        }
    }

    /// C-5 Galaxy: the modern model only; 150,000 lb of fuel (bingo 25,000) burnt by four F138s
    /// at about 32,000 lb an hour in the cruise, 2.5 g.
    pub fn c5() -> Self {
        Self {
            thrust_to_knots: 4.6,
            max_knots: 500.0,
            stall_knots: 125.0,
            fuel_div: 405.0,
            fuel: 150_000.0,
            bingo: 25_000.0,
            max_gees: 40.0,
            roll_rate: 0.4,
            aero: modern::Aero::C5,
            fdm: "c5",
            modern_only: true,
            ..default()
        }
    }

    /// AC-130 gunship: the modern model only; 30,000 lb of fuel (bingo 6,000), its four T56
    /// turboprops burning about 5,000 lb an hour in the orbit, 3 g.
    pub fn c130() -> Self {
        Self {
            thrust_to_knots: 3.0,
            max_knots: 330.0,
            stall_knots: 100.0,
            fuel_div: 8000.0,
            fuel: 30_000.0,
            bingo: 6_000.0,
            max_gees: 48.0,
            roll_rate: 0.6,
            aero: modern::Aero::C130,
            fdm: "c130",
            modern_only: true,
            ..default()
        }
    }

    /// UH-60A: the helicopter model; 2400 lb of fuel, bingo 400.
    pub fn uh60() -> Self {
        Self { fuel: 2400.0, bingo: 400.0, heli: Some(heli::Rotor::UH60), fdm: "uh60", ..default() }
    }

    /// AH-1Z: the helicopter model; 2600 lb of fuel, bingo 400.
    pub fn ah1z() -> Self {
        Self { fuel: 2600.0, bingo: 400.0, heli: Some(heli::Rotor::AH1Z), fdm: "ah1z", ..default() }
    }

    /// RAH-66: the helicopter model; 2600 lb of fuel, bingo 400.
    pub fn rah66() -> Self {
        Self {
            fuel: 2600.0,
            bingo: 400.0,
            heli: Some(heli::Rotor::RAH66),
            fdm: "rah66",
            ..default()
        }
    }

    /// OH-58D: the helicopter model; 750 lb of fuel, bingo 150.
    pub fn oh58() -> Self {
        Self { fuel: 750.0, bingo: 150.0, heli: Some(heli::Rotor::OH58), fdm: "oh58", ..default() }
    }

    /// MH-60R: the helicopter model; 4000 lb of fuel (with the cabin tank), bingo 600.
    pub fn mh60r() -> Self {
        Self {
            fuel: 4000.0,
            bingo: 600.0,
            heli: Some(heli::Rotor::MH60R),
            fdm: "mh60r",
            ..default()
        }
    }

    /// AH-64D: the helicopter model; 2500 lb of fuel, bingo 400.
    pub fn ah64() -> Self {
        Self {
            fuel: 2500.0,
            bingo: 400.0,
            heli: Some(heli::Rotor::AH64),
            fdm: "ah64",
            start: Some(crate::cold::apache::T700),
            ..default()
        }
    }

    /// HMMWV M1151: the ground model; 95 l of diesel (176 lb), bingo 30.
    pub fn humvee() -> Self {
        Self {
            fuel: 176.0,
            bingo: 30.0,
            landing: 0,
            ground: Some(ground::Vehicle::HUMVEE),
            ..default()
        }
    }

    /// CH-47F: the helicopter model; 6800 lb of fuel, bingo 1200.
    pub fn ch47() -> Self {
        Self {
            fuel: 6800.0,
            bingo: 1200.0,
            heli: Some(heli::Rotor::CH47),
            fdm: "ch47",
            ..default()
        }
    }
}

/// Why the flight ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FlightEnd {
    Crash,
    BadLanding,
    Landed,
}

/// Effects of combat damage on the flight model (set by the combat simulation).
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FlightDamage {
    /// ENG: thrust capped at this percentage.
    pub throttle_cap: Option<f32>,
    /// FC: extra stick jitter added to the turbulence term.
    pub stick_jitter: f32,
    /// AV: autopilot off and unavailable.
    pub autopilot_failed: bool,
    /// FIRE (fuel leak): extra fuel units lost per 2 s while the throttle is not idle.
    pub fuel_leak: f32,
    /// More than 8 hits: the stall nose drop is doubled.
    pub heavy_stall: bool,
    /// More than 4 hits: any fast ground contact outside a runway is fatal.
    pub fragile: bool,
    /// Damaged control surfaces (realistic damage): constant roll and pitch input, oscillating
    /// roll and pitch input amplitudes (fractions of full stick) and the oscillation period (s).
    pub roll_trim: f32,
    pub pitch_trim: f32,
    pub roll_swing: f32,
    pub pitch_swing: f32,
    pub swing_period: f32,
}

impl FlightDamage {
    /// Stick input (roll, pitch; fractions of full stick) the damaged control surfaces add at
    /// `t` seconds.
    pub fn control_bias(&self, t: f32) -> (f32, f32) {
        let s = if self.swing_period > 0.0 {
            (t * std::f32::consts::TAU / self.swing_period).sin()
        } else {
            0.0
        };
        (self.roll_trim + self.roll_swing * s, self.pitch_trim + self.pitch_swing * s)
    }
}

/// The player's aircraft state.
#[derive(Component, Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Aircraft {
    /// Orientation (Bevy frame: forward -Z, up Y).
    pub orientation: Quat,
    /// knots * 27
    pub velocity: f32,
    pub thrust: f32,
    pub set_thrust: f32,
    /// The afterburner (`FlightConstants::afterburner`): its setting past the throttle's
    /// detent (None: off; 0 lowest .. 1 full), and how far it is lit (0..1, it lights and
    /// goes out over a moment). The throttle is at full dry thrust while it is set.
    #[serde(default)]
    pub set_afterburner: Option<f32>,
    #[serde(default)]
    pub afterburner: f32,
    /// Each engine not running: being started, or shut down (`start`). None: it runs (with
    /// fuel left).
    #[serde(default)]
    pub cores: start::Cores,
    /// A helicopter's rotor speed its engines drive it to (1 = 100 %) while they are started or
    /// held back (`cold::apache`: the rotor brake, the power levers at IDLE); None: full speed.
    #[serde(default)]
    pub rotor_drive: Option<f32>,
    /// The engine control in its secondary mode (the F-16's ENG CONT switch): no afterburner.
    #[serde(default)]
    pub secondary_control: bool,
    /// A swing wing's position (`modern::SwingWing`): 0 fully forward .. 1 fully back.
    #[serde(default)]
    pub wing_sweep: f32,
    /// The wing sweep handle out of AUTO (the sweep keys): the wing sweeps back to this (0..1)
    /// or further where the schedule wants it further back, never forward of the schedule.
    /// None: AUTO.
    #[serde(default)]
    pub sweep_command: Option<f32>,
    /// A V/STOL type's nozzle lever (0 forward: the nozzles aft .. 1 pulled back to the braking
    /// stop, `modern::Vtol::max_nozzle`), and the nozzles' angle down from aft following it (rad).
    #[serde(default)]
    pub nozzle_lever: f32,
    #[serde(default)]
    pub nozzle: f32,
    /// World units ("feet") above sea level.
    pub altitude: f32,
    pub ground_altitude: f32,
    /// The ground's slope under the aircraft along its heading: the pitch and roll (rad) it
    /// stands at there (the rolling hills).
    #[serde(default)]
    pub ground_slope: (f32, f32),
    /// The ground under the aircraft is a carrier's deck.
    #[serde(default)]
    pub over_deck: bool,
    /// On a carrier's catapult, held for the launch or thrown off by it (`catapult`).
    #[serde(default)]
    pub catapult: Option<catapult::CatLaunch>,
    /// Landed on a carrier: caught by a wire, pulled to a stop (`arrest`).
    #[serde(default)]
    pub trap: Option<arrest::Trap>,
    /// wu per second along the flight path.
    pub climb_rate: f32,
    /// 1/16 g
    pub gees: f32,
    /// velocity units
    pub stall_speed: f32,
    /// lb, the external tanks' included.
    pub fuel: f32,
    /// lb of `fuel` in the external tanks: burnt first.
    #[serde(default)]
    pub ext_fuel: f32,
    /// External tanks whose fuel `ext_fuel` holds (`Aircraft::hang_tanks`).
    #[serde(default)]
    pub tanks: u8,
    pub gear_down: bool,
    pub flaps: bool,
    pub brakes: bool,
    pub bay_open: bool,
    /// Autopilot target altitude (viewZ), 0 = off.
    pub autopilot_alt: f32,
    /// The terrain following radar's flight path angle command (rad) while the autopilot
    /// follows the terrain, flown instead of the altitude hold.
    #[serde(skip)]
    pub tf_gamma: Option<f32>,
    /// The AI pilot's approach (`crew_landing`): the flight path angle (rad) the autopilot
    /// flies, passed on as `tf_gamma` by `terrain_follow::scan`.
    #[serde(skip)]
    pub glide: Option<f32>,
    /// The terrain following radar's height of what lies below (altitude units), mountains
    /// and objects included (`ground_altitude` is the flat ground's).
    #[serde(skip)]
    pub radar_ground: Option<f32>,
    /// While the AI flies for the pilot in the gunner's seat: the least altitude (altitude
    /// units) the ground ahead asks for now, each height less the climb there is time for on
    /// the way (`terrain_follow::scan`).
    #[serde(skip)]
    pub terrain_ahead: Option<TerrainAhead>,
    /// The AI pilot's terrain following for the player in the other seat (`crate::crew_orders`'s
    /// altitude band, a bombing run's low leg): None as the aircraft does by itself.
    #[serde(skip)]
    pub crew_tf: Option<TfOrder>,
    pub on_ground: bool,
    pub in_landing_corridor: bool,
    /// Has been airborne since the start (landing only counts afterwards).
    pub has_flown: bool,
    pub ended: Option<FlightEnd>,
    /// Angle of attack trim (BAM).
    pub trim: f32,
    /// Lift force (0..0x2000) of the classic model.
    pub lift: f32,
    /// HUD flight path marker offset below the nose (BAM).
    pub fpm: f32,
    pub roll_input: f32,
    pub pitch_input: f32,
    /// Bearing to the current waypoint (BAM), for the autopilot.
    pub waypoint_bearing: f32,
    /// The AI flies an orbit round this point (Bevy world) while the pilot is at the gunner's
    /// console (`gunner`): the autopilot steers its tangent, not the waypoint.
    pub orbit: Option<bevy::math::DVec3>,
    /// The autopilot banks up to this (rad) and rolls briskly: the AI pilot's hard turns for the
    /// player in the other seat (`crew_combat`: a missile's beam, an attack). None: 30 degrees.
    #[serde(skip)]
    pub ap_bank: Option<f32>,
    /// Seconds of simulated time since the start.
    pub time: f32,
    pub damage: FlightDamage,
    /// Stick trim (x roll right, y pitch up; fractions of full stick), added to the stick.
    pub stick_trim: Vec2,
    /// Auto trim (`Settings::auto_trim`): with the stick released, the trim moves to hold the
    /// attitude.
    pub auto_trim: bool,
    fuel_timer: f32,
    /// Seconds a held throttle key has pushed against the afterburner's detent.
    #[serde(default)]
    detent_push: f32,
    stopped_timer: f32,
    /// The air's velocity where the aircraft is (wu/s, Bevy frame: x east, y up, -z north):
    /// the wind with its gusts and turbulence (`wind::update_air`). The flight models fly
    /// through it; `velocity` is the speed through the air.
    #[serde(skip)]
    pub wind: Vec3,
    /// Velocity over the ground (wu/s, Bevy frame).
    #[serde(skip)]
    pub ground_vel: Vec3,
    /// The carriers' decks' motion this frame (`sea::Decks`, by `Theater::decks`).
    #[serde(skip)]
    pub decks: Vec<stealth_mission::wind::ShipMotion>,
    /// Modern model state (unused by the classic one).
    modern: modern::State,
    /// The six-degree-of-freedom model's.
    #[serde(default)]
    fdm: jsb::State,
    /// Helicopter model state.
    heli: heli::State,
    /// The ground model's state (ground vehicles).
    #[serde(default)]
    ground: ground::State,
}

/// Fuel in a full external tank (lb; the classic game's transfer, 0x76C).
pub const TANK_LBS: f32 = 1900.0;

impl Aircraft {
    /// The throttle lever (0 idle .. 1 full) of the setting; with an afterburner (`ab`) dry
    /// thrust takes the travel up to its detent (`AB_DETENT`), the afterburner the travel past
    /// it and its gap.
    pub fn lever(&self, ab: bool) -> f32 {
        match self.set_afterburner {
            Some(l) if ab => AB_DETENT + AB_GAP + l * (1.0 - AB_DETENT - AB_GAP),
            _ if ab => self.set_thrust / 100.0 * AB_DETENT,
            _ => self.set_thrust / 100.0,
        }
    }

    /// Sets the throttle from a lever position (as `lever`): in the detent's gap it stays at
    /// full dry thrust.
    pub fn set_lever(&mut self, t: f32, ab: bool) {
        let t = t.clamp(0.0, 1.0);
        if !ab {
            self.set_thrust = (t * 100.0).round();
            self.set_afterburner = None;
        } else if t <= AB_DETENT {
            self.set_thrust = (t / AB_DETENT * 100.0).round();
            self.set_afterburner = None;
        } else {
            self.set_thrust = 100.0;
            self.set_afterburner = (t >= AB_DETENT + AB_GAP)
                .then(|| (t - AB_DETENT - AB_GAP) / (1.0 - AB_DETENT - AB_GAP));
        }
    }

    /// Internal fuel `fuel` (lb), the external tanks empty until `hang_tanks` fills those
    /// hanging (refuelled, rearmed, resupplied).
    pub fn refuel(&mut self, fuel: f32) {
        self.fuel = fuel;
        self.ext_fuel = 0.0;
        self.tanks = 0;
    }

    /// The external fuel tanks on the stations now: one hung since is full (`TANK_LBS`), one
    /// gone (jettisoned) takes its share of the external fuel along.
    pub fn hang_tanks(&mut self, tanks: u8) {
        if tanks > self.tanks {
            let more = (tanks - self.tanks) as f32 * TANK_LBS;
            self.fuel += more;
            self.ext_fuel += more;
        } else if tanks < self.tanks {
            let gone = self.ext_fuel * (self.tanks - tanks) as f32 / self.tanks as f32;
            self.fuel = (self.fuel - gone).max(0.0);
            self.ext_fuel -= gone;
        }
        self.tanks = tanks;
        self.ext_fuel = self.ext_fuel.clamp(0.0, self.fuel.max(0.0));
    }

    /// lb in the internal tanks.
    pub fn internal_fuel(&self) -> f32 {
        (self.fuel - self.ext_fuel).max(0.0)
    }

    /// Burns `lbs` of fuel: the external tanks' first.
    pub fn burn(&mut self, lbs: f32) {
        self.fuel -= lbs;
        self.ext_fuel = (self.ext_fuel - lbs).max(0.0);
    }

    pub fn new_on_runway(fuel: f32) -> Self {
        Self {
            orientation: Quat::IDENTITY,
            velocity: 0.0,
            thrust: 0.0,
            set_thrust: 0.0,
            set_afterburner: None,
            afterburner: 0.0,
            cores: [None; start::MAX_CORES],
            rotor_drive: None,
            secondary_control: false,
            wing_sweep: 0.0,
            sweep_command: None,
            nozzle_lever: 0.0,
            nozzle: 0.0,
            altitude: 0.0,
            ground_altitude: 0.0,
            ground_slope: (0.0, 0.0),
            over_deck: false,
            catapult: None,
            trap: None,
            climb_rate: 0.0,
            gees: 16.0,
            stall_speed: 0.0,
            fuel,
            ext_fuel: 0.0,
            tanks: 0,
            gear_down: true,
            flaps: false,
            brakes: false,
            bay_open: false,
            autopilot_alt: 0.0,
            tf_gamma: None,
            glide: None,
            radar_ground: None,
            terrain_ahead: None,
            crew_tf: None,
            on_ground: true,
            in_landing_corridor: true,
            has_flown: false,
            ended: None,
            trim: 0.0,
            lift: 0.0,
            roll_input: 0.0,
            pitch_input: 0.0,
            waypoint_bearing: 0.0,
            orbit: None,
            ap_bank: None,
            time: 0.0,
            damage: FlightDamage::default(),
            stick_trim: Vec2::ZERO,
            auto_trim: false,
            fuel_timer: 0.0,
            detent_push: 0.0,
            stopped_timer: 0.0,
            fpm: 0.0,
            wind: Vec3::ZERO,
            ground_vel: Vec3::ZERO,
            decks: Vec::new(),
            modern: modern::State::default(),
            fdm: jsb::State::default(),
            heli: heli::State::turning(),
            ground: ground::State::default(),
        }
    }

    /// Speed over the ground (knots).
    pub fn ground_knots(&self) -> f32 {
        Vec2::new(self.ground_vel.x, self.ground_vel.z).length() / KNOT_WU
    }

    /// Rotor speed (1 = 100%; helicopters).
    pub fn rotor_speed(&self) -> f32 {
        self.heli.nr
    }

    /// Main rotor angle as drawn (rad; helicopters).
    pub fn rotor_angle(&self) -> f32 {
        self.heli.angle
    }

    /// The wheels' angle as they roll, as drawn (rad; ground vehicles).
    pub fn wheel_angle(&self) -> f32 {
        self.ground.wheel_angle
    }

    /// The front wheels' lock (rad, right positive; ground vehicles).
    pub fn steer_angle(&self) -> f32 {
        self.ground.steer
    }

    /// Speed along the heading (m/s; negative backing up; ground vehicles).
    pub fn drive_speed(&self) -> f32 {
        self.ground.speed
    }

    /// In reverse (ground vehicles).
    pub fn in_reverse(&self) -> bool {
        self.ground.reverse
    }

    /// The accelerator and the brake pedal as held (0..1; ground vehicles).
    pub fn pedals(&self) -> (f32, f32) {
        (self.ground.pedal, self.ground.brake)
    }

    /// Engine torque (1 = 100%; helicopters).
    pub fn torque(&self) -> f32 {
        self.heli.torque
    }

    /// A helicopter's rotor speed and torque (fractions of 100%), for what only shows or sounds
    /// them.
    pub fn set_rotor(&mut self, nr: f32, torque: f32) {
        (self.heli.nr, self.heli.torque) = (nr, torque);
    }

    /// The engines as `PlayerState::engine` sends them (percent): a fixed wing's thrust and
    /// afterburner, a helicopter's rotor speed, torque and translational lift.
    /// The stick as the flight model applied it (pitch, roll; -100..100: full deflection), for
    /// the crew (`PlayerState::stick`).
    pub fn stick_report(&self) -> [i8; 2] {
        let pct = |v: f32| (v.clamp(-1.0, 1.0) * 100.0).round() as i8;
        [pct(self.pitch_input / 42.0), pct(self.roll_input / 126.0)]
    }

    /// The stick's deflection (roll, pitch; -1..1) the flight model applied (`stick_report`).
    pub fn applied_stick(&self) -> Vec2 {
        Vec2::new(
            (self.roll_input / 126.0).clamp(-1.0, 1.0),
            (self.pitch_input / 42.0).clamp(-1.0, 1.0),
        )
    }

    pub fn engine_report(&self, helicopter: bool) -> [u8; 3] {
        let pc = |v: f32| (v * 100.0).round().clamp(0.0, 255.0) as u8;
        if helicopter {
            [pc(self.heli.nr), pc(self.heli.torque), pc(self.heli.etl)]
        } else {
            [pc(self.thrust / 100.0), pc(self.afterburner), 0]
        }
    }

    /// Runs the engines as another's flight model reports them (`engine_report`): a gunner
    /// riding in his aircraft hears them, sees its rotor turn (`dt` on).
    pub fn show_engine(&mut self, helicopter: bool, engine: [u8; 3], dt: f32) {
        let f = |v: u8| v as f32 / 100.0;
        if helicopter {
            let st = &mut self.heli;
            (st.nr, st.torque, st.etl) = (f(engine[0]), f(engine[1]), f(engine[2]));
            st.angle = (st.angle + st.nr * heli::DRAWN_REVS * std::f32::consts::TAU * dt)
                .rem_euclid(std::f32::consts::TAU);
        } else {
            self.thrust = f(engine[0]) * 100.0;
            self.set_thrust = self.thrust;
            self.afterburner = f(engine[1]);
        }
    }

    /// Translational lift 0..1 (helicopters): the blade slap in the rotor sound.
    pub fn translational_lift(&self) -> f32 {
        self.heli.etl
    }

    /// How far the flaps are out (0 up .. 1 fully down), as the modern model moves them.
    pub fn flap_extension(&self) -> f32 {
        self.modern.flap_pos()
    }

    pub fn knots(&self) -> f32 {
        self.velocity / 27.0
    }

    /// Autopilot engaged?
    pub fn autopilot(&self) -> bool {
        self.autopilot_alt > 0.0
    }

    /// A helicopter's autopilot holds it in the hover (`heli::engage_hover`).
    pub fn auto_hover(&self) -> bool {
        self.autopilot() && self.heli.hovering()
    }

    /// The autopilot follows the terrain (the terrain following radar has a command).
    pub fn terrain_following(&self) -> bool {
        self.autopilot() && self.tf_gamma.is_some()
    }

    /// The angle of attack (deg) in the modern flight model (None in the classic one, whose
    /// flight path is the nose lowered by its trim).
    pub fn angle_of_attack(&self) -> Option<f32> {
        self.modern.velocity()?;
        let body = self.orientation.inverse() * self.path_dir();
        Some((-body.y).atan2(-body.z).to_degrees())
    }

    /// Direction of flight (Bevy frame, unit vector): the modern model's velocity, or for the
    /// classic model the nose lowered by the angle of attack trim.
    pub fn path_dir(&self) -> Vec3 {
        if let Some(v) = self.modern.velocity().or(self.heli.velocity()) {
            return v;
        }
        let (h, p, _) = self.euler();
        Self::from_euler(h, p - bam(self.trim), 0.0) * Vec3::NEG_Z
    }

    /// Compressed altitude used for rendering, AI and detection.
    pub fn view_z(&self) -> f32 {
        view_z(self.altitude)
    }

    /// (heading, pitch, roll) in radians; heading clockwise from north, roll positive = right wing down.
    pub fn euler(&self) -> (f32, f32, f32) {
        Self::angles(self.orientation)
    }

    /// The heading, pitch and roll of an attitude.
    pub fn angles(q: Quat) -> (f32, f32, f32) {
        let f = q * Vec3::NEG_Z;
        let r = q * Vec3::X;
        let u = q * Vec3::Y;
        let heading = f.x.atan2(-f.z).rem_euclid(TAU);
        let pitch = f.y.clamp(-1.0, 1.0).asin();
        let roll = (-r.y).atan2(u.y);
        (heading, pitch, roll)
    }

    pub fn from_euler(heading: f32, pitch: f32, roll: f32) -> Quat {
        Quat::from_rotation_y(-heading)
            * Quat::from_rotation_x(pitch)
            * Quat::from_rotation_z(-roll)
    }
}

/// Altitude compression (above 8192 halved, above 16384 quartered).
pub fn view_z(alt: f32) -> f32 {
    if alt < 8192.0 {
        alt
    } else if alt < 16384.0 {
        8192.0 + (alt - 8192.0) / 2.0
    } else {
        12288.0 + (alt - 16384.0) / 4.0
    }
}

/// The altitude whose compressed altitude (`view_z`) is `z`.
fn alt_of_view_z(z: f32) -> f32 {
    if z < 8192.0 {
        z
    } else if z < 12288.0 {
        8192.0 + (z - 8192.0) * 2.0
    } else {
        16384.0 + (z - 12288.0) * 4.0
    }
}

/// In the air the aircraft turns about its pivot (`AircraftSpec::pivot_height` over its
/// position, the ground contact point), not about the position under its belly: after a step
/// that turned it from `before`, the position moves round the pivot so that the pivot stays
/// where the step put it (the 3D view's, compressed altitude). Never below the ground: rolling
/// level just over it the wheels touch down on the next step.
fn turn_about_pivot(a: &mut Aircraft, pos: &mut WorldPos, before: Quat, pivot: f32) {
    if a.on_ground || a.ended.is_some() || a.orientation == before {
        return;
    }
    let d = (before * Vec3::Y - a.orientation * Vec3::Y) * pivot;
    let y = view_z(a.altitude) + d.y / WU as f32;
    a.altitude = alt_of_view_z(y).max(a.altitude.min(a.ground_altitude));
    pos.0.x += d.x as f64;
    pos.0.z += d.z as f64;
    pos.0.y = a.view_z() as f64 * WU;
}

/// How the AI pilot follows the terrain for the player in the other seat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TfOrder {
    /// The terrain following law at this clearance (metres), any aircraft, flying its own
    /// heading or not.
    Follow(f32),
    /// No terrain following: the altitude hold (a terrain following aircraft's too).
    Off,
}

/// The terrain ahead as the gunner's seat's autopilot sees it (`Aircraft::terrain_ahead`), in
/// altitude units: the bare ground (the rolling hills) and with what stands on it (buildings,
/// trees, masts).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainAhead {
    pub ground: f32,
    pub top: f32,
}

/// Marks the player's aircraft.
#[derive(Component)]
pub struct Player;

/// The AI flies a helicopter while its pilot sits in the gunner's seat: on the autopilot or in
/// the auto-hover he left engaged, else hovering if he was slow enough, else on the autopilot to
/// the waypoint at his speed and altitude. Whether it flies on its autopilot now.
pub fn crew_autopilot(a: &mut Aircraft, k: &FlightConstants) -> bool {
    let Some(r) = &k.heli else { return false };
    if a.autopilot() || a.on_ground || a.ended.is_some() || a.damage.autopilot_failed {
        return a.autopilot();
    }
    if !heli::engage_hover(a) {
        heli::engage_autopilot(a, r);
    }
    a.autopilot()
}

/// The AI leaves a helicopter's auto-hover and flies on to the waypoint on the autopilot (the
/// MH-60R's operator no longer wants the hover).
pub fn crew_fly_on(a: &mut Aircraft, k: &FlightConstants) {
    let Some(r) = &k.heli else { return };
    if a.auto_hover() && !a.damage.autopilot_failed {
        heli::engage_autopilot(a, r);
    }
}

/// The AI brings a helicopter to a low hover where it is (the MH-60R about to dip its sonar):
/// it slows down on the autopilot, hovers once slow enough, and holds `height` (world units)
/// over the ground or the sea. True once it hovers there.
pub fn crew_low_hover(a: &mut Aircraft, k: &FlightConstants, height: f32) -> bool {
    let Some(r) = &k.heli else { return false };
    if a.on_ground || a.ended.is_some() || a.damage.autopilot_failed {
        return false;
    }
    if !a.auto_hover() && !heli::engage_hover(a) {
        heli::slow_down(a, r);
    }
    a.autopilot_alt = view_z(a.ground_altitude + height).max(1.0);
    a.auto_hover() && (a.altitude - a.ground_altitude - height).abs() < 8.0 && a.knots() < 4.0
}

fn handle_actions(
    mut actions: MessageReader<ActionEvent>,
    mut q: Query<&mut Aircraft, With<Player>>,
    k: Res<FlightConstants>,
    manning: Option<Res<crate::station::Manning>>,
    mut msg: ResMut<crate::hud::HudMessages>,
) {
    let Ok(mut a) = q.single_mut() else {
        actions.clear();
        return;
    };
    // Only the local vehicle gunner can signal the driver to stop or resume.
    if let Some(seat) = manning {
        if k.vehicle() && seat.gunner() && !seat.remote_gunner() {
            for ActionEvent(action) in actions.read() {
                if *action == Action::Brakes {
                    a.brakes = !a.brakes;
                }
            }
        } else {
            actions.clear();
        }
        return;
    }
    let heli = k.heli.is_some();
    let ab = k.afterburner();
    for ActionEvent(action) in actions.read() {
        match action {
            // Helicopters: the collective moves while its keys are held
            // (`FlightControls::collective_rate`); fixed gear unless it retracts, the brakes are
            // the parking brake; the autopilot holds the speed as well.
            Action::ThrottleUp | Action::ThrottleDown if heli => {}
            Action::Autopilot if heli && a.autopilot() && !a.auto_hover() => a.autopilot_alt = 0.0,
            // Auto-hover (helicopters, slow): again, or the autopilot to the waypoint, leaves it.
            Action::Hover if a.auto_hover() => a.autopilot_alt = 0.0,
            Action::Hover if heli && !a.damage.autopilot_failed && !a.on_ground => {
                if heli::engage_hover(&mut a) {
                    msg.show(stealth_i18n::text!("hud-auto-hover"));
                } else {
                    msg.show(stealth_i18n::text!(
                        "hud-hover-too-fast",
                        knots = format!("{:.0}", heli::HOVER_KNOTS)
                    ));
                }
            }
            Action::Autopilot
                if !a.damage.autopilot_failed
                    && let Some(r) = &k.heli =>
            {
                heli::engage_autopilot(&mut a, r)
            }
            // A ground vehicle: the AI drives to the waypoint (`crew_takeoff`), the parking brake
            // let off.
            Action::Autopilot if k.vehicle() && !a.damage.autopilot_failed => {
                if a.autopilot() {
                    a.autopilot_alt = 0.0;
                } else {
                    a.autopilot_alt = 1.0;
                    a.brakes = false;
                }
            }
            Action::Gear if k.heli.is_some_and(|r| r.retract_gear.is_none()) => {}
            // The nozzle lever (V/STOL types only).
            Action::NozzleDown
            | Action::NozzleAft
            | Action::NozzleHover
            | Action::NozzleFullAft => {
                let Some(v) = &k.aero.vtol else { continue };
                a.nozzle_lever = match action {
                    Action::NozzleDown => v.lever_step(a.nozzle_lever, true),
                    Action::NozzleAft => v.lever_step(a.nozzle_lever, false),
                    Action::NozzleHover => v.hover_lever(),
                    _ => 0.0,
                };
            }
            // '=' / '-' / '+' / '_' (they do not release the brakes in the F-117A). Past full
            // dry thrust they step through the afterburner; full power lights it at full dry
            // thrust.
            Action::ThrottleUp if ab && a.set_thrust >= 100.0 => {
                a.set_afterburner = Some(a.set_afterburner.map_or(0.0, |l| (l + AB_STEP).min(1.0)))
            }
            Action::ThrottleUp => {
                a.set_thrust =
                    (a.set_thrust + if a.set_thrust < 10.0 { 5.0 } else { 10.0 }).min(100.0)
            }
            Action::ThrottleDown if a.set_afterburner.is_some() => {
                a.set_afterburner = a.set_afterburner.map(|l| l - AB_STEP).filter(|&l| l >= 0.0)
            }
            Action::ThrottleDown => a.set_thrust = (a.set_thrust - 10.0).max(0.0),
            Action::ThrottleMax if ab && a.set_thrust >= 100.0 => a.set_afterburner = Some(1.0),
            Action::ThrottleMax => a.set_thrust = 100.0,
            Action::ThrottleIdle => {
                a.set_thrust = 0.0;
                a.set_afterburner = None;
            }
            Action::ThrottleCutOff => {
                if let Some(spec) = &k.start {
                    a.toggle_cut_off(spec, None);
                }
            }
            Action::ThrottleCutOffLeft | Action::ThrottleCutOffRight => {
                if let Some(spec) = &k.start {
                    a.toggle_cut_off(spec, Some((*action == Action::ThrottleCutOffRight) as usize));
                }
            }
            Action::Gear => {
                if !a.on_ground {
                    a.gear_down = !a.gear_down;
                }
            }
            Action::Flaps => a.flaps = !a.flaps,
            // A swing wing's sweep handle: back or forward a step (a quarter of the travel; never
            // forward of where the schedule puts it), or back to AUTO.
            Action::WingSweepAft if k.aero.swing_wing.is_some() => {
                let from = a.sweep_command.unwrap_or(0.0).max(a.wing_sweep);
                a.sweep_command =
                    Some(((from / SWEEP_STEP).floor() + 1.0).min(1.0 / SWEEP_STEP) * SWEEP_STEP);
            }
            Action::WingSweepForward if k.aero.swing_wing.is_some() => {
                if let Some(c) = a.sweep_command {
                    a.sweep_command = Some(((c / SWEEP_STEP).ceil() - 1.0).max(0.0) * SWEEP_STEP);
                }
            }
            Action::WingSweepAuto => a.sweep_command = None,
            Action::TrimReset => a.stick_trim = Vec2::ZERO,
            Action::Brakes => a.brakes = !a.brakes,
            // Bay doors (8) are run by the combat simulation, which mirrors them into `bay_open`.
            Action::Autopilot if !a.damage.autopilot_failed => {
                // Holds the altitude it was engaged at (terrain following: at least 500 ft, where
                // the radar has no command). Above 0, which is off.
                let floor = if k.terrain_following { 500.0 } else { 1.0 };
                a.autopilot_alt = if a.autopilot() { 0.0 } else { a.view_z().max(floor) };
            }
            _ => {}
        }
    }
}

/// A step of the wing sweep handle (of the travel: 12 degrees of the F-14's 48).
const SWEEP_STEP: f32 = 0.25;

/// Largest trim (fractions of full stick), and how fast the trim switch moves it (per second).
const TRIM_MAX: f32 = 0.6;
const TRIM_RATE: f32 = 0.1;
/// Stick deflection below which the stick counts as released for the auto trim.
const TRIM_STICK_FREE: f32 = 0.05;

impl Aircraft {
    /// Forgets the flight models' velocity vectors, so they start again from `velocity` and
    /// `orientation` (after moving the aircraft).
    pub fn restart_motion(&mut self) {
        self.modern = modern::State::default();
        self.fdm = jsb::State::default();
        self.heli = self.heli.restarted();
        self.ground = ground::State::default();
    }

    /// Flies on after the mission's end (carried on, rearmed): ended again by a new landing once
    /// it has flown, or a crash.
    pub fn fly_on(&mut self) {
        self.ended = None;
        self.has_flown = false;
        self.stopped_timer = 0.0;
    }

    /// Moves a swing wing towards where its schedule puts it for the Mach number (the classic
    /// model's as well, which only draws it).
    fn sweep_wing(&mut self, k: &FlightConstants, dt: f32) {
        let Some(w) = k.aero.swing_wing else { return };
        if self.ended.is_some() {
            return;
        }
        let (_, sound) = modern::atmosphere(self.altitude);
        let auto = w.scheduled(self.velocity / 16.0 / sound, self.flaps);
        let target = self.sweep_command.map_or(auto, |c| c.max(auto));
        let step = dt / w.travel;
        self.wing_sweep += (target - self.wing_sweep).clamp(-step, step);
    }

    /// Moves the trim by `d` (fractions of full stick), within its limits.
    fn move_trim(&mut self, d: Vec2) {
        self.stick_trim =
            (self.stick_trim + d).clamp(Vec2::splat(-TRIM_MAX), Vec2::splat(TRIM_MAX));
    }
}

/// (roll, pitch) stick released, for the auto trim.
fn stick_released(controls: &FlightControls) -> (bool, bool) {
    (controls.roll.abs() < TRIM_STICK_FREE, controls.pitch.abs() < TRIM_STICK_FREE)
}

/// Stick axis -1..1 to the classic -7..7 steps (joy = 0x80 + deflection).
fn stick_steps(axis: f32) -> f32 {
    let joy = (128.0 + axis.clamp(-1.0, 1.0) * 127.0).round() as i32;
    let mut r = (joy >> 4) - 8;
    if r < 0 {
        r += 1;
    }
    r as f32
}

/// Signed BAM difference a - b in -0x8000..0x8000.
fn bam_diff(a: f32, b: f32) -> f32 {
    (a - b + 32768.0).rem_euclid(65536.0) - 32768.0
}

#[allow(clippy::too_many_arguments)]
fn step_flight(
    time: Res<Time>,
    controls: Res<FlightControls>,
    k: Res<FlightConstants>,
    tables: Res<SimTables>,
    settings: Res<Settings>,
    theater: Option<Res<Theater>>,
    manning: Option<Res<crate::station::Manning>>,
    gunner: Res<crate::gunner::GunnerState>,
    takeoff: Res<crate::crew_takeoff::CrewTakeoff>,
    contact: ground::Contact,
    mut suspension: ground::Suspension,
    mut q: Query<(&mut Aircraft, &mut WorldPos, &mut Transform), With<Player>>,
) {
    // At a console the parked aircraft gets no stick or throttle (they fly a drone or slew a gun);
    // at another's gunner's console it is not flown at all (`gunner` puts it where the pilot's
    // aircraft is), at its own the autopilot flies it on, the AI holding its speed (`gunner::orbit`).
    if manning.as_deref().is_some_and(|m| m.remote_gunner()) {
        // Its clock runs on (the scripts, the lamps' blinking go by it).
        for (mut a, _, _) in &mut q {
            a.time += time.delta_secs().min(1.0);
        }
        return;
    }
    // (A helicopter's collective is left where it is: its autopilot or auto-hover holds it,
    // `gunner::crew_autopilot`.)
    let mut parked = FlightControls::default();
    if manning.as_deref().is_some_and(|m| m.gunner()) && k.heli.is_none() {
        parked.throttle = gunner.orbit_throttle;
    }
    // The AI's hands and feet on the take-off (`crew_takeoff`).
    if manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner())
        && let Some(c) = &takeoff.controls
    {
        parked = c.clone();
    }
    // A ground vehicle on its autopilot: the AI drives, the driver at the wheel.
    let auto = manning.is_none() && k.vehicle();
    let auto = takeoff.controls.as_ref().filter(|_| auto);
    let controls = match auto {
        Some(c) => c,
        None if manning.is_some() => &parked,
        None => &*controls,
    };
    // Sub-steps (at most 1/60 s classic, 1/120 s modern) keep accelerated test runs accurate.
    let total = time.delta_secs().min(1.0);
    // A V/STOL type always flies the modern model (the classic one can't hover), and so does a
    // heavy.
    let classic = settings.classic_flight
        && k.heli.is_none()
        && !k.vehicle()
        && k.aero.vtol.is_none()
        && !k.modern_only;
    // (In the browser its file may still be on its way: the aircraft waits for it.)
    let airframe = if classic || k.vehicle() { None } else { jsb::airframe(k.fdm) };
    let max_dt = if classic { 1.0 / 60.0 } else { 1.0 / 120.0 };
    let pivot = settings.aircraft.spec().pivot_height();
    for (mut a, mut pos, mut tf) in &mut q {
        a.auto_trim = settings.auto_trim;
        // Steps of the same length: the six-degree-of-freedom model's integration likes them so.
        let steps = (total / max_dt).ceil() as usize;
        for _ in 0..steps {
            let dt = total / steps as f32;
            if a.ended.is_none() {
                a.move_trim(controls.trim.clamp(Vec2::NEG_ONE, Vec2::ONE) * TRIM_RATE * dt);
            }
            if let Some(v) = &k.ground {
                ground::step(&mut a, &mut pos, &mut tf, dt, controls, &k, v, theater.as_deref());
            } else if classic {
                let before = a.orientation;
                step_one(&mut a, &mut pos, &mut tf, dt, controls, &k, &tables, theater.as_deref());
                turn_about_pivot(&mut a, &mut pos, before, pivot);
            } else if let Some(f) = airframe {
                let theater = theater.as_deref();
                if let Some(r) = &k.heli {
                    heli::rotors::step(&mut a, &mut pos, &mut tf, dt, controls, &k, r, f, theater);
                } else {
                    jsb::step(&mut a, &mut pos, &mut tf, dt, controls, &k, f, theater);
                }
            }
            a.sweep_wing(&k, dt);
        }
        if let Some(vehicle) = &k.ground {
            let heights = contact.heights(&pos, &a, vehicle);
            let surface = suspension.settle(heights, a.orientation);
            pos.0.y = surface - settings.aircraft.spec().model_lift as f64;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn step_one(
    a: &mut Aircraft,
    pos: &mut WorldPos,
    tf: &mut Transform,
    dt: f32,
    controls: &FlightControls,
    k: &FlightConstants,
    tables: &SimTables,
    theater: Option<&Theater>,
) {
    let l = k.landing as f32;
    {
        // The clock keeps running after the end (scripts and screenshots use it).
        a.time += dt;
        if a.ended.is_some() {
            return;
        }
        let (_, pitch, roll) = a.euler();
        let (head_b, pitch_b, roll_b) = {
            let (h, p, r) = a.euler();
            (to_bam(h), to_bam(p), to_bam(r))
        };
        let air = !a.on_ground;
        let vz = a.view_z();
        let knots = a.knots();

        // --- stick
        let r = stick_steps(controls.roll);
        let p = stick_steps(controls.pitch);
        let mut roll_input = (r.abs() + 2.0) * r * 2.0 * k.roll_rate;
        let mut pitch_input = if p < 0.0 { (6.0 * p / 2.0).trunc() } else { 6.0 * p };
        if !air && pitch_input < 0.0 && pitch_b <= 0.0 {
            pitch_input = 0.0;
        }
        if roll_input != 0.0 || pitch_input != 0.0 || a.damage.autopilot_failed {
            a.autopilot_alt = 0.0;
        }

        // --- autopilot: steer to the waypoint bearing, hold altitude
        if a.autopilot() {
            let most = a.ap_bank.map_or(5120.0, |b| to_bam(b) / 2.0);
            let off = bam_diff(a.waypoint_bearing, head_b);
            let e = off.clamp(-most, most) * 2.0;
            roll_input = ((e - roll_b) / 64.0).clamp(-24.0, 24.0);
            let t = match a.tf_gamma {
                // Terrain following: the nose where it puts the flight path on the command.
                Some(g) => {
                    let path = to_bam(a.path_dir().y.clamp(-1.0, 1.0).asin());
                    (pitch_b + to_bam(g) - path).clamp(-8192.0, 8192.0)
                }
                None => ((a.autopilot_alt - vz) * 16.0 - a.trim).clamp(-5120.0, 3072.0),
            };
            let gain = if a.tf_gamma.is_some() { 24.0 } else { 8.0 };
            pitch_input = ((t - pitch_b) / 128.0).clamp(-gain, gain);
            // A hard turn (`ap_bank`): pulled while the heading is well off, as the bank comes
            // in.
            if a.ap_bank.is_some() && a.tf_gamma.is_none() {
                let hard = ((bam(off).abs() - 0.15) / 0.4).clamp(0.0, 1.0);
                let banked = (roll_b * off.signum() / (2.0 * most)).clamp(0.0, 1.0);
                pitch_input = (pitch_input + hard * banked * banked * 4.0).min(6.0);
            }
        }

        // --- turbulence (stronger below 500 ft and with the gear down)
        let mut turb = if k.landing > 0 { ((500.0 - vz) * knots / 8192.0).floor() } else { 0.0 };
        if a.gear_down {
            turb += ((knots - 200.0) / 16.0).clamp(0.0, 32.0);
        }
        if a.flaps {
            turb = (turb / 2.0).floor();
        }
        turb += a.damage.stick_jitter;
        if air {
            let (r, p) = a.damage.control_bias(a.time);
            roll_input += (r + a.stick_trim.x) * 126.0;
            pitch_input += (p + a.stick_trim.y) * 42.0;
            // Auto trim: with the stick released, the trim takes out what still rotates the
            // aircraft (not in a stall, whose nose drop it would fight).
            let (roll_free, pitch_free) = stick_released(controls);
            if a.auto_trim && !a.autopilot() && a.velocity > a.stall_speed {
                let d = Vec2::new(
                    if roll_free { -roll_input / 126.0 } else { 0.0 },
                    if pitch_free { -pitch_input / 42.0 } else { 0.0 },
                );
                a.move_trim(d * CLASSIC_TRIM_GAIN * dt);
            }
        }
        if turb > 0.0 && air {
            roll_input += rand::random_range(0.0..turb) - turb / 2.0;
            pitch_input += (rand::random_range(0.0..turb) - turb / 2.0) / 2.0;
        }

        // --- auto pull-up ("barometric altimeter"; the no-crash and easy skills, here
        // crash protection only, so the ground can always be hit otherwise)
        // (Not while terrain following, which flies lower and clears the ground itself.)
        if !a.gear_down
            && pitch_input <= 0.0
            && a.velocity > a.stall_speed
            && k.landing == 0
            && roll_b.abs() < 12288.0
            && !a.terrain_following()
        {
            let kk = ((a.trim - pitch_b) / 8.0 - vz + 200.0) / 8.0;
            if kk > 0.0 {
                pitch_input = kk.clamp(0.0, 32.0);
            }
        }

        engine(a, controls, k, dt);

        // --- g-load: bank angle table plus the full pull
        let idx = ((roll_b.abs() as i32 >> 8) & 0x7F) as usize;
        let table_g = tables.roll_gee.get(idx).copied().unwrap_or(16) as f32;
        a.gees = table_g;
        if air {
            a.gees += pitch_input;
        }
        if a.gees > k.max_gees {
            a.gees = k.max_gees;
            pitch_input = (k.max_gees - table_g).clamp(0.0, pitch_input.max(0.0));
        }

        // --- speed, drag, stall, lift
        let thrust = a.thrust + CLASSIC_AFTERBURNER * a.afterburner;
        let mut s = (thrust - pitch.sin() * k.gravity_term) * k.thrust_to_knots;
        let mut cs = k.stall_knots * ((a.altitude / 64.0).floor() + 1024.0) / 1024.0;
        s *= ((vz / 128.0).floor() + 1024.0) / 1024.0;
        s *= (100.0 - (a.fuel / 512.0).floor()) / 90.0;
        s *= (k.max_gees - a.gees) / k.max_gees;
        cs = ((a.gees.max(0.0) * 4.0).sqrt().floor() * cs / 8.0).abs();
        if a.flaps {
            cs -= cs / 4.0;
            s -= s / 16.0;
        }
        if a.gear_down {
            s -= s / 8.0;
        }
        a.stall_speed = cs * 27.0;
        let target = s.clamp(0.0, k.max_knots) * 27.0;
        a.velocity += (target - a.velocity) / k.speed_lag * dt;
        let x = ((target - a.velocity) / 4.0).clamp(0.0, a.stall_speed);
        a.lift = ((a.stall_speed - x) * 3072.0 / (a.velocity.abs() + 1.0)).min(8192.0);
        a.trim = roll.cos() * (a.lift - 512.0);
        let hud_lift = (a.stall_speed * 3072.0 / (a.velocity.abs() + 1.0)).min(8192.0);
        a.fpm = roll.cos() * (hud_lift - 512.0);

        // --- brakes (ground brakes depend on the landing skill; airborne speed brake)
        if !air {
            // (Each toe brake has half the wheels.)
            let toes = (controls.toe_brakes[0] + controls.toe_brakes[1]) / 2.0;
            let brake = if a.brakes { 1.0 } else { toes };
            a.velocity -= brake * (4.0 - l) * 216.0 * dt;
        } else if a.brakes {
            a.velocity -= a.velocity / 16.0 * dt;
        }
        a.velocity = a.velocity.max(0.0);
        // On a carrier's catapult: held, then thrown off.
        let launch = if air { None } else { a.catapult_speed(dt) };
        if let Some(v) = launch {
            a.velocity = v;
        }
        // Landed on one: the wire pulls it to a stop.
        if let Some(v) = a.wire_speed(dt) {
            a.velocity = v;
        }

        // --- rotation
        let mut yaw = (roll.sin() * a.gees * 16.0 * 128.0) / ((a.velocity / 256.0).floor() + 32.0)
            * pitch.cos();
        // Rudder (extension): up to 10 deg/s in the air.
        let rudder = controls.yaw.clamp(-1.0, 1.0);
        yaw += rudder * 1820.0;
        if !air {
            // Nosewheel steering: by the stick (classic), or by the rudder or one toe brake;
            // only as it rolls.
            let rudder = (rudder + controls.brake_steer()).clamp(-1.0, 1.0);
            yaw = if rudder != 0.0 { rudder * 8064.0 } else { roll_input * 64.0 };
            let most = to_bam(taxi_yaw_limit(a.velocity / 16.0));
            yaw = yaw.clamp(-most, most);
            roll_input = 0.0;
            if a.knots() < cs || launch.is_some() {
                pitch_input = 0.0;
            }
            if launch.is_some() {
                yaw = 0.0;
            }
        }
        let d_roll = bam(roll_input * 128.0 * dt);
        let d_pitch = bam(pitch_input * 128.0 * dt);
        let d_yaw = bam(yaw * dt);
        a.orientation = (Quat::from_rotation_y(-d_yaw)
            * a.orientation
            * Quat::from_rotation_x(d_pitch)
            * Quat::from_rotation_z(-d_roll))
        .normalize();

        // Stall: the nose drops (per classic frame, scaled with fs).
        if air && a.stall_speed > a.velocity {
            let shift = (if k.landing == 2 { 2.0 } else { 4.0 })
                / if a.damage.heavy_stall { 2.0 } else { 1.0 };
            let drop = bam((a.stall_speed - a.velocity) / shift * k.fs * dt);
            let (h, p, r) = a.euler();
            a.orientation = Aircraft::from_euler(h, (p - drop).max(-1.5), r);
        }
        if !air {
            let (h, p, _) = a.euler();
            let p = if p < 0.0 || a.knots() < cs { 0.0 } else { p };
            a.orientation = Aircraft::from_euler(h, p, 0.0);
        }

        // --- integration
        let (head2, pitch2, roll2) = a.euler();
        let prev_alt = a.altitude;
        a.climb_rate = a.velocity / 16.0 * (pitch2 - bam(a.trim)).sin();
        // The catapult holds it on the deck.
        if launch.is_some() {
            a.climb_rate = 0.0;
        }
        let horiz = pitch2.cos() * a.velocity / 16.0;
        // The air mass carries the aircraft along (the classic speed is through the air).
        let wind = if a.on_ground { Vec3::ZERO } else { a.wind };
        a.ground_vel = Vec3::new(horiz * head2.sin(), a.climb_rate, -horiz * head2.cos()) + wind;
        a.altitude += (a.climb_rate + wind.y) * dt;
        let (mut east, mut north, _) = bevy_to_wu(pos.0);
        east += (a.ground_vel.x * dt) as f64;
        north += (-a.ground_vel.z * dt) as f64;

        ground_contact(a, k, false, roll2, prev_alt, east, north, theater, dt);

        a.roll_input = roll_input;
        a.pitch_input = pitch_input;
        // The 3D view uses the compressed altitude.
        pos.0 = wu_to_bevy(east, north, a.view_z() as f64);
        tf.rotation = a.orientation;
    }
}

/// Classic model auto trim: the share of the remaining rotation trimmed out per second.
const CLASSIC_TRIM_GAIN: f32 = 2.0;

/// How fast a held throttle key moves the throttle (percent per second).
const THROTTLE_RATE: f32 = 50.0;

/// Throttle lever travel at the afterburner's detent (full dry thrust), and the gap past it
/// before the afterburner lights: the detent's deadzone.
pub const AB_DETENT: f32 = 0.82;
pub const AB_GAP: f32 = 0.05;
/// Seconds a held throttle key pushes at full dry thrust before it passes the detent; the
/// afterburner setting a throttle key press steps.
const AB_PUSH: f32 = 0.5;
const AB_STEP: f32 = 0.25;
/// The lowest afterburner setting's share of the afterburner's thrust.
pub const AB_MIN: f32 = 0.3;
/// Shares of the afterburner's thrust it gains and loses a second, lighting and going out.
const AB_LIGHT: f32 = 1.5;
const AB_OUT: f32 = 4.0;
/// The full afterburner's fuel burn, in full dry thrust burns.
const AB_FUEL: f32 = 3.0;
/// The fuel burn at idle, in full dry thrust burns.
const IDLE_FUEL: f32 = 0.1;
/// The classic model: thrust (percent) the full afterburner adds.
const CLASSIC_AFTERBURNER: f32 = 22.0;

/// A jet's fuel flow (lb a minute) as `engine` burns it at the aircraft's throttle and
/// afterburner (with a fuel leak); 0 with the tanks dry.
pub fn fuel_flow(a: &Aircraft, k: &FlightConstants) -> f32 {
    if a.fuel <= 0.0 {
        return 0.0;
    }
    // Engines being started or shut down burn as fast as they turn, if they burn.
    let n = start::engines(k.start.as_ref()) as f32;
    let cold: f32 = a
        .cold_cores()
        .map(|c| if c.lit { idle_burn(k) * 30.0 * (c.rpm / 60.0).min(1.0) / n } else { 0.0 })
        .sum();
    let share = a.running_share(k.start.as_ref());
    if share <= 0.0 {
        return cold;
    }
    let ab = (a.afterburner * AB_FUEL * 100.0 * 100.0 / k.fuel_div).floor();
    // Burnt every 2 s.
    (ab + dry_burn(a, k)) * 30.0 * share + cold
}

/// The fuel (lb) the engine burns in 2 s at the throttle's setting without the afterburner; a
/// leak loses more with the throttle open.
fn dry_burn(a: &Aircraft, k: &FlightConstants) -> f32 {
    let burn = |set: f32| (set * set / k.fuel_div).floor() + 2.0;
    if a.set_thrust > 0.0 { burn(a.set_thrust) + a.damage.fuel_leak } else { idle_burn(k) }
}

/// The fuel (lb) the engine burns in 2 s at idle (not more than with the throttle just open).
fn idle_burn(k: &FlightConstants) -> f32 {
    (((100.0 * 100.0 / k.fuel_div).floor() + 2.0) * IDLE_FUEL).min(2.0)
}

/// Thrust spool and fuel burn (engine damage caps the thrust).
fn engine(a: &mut Aircraft, controls: &FlightControls, k: &FlightConstants, dt: f32) {
    let ab = k.afterburner();
    if let Some(t) = controls.throttle {
        a.set_lever(t, ab);
    } else if controls.throttle_rate > 0.0 && ab && a.set_thrust >= 100.0 {
        // A held key pushes through the detent after a moment, then through the afterburner.
        match a.set_afterburner {
            Some(l) => {
                let l = l + controls.throttle_rate * THROTTLE_RATE / 100.0 * dt;
                a.set_afterburner = Some(l.min(1.0));
            }
            None => {
                a.detent_push += dt;
                if a.detent_push >= AB_PUSH {
                    a.set_afterburner = Some(0.0);
                }
            }
        }
    } else if controls.throttle_rate < 0.0 && a.set_afterburner.is_some() {
        let l =
            a.set_afterburner.unwrap_or(0.0) + controls.throttle_rate * THROTTLE_RATE / 100.0 * dt;
        a.set_afterburner = (l >= 0.0).then_some(l);
    } else if controls.throttle_rate != 0.0 {
        a.set_thrust =
            (a.set_thrust + controls.throttle_rate * THROTTLE_RATE * dt).clamp(0.0, 100.0);
    }
    if controls.throttle_rate <= 0.0 || a.set_afterburner.is_some() {
        a.detent_push = 0.0;
    }
    if !ab {
        a.set_afterburner = None;
    }
    // An engine being started or shut down (`start`): no thrust from it until it is up to
    // idle.
    let (knots, fuelled) = (a.knots(), a.fuel > 0.0);
    if let Some(spec) = k.start.as_ref() {
        for core in &mut a.cores {
            if core.as_mut().is_some_and(|c| c.step(dt, spec, knots, fuelled)) {
                *core = None;
            }
        }
    }
    let share =
        if a.cores.iter().any(Option::is_some) { a.running_share(k.start.as_ref()) } else { 1.0 };
    if share <= 0.0 {
        a.thrust = (a.thrust - 60.0 * dt).max(0.0);
        a.afterburner = 0.0;
        a.burn(fuel_flow(a, k) / 60.0 * dt);
        a.fuel = a.fuel.max(0.0);
        return;
    }
    // Some engines running: as much thrust as they give, no afterburner.
    let set = a.damage.throttle_cap.map_or(a.set_thrust, |cap| a.set_thrust.min(cap));
    let set = if share < 1.0 { set.min(100.0 * share) } else { set };
    // The afterburner lights once the engine is at full dry thrust (not with a damaged one,
    // nor in the secondary engine control mode).
    let burn = match a.set_afterburner {
        Some(_) if a.secondary_control || share < 1.0 => 0.0,
        Some(l) if set >= 100.0 && a.thrust >= 95.0 && a.fuel > 0.0 => AB_MIN + (1.0 - AB_MIN) * l,
        _ => 0.0,
    };
    a.afterburner = if burn > a.afterburner {
        (a.afterburner + AB_LIGHT * dt).min(burn)
    } else {
        (a.afterburner - AB_OUT * dt).max(burn)
    };
    a.thrust += (set - a.thrust) / k.spool_div * dt;
    if set > a.thrust {
        a.thrust = (a.thrust + k.fs * dt).min(set);
    } else {
        a.thrust = set;
    }
    a.fuel_timer += dt;
    while a.fuel_timer >= 2.0 {
        a.fuel_timer -= 2.0;
        a.burn(dry_burn(a, k));
        a.burn((a.afterburner * AB_FUEL * 100.0 * 100.0 / k.fuel_div).floor());
    }
    if a.fuel <= 0.0 {
        a.fuel = 0.0;
        a.ext_fuel = 0.0;
        a.thrust = 0.0;
        a.afterburner = 0.0;
    }
}

/// The ground under an aircraft (`look_down`).
struct Under {
    /// On or over a carrier's deck, and how fast it rises (wu/s).
    deck: bool,
    deck_rate: f32,
    /// A V/STOL type slow enough for a vertical landing.
    vertical: bool,
}

/// The ground under the aircraft at (east, north): sets its landing corridor, ground altitude,
/// slope and deck.
fn look_down(
    a: &mut Aircraft,
    k: &FlightConstants,
    heli: bool,
    east: f64,
    north: f64,
    theater: Option<&Theater>,
) -> Under {
    // --- landing corridor at the nearest friendly base
    let vertical = !heli && k.aero.vtol.is_some() && a.knots() <= VTOL_LANDING_KNOTS;
    let (corridor, ground) = theater
        .map(|t| landing_corridor(t, east, north, k.landing, heli || vertical))
        .unwrap_or((false, 0.0));
    a.in_landing_corridor = corridor;
    // A carrier's deck rides the sea: its height and tilt here now, and how fast it rises.
    let deck = (ground > 0.0)
        .then(|| theater.and_then(|t| crate::sea::deck_at(&t.decks, east, north)))
        .flatten()
        .map(|(i, d)| d.surface(&a.decks.get(i).copied().unwrap_or_default(), east, north));
    let (ground, deck_rate) = deck.map_or((ground, 0.0), |(h, rate, _)| (h, rate));
    // The rolling hills (flat at the airfields and the sea).
    let hills = theater.map(|t| &t.hills).filter(|h| !h.is_flat());
    let (e_m, n_m) = (east * WU, north * WU);
    let hill = hills.map_or(0.0, |h| h.ground_m(e_m, n_m) / WU as f32);
    a.ground_altitude = ground.max(hill);
    a.over_deck = ground > 0.0;
    a.ground_slope = hills.map_or((0.0, 0.0), |h| {
        let rise = |de: f64, dn: f64| {
            let d = SLOPE_SPAN_M * 0.5;
            (h.ground_m(e_m + de * d, n_m + dn * d) - h.ground_m(e_m - de * d, n_m - dn * d))
                / SLOPE_SPAN_M as f32
        };
        let f = a.orientation * Vec3::NEG_Z;
        let fwd = Vec2::new(f.x, -f.z).normalize_or(Vec2::Y);
        (rise(fwd.x as f64, fwd.y as f64).atan(), -rise(fwd.y as f64, -fwd.x as f64).atan())
    });
    if let Some((_, _, tilt)) = deck {
        let (heading, _, _) = a.euler();
        a.ground_slope = crate::sea::slope_for_heading(tilt, heading);
    }
    Under { deck: deck.is_some(), deck_rate, vertical }
}

/// Ground altitude and landing corridor, touchdown, ground crashes and the safe landing end.
/// `a.altitude` has been integrated from `prev_alt`; `a.climb_rate` is the sink at contact.
/// A helicopter (`heli`) judges its own touchdowns, and its base is the whole airfield; so is a
/// V/STOL type's when it is slow (a vertical landing), which may also land slowly anywhere flat,
/// its touchdown judged there too.
#[allow(clippy::too_many_arguments)]
fn ground_contact(
    a: &mut Aircraft,
    k: &FlightConstants,
    heli: bool,
    roll: f32,
    prev_alt: f32,
    east: f64,
    north: f64,
    theater: Option<&Theater>,
    dt: f32,
) {
    let under = look_down(a, k, heli, east, north, theater);
    // Resting on the deck as it sinks away: it stays on it.
    if under.deck
        && a.on_ground
        && a.climb_rate <= under.deck_rate.max(0.0)
        && a.altitude - a.ground_altitude < crate::sea::DECK_STICK_WU
    {
        a.altitude = a.ground_altitude;
    }
    a.altitude = a.altitude.clamp(a.ground_altitude, 60000.0);
    let on_ground_now = a.altitude <= a.ground_altitude;
    let touched = on_ground_now && prev_alt > a.ground_altitude && !heli && !a.on_ground;
    judge_contact(a, k, &under, on_ground_now, touched, roll, east, north, theater, dt);
}

/// What being on the ground (or in the air) means: a first touch (`touched`) judged, a wire
/// caught, crashes off the runway, the safe landing.
#[allow(clippy::too_many_arguments)]
fn judge_contact(
    a: &mut Aircraft,
    k: &FlightConstants,
    under: &Under,
    on_ground_now: bool,
    touched: bool,
    roll: f32,
    east: f64,
    north: f64,
    theater: Option<&Theater>,
    dt: f32,
) {
    if touched {
        // The sink onto a moving deck is judged against the deck.
        let climb = a.climb_rate;
        a.climb_rate -= under.deck_rate;
        touchdown(a, roll, k.landing as f32, under.vertical);
        a.climb_rate = climb;
        // On a carrier's deck a wire catches every landing (not a V/STOL type's).
        if a.over_deck && a.ended.is_none() && a.trap.is_none() && k.aero.vtol.is_none() {
            let carrier = theater.and_then(|t| catapult::carrier_at(&t.world, east, north));
            if let Some(o) = carrier.and_then(|i| theater.map(|t| &t.world.objects[i])) {
                let track = (a.ground_vel.x as f64).atan2(-a.ground_vel.z as f64);
                let speed = a.ground_knots() * 27.0;
                let t = arrest::Trap::catch(speed, east, north, track, (o.x as i32, o.y as i32));
                let stop_m = t.stop as f64 * WU;
                info!("trap: caught at {:.0} kt, stopping in {stop_m:.0} m", a.ground_knots());
                a.trap = Some(t);
            }
        }
    }
    if on_ground_now {
        a.climb_rate = 0.0;
        if !a.in_landing_corridor && a.ground_knots() > 50.0 && (k.landing != 0 || a.damage.fragile)
        {
            a.ended = Some(FlightEnd::Crash);
            info!("crash: ground contact outside a runway at {:.0} kt", a.ground_knots());
        }
    } else {
        a.has_flown = true;
    }
    a.on_ground = on_ground_now;

    // Stopped on a friendly runway after flying: "Safe Landing" ends the mission.
    if a.on_ground && a.in_landing_corridor && a.has_flown && a.ground_knots() <= 1.0 {
        a.stopped_timer += dt;
        if a.stopped_timer > 2.0 && a.ended.is_none() {
            a.ended = Some(FlightEnd::Landed);
            info!("safe landing");
        }
    } else {
        a.stopped_timer = 0.0;
    }
}

/// Touchdown in a landing corridor (`anywhere`: a V/STOL type's vertical landing).
fn touchdown(a: &mut Aircraft, roll: f32, l: f32, anywhere: bool) {
    if !a.in_landing_corridor && !anywhere {
        return;
    }
    let sink = (-a.climb_rate).max(0.0);
    let limit = if a.over_deck { 256.0 } else { 128.0 };
    let max_roll = if l > 0.0 { bam(24.0 / l * 256.0) } else { f32::MAX };
    if sink * l > limit || (l > 0.0 && (!a.gear_down || roll.abs() > max_roll)) {
        a.ended = Some(FlightEnd::BadLanding);
        info!("bad landing: sink {sink:.0} gear {} roll {:.1}", a.gear_down, roll.to_degrees());
    }
}

/// (in corridor, ground altitude): runway box around friendly bases (flags 0x500, not 0x800):
/// |dx| <= 5, |dy| <= 64 map units (+4/+8 on easy); carriers `catapult::LANDING_BOX` at
/// `catapult::DECK_WU` (the
/// deck's motion on the sea, a few feet, is `sea::Deck`'s; the simulation's objectives judge
/// the flat deck, well within their tolerances). A
/// helicopter's is the whole airfield, |dx| <= 16 (the sim's `objectives`, keep in step).
fn landing_corridor(t: &Theater, east: f64, north: f64, landing: u8, heli: bool) -> (bool, f32) {
    let (mx, my) = (east / 32.0, 32768.0 - north / 32.0);
    let (ex, ey) = if landing == 1 { (4.0, 8.0) } else { (0.0, 0.0) };
    for o in &t.world.objects {
        let flags = o.target_flags as u16;
        if flags & 0x500 == 0 || flags & 0x800 != 0 {
            continue;
        }
        let carrier = flags & 0x200 != 0;
        let (ex, ey) = if carrier && landing == 1 {
            stealth_sim::catapult::LANDING_BOX_EASY
        } else {
            (ex, ey)
        };
        let (bx, by) = if carrier {
            stealth_sim::catapult::LANDING_BOX
        } else if heli {
            (HELI_BASE_HALF_WIDTH, 64.0)
        } else {
            (5.0, 64.0)
        };
        if (mx - o.x as f64).abs() <= bx + ex && (my - o.y as f64).abs() <= by + ey {
            return (true, if carrier { crate::sea::DECK_WU } else { 0.0 });
        }
    }
    (false, 0.0)
}

/// The span over which the ground's slope under an aircraft is measured (metres).
const SLOPE_SPAN_M: f64 = 6.0;

/// Speed (knots) up to which a V/STOL type lands as a helicopter does (`ground_contact`; the
/// sim's `objectives`, keep in step).
pub const VTOL_LANDING_KNOTS: f32 = 50.0;

/// Half width (map units) of a base's landing area for helicopters: the airfield beside the
/// runway (`landing_corridor`).
pub const HELI_BASE_HALF_WIDTH: f64 = 16.0;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A custom mission's airfields are on the side its author gave them: the player rolls
    /// along an enemy runway made friendly, and not along one of his made the enemy's; a placed
    /// forward arming and refuelling point is a helicopter's base.
    #[test]
    fn a_custom_missions_runways_are_its_own() {
        use stealth_mission::custom::*;
        let data = stealth_mission::GameData::load_json(std::path::Path::new("assets/mission"));
        let data = data.expect("assets/mission");
        let index = theater_index("central_europe").unwrap();
        let world = &data.theaters[index].world;
        let of = |blue: bool| {
            let side = Some(if blue { Side::Blue } else { Side::Red });
            let owner = |i: &usize| Owner::of_flags(world.objects[*i].flags).side();
            bases(world).into_iter().find(|i| owner(i) == side).unwrap()
        };
        let (red, blue) = (of(false), of(true));
        let (r, b) = (world.objects[red], world.objects[blue]);
        let mut cm = CustomMission::new(&data, index, Default::default());
        cm.set_owner(world, red, Owner::Blue);
        cm.set_owner(world, blue, Owner::Red);
        let unit = |id, x, y, kind, start| Unit {
            id,
            side: Side::Blue,
            x,
            y,
            heading: 0,
            kind,
            start,
            delay_min: 0,
            route: Vec::new(),
            looped: false,
        };
        let player = UnitKind::Player { aircraft: "f16".into(), wingmen: 0 };
        let farp = UnitKind::Ground { kind: FARP.into(), count: 1 };
        let (fx, fy) = (r.x + 1000, r.y);
        cm.units = vec![
            unit(1, r.x, r.y, player, Start::Ground { base: red as i16 }),
            unit(2, fx, fy, farp, Start::default()),
        ];
        cm.primary = vec![TargetRef::Object(blue as i16)];
        let m = to_mission(&data, &cm, "Test").unwrap();
        let mut t = Theater::read("central_europe");
        // Where the player starts, and halfway along the runway.
        let on = |t: &Theater, x: i32, y: i32, heli: bool| {
            landing_corridor(t, x as f64 * 32.0, (32768 - y) as f64 * 32.0, 3, heli).0
        };
        assert!(!on(&t, r.x, r.y, false) && on(&t, b.x, b.y, false) && !on(&t, fx, fy, true));
        t.take_bases(&m);
        for y in [r.y + 56, r.y, r.y - 56] {
            assert!(on(&t, r.x, y, false));
        }
        assert!(!on(&t, b.x, b.y, false));
        assert!(on(&t, fx, fy, true) && on(&t, fx + 6, fy, true));
    }

    /// Flies one model for `secs` (no theater: no runways, ground at 0), with the controls set
    /// by `ctl` every step. Returns the aircraft and the distance flown (wu).
    fn fly(
        classic: bool,
        a: Aircraft,
        secs: f32,
        landing: u8,
        ctl: impl FnMut(&Aircraft, &mut FlightControls),
    ) -> (Aircraft, f64) {
        fly_with(FlightConstants { landing, ..default() }, classic, a, secs, ctl)
    }

    fn fly_with(
        k: FlightConstants,
        classic: bool,
        mut a: Aircraft,
        secs: f32,
        mut ctl: impl FnMut(&Aircraft, &mut FlightControls),
    ) -> (Aircraft, f64) {
        let tables = SimTables::load();
        let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
        let mut tf = Transform::default();
        let mut c = FlightControls::default();
        let dt = 1.0 / 120.0;
        for _ in 0..(secs / dt) as usize {
            ctl(&a, &mut c);
            if classic {
                step_one(&mut a, &mut pos, &mut tf, dt, &c, &k, &tables, None);
            } else {
                let f = jsb::airframe(k.fdm).expect("a file the model reads");
                jsb::step(&mut a, &mut pos, &mut tf, dt, &c, &k, f, None);
            }
            a.sweep_wing(&k, dt);
        }
        let (e, n, _) = bevy_to_wu(pos.0);
        (a, e.hypot(n))
    }

    pub(super) fn airborne(alt: f32, kts: f32, thrust: f32) -> Aircraft {
        let mut a = Aircraft::new_on_runway(10000.0);
        a.altitude = alt;
        a.on_ground = false;
        a.has_flown = true;
        a.gear_down = false;
        a.velocity = kts * 27.0;
        a.set_thrust = thrust;
        a.thrust = thrust;
        a
    }

    /// Rolling in the air turns the aircraft about its pivot, not about the position under its
    /// belly; up high too (the compressed altitude), and never through the ground.
    #[test]
    fn a_roll_turns_about_the_pivot() {
        let pivot = 2.3;
        for alt in [400.0, 10000.0, 20000.0] {
            let mut a = airborne(alt, 300.0, 0.5);
            let mut pos = WorldPos(wu_to_bevy(100.0, 200.0, a.view_z() as f64));
            let centre =
                |a: &Aircraft, pos: &WorldPos| pos.0 + (a.orientation * Vec3::Y * pivot).as_dvec3();
            let at = centre(&a, &pos);
            for step in 1..=18 {
                let before = a.orientation;
                a.orientation = Aircraft::from_euler(0.0, 0.0, (step as f32 * 10.0).to_radians());
                turn_about_pivot(&mut a, &mut pos, before, pivot);
                assert!((centre(&a, &pos) - at).length() < 0.05, "{alt}: step {step}");
            }
            // Inverted, the position is over the pivot.
            assert!((pos.0.y - at.y - pivot as f64).abs() < 0.05, "{alt}: {}", pos.0.y - at.y);
        }
        // Rolling level just over the ground, the position stops on it.
        let mut a = airborne(200.0, 300.0, 0.5);
        a.ground_altitude = 199.0;
        a.orientation = Aircraft::from_euler(0.0, 0.0, 1.5);
        let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
        let before = a.orientation;
        a.orientation = Aircraft::from_euler(0.0, 0.0, 0.0);
        turn_about_pivot(&mut a, &mut pos, before, pivot);
        assert_eq!(a.altitude, 199.0);
    }

    /// Altitude hold by the autopilot (both models), straight ahead.
    fn level(mut a: Aircraft) -> Aircraft {
        a.autopilot_alt = a.view_z();
        a.waypoint_bearing = 0.0;
        a
    }

    /// Turbulence bumps and rocks the aircraft without throwing it about: at the roughest the
    /// wind alone makes it (0.8) the bumps stay within half a g, the wings within a few degrees
    /// and the autopilot holds its altitude; light chop (0.3) is no more than a tremor. Hands
    /// off, the fly-by-wire keeps about level too.
    #[test]
    fn turbulence_bumps_without_upsetting() {
        for (kts, alt) in [(250.0, 3000.0), (400.0, 15000.0)] {
            for autopilot in [true, false] {
                for (turb, g_most, roll_most, alt_most) in
                    [(0.3f32, 0.2, 1.5, 15.0), (0.8, 0.5, 4.0, 40.0), (1.2, 0.75, 6.0, 60.0)]
                {
                    let mut a = airborne(alt, kts, 70.0);
                    if autopilot {
                        a = level(a);
                    }
                    let k = FlightConstants { landing: 0, ..default() };
                    let mut pos = WorldPos(wu_to_bevy(0.0, 0.0, a.view_z() as f64));
                    let mut tf = Transform::default();
                    let c = FlightControls::default();
                    let dt = 1.0 / 120.0;
                    // Altitude, roll (degrees) and load (g).
                    let mut lo = [f32::MAX; 3];
                    let mut hi = [f32::MIN; 3];
                    for i in 0..(70.0 / dt) as usize {
                        let t = i as f32 * dt;
                        let j = crate::wind::jolt(t, 3.3, turb);
                        a.wind = Vec3::new(j.x, j.y, -j.z) * KNOT_WU;
                        let (r, p) = crate::weather::buffet(t, 5.0, turb);
                        a.orientation = (a.orientation
                            * Quat::from_rotation_z(r * dt)
                            * Quat::from_rotation_x(p * dt))
                        .normalize();
                        let f = jsb::airframe(k.fdm).unwrap();
                        jsb::step(&mut a, &mut pos, &mut tf, dt, &c, &k, f, None);
                        if t > 10.0 {
                            let v = [a.altitude, a.euler().2.to_degrees(), a.gees / 16.0];
                            for n in 0..3 {
                                lo[n] = lo[n].min(v[n]);
                                hi[n] = hi[n].max(v[n]);
                            }
                        }
                    }
                    let what = format!("{kts:.0} kt, autopilot {autopilot}, turbulence {turb}");
                    println!(
                        "{what}: altitude ±{:.0} ft, roll {:.1}..{:.1}°, {:.2}..{:.2} g",
                        (hi[0] - lo[0]) / 2.0,
                        lo[1],
                        hi[1],
                        lo[2],
                        hi[2]
                    );
                    assert!(a.ended.is_none() && a.autopilot() == autopilot, "{what}");
                    assert!(lo[2] > 1.0 - g_most && hi[2] < 1.0 + g_most, "{what}: {lo:?} {hi:?}");
                    assert!(lo[1].abs().max(hi[1].abs()) < roll_most, "{what}: {lo:?} {hi:?}");
                    if autopilot {
                        assert!((hi[0] - lo[0]) / 2.0 < alt_most, "{what}: {lo:?} {hi:?}");
                    }
                }
            }
        }
    }

    /// A headwind shortens the take-off run (the wings meet the air sooner).
    #[test]
    fn headwind_shortens_the_takeoff() {
        let k = FlightConstants { landing: 0, ..FlightConstants::f16() };
        let lift_off = |head_kt: f32| {
            let mut a = Aircraft::new_on_runway(k.fuel);
            // Nose north (-Z): a headwind blows southwards.
            a.wind = Vec3::new(0.0, 0.0, head_kt * KNOT_WU);
            let mut at = None;
            fly_with(k.clone(), false, a, 90.0, |a, c| {
                c.throttle = Some(1.0);
                c.pitch = if a.knots() > 130.0 && a.euler().1 < 0.2 { 0.5 } else { 0.0 };
                if !a.on_ground && at.is_none() {
                    at = Some((a.time, a.ground_knots()));
                }
            });
            at.expect("lifted off")
        };
        let (still, gs_still) = lift_off(0.0);
        let (windy, gs_windy) = lift_off(25.0);
        println!(
            "lift off: still air {still:.1} s at {gs_still:.0} kt, 25 kt headwind {windy:.1} s at {gs_windy:.0} kt"
        );
        assert!(windy < still * 0.95, "{windy} vs {still}");
        assert!(gs_windy < gs_still - 15.0, "{gs_windy} vs {gs_still}");
    }

    /// A crosswind drifts both models downwind; the airspeed stays what the engine gives.
    #[test]
    fn crosswind_drifts_the_aircraft() {
        for classic in [false, true] {
            let mut a = level(airborne(5000.0, 350.0, 70.0));
            let (still, _) = fly(classic, a.clone(), 30.0, 1, |_, _| {});
            // From the west: blowing east.
            a.wind = Vec3::new(30.0 * KNOT_WU, 0.0, 0.0);
            let (b, _) = fly(classic, a, 30.0, 1, |_, _| {});
            let drift = b.ground_vel.x / KNOT_WU;
            println!(
                "classic {classic}: drift {drift:.1} kt, {:.0} kt vs {:.0} kt",
                b.knots(),
                still.knots()
            );
            assert!((drift - 30.0).abs() < 6.0, "classic {classic}: drift {drift}");
            assert!((b.knots() - still.knots()).abs() < 10.0, "classic {classic}");
        }
    }

    /// The autopilot holds a low altitude (both models; the classic one's sits some 50 ft under
    /// at any altitude).
    #[test]
    fn autopilot_holds_a_low_altitude() {
        for (classic, within) in [(false, 10.0), (true, 60.0)] {
            let (a, _) = fly(classic, level(airborne(200.0, 400.0, 70.0)), 60.0, 1, |_, _| {});
            println!("classic {classic}: 200 ft held: {:.0} ft {:.0} kt", a.altitude, a.knots());
            assert!(a.autopilot() && a.ended.is_none(), "classic {classic}");
            assert!((a.altitude - 200.0).abs() < within, "classic {classic}: {}", a.altitude);
        }
    }

    #[test]
    fn performance_compared() {
        for classic in [true, false] {
            let name = if classic { "classic" } else { "modern" };
            for alt in [1000.0, 15000.0] {
                let (a, _) = fly(classic, level(airborne(alt, 400.0, 100.0)), 240.0, 1, |_, _| {});
                println!(
                    "{name}: max speed at {alt} ft: {:.0} kt (alt {:.0})",
                    a.knots(),
                    a.altitude
                );
                assert!((480.0..680.0).contains(&a.knots()), "{name} max speed {}", a.knots());
            }
            let mut t500 = None;
            let mut t = 0.0;
            fly(classic, level(airborne(1000.0, 300.0, 100.0)), 90.0, 1, |a, _| {
                t += 1.0 / 120.0;
                if a.knots() >= 500.0 && t500.is_none() {
                    t500 = Some(t);
                }
            });
            println!("{name}: 300 to 500 kt at full throttle: {t500:?} s");
            // Idle at 1000 ft with the altitude held: speed it falls to.
            let (a, _) = fly(classic, level(airborne(1000.0, 300.0, 0.0)), 120.0, 1, |_, _| {});
            println!(
                "{name}: idle, altitude held: {:.0} kt alt {:.0} stall {:.0} {:?}",
                a.knots(),
                a.altitude,
                a.stall_speed / 27.0,
                a.ended
            );
            // Take-off run: full throttle, pull at 160 kt.
            let mut lift_off = None;
            let mut t = 0.0;
            // No theater, so no runway: crash protection keeps the ground roll legal.
            let (a, _) = fly(classic, Aircraft::new_on_runway(10000.0), 60.0, 0, |a, c| {
                c.throttle = Some(1.0);
                c.pitch = if a.knots() > 160.0 { 0.6 } else { 0.0 };
                t += 1.0 / 120.0;
                if !a.on_ground && lift_off.is_none() {
                    lift_off = Some((t, a.knots()));
                }
            });
            println!(
                "{name}: lift-off {lift_off:?}, after 60 s {:.0} kt alt {:.0}",
                a.knots(),
                a.altitude
            );
            assert!(lift_off.is_some(), "{name} did not take off");
            // Full pull, bank 75 deg, 400 kt at 10000 ft for 10 s: heading change and speed.
            let mut a0 = airborne(10000.0, 400.0, 100.0);
            a0.orientation = Aircraft::from_euler(0.0, 0.0, 75f32.to_radians());
            let (a, _) = fly(classic, a0, 10.0, 1, |_, c| c.pitch = 1.0);
            let (h, p, r) = a.euler();
            println!(
                "{name}: 10 s full pull: heading {:.0} pitch {:.0} roll {:.0} {:.0} kt {:.1} g alt {:.0}",
                h.to_degrees(),
                p.to_degrees(),
                r.to_degrees(),
                a.knots(),
                a.gees / 16.0,
                a.altitude
            );
            // Roll rate: full stick for 1 s at 400 kt.
            let (a, _) = fly(classic, airborne(10000.0, 400.0, 70.0), 1.0, 1, |_, c| c.roll = 1.0);
            println!("{name}: roll after 1 s full stick {:.0} deg", a.euler().2.to_degrees());
            // Hands off at 400 kt: the path stays level.
            let (a, _) = fly(classic, airborne(5000.0, 400.0, 70.0), 20.0, 1, |_, _| {});
            println!(
                "{name}: 20 s hands off: alt {:.0} pitch {:.1} {:.0} kt",
                a.altitude,
                a.euler().1.to_degrees(),
                a.knots()
            );
        }
    }

    /// Full afterburner.
    fn reheat(mut a: Aircraft) -> Aircraft {
        a.set_afterburner = Some(1.0);
        a.afterburner = 1.0;
        a
    }

    /// Tornado IDS (modern, the wings sweeping): subsonic low down without the afterburners,
    /// about Mach 1.2 with them, past Mach 1.6 high up; a 1 g stall about 130 kt with the slats
    /// and flaps out, a good deal faster clean.
    #[test]
    fn tornado_performance() {
        let k = FlightConstants::tornado;
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!(
            "Tornado: dry max speed at 1000 ft: {:.0} kt, sweep {:.2}",
            a.knots(),
            a.wing_sweep
        );
        assert!((560.0..680.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(reheat(airborne(1000.0, 500.0, 100.0)), 240.0);
        println!("Tornado: max speed at 1000 ft: {:.0} kt, sweep {:.2}", a.knots(), a.wing_sweep);
        assert!((700.0..840.0).contains(&a.knots()), "sea level {}", a.knots());
        assert!(a.wing_sweep > 0.99, "swept back {}", a.wing_sweep);
        let a = run(reheat(airborne(36000.0, 600.0, 100.0)), 300.0);
        println!("Tornado: max speed at 36000 ft: {:.0} kt", a.knots());
        assert!(a.knots() > 920.0, "at altitude {}", a.knots());
        // The stall speeds the warnings use, at 1 g.
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("Tornado: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((115.0..145.0).contains(&flaps), "flaps {flaps}");
        assert!(clean > flaps + 20.0, "clean {clean}");
    }

    /// A-10C (modern): about 380 kt low down at full throttle, no afterburner, a 1 g stall about
    /// 120 kt clean and slower with the flaps.
    #[test]
    fn a10_performance() {
        let k = FlightConstants::a10;
        assert!(!k().afterburner());
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 300.0, 100.0), 240.0);
        println!("A-10: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((355.0..405.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(airborne(20000.0, 300.0, 100.0), 300.0);
        println!("A-10: max speed at 20000 ft: {:.0} kt", a.knots());
        let mut slow = airborne(1000.0, 170.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("A-10: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((110.0..135.0).contains(&clean), "clean {clean}");
        assert!(flaps < clean - 8.0, "flaps {flaps}");
        // The classic model's top speed.
        let c = fly_with(k(), true, level(airborne(1000.0, 300.0, 100.0)), 120.0, |_, _| {}).0;
        println!("A-10 classic: max speed {:.0} kt", c.knots());
        assert!((340.0..420.0).contains(&c.knots()), "classic {}", c.knots());
    }

    /// A-6C (modern): about 560 kt low down at full throttle, subsonic at altitude, no
    /// afterburner; a slow approach with its slats and flaps down; 6.5 g.
    #[test]
    fn a6_performance() {
        let k = FlightConstants::a6;
        assert!(!k().afterburner() && k().terrain_following);
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 450.0, 100.0), 240.0);
        println!("A-6: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((520.0..600.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(airborne(36000.0, 420.0, 100.0), 400.0);
        let mach = a.knots() / 573.6;
        println!("A-6: max speed at 36000 ft: {:.0} kt (Mach {mach:.2})", a.knots());
        assert!((0.70..0.90).contains(&mach), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("A-6: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((90.0..115.0).contains(&flaps), "flaps {flaps}");
        assert!(flaps < clean - 15.0, "clean {clean}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 500.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("A-6: peak load {peak:.1} g");
        assert!((6.0..6.6).contains(&peak), "peak {peak}");
        // The classic model's top speed.
        let c = fly_with(k(), true, level(airborne(1000.0, 450.0, 100.0)), 120.0, |_, _| {}).0;
        println!("A-6 classic: max speed {:.0} kt", c.knots());
        assert!((520.0..600.0).contains(&c.knots()), "classic {}", c.knots());
    }

    /// C-5 Galaxy (always the modern model): about Mach 0.8 at altitude, its cruise; a 1 g
    /// stall near 115 kt with the flaps at its starting weight; off the ground well within the
    /// runway at full throttle with the flaps; 2.5 g.
    #[test]
    fn c5_performance() {
        let k = FlightConstants::c5;
        assert!(!k().afterburner() && k().modern_only);
        let heavy = |mut a: Aircraft| {
            a.fuel = k().fuel;
            a
        };
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(heavy(a)), secs, |_, _| {}).0;
        let a = run(airborne(30000.0, 420.0, 100.0), 400.0);
        let mach = a.knots() / 589.0;
        println!("C-5: max speed at 30000 ft: {:.0} kt (Mach {mach:.2})", a.knots());
        assert!((0.76..0.88).contains(&mach), "at altitude {}", a.knots());
        let a = run(airborne(1000.0, 300.0, 100.0), 300.0);
        println!("C-5: max speed at 1000 ft: {:.0} kt", a.knots());
        // Full throttle low down runs past the real one's limit speed (the model has none).
        assert!((330.0..520.0).contains(&a.knots()), "sea level {}", a.knots());
        let mut slow = heavy(airborne(1000.0, 200.0, 70.0));
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("C-5: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((135.0..175.0).contains(&clean), "clean {clean}");
        assert!((100.0..130.0).contains(&flaps), "flaps {flaps}");
        // The take-off roll: full throttle, the flaps out, the stick pulled back from `vr` knots.
        // It must leave the ground well inside the runway: the player starts 57 map units (32 ft
        // each in the flight model) past the runway box's centre, which ends 64 units the other
        // side (72 on easy), so about 3,900 ft ahead; running off the end is a crash.
        let take_off = |vr: f32, pull: f32| {
            let kl = FlightConstants { landing: 0, ..k() };
            let mut liftoff = None;
            let mut x = 0.0;
            let mut a0 = Aircraft::new_on_runway(kl.fuel);
            a0.flaps = true;
            fly_with(kl, false, a0, 90.0, |a, c| {
                c.throttle = Some(1.0);
                x += a.knots() * 1.6878 / 120.0;
                c.pitch = if a.knots() > vr { pull } else { 0.0 };
                if !a.on_ground && liftoff.is_none() {
                    liftoff = Some((x, a.knots()));
                }
            });
            println!("C-5: rotating at {vr} kt ({pull}): lift-off {liftoff:?} (ft, kt)");
            liftoff.expect("the C-5 did not take off").0
        };
        let best = take_off(0.0, 1.0);
        assert!(best < 2800.0, "take-off roll {best} ft");
        // Pulling only at the 1 g stall speed.
        let late = take_off(115.0, 1.0);
        assert!(late < 3400.0, "take-off roll rotating late {late} ft");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, heavy(airborne(10000.0, 330.0, 100.0)), 6.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("C-5: peak load {peak:.1} g");
        assert!((2.0..2.6).contains(&peak), "peak {peak}");
    }

    /// AC-130: about 300 kt flat out, a 100-115 kt stall clean, airborne well inside the runway,
    /// 3 g.
    #[test]
    fn c130_performance() {
        let k = FlightConstants::c130;
        assert!(!k().afterburner() && k().modern_only);
        let heavy = |mut a: Aircraft| {
            a.fuel = k().fuel;
            a
        };
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(heavy(a)), secs, |_, _| {}).0;
        let a = run(airborne(20000.0, 250.0, 100.0), 400.0);
        println!("AC-130: max speed at 20000 ft: {:.0} kt", a.knots());
        assert!((260.0..340.0).contains(&a.knots()), "at altitude {}", a.knots());
        let a = run(airborne(1000.0, 250.0, 100.0), 300.0);
        println!("AC-130: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((270.0..340.0).contains(&a.knots()), "sea level {}", a.knots());
        let mut slow = heavy(airborne(1000.0, 160.0, 60.0));
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("AC-130: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((105.0..125.0).contains(&clean), "clean {clean}");
        assert!((80.0..100.0).contains(&flaps), "flaps {flaps}");
        // The take-off roll, as the C-5's: well inside the 3,900 ft ahead of the start.
        let take_off = |vr: f32| {
            let kl = FlightConstants { landing: 0, ..k() };
            let mut liftoff = None;
            let mut x = 0.0;
            let mut a0 = Aircraft::new_on_runway(kl.fuel);
            a0.flaps = true;
            fly_with(kl, false, a0, 90.0, |a, c| {
                c.throttle = Some(1.0);
                x += a.knots() * 1.6878 / 120.0;
                c.pitch = if a.knots() > vr { 1.0 } else { 0.0 };
                if !a.on_ground && liftoff.is_none() {
                    liftoff = Some((x, a.knots()));
                }
            });
            println!("AC-130: rotating at {vr} kt: lift-off {liftoff:?} (ft, kt)");
            liftoff.expect("the AC-130 did not take off").0
        };
        assert!(take_off(0.0) < 3000.0);
        assert!(take_off(100.0) < 3400.0);
        let mut peak: f32 = 0.0;
        fly_with(k(), false, heavy(airborne(8000.0, 250.0, 100.0)), 6.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("AC-130: peak load {peak:.1} g");
        assert!((2.5..3.2).contains(&peak), "peak {peak}");
        // The orbit: 30 degrees of bank at 200 kt holds without stalling.
        let a = run(airborne(8000.0, 200.0, 60.0), 20.0);
        println!("AC-130: level at 60% throttle: {:.0} kt", a.knots());
    }

    /// F-22A: supersonic at altitude without the afterburner, past Mach 2 with it; 9 g.
    #[test]
    fn f22_performance() {
        let k = FlightConstants::f22;
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("F-22 modern: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((650.0..790.0).contains(&a.knots()), "dry sea level {}", a.knots());
        // Supercruise: past Mach 1.5 at altitude without the afterburner.
        let a = run(airborne(36000.0, 700.0, 100.0), 400.0);
        println!("F-22 modern: dry max speed at 36000 ft: {:.0} kt", a.knots());
        assert!((860.0..1060.0).contains(&a.knots()), "supercruise {}", a.knots());
        let a = run(reheat(airborne(1000.0, 600.0, 100.0)), 240.0);
        println!("F-22 modern: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((780.0..960.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(36000.0, 900.0, 100.0)), 240.0);
        println!("F-22 modern: max speed at 36000 ft: {:.0} kt, fuel {:.0} lb", a.knots(), a.fuel);
        assert!((1080.0..1360.0).contains(&a.knots()), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F-22: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((95.0..135.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 500.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-22 modern: peak load {peak:.1} g");
        assert!((7.6..9.05).contains(&peak), "peak {peak}");
    }

    /// F-35C: subsonic without the afterburner, about Mach 1.1 low down and Mach 1.6 high up
    /// with it; a slow carrier approach with the flaps down; 7.5 g.
    #[test]
    fn f35c_performance() {
        let k = FlightConstants::f35c;
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("F-35C modern: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((560.0..660.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(airborne(36000.0, 500.0, 100.0), 400.0);
        println!("F-35C modern: dry max speed at 36000 ft: {:.0} kt", a.knots());
        assert!((480.0..600.0).contains(&a.knots()), "dry at altitude {}", a.knots());
        let a = run(reheat(airborne(1000.0, 600.0, 100.0)), 240.0);
        println!("F-35C modern: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((660.0..780.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(36000.0, 700.0, 100.0)), 300.0);
        println!("F-35C modern: max speed at 36000 ft: {:.0} kt, fuel {:.0} lb", a.knots(), a.fuel);
        assert!((850.0..980.0).contains(&a.knots()), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F-35C: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((85.0..120.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 500.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-35C modern: peak load {peak:.1} g");
        assert!((6.5..7.6).contains(&peak), "peak {peak}");
    }

    /// Rafale: Mach 1.1 low down and Mach 1.8 high up with the afterburners, supersonic high up
    /// without them; about 115 kt for the approach; 9 g.
    #[test]
    fn rafale_performance() {
        let k = FlightConstants::rafale;
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("Rafale modern: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((600.0..720.0).contains(&a.knots()), "dry sea level {}", a.knots());
        // Supercruise: past Mach 1.2 at altitude without the afterburners.
        let a = run(airborne(36000.0, 700.0, 100.0), 400.0);
        println!("Rafale modern: dry max speed at 36000 ft: {:.0} kt", a.knots());
        assert!((700.0..860.0).contains(&a.knots()), "supercruise {}", a.knots());
        let a = run(reheat(airborne(1000.0, 600.0, 100.0)), 240.0);
        println!("Rafale modern: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((690.0..800.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(36000.0, 900.0, 100.0)), 300.0);
        println!(
            "Rafale modern: max speed at 36000 ft: {:.0} kt, fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((960.0..1100.0).contains(&a.knots()), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("Rafale: stall {clean:.0} kt clean, {flaps:.0} kt in the approach setting");
        assert!((90.0..125.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 500.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("Rafale modern: peak load {peak:.1} g");
        assert!((8.0..9.05).contains(&peak), "peak {peak}");
    }

    /// Typhoon: Mach 1.3 low down and nearly Mach 2 high up with the afterburners, Mach 1.5 high
    /// up without them; about 120 kt for the approach; 9 g.
    #[test]
    fn typhoon_performance() {
        let k = FlightConstants::typhoon;
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("Typhoon modern: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((640.0..740.0).contains(&a.knots()), "dry sea level {}", a.knots());
        // Supercruise: past Mach 1.3 at altitude without the afterburners.
        let a = run(airborne(36000.0, 700.0, 100.0), 400.0);
        println!("Typhoon modern: dry max speed at 36000 ft: {:.0} kt", a.knots());
        assert!((750.0..900.0).contains(&a.knots()), "supercruise {}", a.knots());
        let a = run(reheat(airborne(1000.0, 600.0, 100.0)), 240.0);
        println!("Typhoon modern: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((760.0..890.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(36000.0, 900.0, 100.0)), 300.0);
        println!(
            "Typhoon modern: max speed at 36000 ft: {:.0} kt, fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((1060.0..1200.0).contains(&a.knots()), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("Typhoon: stall {clean:.0} kt clean, {flaps:.0} kt in the approach setting");
        assert!((90.0..130.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 500.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("Typhoon modern: peak load {peak:.1} g");
        assert!((8.0..9.05).contains(&peak), "peak {peak}");
    }

    /// F/A-18E: subsonic without the afterburner, about Mach 1.1 low down and Mach 1.6 high up
    /// with it; a slow approach with the flaps down; 7.5 g.
    #[test]
    fn fa18e_performance() {
        let k = FlightConstants::fa18e;
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("F/A-18E modern: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((560.0..660.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(airborne(36000.0, 500.0, 100.0), 400.0);
        println!("F/A-18E modern: dry max speed at 36000 ft: {:.0} kt", a.knots());
        assert!((480.0..600.0).contains(&a.knots()), "dry at altitude {}", a.knots());
        let a = run(reheat(airborne(1000.0, 600.0, 100.0)), 240.0);
        println!("F/A-18E modern: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((660.0..780.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(36000.0, 700.0, 100.0)), 300.0);
        println!(
            "F/A-18E modern: max speed at 36000 ft: {:.0} kt, fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((850.0..1000.0).contains(&a.knots()), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F/A-18E: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((90.0..125.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 500.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F/A-18E modern: peak load {peak:.1} g");
        // (It bleeds speed fast in a full pull: short of its 7.5 g limit in 5 s from 500 kt.)
        assert!((6.5..7.6).contains(&peak), "peak {peak}");
    }

    /// F-16: Mach 1.2 class at sea level, past 1050 kt at 36000 ft (modern) with the afterburner,
    /// subsonic without it; 9 g and a fast roll.
    #[test]
    fn f16_performance() {
        let k = FlightConstants::f16;
        let (a, _) = fly_with(k(), false, level(airborne(1000.0, 500.0, 100.0)), 240.0, |_, _| {});
        println!("F-16 modern: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((580.0..680.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let (a, _) = fly_with(k(), false, level(airborne(36000.0, 500.0, 100.0)), 400.0, |_, _| {});
        println!("F-16 modern: dry max speed at 36000 ft: {:.0} kt", a.knots());
        assert!((520.0..650.0).contains(&a.knots()), "dry at altitude {}", a.knots());
        // Half throttle is a cruise, not nearly full speed.
        let (a, _) = fly_with(k(), false, level(airborne(10000.0, 450.0, 50.0)), 240.0, |_, _| {});
        println!("F-16 modern: half throttle at 10000 ft: {:.0} kt", a.knots());
        assert!((400.0..540.0).contains(&a.knots()), "half throttle {}", a.knots());
        for classic in [false, true] {
            let name = if classic { "classic" } else { "modern" };
            let (a, _) = fly_with(
                k(),
                classic,
                level(reheat(airborne(1000.0, 500.0, 100.0))),
                240.0,
                |_, _| {},
            );
            println!("F-16 {name}: max speed at 1000 ft: {:.0} kt", a.knots());
            assert!((700.0..840.0).contains(&a.knots()), "{name} sea level {}", a.knots());
            let (a, _) = fly_with(
                k(),
                classic,
                level(reheat(airborne(36000.0, 600.0, 100.0))),
                // (The full afterburner empties the tanks in about six minutes.)
                300.0,
                |_, _| {},
            );
            println!("F-16 {name}: max speed at 36000 ft: {:.0} kt", a.knots());
            // The classic model's altitude gain is about +27% at 36000 ft.
            assert!(
                a.knots() > if classic { 900.0 } else { 1050.0 },
                "{name} at altitude {}",
                a.knots()
            );
            let (a, _) =
                fly_with(k(), classic, airborne(10000.0, 400.0, 70.0), 1.0, |_, c| c.roll = 1.0);
            let roll = a.euler().2.to_degrees();
            println!("F-16 {name}: roll after 1 s full stick {roll:.0} deg");
        }
        // Modern: a full pull (wings level) at 500 kt goes well past the F-117A's 7 g towards the
        // 9 g limit (the limiters close in on it gradually), rolls past 200 deg/s.
        let a0 = airborne(10000.0, 500.0, 100.0);
        let mut peak: f32 = 0.0;
        fly_with(k(), false, a0, 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-16 modern: peak load {peak:.1} g");
        assert!((7.6..9.05).contains(&peak), "peak {peak}");
        let mut turned = 0.0;
        let mut last = 0.0;
        fly_with(k(), false, airborne(10000.0, 400.0, 70.0), 1.5, |a, c| {
            c.roll = 1.0;
            let r = a.euler().2;
            let mut d = r - last;
            if d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            turned += d;
            last = r;
        });
        println!("F-16 modern: rolled {:.0} deg in 1.5 s", turned.to_degrees());
        // (It has to get its roll going first.)
        assert!(turned.to_degrees() > 280.0, "rolled {}", turned.to_degrees());
    }

    /// Hard turns bleed the energy (a full pull from a 75 degree bank at full power, the F-16's
    /// afterburner lit), and the F-16 doesn't leap to speed even with it.
    #[test]
    fn hard_turns_bleed_speed() {
        for (name, k) in [("F-117", FlightConstants::default()), ("F-16", FlightConstants::f16())] {
            let mut a0 = reheat(airborne(5000.0, 400.0, 100.0));
            a0.orientation = Aircraft::from_euler(0.0, 0.0, 75f32.to_radians());
            let (a, _) = fly_with(k.clone(), false, a0, 5.0, |_, c| c.pitch = 1.0);
            println!("{name}: 5 s full pull from 400 kt: {:.0} kt", a.knots());
            assert!(a.knots() < 370.0, "{name} {}", a.knots());
        }
        let mut t = 0.0;
        let mut t450 = None;
        fly_with(
            FlightConstants::f16(),
            false,
            level(reheat(airborne(1000.0, 300.0, 100.0))),
            20.0,
            |a, _| {
                t += 1.0 / 120.0;
                if a.knots() >= 450.0 && t450.is_none() {
                    t450 = Some(t);
                }
            },
        );
        println!("F-16: 300 to 450 kt with the afterburner: {t450:?} s");
        assert!(t450.is_some_and(|t| t > 8.5), "{t450:?}");
    }

    /// At idle every jet burns a little, not more than with the throttle just open, and the
    /// gauge shows what it burns.
    #[test]
    fn idling_burns_fuel() {
        for kind in crate::aircraft::AircraftKind::ALL {
            let k = kind.spec().flight();
            if k.heli.is_some() {
                continue;
            }
            let at = |set: f32| {
                let mut a = Aircraft::new_on_runway(k.fuel);
                a.set_thrust = set;
                fuel_flow(&a, &k)
            };
            let (idle, open, full) = (at(0.0), at(5.0), at(100.0));
            assert!(idle > 0.0 && idle <= open && idle < 0.25 * full, "{kind:?}: {idle} {full}");
            let mut a = Aircraft::new_on_runway(k.fuel);
            for _ in 0..61 * 60 {
                engine(&mut a, &FlightControls::default(), &k, 1.0 / 60.0);
            }
            let burnt = k.fuel - a.fuel;
            assert!((burnt - idle).abs() < 0.1 * idle, "{kind:?}: {burnt} of {idle}");
        }
    }

    /// The throttle lever with an afterburner: dry thrust up to the detent, full dry thrust in
    /// its gap, the afterburner past it; without one the whole travel is dry thrust.
    #[test]
    fn afterburner_lever() {
        let mut a = Aircraft::new_on_runway(10000.0);
        for (t, thrust, ab) in [
            (0.0, 0.0, None),
            (AB_DETENT / 2.0, 50.0, None),
            (AB_DETENT, 100.0, None),
            (AB_DETENT + AB_GAP / 2.0, 100.0, None),
            (AB_DETENT + AB_GAP, 100.0, Some(0.0)),
            (1.0, 100.0, Some(1.0)),
        ] {
            a.set_lever(t, true);
            assert_eq!(a.set_thrust, thrust, "lever {t}");
            match (a.set_afterburner, ab) {
                (Some(x), Some(y)) => assert!((x - y).abs() < 1e-5, "lever {t}: {x}"),
                (x, y) => assert_eq!(x, y, "lever {t}"),
            }
            assert!((a.lever(true) - t).abs() < 1e-5 || ab.is_none() && t > AB_DETENT);
        }
        a.set_lever(0.9, false);
        assert_eq!((a.set_thrust, a.set_afterburner), (90.0, None));
    }

    /// A held throttle key stops at full dry thrust, then pushes through the detent; the lit
    /// afterburner burns several times the fuel and speeds the F-16 up.
    #[test]
    fn afterburner_keys_and_fuel() {
        let k = FlightConstants::f16;
        let a0 = airborne(10000.0, 400.0, 90.0);
        let mut lit_at = None;
        let mut t = 0.0;
        let (a, _) = fly_with(k(), false, a0.clone(), 3.0, |a, c| {
            c.throttle_rate = 1.0;
            t += 1.0 / 120.0;
            if lit_at.is_none() && a.set_afterburner.is_some() {
                lit_at = Some(t);
            }
        });
        let lit_at = lit_at.expect("through the detent");
        assert!(lit_at > 0.2 + AB_PUSH, "the detent holds the key a moment: {lit_at}");
        assert!(a.afterburner > AB_MIN, "lit {}", a.afterburner);
        // Back below it.
        let (b, _) = fly_with(k(), false, a.clone(), 3.0, |_, c| c.throttle_rate = -1.0);
        assert!(b.set_afterburner.is_none() && b.afterburner == 0.0);
        // A minute at full dry thrust and with the full afterburner.
        let run = |a: Aircraft| fly_with(k(), false, level(a), 60.0, |_, _| {}).0;
        let dry = run(airborne(10000.0, 400.0, 100.0));
        let wet = run(reheat(airborne(10000.0, 400.0, 100.0)));
        let burnt = |x: &Aircraft| 10000.0 - x.fuel;
        assert!(burnt(&wet) > 3.0 * burnt(&dry), "{} vs {}", burnt(&wet), burnt(&dry));
        assert!(wet.knots() > dry.knots() + 50.0, "{} vs {}", wet.knots(), dry.knots());
        // The F-117A has none.
        let (c, _) =
            fly(false, airborne(10000.0, 400.0, 100.0), 2.0, 1, |_, c| c.throttle_rate = 1.0);
        assert!(c.set_afterburner.is_none() && c.afterburner == 0.0);
    }

    /// The Tornado's wings go back as it speeds up and forward as it slows down or lowers the
    /// flaps, taking their time; swept back it is faster at full throttle.
    #[test]
    fn tornado_wings_sweep_with_speed() {
        let k = FlightConstants::tornado;
        let slow = fly_with(k(), false, level(airborne(5000.0, 300.0, 70.0)), 10.0, |_, _| {}).0;
        assert_eq!(slow.wing_sweep, 0.0);
        let mut fast = airborne(5000.0, 600.0, 100.0);
        let (a, _) = fly_with(k(), false, level(fast.clone()), 2.0, |_, _| {});
        assert!(a.wing_sweep > 0.2 && a.wing_sweep < 0.5, "moving back: {}", a.wing_sweep);
        let (a, _) = fly_with(k(), false, level(fast.clone()), 10.0, |_, _| {});
        assert!(a.wing_sweep > 0.95, "back: {}", a.wing_sweep);
        // Fully forward again with the flaps, whatever the speed.
        let mut b = a.clone();
        b.flaps = true;
        let (b, _) = fly_with(k(), false, b, 8.0, |_, _| {});
        assert_eq!(b.wing_sweep, 0.0);
        // With the wings held forward it is slower at full throttle low down.
        fast.velocity = 500.0 * 27.0;
        let swept = fly_with(k(), false, level(reheat(fast.clone())), 60.0, |_, _| {}).0;
        let mut held = FlightConstants::tornado();
        held.aero.swing_wing.as_mut().unwrap().mach = (5.0, 6.0);
        let forward = fly_with(held, false, level(reheat(fast)), 60.0, |_, _| {}).0;
        assert!(
            swept.knots() > forward.knots() + 20.0,
            "swept {} vs forward {}",
            swept.knots(),
            forward.knots()
        );
        // The classic model draws them too.
        let (c, _) = fly_with(k(), true, level(airborne(5000.0, 600.0, 100.0)), 10.0, |_, _| {});
        assert!(c.wing_sweep > 0.95, "classic: {}", c.wing_sweep);
    }

    /// F-14B (modern): Mach 1.2 class low down and about Mach 1.9 high up with the
    /// afterburners, subsonic without; a slow approach with the wings forward and the flaps
    /// out; 6.5-7 g.
    #[test]
    fn f14b_performance() {
        let k = FlightConstants::f14b;
        assert!(k().afterburner() && k().aero.swing_wing.is_some());
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("F-14B: dry max speed at 1000 ft: {:.0} kt, sweep {:.2}", a.knots(), a.wing_sweep);
        assert!((560.0..680.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(reheat(airborne(1000.0, 650.0, 100.0)), 240.0);
        println!("F-14B: max speed at 1000 ft: {:.0} kt, sweep {:.2}", a.knots(), a.wing_sweep);
        assert!((720.0..820.0).contains(&a.knots()), "sea level {}", a.knots());
        assert!(a.wing_sweep > 0.99, "swept back {}", a.wing_sweep);
        let a = run(reheat(airborne(36000.0, 800.0, 100.0)), 300.0);
        let mach = a.knots() / 573.6;
        println!(
            "F-14B: max speed at 36000 ft: {:.0} kt (Mach {mach:.2}), fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((1.75..2.05).contains(&mach), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 180.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F-14B: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((95.0..125.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 450.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-14B: peak load {peak:.1} g");
        assert!((6.3..7.1).contains(&peak), "peak {peak}");
    }

    /// F-111F (modern): about Mach 1.2 on the deck and well past Mach 2 high up with the
    /// afterburners, subsonic without; a slow approach with the wings forward and the flaps
    /// out; heavy in the turn.
    #[test]
    fn f111_performance() {
        let k = FlightConstants::f111;
        assert!(k().afterburner() && k().aero.swing_wing.is_some() && k().terrain_following);
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!(
            "F-111F: dry max speed at 1000 ft: {:.0} kt, sweep {:.2}",
            a.knots(),
            a.wing_sweep
        );
        assert!((540.0..660.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(reheat(airborne(1000.0, 650.0, 100.0)), 240.0);
        println!("F-111F: max speed at 1000 ft: {:.0} kt, sweep {:.2}", a.knots(), a.wing_sweep);
        assert!((760.0..840.0).contains(&a.knots()), "sea level {}", a.knots());
        assert!(a.wing_sweep > 0.99, "swept back {}", a.wing_sweep);
        let a = run(reheat(airborne(40000.0, 800.0, 100.0)), 360.0);
        let mach = a.knots() / 573.6;
        println!(
            "F-111F: max speed at 40000 ft: {:.0} kt (Mach {mach:.2}), fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((1.9..2.4).contains(&mach), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 200.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F-111F: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((105.0..135.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 480.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-111F: peak load {peak:.1} g");
        assert!((5.0..7.4).contains(&peak), "peak {peak}");
    }

    /// F-4E (modern): about Mach 1.2 low down and Mach 2.2 high up with the afterburners,
    /// subsonic without; a fast approach on the flaps; 7.33 g.
    #[test]
    fn f4e_performance() {
        let k = FlightConstants::f4e;
        assert!(k().afterburner() && k().aero.swing_wing.is_none());
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("F-4E: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((560.0..680.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(reheat(airborne(1000.0, 650.0, 100.0)), 240.0);
        println!("F-4E: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((720.0..810.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(40000.0, 800.0, 100.0)), 360.0);
        let mach = a.knots() / 573.6;
        println!(
            "F-4E: max speed at 40000 ft: {:.0} kt (Mach {mach:.2}), fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((2.0..2.35).contains(&mach), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 200.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F-4E: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((115.0..145.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 450.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-4E: peak load {peak:.1} g");
        // (A little short of the limit: the speed it pulls from is gone by then.)
        assert!((6.2..7.5).contains(&peak), "peak {peak}");
    }

    #[test]
    fn f15e_performance() {
        let k = FlightConstants::f15e;
        assert!(k().afterburner() && k().aero.swing_wing.is_none());
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(airborne(1000.0, 500.0, 100.0), 240.0);
        println!("F-15E: dry max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((580.0..700.0).contains(&a.knots()), "dry sea level {}", a.knots());
        let a = run(reheat(airborne(1000.0, 650.0, 100.0)), 240.0);
        println!("F-15E: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((740.0..830.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(reheat(airborne(40000.0, 800.0, 100.0)), 360.0);
        let mach = a.knots() / 573.6;
        println!(
            "F-15E: max speed at 40000 ft: {:.0} kt (Mach {mach:.2}), fuel {:.0} lb",
            a.knots(),
            a.fuel
        );
        assert!((2.0..2.5).contains(&mach), "at altitude {}", a.knots());
        let mut slow = airborne(1000.0, 200.0, 60.0);
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("F-15E: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((110.0..140.0).contains(&flaps), "flaps {flaps}");
        let mut peak: f32 = 0.0;
        fly_with(k(), false, airborne(10000.0, 450.0, 100.0), 5.0, |a, c| {
            c.pitch = 1.0;
            peak = peak.max(a.gees / 16.0);
        });
        println!("F-15E: peak load {peak:.1} g");
        assert!((7.0..9.5).contains(&peak), "peak {peak}");
    }

    /// The F-14's wing sweep handle: out of AUTO it holds the wing back, never forward of the
    /// schedule; back in AUTO the schedule has it again.
    #[test]
    fn f14_sweep_handle() {
        let k = FlightConstants::f14b;
        let mut a = airborne(5000.0, 300.0, 70.0);
        a.sweep_command = Some(1.0);
        let (a, _) = fly_with(k(), false, level(a), 10.0, |_, _| {});
        assert!(a.wing_sweep > 0.99, "held back slow: {}", a.wing_sweep);
        let mut b = a.clone();
        b.sweep_command = None;
        let (b, _) = fly_with(k(), false, level(b), 10.0, |_, _| {});
        assert_eq!(b.wing_sweep, 0.0, "AUTO slow");
        // Fast, a forward command does not bring it forward of the schedule.
        let mut c = reheat(airborne(20000.0, 650.0, 100.0));
        c.sweep_command = Some(0.0);
        let (c, _) = fly_with(k(), false, level(c), 10.0, |_, _| {});
        assert!(c.wing_sweep > 0.95, "schedule wins: {}", c.wing_sweep);
    }

    #[test]
    fn brakes() {
        for classic in [true, false] {
            for throttle in [0.0, 0.3, 0.6, 1.0] {
                // Rolling at 120 kt with the brakes on (no runway: crash protection).
                let mut a0 = Aircraft::new_on_runway(10000.0);
                a0.velocity = 120.0 * 27.0;
                a0.brakes = true;
                let mut stop = None;
                let mut t = 0.0;
                let (a, d) = fly(classic, a0, 30.0, 0, |a, c| {
                    c.throttle = Some(throttle);
                    t += 1.0 / 120.0;
                    if a.knots() < 1.0 && stop.is_none() {
                        stop = Some(t);
                    }
                });
                println!(
                    "classic {classic} throttle {throttle}: stopped {stop:?} after {d:.0} wu, {:.0} kt after 30 s",
                    a.knots()
                );
            }
            // Speed brake: 10 s at idle from 400 kt, altitude held, with and without.
            let speeds = [false, true].map(|brakes| {
                let mut a0 = level(airborne(5000.0, 400.0, 0.0));
                a0.brakes = brakes;
                fly(classic, a0, 10.0, 1, |_, _| {}).0.knots()
            });
            println!(
                "classic {classic}: 10 s idle from 400 kt: {:.0} kt, with speed brake {:.0} kt",
                speeds[0], speeds[1]
            );
            assert!(speeds[1] < speeds[0] - 50.0);
        }
    }

    /// Modern model: pulling and releasing the stick leaves the nose where it was.
    #[test]
    fn release_holds_nose() {
        for kts in [250.0, 450.0] {
            let mut t = 0.0;
            let mut at_release = 0.0;
            let mut lowest = f32::MAX;
            fly(false, airborne(8000.0, kts, 70.0), 4.0, 1, |a, c| {
                t += 1.0 / 120.0;
                let pitch = a.euler().1.to_degrees();
                if t < 1.5 {
                    c.pitch = 0.5;
                    at_release = pitch;
                } else {
                    c.pitch = 0.0;
                    lowest = lowest.min(pitch);
                }
            });
            println!("{kts} kt: pitch at release {at_release:.1}, lowest after {lowest:.1}");
            assert!(at_release > 3.0, "the pull raised the nose ({at_release:.1})");
            assert!(
                lowest > at_release - 1.0,
                "{kts} kt: nose dropped from {at_release:.1} to {lowest:.1}"
            );
        }
    }

    /// Modern model: hands off in a 45 degree bank, the turn stays (nearly) level.
    #[test]
    fn banked_turn_holds_altitude() {
        let mut a0 = airborne(8000.0, 350.0, 80.0);
        a0.orientation = Aircraft::from_euler(0.0, 0.0, 45f32.to_radians());
        let (a, _) = fly(false, a0, 10.0, 1, |_, _| {});
        let (h, _, r) = a.euler();
        println!(
            "10 s in a 45 deg bank: alt {:.0} heading {:.0} roll {:.0}",
            a.altitude,
            h.to_degrees(),
            r.to_degrees()
        );
        assert!((a.altitude - 8000.0).abs() < 150.0, "altitude {}", a.altitude);
        assert!(h.to_degrees() > 20.0, "the aircraft turned");
    }

    /// Modern model: the flaps lower the stall speed and allow a higher angle of attack, and
    /// level flight with them out still needs a positive one (the nose above the horizon).
    #[test]
    fn flaps() {
        let stall = |flaps: bool| {
            let mut a0 = airborne(3000.0, 200.0, 30.0);
            a0.flaps = flaps;
            let (a, _) = fly(false, a0, 0.5, 1, |_, _| {});
            a.stall_speed / 27.0
        };
        let (clean, flaps) = (stall(false), stall(true));
        println!("stall speed clean {clean:.0} kt, flaps {flaps:.0} kt");
        assert!(flaps < clean * 0.85, "flaps {flaps:.0} kt vs clean {clean:.0} kt");
        // Full pull at low speed: the angle of attack reached.
        let max_alpha = |flaps: bool| {
            let mut a0 = airborne(3000.0, 160.0, 100.0);
            a0.flaps = flaps;
            let mut m = 0.0f32;
            fly(false, a0, 4.0, 1, |a, c| {
                c.pitch = 1.0;
                m = m.max(bam(a.fpm).to_degrees());
            });
            m
        };
        let (clean, flaps) = (max_alpha(false), max_alpha(true));
        println!("max angle of attack clean {clean:.1}, flaps {flaps:.1}");
        assert!(flaps > clean + 2.0);
        // Trimmed level flight with the flaps out, fast for them: the 1 g angle of attack (the
        // nose over the flight path) stays positive.
        let mut a0 = airborne(3000.0, 280.0, 60.0);
        a0.flaps = true;
        let (a, _) = fly(false, a0, 0.5, 1, |_, _| {});
        let pitch = a.euler().1.to_degrees();
        println!("flaps out at 280 kt: pitch {pitch:.1}");
        assert!(pitch > 2.0, "nose at {pitch:.1} with the flaps out");
    }

    /// A damaged elevator out of trim: hands off, the nose runs away without the auto trim and
    /// stays with it (both models); the trim switch moves the trim.
    #[test]
    fn auto_trim_takes_out_damage() {
        for classic in [true, false] {
            let fly_damaged = |auto: bool| {
                let mut a0 = airborne(8000.0, 400.0, 70.0);
                a0.damage.pitch_trim = 0.3;
                a0.damage.roll_trim = -0.2;
                a0.auto_trim = auto;
                fly(classic, a0, 20.0, 1, |_, _| {}).0
            };
            let (free, trimmed) = (fly_damaged(false), fly_damaged(true));
            let (_, p0, r0) = free.euler();
            let (_, p1, r1) = trimmed.euler();
            println!(
                "classic {classic}: damaged, 20 s hands off: pitch {:.0} roll {:.0} alt {:.0}; auto trim pitch {:.1} roll {:.1} alt {:.0} trim {:?}",
                p0.to_degrees(),
                r0.to_degrees(),
                free.altitude,
                p1.to_degrees(),
                r1.to_degrees(),
                trimmed.altitude,
                trimmed.stick_trim
            );
            assert!(r1.to_degrees().abs() < 15.0, "classic {classic}: roll {}", r1.to_degrees());
            assert!(
                (trimmed.altitude - 8000.0).abs() < 500.0,
                "classic {classic}: altitude {}",
                trimmed.altitude
            );
            assert!(trimmed.stick_trim.y < -0.2 && trimmed.stick_trim.x > 0.1);
        }
        let mut a = airborne(8000.0, 400.0, 70.0);
        a.move_trim(Vec2::new(0.0, 5.0));
        assert_eq!(a.stick_trim.y, TRIM_MAX);
    }

    /// The Harrier with the fuel it starts with.
    fn harrier(mut a: Aircraft) -> Aircraft {
        a.fuel = FlightConstants::av8b().fuel;
        a
    }

    /// A pilot holding `alt` with the throttle (and the climb rate damped).
    fn hover_throttle(a: &Aircraft, alt: f32) -> f32 {
        (0.90 + (alt - a.altitude) * 0.004 - a.climb_rate * 0.03).clamp(0.0, 1.0)
    }

    /// AV-8B (modern): about 570 kt low down at full throttle, no afterburner, a 1 g stall
    /// about 120 kt clean and slower with the flaps; never the classic model.
    #[test]
    fn av8b_performance() {
        let k = FlightConstants::av8b;
        assert!(!k().afterburner());
        let run = |a: Aircraft, secs: f32| fly_with(k(), false, level(a), secs, |_, _| {}).0;
        let a = run(harrier(airborne(1000.0, 400.0, 100.0)), 240.0);
        println!("AV-8B: max speed at 1000 ft: {:.0} kt", a.knots());
        assert!((540.0..610.0).contains(&a.knots()), "sea level {}", a.knots());
        let a = run(harrier(airborne(25000.0, 400.0, 100.0)), 300.0);
        println!("AV-8B: max speed at 25000 ft: {:.0} kt", a.knots());
        let mut slow = harrier(airborne(1000.0, 180.0, 60.0));
        let clean = run(slow.clone(), 2.0);
        slow.flaps = true;
        let flaps = run(slow, 6.0);
        let (clean, flaps) = (clean.stall_speed / 27.0, flaps.stall_speed / 27.0);
        println!("AV-8B: stall {clean:.0} kt clean, {flaps:.0} kt with the flaps");
        assert!((105.0..135.0).contains(&clean), "clean {clean}");
        assert!(flaps < clean - 8.0, "flaps {flaps}");
    }

    /// The Harrier sits nose up on its short main gear; the other jets level.
    #[test]
    fn av8b_sits_nose_up() {
        let k = FlightConstants::av8b();
        let (a, _) = fly_with(k.clone(), false, Aircraft::new_on_runway(k.fuel), 2.0, |_, _| {});
        let pitch = a.euler().1.to_degrees();
        println!("AV-8B on its gear: pitch {pitch:.2}");
        assert!(a.on_ground && (pitch - 5.5).abs() < 0.3, "pitch {pitch}");
        assert_eq!((a.nozzle, a.nozzle_lever), (0.0, 0.0), "nozzles aft");
        let k = FlightConstants::f16();
        let (a, _) = fly_with(k.clone(), false, Aircraft::new_on_runway(k.fuel), 2.0, |_, _| {});
        // (On its struts, which are pressed in a little more or less.)
        assert!(a.euler().1.abs() < 0.015);
    }

    /// The nozzle lever's notches and stops, and the keys holding it at the hover stop for a
    /// moment.
    #[test]
    fn av8b_nozzle_lever() {
        let v = FlightConstants::av8b().aero.vtol.unwrap();
        let deg = |l: f32| (l * v.max_nozzle.to_degrees() * 10.0).round() / 10.0;
        let mut l = 0.0;
        let mut down = vec![];
        for _ in 0..11 {
            l = v.lever_step(l, true);
            down.push(deg(l));
        }
        assert_eq!(down, [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 84.0, 98.5, 98.5]);
        assert_eq!(deg(v.lever_step(1.0, false)), 84.0);
        assert_eq!(deg(v.lever_step(v.hover_lever(), false)), 80.0);
        assert_eq!(deg(v.lever_step(35.0 / 98.5, false)), 30.0);
        assert_eq!(v.lever_step(0.0, false), 0.0);
        // Held: the lever stops at the hover stop, then goes on to the braking stop.
        let k = FlightConstants::av8b();
        let mut at = vec![];
        let mut t = 0.0;
        fly_with(k.clone(), false, Aircraft::new_on_runway(k.fuel), 3.0, |a, c| {
            c.nozzle_rate = 1.0;
            t += 1.0 / 120.0;
            if (t * 4.0f32).fract() < 1.0 / 30.0 {
                at.push(deg(a.nozzle_lever));
            }
        });
        println!("held nozzle key, every 0.25 s: {at:?}");
        assert!(at.windows(2).all(|w| w[1] >= w[0]));
        assert!(at.iter().filter(|&&d| d == 84.0).count() >= 2, "{at:?}");
        assert_eq!(*at.last().unwrap(), 98.5);
    }

    /// From the runway at the hover stop and full throttle the Harrier rises straight up, and
    /// hovers at 100 ft with the throttle alone, nose and heading held; then it lets down slowly
    /// and lands where it is (outside a base: no runway needed).
    #[test]
    fn av8b_vertical_takeoff_and_hover() {
        let k = FlightConstants { landing: 1, ..FlightConstants::av8b() };
        let hover = k.aero.vtol.unwrap().hover_lever();
        let (a, dist) =
            fly_with(k.clone(), false, Aircraft::new_on_runway(k.fuel), 40.0, |a, c| {
                c.nozzle = Some(hover);
                c.throttle = Some(hover_throttle(a, 100.0));
            });
        let (heading, pitch, roll) = a.euler();
        println!(
            "AV-8B hover: {:.0} ft {:.1} kt drifted {dist:.0} ft, heading {:.1} pitch {:.1} roll {:.1}, \
             thrust {:.0}%",
            a.altitude,
            a.knots(),
            heading.to_degrees(),
            pitch.to_degrees(),
            roll.to_degrees(),
            a.thrust
        );
        assert!(a.ended.is_none() && !a.on_ground && a.has_flown);
        assert!((a.altitude - 100.0).abs() < 15.0, "altitude {}", a.altitude);
        assert!(a.knots() < 5.0 && dist < 150.0, "{} kt, drifted {dist}", a.knots());
        assert!(roll.abs() < 0.02 && (pitch.to_degrees() - 5.5).abs() < 2.0);
        assert!(a.stall_speed == 0.0, "no stall warning in the hover");
        // Down at about 6 ft/s, onto the ground outside any base.
        let mut target = 100.0f32;
        let (b, _) = fly_with(k, false, a, 30.0, |a, c| {
            target -= 6.0 / 120.0;
            c.nozzle = Some(hover);
            c.throttle = Some(hover_throttle(a, target.max(-20.0)));
        });
        println!("AV-8B landed: {:?} on ground {} {:.1} kt", b.ended, b.on_ground, b.knots());
        assert!(b.on_ground && b.ended.is_none(), "{:?}", b.ended);
    }

    /// A short takeoff: the nozzles to 50 degrees at 80 kt leave the ground in a much shorter
    /// roll than nozzles aft (no runway here: without the ground crashes).
    #[test]
    fn av8b_short_takeoff() {
        let k = FlightConstants { landing: 0, ..FlightConstants::av8b() };
        let roll_to_liftoff = |sto: bool| {
            let mut liftoff = None;
            let mut x = 0.0;
            fly_with(k.clone(), false, Aircraft::new_on_runway(k.fuel), 60.0, |a, c| {
                c.throttle = Some(1.0);
                x += a.knots() * 1.6878 / 120.0;
                let rotate = a.knots() > if sto { 80.0 } else { 115.0 };
                if sto && rotate {
                    c.nozzle = Some(50.0 / 98.5);
                }
                c.pitch = if rotate && a.euler().1 < 0.2 { 0.5 } else { 0.0 };
                if !a.on_ground && liftoff.is_none() {
                    liftoff = Some((x, a.knots()));
                }
            });
            liftoff
        };
        let (sto, conventional) = (roll_to_liftoff(true), roll_to_liftoff(false));
        println!("AV-8B lift-off: STO {sto:?}, nozzles aft {conventional:?} (ft, kt)");
        let (sto, conventional) = (sto.unwrap(), conventional.unwrap());
        assert!(sto.0 < conventional.0 * 0.7, "STO {sto:?} conventional {conventional:?}");
    }

    /// Jet-borne with the auto trim on and the stick released (the nozzles down, holding the
    /// height with the throttle), the trim stays where it was: the reaction controls hold the
    /// attitude, and a trim run to its stop meanwhile pitched the nose up once on the wing.
    #[test]
    fn av8b_jet_borne_flight_leaves_the_trim_alone() {
        let k = FlightConstants { landing: 0, ..FlightConstants::av8b() };
        let mut a = harrier(airborne(1500.0, 100.0, 90.0));
        a.auto_trim = true;
        a.nozzle_lever = 70.0 / 98.5;
        a.nozzle = 70f32.to_radians();
        let mut most = 0.0f32;
        fly_with(k, false, a, 60.0, |a, c| {
            c.throttle = Some(hover_throttle(a, 1500.0));
            c.nozzle = Some(70.0 / 98.5);
            most = most.max(a.stick_trim.y.abs());
        });
        println!("AV-8B jet-borne for 60 s: the trim moved at most {most:.3}");
        assert!(most < 0.05, "the trim ran to {most:.3}");
    }

    /// The transition from the hover: the nozzles going aft over 15 s at full throttle, the
    /// pilot holding the height with the stick, it accelerates onto the wing.
    #[test]
    fn av8b_transition() {
        let k = FlightConstants { landing: 1, ..FlightConstants::av8b() };
        let v = k.aero.vtol.unwrap();
        let mut a = harrier(airborne(300.0, 0.0, 92.0));
        (a.gear_down, a.auto_trim) = (true, true);
        a.nozzle_lever = v.hover_lever();
        a.nozzle = v.hover_stop;
        let mut t = 0.0f32;
        let mut lowest = f32::MAX;
        let (a, _) = fly_with(k, false, a, 60.0, |a, c| {
            t += 1.0 / 120.0;
            c.nozzle = Some(v.hover_lever() * (1.0 - t / 15.0).max(0.0));
            c.throttle = Some(if t < 2.0 { hover_throttle(a, 300.0) } else { 1.0 });
            c.pitch = ((300.0 - a.altitude) * 0.006 - a.climb_rate * 0.02).clamp(-0.6, 0.6);
            if t > 2.0 {
                lowest = lowest.min(a.altitude);
            }
        });
        println!(
            "AV-8B transition: {:.0} kt at {:.0} ft (lowest {lowest:.0})",
            a.knots(),
            a.altitude
        );
        assert!(a.ended.is_none() && a.knots() > 250.0, "{:?} {} kt", a.ended, a.knots());
        assert!(lowest > 150.0, "lowest {lowest}");
        assert!(a.stall_speed > 0.0, "wing-borne");
    }

    #[test]
    fn ground_crash_possible() {
        for classic in [true, false] {
            // Dive at the ground, gear up: crashes unless crash protection is on.
            let mut a0 = airborne(1500.0, 400.0, 70.0);
            a0.orientation = Aircraft::from_euler(0.0, -20f32.to_radians(), 0.0);
            let (a, _) = fly(classic, a0.clone(), 30.0, 1, |_, _| {});
            assert_eq!(a.ended, Some(FlightEnd::Crash), "classic {classic}");
            let (a, _) = fly(classic, a0, 30.0, 0, |_, _| {});
            assert_eq!(a.ended, None, "classic {classic} with crash protection");
            println!("classic {classic}: protected alt {:.0}", a.altitude);
        }
    }
}
