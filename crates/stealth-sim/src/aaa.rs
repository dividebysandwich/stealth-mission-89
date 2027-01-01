//! Low-level air defences (`SimOptions::air_defence`): radar-laid
//! ZSU-23-4 Shilkas and optically laid S-60 batteries around the hostile airfields and the
//! targets, and MANPADS teams (SA-14) in the towns. They make flying low over defended places
//! dangerous: the Shilka's Gun Dish radar sees the player like any other radar (EMV), the S-60
//! and the MANPADS need to see him (day or moonlight, clouds).
//!
//! The units live outside the world object list and draw from their own random stream, so the
//! classic behaviour is untouched while the option is off. Shells fly in metres (x east,
//! y north, z up from the ground) with gravity and no drag.

use serde::{Deserialize, Serialize};
use stealth_i18n::text;
use stealth_mission::Mission;

use crate::Sim;
use crate::cannon;
use crate::math::{approx, bearing, s16};
use crate::radar::DetectCtx;
use crate::radar::detect;
use crate::rng::Rng;
use crate::types::*;
use stealth_formats::Span;

/// Metres per map unit (32 world units of 0.48828125 m).
pub const M_PER_MAP: f64 = 15.625;
/// A town's defenders stand round its edge: from and to these shares of its radius.
const TOWN_RING: (f64, f64) = (0.8, 1.05);
const M_PER_WU: f64 = M_PER_MAP / 32.0;
const FT: f64 = 0.3048;
const G: f64 = 9.81;

/// The sea and the lakes of the theater (map x east, y south: water there), as the host's
/// terrain has it; the simulation alone does not know them. None: all land.
#[derive(Clone, Default)]
pub struct Water(Option<std::sync::Arc<dyn Fn(i32, i32) -> bool + Send + Sync>>);

impl Water {
    pub fn new(wet: impl Fn(i32, i32) -> bool + Send + Sync + 'static) -> Self {
        Self(Some(std::sync::Arc::new(wet)))
    }

    /// The host told where the water is (a test's simulation has none).
    pub fn known(&self) -> bool {
        self.0.is_some()
    }

    pub fn wet(&self, x: i32, y: i32) -> bool {
        self.0.as_ref().is_some_and(|f| f(x, y))
    }
}

impl std::fmt::Debug for Water {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Water" } else { "Water(none)" })
    }
}

/// Draws for a unit's spot on land before it is given up (all water round a ship).
const LAND_TRIES: usize = 12;

/// A unit's spot `lo` to `hi` map units from (x, y) at a random bearing, on land: drawn
/// again while it falls in the water, None when it keeps doing so. Also the bearing (radians).
pub(crate) fn ring_spot(
    rng: &mut Rng,
    water: &Water,
    span: Span,
    (x, y): (i32, i32),
    lo: i32,
    hi: i32,
) -> Option<(i32, i32, f64)> {
    (0..LAND_TRIES).find_map(|_| {
        let t = rng.random(0x4000) as f64 * 4.0 / 65536.0 * std::f64::consts::TAU;
        let r = (lo + rng.random(hi - lo)) as f64;
        let ux = span.clamp_x(x + (t.sin() * r) as i32, 0x40);
        let uy = span.clamp_y(y - (t.cos() * r) as i32, 0x40);
        (!water.wet(ux, uy)).then_some((ux, uy, t))
    })
}

/// The nearest map cell to (x, y) on land that none of `units` stands in: (x, y) itself when it is
/// free. A battery's guns are drawn within a few cells of each other, and two in one cell would
/// stand inside each other. No random draw, so the other placements stay as they were.
pub(crate) fn free_cell(
    units: &[GroundUnit],
    water: &Water,
    span: Span,
    (x, y): (i32, i32),
) -> (i32, i32) {
    let taken = |x: i32, y: i32| units.iter().any(|u| !u.gone && (u.x, u.y) == (x, y));
    if !taken(x, y) {
        return (x, y);
    }
    (1..=8i32)
        .find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(|&(dx, dy)| dx.abs().max(dy.abs()) == r)
                .map(|(dx, dy)| (span.clamp_x(x + dx, 0x40), span.clamp_y(y + dy, 0x40)))
                .filter(|&(cx, cy)| !water.wet(cx, cy) && !taken(cx, cy))
                .min_by_key(|&(cx, cy)| (cx - x).pow(2) + (cy - y).pow(2))
        })
        .unwrap_or((x, y))
}

