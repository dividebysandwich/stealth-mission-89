use serde::{Deserialize, Serialize};

/// Weapon index of the special equipment (supplies, cargo).
pub const SPECIAL_EQUIPMENT: i32 = 18;

/// World-object flags.
pub mod oflags {
    pub const AIRFIELD: i32 = 0x0001;
    pub const SWEPT: i32 = 0x0002;
    pub const PAINTED: i32 = 0x0004;
    pub const SHIP: i32 = 0x0008;
    pub const TRACKING: i32 = 0x0010;
    pub const DESTROYED: i32 = 0x0080;
    pub const NEUTRAL: i32 = 0x0100;
    pub const CARRIER: i32 = 0x0200;
    pub const FRIENDLY: i32 = 0x0400;
    pub const DISABLED: i32 = 0x0800;
    pub const RADAR_ID: i32 = 0x1000;
    /// A forward arming and refuelling point (`stealth_mission::world::F::FARP`): a base of
    /// helicopters only, not an airfield.
    pub const FARP: i32 = 0x2000;
    /// A campaign's SAM site without power and fuel (its power plant and fuel depot
    /// destroyed): it neither tracks nor fires.
    pub const OFFLINE: i32 = 0x4000;
}

/// Flight-unit flags.
pub mod fflags {
    pub const EXISTS: i32 = 0x0001;
    pub const AIRBORNE: i32 = 0x0002;
    pub const RTB: i32 = 0x0004;
    pub const CONTACT: i32 = 0x0008;
    pub const HIT: i32 = 0x0010;
    pub const DESTROYED: i32 = 0x0020;
    pub const ALERTED_PATROL: i32 = 0x0040;
    pub const SCRAMBLE: i32 = 0x0080;
    pub const ESCORT: i32 = 0x0100;
    pub const FINAL: i32 = 0x0200;
    pub const TAKEOFF: i32 = 0x0400;
    pub const VISUAL_ID: i32 = 0x0800;
    pub const ROLLOUT: i32 = 0x1000;
    pub const TERRAIN: i32 = 0x2000;
    pub const SAW_PLAYER: i32 = 0x4000;
}

/// Player flags.
pub mod pflags {
    pub const GEAR_UP: i32 = 0x0001;
    pub const FLAPS: i32 = 0x0002;
    pub const BAY_OPEN: i32 = 0x0004;
    pub const BRAKES: i32 = 0x0008;
    pub const ECM: i32 = 0x0010;
    pub const IRJ: i32 = 0x0020;
    /// The ground-mapping radar transmits (set from `PlayerState::radar` every frame).
    pub const RADAR: i32 = 0x0040;
    pub const DESIGNATE: i32 = 0x0100;
    pub const CAMERA_VIEW: i32 = 0x0200;
    pub const TRAINING: i32 = 0x1000;
    pub const SECONDARY_DONE: i32 = 0x2000;
    pub const PRIMARY_DONE: i32 = 0x4000;
}

/// Damage bits.
pub mod dmg {
    /// Missile warning: RAD/IR lights and klaxon off.
    pub const MW: u8 = 0x01;
    /// Engine: thrust capped at (25 - hits) * 4 %.
    pub const ENG: u8 = 0x02;
    /// Flight control: stick jitter.
    pub const FC: u8 = 0x04;
    /// Avionics: autopilot off, no INS waypoint cue.
    pub const AV: u8 = 0x08;
    /// Bay doors jammed open.
    pub const BD: u8 = 0x10;
    /// Fuel leak (classic: lights the FIRE lamp).
    pub const FIRE: u8 = 0x20;
    /// Jammers dead, decoys blocked.
    pub const JAM: u8 = 0x40;
    /// No effect.
    pub const UNUSED: u8 = 0x80;
}

/// World object in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GroundObject {
    pub name: i32,
    /// Map units (x east, y south).
    pub x: i32,
    pub y: i32,
    /// Radar / SAM type (0 = none; set to 0 when destroyed).
    pub unit_type: i32,
    pub flags: i32,
    /// Alert 0..255 for sites; for airfields the stationed aircraft type (same field).
    pub alert: i32,
    /// Sweep timer for sites; squadron count for airfields.
    pub timer: i32,
    /// Shape: low 7 bits model; bit 8 = placed / wreck state.
    pub shape: i32,
}

/// Flight unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FlightUnit {
    /// Waypoint / base object.
    pub wp: i32,
    /// Map position.
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    /// Map << 5 (y grows south).
    pub wx: i32,
    pub wy: i32,
    pub heading: i32,
    pub pitch: i32,
    pub bank: i32,
    pub spec: i32,
    pub flags: i32,
    pub speed: i32,
    /// Endurance timer (frames).
    pub timer: i32,
    /// Missile type.
    pub missile: i32,
    /// Unused, kept for completeness.
    pub reserved: i32,
    /// Radar track strength 0..255.
    pub heat: i32,
    /// AI mode of the last frame (1 intercept, 2 RTB, 3 patrol; 0 inactive). Not in the classic
    /// record.
    pub mode: i32,
    /// Its launch from a carrier's catapult (`catapult::AiLaunch`; 0 none). Not in the classic
    /// record.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub cat: i32,
}

/// Projectile. Slots 0..7 enemy, 8..13 player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Projectile {
    pub x: i32,
    pub y: i32,
    /// viewZ units.
    pub alt: i32,
    pub speed: i32,
    pub heading: i32,
    pub pitch: i32,
    pub roll: i32,
    /// Frames, 0 = free.
    pub ttl: i32,
    /// Missile table index.
    pub spec: i32,
    /// Player weapon index.
    pub weapon: i32,
    /// Target lock (object index; -1 none).
    pub target: i32,
    /// Launcher (site index > 2, -unit for aircraft, 1 SA-14) or bomb pitch floor.
    pub launcher: i32,
    pub tgt_x: i32,
    pub tgt_y: i32,
    /// Locked on its target this frame (not in the classic record).
    pub locked: bool,
    /// Ballistic bombs (not in the classic record): their exact flight.
    #[serde(default)]
    pub fall: Option<BombFall>,
    /// Missiles under realistic guidance (not in the classic record): their exact flight.
    #[serde(default)]
    pub flight: Option<MissileFlight>,
    /// An air-to-air missile fired at another pilot: his id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_pilot: Option<u8>,
    /// The player's station it left from (drawn leaving its pylon or bay).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub station: Option<u8>,
    /// Frames it still drops clear of the aircraft before its motor lights.
    #[serde(default, skip_serializing_if = "no_drop")]
    pub drop: u8,
    /// A CBU-105: the point it flies to (world units, x east, y south), fixed at release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aim: Option<(i32, i32)>,
    /// A CBU-105: the height above the ground it opens at (ft).
    #[serde(default, skip_serializing_if = "no_burst")]
    pub burst_ft: u16,
    /// Enemy missiles: the player's flare / chaff slots (bit k = `cms[k]`) it has rolled
    /// against, and those that fooled it.
    #[serde(default, skip_serializing_if = "no_drop")]
    pub cm_rolled: u8,
    #[serde(default, skip_serializing_if = "no_drop")]
    pub cm_fooled: u8,
    /// A SLAM-ER: its channel, program and terminal guidance (`crate::slam`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slam: Option<crate::slam::SlamGuide>,
    /// A JSOW or a MALD: its flight (`crate::standoff`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glide: Option<crate::standoff::Glide>,
    /// An enemy missile fired at one of its pilot's stand-off weapons: that weapon's slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intercept: Option<u8>,
    /// A Phoenix before its own seeker is on: guided to its target by the launcher's radar
    /// ([`Midcourse`]). None once it is active (or for any other missile).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midcourse: Option<Midcourse>,
    /// A submarine's sea-skimmer at a ship (`crate::naval`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sea: Option<crate::naval::SeaGuide>,
    /// A Sidearm fired low: its pop-up program ([`Popup`]).
    #[serde(default, skip_serializing_if = "Popup::is_off")]
    pub popup: Popup,
    /// An ALARM in its loiter mode (`crate::alarm`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loiter: Option<crate::alarm::Loiter>,
}

