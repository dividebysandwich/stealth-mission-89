//! The campaign's state: who owns what, the mission board, the insertions in progress and the
//! players' sorties. Everything here is plain data (saved as JSON, and what a coop host would
//! send its clients).

use serde::{Deserialize, Serialize};
use stealth_i18n::{Text, text};
use stealth_mission::world::{MissionWorld, flags};
use stealth_mission::{Era, Years};

use crate::rng::Rng;
use crate::tuning::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    Blue,
    Red,
    Neutral,
}

impl Side {
    pub fn enemy(self) -> Side {
        match self {
            Side::Blue => Side::Red,
            Side::Red => Side::Blue,
            Side::Neutral => Side::Neutral,
        }
    }
}

/// A player of the campaign (0 = the local player; coop players get the next ones).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

/// The aircraft a sortie is flown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Aircraft {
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
    /// The AC-130 gunship: flown by players only, on close air support away from the SAMs.
    AC130,
    /// The AH-64 Apache: an attack helicopter with a gunner's seat (multi-crew).
    AH64,
    /// The MH-60R Seahawk: the anti-submarine helicopter, from the carriers, with a sensor
    /// operator's console (multi-crew).
    MH60R,
    /// The F/A-18E Super Hornet: the carriers' multirole jet, stores on its wings.
    FA18E,
    /// The EA-18G Growler: the Super Hornet's jamming two-seater, an electronic warfare
    /// officer's seat behind the pilot (multi-crew).
    EA18G,
    /// The A-6C Intruder: the carriers' all-weather attack aircraft, stores on its wings.
    A6,
    /// The F-14B Tomcat: the carriers' long-range fighter with its swing wings, the Phoenix
    /// and, as the "Bombcat", the LANTIRN pod and bombs.
    F14,
    /// The F-111F Aardvark: the long-range swing-wing strike aircraft, low and fast under the
    /// radars behind its terrain following radar, the Pave Tack pod in its bay.
    F111,
    /// The F-4E Phantom II: the fighter-bomber of the Vietnam era, the cannon in its nose,
    /// Sparrows under its belly and a weapon systems officer's seat behind the pilot.
    F4E,
    /// The F-15E Strike Eagle: the dual-role fighter with its weapon systems officer, bombs in
    /// rows along its conformal tanks, the LANTIRN pods under its intakes.
    F15E,
    /// The F-35C Lightning II: the carriers' stealth fighter, its weapons in two bays (on wing
    /// pylons it gives up its small radar return), the panoramic touchscreen display.
    F35C,
    /// The Rafale: the French omnirole canard delta, its MICAs and Hammers on fourteen
    /// stations, its touchscreen displays.
    Rafale,
    /// The Eurofighter Typhoon: the European canard delta fighter, its Meteors and ASRAAMs on
    /// thirteen stations.
    Typhoon,
}

impl Aircraft {
    /// Years the type (its family: the Cobra for the AH-1Z, the AV-8A for the AV-8B) is in
    /// service, for the eras (`stealth_mission::Era`).
    pub fn years(self) -> Years {
        use Aircraft::*;
        match self {
            F117 => Years::between(1983, 2008),
            F16 => Years::since(1978),
            UH60 => Years::since(1979),
            AH1Z => Years::since(1967),
            Tornado => Years::since(1980),
            A10 => Years::since(1977),
            RAH66 => Years::since(1996),
            AV8B => Years::since(1971),
            OH58 => Years::since(1969),
            CH47 => Years::since(1962),
            F22 => Years::since(2005),
            C5 => Years::since(1970),
            AC130 => Years::since(1967),
            AH64 => Years::since(1986),
            MH60R => Years::since(1984),
            FA18E => Years::since(1999),
            EA18G => Years::since(2009),
            A6 => Years::between(1963, 1997),
            F14 => Years::between(1974, 2006),
            F111 => Years::between(1967, 1998),
            F4E => Years::since(1960),
            F15E => Years::since(1988),
            F35C => Years::since(2019),
            Rafale => Years::since(2006),
            Typhoon => Years::since(2003),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Aircraft::F117 => "F-117A",
            Aircraft::F16 => "F-16",
            Aircraft::UH60 => "UH-60",
            Aircraft::AH1Z => "AH-1Z",
            Aircraft::Tornado => "Tornado",
            Aircraft::A10 => "A-10",
            Aircraft::RAH66 => "RAH-66",
            Aircraft::AV8B => "AV-8B",
            Aircraft::OH58 => "OH-58D",
            Aircraft::CH47 => "CH-47",
            Aircraft::F22 => "F-22A",
            Aircraft::C5 => "C-5",
            Aircraft::AC130 => "AC-130",
            Aircraft::AH64 => "AH-64D",
            Aircraft::MH60R => "MH-60R",
            Aircraft::FA18E => "F/A-18E",
            Aircraft::EA18G => "EA-18G",
            Aircraft::A6 => "A-6C",
            Aircraft::F14 => "F-14B",
            Aircraft::F111 => "F-111F",
            Aircraft::F4E => "F-4E",
            Aircraft::F15E => "F-15E",
            Aircraft::F35C => "F-35C",
            Aircraft::Rafale => "Rafale",
            Aircraft::Typhoon => "Typhoon",
        }
    }

    pub fn helicopter(self) -> bool {
        matches!(
            self,
            Aircraft::UH60
                | Aircraft::AH1Z
                | Aircraft::RAH66
                | Aircraft::OH58
                | Aircraft::CH47
                | Aircraft::AH64
                | Aircraft::MH60R
        )
    }

    /// The troop helicopter: flies insertions and picks downed pilots up.
    pub fn transport(self) -> bool {
        self == Aircraft::UH60
    }

    /// The helicopters that sling cargo: fly resupply and logistics (the CH-47 nothing else).
    pub fn cargo(self) -> bool {
        matches!(self, Aircraft::UH60 | Aircraft::CH47)
    }

    /// It has a gunner's seat another player can sit in (multi-crew): the AC-130's console,
    /// the AH-64's front cockpit, the OH-58D's left seat, the RAH-66's rear one.
    pub fn gunner_seat(self) -> bool {
        matches!(
            self,
            Aircraft::AC130
                | Aircraft::AH64
                | Aircraft::OH58
                | Aircraft::RAH66
                | Aircraft::MH60R
                | Aircraft::EA18G
                | Aircraft::A6
                | Aircraft::F14
                | Aircraft::Tornado
                | Aircraft::F111
                | Aircraft::F4E
                | Aircraft::F15E
        )
    }

    /// The cargo jet: flies the munitions between the airbases and nothing else.
    pub fn airlifter(self) -> bool {
        self == Aircraft::C5
    }

    /// The side-firing gunship: close air support only, never flown by the AI.
    pub fn spectre(self) -> bool {
        self == Aircraft::AC130
    }
}

/// Object index into the theater's world objects (stable for a theater).
pub type ObjectId = u16;
/// Index into [`CampaignState::places`].
pub type PlaceId = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SiteKind {
    Airfield,
    Carrier,
    City,
    /// SAM site or radar (a ground unit with a radar type).
    Sam,
    Ship,
    /// A forward arming and refuelling point: a helicopter base near the front, held by
    /// whoever holds its place (the nearest friendly one at the start). Not a place's member, and
    /// not an airfield to anything that counts, stocks, strikes or captures those.
    Farp,
}

/// One world object the campaign tracks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub object: ObjectId,
    pub name: String,
    /// Map units (x east, y south).
    pub x: i32,
    pub y: i32,
    pub kind: SiteKind,
    /// Radar type (SAM sites, ships).
    pub unit_type: i16,
    /// The place it belongs to (cities and airfields; SAM sites near one).
    pub place: Option<PlaceId>,
    /// Owner of a site without a place (ships, carriers, lone SAM sites).
    pub side: Side,
    /// Campaign time it was destroyed (None: intact).
    pub destroyed_at: Option<f64>,
    /// Removed for good (the defences of a captured place).
    pub removed: bool,
    /// When a repair crew started on it (None: none at work).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair_from: Option<f64>,
    /// Times destroyed lately (each takes longer to repair), and when last repaired.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hits: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repaired_at: Option<f64>,
    /// An airfield destroyed: how much longer (s) its repair takes for what else hit its
    /// runway (`RUNWAY_BOMB` and the others).
    #[serde(default, skip_serializing_if = "no_damage")]
    pub damage: f64,
    /// A friendly aircraft has detected it (its radar on an RWR, recon photos): the briefings
    /// show it while it lives.
    #[serde(default)]
    pub spotted: bool,
}

impl Site {
    pub fn alive(&self) -> bool {
        self.destroyed_at.is_none() && !self.removed
    }

    /// How long its repair takes: longer the more often it was destroyed lately, and the worse
    /// its runway was bombed.
    pub fn repair_time(&self) -> f64 {
        let base = if self.kind == SiteKind::Airfield { REPAIR_AIRFIELD } else { REPAIR_SITE };
        let slow = REPAIR_SLOWDOWN.powi(self.hits.saturating_sub(1) as i32);
        base * slow.min(REPAIR_SLOWDOWN_MAX) + self.damage
    }

    /// How badly its runway was bombed: 1 closed by a single bomb, up to 3. What its repair
    /// costs and how long the raids are held back go by it.
    pub fn runway_damage(&self) -> f64 {
        1.0 + self.damage / REPAIR_AIRFIELD
    }
}

fn no_damage(v: &f64) -> bool {
    *v == 0.0
}

pub(crate) fn is_zero(v: &u8) -> bool {
    *v == 0
}

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// The armour reserve a campaign starts with (an older save: its reserve as it is now).
fn armour_start() -> [f64; 2] {
    [ARMOUR_RESERVE_START; 2]
}