/// The map cells of a defensive position from its corner: a 2x2 block (31 m across) holding up
/// to four guns or MANPADS teams behind one sandbag wall (the client draws it round each group
/// of neighbouring dug-in units).
const POSITION_CELLS: [(i32, i32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

/// Spots for a place's dug-in defenders: one position on the ring is filled before the next is
/// started, so they stand together where they can be seen rather than dotted round it.
#[derive(Default)]
pub(crate) struct Positions(Vec<(i32, i32, f64)>);

impl Positions {
    /// The next free spot (and the bearing out of the place): in the current position, else in a
    /// new one `lo` to `hi` map units from `centre`. None when no land is found.
    pub(crate) fn next(
        &mut self,
        rng: &mut Rng,
        water: &Water,
        span: Span,
        centre: (i32, i32),
        lo: i32,
        hi: i32,
    ) -> Option<(i32, i32, f64)> {
        if self.0.is_empty() {
            let (x, y, t) = ring_spot(rng, water, span, centre, lo, hi)?;
            let mut cells: Vec<_> = POSITION_CELLS
                .iter()
                .rev()
                .map(|&(dx, dy)| (span.clamp_x(x + dx, 0x40), span.clamp_y(y + dy, 0x40), t))
                .filter(|&(x, y, _)| !water.wet(x, y))
                .collect();
            cells.dedup_by_key(|c| (c.0, c.1));
            self.0 = cells;
        }
        self.0.pop()
    }
}

/// The Gun Dish radar for [`detect`]: lethality (km), threat tier, Doppler.
const GUN_DISH: (i32, i32, i32) = (12, 1, 1);
/// SA-14 (missile table index).
pub const SA14: i32 = 0x21;
/// The friendly side's missiles: Stinger (MANPADS), Patriot (MIM-104F PAC-3) and NASAMS
/// (the ground launched AIM-120).
pub const STINGER: i32 = 46;
/// The SA-9's and SA-13's missiles (missile table indices: Strela-1, Strela-10).
pub const SA9_MISSILE: i32 = 39;
pub const SA13_MISSILE: i32 = 7;
/// An infrared missile vehicle: seconds between its shots, the rounds on its launcher and the
/// seconds it takes to load four more once they are gone.
const IR_VEHICLE_INTERVAL: i32 = 12;
const IR_VEHICLE_ROUNDS: i32 = 4;
const IR_VEHICLE_RELOAD: i32 = 90;
pub const PATRIOT: i32 = 45;
pub const NASAMS: i32 = 51;
/// The I-Hawk battery's MIM-23B (the eras before the Patriot); not the enemy's Hawk sites'
/// missile, which keeps the classic flight.
pub const HAWK: i32 = 68;
/// The Chaparral's MIM-72 (missile table index), its slant range and highest target (m).
pub const MIM72: i32 = 69;
const CHAPARRAL_REACH: f64 = 6000.0;
const CHAPARRAL_CEILING: f64 = 3000.0;
/// The Chaparral's launch station (tools/models/air_defence.py `chaparral`, m: x right, y
/// forward, z up): its ring's centre from the vehicle's origin, the rails' trunnions from the
/// ring's centre, and each missile on its rail from the trunnions (rails level), in firing order.
pub const CHAPARRAL_TURRET: [f64; 3] = [0.0, -0.812, 1.584];
pub const CHAPARRAL_TRUNNION: [f64; 3] = [0.0, -0.067, 1.053];
pub const CHAPARRAL_MISSILES: [[f64; 3]; 4] =
    [[-1.09, 0.35, 0.33], [1.09, 0.35, 0.33], [-1.09, 0.35, -0.33], [1.09, 0.35, -0.33]];
/// The KS-19's slant range and highest target (m).
const KS19_REACH: f64 = 12_500.0;
const KS19_CEILING: f64 = 9_000.0;
/// The KS-19 battery's SON-9 Fire Can gun laying radar for [`detect`]: lethality (km), threat
/// tier, no Doppler (low flyers hide in the ground clutter, as from the classic radars).
const FIRE_CAN: (i32, i32, i32) = (30, 2, 0);
/// A KS-19 is laid by the Fire Can this close to it (map units, ~500 m: its battery's).
pub const FIRE_CAN_LINK: i32 = 32;
/// The Fire Can's search scan when it has nothing to track (rad/s, ~6 rpm).
const FIRE_CAN_SCAN: f64 = 0.63;
/// A KS-19's aim and fuse errors (one standard deviation: rad, share of the flight time)
/// laid on the Fire Can's track, and laid by eye without it (its radar destroyed, or the
/// target not on its scope): much wider, the bursts scattered round and along the line.
pub(crate) const KS19_LAID: (f64, f64) = (0.005, 0.008);
pub(crate) const KS19_BY_EYE: (f64, f64) = (0.03, 0.15);
/// Launcher of a MANPADS missile (fire and forget: no launcher radar to keep its lock).
pub const MANPADS_LAUNCHER: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GroundKind {
    /// ZSU-23-4 Shilka: four 23 mm guns, Gun Dish radar.
    #[default]
    Zsu,
    /// S-60: 57 mm gun with timed shells, optically laid.
    S60,
    /// MANPADS team with SA-14s (Stingers on the friendly side).
    Manpads,
    /// Patriot M901 launcher: four missiles, fires on its battery radar's track.
    PatriotLauncher,
    /// Patriot AN/MPQ-53 radar: tracks for the launchers around it.
    PatriotRadar,
    /// Gepard: two 35 mm guns, search and tracking radar.
    Gepard,
    /// Drone command center: a bunker with a launch ramp, flies surveillance and attack drones
    /// (no gun of its own).
    DroneCenter,
    /// T-90 main battle tank (125 mm gun).
    T90,
    /// Leopard 2 main battle tank (120 mm gun).
    Leopard2,
    /// M2 Bradley infantry fighting vehicle: 25 mm gun, TOW missiles and a rifle squad.
    Bradley,
    /// BMP-2 infantry fighting vehicle: 30 mm gun, Konkurs missiles and a rifle squad.
    Bmp2,
    /// NASAMS launcher: six AIM-120 canisters, fires on its battery radar's track.
    NasamsLauncher,
    /// NASAMS AN/MPQ-64 Sentinel radar: tracks for the launchers around it.
    NasamsRadar,
    /// An unmanned explosive attack boat (a Sea Baby): races in at a ship and blows up against
    /// its side (`crate::naval`).
    Usv,
    /// An Iskander-M TEL (9P78-1): drives to its firing point, raises its two missiles and
    /// fires them (`strike_missiles.rs`); no gun.
    IskanderTel,
    /// An FP-7 ballistic missile launcher at a friendly launch site.
    Fp7Launcher,
    /// A Flamingo cruise missile launcher at a friendly launch site.
    FlamingoLauncher,
    /// A civilian box truck hauling the enemy's supplies on the roads (`ground.rs` supply
    /// convoys).
    CivTruck,
    /// An army cargo truck (Ural) hauling supplies.
    ArmyTruck,
    /// A pickup with a heavy machine gun in its bed escorting a supply convoy: fires at drones
    /// close by, inaccurately.
    Technical,
    /// ZSU-57-2: two S-60 guns (57 mm, timed shells) in an open turret on a tracked hull,
    /// optically laid. Some of the S-60 batteries have them instead, and so do some of the
    /// enemy's columns.
    Zsu572,
    /// A campaign's strategic facilities (`stealth_campaign::facilities`): buildings that stand
    /// where they were built, with no gun. An airfield's ammo storage (earth-covered bunkers),
    /// a fuel depot (a tank farm), a power plant, the drone factory, the tank factory and the
    /// headquarters.
    AmmoDepot,
    FuelDepot,
    PowerPlant,
    DroneFactory,
    TankFactory,
    Headquarters,
    /// KS-19: the 100 mm heavy flak gun, towed, in batteries of four to six (the Vietnam era's
    /// 57/100 mm batteries mix S-60s and KS-19s): timed shells up to some 9 km, slow to fire,
    /// bigger bursts.
    Ks19,
    /// M163 VADS: the 20 mm Vulcan on an M113 hull, the friendly gun of the eras before the
    /// Gepard (it stands in for one): shorter reach (about 1.2 km effective, 2 km at most).
    M163,
    /// MIM-23 I-Hawk M192 launcher: three missiles, fires on its battery radar's track.
    HawkLauncher,
    /// The Hawk battery's radar (AN/MPQ-46 high power illuminator): tracks for the launchers
    /// around it.
    HawkRadar,
    /// T-55 main battle tank (100 mm gun).
    T55,
    /// BTR-60 armoured personnel carrier (14.5 mm machine gun, a rifle squad).
    Btr60,
    /// T-72 main battle tank (125 mm gun).
    T72,
    /// M48 Patton main battle tank (90 mm gun).
    M48,
    /// M113 armoured personnel carrier (.50 machine gun, a rifle squad).
    M113,
    /// SON-9 Fire Can: the KS-19 battery's gun laying radar, a van with its dish on the roof.
    /// It tracks for the guns around it, which fire on its track by day or night and through
    /// cloud; without it they lay by eye, far less accurately. No gun of its own.
    FireCan,
    /// M48 Chaparral: four MIM-72 infrared missiles on a launch station that turns and
    /// elevates, on an M730 tracked carrier. The friendly short range missile of the Vietnam
    /// era and the Cold War (1969 to 1998): it turns its rails onto the target before it fires
    /// (`campaign_sam_vehicles`).
    Chaparral,
    /// SA-9 Gaskin (9P31): four Strela-1 infrared missiles on a BRDM-2 scout car, the red
    /// side's short range missile vehicle by the towns from 1968.
    Sa9,
    /// SA-13 Gopher (9A35): four Strela-10 infrared missiles and a range finder on an MT-LB, the
    /// SA-9's successor from 1976.
    Sa13,
    /// SA-8 Gecko (9K33 Osa): a radar and six missiles on one amphibious vehicle. Its radar is
    /// a world object that goes with it (`carried.rs`), which finds and fires as the theater's
    /// sites do.
    Sa8,
    /// SA-15 Gauntlet (9K330 Tor): the same on a tracked one, eight missiles.
    Sa15,
    /// A custom mission's ships, each a world object that goes with it (`carried.rs`): weapons
    /// treat it as the theater's ships, by that object. An Arleigh Burke class destroyer.
    Burke,
    /// A destroyer with SA-N-7s.
    Destroyer,
    /// A Krivak class frigate with SA-N-4s.
    Frigate,
    /// A missile boat with SA-N-5s.
    MissileBoat,
    /// Merchantmen, on either side.
    CargoShip,
    Tanker,
    /// The radars of a custom mission's SAM batteries ([`Self::sam_site`]), each a world object
    /// that goes with it (`carried.rs`) and its launchers ([`Self::SamLauncher`]) round it.
    SiteSa2,
    SiteSa3,
    SiteSa5,
    SiteSa6,
    SiteSa10,
    SiteSa11,
    SiteSa12,
    SiteSa17,
    SiteSa21,
    SiteSa22,
    SiteHawk,
    /// A launcher of such a battery (what it looks like is its battery's system).
    SamLauncher,
    /// A custom mission's forward arming and refuelling point: a base of its side's helicopters
    /// (the world object that goes with it, `carried.rs`), three pads with fuel, tents and trucks.
    Farp,
}

/// A friendly missile battery: a radar that tracks and the launchers around it that fire on
/// its track (a Patriot's long range PAC-3s, a NASAMS's medium range AIM-120s).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SamBattery {
    Patriot,
    Nasams,
    /// The MIM-23 I-Hawk: the Patriot's forerunner, the eras before it (it stands in for one).
    Hawk,
}

impl SamBattery {
    pub const ALL: [SamBattery; 3] = [SamBattery::Patriot, SamBattery::Nasams, SamBattery::Hawk];

    pub fn radar(self) -> GroundKind {
        match self {
            SamBattery::Patriot => GroundKind::PatriotRadar,
            SamBattery::Nasams => GroundKind::NasamsRadar,
            SamBattery::Hawk => GroundKind::HawkRadar,
        }
    }

    pub fn launcher(self) -> GroundKind {
        match self {
            SamBattery::Patriot => GroundKind::PatriotLauncher,
            SamBattery::Nasams => GroundKind::NasamsLauncher,
            SamBattery::Hawk => GroundKind::HawkLauncher,
        }
    }

    /// The missile its launchers fire (missile table index).
    pub fn missile(self) -> i32 {
        match self {
            SamBattery::Patriot => PATRIOT,
            SamBattery::Nasams => NASAMS,
            SamBattery::Hawk => HAWK,
        }
    }

    /// The battery firing missile `spec`.
    pub fn of_missile(spec: i32) -> Option<SamBattery> {
        SamBattery::ALL.into_iter().find(|b| b.missile() == spec)
    }

    /// Missiles on a launcher when full.
    pub fn rounds(self) -> i32 {
        match self {
            SamBattery::Patriot => crate::campaign::PATRIOT_ROUNDS,
            SamBattery::Nasams => crate::campaign::NASAMS_ROUNDS,
            SamBattery::Hawk => crate::campaign::HAWK_ROUNDS,
        }
    }

    /// The launchers' fixed elevation (rad).
    pub fn elevation(self) -> f32 {
        match self {
            SamBattery::Patriot => crate::campaign::PATRIOT_ELEVATION,
            SamBattery::Nasams => crate::campaign::NASAMS_ELEVATION,
            SamBattery::Hawk => crate::campaign::HAWK_ELEVATION,
        }
    }

    /// How far its AI engages (map units).
    pub fn reach(self) -> i32 {
        match self {
            SamBattery::Patriot => crate::campaign::PATRIOT_REACH,
            SamBattery::Nasams => crate::campaign::NASAMS_REACH,
            SamBattery::Hawk => crate::campaign::HAWK_REACH,
        }
    }

    /// The missile's reach (m): no shots from the console at a track further out.
    pub fn max_range(self) -> f64 {
        match self {
            SamBattery::Patriot => crate::station::PATRIOT_MAX_RANGE,
            SamBattery::Nasams => crate::station::NASAMS_MAX_RANGE,
            SamBattery::Hawk => crate::station::HAWK_MAX_RANGE,
        }
    }

    /// The missile's reach in map units (the maps' range rings).
    pub fn map_range(self) -> f32 {
        (self.max_range() / M_PER_MAP) as f32
    }

    /// Missiles in its stockpile, beyond those on its launchers.
    pub fn stock(self) -> i32 {
        match self {
            SamBattery::Patriot => crate::station::PATRIOT_STOCK,
            SamBattery::Nasams => crate::station::NASAMS_STOCK,
            SamBattery::Hawk => crate::station::HAWK_STOCK,
        }
    }

    /// "PATRIOT" (the console's and the maps' name; an acronym, not translated).
    pub fn label(self) -> &'static str {
        match self {
            SamBattery::Patriot => "PATRIOT",
            SamBattery::Nasams => "NASAMS",
            SamBattery::Hawk => "HAWK",
        }
    }
}