/// A Phoenix's midcourse guidance: the launcher's radar tracks its target and tells it where
/// the target is (`PlayerState::support`); once that track is lost it flies on to where the
/// target was last. Within [`PHOENIX_ACTIVE`] of that its own radar seeker comes on and it is
/// on its own (`crate::missiles`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Midcourse {
    /// Where the target was last seen by the launcher's radar (wu: east, south, and the
    /// altitude it is drawn at, as [`crate::guidance::Target`]).
    pub at: (i32, i32, i32),
}

/// The Sidearm's pop-up program: fired low at a radar it climbs away from the ground, then
/// pushes over and dives on the radar from above (`crate::guidance`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Popup {
    /// None, or the program is over: it homes as any other missile.
    #[default]
    Off,
    /// Climbing toward the radar.
    Climb,
    /// Pushing over onto it, until its seeker looks at it again.
    Dive,
}

impl Popup {
    pub fn is_off(&self) -> bool {
        *self == Popup::Off
    }
}

fn no_burst(b: &u16) -> bool {
    *b == 0
}

fn no_drop(d: &u8) -> bool {
    *d == 0
}

impl Projectile {
    /// Map position (x, y) and altitude (viewZ) with fractions: a ballistic bomb's exact point,
    /// else the record's (+ 0.5 for the middle of the map unit).
    pub fn map_pos(&self) -> (f64, f64, f64) {
        let fine = ROUND_FINE as f64;
        if let Some(f) = self.flight {
            // True altitude, like the aircraft are drawn.
            return (f.x as f64 / (32.0 * fine), f.y as f64 / (32.0 * fine), f.alt as f64 / fine);
        }
        match self.fall {
            Some(f) => {
                let alt = f.alt as f64 / fine;
                (f.x as f64 / (32.0 * fine), f.y as f64 / (32.0 * fine), crate::math::view_z_f(alt))
            }
            None => (self.x as f64 + 0.5, self.y as f64 + 0.5, self.alt as f64),
        }
    }
}

/// A missile's flight under realistic guidance ([`crate::guidance`]): position and velocity in
/// fine units ([`ROUND_FINE`] per world unit: x east, y south like the map, alt up, the true
/// altitude) and per second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MissileFlight {
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    pub vx: i32,
    pub vy: i32,
    pub vz: i32,
    /// Frames since launch, and frames the motor still trails smoke.
    pub t: i32,
    pub smoke: i32,
    /// Climb angle (BAM) of a lofted SAM, climbing before it steers for the target; 0 = none.
    pub loft: i32,
    /// The seeker has had its target in view, and has since lost it out of view (the missile
    /// flies on unguided).
    #[serde(default)]
    pub seen: bool,
    #[serde(default)]
    pub lost: bool,
    /// Burnt out and too slow to fly: it falls, unguided, to the ground.
    #[serde(default)]
    pub stalled: bool,
    /// Speed (fine units/s) it sinks below its launch path at while it drops clear, and the
    /// frame (of `t`) its motor lit after dropping clear.
    #[serde(default, skip_serializing_if = "no_sink")]
    pub sink: i32,
    #[serde(default, skip_serializing_if = "no_sink")]
    pub lit: i32,
}

fn no_sink(s: &i32) -> bool {
    *s == 0
}

/// A falling bomb's position (fine units, [`ROUND_FINE`] per world unit: x east, y south like
/// the map, and true altitude in feet) and velocity (fine units per second: east, south, up);
/// see [`crate::ballistics`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BombFall {
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    pub vx: i32,
    pub vy: i32,
    pub vz: i32,
}

/// What emits a radar signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmitterSource {
    /// Ground site (object index).
    Site(usize),
    /// Aircraft (flight unit index).
    Aircraft(usize),
    /// ZSU-23-4 Gun Dish radar (`Sim::units` index).
    Gun(usize),
}

/// A radar painting the player, for a radar warning receiver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emitter {
    pub source: EmitterSource,
    /// Map position (y south) and altitude (viewZ; 0 for sites).
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    /// Radar type (threat table index).
    pub radar_type: i32,
    /// Range (km, map >> 6) and bearing from the player (BAM, north = 0).
    pub range: i32,
    pub bearing: i32,
    /// Its missile's lock range (km).
    pub lock_range: i32,
    /// Detected the player (site: PAINTED; aircraft: radar contact).
    pub painted: bool,
    /// Tracking the player (site: TRACKING or alert past 0xC0; aircraft: radar track past 0xC0).
    pub tracking: bool,
    /// One of its missiles is in the air.
    pub launch: bool,
    /// Higher = more dangerous.
    pub priority: i32,
    /// Strength of its signal at the player (the radar sweep's score; 0 while it is off the
    /// air or the player is outside its cone).
    pub signal: i32,
}

/// Fine units of a gun round's position and velocity per world unit (1/256 wu).
pub const ROUND_FINE: i32 = 256;
fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// `Commands::select`'s station for the cannon.
pub const SELECT_GUN: u8 = u8::MAX;

/// Gun round, in fine units ([`ROUND_FINE`] per world unit, x east and y south like the map,
/// velocities per frame); x == 0 is a free slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Bullet {
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    pub vx: i32,
    pub vy: i32,
    pub vz: i32,
}

impl Bullet {
    /// The round `k` times so far (world units: east, north, up) from where it is.
    pub(crate) fn moved(self, (east, north, up): (i32, i32, i32), k: i32) -> Self {
        let f = k * ROUND_FINE;
        Self { x: self.x + east * f, y: self.y - north * f, alt: self.alt + up * f, ..self }
    }

    /// Map position (x, y) and altitude.
    pub fn map_pos(&self) -> (f64, f64, f64) {
        let f = ROUND_FINE as f64;
        (self.x as f64 / (32.0 * f), self.y as f64 / (32.0 * f), self.alt as f64 / f)
    }

    /// Map units (x, y).
    pub(crate) fn map_xy(&self) -> (i32, i32) {
        (self.x.div_euclid(32 * ROUND_FINE), self.y.div_euclid(32 * ROUND_FINE))
    }

    /// The ground under the round (fine altitude units, the rolling hills').
    pub(crate) fn ground(&self, hills: &crate::hills::Hills) -> i32 {
        let (x, y) = self.map_xy();
        hills.ground_alt(x, y) * ROUND_FINE
    }

    /// A round in flight below the ground: where its path over the last frame crossed it
    /// (fine units x, y).
    pub(crate) fn ground_crossing(&self, hills: &crate::hills::Hills) -> Option<(i32, i32)> {
        if self.x == 0 {
            return None;
        }
        let below = self.alt - self.ground(hills);
        if below >= 0 {
            return None;
        }
        let above = (below - self.vz) as f64;
        let k =
            if above > 0.0 { (above / (above - below as f64)).clamp(0.0, 1.0) - 1.0 } else { 0.0 };
        let at = |p: i32, v: i32| p + (v as f64 * k).round() as i32;
        Some((at(self.x, self.vx), at(self.y, self.vy)))
    }
}

/// The player's cannon (classic rounds flew straight along the nose at a fixed speed):
/// muzzle speed (m/s, added to the aircraft's speed along the nose), gravity (m/s^2) and
/// metres per world unit.
pub const GUN_MUZZLE_SPEED: f64 = 1050.0;
pub const GUN_GRAVITY: f64 = 9.81;
pub const WU_METRES: f64 = 512_000.0 / 1_048_576.0;
/// Hit radius of a player round per opponent quality (m): a round stands for a burst.
pub const GUN_HIT_RADIUS: [f64; 4] = [150.0, 100.0, 75.0, 60.0];