/// A city and its airfield (same name, close together): what the sides fight over.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub owner: Side,
    /// Cities and airfields of the place.
    pub members: Vec<ObjectId>,
    pub airfield: Option<ObjectId>,
    /// SAM sites and radars defending it.
    pub defences: Vec<ObjectId>,
    /// Recon intelligence valid until then (campaign time).
    pub intel_until: Option<f64>,
    /// When the other side last destroyed one of its sites: its owner's patrols guard it for
    /// a while (`PRESSURE_MEMORY`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub struck_at: Option<f64>,
    /// Its guns and MANPADS teams destroyed and not replaced yet, and when the next one is
    /// replaced.
    #[serde(default)]
    pub guns_lost: u8,
    #[serde(default)]
    pub guns_repair_at: Option<f64>,
    /// The same for its garrison's armour.
    #[serde(default)]
    pub armour_lost: u8,
    #[serde(default)]
    pub armour_repair_at: Option<f64>,
    /// The other side's recon of it, valid until then (an enemy reconnaissance flight looked
    /// at a friendly place: its strikes may follow).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_intel_until: Option<f64>,
    /// When it last changed hands (campaign time): the map marks it taken or lost for a while.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_at: Option<f64>,
    /// When the other side's aircraft last destroyed one of its units, and how many they
    /// destroyed in a row, each within `PRESSURE_MEMORY` of the last: its owner sends air
    /// cover and builds air defences there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air_struck_at: Option<f64>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub air_hits: u8,
}

impl Place {
    pub fn intel(&self, now: f64) -> bool {
        self.intel_until.is_some_and(|t| t > now)
    }

    /// The enemy's recon of a friendly place is still good.
    pub fn red_intel(&self, now: f64) -> bool {
        self.red_intel_until.is_some_and(|t| t > now)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MissionKind {
    Recon,
    Sead,
    Cap,
    Cas,
    AntiShip,
    Strike,
    Escort,
    Insertion,
    /// Stop an enemy insertion.
    Intercept,
    /// Defend an airfield against an enemy raid.
    Defend,
    /// Strike the enemy's rear: a city (its war materiel) or an airfield.
    Interdiction,
    /// Cover the rescue of a pilot down in enemy territory.
    Csar,
    /// Shoot down the enemy's AWACS while it is up.
    Awacs,
    /// Fly a new stockpile to a friendly air defence unit (a player at its console asked for
    /// it).
    Resupply,
    /// Fly a load of cargo to the helipad of a new air defence site a player designated.
    Logistics,
    /// Fly a cargo run of munitions from the production base to a base out of them, in the
    /// cargo jet (instead of the AI's).
    Airlift,
    /// Hunt the enemy submarine reported closing on a friendly carrier group (the MH-60R).
    Asw,
    /// Stop a swarm of unmanned attack boats racing in at a friendly carrier group.
    FleetDefence,
}

impl MissionKind {
    pub fn name(self) -> &'static str {
        match self {
            MissionKind::Recon => "RECON",
            MissionKind::Sead => "SEAD",
            MissionKind::Cap => "CAP",
            MissionKind::Cas => "CAS",
            MissionKind::AntiShip => "ANTI-SHIP",
            MissionKind::Strike => "STRIKE",
            MissionKind::Escort => "ESCORT",
            MissionKind::Insertion => "INSERTION",
            MissionKind::Intercept => "INTERCEPT",
            MissionKind::Defend => "DEFEND",
            MissionKind::Interdiction => "INTERDICT",
            MissionKind::Csar => "CSAR",
            MissionKind::Awacs => "AWACS",
            MissionKind::Resupply => "RESUPPLY",
            MissionKind::Logistics => "LOGISTICS",
            MissionKind::Airlift => "AIRLIFT",
            MissionKind::Asw => "ASW",
            MissionKind::FleetDefence => "FLEET-DEF",
        }
    }

    /// Flown by the AI when ordered (the player may also fly it, in the helicopter).
    pub fn ai_flown(self) -> bool {
        self == MissionKind::Insertion
    }

    /// Who may fly it: insertions only the troop helicopter, resupply and logistics only the
    /// cargo helicopters, which fly nothing but them and (the troop helicopter) rescues (it
    /// picks the pilot up, the others cover it). The gunship flies the rest.
    pub fn flyable_by(self, aircraft: Aircraft) -> bool {
        if self == MissionKind::Airlift {
            return aircraft.airlifter();
        }
        // The cargo jet also drops paratroopers to take a place.
        if aircraft.airlifter() {
            return self == MissionKind::Insertion;
        }
        if aircraft.spectre() {
            return matches!(self, MissionKind::Cas | MissionKind::FleetDefence);
        }
        // The Seahawk hunts submarines, and nothing else does (it also fights attack boats
        // with its Hellfires).
        if aircraft == Aircraft::MH60R {
            return matches!(self, MissionKind::Asw | MissionKind::FleetDefence);
        }
        if self == MissionKind::Asw {
            return false;
        }
        match self {
            // The UH-60 lands its troops; the CH-47 lands them or drops paratroopers.
            MissionKind::Insertion => aircraft.transport() || aircraft == Aircraft::CH47,
            MissionKind::Resupply | MissionKind::Logistics => aircraft.cargo(),
            MissionKind::Csar => aircraft != Aircraft::CH47,
            _ => !aircraft.cargo(),
        }
    }

    /// The aircraft made for it, best first (`CampaignState::fragged_aircraft` picks the
    /// briefing's; the player may change to any other that may fly it). Deep strikes and the enemy's air defences are for the jets
    /// (low-level interdiction the Tornado's, close support the A-10's and the AV-8B's), the
    /// air-to-air missions for the F-16, rescues for the UH-60 that picks the pilot up, work close
    /// to the front for the gunships and the OH-58D scout.
    pub fn suited(self) -> &'static [Aircraft] {
        use Aircraft::*;
        match self {
            MissionKind::Recon | MissionKind::Strike => &[
                F117, F16, Tornado, A10, AV8B, F22, FA18E, F14, F111, F4E, F15E, F35C, Rafale,
                Typhoon,
            ],
            MissionKind::AntiShip => &[F117, F16, Tornado, F22, FA18E, A6, F4E, F15E, F35C, Rafale],
            MissionKind::Interdiction => &[
                F117, Tornado, F111, F16, A10, F22, FA18E, A6, F14, F4E, F15E, F35C, Rafale,
                Typhoon,
            ],
            MissionKind::Sead => &[F16, EA18G, Tornado, F117, F22, FA18E, A6, F4E, F35C, Rafale],
            MissionKind::Cap | MissionKind::Defend | MissionKind::Awacs => {
                &[F16, F22, FA18E, F14, F4E, F15E, F35C, Rafale, Typhoon]
            }
            MissionKind::Intercept => {
                &[F16, F22, FA18E, F14, F4E, F15E, F35C, Rafale, Typhoon, AH1Z, AH64, RAH66, OH58]
            }
            MissionKind::Cas => &[
                A10, AV8B, AH64, AH1Z, RAH66, OH58, F16, FA18E, Tornado, F117, A6, F4E, F15E, F35C,
                Rafale, Typhoon,
            ],
            MissionKind::Escort => &[
                AH1Z, AH64, RAH66, OH58, AV8B, F16, F22, FA18E, EA18G, A10, F14, F4E, F15E, F35C,
                Rafale, Typhoon,
            ],
            MissionKind::Insertion => &[UH60, CH47, C5],
            MissionKind::Csar => &[UH60],
            MissionKind::Resupply | MissionKind::Logistics => &[UH60, CH47],
            MissionKind::Airlift => &[C5],
            MissionKind::Asw => &[MH60R],
            MissionKind::FleetDefence => &[AH64, AH1Z, MH60R, OH58, RAH66, AC130, A10, FA18E, AV8B],
        }
    }

    /// Why an aircraft may not fly it.
    pub fn not_flyable(self, aircraft: Aircraft) -> Text {
        if aircraft.airlifter() {
            text!("ce-c5-only")
        } else if aircraft.spectre() {
            text!("ce-ac130-only")
        } else if self == MissionKind::Airlift {
            text!("ce-airlift-c5")
        } else if aircraft == Aircraft::MH60R {
            text!("ce-mh60r-only")
        } else if self == MissionKind::Asw {
            text!("ce-asw-mh60r")
        } else if aircraft == Aircraft::CH47 {
            text!("ce-ch47-only")
        } else if aircraft.transport() {
            text!("ce-uh60-only")
        } else if self == MissionKind::Resupply {
            text!("ce-resupply-uh60")
        } else if self == MissionKind::Logistics {
            text!("ce-logistics-uh60")
        } else {
            text!("ce-insertion-uh60")
        }
    }

    /// Points for achieving the objective.
    pub fn points(self) -> i32 {
        match self {
            MissionKind::Recon
            | MissionKind::Cap
            | MissionKind::Resupply
            | MissionKind::Logistics
            | MissionKind::Airlift => 100,
            MissionKind::Cas | MissionKind::Escort => 120,
            MissionKind::Sead
            | MissionKind::Strike
            | MissionKind::AntiShip
            | MissionKind::Intercept
            | MissionKind::Defend
            | MissionKind::Csar
            | MissionKind::Insertion
            | MissionKind::Asw
            | MissionKind::FleetDefence => 150,
            MissionKind::Interdiction => 200,
            MissionKind::Awacs => 250,
        }
    }
}