impl GroundKind {
    pub fn name(self) -> &'static str {
        match self {
            GroundKind::Zsu => "ZSU-23-4",
            GroundKind::S60 => "S-60",
            GroundKind::Manpads => "SA-14",
            GroundKind::PatriotLauncher => "Patriot",
            GroundKind::PatriotRadar => "Patriot radar",
            GroundKind::Gepard => "Gepard",
            GroundKind::DroneCenter => "Drone command center",
            GroundKind::T90 => "T-90",
            GroundKind::Leopard2 => "Leopard 2",
            GroundKind::Bradley => "M2 Bradley",
            GroundKind::Bmp2 => "BMP-2",
            GroundKind::NasamsLauncher => "NASAMS",
            GroundKind::NasamsRadar => "NASAMS radar",
            GroundKind::Usv => "USV",
            GroundKind::IskanderTel => "Iskander TEL",
            GroundKind::Fp7Launcher => "FP-7 launcher",
            GroundKind::FlamingoLauncher => "Flamingo launcher",
            GroundKind::CivTruck => "Truck",
            GroundKind::ArmyTruck => "Ural truck",
            GroundKind::Technical => "Technical",
            GroundKind::Zsu572 => "ZSU-57-2",
            GroundKind::AmmoDepot => "Ammo storage",
            GroundKind::FuelDepot => "Fuel depot",
            GroundKind::PowerPlant => "Power plant",
            GroundKind::DroneFactory => "Drone factory",
            GroundKind::TankFactory => "Tank factory",
            GroundKind::Headquarters => "Headquarters",
            GroundKind::Ks19 => "KS-19",
            GroundKind::M163 => "M163 VADS",
            GroundKind::HawkLauncher => "I-Hawk launcher",
            GroundKind::HawkRadar => "I-Hawk radar",
            GroundKind::T55 => "T-55",
            GroundKind::Btr60 => "BTR-60",
            GroundKind::T72 => "T-72",
            GroundKind::M48 => "M48 Patton",
            GroundKind::M113 => "M113",
            GroundKind::FireCan => "SON-9 Fire Can",
            GroundKind::Chaparral => "M48 Chaparral",
            GroundKind::Sa9 => "SA-9",
            GroundKind::Sa13 => "SA-13",
            GroundKind::Sa8 => "SA-8",
            GroundKind::Sa15 => "SA-15",
            GroundKind::Burke => "Arleigh Burke",
            GroundKind::Destroyer => "Destroyer",
            GroundKind::Frigate => "Krivak",
            GroundKind::MissileBoat => "Missile boat",
            GroundKind::CargoShip => "Cargo ship",
            GroundKind::Tanker => "Tanker",
            GroundKind::SiteSa2 => "SA-2",
            GroundKind::SiteSa3 => "SA-3",
            GroundKind::SiteSa5 => "SA-5",
            GroundKind::SiteSa6 => "SA-6",
            GroundKind::SiteSa10 => "SA-10",
            GroundKind::SiteSa11 => "SA-11",
            GroundKind::SiteSa12 => "SA-12",
            GroundKind::SiteSa17 => "SA-17",
            GroundKind::SiteSa21 => "SA-21",
            GroundKind::SiteSa22 => "SA-22",
            GroundKind::SiteHawk => "Hawk",
            GroundKind::SamLauncher => "SAM launcher",
            GroundKind::Farp => "FARP",
        }
    }

    /// Name on a side: the friendly MANPADS teams carry Stingers.
    pub fn name_on(self, blue: bool) -> &'static str {
        match self {
            GroundKind::Manpads if blue => "Stinger",
            _ => self.name(),
        }
    }

    /// The missile battery a launcher or radar belongs to.
    pub fn battery(self) -> Option<SamBattery> {
        SamBattery::ALL.into_iter().find(|b| b.radar() == self || b.launcher() == self)
    }

    /// A missile battery's radar (it tracks for the launchers around it).
    pub fn battery_radar(self) -> Option<SamBattery> {
        SamBattery::ALL.into_iter().find(|b| b.radar() == self)
    }

    /// A missile battery's launcher.
    pub fn battery_launcher(self) -> Option<SamBattery> {
        SamBattery::ALL.into_iter().find(|b| b.launcher() == self)
    }

    /// Has a radar of its own that an anti-radiation missile can home on: a missile battery's,
    /// a gun's Gun Dish or Fire Can.
    pub fn emits(self) -> bool {
        self.battery_radar().is_some()
            || matches!(self, GroundKind::FireCan | GroundKind::Zsu | GroundKind::Gepard)
    }

    /// A SAM system on one vehicle with its radar (SA-8, SA-15): a world object's site that
    /// drives about.
    pub fn radar_sam(self) -> bool {
        matches!(self, GroundKind::Sa8 | GroundKind::Sa15)
    }

    /// The radar of a custom mission's SAM battery: its radar type's id (`units.ron`) and how
    /// many launchers stand round it.
    pub fn sam_site(self) -> Option<(&'static str, usize)> {
        Some(match self {
            GroundKind::SiteSa2 => ("sa2", 6),
            GroundKind::SiteSa3 => ("sa3", 6),
            GroundKind::SiteSa5 => ("sa5", 6),
            GroundKind::SiteSa6 => ("sa6", 4),
            GroundKind::SiteSa10 => ("sa10", 4),
            GroundKind::SiteSa11 => ("sa11", 3),
            GroundKind::SiteSa12 => ("sa12", 4),
            GroundKind::SiteSa17 => ("sa17", 3),
            GroundKind::SiteSa21 => ("sa21", 4),
            GroundKind::SiteSa22 => ("sa22", 2),
            GroundKind::SiteHawk => ("hawk", 3),
            _ => return None,
        })
    }

    /// Of a custom mission's SAM battery: its radar or a launcher.
    pub fn sam_battery(self) -> bool {
        self == GroundKind::SamLauncher || self.sam_site().is_some()
    }

    /// A ship: afloat, hit and sunk as the world object that goes with it.
    pub fn ship(self) -> bool {
        self.ship_speed().is_some()
    }

    /// How fast a ship goes (m/s).
    pub fn ship_speed(self) -> Option<f64> {
        Some(match self {
            GroundKind::Burke | GroundKind::Destroyer | GroundKind::Frigate => 9.0,
            GroundKind::MissileBoat => 13.0,
            GroundKind::CargoShip | GroundKind::Tanker => 7.0,
            _ => return None,
        })
    }

    /// No gun and no MANPADS of its own to fire at aircraft: a missile battery's launcher or
    /// radar, a drone command center, a tank or an infantry fighting vehicle (the SA-8 and
    /// SA-15 fire as world objects).
    pub fn unarmed(self) -> bool {
        self.battery().is_some()
            || self.radar_sam()
            || self.ship()
            || self.sam_battery()
            || matches!(self, GroundKind::DroneCenter | GroundKind::Usv | GroundKind::FireCan)
            || self.missile_launcher()
            || self.armour()
            || self.truck()
            || self.structure()
    }

    /// A strategic facility's building: never moves, never fires, and takes a bomb or a
    /// missile to destroy (gun rounds do nothing to it).
    pub fn structure(self) -> bool {
        matches!(
            self,
            GroundKind::AmmoDepot
                | GroundKind::FuelDepot
                | GroundKind::PowerPlant
                | GroundKind::DroneFactory
                | GroundKind::TankFactory
                | GroundKind::Headquarters
                | GroundKind::Farp
        )
    }

    /// The radius (m) of a strategic facility's grounds (tools/models/facilities.py): cleared
    /// of trees and buildings, and level ground on the rolling hills.
    pub fn grounds_m(self) -> Option<f64> {
        Some(match self {
            GroundKind::AmmoDepot | GroundKind::FuelDepot | GroundKind::Headquarters => 70.0,
            GroundKind::DroneFactory => 85.0,
            GroundKind::PowerPlant | GroundKind::TankFactory => 115.0,
            GroundKind::Farp => 160.0,
            _ => return None,
        })
    }

    /// A supply truck (no gun).
    pub fn truck(self) -> bool {
        matches!(self, GroundKind::CivTruck | GroundKind::ArmyTruck)
    }

    /// Goes with a supply convoy: a truck or its escorting technical.
    pub fn supply(self) -> bool {
        self.truck() || self == GroundKind::Technical
    }

    /// A ballistic or cruise missile launcher (`strike_missiles.rs`).
    pub fn missile_launcher(self) -> bool {
        matches!(
            self,
            GroundKind::IskanderTel | GroundKind::Fp7Launcher | GroundKind::FlamingoLauncher
        )
    }

    /// A main battle tank.
    pub fn tank(self) -> bool {
        matches!(
            self,
            GroundKind::T90
                | GroundKind::Leopard2
                | GroundKind::T55
                | GroundKind::T72
                | GroundKind::M48
        )
    }

    /// An infantry fighting vehicle: carries the troops that take a place.
    pub fn carrier(self) -> bool {
        matches!(
            self,
            GroundKind::Bradley | GroundKind::Bmp2 | GroundKind::Btr60 | GroundKind::M113
        )
    }

    /// An armoured personnel carrier: a machine gun, not an autocannon (BTR-60, M113).
    pub fn apc(self) -> bool {
        matches!(self, GroundKind::Btr60 | GroundKind::M113)
    }

    /// An older tank (T-55, M48): a smaller gun, slower to lay, a shorter reach.
    pub fn old_tank(self) -> bool {
        matches!(self, GroundKind::T55 | GroundKind::M48)
    }

    /// A tank or an infantry fighting vehicle: fights other ground units.
    pub fn armour(self) -> bool {
        self.tank() || self.carrier()
    }

    /// Goes with a convoy: armour, the tracked air defence guns and missile vehicles.
    pub fn mobile(self) -> bool {
        self.armour()
            || self.supply()
            || self.tracked_gun()
            || self.sam_vehicle()
            || self.ir_vehicle()
            || self.radar_sam()
            || self.ship()
    }

    /// A tracked air defence missile vehicle (the Chaparral): its launch station turns and
    /// elevates onto the target, and it fires once it points at it.
    pub fn sam_vehicle(self) -> bool {
        self == GroundKind::Chaparral
    }

    /// The red side's infrared missile vehicle (SA-9, SA-13): it fires at a pilot it sees, as a
    /// MANPADS team does, from its four rounds (then it reloads).
    pub fn ir_vehicle(self) -> bool {
        matches!(self, GroundKind::Sa9 | GroundKind::Sa13)
    }

    /// The missile (missile table index) an infrared missile vehicle fires.
    pub fn ir_vehicle_missile(self) -> Option<i32> {
        match self {
            GroundKind::Sa9 => Some(SA9_MISSILE),
            GroundKind::Sa13 => Some(SA13_MISSILE),
            _ => None,
        }
    }

    /// A tracked air defence gun (an anti-aircraft tank).
    pub fn tracked_gun(self) -> bool {
        matches!(self, GroundKind::Zsu | GroundKind::Gepard | GroundKind::Zsu572 | GroundKind::M163)
    }

    /// The friendly side's air defence gun (a Gepard, or the M163 standing in for one): manned
    /// at a console, fires the rounds it carries (refilled from its stockpile).
    pub fn blue_gun(self) -> bool {
        matches!(self, GroundKind::Gepard | GroundKind::M163)
    }

    /// Fires 57 mm (or the KS-19's 100 mm) shells with a timed fuse that burst in flak puffs.
    pub fn flak(self) -> bool {
        matches!(self, GroundKind::S60 | GroundKind::Zsu572 | GroundKind::Ks19)
    }

    /// The enemy's air defence guns that fire from a magazine (resupplied in a campaign).
    pub fn magazine_gun(self) -> bool {
        self == GroundKind::Zsu || self.flak()
    }

    /// Muzzle velocity (m/s), slant range (m) and highest target (m) it engages.
    fn gun(self) -> (f64, f64, f64) {
        match self {
            GroundKind::Zsu => (970.0, 2500.0, 2000.0),
            GroundKind::S60 | GroundKind::Zsu572 => (1000.0, 6000.0, 4500.0),
            GroundKind::Manpads => (0.0, 5000.0, 3500.0),
            GroundKind::Gepard => (1175.0, 8000.0, 5000.0),
            GroundKind::Technical => (840.0, 600.0, 500.0),
            GroundKind::Ks19 => (1000.0, KS19_REACH, KS19_CEILING),
            GroundKind::M163 => (1030.0, 2000.0, 1500.0),
            GroundKind::Chaparral => (0.0, CHAPARRAL_REACH, CHAPARRAL_CEILING),
            GroundKind::Sa9 => (0.0, 4200.0, 3500.0),
            GroundKind::Sa13 => (0.0, 5000.0, 3500.0),
            _ => (0.0, 0.0, 0.0),
        }
    }
}

/// The infrared missile vehicle by a place at (x, y): an SA-9 or an SA-13, half and half by the
/// spot in its 512 km block (as [`flak_battery`]), the era's ([`crate::era::Fielder::kind`])
/// where it fields only one of them.
pub fn ir_sam_vehicle(x: i32, y: i32) -> GroundKind {
    let (x, y) = (x & 0x7FFF, y & 0x7FFF);
    let h = (x as u32).wrapping_mul(0x632B_E5AB) ^ (y as u32).wrapping_mul(0x9E37_79B9);
    if (h >> 15) & 1 == 0 { GroundKind::Sa9 } else { GroundKind::Sa13 }
}

/// The guns of a 57 mm battery at (x, y): S-60s, or about one time in three ZSU-57-2s. Picked
/// by the spot in its 512 km block (which is random already), so the placements' random draws
/// stay as they were.
pub fn flak_battery(x: i32, y: i32) -> GroundKind {
    let (x, y) = (x & 0x7FFF, y & 0x7FFF);
    let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    if (h >> 16).is_multiple_of(3) { GroundKind::Zsu572 } else { GroundKind::S60 }
}