/// Countermeasure cartridge. Slot 0 = decoy, 1..3 flares / chaff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Countermeasure {
    pub x: i32,
    pub y: i32,
    /// 1 flare, 2 chaff, 3 decoy.
    pub kind: i32,
    pub ttl: i32,
}

/// Smoke puff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Smoke {
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    pub age: i32,
}

/// Falling wreck: position and fall speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Wreck {
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    pub vel: i32,
}

/// Impact flash: position and timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Flash {
    pub x: i32,
    pub y: i32,
    pub alt: i32,
    pub timer: i32,
}

/// Destroyed / replaced tile object (an entry of the tile damage list).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileDamage {
    pub level: u8,
    pub index: u16,
    pub col: i32,
    pub row: i32,
    /// New shape: either the tile's own shape (draw its wreck state, `| 0x100`) or a rubble shape.
    pub shape: i32,
}

/// Objective slot `targets[k]` (0 primary, 1 secondary).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TargetSlot {
    pub mission_type: i32,
    pub object: i32,
    pub base: i32,
    pub code: i32,
}

/// HUD mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HudMode {
    #[default]
    Nav = 0,
    Air = 1,
    Gnd = 2,
}

/// One-shot commands of this frame (keys).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commands {
    /// Enter / joystick button 1 (fire the selected weapon, camera shutter). Holding repeats every 4 frames.
    pub fire: bool,
    /// The back seat's camera button (the F-14 RIO's, the A-6 B/N's): a frame from the camera
    /// aboard, whatever weapon is selected.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub photo: bool,
    /// Backspace / button 0 held: cannon.
    pub gun: bool,
    /// The fire button held: fires the cannon when it is selected.
    #[serde(default)]
    pub trigger: bool,
    /// Key 1.
    pub flare: bool,
    /// Key 2.
    pub chaff: bool,
    /// Key 5.
    pub decoy: bool,
    /// Key 3.
    pub toggle_irj: bool,
    /// Key 4.
    pub toggle_ecm: bool,
    /// Key 8.
    pub toggle_bay: bool,
    /// Space: next bay.
    pub next_bay: bool,
    /// 'n': designate the point under the nose.
    pub designate: bool,
    /// 'b': next target.
    pub next_target: bool,
    /// Lock the nearest enemy ahead: turns the tracking camera ahead, and
    /// once the HUD is in the selected weapon's mode (AIR for air-to-air missiles, else GND)
    /// picks the nearest hostile flight or ground object in sight.
    #[serde(default)]
    pub nearest_target: bool,
    /// Drop both locks and hold off the automatic acquisition until the next target or camera
    /// key.
    #[serde(default)]
    pub clear_target: bool,
    /// Camera keys `/` `,` `.` `m`: 0 / 0x4000 / 0x8000 / 0xC000.
    pub camera_dir: Option<u16>,
    /// Select the weapon on this station (`bays` index; `SELECT_GUN`: the cannon): a touch on
    /// the F-35C's stores page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub select: Option<u8>,
    /// Jettison the stores on these stations (bit k: `bays` index k): the SMS page's S-J, the
    /// jettison keys. They fall away unarmed.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub jettison: u32,
    /// Interrogate the aircraft ahead (the IFF key): a campaign's air picture learns the
    /// hostile ones ([`crate::air_picture`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub iff: bool,
    /// Shift-F10.
    pub eject: bool,
    /// Alt-T: toggle invulnerability (marks the mission as training).
    pub toggle_training: bool,
    /// Alt-R (training only): resupply.
    pub resupply: bool,
    /// Lock this world object (a display's cursor lock): kept until
    /// another target key.
    #[serde(default)]
    pub lock_object: Option<u16>,
    /// Lock this flight unit (airborne).
    #[serde(default)]
    pub lock_unit: Option<u16>,
    /// Lock this other pilot's aircraft (airborne; an air-to-air missile goes for him).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_pilot: Option<u8>,
    /// Lock what is at this map point (the targeting pod's point track):
    /// the object there, or the plain ground as object 0.
    #[serde(default)]
    pub designate_at: Option<(i32, i32)>,
    /// `designate_at` is the point meant (a radar picture's cursor, the pod's cross): only an
    /// object right on it (`DESIGNATE_EXACT_RADIUS`) is locked in its place.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub designate_exact: bool,
    /// `designate_at` or `designate_unit` is the ground map radar's: it sees through the
    /// weather (the pod's designation needs a clear line of sight).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub designate_radar: bool,
    /// Lock this ground unit (the targeting pod's track on a vehicle): the ground point
    /// follows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub designate_unit: Option<u16>,
}

/// What the flight model / game reports about the player this frame.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerState {
    /// World units, x east.
    pub x: i32,
    /// World units, y north.
    pub y: i32,
    /// True altitude in feet. viewZ is computed inside.
    pub altitude: u16,
    /// Height above the ground under the aircraft (world units, "feet"): a helicopter's
    /// hover over a resupply drop.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub height: u16,
    /// BAM.
    pub heading: u16,
    pub pitch: i16,
    pub roll: i16,
    /// knots * 27.
    pub velocity: u16,
    pub gear_up: bool,
    pub flaps: bool,
    pub brakes: bool,
    pub on_ground: bool,
    pub autopilot: bool,
    /// Climb rate in altitude units per second, for the touchdown test.
    pub climb_rate: i32,
    /// Fuel (sim units).
    pub fuel: i32,
    /// The renderer found the eye inside an object, or the aircraft in the scenery.
    pub collided: bool,
    pub hud_mode: HudMode,
    /// Right MFD shows the tracking camera.
    pub camera_mfd: bool,
    /// External view.
    pub external_view: bool,
    /// Cockpit / HUD drawn.
    pub hud_visible: bool,
    /// Bombing in CCRP (else CCIP): with a ground target locked, holding
    /// the fire button releases the bomb when the target passes the release point.
    #[serde(default)]
    pub ccrp: bool,
    /// The targeting pod's line of sight, followed by an attack helicopter's turret cannon and
    /// Hellfires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pod: Option<PodAim>,
    /// Explicit laser illumination for guided bombs (modern F-117 DLIR). None retains
    /// implicit illumination of the ground lock for other aircraft and older inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lgb_laser: Option<LaserDesignation>,
    /// F-117 SIGINT collection uses this DLIR track independently of the laser. None keeps
    /// the legacy photo camera for other avionics/aircraft and older recordings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sigint: Option<crate::sigint::Track>,
    /// Where the pilot looks from the cockpit with a helmet-mounted display (the helmet sight;
    /// its ground point unused): an attack helicopter's turret follows it with the cannon
    /// slaved to the helmet, and the Sidewinder seeker in the air-to-air mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helmet: Option<PodAim>,
    /// Free-fall and retarded bombs released per press (the SMS page's ripple; 0 and 1: one).
    /// In CCRP the stick is centred on the target.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub ripple: u8,
    /// Ground distance between a ripple's bombs (ft).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ripple_ft: u16,
    /// The CBU-105's burst altitude (ft above the ground; 0: [`SFW_DEFAULT_BURST_FT`]).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub burst_ft: u16,
    /// A V/STOL type's nozzle angle down from aft (degrees), drawn on its model for the others.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub nozzle: u8,
    /// A swing wing's sweep (0 fully forward .. 255 fully back), drawn on its model for the
    /// others (the F-14's: its pilot may sweep it back by hand).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub sweep: u8,
    /// On a carrier's catapult: the catapult and the launch's phase (`catapult::report`; 0
    /// none). The start state names the catapult it starts on.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub catapult: u8,
    /// Realistic avionics: the stores are used in their HUD mode only (air-to-air missiles
    /// in AIR, the other weapons in GND, the cannon in either; the camera and the tanks in
    /// every mode). Space steps through those of the mode, a mode change picks one of its own
    /// and the trigger does nothing with a store of another mode. The HUD locks no target by
    /// itself either: only on request ('B', the nearest-target key, the displays, the pod).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mode_weapons: bool,
    /// The air-to-ground radar transmits: an emitter shows the aircraft to the enemy radars.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub radar: bool,
    /// The engines as the flight model runs them, for the crew's sound (percent): a fixed
    /// wing's thrust and afterburner, a helicopter's rotor speed, torque and translational
    /// lift.
    #[serde(default, skip_serializing_if = "is_zero_engine")]
    pub engine: [u8; 3],
    /// The stick as the flight model applies it (pitch, roll; -100..100), for the crew's
    /// cockpit (the F-15E's back seat's stick follows it).
    #[serde(default, skip_serializing_if = "is_zero_stick")]
    pub stick: [i8; 2],
    /// The SLAM-ER page (`crate::slam`): the channel selected, each channel's program and the
    /// slew steering the selected missile once its seeker is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slam: Option<crate::slam::SlamInput>,
    /// The JAM page (`crate::jamming`): the EA-18G's transmitters and its pods' targets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jam: Option<crate::jamming::JamInput>,
    /// The flight model is stalled (the stall horn), for the crew.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
    /// The air-to-air radar's tracks that guide its semi-active and data-linked missiles (the
    /// F-14's AWG-9: its track-while-scan tracks and its single target track): flight indices,
    /// and other pilots' ids. The air lock always counts as one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub support: Vec<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub support_pilots: Vec<u8>,
    /// The target the next air-to-air missile goes for where it is not the air lock (the F-14's
    /// next track to shoot at in track-while-scan): a flight index, or another pilot's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_unit: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_pilot: Option<u8>,
    /// A Phoenix fired now goes active off the rail (the F-14 RIO's PH ACT switch).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ph_active: bool,
    /// When this report is from, and where exactly the aircraft was (coop: how the others draw
    /// it).
    #[serde(default, skip_serializing_if = "ReportMark::is_none")]
    pub mark: ReportMark,
    pub cmd: Commands,
}