/// What a mission asks for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Objective {
    /// Photograph the place (its main object).
    Recon {
        place: PlaceId,
        object: ObjectId,
    },
    /// Destroy the place's SAM sites and radars.
    Sead {
        place: PlaceId,
        sites: Vec<ObjectId>,
    },
    /// Destroy the guns and launchers around the place (AAA unit indices).
    Cas {
        place: PlaceId,
        aaa: Vec<u32>,
    },
    /// Destroy the airfield (no more enemy aircraft from it until it is repaired).
    Strike {
        place: PlaceId,
        airfield: ObjectId,
    },
    AntiShip {
        ship: ObjectId,
    },
    /// Sink the submarine closing on this friendly carrier's group.
    Asw {
        carrier: ObjectId,
    },
    /// Sink the attack boats racing in at this friendly carrier's group before one reaches a
    /// ship.
    FleetDefence {
        carrier: ObjectId,
    },
    /// Sink the submarine slipping out past the line between these two friendly bases (a
    /// narrow sea's: `stealth_mission::asw::BARRIERS`).
    Barrier {
        a: ObjectId,
        b: ObjectId,
    },
    /// Hold the air over a point.
    Cap {
        x: i32,
        y: i32,
    },
    /// Cover an insertion.
    Escort {
        insertion: u32,
    },
    /// Send helicopters with troops to take the place.
    Insertion {
        place: PlaceId,
    },
    /// Shoot down the enemy's insertion helicopters before they land.
    Intercept {
        insertion: u32,
    },
    /// Keep the enemy's strike aircraft off the airfield.
    Defend {
        raid: u32,
    },
    /// Destroy a city of the enemy's rear (its war materiel).
    Interdict {
        place: PlaceId,
        object: ObjectId,
    },
    /// Hold the air over a downed pilot while the helicopter picks him up.
    Rescue {
        downed: u32,
    },
    /// Shoot down the AWACS (campaign tag).
    Awacs {
        tag: u32,
    },
    /// Destroy an enemy forward battery's guns (AAA unit indices).
    Battery {
        battery: u32,
        aaa: Vec<u32>,
    },
    /// Destroy an enemy armour column on its way (its vehicles' unit indices).
    Armour {
        convoy: u32,
        aaa: Vec<u32>,
    },
    /// Clear the way for a friendly armour column: destroy the garrison, guns and armour of
    /// the place it attacks (unit indices).
    Support {
        convoy: u32,
        place: PlaceId,
        aaa: Vec<u32>,
    },
    /// Hover with a new stockpile at a friendly air defence unit (a [`SupplyRequest`]).
    Resupply {
        request: u32,
    },
    /// Land one load of cargo on the helipad of a new air defence site (a [`Deployment`]; its
    /// loads are numbered).
    Logistics {
        site: u32,
        leg: u8,
    },
    /// Shoot down the other side's cargo aircraft (campaign tag) before it lands: its load of
    /// munitions is lost.
    Cargo {
        tag: u32,
    },
    /// Fly the side's own cargo run (its id) in the cargo jet: take off from its production
    /// base, land its load at the base it is for.
    Airlift {
        run: u32,
    },
    /// Destroy one of the other side's strategic facilities (its building: unit index).
    Facility {
        facility: u32,
        aaa: Vec<u32>,
    },
}

/// A mission on the board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionOffer {
    pub id: u32,
    pub kind: MissionKind,
    pub title: Text,
    pub objective: Objective,
    /// Where it happens (map units).
    pub x: i32,
    pub y: i32,
    /// Friendly base it is best flown from.
    pub base: ObjectId,
    /// Rough danger: live SAM sites (x3) and guns around the target.
    pub threat: i32,
    /// When it was posted.
    pub posted: f64,
    /// The player who fragged it (`crate::Frag`), None: the campaign's own offer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fragged_by: Option<PlayerId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum InsertionState {
    /// Ordered; the helicopters lift off at this time.
    Pending {
        launch_at: f64,
    },
    /// In the air.
    Enroute,
    Captured,
    Failed,
    /// Not flown: the place changed hands before the helicopters got there.
    CalledOff,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Insertion {
    pub id: u32,
    /// The side taking the place.
    #[serde(default = "blue")]
    pub side: Side,
    pub place: PlaceId,
    /// Base the helicopters fly from.
    pub from: ObjectId,
    /// Object they land at (the airfield, else the city).
    pub target: ObjectId,
    /// Campaign tags of the helicopters (see [`CampaignEvent::InsertionLaunched`]) and which of
    /// them are still flying.
    pub helicopters: Vec<u32>,
    pub alive: Vec<bool>,
    pub state: InsertionState,
    /// Interceptors were sent against it.
    pub scrambled: bool,
    pub ordered_by: Option<PlayerId>,
    /// When the helicopters lifted off.
    #[serde(default)]
    pub enroute_at: Option<f64>,
    /// Players flying it in their helicopters (it goes on while one does).
    #[serde(default)]
    pub pilots: Vec<PlayerId>,
}

/// How a sortie ended for the pilot (who never dies in a dynamic campaign).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortieEnd {
    Landed,
    Ejected,
    Crashed,
    Aborted,
    /// Ejected and picked up by the rescue helicopter, or captured waiting for it.
    Rescued,
    Captured,
    /// The pilot left the aircraft to the AI in the air (it flies the mission on).
    HandedOver,
}

impl SortieEnd {
    /// Message id of [`SortieEnd::name`].
    pub fn id(self) -> &'static str {
        match self {
            SortieEnd::Landed => "sortie-end-landed",
            SortieEnd::Ejected => "sortie-end-ejected",
            SortieEnd::Crashed => "sortie-end-crashed",
            SortieEnd::Aborted => "sortie-end-aborted",
            SortieEnd::Rescued => "sortie-end-rescued",
            SortieEnd::Captured => "sortie-end-captured",
            SortieEnd::HandedOver => "sortie-end-handed-over",
        }
    }

    /// In English (the logs of the dedicated server).
    pub fn name(self) -> &'static str {
        match self {
            SortieEnd::Landed => "Landed",
            SortieEnd::Ejected => "Ejected",
            SortieEnd::Crashed => "Shot down / crashed",
            SortieEnd::Aborted => "Aborted",
            SortieEnd::Rescued => "Ejected - extracted",
            SortieEnd::Captured => "Ejected - captured",
            SortieEnd::HandedOver => "Handed over to the AI",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub sites_destroyed: Vec<ObjectId>,
    pub aaa_destroyed: Vec<u32>,
    pub air_kills: u32,
    /// Seconds on station (CAP).
    pub on_station: f64,
    pub photo: bool,
    /// The submarine he hunted is sunk (ASW).
    #[serde(default)]
    pub sub_sunk: bool,
    /// The attack boats he fought are all sunk, none reached a ship (fleet defence).
    #[serde(default)]
    pub raid_beaten: bool,
    /// Objective achieved (stays achieved).
    pub achieved: bool,
    /// Friendly aircraft lost in the CAP area, and enemy aircraft the pilot shot down there.
    pub losses: u32,
    #[serde(default)]
    pub cap_kills: u32,
    /// Where the player's aircraft was last seen in the air.
    #[serde(default)]
    pub last: Option<(i32, i32)>,
    /// When the objective was achieved, and the package bonus earned.
    #[serde(default)]
    pub achieved_at: Option<f64>,
    #[serde(default)]
    pub bonus: i32,
    /// Seconds airborne near what the objective is about while it was going on (escorts,
    /// intercepts, defences, rescues: only who was there earns them).
    #[serde(default)]
    pub near_secs: f64,
    /// Airborne over the CAP point or near what the objective is about this moment.
    #[serde(default)]
    pub here: bool,
    /// What the sortie changed in the war (the debrief).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Text>,
    /// What he destroyed, and where (the debrief).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kills: Vec<Text>,
    /// Flown in the helicopter: the player's own insertion (its id), seconds landed where it
    /// counts (unloading the troops, the downed pilot boarding), the downed pilot aboard and
    /// brought home.
    #[serde(default)]
    pub heli: bool,
    /// His paratroopers came down in the drop zone (an insertion flown by the C-5 or CH-47).
    #[serde(default)]
    pub dropped: bool,
    #[serde(default)]
    pub insertion: Option<u32>,
    #[serde(default)]
    pub landed_secs: f64,
    #[serde(default)]
    pub aboard: bool,
    #[serde(default)]
    pub delivered: bool,
    /// Down in enemy territory waiting for the rescue helicopter: where, and what it costs
    /// the friendly side until he is out.
    #[serde(default)]
    pub down: Option<((i32, i32), Loss)>,
    /// Resupply: seconds hovering low at the air defence unit (the load goes down).
    #[serde(default)]
    pub hover_secs: f64,
}

impl Progress {
    /// The pilot took part: was there long enough, or shot something down.
    pub fn present(&self) -> bool {
        self.near_secs >= PRESENCE_SECONDS || self.air_kills > 0
    }
}

/// A sortie being flown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sortie {
    pub id: u32,
    pub offer: MissionOffer,
    pub base: ObjectId,
    #[serde(default)]
    pub aircraft: Aircraft,
    pub started: f64,
    pub progress: Progress,
    /// The radio callsign's numbers (flight-position, "1-2"): the players flying the same
    /// mission share a flight. 0 before they were given (an older save).
    #[serde(default)]
    pub flight: u8,
    #[serde(default)]
    pub position: u8,
    /// The other players who sat at his aircraft's gunner's console (or flew it before him).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crew: Vec<PlayerId>,
    /// The F-117A as it was (two bays, no cannon), chosen for this sortie in its briefing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub realistic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortieResult {
    Success,
    Failed,
    /// Depends on something still going on (an escorted insertion).
    Pending,
}

/// A finished sortie (the debrief and the pilot's record).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SortieRecord {
    pub id: u32,
    pub player: PlayerId,
    pub kind: MissionKind,
    pub title: Text,
    pub end: SortieEnd,
    pub result: SortieResult,
    pub started: f64,
    pub ended: f64,
    pub air_kills: u32,
    pub ground_kills: u32,
    /// The escorted or intercepted insertion, the raid defended against (their result
    /// settles a pending sortie).
    pub insertion: Option<u32>,
    #[serde(default)]
    pub raid: Option<u32>,
    /// The downed pilot a rescue covered.
    #[serde(default)]
    pub downed: Option<u32>,
    #[serde(default)]
    pub aircraft: Aircraft,
    /// The pilot's name (his record stays his when another takes his slot).
    #[serde(default)]
    pub pilot: String,
    /// Points earned (the objective's once it is settled, the package bonus among them).
    #[serde(default)]
    pub points: i32,
    #[serde(default)]
    pub bonus: i32,
    /// Where the objective was and when it was achieved (packages).
    #[serde(default)]
    pub place: Option<PlaceId>,
    #[serde(default)]
    pub achieved_at: Option<f64>,
    /// What it changed in the war.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Text>,
    /// The other players aboard (their names), who share its credit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub crew: Vec<String>,
    /// What he destroyed, and where.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kills: Vec<Text>,
}

/// A player's kills from the consoles (the Patriot's, the NASAMS's and the Gepard's, the drone
/// command center's): on the scoreboard with his sorties'.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ConsoleKills {
    /// The player's name (as a sortie record's pilot).
    pub pilot: String,
    pub air_kills: u32,
    pub ground_kills: u32,
}

/// What a route point is: a navigation point a player placed (or the mission's midpoint), or
/// one of the mission's fixed points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RouteKind {
    Nav,
    Primary,
    Secondary,
    Land,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutePoint {
    /// Map units (x east, y south).
    pub x: i32,
    pub y: i32,
    pub kind: RouteKind,
}