/// A battery of 57 mm guns at (x, y) in an era that fields the KS-19: about half of them are
/// 100 mm KS-19 batteries instead (by the spot, as [`flak_battery`]).
pub fn heavy_flak_battery(x: i32, y: i32) -> bool {
    let (x, y) = (x & 0x7FFF, y & 0x7FFF);
    let h = (x as u32).wrapping_mul(0x27D4_EB2F) ^ (y as u32).wrapping_mul(0x1656_67B1);
    (h >> 13) & 1 == 0
}

/// Guns of a KS-19 battery beyond the 57 mm battery's draw (`n`): four to six.
pub fn ks19_guns(n: i32) -> i32 {
    n + 2
}

/// The Fire Can that lays KS-19 `k`: the nearest one standing and online within
/// [`FIRE_CAN_LINK`] of it on its side (`same_side` of a unit's index).
pub fn fire_can_of(
    units: &[GroundUnit],
    k: usize,
    same_side: impl Fn(usize) -> bool,
) -> Option<usize> {
    let g = units.get(k)?;
    (0..units.len())
        .filter(|&r| {
            let u = &units[r];
            u.kind == GroundKind::FireCan && !u.destroyed && !u.offline() && same_side(r)
        })
        .map(|r| (r, approx(s16(units[r].x - g.x), s16(units[r].y - g.y))))
        .filter(|&(_, d)| d < FIRE_CAN_LINK)
        .min_by_key(|&(_, d)| d)
        .map(|(r, _)| r)
}

/// The way air defence unit `k` stands (rad, clockwise from north): each its own, spread by the
/// golden angle. A drone command center's rail points this way.
pub fn unit_heading(k: usize) -> f32 {
    (k as f32 * 2.399_963).rem_euclid(std::f32::consts::TAU)
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GroundUnit {
    pub kind: GroundKind,
    /// Map units (x east, y south).
    pub x: i32,
    pub y: i32,
    pub destroyed: bool,
    /// The Gun Dish holds the player (Shilka), or the crew sees him.
    pub tracking: bool,
    /// Where the guns or the launcher point: azimuth (radians clockwise from north) and
    /// elevation.
    pub aim_az: f32,
    pub aim_el: f32,
    /// Frames left of the burst being fired, and until the next one may start.
    pub burst: i32,
    pub cooldown: i32,
    /// A missile battery's launcher: missiles ready.
    #[serde(default)]
    pub rounds: i32,
    /// A vehicle's own position and the way its hull points (`x`, `y` are this rounded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fine: Option<Fine>,
    /// Destroyed without a wreck: left the world (a convoy that took its place hands over to
    /// the new garrison), its slot free for another unit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
    /// A campaign's air defence unit cut off from its supplies ([`CUT_POWER`], [`CUT_FUEL`]):
    /// with both cut it is offline.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub cut: u8,
}

/// [`GroundUnit::cut`]: its power plant is destroyed (slower to reload), its fuel depot is.
pub const CUT_POWER: u8 = 1;
pub const CUT_FUEL: u8 = 2;

fn is_zero(v: &u8) -> bool {
    *v == 0
}

/// A vehicle's position in metres (east, north; whole metres are too coarse and 32-bit floats
/// lose centimetres far out in a large theater) and its hull's heading (rad, clockwise from
/// north).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Fine {
    pub e: f64,
    pub n: f64,
    pub heading: f32,
}

impl GroundUnit {
    /// Without power and fuel: it cannot fire, track or be manned.
    pub fn offline(&self) -> bool {
        self.cut & (CUT_POWER | CUT_FUEL) == CUT_POWER | CUT_FUEL
    }

    /// Position in metres (east, north, up) on the rolling hills.
    pub fn metres_on(&self, hills: &crate::hills::Hills) -> [f64; 3] {
        let [e, n, z] = self.metres();
        [e, n, z + hills.height_m(e, n) as f64]
    }

    /// Position in metres (east, north, up) over the flat world.
    pub fn metres(&self) -> [f64; 3] {
        match self.fine {
            Some(f) => [f.e as f64, f.n as f64, 2.0],
            None => [self.x as f64 * M_PER_MAP, (0x8000 - self.y) as f64 * M_PER_MAP, 2.0],
        }
    }

    /// It stands where it was placed, in the middle of its map unit (it did not drive there).
    pub fn emplaced(&self) -> bool {
        self.fine.is_none_or(|f| {
            f.e == (self.x as f64 + 0.5) * M_PER_MAP
                && f.n == (0x8000 as f64 - self.y as f64 - 0.5) * M_PER_MAP
        })
    }

    /// Position in map units, between the units' grid.
    pub fn map_xy(&self) -> (f64, f64) {
        match self.fine {
            Some(f) => (f.e as f64 / M_PER_MAP, 0x8000 as f64 - f.n as f64 / M_PER_MAP),
            None => (self.x as f64, self.y as f64),
        }
    }

    /// Where it is drawn (map units, y south): one without a position of its own in the middle
    /// of its map unit.
    pub fn drawn_xy(&self) -> (f64, f64) {
        match self.fine {
            Some(_) => self.map_xy(),
            None => (self.x as f64 + 0.5, self.y as f64 + 0.5),
        }
    }
}

/// A shell in flight (metres, x east, y north, z up; m/s).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Shell {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    /// Frames left in flight; an S-60 shell bursts when they run out.
    pub ttl: i32,
    pub flak: bool,
    /// The pilot it was fired at.
    #[serde(default)]
    pub pilot: u8,
    /// A KS-19's 100 mm shell: a bigger burst.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub heavy: bool,
}

/// A pilot as the air defences see him this frame.
struct Track {
    k: usize,
    me: [f64; 3],
    vel: [f64; 3],
    p: crate::PlayerView,
    emv: i32,
    on_ground: bool,
    lockheed: bool,
    helicopter: bool,
    comanche: bool,
    /// A ground vehicle (the HMMWV): the guns and the armour fire at it on the ground, by eye
    /// ([`direct_fire`]).
    vehicle: bool,
    rcs: i32,
    low_level_ft: i32,
    aspect: Option<crate::radar::Pose>,
}

/// The pilot nearest map point (x, y) (index into `tracks`, which is not empty).
fn nearest_track(tracks: &[Track], x: i32, y: i32) -> usize {
    if tracks.len() == 1 {
        return 0;
    }
    (0..tracks.len())
        .min_by_key(|&n| approx(s16(tracks[n].p.mx - x), s16(tracks[n].p.my - y)))
        .expect("a pilot")
}

/// A crew spots a helicopter by eye at this share of the day's or night's visual range when
/// it is up against the sky, ...
const HELI_SIZE: f64 = 0.75;
/// ... at this share of that when it hugs the ground, ...
const HELI_LOW: f64 = 0.25;
/// ... growing to the full one at this height (ft above the ground).
const HELI_SKYLINE_FT: f64 = 500.0;
/// The RAH-66 is smaller still (and quieter).
const COMANCHE_SIZE: f64 = 0.6;
/// The crew hears a helicopter this close (m) whatever the light, the RAH-66 half as far.
const HELI_HEARD_M: f64 = 400.0;
/// Once spotted, a helicopter stays seen out to this many times the spotting range.
pub(crate) const HELI_KEEP: f64 = 1.5;

/// How far (m) a gun crew or a MANPADS team spots a helicopter by eye: `light_km` the visual
/// range in the light of the day or the night, `height_ft` the helicopter's height above the
/// ground, `haze_km` the weather's visibility (0: a classic clear sky) and `rain` a storm
/// overhead.
pub(crate) fn heli_spot_m(
    light_km: i32,
    height_ft: i32,
    comanche: bool,
    haze_km: i32,
    rain: bool,
) -> f64 {
    let sky = (height_ft.max(0) as f64 / HELI_SKYLINE_FT).min(1.0);
    let mut m = light_km as f64 * 1000.0 * HELI_SIZE * (HELI_LOW + (1.0 - HELI_LOW) * sky);
    let haze = if haze_km > 0 { haze_km.clamp(4, 40) } else { 40 };
    m *= 0.5 + 0.5 * haze as f64 / 40.0;
    if rain {
        m *= 0.5;
    }
    if comanche {
        m *= COMANCHE_SIZE;
    }
    m.max(if comanche { HELI_HEARD_M / 2.0 } else { HELI_HEARD_M })
}

/// How a gun or a fighting vehicle fires at a vehicle on the ground (the HMMWV), aimed by eye
/// over open sights: muzzle velocity (m/s), reach (m), rounds a burst (tracers, one in two
/// frames), seconds between bursts, aiming error (rad, one standard deviation, before the
/// difficulty's skill). The 23 mm and 57 mm air defence guns fire their own ways
/// (`update_aaa`); none for the units that never fire at a vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectFire {
    pub v0: f64,
    pub reach: f64,
    pub rounds: i32,
    pub pause: f64,
    pub sigma: f64,
}

pub fn direct_fire(kind: GroundKind) -> Option<DirectFire> {
    let f = |v0, reach, rounds, pause, sigma| Some(DirectFire { v0, reach, rounds, pause, sigma });
    match kind {
        // The air defence guns lowered on a ground target.
        GroundKind::Zsu => f(970.0, 2000.0, 0, 0.0, 0.0),
        GroundKind::S60 | GroundKind::Zsu572 => f(1000.0, 3000.0, 0, 0.0, 0.0),
        // The tanks' main guns: one round, aimed with their sights, a long reload.
        GroundKind::T90 | GroundKind::T72 => f(1700.0, 3000.0, 1, 7.0, 0.0012),
        GroundKind::T55 => f(1400.0, 2000.0, 1, 9.0, 0.0020),
        // The fighting vehicles' cannon and machine guns: short bursts.
        GroundKind::Bmp2 => f(970.0, 2000.0, 4, 2.5, 0.0040),
        GroundKind::Btr60 => f(1000.0, 1200.0, 6, 2.0, 0.0060),
        // A technical's heavy machine gun.
        GroundKind::Technical => f(840.0, 900.0, 6, 2.0, 0.0090),
        _ => None,
    }
}

/// A vehicle in the open is this many times as easily spotted by eye as a helicopter low
/// over the ground (`heli_spot_m`): the dust it raises, its size against the skyline.
const VEHICLE_SPOT: f64 = 1.3;