/// What a report says for the drawing of its aircraft by the other players, beyond the
/// simulation's whole units and frames.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportMark {
    /// The number of the frame of his game it is from (they come in order, one per
    /// simulation frame of his clock); 0 without.
    pub frame: u32,
    /// The rest of x, y and the altitude (256ths of a world unit).
    pub rest: [i16; 3],
    /// How old it is when the server's simulation takes it in (sixteenths of a frame).
    pub age: u8,
}

impl ReportMark {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// The rest of an exact position (world units) that a report rounds to `whole`.
    pub fn rest_of(exact: [f64; 3], whole: [i32; 3]) -> [i16; 3] {
        std::array::from_fn(|k| ((exact[k] - whole[k] as f64) * 256.0).round() as i16)
    }
}

fn is_zero_engine(v: &[u8; 3]) -> bool {
    *v == [0; 3]
}

fn is_zero_stick(v: &[i8; 2]) -> bool {
    *v == [0; 2]
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

fn is_zero(v: &u16) -> bool {
    *v == 0
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// Where the targeting pod looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PodAim {
    /// Direction in BAM: heading clockwise from north, pitch up.
    pub heading: u16,
    pub pitch: i16,
    /// The ground point it rests on (map units), within the pod's range.
    pub ground: Option<(i32, i32)>,
}

pub use crate::f117::LaserDesignation;

/// An attack helicopter's turret: how far it turns from the nose and how far its gun lowers
/// and raises (BAM; the AH-1Z's: 110 degrees each side, 50 down, 20 up).
pub const TURRET_AZIMUTH: i32 = 20025;
pub const TURRET_DEPRESSION: i32 = 9102;
pub const TURRET_ELEVATION: i32 = 3641;

/// The HMMWV's gunner's turret (its M2 on the ring mount): all the way round, the gun 10
/// degrees down and 50 up (BAM).
pub const HUMVEE_TURRET_DEPRESSION: i32 = 1820;
pub const HUMVEE_TURRET_ELEVATION: i32 = 9102;

/// A turret's limits (BAM): how far it turns either side of the nose, how far its gun lowers
/// and raises; the HMMWV's (`humvee`) or an attack helicopter's.
pub fn turret_limits(humvee: bool) -> (i32, i32, i32) {
    if humvee {
        (32768, HUMVEE_TURRET_DEPRESSION, HUMVEE_TURRET_ELEVATION)
    } else {
        (TURRET_AZIMUTH, TURRET_DEPRESSION, TURRET_ELEVATION)
    }
}
/// The Hellfire's missile table entry.
pub const HELLFIRE_SPEC: i32 = 47;
/// The CBU-105 sensor fuzed weapon's missile table entry (its dispenser) and weapon type.
pub const CBU105_SPEC: i32 = 49;
pub const CBU105_WEAPON: i32 = 23;
/// The CBU-105's burst altitude unless the SMS page sets another (ft above the ground).
pub const SFW_DEFAULT_BURST_FT: u16 = 1500;
/// The HARM's weapon type.
pub const HARM_WEAPON: i32 = 2;
/// The 1,000 lb Mk 83's and the 2,000 lb Mk 84's weapon types (they fall like the Mk 82).
pub const MK83_WEAPON: i32 = 33;
pub const MK84_WEAPON: i32 = 34;
/// The AGM-45 Shrike's missile table entry and weapon type.
pub const SHRIKE_SPEC: i32 = 58;
pub const SHRIKE_WEAPON: i32 = 35;
/// The AGM-122 Sidearm's missile table entry and weapon type: an anti-radiation missile that
/// pops up when fired low ([`Projectile::popup`]).
pub const SIDEARM_SPEC: i32 = 60;
pub const SIDEARM_WEAPON: i32 = 37;
/// The SLAM-ER's missile table entry and weapon type (`crate::slam`).
pub const SLAMER_SPEC: i32 = 52;
pub const SLAMER_WEAPON: i32 = 25;
/// The JSOW's and the MALD's missile table entries and weapon types (`crate::standoff`).
pub const JSOW_SPEC: i32 = 53;
pub const JSOW_WEAPON: i32 = 26;
pub const MALD_SPEC: i32 = 54;
pub const MALD_WEAPON: i32 = 27;
/// The AIM-54C Phoenix's missile table entry and weapon type: guided by the launcher's radar
/// to its target ([`Midcourse`]), then by its own radar seeker within [`PHOENIX_ACTIVE`].
pub const PHOENIX_SPEC: i32 = 61;
pub const PHOENIX_WEAPON: i32 = 38;
/// How far from its target (map units, 10 nmi) the Phoenix's own seeker comes on, and how far
/// that seeker sees an aircraft (map units, the same).
pub const PHOENIX_ACTIVE: i32 = 1186;
/// The AIM-7M Sparrow's missile table entry and weapon type: semi-active, it homes on its
/// target only while the launcher's radar holds it in a single target track (the air lock).
pub const SPARROW_SPEC: i32 = 62;
pub const SPARROW_WEAPON: i32 = 39;
/// The AIM-174B's missile table entry and weapon type: the F/A-18E's very long range
/// air-to-air missile (the ships' SM-6 without its booster), fire and forget like the AIM-120.
pub const AIM174_SPEC: i32 = 72;
pub const AIM174_WEAPON: i32 = 40;
/// The ALARM's missile table entry and weapon type: the Tornado's anti-radiation missile, flown
/// at a locked radar as the HARM, else in its loiter mode (`crate::alarm`).
pub const ALARM_SPEC: i32 = 74;
pub const ALARM_WEAPON: i32 = 41;
/// The Rafale's MICA IR and MICA EM: missile table entries and weapon types. The IR one is a
/// heat seeker as the Sidewinder ([`ir_aam`]), the EM one fire and forget as the AMRAAM.
pub const MICA_IR_SPEC: i32 = 75;
pub const MICA_EM_SPEC: i32 = 76;
pub const MICA_IR_WEAPON: i32 = 42;
pub const MICA_EM_WEAPON: i32 = 43;
/// The Rafale's AASM Hammer: missile table entry and weapon type; a guided bomb with a rocket
/// motor, flown as the JSOW glides (`crate::standoff`).
pub const HAMMER_SPEC: i32 = 77;
pub const HAMMER_WEAPON: i32 = 44;
/// The Typhoon's Meteor and ASRAAM: missile table entries and weapon types. The Meteor is fire
/// and forget as the AMRAAM, its ramjet reaching twice as far; the ASRAAM a heat seeker as the
/// Sidewinder ([`ir_aam`]), with a bigger motor.
pub const METEOR_SPEC: i32 = 78;
pub const ASRAAM_SPEC: i32 = 79;
pub const METEOR_WEAPON: i32 = 45;
pub const ASRAAM_WEAPON: i32 = 46;
/// The AIM-9's and the air-launched Stinger's missile table entries.
pub const AIM9_SPEC: i32 = 23;
pub const STINGER_SPEC: i32 = 48;
/// Rounds in a machine gun pod (the OH-58D's M3P with its M296 .50 cal gun).
pub const GUN_POD_ROUNDS: i32 = 500;

/// An infrared air-to-air missile the player fires (the AIM-9, the Stinger, the MICA IR or the
/// ASRAAM): its seeker growls, follows the helmet sight and needs to see the target.
pub fn ir_aam(spec: i32) -> bool {
    matches!(spec, AIM9_SPEC | STINGER_SPEC | MICA_IR_SPEC | ASRAAM_SPEC)
}
/// An object this close to the Hellfire's laser spot (map units) is what it homes on.
pub const HELLFIRE_SPOT_RADIUS: i32 = 6;
/// An object this close to a point designated with the targeting pod (map units) is locked;
/// farther, the point itself.
pub const DESIGNATE_RADIUS: i32 = 8;
/// The same for a point designated exactly (`PlayerCommands::designate_exact`): a SAR patch
/// is only a few hundred metres across.
pub const DESIGNATE_EXACT_RADIUS: i32 = 1;
/// The emitting radar this close to a point or object locked with the targeting pod (map
/// units, about a kilometre) is the one the Shrike goes for.
pub const SHRIKE_SPOT_RADIUS: i32 = 64;
/// How far off its heading an anti-radiation missile fired with no radar to home on hears one
/// (BAM, 22.5 degrees: the view the seekers keep their targets in).
pub const ARM_SEEKER_VIEW: i32 = 0x1000;
/// How far off its heading the Hellfire's seeker sees the spot (BAM, 45 degrees).
pub const HELLFIRE_SEEKER: i32 = 0x2000;

/// A pilot's aircraft as the simulation sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Airframe {
    /// The real F-117A: no cannon.
    pub lockheed: bool,
    /// Weapons outside (no bay).
    pub external_stores: bool,
    /// A helicopter (`SimOptions::helicopter`).
    pub helicopter: bool,
    /// An attack helicopter (`SimOptions::gunship`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gunship: bool,
    /// A ground vehicle, the HMMWV (`SimOptions::humvee`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub humvee: bool,
    /// The Tornado IDS (weapons outside): only its look differs from the F-16's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tornado: bool,
    /// The A-10 (weapons outside): only its look differs from the F-16's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub a10: bool,
    /// The RAH-66 (a gunship with its missiles in bays): doors that open as it fires, and a
    /// radar signature that fades with its speed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub comanche: bool,
    /// The AV-8B (weapons outside): its nozzles turn, and slow it lands anywhere flat as a
    /// helicopter does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub harrier: bool,
    /// The OH-58D (a helicopter with its weapons on pylons, no turret): only its look differs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kiowa: bool,
    /// The CH-47 (a cargo helicopter, no weapons): only its look differs from the UH-60's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chinook: bool,
    /// The F-22A (weapons in bays, as the F-117A): its radar return is lower still.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub raptor: bool,
    /// The C-5 Galaxy (a cargo jet, no weapons, no cannon, no ejection seats): a big radar
    /// return.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub galaxy: bool,
    /// The AC-130 gunship (no cannon of its own, no ejection seats): its 40 mm and 105 mm guns
    /// fire from its left side at where the targeting pod looks ([`crate::gunship`]), a big
    /// radar return.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spectre: bool,
    /// The AH-64 Apache (an attack helicopter with a turret gun, as `gunship`): only its look
    /// differs from the AH-1Z's; it has a gunner's seat ([`crate::crew`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub apache: bool,
    /// The MH-60R Seahawk (a helicopter): anti-submarine warfare ([`crate::asw`]), a sensor
    /// operator's console ([`crate::crew`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub seahawk: bool,
    /// The F/A-18E Super Hornet (external stores, as the F-16).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hornet: bool,
    /// The EA-18G Growler (with `hornet`): its ALQ-99 pods jam the enemy's radars
    /// ([`crate::jamming`]), an electronic warfare officer's seat behind the pilot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub growler: bool,
    /// The A-6 Intruder (external stores, as the F-16): no cannon.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub intruder: bool,
    /// The F-14B Tomcat (external stores, as the F-16): its wings swing back with its speed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tomcat: bool,
    /// The F-111F Aardvark, set together with `tornado` (whose low-level flying, heavy stores
    /// and second seat it shares): only its look differs from the Tornado's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aardvark: bool,
    /// The F-4E Phantom II (external stores, as the F-16): a cannon, a weapon systems
    /// officer's seat behind the pilot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub phantom: bool,
    /// The F-15E Strike Eagle (external stores, as the F-16): a cannon, a weapon systems
    /// officer's seat, low-level flying behind its terrain following radar as the Tornado's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strike_eagle: bool,
    /// The F-35C Lightning II: internal bays and a small radar return as the F-22A's (wing
    /// pylons give both up: then `external_stores` too).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lightning: bool,
    /// The Rafale (external stores, as the F-16): a cannon, the Tornado's low-level flying
    /// behind its terrain following.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rafale: bool,
    /// The Eurofighter Typhoon (external stores, as the F-16): a cannon.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub typhoon: bool,
}