/// The players' shared plan for an offer of the board (coop): the base they fly from and the
/// route, who is planning it and who is flying it. The route is locked while anyone flies it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionPlan {
    pub offer: u32,
    pub base: ObjectId,
    /// Empty: the mission's own route from the base.
    pub route: Vec<RoutePoint>,
    /// In the briefing (the first: the plan's planner).
    pub crew: Vec<PlayerId>,
    pub flying: Vec<PlayerId>,
    /// The flight's loadout as its planner last shared it (`Command::ShareLoadout`): the
    /// briefings of the others on the plan take it over.
    #[serde(default)]
    pub loadout: Option<SharedLoadout>,
}

/// An aircraft and its stores, shared by a plan's planner with the rest of its crew.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedLoadout {
    pub aircraft: Aircraft,
    /// The real F-117A's loadout (an F-117A only).
    pub realistic: bool,
    /// The weapon type on each hardpoint (None: empty).
    pub stores: Vec<Option<u8>>,
    /// Counts the shares: a briefing takes each one over once.
    pub serial: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerSlot {
    pub id: PlayerId,
    pub name: String,
    pub sortie: Option<Sortie>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub time: f64,
    /// Translated where it is shown (an old save's entries are plain English text).
    pub text: Text,
}

/// A coop chat message, kept with the campaign (a joining player and a restarted server see
/// it too).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatEntry {
    pub time: f64,
    pub from: String,
    pub text: String,
}

/// How a new campaign is set up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignSetup {
    pub theater: usize,
    pub theater_code: String,
    /// 0 cold war .. 2 conventional war (more and better enemy defences and patrols).
    pub roe: u8,
    /// Opponents' skill 0..3.
    pub opponents: u8,
    pub seed: u32,
    /// Game time runs this many times faster than the campaign clock for the sky (24: one day
    /// per real hour).
    pub sky_ratio: f32,
    /// Hour of the day at the start.
    pub start_hour: f32,
    /// The weather changes during the campaign (else a clear sky).
    #[serde(default = "yes")]
    pub dynamic_weather: bool,
    /// The enemy's tempo rises with the players flying the war (coop scaling).
    #[serde(default = "yes")]
    pub crew_scaling: bool,
    /// The era the war is fought in (`stealth_mission::eras`; the theater's own by default).
    #[serde(default, skip_serializing_if = "Era::is_native")]
    pub era: Era,
    /// The players may fly aircraft of any era (the enemy and the air defences stay in it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_aircraft: bool,
}

fn yes() -> bool {
    true
}

fn no_uid(v: &u64) -> bool {
    *v == 0
}

/// The rules the campaign is fought under (kept with it: the same whoever serves it later).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CampaignRules {
    pub realistic_damage: bool,
    pub realistic_guidance: bool,
    pub no_crashes: bool,
    pub continuous_time: bool,
    #[serde(default)]
    pub friendly_fire: bool,
    #[serde(default)]
    pub classic_terrain: bool,
    /// The AI's jets fly the classic moves (no flight model, no missile defence).
    #[serde(default)]
    pub classic_ai_flight: bool,
    /// The players' lost aircraft come out of the friendly side's.
    #[serde(default)]
    pub airframe_losses: bool,
    /// The AI does not fly the board's missions (it does by default).
    #[serde(default)]
    pub no_ai_missions: bool,
}

fn blue() -> Side {
    Side::Blue
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RaidState {
    /// Ordered; the strike aircraft take off at this time.
    Pending {
        launch_at: f64,
    },
    Enroute,
    /// The target was hit.
    Hit,
    /// Every strike aircraft was shot down or turned back before it got there.
    Repelled,
    /// Not flown: the target changed hands or was destroyed before.
    CalledOff,
}

/// Strike aircraft of a side on their way to bomb an airfield of the other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Raid {
    pub id: u32,
    pub side: Side,
    pub place: PlaceId,
    /// The airfield they bomb, the base they fly from.
    pub target: ObjectId,
    pub from: ObjectId,
    /// Campaign tags of the aircraft and which of them still fly to the target.
    pub aircraft: Vec<u32>,
    pub alive: Vec<bool>,
    /// When each strike aircraft takes off (None: in the air): one at a time, `AI_STAGGER`
    /// apart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub due: Vec<Option<f64>>,
    pub state: RaidState,
    /// When it ended (campaign time).
    pub ended: Option<f64>,
    /// Its escort took off (ahead of it).
    #[serde(default)]
    pub escorted: bool,
    /// Attack drones (they dive into the target) instead of strike aircraft.
    #[serde(default)]
    pub drones: bool,
    /// When the strike aircraft took off.
    #[serde(default)]
    pub enroute_at: Option<f64>,
    /// SEAD: the SAM battery its anti-radiation missiles go for (`target` is then no object).
    #[serde(default)]
    pub sam: Option<SamTarget>,
    /// A feint: it turns back on its way (`FEINT_TURN`), to draw the defence away from
    /// another raid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub feint: bool,
}

impl Raid {
    pub fn open(&self) -> bool {
        matches!(self.state, RaidState::Pending { .. } | RaidState::Enroute)
    }

    /// It bombs world object `object` (a SEAD raid bombs none).
    pub fn bombs(&self, object: ObjectId) -> bool {
        self.sam.is_none() && self.target == object
    }
}

/// A SAM battery a SEAD raid goes for: its radar (AAA index) and where it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SamTarget {
    pub aaa: u32,
    pub x: i32,
    pub y: i32,
    /// A site the players built (deployment id), not a Patriot battery of a place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<u32>,
}

/// A side's means of war: its materiel and the AI's aircraft on the ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Forces {
    pub materiel: f64,
    pub fighters: u32,
    pub helicopters: u32,
    /// Where the materiel came from and went since the start.
    #[serde(default)]
    pub ledger: Ledger,
}

/// A side's materiel since the start of the campaign: earned, spent (by what on), lost.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ledger {
    pub earned: f64,
    pub repairs: f64,
    pub operations: f64,
    pub aircraft: f64,
    pub lost: f64,
}

/// What the AI spends materiel on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spend {
    /// Sites, airfields and guns put back in service.
    Repairs,
    /// Sorties, raids and insertions.
    Operations,
    /// New fighters and helicopters.
    Aircraft,
}

impl Forces {
    pub fn start(fighters: u32) -> Self {
        Self {
            materiel: MATERIEL_START,
            fighters,
            helicopters: HELICOPTERS_START,
            ledger: Ledger::default(),
        }
    }

    /// An older save's.
    fn initial() -> Self {
        Self::start(FIGHTERS_START)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownedState {
    Waiting,
    /// In a player's helicopter on the way home.
    Aboard,
    Rescued,
    Captured,
}

/// What a pilot down in enemy territory costs the friendly side (given back when he is
/// rescued): the materiel actually taken, and a fighter if there was one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Loss {
    pub materiel: f64,
    pub fighter: bool,
}

/// A player who ejected over enemy territory, waiting for a helicopter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Downed {
    pub id: u32,
    pub player: PlayerId,
    pub name: String,
    /// Where he came down (map units), and until when he can hold out.
    pub x: i32,
    pub y: i32,
    pub until: f64,
    pub state: DownedState,
    /// What he cost (None: an older save's, charged if he is captured).
    #[serde(default)]
    pub lost: Option<Loss>,
}