/// What the AAA does to the player in one frame.
const ZSU_HIT_RADIUS: f64 = 9.0;
const ZSU_HIT_CHANCE: i32 = 450; // per mille, per tracer passing within the radius
const FLAK_LETHAL: f64 = 14.0;
const FLAK_REACH: f64 = 40.0;
/// A KS-19's 100 mm burst: lethal and reaching this many times as far.
pub(crate) const HEAVY_FLAK: f64 = 1.5;
/// A bomb's or missile's blast kills a tank this close (map units, ~16 m), an infantry fighting
/// vehicle this close (~25 m).
const TANK_BLAST: f64 = 1.0;
const IFV_BLAST: f64 = 1.6;
/// How near (map units) a bomb or missile going off destroys a unit of `kind`.
fn blast_radius(kind: GroundKind) -> f64 {
    match kind {
        k if k.tank() => TANK_BLAST,
        k if k.carrier() => IFV_BLAST,
        GroundKind::AmmoDepot | GroundKind::FuelDepot => 3.0,
        GroundKind::Headquarters => 2.5,
        GroundKind::Farp => 3.0,
        GroundKind::PowerPlant => 4.0,
        GroundKind::DroneFactory | GroundKind::TankFactory => 4.5,
        _ => 4.0,
    }
}
/// Units and shells at most.
const MAX_UNITS: usize = 88;
const MAX_SHELLS: usize = 160;

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn len(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Smallest distance from the origin to the segment a .. a + d.
pub(crate) fn closest(a: [f64; 3], d: [f64; 3]) -> f64 {
    let k = (-dot(a, d) / dot(d, d).max(1e-9)).clamp(0.0, 1.0);
    len(add(a, mul(d, k)))
}

/// Unit vector from azimuth (clockwise from north) and elevation.
fn direction(az: f64, el: f64) -> [f64; 3] {
    [az.sin() * el.cos(), az.cos() * el.cos(), el.sin()]
}

/// Where to point a gun at `from` with shells of speed `v` to meet a target at `to` moving at
/// `vel`, gravity included: (azimuth, elevation, time of flight).
pub fn lead(from: [f64; 3], to: [f64; 3], vel: [f64; 3], v: f64) -> (f64, f64, f64) {
    let mut t = len(sub(to, from)) / v;
    let mut aim = to;
    for _ in 0..4 {
        let at = add(to, mul(vel, t));
        aim = add(at, [0.0, 0.0, 0.5 * G * t * t]);
        t = len(sub(at, from)) / v;
    }
    let d = sub(aim, from);
    (d[0].atan2(d[1]), d[2].atan2(d[0].hypot(d[1])), t)
}

/// [`lead`] as a heavy battery's director computes it: the fuse time is the shell's own over
/// the ground at the raised barrel's angle (the plain lead's straight-line time bursts the long
/// flights' shells short).
pub fn director_lead(from: [f64; 3], to: [f64; 3], vel: [f64; 3], v: f64) -> (f64, f64, f64) {
    let mut t = len(sub(to, from)) / v;
    let (mut az, mut el) = (0.0, 0.0);
    for _ in 0..6 {
        let d = sub(add(to, mul(vel, t)), from);
        let h = d[0].hypot(d[1]).max(1.0);
        az = d[0].atan2(d[1]);
        el = (d[2] + 0.5 * G * t * t).atan2(h);
        t = h / (v * el.cos().max(0.05));
    }
    (az, el, t)
}

impl Sim {
    pub fn units(&self) -> &[GroundUnit] {
        &self.units
    }

    /// The units (scenario tests place their own).
    pub fn units_mut(&mut self) -> &mut Vec<GroundUnit> {
        &mut self.units
    }

    /// The town at map point (`x`, `y`): the nearest whose disc holds it.
    pub fn town_at(&self, x: i32, y: i32) -> Option<crate::Town> {
        let towns = self.tiles.as_ref()?.towns.iter();
        towns
            .filter(|t| approx(t.x - x, t.y - y) <= t.r)
            .min_by_key(|t| approx(t.x - x, t.y - y))
            .copied()
    }

    /// Where the defenders of a place at (`x`, `y`) in a town stand: the ring round the town's
    /// edge (centre, inner and outer radius in map units).
    pub(crate) fn town_ring(&self, x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
        self.town_at(x, y).map(|t| {
            let lo = (t.r as f64 * TOWN_RING.0) as i32;
            (t.x, t.y, lo, ((t.r as f64 * TOWN_RING.1) as i32).max(lo + 1))
        })
    }

    pub fn aaa_shells(&self) -> &[Shell] {
        &self.aaa_shells
    }

    /// Shells came down here (nobody may take them: a dedicated server keeps the last few).
    pub(crate) fn shells_down(&mut self, down: Vec<([f64; 2], bool)>) {
        self.shell_impacts.extend(down);
        if self.shell_impacts.len() > 256 {
            self.shell_impacts.drain(..128);
        }
    }

    /// The shells that came down on the ground since the last call (metres east, north; flak
    /// or not).
    pub fn take_shell_impacts(&mut self) -> Vec<([f64; 2], bool)> {
        std::mem::take(&mut self.shell_impacts)
    }

    /// The player in metres (east, north, up) and his velocity (m/s), as the gunners see it:
    /// from how he moved over the last frames (the flight model covers more ground than its
    /// airspeed says, and the flight path is not the nose's direction).
    fn player_metres(&mut self) -> ([f64; 3], [f64; 3]) {
        let p = &self.pl.p;
        let pos = [p.wx as f64 * M_PER_WU, p.wy as f64 * M_PER_WU, p.alt as f64 * FT];
        let fs = self.fs.max(1) as f64;
        let vel = match self.pl.aaa_track {
            // A jump (a new start position) is not a velocity.
            Some((last, v)) if len(sub(pos, last)) * fs < 1500.0 => {
                add(mul(v, 0.7), mul(sub(pos, last), fs * 0.3))
            }
            _ => [0.0; 3],
        };
        self.pl.aaa_track = Some((pos, vel));
        (pos, vel)
    }

    /// [`DetectCtx`] of a pilot as the air defences see him.
    fn track_ctx(&self, t: &Track) -> DetectCtx<'_> {
        DetectCtx {
            px: t.p.mx,
            py: t.p.my,
            alt: t.p.alt,
            view_z: t.p.view_z,
            height: t.p.height,
            heading: t.p.heading,
            velocity: t.p.velocity,
            diff: self.diff,
            lockheed: t.lockheed,
            comanche: t.comanche,
            rcs: t.rcs,
            low_level_ft: t.low_level_ft,
            aspect: t.aspect,
            grid: &self.grid,
            span: self.span,
            relief: self.tiles.as_ref().map(|t| &t.relief),
            hills: self.tiles.as_ref().map(|t| &t.hills).filter(|h| !h.is_flat()),
        }
    }

    /// A random number from about -1 to 1, roughly normal.
    fn aaa_gauss(rng: &mut Rng) -> f64 {
        (0..3).map(|_| rng.random(1000) as f64 / 1000.0).sum::<f64>() * 1.15 - 1.73
    }

    /// Places the units (`Sim::with_options` with the option on).
    pub(crate) fn place_aaa(&mut self, m: &Mission) {
        let mut rng = Rng::new(m.rng.holdrand_exit ^ 0x5EAD_AAA0);
        let war = self.roe;
        let mut units = Vec::new();
        let water = self.water.clone();
        let span = self.span;
        let at = |units: &mut Vec<GroundUnit>, kind, spot: Option<(i32, i32, f64)>| {
            let Some((x, y, t)) = spot else { return };
            units.push(GroundUnit {
                kind,
                x,
                y,
                destroyed: false,
                tracking: false,
                aim_az: t as f32,
                aim_el: 0.3,
                burst: 0,
                cooldown: 0,
                rounds: 0,
                fine: None,
                gone: false,
                cut: 0,
            });
        };
        let around =
            |rng: &mut Rng, units: &mut Vec<GroundUnit>, x: i32, y: i32, kind, lo: i32, hi: i32| {
                at(units, kind, ring_spot(rng, &water, span, (x, y), lo, hi));
            };
        let hostile = |o: &GroundObject| o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) == 0;
        // The era's guns and MANPADS (all of them in the theater's own).
        let fielder = self.fielder(false);
        // An SA-9 or SA-13 by a place, `chance` times in four, in the eras that field one (no
        // draw otherwise: their placements stay as they were).
        let ir_sam = |rng: &mut Rng, units: &mut Vec<GroundUnit>, x: i32, y: i32, chance: i32| {
            if let Some(kind) = fielder.kind(ir_sam_vehicle(x, y))
                && rng.random(4) < chance
            {
                around(rng, units, x, y, kind, 20, 70);
            }
        };
        // Airfields: Shilkas, an SA-9 or SA-13 (always in a war), and in a war an S-60 battery
        // (2 to 4 guns around one spot).
        let (from, to) = (m.world.ground_unit_count as usize, self.objects.len() - self.placed);
        for &o in &self.objects[from.min(to)..to] {
            if o.flags & oflags::AIRFIELD == 0 || !hostile(&o) || (o.x, o.y) == (0, 0) {
                continue;
            }
            for _ in 0..1 + rng.random(war + 1) {
                around(&mut rng, &mut units, o.x, o.y, GroundKind::Zsu, 26, 90);
            }
            ir_sam(&mut rng, &mut units, o.x, o.y, if war > 0 { 4 } else { 2 });
            if war > 0 {
                let (bx, by) = (o.x + rng.random(120) - 60, o.y + rng.random(120) - 60);
                let kind = fielder.flak_battery(bx, by);
                for _ in 0..fielder.battery_guns(kind, 2 + rng.random(3)) {
                    around(&mut rng, &mut units, bx, by, kind, 3, 8);
                }
                if let Some(radar) = fielder.battery_director(kind) {
                    around(&mut rng, &mut units, bx, by, radar, 11, 16);
                }
            }
        }
        // The targets.
        for t in self.pl.targets {
            let Some(o) = usize::try_from(t.object).ok().and_then(|i| self.objects.get(i)) else {
                continue;
            };
            if (o.x, o.y) == (0, 0) || !hostile(o) {
                continue;
            }
            let (x, y) = (o.x, o.y);
            for _ in 0..1 + rng.random(war + 1) {
                around(&mut rng, &mut units, x, y, GroundKind::Zsu, 20, 70);
            }
            ir_sam(&mut rng, &mut units, x, y, 1 + war);
            if rng.random(3) < war {
                let (bx, by) = (x + rng.random(100) - 50, y + rng.random(100) - 50);
                let kind = fielder.flak_battery(bx, by);
                for _ in 0..fielder.battery_guns(kind, 2 + rng.random(2)) {
                    around(&mut rng, &mut units, bx, by, kind, 3, 8);
                }
                if let Some(radar) = fielder.battery_director(kind) {
                    around(&mut rng, &mut units, bx, by, radar, 11, 16);
                }
            }
        }
        // SAM sites (not the ships): every fourth has one close by against what comes in under
        // its radar.
        for o in self.objects.iter().take(from).skip(3) {
            if o.unit_type > 0
                && o.flags & oflags::SHIP == 0
                && hostile(o)
                && (o.x, o.y) != (0, 0)
            {
                ir_sam(&mut rng, &mut units, o.x, o.y, 1);
            }
        }
        // MANPADS in and around the towns (the other places of the world).
        for i in from..to {
            let o = self.objects[i];
            if o.flags & (oflags::AIRFIELD | oflags::SHIP) != 0
                || !hostile(&o)
                || (o.x, o.y) == (0, 0)
            {
                continue;
            }
            // Together in a sandbagged position on the town's edge.
            let (x, y, lo, hi) = self.town_ring(o.x, o.y).unwrap_or((o.x, o.y, 15, 80));
            let mut position = Positions::default();
            for _ in 0..rng.random(war + 2) {
                let spot = position.next(&mut rng, &water, span, (x, y), lo, hi);
                at(&mut units, GroundKind::Manpads, spot);
            }
            // A real town (not a lone place): now and then an SA-9 or SA-13 by its edge, in the
            // eras that field one (no draw otherwise).
            if self.town_ring(o.x, o.y).is_some()
                && let Some(kind) = fielder.kind(ir_sam_vehicle(x, y))
                && rng.random(2) == 0
            {
                around(&mut rng, &mut units, x, y, kind, lo, hi);
            }
        }
        // A single mission's choice of air defences: every other gun, or a second beside each
        // (twice as many at most).
        let mut most = MAX_UNITS;
        match m.settings.air_defences {
            stealth_mission::Amount::Low => {
                let mut k = 0;
                units.retain(|_| {
                    k += 1;
                    k % 2 == 1
                });
            }
            stealth_mission::Amount::High => {
                let extra: Vec<GroundUnit> = units
                    .iter()
                    .filter_map(|u| {
                        let (x, y, t) = ring_spot(&mut rng, &water, span, (u.x, u.y), 3, 12)?;
                        Some(GroundUnit { x, y, aim_az: t as f32, ..*u })
                    })
                    .collect();
                units.extend(extra);
                most = 2 * MAX_UNITS;
            }
            _ => {}
        }
        units.truncate(most);
        units.retain_mut(|u| fielder.kind(u.kind).map(|k| u.kind = k).is_some());
        // Each in a map cell of its own.
        for k in 1..units.len() {
            let (before, rest) = units.split_at_mut(k);
            let u = &mut rest[0];
            (u.x, u.y) = free_cell(before, &water, span, (u.x, u.y));
        }
        self.units = units;
        self.aaa_rng = Some(rng);
    }

    /// One frame of the air defences: aiming, firing, the shells and the MANPADS launches.
    /// Each unit goes for the nearest pilot in the world (one who ejected is no target).
    pub(crate) fn update_aaa(&mut self, present: &[usize]) {
        let hills = self.hills();
        let Some(mut rng) = self.aaa_rng else { return };
        let fs = self.fs.max(1);
        let dt = 1.0 / fs as f64;
        let aloft: Vec<usize> =
            present.iter().copied().filter(|&k| self.pilot_ref(k).eject == 0).collect();
        let tracks: Vec<Track> = aloft
            .iter()
            .map(|&k| {
                self.activate(k);
                let (me, vel) = self.player_metres();
                Track {
                    k,
                    me,
                    vel,
                    p: self.pl.p,
                    emv: self.pl.emv,
                    on_ground: self.pl.on_ground,
                    lockheed: self.pl.lockheed,
                    helicopter: self.pl.helicopter,
                    comanche: self.pl.comanche,
                    vehicle: self.pl.humvee,
                    rcs: self.pl.rcs(self.opts.campaign),
                    low_level_ft: self.pl.low_level_ft(),
                    aspect: self.pl.pose(self.opts.campaign),
                }
            })
            .collect();
        if tracks.is_empty() {
            return;
        }
        let mut units = std::mem::take(&mut self.units);
        self.aaa_pilot.resize(units.len(), tracks[0].k as u8);
        let vis_km = self.visual_range();
        let light_km = self.visual_light_km();
        let haze_km = if self.weather.any() { self.weather.vis_km } else { 0 };
        // Accuracy: one standard deviation (radians) with a radar track / laid by eye.
        let skill = 1.5 - 0.2 * self.diff as f64;
        let mut fired: Vec<Shell> = Vec::new();
        let mut manpads: Vec<usize> = Vec::new();
        let mut rwr: Vec<(usize, RwrTone)> = Vec::new();
        // A campaign's enemy guns fire what their magazines hold.
        let dry: Vec<bool> = (0..units.len()).map(|k| !self.gun_ready(k)).collect();
        let mut spent = vec![0; units.len()];
        // The KS-19 batteries' Fire Cans: each tracks the nearest pilot if he shows on its
        // scope (the track it lays its guns on), else scans (unless it tracks an AI aircraft
        // in a campaign).
        let mut on_scope: Vec<Option<usize>> = vec![None; units.len()];
        let ai_track = |k: usize| {
            self.campaign.as_ref().is_some_and(|c| c.aaa_target.get(k).is_some_and(Option::is_some))
        };
        for (i, u) in units.iter_mut().enumerate() {
            if u.kind != GroundKind::FireCan || u.destroyed || u.offline() || self.aaa_blue(i) {
                continue;
            }
            let n = nearest_track(&tracks, u.x, u.y);
            let t = &tracks[n];
            // A tracking radar: no blind cone overhead as the search radars' (`view_z` 0).
            let ctx = DetectCtx { view_z: 0, ..self.track_ctx(t) };
            let (score, _, _) = detect(u.x, u.y, 0, 1, Some(FIRE_CAN), &ctx);
            let lock = !t.on_ground && score + t.emv > 100;
            if lock && !u.tracking && !rwr.iter().any(|r| r.0 == t.k) {
                rwr.push((t.k, RwrTone::Scan));
            }
            u.tracking = lock;
            if lock {
                let d = sub(t.me, u.metres_on(&hills));
                u.aim_az = d[0].atan2(d[1]) as f32;
                u.aim_el = d[2].atan2(d[0].hypot(d[1])) as f32;
                on_scope[i] = Some(n);
            } else if !ai_track(i) {
                let az = u.aim_az as f64 + FIRE_CAN_SCAN * dt;
                u.aim_az = az.rem_euclid(std::f64::consts::TAU) as f32;
                u.aim_el = 0.05;
            }
        }
        // The pilot each KS-19 is laid on: its battery's Fire Can's track.
        let laid_on: Vec<Option<usize>> = (0..units.len())
            .map(|k| {
                if units[k].kind != GroundKind::Ks19 {
                    return None;
                }
                let blue = self.aaa_blue(k);
                fire_can_of(&units, k, |r| self.aaa_blue(r) == blue).and_then(|r| on_scope[r])
            })
            .collect();
        // A ground vehicle among the targets: the armour and the technicals fire at it too.
        let any_vehicle = tracks.iter().any(|t| t.vehicle);
        for (i, u) in units.iter_mut().enumerate() {
            // Only the classic guns fight the player (the friendly ones never do).
            // A supply convoy's technical fires at drones only (`campaign_guns`), and at a
            // vehicle on the ground as the enemy's armour does.
            let at_vehicles = any_vehicle && direct_fire(u.kind).is_some();
            if u.destroyed
                || u.offline()
                || self.aaa_blue(i)
                || (u.kind.unarmed() && !at_vehicles)
                || u.kind.blue_gun()
                || (u.kind == GroundKind::Technical && !at_vehicles)
            {
                continue;
            }
            if dry[i] && u.kind.magazine_gun() {
                u.burst = 0;
                continue;
            }
            u.cooldown = (u.cooldown - 1).max(0);
            // A KS-19 laid by its Fire Can fires at the radar's track.
            let laid = laid_on[i];
            let t = &tracks[laid.unwrap_or_else(|| nearest_track(&tracks, u.x, u.y))];
            self.aaa_pilot[i] = t.k as u8;
            let (me, vel, on_ground) = (t.me, t.vel, t.on_ground);
            let ctx = self.track_ctx(t);
            let from = u.metres_on(&hills);
            let d = sub(me, from);
            let dist = len(d);
            let (v0, reach, ceiling) = u.kind.gun();
            let range_km = approx(s16(t.p.mx - u.x), s16(t.p.my - u.y)) >> 6;
            // A vehicle on the ground: spotted by eye (as a helicopter low over the ground, if
            // a little more easily), in sight over the ground between, fired at directly.
            if t.vehicle {
                let Some(df) = direct_fire(u.kind) else {
                    u.burst = 0;
                    continue;
                };
                let rain = self.weather.has_storms() && self.weather.under_storm(u.x, u.y, 0);
                let spot = heli_spot_m(light_km, 0, false, haze_km, rain) * VEHICLE_SPOT;
                let flat = d[0].hypot(d[1]);
                let seen = flat < if u.tracking { spot * HELI_KEEP } else { spot }
                    && (!self.weather.any()
                        || self.weather.los_clear((u.x, u.y, 0), (t.p.mx, t.p.my, t.p.alt.max(0))))
                    && self.sight_from_ground(u.x, u.y, (t.p.mx, t.p.my, t.p.alt + 6));
                u.tracking = seen;
                if !seen || dist > df.reach {
                    u.burst = 0;
                    continue;
                }
                // The air defence guns fire as they do at aircraft (below); the rest here.
                if df.rounds > 0 {
                    let pilot = t.k as u8;
                    // Aimed at the middle of the vehicle, leading it.
                    let aim = add(me, [0.0, 0.0, 1.0]);
                    let (az, el, _) = lead(from, aim, vel, df.v0);
                    u.aim_az = az as f32;
                    u.aim_el = el as f32;
                    if u.burst == 0 && u.cooldown == 0 {
                        u.burst = df.rounds * 2;
                    }
                    if u.burst > 0 {
                        u.burst -= 1;
                        if u.burst == 0 {
                            let pause = (df.pause * fs as f64) as i32;
                            u.cooldown = pause + rng.random(pause.max(1));
                        }
                        if u.burst & 1 == 0 {
                            let sigma = df.sigma * skill;
                            let a = az + Self::aaa_gauss(&mut rng) * sigma;
                            let e = el + Self::aaa_gauss(&mut rng) * sigma;
                            fired.push(Shell {
                                pos: add(from, [0.0, 0.0, 2.0]),
                                vel: mul(direction(a, e), df.v0),
                                ttl: (df.reach * 1.3 / df.v0 * fs as f64) as i32,
                                flak: false,
                                pilot,
                                heavy: false,
                            });
                        }
                    }
                    continue;
                }
            }
            // A helicopter is a small sight, low against the trees and the hills: the crew
            // spots it much closer in than a jet, and keeps it a little further once it has it.
            let in_sight = if t.helicopter {
                let rain = self.weather.has_storms() && self.weather.under_storm(u.x, u.y, 0);
                let spot = heli_spot_m(light_km, t.p.height, t.comanche, haze_km, rain);
                d[0].hypot(d[1]) < if u.tracking { spot * HELI_KEEP } else { spot }
            } else {
                range_km < vis_km
            };
            let seen = in_sight
                && !on_ground
                && (!self.weather.any()
                    || self.weather.los_clear((u.x, u.y, 0), (t.p.mx, t.p.my, t.p.alt.max(0))))
                && self.sight_from_ground(u.x, u.y, (t.p.mx, t.p.my, t.p.alt));
            let radar = u.kind == GroundKind::Zsu && {
                let (score, _, _) = detect(u.x, u.y, 0, 1, Some(GUN_DISH), &ctx);
                score + t.emv > 100
            };
            if radar && !u.tracking && !rwr.iter().any(|r| r.0 == t.k) {
                rwr.push((t.k, RwrTone::Scan));
            }
            // (A vehicle the gun has in sight, `direct_fire`.)
            let vehicle = t.vehicle;
            if !vehicle {
                u.tracking = radar || seen || laid.is_some();
            }
            let engage = (vehicle && u.tracking)
                || (u.tracking && !on_ground && dist < reach && me[2] < ceiling && me[2] > 15.0);
            if !engage {
                u.burst = 0;
                continue;
            }
            let pilot = t.k as u8;
            let (az, el, t) = if u.kind == GroundKind::Manpads || u.kind.ir_vehicle() {
                (d[0].atan2(d[1]), d[2].atan2(d[0].hypot(d[1])), 0.0)
            } else {
                lead(from, me, vel, v0)
            };
            u.aim_az = az as f32;
            u.aim_el = el as f32;
            match u.kind {
                GroundKind::Manpads => {
                    if u.cooldown == 0 {
                        manpads.push(i);
                        u.cooldown = 60 * fs;
                    }
                }
                // Its four rounds a few seconds apart (`rounds` counts those fired), then it
                // loads four more.
                GroundKind::Sa9 | GroundKind::Sa13 => {
                    if u.cooldown == 0 {
                        manpads.push(i);
                        u.rounds += 1;
                        u.cooldown = if u.rounds >= IR_VEHICLE_ROUNDS {
                            u.rounds = 0;
                            IR_VEHICLE_RELOAD * fs
                        } else {
                            IR_VEHICLE_INTERVAL * fs
                        };
                    }
                }
                GroundKind::Zsu => {
                    if u.burst == 0 && u.cooldown == 0 {
                        u.burst = fs * 3 / 2 + rng.random(fs);
                    }
                    if u.burst > 0 {
                        u.burst -= 1;
                        if u.burst == 0 {
                            u.cooldown = fs * 2 + rng.random(fs * 2);
                        }
                        // One tracer (of the many rounds) every other frame.
                        if u.burst & 1 == 0 {
                            let sigma = if radar { 0.004 } else { 0.010 } * skill;
                            let a = az + Self::aaa_gauss(&mut rng) * sigma;
                            let e = el + Self::aaa_gauss(&mut rng) * sigma;
                            let muzzle = add(from, [0.0, 0.0, 1.5]);
                            spent[i] += crate::munitions::ZSU_ROUNDS;
                            fired.push(Shell {
                                pos: muzzle,
                                vel: mul(direction(a, e), v0),
                                ttl: (reach * 1.3 / v0 * fs as f64) as i32,
                                flak: false,
                                pilot,
                                heavy: false,
                            });
                        }
                    }
                }
                GroundKind::S60 => {
                    if u.cooldown == 0 {
                        u.cooldown = fs + rng.random(fs);
                        let sigma = 0.008 * skill;
                        let a = az + Self::aaa_gauss(&mut rng) * sigma;
                        let e = el + Self::aaa_gauss(&mut rng) * sigma;
                        // The fuse is set for the predicted time, a little off.
                        let fuse = t * (1.0 + Self::aaa_gauss(&mut rng) * 0.03);
                        spent[i] += crate::munitions::S60_ROUNDS;
                        fired.push(Shell {
                            pos: add(from, [0.0, 0.0, 1.5]),
                            vel: mul(direction(a, e), v0),
                            ttl: ((fuse * fs as f64) as i32).max(1),
                            flak: true,
                            pilot,
                            heavy: false,
                        });
                    }
                }
                GroundKind::Ks19 => {
                    // Some 15 rounds a minute from each gun, its fuse set by the battery's
                    // director on the Fire Can's track, else laid and set by eye.
                    let (az, el, t) = director_lead(from, me, vel, v0);
                    u.aim_az = az as f32;
                    u.aim_el = el as f32;
                    if u.cooldown == 0 {
                        u.cooldown = fs * 3 + rng.random(fs * 2);
                        let (aim, fuse_err) = if laid.is_some() { KS19_LAID } else { KS19_BY_EYE };
                        let sigma = aim * skill;
                        let a = az + Self::aaa_gauss(&mut rng) * sigma;
                        let e = el + Self::aaa_gauss(&mut rng) * sigma;
                        let fuse = t * (1.0 + Self::aaa_gauss(&mut rng) * fuse_err);
                        spent[i] += crate::munitions::S60_ROUNDS;
                        fired.push(Shell {
                            pos: add(from, [0.0, 0.0, 2.0]),
                            vel: mul(direction(a, e), v0),
                            ttl: ((fuse * fs as f64) as i32).max(1),
                            flak: true,
                            pilot,
                            heavy: true,
                        });
                    }
                }
                GroundKind::Zsu572 => {
                    // A pair: one shell from each barrel, the guns a little apart.
                    if u.cooldown == 0 {
                        u.cooldown = fs + rng.random(fs);
                        let sigma = 0.010 * skill;
                        let fuse = t * (1.0 + Self::aaa_gauss(&mut rng) * 0.03);
                        let side = [az.cos(), -az.sin(), 0.0];
                        for s in [-0.35, 0.35] {
                            let a = az + Self::aaa_gauss(&mut rng) * sigma;
                            let e = el + Self::aaa_gauss(&mut rng) * sigma;
                            spent[i] += crate::munitions::S60_ROUNDS;
                            fired.push(Shell {
                                pos: add(add(from, [0.0, 0.0, 2.2]), mul(side, s)),
                                vel: mul(direction(a, e), v0),
                                ttl: ((fuse * fs as f64) as i32).max(1),
                                flak: true,
                                pilot,
                                heavy: false,
                            });
                        }
                    }
                }
                GroundKind::PatriotLauncher
                | GroundKind::PatriotRadar
                | GroundKind::NasamsLauncher
                | GroundKind::NasamsRadar
                | GroundKind::Usv
                | GroundKind::Gepard
                | GroundKind::DroneCenter
                | GroundKind::T90
                | GroundKind::Leopard2
                | GroundKind::Bradley
                | GroundKind::Bmp2
                | GroundKind::IskanderTel
                | GroundKind::Fp7Launcher
                | GroundKind::FlamingoLauncher
                | GroundKind::CivTruck
                | GroundKind::ArmyTruck
                | GroundKind::Technical
                | GroundKind::AmmoDepot
                | GroundKind::FuelDepot
                | GroundKind::PowerPlant
                | GroundKind::DroneFactory
                | GroundKind::TankFactory
                | GroundKind::Headquarters
                | GroundKind::M163
                | GroundKind::HawkLauncher
                | GroundKind::HawkRadar
                | GroundKind::T55
                | GroundKind::Btr60
                | GroundKind::T72
                | GroundKind::M48
                | GroundKind::M113
                | GroundKind::FireCan
                | GroundKind::Chaparral
                | GroundKind::Sa8
                | GroundKind::Sa15
                | GroundKind::Burke
                | GroundKind::Destroyer
                | GroundKind::Frigate
                | GroundKind::MissileBoat
                | GroundKind::CargoShip
                | GroundKind::Tanker
                | GroundKind::SiteSa2
                | GroundKind::SiteSa3
                | GroundKind::SiteSa5
                | GroundKind::SiteSa6
                | GroundKind::SiteSa10
                | GroundKind::SiteSa11
                | GroundKind::SiteSa12
                | GroundKind::SiteSa17
                | GroundKind::SiteSa21
                | GroundKind::SiteSa22
                | GroundKind::SiteHawk
                | GroundKind::SamLauncher
                | GroundKind::Farp => {}
            }
        }
        self.units = units;
        for (k, n) in spent.into_iter().enumerate().filter(|&(_, n)| n > 0) {
            self.gun_fired(k, n);
        }
        for (k, tone) in rwr {
            self.activate(k);
            self.emit(SimEvent::Rwr(tone));
        }
        let room = MAX_SHELLS.saturating_sub(self.aaa_shells.len());
        fired.truncate(room);
        if self.record_shells {
            self.new_shells.extend_from_slice(&fired);
        }
        self.aaa_shells.extend(fired);
        for i in manpads {
            self.activate(self.aaa_pilot[i] as usize);
            self.launch_manpads(i);
        }

        // Shells: gravity, the pilot passing through a burst of tracers, timed bursts.
        let mut hits = vec![(0, 0); tracks.len()];
        let mut bursts = Vec::new();
        let mut shells = std::mem::take(&mut self.aaa_shells);
        let mut down = Vec::new();
        let terrain = self.terrain();
        shells.retain_mut(|s| {
            let n = tracks.iter().position(|t| t.k == s.pilot as usize);
            let (me, vel) = n.map_or(([f64::MAX; 3], [0.0; 3]), |n| (tracks[n].me, tracks[n].vel));
            let step = mul(s.vel, dt);
            let rel = sub(s.pos, me);
            let rel_step = sub(step, mul(vel, dt));
            let from = s.pos;
            s.pos = add(s.pos, step);
            s.vel[2] -= G * dt;
            s.ttl -= 1;
            if s.pos[2] < 0.0 || terrain.struck(from, s.pos) {
                down.push(([s.pos[0], s.pos[1]], s.flak));
                return false;
            }
            let near = if n.is_some() { closest(rel, rel_step) } else { f64::MAX };
            if !s.flak && near < ZSU_HIT_RADIUS && rng.random(1000) < ZSU_HIT_CHANCE {
                hits[n.unwrap_or(0)].0 += 1;
                return false;
            }
            let size = if s.heavy { HEAVY_FLAK } else { 1.0 };
            if s.flak && (s.ttl <= 0 || near < FLAK_LETHAL * size * 0.5) {
                let d = len(sub(s.pos, me));
                let x = (s.pos[0] / M_PER_MAP) as i32;
                let y = 0x8000 - (s.pos[1] / M_PER_MAP) as i32;
                let alt = (s.pos[2] / FT) as i32;
                bursts.push((n.map_or(0, |n| tracks[n].k), x, y, alt, s.heavy));
                let (lethal, reach) = (FLAK_LETHAL * size, FLAK_REACH * size);
                if d < lethal
                    || (d < reach
                        && rng.random(1000) < ((reach - d) / (reach - lethal) * 600.0) as i32)
                {
                    hits[n.unwrap_or(0)].1 += 1;
                }
                return false;
            }
            s.ttl > 0
        });
        self.aaa_shells = shells;
        self.aaa_rng = Some(rng);
        self.shells_down(down);
        for (k, x, y, alt, heavy) in bursts {
            self.activate(k);
            self.emit(SimEvent::Flak { x, y, alt, heavy });
        }
        for (n, &(hits, flak_hits)) in hits.iter().enumerate() {
            self.activate(tracks[n].k);
            for (n, id) in [(hits, "sim-hit-aaa"), (flak_hits, "sim-hit-flak")] {
                if n > 0 && !self.training() {
                    self.msg(text!(id));
                    self.player_hit(false);
                    self.emit(SimEvent::Explosion {
                        x: self.pl.p.mx,
                        y: self.pl.p.my,
                        alt: self.pl.p.view_z,
                        kind: -1,
                    });
                }
            }
        }
    }

    /// A MANPADS team fires an SA-14 (an SA-9 or SA-13 vehicle its own missile) if a missile
    /// slot is free (never one in flight).
    fn launch_manpads(&mut self, i: usize) {
        let u = self.units[i];
        let alt = self.hill_alt(u.x, u.y);
        let missile = u.kind.ir_vehicle_missile().unwrap_or_else(|| self.manpads_missile(false));
        self.launch_ir_from((u.x, u.y), alt, Launcher::Manpads(i), missile);
    }

    /// An SA-14 fired from map point `at` (`alt` the ground's altitude there) at the active
    /// pilot, if a missile slot is free: a MANPADS team's, a surfaced submarine's.
    pub(crate) fn launch_manpads_from(&mut self, at: (i32, i32), alt: i32, launcher: Launcher) {
        let missile = self.manpads_missile(false);
        self.launch_ir_from(at, alt, launcher, missile);
    }

    /// [`Sim::launch_manpads_from`] with infrared missile `missile`.
    fn launch_ir_from(&mut self, at: (i32, i32), alt: i32, launcher: Launcher, missile: i32) {
        let u = (at.0, at.1);
        let u = GroundUnit { x: u.0, y: u.1, ..Default::default() };
        if !self.may_launch(missile, (u.x, u.y, 0)) {
            return;
        }
        let Some(k) = (0..8).find(|&k| self.proj[k].ttl == 0) else { return };
        let brg = bearing(s16(self.pl.p.mx - u.x), s16(u.y - self.pl.p.my));
        let lock = self.missile(missile).lock_range as i32;
        self.proj[k] = Projectile {
            x: u.x,
            y: u.y,
            alt,
            speed: 1,
            heading: s16(brg),
            pitch: 0x2000,
            ttl: s16(lock * self.fs * 16),
            spec: missile,
            target: -1,
            launcher: MANPADS_LAUNCHER,
            ..Default::default()
        };
        if self.guided(missile) {
            let tgt = self.player_target();
            self.launch_flight_at(k, (u.x, u.y), tgt);
        }
        self.msg(text!("sim-missile-launch"));
        self.proj_pilot[k] = self.pl.id;
        self.pl.launches += 1;
        self.emit(SimEvent::MissileLaunched { slot: k, spec: missile, launcher });
    }

    /// Player bombs, missiles and gun rounds that went off on the ground this frame destroy the
    /// units nearby (gun rounds wear them down, [`crate::cannon`]).
    pub(crate) fn aaa_damage(&mut self) {
        let fine = (32 * ROUND_FINE) as f64;
        // Per blast: where, the round's punch and whether it kills tanks (None: a bomb's or a
        // missile's), who to credit.
        type Blast = (f64, f64, Option<(f64, bool)>, Option<u8>);
        let round = |sim: &Self, by: Option<u8>| {
            let p = by.and_then(|id| sim.pilot_by_id(id));
            Some(p.map_or((1.0, false), |p| (cannon::punch(p), cannon::anti_armour(p))))
        };
        let blasts: Vec<Blast> = self
            .events
            .iter()
            .zip(&self.event_credit)
            .filter_map(|(e, &by)| match *e {
                // In the middle of its map unit, as it is drawn and as the weapons aim.
                SimEvent::Explosion { x, y, alt, kind }
                    if alt < 60 && kind != -1 && kind != -16 =>
                {
                    Some((x as f64 + 0.5, y as f64 + 0.5, None, by))
                }
                SimEvent::RoundImpact { x, y, .. } => {
                    Some((x as f64 / fine, y as f64 / fine, round(self, by), by))
                }
                _ => None,
            })
            .collect();
        if blasts.is_empty() {
            return;
        }
        let Some(mut rng) = self.aaa_rng else { return };
        // (A site hit already takes its vehicle with it.)
        self.sync_carried();
        for k in 0..self.units.len() {
            let u = self.units[k];
            // (A ship is hit as its world object.)
            if u.destroyed || u.kind.ship() {
                continue;
            }
            let (ux, uy) = u.map_xy();
            let r = blast_radius(u.kind);
            for &(x, y, round, by) in &blasts {
                let d = (x - ux).hypot(y - uy);
                let destroyed = match round {
                    None => d < r,
                    // A gun round strikes only now and then, and takes a few strikes; with
                    // realistic damage one that came down on it strikes it.
                    Some((punch, anti)) => {
                        let tough = cannon::unit_toughness(u.kind, anti);
                        let struck = if self.opts.realistic_damage {
                            Self::round_struck_unit(&u, (x, y))
                        } else {
                            d < 1.0 && rng.random(cannon::STRIKE_ODDS) == 0
                        };
                        struck && tough.is_some_and(|t| self.wear_unit(k, cannon::wear(punch, t)))
                    }
                };
                if destroyed {
                    self.units[k].destroyed = true;
                    self.units[k].burst = 0;
                    if let Some(p) = by {
                        self.activate(p as usize);
                    }
                    self.msg(text!("sim-destroyed", target = u.kind.name()));
                    self.emit(SimEvent::Explosion { x: u.x, y: u.y, alt: 0, kind: 0x10 });
                    self.emit(SimEvent::AaaDestroyed { unit: k, by });
                    break;
                }
            }
        }
        self.aaa_rng = Some(rng);
    }

    /// A heavy bomb of the active pilot's going off on the ground at (x, y) (map units): its
    /// blast reaches `scale` times as far as an ordinary one's ([`Self::aaa_damage`], which
    /// takes the units nearer by).
    pub(crate) fn heavy_blast(&mut self, x: i32, y: i32, scale: f64) {
        for k in 0..self.units.len() {
            let u = self.units[k];
            if u.destroyed || u.gone || u.kind.ship() {
                continue;
            }
            let (ux, uy) = u.map_xy();
            // (The middle of the map unit it goes off in, as drawn.)
            let (bx, by) = (x as f64 + 0.5, y as f64 + 0.5);
            if (bx - ux).hypot(by - uy) >= blast_radius(u.kind) * scale {
                continue;
            }
            self.units[k].destroyed = true;
            self.units[k].burst = 0;
            let blue = self.aaa_blue(k);
            self.msg(text!("sim-destroyed", target = u.kind.name_on(blue)));
            self.emit(SimEvent::AaaDestroyed { unit: k, by: self.credit });
        }
    }

    /// The guns' radars for the radar warning receiver (range km, bearing from the player): the
    /// ZSU-23-4's Gun Dish, the KS-19 battery's Fire Can.
    pub(crate) fn aaa_emitters(&self, out: &mut Vec<Emitter>) {
        let (px, py) = (self.pl.p.mx, self.pl.p.my);
        // Tracking radars: their dish follows the aircraft overhead, no blind cone there as
        // the search radars' (`view_z` 0), else the HARM display loses a gun firing from below.
        let ctx = DetectCtx { view_z: 0, ..self.detect_ctx() };
        for (i, u) in self.units.iter().enumerate() {
            let (threat, lock_range) = match u.kind {
                GroundKind::Zsu => (GUN_DISH, 3),
                GroundKind::FireCan => (FIRE_CAN, (KS19_REACH / 1000.0) as i32),
                _ => continue,
            };
            if u.destroyed || u.offline() || self.aaa_blue(i) {
                continue;
            }
            let range = approx(s16(px - u.x), s16(py - u.y)) >> 6;
            if range >= threat.0 {
                continue;
            }
            // A Fire Can's guns fire on its track.
            let launch = if u.kind == GroundKind::FireCan {
                u.tracking
                    && self.units.iter().enumerate().any(|(k, g)| {
                        g.kind == GroundKind::Ks19
                            && g.tracking
                            && !g.destroyed
                            && approx(s16(g.x - u.x), s16(g.y - u.y)) < FIRE_CAN_LINK
                            && fire_can_of(&self.units, k, |r| self.aaa_blue(r) == self.aaa_blue(k))
                                == Some(i)
                    })
            } else {
                u.burst > 0
            };
            out.push(Emitter {
                source: EmitterSource::Gun(i),
                x: u.x,
                y: u.y,
                alt: 0,
                radar_type: 0,
                range,
                bearing: bearing(s16(u.x - px), s16(py - u.y)),
                lock_range,
                painted: u.tracking,
                tracking: u.tracking,
                launch,
                priority: 8
                    + if launch { 300 } else { 0 }
                    + if u.tracking { 120 } else { 0 }
                    + if range < 3 { 60 } else { 0 }
                    + (threat.0 - range) / 4,
                signal: detect(u.x, u.y, 0, 1, Some(threat), &ctx).0.max(0),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_one_flak_battery_in_three_has_zsu572s() {
        let n = (0..60)
            .flat_map(|x| (0..60).map(move |y| (x * 97 + 40, y * 131 + 40)))
            .filter(|&(x, y)| flak_battery(x, y) == GroundKind::Zsu572)
            .count();
        assert!((1000..1400).contains(&n), "{n} of 3600");
    }

    #[test]
    fn lead_meets_a_crossing_target() {
        // A target 2 km north at 300 m flying east at 200 m/s: the shell meets it.
        let from = [0.0, 0.0, 0.0];
        let to = [0.0, 2000.0, 300.0];
        let vel = [200.0, 0.0, 0.0];
        let (az, el, t) = lead(from, to, vel, 970.0);
        let mut p = from;
        let mut v = mul(direction(az, el), 970.0);
        let dt = 0.001;
        let mut best = f64::MAX;
        let mut tt = 0.0;
        while tt < t * 1.5 {
            p = add(p, mul(v, dt));
            v[2] -= G * dt;
            tt += dt;
            best = best.min(len(sub(p, add(to, mul(vel, tt)))));
        }
        assert!(best < 2.0, "missed by {best} m");
        assert!(az > 0.0 && t > 2.0 && t < 2.3);
    }

    /// The heavy battery's director: at a high, far target the shell is where the target is
    /// when its fuse runs out (the plain lead's fuse bursts it short there).
    #[test]
    fn director_lead_bursts_at_a_far_high_target() {
        let from = [0.0, 0.0, 0.0];
        let to = [0.0, 6000.0, 3000.0];
        let vel = [230.0, 0.0, 0.0];
        let miss = |(az, el, t): (f64, f64, f64)| {
            let mut p = from;
            let mut v = mul(direction(az, el), 1000.0);
            let dt = 0.001;
            for _ in 0..(t / dt).round() as usize {
                p = add(p, mul(v, dt));
                v[2] -= G * dt;
            }
            len(sub(p, add(to, mul(vel, t))))
        };
        let director = miss(director_lead(from, to, vel, 1000.0));
        let plain = miss(lead(from, to, vel, 1000.0));
        assert!(director < 5.0, "director missed by {director:.1} m");
        assert!(plain > 50.0, "plain lead missed by {plain:.1} m");
    }

    #[test]
    fn helicopters_are_spotted_close_in_when_low() {
        let spot = |h, c, haze, rain| heli_spot_m(8, h, c, haze, rain);
        // By day a low helicopter is spotted inside a Shilka's reach, one up high far out.
        assert_eq!(spot(0, false, 0, false), 1500.0);
        assert_eq!(spot(800, false, 0, false), 6000.0);
        assert!(spot(250, false, 0, false) > spot(50, false, 0, false));
        // The RAH-66 closer, the night, the haze and the rain closer still.
        assert_eq!(spot(0, true, 0, false), 900.0);
        assert!(heli_spot_m(4, 0, false, 0, false) < spot(0, false, 0, false));
        assert!(spot(0, false, 8, false) < spot(0, false, 40, false));
        assert!(spot(0, false, 0, true) < spot(0, false, 0, false));
        // Close in it is heard.
        assert_eq!(heli_spot_m(2, 0, true, 8, true), HELI_HEARD_M / 2.0);
    }

    #[test]
    fn closest_approach() {
        assert!((closest([-5.0, 3.0, 0.0], [10.0, 0.0, 0.0]) - 3.0).abs() < 1e-9);
        assert!((closest([5.0, 0.0, 0.0], [10.0, 0.0, 0.0]) - 5.0).abs() < 1e-9);
    }
}