/// Landing option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LandingMode {
    NoCrashes = 0,
    #[default]
    Easy = 1,
    Realistic = 2,
}

/// Options that are not part of the mission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimOptions {
    pub landing: LandingMode,
    /// Implement the intended rule where classic behaviour is evidently broken: the unreachable
    /// supply-drop test, and an air-to-air missile that keeps hitting the wreck it just downed.
    pub fix_classic_bugs: bool,
    /// RNG seed override; default is the mission generator's final RNG state.
    pub seed: Option<u32>,
    /// Damage done in earlier missions of a campaign.
    #[serde(default)]
    pub prior_damage: Option<WorldDamage>,
    /// The aircraft carries its weapons outside (no bay): the "doors" are always open, with
    /// their radar signature.
    #[serde(default)]
    pub external_stores: bool,
    /// The aircraft is a helicopter: it lands anywhere flat (its base's landing area is the
    /// whole airfield), has no cannon and judges its own touchdowns.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub helicopter: bool,
    /// The helicopter is a gunship (the AH-1Z): it has its turret cannon, aimed with the
    /// targeting pod, flies no insertions and carries no troops.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gunship: bool,
    /// The "aircraft" is a ground vehicle, the HMMWV (with `helicopter` and `gunship`: it stops
    /// anywhere, its M2 in a turret): it never leaves the ground, the enemy's guns and armour
    /// fire at it there, and it picks up and drops off troops on its insertions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub humvee: bool,
    /// The aircraft is the Tornado IDS: seen as one by the other pilots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tornado: bool,
    /// The aircraft is the A-10: seen as one by the other pilots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub a10: bool,
    /// The aircraft is the RAH-66 (with `helicopter` and `gunship`): its bay doors open as it
    /// fires, its radar signature fades with its speed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub comanche: bool,
    /// The aircraft is the AV-8B: seen as one by the other pilots, its nozzles turning; slow
    /// (`VTOL_LANDING_KNOTS`) its base's landing area is the whole airfield.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub harrier: bool,
    /// The aircraft is the OH-58D (with `helicopter` and `external_stores`): seen as one by the
    /// other pilots; its gun is the machine gun pods on its pylons.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kiowa: bool,
    /// The aircraft is the CH-47 (with `helicopter`): seen as one by the other pilots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chinook: bool,
    /// The aircraft is the F-22A (weapons in bays): seen as one by the other pilots, its radar
    /// return lower than the F-117A's ([`crate::radar::F22_RCS`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub raptor: bool,
    /// The aircraft is the C-5 Galaxy (a cargo jet): seen as one by the other pilots, no cannon,
    /// a big radar return ([`crate::radar::GALAXY_RCS`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub galaxy: bool,
    /// The aircraft is the AC-130 gunship: seen as one by the other pilots, its side guns aimed
    /// with the targeting pod ([`crate::gunship`]), a big radar return.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spectre: bool,
    /// The aircraft is the AH-64 Apache: seen as one by the other pilots, a gunner's seat.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub apache: bool,
    /// The aircraft is the MH-60R Seahawk.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub seahawk: bool,
    /// The aircraft is the F/A-18E Super Hornet: seen as one by the other pilots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hornet: bool,
    /// The aircraft is the EA-18G Growler (with `hornet`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub growler: bool,
    /// The aircraft is the A-6 Intruder: seen as one by the other pilots, no cannon.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub intruder: bool,
    /// The aircraft is the F-14B Tomcat: seen as one by the other pilots, its wings swept as
    /// it sweeps them ([`PlayerState::sweep`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tomcat: bool,
    /// The aircraft is the F-111F Aardvark (with `tornado`): seen as one by the other pilots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aardvark: bool,
    /// The aircraft is the F-4E Phantom II: seen as one by the other pilots, a second seat.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub phantom: bool,
    /// The aircraft is the F-15E Strike Eagle: seen as one by the other pilots, a second seat,
    /// the Tornado's low-level flying.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strike_eagle: bool,
    /// The aircraft is the F-35C Lightning II: seen as one by the other pilots, the F-22A's
    /// small radar return while its stores are inside.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lightning: bool,
    /// The aircraft is the Rafale: seen as one by the other pilots, the Tornado's low-level
    /// flying.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rafale: bool,
    /// The aircraft is the Typhoon: seen as one by the other pilots.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub typhoon: bool,
    /// The player starts on an apron spot of his base and taxies out (else lined up on the
    /// runway), his wingmen beside him ([`crate::apron`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub apron_start: bool,
    /// Realistic weapon damage: a missile hit can destroy the aircraft
    /// outright, damages more systems, starts fires more often (a fire burns out or the aircraft
    /// explodes) and damaged control surfaces put the aircraft out of trim.
    #[serde(default)]
    pub realistic_damage: bool,
    /// Realistic missile guidance: proportional navigation, motors that
    /// burn out (the missile glides on), lofted SAM and AIM-120 shots, the Hellfire flying
    /// straight for 1 s.
    #[serde(default)]
    pub realistic_guidance: bool,
    /// Realistic AI flight ([`crate::ai_flight`]): the AI's jets fly a flight model like the
    /// player's (thrust, drag, g limits, energy) and defend against the missiles they notice,
    /// cranking off distant shots, diving away from close ones with flares or chaff.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub realistic_ai_flight: bool,
    /// Low-level air defences: ZSU-23-4 and S-60 guns around airfields
    /// and targets, MANPADS in the towns ([`crate::aaa`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub air_defence: bool,
    /// Realtime dynamic campaign ([`crate::campaign`]): the simulation
    /// runs for the whole session, the player comes and goes between sorties, places change
    /// hands and the AI fights the AI.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub campaign: bool,
    /// Friendly fire (multiplayer): the pilots' missiles and gunfire
    /// damage each other (without it they burst on the other aircraft harmlessly).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub friendly_fire: bool,
    /// The classic flat ground: no rolling hills or highlands ([`crate::hills`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub classic_terrain: bool,
}