/// How the campaign ended.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub winner: Side,
    /// Campaign time it ended.
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignState {
    pub setup: CampaignSetup,
    /// The campaign's identity in the pilot roster ([`crate::PilotRoster`]); 0 in a save from
    /// before it had one ([`CampaignState::roster_uid`]).
    #[serde(default, skip_serializing_if = "no_uid")]
    pub uid: u64,
    /// What each side flies and fields in the era, when it is not the theater's own (the
    /// base mission's; none: the classic choices).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roster: Option<stealth_mission::eras::Roster>,
    /// Campaign seconds (real time while the game runs).
    pub clock: f64,
    pub sites: Vec<Site>,
    pub places: Vec<Place>,
    pub board: Vec<MissionOffer>,
    /// The players' plans for offers of the board.
    #[serde(default)]
    pub plans: Vec<MissionPlan>,
    pub insertions: Vec<Insertion>,
    pub players: Vec<PlayerSlot>,
    pub history: Vec<SortieRecord>,
    /// The kills of players flying no sortie: at an air defence or a drone console.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub console_kills: Vec<ConsoleKills>,
    pub log: Vec<LogEntry>,
    #[serde(default)]
    pub chat: Vec<ChatEntry>,
    pub next_id: u32,
    pub rng: Rng,
    /// When the board was last rebuilt (f64::MIN: never; JSON has no infinity), the last
    /// enemy patrol and automatic insertion.
    pub board_at: f64,
    pub patrol_at: f64,
    pub auto_insert_at: f64,
    /// Campaign tags of the fighters in the air (side, launch time).
    pub patrols: Vec<(u32, Side, f64)>,
    /// Friendly CAPs in the air, and the airfields that send none until then (campaign time).
    #[serde(default)]
    pub caps: Vec<CapFlight>,
    #[serde(default)]
    pub cap_lockout: Vec<(ObjectId, f64)>,
    /// The enemy aircraft in the air: where each was lately (`air_tracks`).
    #[serde(skip)]
    pub air_tracks: Vec<AirTrack>,
    /// The bases that saw a threat lately, when first and last (their fighters scramble a
    /// while after, `scramble_ready`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scramble_alert: Vec<(ObjectId, f64, f64)>,
    /// The enemy's raids, and when its last offensive insertion and raid were ordered.
    #[serde(default)]
    pub raids: Vec<Raid>,
    #[serde(default)]
    pub enemy_insert_at: f64,
    #[serde(default)]
    pub raid_at: f64,
    /// When the enemy last sent SEAD against a friendly SAM battery.
    #[serde(default)]
    pub sead_at: f64,
    /// The friendly places whose Patriot battery the enemy destroyed: it stands no more (a
    /// reloaded simulation does not place it again) until its repair is done or the place
    /// changes hands.
    #[serde(default)]
    pub patriots_lost: Vec<PlaceId>,
    /// The lost batteries' repairs: place, where its radar stood, when it is back in action.
    #[serde(default)]
    pub patriot_repairs: Vec<(PlaceId, i32, i32, f64)>,
    /// The players flying the war, for the enemy's tempo (`crew`).
    #[serde(default)]
    pub crew: crate::Crew,
    /// The sides as they started the war (`balance`; an older save measures them on load).
    #[serde(default)]
    pub start: crate::StartBalance,
    /// Gunships gone ahead of friendly helicopter runs, fighters flying with them (`protect`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helo_cover: Vec<crate::HeloCover>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helo_escorts: Vec<crate::HeloEscort>,
    /// What moved the front lately (`momentum`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub war_log: Vec<crate::WarEvent>,
    /// The war is over (None: still going on).
    #[serde(default)]
    pub outcome: Option<Outcome>,
    /// Each side's materiel and aircraft, and when they last bought aircraft.
    #[serde(default = "Forces::initial")]
    pub blue: Forces,
    #[serde(default = "Forces::initial")]
    pub red: Forces,
    #[serde(default)]
    pub resupply_at: f64,
    /// Income is settled up to then.
    #[serde(default)]
    pub income_at: f64,
    /// Pilots down in enemy territory (and how their rescue went).
    #[serde(default)]
    pub downed: Vec<Downed>,
    /// The rules it is fought under (None: an older save, the server's).
    #[serde(default)]
    pub rules: Option<CampaignRules>,
    /// The enemy's AWACS in the air, when the last one went up, and the ones shot down.
    #[serde(default)]
    pub awacs: Option<Awacs>,
    /// A save's AI aircraft in the air (the simulation's state of each, for the host to put
    /// back on loading: `take_airborne`, `after_load_keeping`); empty in a running campaign.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub airborne: Vec<SavedAirborne>,
    #[serde(default)]
    pub awacs_at: f64,
    #[serde(default)]
    pub awacs_down: Vec<u32>,
    /// When the last drone wave was ordered.
    #[serde(default)]
    pub drones_at: f64,
    /// The missile strikes (`missile_strikes.rs`), and when the enemy last ordered an Iskander
    /// and a Kh-101 strike.
    #[serde(default)]
    pub missile_strikes: Vec<crate::missile_strikes::MissileStrike>,
    #[serde(default)]
    pub iskander_at: f64,
    #[serde(default)]
    pub kh101_at: f64,
    /// When the friendly side last posted a launch site.
    #[serde(default)]
    pub launch_site_at: f64,
    /// The enemy's forward batteries, and when it last looked into pushing one forward.
    #[serde(default)]
    pub batteries: Vec<Battery>,
    #[serde(default = "never")]
    pub battery_at: f64,
    /// The stockpiles of the friendly Patriot batteries and Gepards (the simulation's, kept
    /// over a save).
    #[serde(default)]
    pub defence_stock: Vec<DefenceStock>,
    /// The air defence units waiting for a new stockpile.
    #[serde(default)]
    pub supply_requests: Vec<SupplyRequest>,
    /// The new air defence sites the players designated: waiting for their cargo, or built.
    #[serde(default)]
    pub deployments: Vec<Deployment>,
    /// The sides' convoys, and when each side's last one was over (blue, red).
    #[serde(default)]
    pub convoys: Vec<crate::Convoy>,
    #[serde(default)]
    pub convoy_at: [f64; 2],
    /// Each side's armour reserve (blue, red): the tanks and infantry fighting vehicles its
    /// tank factory makes, for its convoys and its garrisons' losses (`facilities.rs`); and
    /// whether the players were told it ran short.
    #[serde(default = "armour_start")]
    pub armour: [f64; 2],
    #[serde(default, skip_serializing_if = "is_default")]
    pub armour_short: [bool; 2],
    /// The AI flights flying missions of a side's board (`ai_missions`), and the enemy's own
    /// board (nobody sees it; its AI flies it).
    #[serde(default)]
    pub ai_missions: Vec<crate::AiMission>,
    #[serde(default)]
    pub red_board: Vec<MissionOffer>,
    /// The players' own missions (frags), on the board beside the campaign's offers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frags: Vec<crate::Frag>,
    /// When each side's last AI aircraft takes off (blue, red): the next one `AI_STAGGER`
    /// after it.
    #[serde(default)]
    pub runway_at: [f64; 2],
    /// Each airfield's munitions, each side's production base (blue, red), the cargo flights
    /// scheduled or in the air, and the cargo aircraft shot down (tags).
    #[serde(default)]
    pub stocks: std::collections::BTreeMap<ObjectId, crate::Stock>,
    #[serde(default)]
    pub production: [Option<ObjectId>; 2],
    /// A side with only carriers left: the other side's airfield to take for its production
    /// base (blue, red).
    #[serde(default)]
    pub production_target: [Option<ObjectId>; 2],
    #[serde(default)]
    pub cargo_runs: Vec<crate::CargoRun>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cargo_lost: Vec<u32>,
    /// Bases whose cargo aircraft was shot down, and until when none flies there again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cargo_cooldown: Vec<(ObjectId, f64)>,
    /// The supply roads cut (`RoadNet` edges: a bridge's span brought down, for good).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cut_roads: Vec<usize>,
    /// The enemy's supply trucks.
    #[serde(default, skip_serializing_if = "crate::roads::TruckFleet::is_default")]
    pub trucks: crate::roads::TruckFleet,
    /// The supply convoys' record.
    #[serde(default, skip_serializing_if = "crate::roads::SupplyLog::is_empty")]
    pub supply_log: crate::roads::SupplyLog,
    /// The enemy SAM sites' magazines not full (object, missiles; the simulation's, kept over
    /// a save).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub site_magazines: Vec<(ObjectId, i32)>,
    /// The enemy's long, medium and short range SAM sites and guns each of its bases supplies
    /// (the nearest; counted by the host): what its stocks of their munitions are sized for.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub site_demand: std::collections::BTreeMap<ObjectId, [u32; 4]>,
    /// Friendly offers a player asked the AI to fly at once (out of the queue, on its next
    /// tick).
    #[serde(skip)]
    pub ai_rush: Vec<u32>,
    /// Since the host started (not saved, for balance tests): of each munition, how many were
    /// drawn from the bases, put back unused, and asked for when the base had none.
    #[serde(skip)]
    pub munition_log: std::collections::BTreeMap<crate::Munition, [u64; 3]>,
    /// The sides' strategic facilities (placed by the host, `facilities.rs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facilities: Vec<crate::Facility>,
    /// Campaign time the enemy last destroyed a friendly facility (`RED_FACILITY_EVERY`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_facility_at: Option<f64>,
    #[serde(skip)]
    pub terrain: Terrain,
}

/// What a friendly site the players build and man is: a Gepard, a Patriot battery, a drone
/// command center or a NASAMS battery; or a missile launch site (an FP-7's, a Flamingo's) the
/// war builds at its own spots (`missile_strikes.rs`), which fires by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum DefenceKind {
    #[default]
    Gepard,
    Patriot,
    Drones,
    Nasams,
    Fp7Site,
    FlamingoSite,
    /// The enemy's Iskander brigade site: its TELs drive out from there to fire.
    IskanderSite,
    /// An M48 Chaparral: four short range infrared missiles on a tracked carrier, the years it
    /// served (1969 to 1998); it fires by itself.
    Chaparral,
}

impl DefenceKind {
    /// Its name among a roster's air defence (`stealth_mission::eras::AIR_DEFENCE`); none for
    /// the launch sites and the drone command center.
    pub fn air_defence_name(self) -> Option<&'static str> {
        match self {
            DefenceKind::Gepard => Some("Gepard"),
            DefenceKind::Patriot => Some("Patriot"),
            DefenceKind::Nasams => Some("Nasams"),
            DefenceKind::Chaparral => Some("Chaparral"),
            _ => None,
        }
    }

    /// The unit that stands in for it in the eras before it (the M163 for the Gepard, the I-Hawk
    /// for the Patriot, `stealth_sim::era::Fielder`): its name among a roster's air defence.
    pub fn stand_in_name(self) -> Option<&'static str> {
        match self {
            DefenceKind::Gepard => Some("M163"),
            DefenceKind::Patriot => Some("Hawk"),
            _ => None,
        }
    }

    /// "Patriot battery".
    pub fn name(self) -> &'static str {
        match self {
            DefenceKind::Gepard => "Gepard",
            DefenceKind::Patriot => "Patriot battery",
            DefenceKind::Drones => "drone command center",
            DefenceKind::Nasams => "NASAMS battery",
            DefenceKind::Fp7Site => "FP-7 launch site",
            DefenceKind::FlamingoSite => "Flamingo launch site",
            DefenceKind::IskanderSite => "Iskander site",
            DefenceKind::Chaparral => "Chaparral",
        }
    }

    /// "Patriot" (the board's titles).
    pub fn short(self) -> &'static str {
        match self {
            DefenceKind::Gepard => "Gepard",
            DefenceKind::Patriot => "Patriot",
            DefenceKind::Drones => "Drones",
            DefenceKind::Nasams => "NASAMS",
            DefenceKind::Fp7Site => "FP-7",
            DefenceKind::FlamingoSite => "Flamingo",
            DefenceKind::IskanderSite => "Iskander",
            DefenceKind::Chaparral => "Chaparral",
        }
    }

    /// A missile launch site (it is not manned, it fires by itself; the war builds it).
    pub fn launch_site(self) -> bool {
        matches!(self, DefenceKind::Fp7Site | DefenceKind::FlamingoSite | DefenceKind::IskanderSite)
    }

    /// The side whose site it is (the enemy builds only its Iskander sites).
    pub fn side(self) -> Side {
        if self == DefenceKind::IskanderSite { Side::Red } else { Side::Blue }
    }

    /// The missile a launch site fires.
    pub fn launch_missile(self) -> Option<crate::missile_strikes::StrikeMissile> {
        use crate::missile_strikes::StrikeMissile;
        match self {
            DefenceKind::Fp7Site => Some(StrikeMissile::Fp7),
            DefenceKind::FlamingoSite => Some(StrikeMissile::Flamingo),
            DefenceKind::IskanderSite => Some(StrikeMissile::Iskander),
            _ => None,
        }
    }
}