impl Default for SimOptions {
    fn default() -> Self {
        Self {
            landing: LandingMode::Easy,
            fix_classic_bugs: true,
            seed: None,
            prior_damage: None,
            external_stores: false,
            helicopter: false,
            gunship: false,
            humvee: false,
            tornado: false,
            a10: false,
            comanche: false,
            harrier: false,
            kiowa: false,
            chinook: false,
            raptor: false,
            galaxy: false,
            spectre: false,
            apache: false,
            seahawk: false,
            hornet: false,
            growler: false,
            intruder: false,
            tomcat: false,
            aardvark: false,
            phantom: false,
            strike_eagle: false,
            lightning: false,
            rafale: false,
            typhoon: false,
            apron_start: false,
            realistic_damage: false,
            realistic_guidance: false,
            realistic_ai_flight: false,
            air_defence: false,
            campaign: false,
            friendly_fire: false,
            classic_terrain: false,
        }
    }
}

/// What the player destroyed on the ground, carried from mission to mission in a campaign.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WorldDamage {
    /// Changed tile objects.
    pub tiles: Vec<TileDamage>,
    /// Destroyed world objects (sites, bases, landmarks; never the scratch slots 0..2).
    pub objects: Vec<u16>,
    /// Map positions of everything destroyed (also tile objects), to keep new targets off them.
    pub positions: Vec<(i32, i32)>,
}

impl WorldDamage {
    /// Adds a later mission's damage.
    pub fn merge(&mut self, later: &WorldDamage) {
        for t in &later.tiles {
            match self
                .tiles
                .iter_mut()
                .find(|d| (d.level, d.index, d.col, d.row) == (t.level, t.index, t.col, t.row))
            {
                Some(d) => d.shape = t.shape,
                None => self.tiles.push(*t),
            }
        }
        for &o in &later.objects {
            if !self.objects.contains(&o) {
                self.objects.push(o);
            }
        }
        for &p in &later.positions {
            if !self.positions.contains(&p) {
                self.positions.push(p);
            }
        }
    }

    /// Something was destroyed within `r` map units of (x, y).
    pub fn near(&self, x: i32, y: i32, r: i32) -> bool {
        self.positions.iter().any(|&(px, py)| (px - x).abs() < r && (py - y).abs() < r)
    }
}

/// [`MissionEnd::outcome`] of a campaign sortie whose pilot left his aircraft to the AI in the
/// air.
pub const OUTCOME_HANDED_OVER: u8 = 9;

/// Mission end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionEnd {
    /// 0 safe stop / chute landed / rescued, 1 crash, 2 collision, 5 bad landing, 6 ejection
    /// failed, 7 quit, 8 captured after ejecting.
    pub outcome: u8,
    /// Landing type: 1 default, 2 ejected, 3 landed, 4 ejected and rescued.
    pub landing_type: u8,
    /// Final map position.
    pub map_x: i32,
    pub map_y: i32,
    pub damage: u8,
    pub hits: i32,
}

/// Debrief event log record (`{tick, x>>7, y>>7, type|0x80 primary|0x40 secondary, arg}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEvent {
    pub tick: i32,
    pub x: i16,
    pub y: i16,
    /// Event type with 0x80 primary / 0x40 secondary.
    pub kind: u8,
    pub arg: u8,
}

/// Who fired an enemy missile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Launcher {
    Site(usize),
    Aircraft(usize),
    Player,
    /// A MANPADS team (`Sim::units` index).
    Manpads(usize),
    /// A submarine (its id): its sea-skimmers, its MANPADS when it has surfaced.
    Sub(u16),
}

/// Radar warning receiver tones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RwrTone {
    /// A radar signal is received but the player is not detected.
    Track,
    /// Detected by a Doppler radar.
    Scan,
    /// Detected by a non-Doppler radar.
    SearchWarning,
    /// A SAM site launched a missile at the player.
    SamLaunch,
    /// An enemy aircraft launched a missile at the player.
    AirLaunch,
}

/// Output events of one frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimEvent {
    /// HUD message line (translated where it is shown).
    Message(stealth_i18n::Text),
    /// Sound effect `id` at `priority`.
    Sound {
        id: u8,
        priority: u8,
    },
    /// Sound effect `id` at `priority` made at a place (world units: map << 5, y growing
    /// south; altitude units): heard once the sound has come from there (an explosion).
    SoundAt {
        id: u8,
        priority: u8,
        wx: i32,
        wy: i32,
        alt: i32,
    },
    /// Radar warning receiver tone (replaces the classic sounds 8 and 9).
    Rwr(RwrTone),
    /// Time acceleration must be cancelled.
    CancelTimeAccel,
    MissileLaunched {
        slot: usize,
        spec: i32,
        launcher: Launcher,
    },
    /// Player damaged: the bits that were rolled this time.
    PlayerHit {
        bits: u8,
    },
    /// Red damage flash.
    DamageFlash,
    /// Impact flash (flash timer value: 0x10 kill, -6 bomb, -16 crash, -1 gun).
    Explosion {
        x: i32,
        y: i32,
        alt: i32,
        kind: i32,
    },
    /// An S-60 shell burst (map position, altitude ft); `heavy`: a KS-19's 100 mm, a bigger
    /// one.
    Flak {
        x: i32,
        y: i32,
        alt: i32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        heavy: bool,
    },
    /// A gun round hit the ground here (a round's fine units: x east, y south); `heavy`: a
    /// 27 or 30 mm cannon's (the A-10's, the Tornado's, a gunship's).
    RoundImpact {
        x: i32,
        y: i32,
        #[serde(default)]
        heavy: bool,
    },
    /// Pilot `pilot`'s AC-130 fired its side gun `gun` (0: 40 mm, 1: 105 mm): the shell left
    /// the muzzle at `from` (decimetres east, north, up) at `vel` (dm/s).
    SideGunFired {
        gun: u8,
        pilot: u8,
        from: [i32; 3],
        vel: [i32; 3],
    },
    /// The submarine hunt ([`crate::asw`]): something hit the sea at `at` (decimetres east,
    /// north): kind 0 a sonobuoy, 1 a torpedo, 2 a submarine sunk (its plume), 3 a ship
    /// torpedoed, 4 a submarine's missile breaking the surface.
    AswSplash {
        at: [i32; 2],
        kind: u8,
    },
    /// A side gun's shell came down at `at` (decimetres east, north, up); `armour`: on a
    /// vehicle or a gun.
    SideShellImpact {
        gun: u8,
        at: [i32; 3],
        armour: bool,
    },
    AircraftDestroyed {
        unit: usize,
        spec: i32,
        /// The pilot whose weapon it was (None: not a pilot's).
        by: Option<u8>,
    },
    AircraftCrashed {
        unit: usize,
    },
    AircraftTakeoff {
        unit: usize,
        base: usize,
    },
    /// The pilot is down in enemy territory and a rescue is on its way (map position).
    PilotDown {
        x: i32,
        y: i32,
    },
    /// The downed pilot fired a signal flare (map position).
    SignalFlare {
        x: i32,
        y: i32,
    },
    /// The air defences shot down one of the active pilot's stand-off weapons (JSOW, MALD) at
    /// map position x, y and altitude alt (viewZ).
    WeaponShotDown {
        spec: i32,
        x: i32,
        y: i32,
        alt: i32,
    },
    /// A ship's Phalanx mount (`Sim::naval` index) opened fire.
    CiwsFiring {
        mount: u8,
    },
    /// An attack drone reached its target (map position).
    DroneImpact {
        unit: usize,
        x: i32,
        y: i32,
    },
    /// A world object was destroyed; `shape` = the shape to draw now (`| 0x100` = wreck state).
    GroundDestroyed {
        object: usize,
        shape: i32,
        by: Option<u8>,
    },
    /// A plain tile object was destroyed or replaced.
    TileDestroyed(TileDamage),
    ObjectiveDone {
        primary: bool,
    },
    PhotoTaken {
        frame: i32,
    },
    /// Resupply (training): fuel = 5000.
    Resupplied,
    Ejected {
        success: bool,
    },
    /// The stores on a station were jettisoned (`Commands::jettison`): `count` rounds of
    /// weapon type `weapon`.
    Jettisoned {
        station: u8,
        weapon: i32,
        count: i32,
    },
    /// "No Crashes" collision with a 3D object: the flight model adds 500 ft and drops the autopilot.
    CollisionBounce,
    MissionEnd(MissionEnd),
    Log(LogEvent),
    /// Campaign: the player's sortie is over (the simulation goes on without him).
    SortieEnded(MissionEnd),
    /// Campaign: the player came to a stop on a friendly runway (rearm, or end the sortie).
    LandedAtBase {
        object: usize,
    },
    /// Campaign: a tile object is intact again (repaired, or a captured place).
    TileRestored(TileDamage),
    /// Campaign: an aircraft the campaign launched was destroyed (by the player, else by the
    /// AI).
    CampaignFlightDestroyed {
        unit: usize,
        tag: u32,
        by_player: bool,
        by: Option<u8>,
        /// The SAM radar (`Sim::units` index) whose missile shot it down.
        #[serde(default)]
        radar: Option<usize>,
        /// The player's weapon (type index) that shot it down.
        #[serde(default)]
        weapon: Option<i16>,
    },
    /// Campaign: supply convoy `tag` is over: it reached its base with `trucks` trucks still
    /// running (0: all lost, or it turned back) and left the world.
    SupplyConvoyArrived {
        tag: u32,
        trucks: u8,
    },
    /// Campaign: `trucks` trucks of supply convoy `tag` turned back at a cut road (their loads
    /// go back) and left the world.
    SupplyTurnedBack {
        tag: u32,
        trucks: u8,
    },
    /// A low-level air defence unit was destroyed (`Sim::units` index).
    AaaDestroyed {
        unit: usize,
        by: Option<u8>,
    },
    /// Campaign: ground unit `from` fired a round of its gun at ground unit `to` (`Sim::units`
    /// indices). It lands `miss` metres (east, north) from it ((0, 0) when it hits) after
    /// [`crate::ground::GroundGun::flight_time`]; `kill`: the hit that knocks it out (as it
    /// lands).
    GroundShot {
        from: usize,
        to: usize,
        gun: crate::ground::GroundGun,
        hit: bool,
        kill: bool,
        miss: (i16, i16),
    },
    /// A CBU-105's dispenser opened (fine units like [`BombFall`]: x east, y south, ft up).
    SfwDispense {
        x: i32,
        y: i32,
        alt: i32,
    },
    /// A skeet fired its penetrator from `from` down at `to` (fine units like [`BombFall`]);
    /// `hit`: it struck the vehicle, `kill`: and destroyed it.
    SkeetFire {
        from: (i32, i32, i32),
        to: (i32, i32, i32),
        hit: bool,
        kill: bool,
    },
    /// A skeet that found nothing destroyed itself in the air (fine units).
    SkeetBurst {
        x: i32,
        y: i32,
        alt: i32,
    },
    /// A runway object was hit (`by` a pilot's `weapon`): by the hit that closed it
    /// (`closing`), or once more when closed already. A JP233's submunitions are counted
    /// together when all are down: the `craters` and `mines` on the closed runway.
    RunwayHit {
        object: usize,
        weapon: u8,
        closing: bool,
        craters: u16,
        mines: u16,
        by: Option<u8>,
    },
    /// A JP233 submunition went off (fine units like [`BombFall`]: x east, y south, ft up):
    /// a cratering bomblet (`crater`) or a mine; `kill`: it destroyed something.
    Jp233Burst {
        at: (i32, i32, i32),
        crater: bool,
        kill: bool,
    },
    /// A TEL (or launcher) is at its firing point (`Sim::units` index).
    LauncherArrived {
        unit: usize,
    },
    /// Missiles left a launcher or a bomber (its campaign tag; theirs follow it), from (x, y)
    /// map units.
    StrikeMissilesAway {
        tag: u32,
        count: u8,
        x: i32,
        y: i32,
        blue: bool,
    },
    /// A strike missile (its campaign tag) went off at (x, y), destroying `kills` things.
    StrikeMissileImpact {
        tag: u32,
        x: i32,
        y: i32,
        kills: u8,
    },
    /// The active pilot's AI wingman answers his radio call.
    WingReply {
        reply: crate::wingman::WingReply,
    },
    /// The AWACS answers the active pilot's call for help.
    AwacsReply {
        reply: crate::awacs::ReinforceReply,
    },
    /// A rocket left its tube (fine units like [`Jp233Burst`]); `guided`: an APKWS, `zuni`:
    /// a 5 in Zuni (else a 70 mm one).
    RocketFired {
        at: (i32, i32, i32),
        guided: bool,
        #[serde(default)]
        zuni: bool,
    },
    /// A rocket's warhead went off (fine units); `kill`: it destroyed something, `zuni`: a
    /// Zuni's bigger one.
    RocketBurst {
        at: (i32, i32, i32),
        kill: bool,
        #[serde(default)]
        zuni: bool,
    },
    /// Campaign: an aircraft the campaign launched landed (map position).
    CampaignFlightLanded {
        unit: usize,
        tag: u32,
        x: i32,
        y: i32,
    },
    /// Campaign: a resupply helicopter the campaign launched has set its load down at the air
    /// defence unit (`Sim::units` index) it flew to; a cargo helicopter on a new site's
    /// helipad (`aaa` is `usize::MAX`).
    CampaignFlightDelivered {
        unit: usize,
        tag: u32,
        aaa: usize,
    },
    /// Campaign: a recon aircraft the campaign launched photographed its object.
    CampaignPhotographed {
        unit: usize,
        tag: u32,
    },
    /// Campaign: the submarine an AI flight's helicopters hunted (one of them `tag`) was sunk.
    CampaignSubSunk {
        tag: u32,
    },
}