/// Saves from before the drone command center say `"patriot": true` or `false`.
impl<'de> Deserialize<'de> for DefenceKind {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        enum Named {
            Gepard,
            Patriot,
            Drones,
            Nasams,
            Fp7Site,
            FlamingoSite,
            IskanderSite,
            Chaparral,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            Patriot(bool),
            Kind(Named),
        }
        Ok(match Either::deserialize(d)? {
            Either::Patriot(true) | Either::Kind(Named::Patriot) => DefenceKind::Patriot,
            Either::Patriot(false) | Either::Kind(Named::Gepard) => DefenceKind::Gepard,
            Either::Kind(Named::Drones) => DefenceKind::Drones,
            Either::Kind(Named::Nasams) => DefenceKind::Nasams,
            Either::Kind(Named::Fp7Site) => DefenceKind::Fp7Site,
            Either::Kind(Named::FlamingoSite) => DefenceKind::FlamingoSite,
            Either::Kind(Named::IskanderSite) => DefenceKind::IskanderSite,
            Either::Kind(Named::Chaparral) => DefenceKind::Chaparral,
        })
    }
}

/// A friendly air defence unit's stockpile: where (map units), what it is, how much
/// (missiles, rounds; a drone command center's surveillance drones, its attack drones in
/// `stock2`, its interceptors in `stock3` and its X-12s in `stock4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefenceStock {
    pub x: i32,
    pub y: i32,
    #[serde(alias = "patriot")]
    pub kind: DefenceKind,
    pub stock: i32,
    #[serde(default)]
    pub stock2: i32,
    /// -1: saved before the interceptors (the center keeps its stockpile).
    #[serde(default = "unsaved")]
    pub stock3: i32,
    /// -1: saved before the X-12s.
    #[serde(default = "unsaved")]
    pub stock4: i32,
}

fn unsaved() -> i32 {
    -1
}

fn never() -> f64 {
    f64::MIN
}

/// Where a request for a new stockpile is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SupplyState {
    /// On the board; since then nobody has flown it (an AI helicopter goes after
    /// `SUPPLY_AI_WAIT`).
    Open { since: f64 },
    /// An AI helicopter (campaign tag) is on its way with it.
    Ai { tag: u32 },
}

/// A player at an air defence console asked for a new stockpile: a helicopter brings it from
/// the nearest airfield.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupplyRequest {
    pub id: u32,
    /// The Patriot radar (its battery's stockpile) or Gepard: the simulation's AAA unit index
    /// and where it stands (map units; a reloaded simulation finds it there again).
    pub aaa: u32,
    pub x: i32,
    pub y: i32,
    #[serde(alias = "patriot")]
    pub kind: DefenceKind,
    /// The place it is named after (the nearest).
    pub name: String,
    /// Who asked for it (None: ordered when the unit ran out).
    pub by: Option<PlayerId>,
    pub posted: f64,
    pub state: SupplyState,
    /// The unit is the era's stand-in for its kind (an M163, a Hawk battery).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stand_in: bool,
}

impl SupplyRequest {
    /// "Patriot battery near Wittstock".
    pub fn title(&self) -> Text {
        let id = match self.kind {
            DefenceKind::Gepard if self.stand_in => "cl-supply-m163",
            DefenceKind::Patriot if self.stand_in => "cl-supply-hawk",
            DefenceKind::Gepard => "cl-supply-gepard",
            DefenceKind::Patriot => "cl-supply-patriot",
            DefenceKind::Drones => "cl-supply-drones",
            DefenceKind::Nasams => "cl-supply-nasams",
            DefenceKind::Fp7Site => "cl-supply-fp7",
            DefenceKind::FlamingoSite => "cl-supply-flamingo",
            DefenceKind::IskanderSite => "cl-supply-iskander",
            DefenceKind::Chaparral => "cl-supply-chaparral",
        };
        text!(id, place = self.name.as_str())
    }
}

/// A new air defence site a player designated on the map: a helipad where it goes, and
/// helicopters bring its loads of cargo from the nearest airfield (one for a Gepard, three for a
/// Patriot battery). Not supplied in time, the helipad is gone; supplied, the unit stands beside
/// the pad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Deployment {
    pub id: u32,
    /// The helipad (map units); the unit stands [`DEPLOY_UNIT_OFFSET`] north of it.
    pub x: i32,
    pub y: i32,
    #[serde(alias = "patriot")]
    pub kind: DefenceKind,
    /// The place it is named after (the nearest).
    pub name: String,
    pub by: Option<PlayerId>,
    pub posted: f64,
    /// Not supplied by then, it is called off.
    pub expires: f64,
    /// Loads it needs, the ones delivered, and the ones AI helicopters (tags) are bringing.
    pub loads: u8,
    pub delivered: Vec<u8>,
    pub ai: Vec<(u8, u32)>,
    /// Since then nobody has flown an open load (an AI helicopter goes after
    /// `DEPLOY_AI_WAIT`).
    pub open_since: f64,
    /// Every load is in: the unit was placed, and its guns or launchers have been seen standing.
    pub built: bool,
    pub seen: bool,
    /// The base its cargo is flown from, and where each load's crate is (by leg).
    #[serde(default)]
    pub base: Option<ObjectId>,
    #[serde(default)]
    pub crates: Vec<CrateState>,
    /// Its unit in the simulation once it stands (an enemy Iskander site's parked TEL).
    #[serde(default)]
    pub unit: Option<u32>,
    /// Its unit is the era's stand-in for its kind (an M163, a Hawk battery).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stand_in: bool,
}

/// Where a load of cargo for a new site is: in a crate beside the runway of its base, slung
/// under a player's helicopter, or set down at the helipad. (A crate an AI helicopter is
/// bringing is at its base, in [`Deployment::ai`].)
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum CrateState {
    #[default]
    AtBase,
    Carried(PlayerId),
    /// Metres east and north of the helipad, and its heading (radians, clockwise from north).
    Delivered {
        east: f32,
        north: f32,
        heading: f32,
    },
}

impl Deployment {
    /// "Patriot site near Wittstock".
    pub fn title(&self) -> String {
        let what = match self.kind {
            DefenceKind::Gepard if self.stand_in => "M163 site",
            DefenceKind::Patriot if self.stand_in => "Hawk site",
            DefenceKind::Gepard => "Gepard site",
            DefenceKind::Patriot => "Patriot site",
            DefenceKind::Drones => "Drone command center",
            DefenceKind::Nasams => "NASAMS site",
            DefenceKind::Fp7Site => "FP-7 launch site",
            DefenceKind::FlamingoSite => "Flamingo launch site",
            DefenceKind::IskanderSite => "Iskander site",
            DefenceKind::Chaparral => "Chaparral site",
        };
        format!("{what} near {}", self.name)
    }

    /// "Gepard near Fulda" (translated).
    pub fn label(&self) -> Text {
        let id = match self.kind {
            DefenceKind::Gepard if self.stand_in => "cl-supply-m163",
            DefenceKind::Patriot if self.stand_in => "cl-supply-hawk",
            DefenceKind::Gepard => "cl-supply-gepard",
            DefenceKind::Patriot => "cl-supply-patriot",
            DefenceKind::Drones => "cl-supply-drones",
            DefenceKind::Nasams => "cl-supply-nasams",
            DefenceKind::Fp7Site => "cl-supply-fp7",
            DefenceKind::FlamingoSite => "cl-supply-flamingo",
            DefenceKind::IskanderSite => "cl-supply-iskander",
            DefenceKind::Chaparral => "cl-supply-chaparral",
        };
        text!(id, place = self.name.as_str())
    }

    /// The side building it.
    pub fn side(&self) -> Side {
        self.kind.side()
    }

    /// Where its unit stands (map units): beside the helipad.
    pub fn unit_at(&self) -> (i32, i32) {
        (self.x, self.y - DEPLOY_UNIT_OFFSET)
    }

    /// The loads nobody has brought or is bringing by AI helicopter or under his own.
    pub fn open_legs(&self) -> impl Iterator<Item = u8> + '_ {
        (0..self.loads).filter(|&l| {
            !self.delivered.contains(&l)
                && !self.ai.iter().any(|(a, _)| *a == l)
                && self.crate_state(l) == CrateState::AtBase
        })
    }

    /// Where load `leg`'s crate is.
    pub fn crate_state(&self, leg: u8) -> CrateState {
        match self.crates.get(leg as usize) {
            Some(&c) => c,
            None if self.delivered.contains(&leg) => crate_slot(leg),
            None => CrateState::AtBase,
        }
    }

    /// A crate standing at its base, ready to be hooked: not taken by an AI helicopter.
    pub fn crate_waiting(&self, leg: u8) -> bool {
        !self.built
            && !self.ai.iter().any(|(a, _)| *a == leg)
            && self.crate_state(leg) == CrateState::AtBase
    }

    /// Load `leg`'s crate is now there (the crates of a save from before they were kept are
    /// placed first).
    pub fn set_crate(&mut self, leg: u8, c: CrateState) {
        while self.crates.len() < self.loads as usize {
            let l = self.crates.len() as u8;
            self.crates.push(self.crate_state(l));
        }
        if let Some(s) = self.crates.get_mut(leg as usize) {
            *s = c;
        }
    }

    /// The player's crate, if he carries one of this site's.
    pub fn carried_by(&self, player: PlayerId) -> Option<u8> {
        (0..self.loads).find(|&l| self.crate_state(l) == CrateState::Carried(player))
    }
}

/// Where an AI helicopter sets down load `leg`: on a ring around the helipad.
pub fn crate_slot(leg: u8) -> CrateState {
    let t = leg as f32 * 2.4 + 0.8;
    CrateState::Delivered {
        east: t.sin() * CRATE_SLOT_METRES,
        north: t.cos() * CRATE_SLOT_METRES,
        heading: t,
    }
}

/// Guns the enemy pushed forward, a short helicopter flight from the players' bases (when no
/// other target is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Battery {
    pub id: u32,
    /// Map units (x east, y south).
    pub x: i32,
    pub y: i32,
    /// The place it is named after (the nearest).
    pub name: String,
    /// Its guns are in the simulation (it is gone once none of them is left).
    #[serde(default)]
    pub seen: bool,
}

/// The theater's land and water, for putting things on land, and its relief (the relief
/// file's bytes) and rolling hills for the convoys' routes: the host's (a coop client's state
/// has none), not saved and not compared.
#[derive(Clone, Default)]
pub struct Terrain(
    pub Option<std::sync::Arc<stealth_mission::TheaterData>>,
    pub Option<std::sync::Arc<Vec<u8>>>,
    std::sync::Arc<std::sync::OnceLock<crate::ground::GroundGrid>>,
    stealth_mission::hills::Hills,
);

impl Terrain {
    pub fn new(
        world: Option<std::sync::Arc<stealth_mission::TheaterData>>,
        relief: Option<std::sync::Arc<Vec<u8>>>,
        hills: stealth_mission::hills::Hills,
    ) -> Self {
        Self(world, relief, Default::default(), hills)
    }

    /// The ground within `r` map units of a map point (x east, y south) is too steep for a
    /// site (the rolling hills' `SITE_SLOPE`).
    pub fn is_steep(&self, x: i32, y: i32, r: i32) -> bool {
        use stealth_mission::hills::{SITE_SLOPE, THEATER_M};
        let m = THEATER_M / 32768.0;
        let (e, n) = (x as f64 * m, THEATER_M - y as f64 * m);
        self.3.slope_within(e, n, r as f64 * m) > SITE_SLOPE
    }

    /// The same terrain without the theater's supply roads (its enemy bases supplied by air:
    /// a comparison for the balance of supply by road).
    pub fn without_roads(&self) -> Self {
        let world = self.0.as_ref().map(|t| {
            let mut t = (**t).clone();
            t.roads = None;
            std::sync::Arc::new(t)
        });
        Self(world, self.1.clone(), Default::default(), self.3.clone())
    }

    /// Water at a map point; None without the theater's terrain.
    pub fn is_water(&self, x: i32, y: i32) -> Option<bool> {
        self.0.as_ref().map(|t| t.is_water(x, y))
    }

    /// Where vehicles can drive (built the first time it is asked for); None without the
    /// theater's terrain.
    pub fn ground(&self) -> Option<&crate::ground::GroundGrid> {
        let world = self.0.as_ref()?;
        Some(self.2.get_or_init(|| {
            let water = world.water_grid(crate::ground::DIM);
            crate::ground::GroundGrid::build(
                &water,
                self.1.as_deref().map(Vec::as_slice),
                &self.3,
                world.world.span,
            )
        }))
    }
}

impl PartialEq for Terrain {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for Terrain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Terrain" } else { "Terrain(none)" })
    }
}

/// An AWACS orbiting a point until it is called home.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Awacs {
    pub tag: u32,
    pub side: Side,
    pub x: i32,
    pub y: i32,
    pub until: f64,
}

/// An AI aircraft in the air when the campaign was saved: its tag and what the host keeps of it
/// (the simulation's flight unit and record, opaque here).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedAirborne {
    pub tag: u32,
    pub data: serde_json::Value,
}

/// What a campaign fighter takes off for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FighterTask {
    /// Patrols and goes for the other side's aircraft.
    #[default]
    Patrol,
    /// Defends its airfield, then lands.
    Cap,
}

/// Friendly fighters defending an airfield.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapFlight {
    pub base: ObjectId,
    /// Campaign tags of its fighters still in the air.
    pub tags: Vec<u32>,
    pub launched: f64,
}

/// Where an enemy aircraft (its tag) was: the older place and time, the newer ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirTrack {
    pub tag: u32,
    pub was: (i32, i32, f64),
    pub last: (i32, i32, f64),
}

impl CampaignState {
    /// The theater's size.
    pub fn span(&self) -> stealth_mission::Span {
        stealth_mission::theater_span(&self.setup.theater_code)
    }