/// Cockpit lights driven by the threat / weapon code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lights {
    /// Status light 0 (0x11 while lit).
    pub rad: bool,
    /// Status light 1 (0x29 while lit).
    pub ir: bool,
    /// Light 24: 2*fs frames after a detection.
    pub emv_warning: bool,
    /// Status 8 (blinks on odd frames while something tracks you).
    pub trak: bool,
    pub ecm: bool,
    pub irj: bool,
    /// IRJ still hot (colour 0x2A).
    pub irj_hot: bool,
    pub decoy: bool,
    pub chaff: bool,
    pub flare: bool,
    /// LOCK light (blinks while the oval is up, steady when in range).
    pub lock: bool,
    pub bay: bool,
    /// Missile klaxon this frame.
    pub klaxon: bool,
    /// Steady versions of RAD / IR (a locked radar / IR missile is inbound), without the blink.
    pub rad_threat: bool,
    pub ir_threat: bool,
}

/// EMV gauge signal bar (EGR ground / EAR air).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SignalBar {
    /// min(score, 99).
    pub length: i32,
    /// Palette colour.
    pub colour: u8,
}

/// MAP radar arc of the sweep being displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RadarArc {
    /// Ground site index, or -1-unit for aircraft.
    pub source: i32,
    /// Centre (map units).
    pub x: i32,
    pub y: i32,
    /// Coverage radius in km (`(EMV + score) * range / 100`).
    pub radius_km: i32,
    pub doppler: bool,
    /// Arc limits in BAM high bytes; None = full circle.
    pub arc: Option<(i32, i32)>,
    pub colour: u8,
    /// Frames left of the display.
    pub frames_left: i32,
}

/// Targeting cues for the HUD / MFD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TargetingState {
    /// Ground lock (world object index), None if none.
    pub ground: Option<usize>,
    /// Air lock (flight unit index).
    pub air: Option<usize>,
    /// Air lock on another pilot's aircraft (pilot id; instead of `air`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pilot: Option<u8>,
    /// LOCK oval shown.
    pub lock_valid: bool,
    /// Oval red / contracted (in range).
    pub in_range: bool,
    /// Tracking box colour (HUD colour 0 = default, 6 wrong weapon, 0x29 red).
    pub box_colour: u8,
    /// Box half size.
    pub box_size: i32,
    /// Approximate HUD screen position of the locked target (320x200 cockpit), None off screen.
    pub screen: Option<(i32, i32)>,
    /// The locked target was killed.
    pub target_killed: bool,
    /// CCIP point (map units) for free-fall bombs.
    pub ccip: Option<(i32, i32)>,
    /// Ranging bar half-length (release cue at 0) and whether it flashes.
    pub ranging_bar: Option<(i32, bool)>,
    /// CCRP: frames to the release point (negative past it).
    #[serde(default)]
    pub ccrp_release: Option<i32>,
    /// Range (map units) / bearing (BAM) to the ground lock.
    pub range: i32,
    pub bearing: i32,
    /// The ground lock is a recon target not photographed yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<PhotoCue>,
    /// The F-117's bay pod collection state (only when the pod is carried).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sigint: Option<crate::sigint::Cue>,
}

/// How far a camera frame is from photographing the locked recon target: it counts when
/// `range + aim < limit` and the camera is ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhotoCue {
    /// Range (map units).
    pub range: i32,
    /// Heading and pitch off the camera's line to the target (BAM >> 4).
    pub aim: i32,
    pub limit: i32,
    /// What the camera still needs before it takes frames.
    pub needs: PhotoNeeds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhotoNeeds {
    /// The camera is the selected store.
    Camera,
    BayOpen,
    /// The camera page is up.
    CameraPage,
    /// Ready: frames are taken with the trigger.
    Nothing,
}

/// Objective status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Objectives {
    pub primary_done: bool,
    pub secondary_done: bool,
    /// Current waypoint: 1 after the secondary, 2 after the primary, 3 both.
    pub waypoint: i32,
    /// Mission clock (ticks).
    pub tick: i32,
    pub deadline: i32,
    /// The special aircraft landed and escaped (air mission failed).
    pub target_escaped: bool,
}

/// Effects of the player's damage that the flight model must apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DamageEffects {
    pub bits: u8,
    pub hits: i32,
    /// ENG: throttle cap in percent.
    pub throttle_cap: Option<i32>,
    /// FC: extra stick jitter magnitude `clamp(hits*4, 0, 32)` added to the turbulence term.
    pub stick_jitter: i32,
    /// AV: autopilot forced off, INS waypoint cue disabled.
    pub autopilot_failed: bool,
    /// BD: bay doors jammed open.
    pub doors_jammed: bool,
    /// FIRE bit: extra fuel units lost per 2 s while the throttle is not idle.
    pub fuel_leak: i32,
    /// JAM: jammers off, decoys blocked.
    pub jammers_failed: bool,
    /// Stall nose drop doubled (hits > 8).
    pub heavy_stall: bool,
    /// Ground contact is fatal (hits > 4).
    pub fragile: bool,
    /// Damaged control surfaces (realistic damage): the stick input they add.
    pub controls: ControlFault,
    /// The airframe is breaking up (realistic damage): the aircraft explodes within seconds.
    pub destroyed: bool,
}

/// Damaged control surfaces (realistic damage): a constant out-of-trim input and an oscillating
/// one (a flapping surface), in thousandths of full stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ControlFault {
    pub roll: i32,
    pub pitch: i32,
    /// Oscillation amplitudes and its period (tenths of a second, 0 = none).
    pub roll_swing: i32,
    pub pitch_swing: i32,
    pub period: i32,
}