    /// A new campaign on a theater's world (its friendly and neutral flags give the sides).
    pub fn new(setup: CampaignSetup, world: &MissionWorld) -> Self {
        let gu = world.ground_unit_count as usize;
        let mut sites: Vec<Site> = Vec::new();
        for (i, o) in world.objects.iter().enumerate().skip(3) {
            let (x, y) = (o.x, o.y);
            if (x, y) == (0, 0) {
                continue;
            }
            let f = o.flags;
            let kind = if f & flags::CARRIER != 0 {
                SiteKind::Carrier
            } else if f & flags::SHIP != 0 {
                SiteKind::Ship
            } else if f & flags::AIRFIELD != 0 {
                SiteKind::Airfield
            } else if f & flags::FARP != 0 {
                SiteKind::Farp
            } else if i < gu && o.unit_type > 0 {
                SiteKind::Sam
            } else if i < gu {
                continue;
            } else {
                SiteKind::City
            };
            let side = if f & flags::FRIENDLY != 0 {
                Side::Blue
            } else if f & flags::NEUTRAL != 0 {
                Side::Neutral
            } else {
                Side::Red
            };
            sites.push(Site {
                object: i as ObjectId,
                name: if kind == SiteKind::Farp {
                    format!("FARP {}", world.name(o.name as i32))
                } else {
                    world.name(o.name as i32).to_string()
                },
                x,
                y,
                kind,
                unit_type: o.unit_type,
                place: None,
                side,
                destroyed_at: None,
                removed: false,
                repair_from: None,
                hits: 0,
                repaired_at: None,
                damage: 0.0,
                spotted: false,
            });
        }
        // Places: cities and airfields, merged by name and distance.
        let mut places: Vec<Place> = Vec::new();
        for s in sites.iter_mut() {
            if !matches!(s.kind, SiteKind::City | SiteKind::Airfield) {
                continue;
            }
            let found = places.iter().position(|p| {
                p.owner == s.side
                    && !s.name.is_empty()
                    && p.name.eq_ignore_ascii_case(&s.name)
                    && dist(p.x - s.x, p.y - s.y) < PLACE_MERGE
            });
            let p = match found {
                Some(p) => p,
                None => {
                    places.push(Place {
                        name: if s.name.is_empty() {
                            format!("Site {}", s.object)
                        } else {
                            s.name.clone()
                        },
                        x: s.x,
                        y: s.y,
                        owner: s.side,
                        members: Vec::new(),
                        airfield: None,
                        defences: Vec::new(),
                        intel_until: None,
                        struck_at: None,
                        air_struck_at: None,
                        air_hits: 0,
                        guns_lost: 0,
                        armour_lost: 0,
                        armour_repair_at: None,
                        guns_repair_at: None,
                        red_intel_until: None,
                        captured_at: None,
                    });
                    places.len() - 1
                }
            };
            places[p].members.push(s.object);
            if s.kind == SiteKind::Airfield && places[p].airfield.is_none() {
                places[p].airfield = Some(s.object);
                // The airfield is the place's centre (the insertions land there).
                places[p].x = s.x;
                places[p].y = s.y;
            }
            s.place = Some(p as PlaceId);
        }
        // A forward arming and refuelling point stands on the ground of the nearest place of
        // its side: whoever holds that holds it (`owner`).
        for s in sites.iter_mut().filter(|s| s.kind == SiteKind::Farp) {
            s.place = places
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == s.side)
                .min_by_key(|(_, p)| dist(p.x - s.x, p.y - s.y))
                .map(|(i, _)| i as PlaceId);
        }
        // SAM sites defend the nearest place of their side.
        for s in sites.iter_mut().filter(|s| s.kind == SiteKind::Sam) {
            let near = places
                .iter()
                .enumerate()
                .filter(|(_, p)| p.owner == s.side)
                .map(|(i, p)| (i, dist(p.x - s.x, p.y - s.y)))
                .filter(|&(_, d)| d < SITE_ASSOCIATION)
                .min_by_key(|&(_, d)| d);
            if let Some((p, _)) = near {
                s.place = Some(p as PlaceId);
                places[p].defences.push(s.object);
            }
        }
        let skill = setup.opponents.min(3) as u32;
        let mut c = Self {
            rng: Rng::new(setup.seed ^ 0xCA4D_5EED),
            setup,
            roster: None,
            clock: 0.0,
            sites,
            places,
            board: Vec::new(),
            plans: Vec::new(),
            insertions: Vec::new(),
            players: vec![PlayerSlot { id: PlayerId(0), name: "Player".into(), sortie: None }],
            history: Vec::new(),
            console_kills: Vec::new(),
            uid: 0,
            log: Vec::new(),
            chat: Vec::new(),
            next_id: 1,
            board_at: f64::MIN,
            patrol_at: 0.0,
            auto_insert_at: 0.0,
            patrols: Vec::new(),
            caps: Vec::new(),
            cap_lockout: Vec::new(),
            air_tracks: Vec::new(),
            scramble_alert: Vec::new(),
            raids: Vec::new(),
            enemy_insert_at: 0.0,
            raid_at: 0.0,
            sead_at: f64::MIN,
            patriots_lost: Vec::new(),
            patriot_repairs: Vec::new(),
            crew: crate::Crew::default(),
            start: Default::default(),
            helo_cover: Vec::new(),
            helo_escorts: Vec::new(),
            war_log: Vec::new(),
            outcome: None,
            blue: Forces::start(FIGHTERS_START),
            red: Forces::start(FIGHTERS_START + ENEMY_FIGHTERS_PER_SKILL * skill),
            resupply_at: 0.0,
            income_at: 0.0,
            downed: Vec::new(),
            rules: None,
            awacs: None,
            airborne: Vec::new(),
            awacs_at: 0.0,
            awacs_down: Vec::new(),
            drones_at: 0.0,
            missile_strikes: Vec::new(),
            iskander_at: 0.0,
            kh101_at: 0.0,
            launch_site_at: 0.0,
            batteries: Vec::new(),
            battery_at: f64::MIN,
            defence_stock: Vec::new(),
            supply_requests: Vec::new(),
            deployments: Vec::new(),
            convoys: Vec::new(),
            convoy_at: [0.0; 2],
            armour: armour_start(),
            armour_short: [false; 2],
            ai_missions: Vec::new(),
            red_board: Vec::new(),
            frags: Vec::new(),
            runway_at: [0.0; 2],
            stocks: Default::default(),
            production: [None; 2],
            production_target: [None; 2],
            cargo_runs: Vec::new(),
            cut_roads: Vec::new(),
            supply_log: Default::default(),
            trucks: Default::default(),
            cargo_lost: Vec::new(),
            cargo_cooldown: Vec::new(),
            site_magazines: Vec::new(),
            site_demand: Default::default(),
            ai_rush: Vec::new(),
            munition_log: Default::default(),
            facilities: Vec::new(),
            red_facility_at: None,
            terrain: Terrain::default(),
        };
        c.start = c.measure_start();
        // An outnumbered friendly side starts with more fighters.
        c.blue.fighters = c.fighters_start(Side::Blue);
        c.note(text!("cl-campaign-started"));
        c
    }

    pub(crate) fn id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub(crate) fn note(&mut self, text: Text) {
        self.log.push(LogEntry { time: self.clock, text });
        if self.log.len() > LOG_SIZE {
            let extra = self.log.len() - LOG_SIZE;
            self.log.drain(..extra);
        }
    }

    /// A coop chat message into the campaign's history (the last `LOG_SIZE` are kept).
    pub fn add_chat(&mut self, from: &str, text: &str) {
        self.chat.push(ChatEntry { time: self.clock, from: from.into(), text: text.into() });
        if self.chat.len() > LOG_SIZE {
            let extra = self.chat.len() - LOG_SIZE;
            self.chat.drain(..extra);
        }
    }

    pub fn site(&self, object: ObjectId) -> Option<&Site> {
        self.sites.iter().find(|s| s.object == object)
    }

    pub(crate) fn site_mut(&mut self, object: ObjectId) -> Option<&mut Site> {
        self.sites.iter_mut().find(|s| s.object == object)
    }

    pub fn place(&self, p: PlaceId) -> Option<&Place> {
        self.places.get(p as usize)
    }

    /// Who owns a world object now (its place's owner, else its own side); None when the
    /// campaign does not track it.
    pub fn owner(&self, object: ObjectId) -> Option<Side> {
        let s = self.site(object)?;
        Some(match (s.kind, s.place) {
            (SiteKind::City | SiteKind::Airfield | SiteKind::Farp, Some(p)) => {
                self.places[p as usize].owner
            }
            _ => s.side,
        })
    }

    /// The forward arming and refuelling points the players' helicopters fly from: those on
    /// friendly ground.
    pub fn farps(&self) -> Vec<ObjectId> {
        self.sites
            .iter()
            .filter(|s| s.kind == SiteKind::Farp && s.alive())
            .filter(|s| self.owner(s.object) == Some(Side::Blue))
            .map(|s| s.object)
            .collect()
    }

    /// Bases a player flies `aircraft` from: the players' bases, and for a helicopter the
    /// forward arming and refuelling points.
    pub fn player_bases_for(&self, aircraft: Aircraft) -> Vec<ObjectId> {
        let mut v = self.player_bases();
        if aircraft.helicopter() {
            v.extend(self.farps());
        }
        v
    }

    /// The base of `aircraft` nearest to a point: a helicopter's may be a forward arming and
    /// refuelling point.
    pub fn nearest_player_base_for(&self, aircraft: Aircraft, x: i32, y: i32) -> Option<ObjectId> {
        self.player_bases_for(aircraft).into_iter().min_by_key(|&b| {
            let s = self.site(b).expect("base is a site");
            dist(s.x - x, s.y - y)
        })
    }

    /// Bases a side flies from: its intact airfields and its carriers.
    pub fn bases(&self, side: Side) -> Vec<ObjectId> {
        self.sites
            .iter()
            .filter(|s| s.alive() && matches!(s.kind, SiteKind::Airfield | SiteKind::Carrier))
            .filter(|s| self.owner(s.object) == Some(side))
            .map(|s| s.object)
            .collect()
    }

    /// Bases the players fly from: every friendly airfield and carrier, bombed or not (a raid
    /// grounds the AI's aircraft there, never the players).
    pub fn player_bases(&self) -> Vec<ObjectId> {
        self.sites
            .iter()
            .filter(|s| !s.removed && matches!(s.kind, SiteKind::Airfield | SiteKind::Carrier))
            .filter(|s| self.owner(s.object) == Some(Side::Blue))
            .map(|s| s.object)
            .collect()
    }

    /// The players' base nearest to a point.
    pub fn nearest_player_base(&self, x: i32, y: i32) -> Option<ObjectId> {
        self.player_bases().into_iter().min_by_key(|&b| {
            let s = self.site(b).expect("base is a site");
            dist(s.x - x, s.y - y)
        })
    }

    /// The side's base nearest to a point (None when it has none).
    pub fn nearest_base(&self, side: Side, x: i32, y: i32) -> Option<ObjectId> {
        self.bases(side).into_iter().min_by_key(|&b| {
            let s = self.site(b).expect("base is a site");
            dist(s.x - x, s.y - y)
        })
    }

    /// The players' plan for an offer.
    pub fn plan(&self, offer: u32) -> Option<&MissionPlan> {
        self.plans.iter().find(|p| p.offer == offer)
    }

    /// The sortie a player is flying.
    pub fn sortie(&self, player: PlayerId) -> Option<&Sortie> {
        self.players.iter().find(|p| p.id == player).and_then(|p| p.sortie.as_ref())
    }

    /// A player joining under `name`: his slot (and record) if he played before, else a new
    /// one below `max`; with none left, the slot of a player not `busy` and not flying (his
    /// record stays his, under his name). None: no room.
    pub fn join(
        &mut self,
        name: &str,
        max: usize,
        busy: impl Fn(PlayerId) -> bool,
    ) -> Option<PlayerId> {
        if let Some(p) = self.players.iter().find(|p| p.name.eq_ignore_ascii_case(name)) {
            return Some(p.id);
        }
        let max = max.min(u8::MAX as usize + 1);
        let free =
            (0..max).map(|k| PlayerId(k as u8)).find(|id| self.players.iter().all(|p| p.id != *id));
        let id = match free {
            Some(id) => id,
            None => {
                let id = self
                    .players
                    .iter()
                    .filter(|p| (p.id.0 as usize) < max && p.sortie.is_none() && !busy(p.id))
                    .map(|p| p.id)
                    .next()?;
                // The record stays with the pilot who had the slot.
                let old = self.slot_mut(id).name.clone();
                for r in self.history.iter_mut().filter(|r| r.player == id && r.pilot.is_empty()) {
                    r.pilot = old.clone();
                }
                id
            }
        };
        self.slot_mut(id).name = name.to_string();
        Some(id)
    }

    /// Renames a player (the local pilot's name).
    pub fn rename(&mut self, player: PlayerId, name: &str) {
        let old = self.slot_mut(player).name.clone();
        for r in self.history.iter_mut().filter(|r| r.player == player) {
            if r.pilot.is_empty() || r.pilot.eq_ignore_ascii_case(&old) {
                r.pilot = name.to_string();
            }
        }
        self.slot_mut(player).name = name.to_string();
    }

    /// A player's name for the news, "A pilot" (translated) without one.
    pub(crate) fn who(&self, player: PlayerId) -> Text {
        self.player_name(player).map_or_else(|| text!("cl-a-pilot"), Text::raw)
    }

    pub fn player_name(&self, player: PlayerId) -> Option<&str> {
        self.players.iter().find(|p| p.id == player).map(|p| p.name.as_str())
    }

    /// A player's finished sorties (oldest first).
    pub fn records(&self, player: PlayerId) -> impl Iterator<Item = &SortieRecord> {
        let name = self.player_name(player).unwrap_or("").to_string();
        self.history.iter().filter(move |r| {
            r.player == player && (r.pilot.is_empty() || r.pilot.eq_ignore_ascii_case(&name))
        })
    }

    pub(crate) fn slot_mut(&mut self, player: PlayerId) -> &mut PlayerSlot {
        if let Some(i) = self.players.iter().position(|p| p.id == player) {
            return &mut self.players[i];
        }
        self.players.push(PlayerSlot {
            id: player,
            name: format!("Player {}", player.0 + 1),
            sortie: None,
        });
        self.players.last_mut().expect("just pushed")
    }

    /// Hours of the day for the sky (the sky's clock runs `sky_ratio` times faster).
    pub fn sky_hours(&self) -> f64 {
        self.setup.start_hour as f64 + self.clock * self.setup.sky_ratio as f64 / 3600.0
    }

    /// Places a side holds / all capturable places (for the war map's score line).
    pub fn held(&self, side: Side) -> usize {
        self.places.iter().filter(|p| p.owner == side).count()
    }

    pub fn insertion(&self, id: u32) -> Option<&Insertion> {
        self.insertions.iter().find(|i| i.id == id)
    }

    /// A side's materiel and aircraft (the neutrals have none: the enemy's).
    pub fn forces(&self, side: Side) -> &Forces {
        if side == Side::Blue { &self.blue } else { &self.red }
    }

    pub(crate) fn forces_mut(&mut self, side: Side) -> &mut Forces {
        if side == Side::Blue { &mut self.blue } else { &mut self.red }
    }

    pub fn downed_pilot(&self, id: u32) -> Option<&Downed> {
        self.downed.iter().find(|d| d.id == id)
    }

    pub fn supply_request(&self, id: u32) -> Option<&SupplyRequest> {
        self.supply_requests.iter().find(|r| r.id == id)
    }

    pub fn deployment(&self, id: u32) -> Option<&Deployment> {
        self.deployments.iter().find(|d| d.id == id)
    }

    pub fn raid(&self, id: u32) -> Option<&Raid> {
        self.raids.iter().find(|r| r.id == id)
    }

    /// Seconds the end of the campaign has been on the screen (None: the war goes on).
    pub fn ended_for(&self) -> Option<f64> {
        self.outcome.map(|o| (self.clock - o.at).max(0.0))
    }

    /// Recon intelligence on a world object (it or its place was photographed recently).
    pub fn has_intel(&self, object: ObjectId) -> bool {
        self.site(object)
            .and_then(|s| s.place)
            .and_then(|p| self.place(p))
            .is_some_and(|p| p.intel(self.clock))
    }
}

/// Plain Euclidean distance in map units (no integer approximation needed here).
pub fn dist(dx: i32, dy: i32) -> i32 {
    ((dx as f64).hypot(dy as f64)) as i32
}
