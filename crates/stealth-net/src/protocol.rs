//! The coop messages and their encoding (CBOR, LZ4-compressed when large).

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use stealth_campaign::{
    Aircraft, CampaignState, DefenceKind, FragTarget, MissionKind, PlaceId, PlayerId, RoutePoint,
    Sortie,
};
use stealth_host::{HostEvent, Rules, Stores};
use stealth_sim::claims::GunHit;
use stealth_sim::crew::{CrewCmd, Seat};
use stealth_sim::net::{PilotSnap, PilotTick, WorldFast, WorldSlow};
use stealth_sim::station::StationCmd;
use stealth_sim::{Commands, PlayerState, SimEvent};

pub use crate::voice::VoicePacket;

/// Changes with every change of the messages: client and server must agree.
pub const PROTOCOL: u16 = 122;
pub const DEFAULT_PORT: u16 = 28989;
/// Players a server takes at most.
pub const MAX_PLAYERS: usize = stealth_sim::MAX_PILOTS;
/// A player who dropped out keeps his aircraft this long for his return (seconds).
pub const GRACE: f32 = 30.0;
/// Characters a chat message has at most.
pub const MAX_CHAT: usize = 120;

/// A player's message to the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ToServer {
    Hello {
        protocol: u16,
        name: String,
    },
    /// The flight model's report of one frame (numbered), with the commands of the last few
    /// frames again (a lost packet loses no trigger press).
    Input {
        seq: u32,
        state: PlayerState,
        recent: Vec<(u32, Commands)>,
    },
    TakeMission {
        offer: u32,
        base: Option<u16>,
        aircraft: Aircraft,
        stores: Option<Stores>,
        /// How many AI wingmen of his aircraft come along (0-3).
        #[serde(default)]
        wingmen: u8,
        /// He starts on the apron and taxies out (else lined up on the runway).
        #[serde(default)]
        apron: bool,
    },
    OrderInsertion {
        place: PlaceId,
    },
    /// Call in AI SEAD for an offer's place.
    RequestSupport {
        offer: u32,
    },
    /// Designate a new site (a Patriot battery, a Gepard, a drone command center) with its
    /// helipad at (x, y), map units.
    DesignateSite {
        x: i32,
        y: i32,
        #[serde(alias = "patriot")]
        kind: DefenceKind,
    },
    /// Build new site `id` at once for materiel.
    FastTrackSite {
        id: u32,
    },
    /// Frag a mission of his own: its kind and the target picked on the map.
    Frag {
        kind: MissionKind,
        target: FragTarget,
    },
    /// Take back a frag of his (its id).
    CancelFrag {
        id: u32,
    },
    /// Order `count` Tomahawks from the carrier group at the target picked on the map.
    OrderTomahawks {
        target: FragTarget,
        count: u8,
    },
    /// The crate of load `leg` of new site `id` hooked under his helicopter.
    HookCrate {
        id: u32,
        leg: u8,
    },
    /// It is set down at (`east`, `north`) metres from the site's helipad, heading `heading`.
    DropCrate {
        id: u32,
        leg: u8,
        east: f32,
        north: f32,
        heading: f32,
    },
    /// Plan a mission of the board with the others on it, from a base (None: plan none).
    Select {
        offer: Option<u32>,
        base: u16,
    },
    /// Change the base and route of the mission he plans.
    Plan {
        offer: u32,
        base: u16,
        route: Vec<RoutePoint>,
    },
    /// Share the planner's aircraft and stores with the others on his plan.
    ShareLoadout {
        offer: u32,
        aircraft: Aircraft,
        realistic: bool,
        stores: Vec<Option<u8>>,
    },
    /// End the sortie (the simulation's outcome codes: 0 landed, 1 crashed, 7 aborted).
    EndSortie {
        outcome: u8,
    },
    /// In the air: take an urgent mission instead (the AWACS's divert).
    Retask {
        offer: u32,
    },
    /// Take over aircraft `tag` of a friendly AI flight in the air, with stores (None: the
    /// mission's).
    TakeControl {
        tag: u32,
        stores: Option<Stores>,
        /// The seat he takes (the gunner's: the AI flies on for him).
        #[serde(default)]
        seat: Seat,
    },
    /// In the air: leave the aircraft to the AI (it flies the mission on).
    LeaveAircraft,
    /// Landed at a friendly base: rearm and refuel.
    Rearm {
        stores: Stores,
    },
    /// One of his own gun rounds hit (he flies them himself; the server checks).
    Hit(GunHit),
    /// A chat message to the others.
    Chat {
        text: String,
    },
    /// At a friendly air defence console: man it, leave it, fight it.
    Station(StationCmd),
    /// A radio call to his AI wingman.
    Wing(stealth_sim::wingman::WingCmd),
    /// He asks the AWACS for fighters (`stealth_sim::awacs`).
    Reinforce,
    /// A seat in an aircraft: sit at another's gunner's console, leave it, move seats, the
    /// console (its aim goes unreliable, often).
    Crew(CrewCmd),
    /// A Seahawk crew's sensor command (`stealth_sim::asw`): buoys, sonar, MAD, torpedo, route.
    Asw(stealth_sim::asw::AswCmd),
    /// A piece of his radio transmission (unreliable).
    Voice(VoicePacket),
    /// What his aircraft is painted with (said when he takes off in it, and when he changes it).
    Livery(LiveryNote),
    Bye,
}

/// What a player paints his aircraft of a type with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveryNote {
    /// The type (`f16`, `stealth_livery::Catalogue::type_of`).
    pub aircraft: String,
    pub choice: LiveryChoice,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LiveryChoice {
    /// The theater's.
    Automatic,
    /// The plain model.
    Unpainted,
    /// One of the game's, by name.
    Game(String),
    /// One he painted: the livery's JSON.
    Own(String),
}

impl LiveryNote {
    /// Whether it may be passed on (the server) and painted (the players): names that are names,
    /// a livery within its limits.
    pub fn check(&self) -> bool {
        let name = |s: &str| {
            let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
            !s.is_empty() && s.len() <= 32 && s.chars().all(ok)
        };
        name(&self.aircraft)
            && match &self.choice {
                LiveryChoice::Automatic | LiveryChoice::Unpainted => true,
                LiveryChoice::Game(id) => name(id),
                LiveryChoice::Own(json) => stealth_livery::Livery::from_json(json).is_ok(),
            }
    }
}

/// Where a returning player's aircraft is: his sortie and the simulation's view of him.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resume {
    pub sortie: Sortie,
    pub state: PlayerState,
}

/// A player as the others see him.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub status: PlayerStatus,
    /// Round trip (ms); 0 for the host's own player.
    pub ping: u16,
    /// The host's own player (listen server).
    pub host: bool,
    /// What the server sends him (bytes a second).
    #[serde(default)]
    pub rate: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlayerStatus {
    /// On the Ops screen.
    Ops,
    Flying {
        title: stealth_i18n::Text,
        aircraft: Aircraft,
    },
    /// At the gunner's console of another's aircraft.
    Crew {
        title: stealth_i18n::Text,
        aircraft: Aircraft,
        pilot: String,
    },
    /// Dropped out: his aircraft waits this many seconds more.
    Reconnecting {
        seconds: u16,
    },
}

/// The server's message to a player.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToClient {
    Welcome {
        id: PlayerId,
        server: String,
        rules: Rules,
        state: Box<CampaignState>,
        /// He comes back within the grace period: his sortie goes on.
        resume: Option<Resume>,
        /// The pilot roster's totals of the server's other campaigns (the best and this
        /// campaign's pilots): the all-time scores with `state`'s
        /// (`stealth_campaign::all_time`).
        earlier: Vec<stealth_campaign::RosterPilot>,
    },
    /// `reason` in English (what an older game version reads), `text` translated where it is
    /// shown.
    Reject {
        reason: String,
        #[serde(default)]
        text: Option<stealth_i18n::Text>,
    },
    /// What moves and the player's own state, a few times a second (unreliable). `step`: the
    /// server's frame; `pilot` only when it changed (and now and then).
    Fast {
        step: u32,
        world: WorldFast,
        tick: PilotTick,
        pilot: Option<Box<PilotSnap>>,
    },
    /// What changed now and then.
    Slow(WorldSlow),
    /// The simulation's events for this player.
    Events(Vec<SimEvent>),
    /// The campaign's news, and the player's sorties.
    Host(HostEvent),
    /// The whole campaign (now and then: the board, the places, the log).
    Campaign(Box<CampaignState>),
    /// A command failed.
    /// A command failed: why, translated where it is shown.
    Error(stealth_i18n::Text),
    Roster(Vec<PlayerInfo>),
    /// Another player's chat message.
    Chat {
        from: String,
        text: String,
    },
    /// A piece of another player's radio transmission (unreliable).
    Voice {
        from: PlayerId,
        packet: VoicePacket,
    },
    /// What another player's aircraft is painted with.
    Livery {
        from: PlayerId,
        note: LiveryNote,
    },
    Shutdown(stealth_i18n::Text),
}

/// A message's bytes: a flag (1 compressed) and CBOR.
pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    let mut cbor = Vec::new();
    if ciborium::into_writer(msg, &mut cbor).is_err() {
        return Vec::new();
    }
    if cbor.len() > 200 {
        let mut out = vec![1];
        out.extend(lz4_flex::compress_prepend_size(&cbor));
        out
    } else {
        let mut out = vec![0];
        out.extend(cbor);
        out
    }
}

/// Bytes a client's message is at most once unpacked (they are all small), and a server's
/// (the whole campaign comes so).
pub const MAX_FROM_CLIENT: usize = 1 << 20;
pub const MAX_FROM_SERVER: usize = 64 << 20;

/// A server's message (unpacked to `MAX_FROM_SERVER` bytes at most).
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    decode_within(bytes, MAX_FROM_SERVER)
}

/// A message that unpacks to `max` bytes at most (None if it says it is bigger: its size
/// comes first and is believed only that far).
pub fn decode_within<T: DeserializeOwned>(bytes: &[u8], max: usize) -> Option<T> {
    let (&flag, body) = bytes.split_first()?;
    match flag {
        0 if body.len() <= max => ciborium::from_reader(body).ok(),
        1 => {
            let size = u32::from_le_bytes(body.get(..4)?.try_into().ok()?) as usize;
            if size > max {
                return None;
            }
            let raw = lz4_flex::decompress_size_prepended(body).ok()?;
            ciborium::from_reader(raw.as_slice()).ok()
        }
        _ => None,
    }
}

/// A chat message as it goes out: on one line, without control characters, `MAX_CHAT`
/// characters at most (empty: nothing to send).
pub fn chat_text(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(MAX_CHAT).collect::<String>().trim().to_string()
}

/// Adds frame `b`'s one-shot commands to `a`'s (keys pressed in either).
pub fn merge_commands(a: &mut Commands, b: &Commands) {
    a.fire |= b.fire;
    a.gun |= b.gun;
    a.trigger |= b.trigger;
    a.flare |= b.flare;
    a.chaff |= b.chaff;
    a.decoy |= b.decoy;
    a.toggle_irj ^= b.toggle_irj;
    a.toggle_ecm ^= b.toggle_ecm;
    a.toggle_bay ^= b.toggle_bay;
    a.next_bay |= b.next_bay;
    a.designate |= b.designate;
    a.next_target |= b.next_target;
    a.nearest_target |= b.nearest_target;
    a.clear_target |= b.clear_target;
    a.camera_dir = b.camera_dir.or(a.camera_dir);
    a.select = b.select.or(a.select);
    a.jettison |= b.jettison;
    a.iff |= b.iff;
    a.eject |= b.eject;
    a.lock_object = b.lock_object.or(a.lock_object);
    a.lock_unit = b.lock_unit.or(a.lock_unit);
    a.lock_pilot = b.lock_pilot.or(a.lock_pilot);
    if b.designate_at.is_some() {
        a.designate_exact = b.designate_exact;
    }
    if b.designate_at.is_some() || b.designate_unit.is_some() {
        a.designate_radar = b.designate_radar;
    }
    a.designate_at = b.designate_at.or(a.designate_at);
    // Not in a coop game: invulnerability and the training resupply.
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The air defence consoles' commands and state go over the wire.
    #[test]
    fn liveries_are_checked() {
        let note = |aircraft: &str, choice| LiveryNote { aircraft: aircraft.into(), choice };
        let own = stealth_livery::Livery::new("Mine", "f16", vec![]).to_json();
        for good in [
            note("f16", LiveryChoice::Automatic),
            note("f16", LiveryChoice::Game("usaf_hill_grey".into())),
            note("f16", LiveryChoice::Own(own.clone())),
        ] {
            assert!(good.check(), "{good:?}");
            let m = ToServer::Livery(good);
            assert_eq!(decode_within::<ToServer>(&encode(&m), MAX_FROM_CLIENT), Some(m));
        }
        for bad in [
            note("", LiveryChoice::Automatic),
            note("../f16", LiveryChoice::Unpainted),
            note("f16", LiveryChoice::Game("x".repeat(40))),
            note("f16", LiveryChoice::Own("{}".into())),
            note("f16", LiveryChoice::Own(own.replace("Mine", &"x".repeat(300_000)))),
        ] {
            assert!(!bad.check());
        }
    }

    #[test]
    fn station_messages_survive_encoding() {
        use stealth_sim::station::{DefenceState, Guidance, Station, StationCmd};
        use stealth_sim::uav::{UavKind, UavWp, WpKind};
        let route = vec![
            UavWp { x: 0x1000, y: 0x2000, alt: 800.0, kind: WpKind::Nav },
            UavWp { x: 0x1100, y: 0x2040, alt: 300.0, kind: WpKind::Terminate },
        ];
        for cmd in [
            StationCmd::Fire { launcher: Some(3) },
            StationCmd::Slew { az: 0.5, el: -0.25 },
            StationCmd::Burst,
            StationCmd::Launch { kind: UavKind::Fp2, route: route.clone() },
            StationCmd::Launch { kind: UavKind::Interceptor, route: route.clone() },
            StationCmd::Launch { kind: UavKind::X12, route: route.clone() },
            StationCmd::Route { uav: 4, route },
            StationCmd::Next { uav: 4, wp: 1 },
            StationCmd::Manual { uav: 2, on: true },
            StationCmd::Fly { uav: 2, roll: -0.5, pitch: 0.25, yaw: 0.5, throttle: 0.75 },
            StationCmd::UavLock { uav: 2, on: true },
        ] {
            let m = ToServer::Station(cmd);
            assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        }
        for cmd in [
            CrewCmd::Join { owner: 3 },
            CrewCmd::Leave,
            CrewCmd::Seat(Seat::Gunner),
            CrewCmd::Aim(stealth_sim::crew::GunnerAim {
                pod: Some(stealth_sim::PodAim {
                    heading: 0x4000,
                    pitch: -0x800,
                    ground: Some((5, 6)),
                }),
                trigger: true,
                gun: 1,
                station: Some(2),
                helmet: Some(stealth_sim::PodAim { heading: 0x3000, pitch: -0x400, ground: None }),
                gun_pod: true,
                jam: Some(stealth_sim::jamming::JamInput {
                    on: true,
                    pods: [Some(stealth_sim::jamming::JamTarget::Sector(0x2000)), None, None],
                }),
            }),
            CrewCmd::Pod(stealth_sim::crew::SharedPod {
                by: 2,
                heading: 0x1234,
                pitch: -0x321,
                at: Some((400_000, 500_000)),
                track: Some(7),
            }),
            CrewCmd::Fire { station: 4 },
            CrewCmd::Dispense { flare: true, chaff: false },
            CrewCmd::Designate { at: Some((0x1000, 0x2000)), unit: None },
            CrewCmd::Designate { at: None, unit: Some(17) },
            CrewCmd::Lock(stealth_sim::crew::CrewLock {
                at: Some((0x1000, 0x2000)),
                exact: true,
                radar: true,
                ..Default::default()
            }),
            CrewCmd::Lock(stealth_sim::crew::CrewLock { pilot: Some(3), ..Default::default() }),
            CrewCmd::Lock(stealth_sim::crew::CrewLock { clear: true, ..Default::default() }),
        ] {
            let m = ToServer::Crew(cmd);
            assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        }
        // The Seahawk crew's sensor commands, and the hunt as the crews see it.
        {
            use stealth_sim::asw::*;
            for cmd in [
                AswCmd::DropBuoy {
                    kind: BuoyKind::Dicass,
                    deep: true,
                    at: Some((120_000, 98_000)),
                },
                AswCmd::BuoyMode { id: 3, active: true },
                AswCmd::Dip(true),
                AswCmd::DipDepth(90),
                AswCmd::Program(TorpProgram {
                    heading: Some(270),
                    delay: 20,
                    pattern: Pattern::Snake,
                    ceiling: 40,
                    floor: 200,
                }),
                AswCmd::Release { station: 2 },
                AswCmd::Route {
                    rev: 4,
                    points: vec![(1, 2), (300_000, -5)],
                    drops: vec![(1, BuoyKind::Difar, true)],
                },
            ] {
                let m = ToServer::Asw(cmd);
                assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
            }
            let asw = Asw {
                buoys: vec![Buoy {
                    id: 2,
                    kind: BuoyKind::Difar,
                    at: [1000.5, 2000.25],
                    depth: 120.0,
                    sample: Sample {
                        seq: 9,
                        noise: 48,
                        lines: vec![Line {
                            snr: 7,
                            bearing: Some(41),
                            range: None,
                            doppler: 0,
                            freqs: [50, 15],
                            ..Default::default()
                        }],
                        ping: false,
                        ..Default::default()
                    },
                    ..Default::default()
                }],
                crews: vec![AswCrew {
                    owner: 1,
                    route: vec![(5, 6)],
                    route_rev: 2,
                    tracks: vec![Track {
                        n: 1,
                        at: [3.0, 4.0],
                        vel: [1.0, 0.5],
                        err: 120.0,
                        last: 30.0,
                    }],
                    ..Default::default()
                }],
                ..Default::default()
            };
            let w = WorldFast { asw: asw.clone(), ..Default::default() };
            assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().asw, asw);
        }
        let m = ToServer::TakeControl { tag: 9, stores: None, seat: Seat::Gunner };
        assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        let defence = DefenceState {
            stock2: vec![0, 3],
            stock3: vec![0, 6],
            stock4: vec![0, 4],
            stations: vec![Station {
                unit: 4,
                pilot: 1,
                lock: Some(9),
                mode: Guidance::SemiActive,
                burst: 0,
                due: 0.0,
                slew: [0.5, 0.0],
                manual: true,
                radar_off: true,
            }],
            stock: vec![8, 0, 0, 0, 640],
            refill: vec![0.0, 120.0, 0.0, 0.0, 0.0],
            uavs: Vec::new(),
            uav_serial: 3,
            uav_known: vec![stealth_sim::uav::Seen::Aaa(2), stealth_sim::uav::Seen::Object(40)],
            crews: vec![stealth_sim::crew::Crew { owner: 0, seat: Seat::Pilot, gunner: Some(2) }],
        };
        let slow = WorldSlow {
            aaa_len: 5,
            defence: Some((defence.clone(), vec![0, 4, 0, 3, 640])),
            ..Default::default()
        };
        let back = match decode::<ToClient>(&encode(&ToClient::Slow(slow))) {
            Some(ToClient::Slow(s)) => s,
            _ => panic!("the slow state does not decode"),
        };
        assert_eq!(back.defence, Some((defence, vec![0, 4, 0, 3, 640])));
    }

    #[test]
    fn messages_survive_encoding() {
        let m = ToServer::Input {
            seq: 7,
            state: PlayerState { x: 123_456, altitude: 3000, ..Default::default() },
            recent: vec![(6, Commands { fire: true, ..Default::default() })],
        };
        assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        // Explicit DLIR illumination, including its off state, survives the pilot input.
        for laser in [
            stealth_sim::LaserDesignation::Off,
            stealth_sim::LaserDesignation::Object(5),
            stealth_sim::LaserDesignation::Point(100, 200),
            stealth_sim::LaserDesignation::Unit(7),
        ] {
            let m = ToServer::Input {
                seq: 8,
                state: PlayerState { lgb_laser: Some(laser), ..Default::default() },
                recent: Vec::new(),
            };
            assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        }
        // SIGINT reports DLIR independently of laser illumination, including interruptions.
        for track in [
            stealth_sim::sigint::Track::None,
            stealth_sim::sigint::Track::Masked,
            stealth_sim::sigint::Track::Memory,
            stealth_sim::sigint::Track::Object(5),
        ] {
            let m = ToServer::Input {
                seq: 9,
                state: PlayerState { sigint: Some(track), ..Default::default() },
                recent: Vec::new(),
            };
            assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        }
        // The SLAM-ER page's channels and slew.
        let prog = stealth_sim::slam::SlamProgram { flt: 2, seeker_nm: 8, target: 1 };
        let slam = stealth_sim::slam::SlamInput { sel: 3, prog: [prog; 4], steer: (-90, 40) };
        let m = ToServer::Input {
            seq: 8,
            state: PlayerState { slam: Some(slam), ..Default::default() },
            recent: Vec::new(),
        };
        assert_eq!(decode::<ToServer>(&encode(&m)), Some(m));
        let plan = ToServer::Plan {
            offer: 3,
            base: 40,
            route: vec![RoutePoint { x: 1, y: -2, kind: stealth_campaign::RouteKind::Land }],
        };
        assert_eq!(decode::<ToServer>(&encode(&plan)), Some(plan));
        let share = ToServer::ShareLoadout {
            offer: 3,
            aircraft: stealth_campaign::Aircraft::F16,
            realistic: false,
            stores: vec![Some(2), None, Some(9)],
        };
        assert_eq!(decode::<ToServer>(&encode(&share)), Some(share));
        let chat = ToServer::Chat { text: "Wheels up".into() };
        assert_eq!(decode::<ToServer>(&encode(&chat)), Some(chat));
        let big = ToClient::Error(stealth_i18n::Text::raw("x".repeat(5000)));
        let text = ToClient::Error(stealth_i18n::text!("ce-not-enemy", place = "Wittstock"));
        assert_eq!(
            format!("{:?}", decode::<ToClient>(&encode(&text))),
            format!("{:?}", Some(text))
        );
        let bytes = encode(&big);
        assert!(bytes.len() < 500 && bytes[0] == 1);
        assert_eq!(format!("{:?}", decode::<ToClient>(&bytes)), format!("{:?}", Some(big)));
    }

    #[test]
    fn a_message_that_says_it_is_huge_is_not_unpacked() {
        let hello = ToServer::Hello { protocol: PROTOCOL, name: "x".repeat(300) };
        let bytes = encode(&hello);
        assert_eq!(bytes[0], 1, "compressed");
        assert_eq!(decode_within::<ToServer>(&bytes, MAX_FROM_CLIENT), Some(hello));
        // 4 GiB said, a few bytes sent: refused before anything is allocated.
        let mut bomb = vec![1];
        bomb.extend_from_slice(&u32::MAX.to_le_bytes());
        bomb.extend_from_slice(&[0x1f, 0, 1, 0]);
        assert_eq!(decode_within::<ToServer>(&bomb, MAX_FROM_CLIENT), None);
        assert_eq!(decode::<ToServer>(&bomb), None);
        // Uncompressed, too big.
        let mut raw = vec![0];
        raw.extend(std::iter::repeat_n(0u8, 64));
        assert_eq!(decode_within::<ToServer>(&raw, 16), None);
    }

    #[test]
    fn chat_text_is_one_short_line() {
        assert_eq!(chat_text("  Hi\nthere\t "), "Hithere");
        assert_eq!(chat_text(&"x".repeat(500)).len(), MAX_CHAT);
        assert_eq!(chat_text(" \r "), "");
    }

    #[test]
    fn jp233_dispensers_submunitions_and_mines_reach_the_others() {
        use stealth_sim::jp233::{Bomblet, Jp233, Kind, Mine, Run};
        let jp = Jp233 {
            runs: vec![Run { owner: 1, station: 2, craters: 10, mines: 20, t: 1.25 }],
            bomblets: vec![Bomblet {
                id: 4,
                kind: Kind::Mine,
                p: [100.0, 200.0, 50.5],
                v: [80.0, -2.0, -18.0],
                t: 0.5,
                owner: 1,
            }],
            mines: vec![Mine { id: 7, p: [1.0, 2.0, 3.0], owner: 1, left: 42.0 }],
            next_id: 7,
            ..Default::default()
        };
        let w = WorldFast { jp233: jp.clone(), ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().jp233, jp);
        assert_eq!(
            encode(&WorldFast::default()),
            encode(&WorldFast { jp233: Jp233::default(), ..Default::default() })
        );
    }

    /// Two full JP233 loads, far apart: small in a message, each where it was to a decimetre.
    #[test]
    fn hundreds_of_jp233_submunitions_stay_small() {
        use stealth_sim::jp233::{Bomblet, Jp233, Mine};
        let at = |k: u16| {
            let far = if k < 245 { 0.0 } else { 90_000.0 };
            [far + 300_000.0 + k as f32 * 1.37, 200_000.0 - k as f32 * 2.71, 61.3 + k as f32 * 0.1]
        };
        let v = [80.12, -200.7, -18.3];
        let jp = Jp233 {
            bomblets: (0..490)
                .map(|id| Bomblet { id, p: at(id), v, t: 1.3, owner: 3, ..Default::default() })
                .collect(),
            mines: (0..430).map(|id| Mine { id, p: at(id), owner: 3, left: 119.0 }).collect(),
            ..Default::default()
        };
        let bytes = encode(&WorldFast { jp233: jp.clone(), ..Default::default() });
        println!("{} bytes", bytes.len());
        assert!(bytes.len() < 14_000, "{} bytes", bytes.len());
        let got = decode::<WorldFast>(&bytes).unwrap().jp233;
        assert_eq!((got.bomblets.len(), got.mines.len()), (490, 430));
        let near = |a: [f32; 3], b: [f32; 3], d: f32| (0..3).all(|k| (a[k] - b[k]).abs() <= d);
        for (a, b) in jp.bomblets.iter().zip(&got.bomblets) {
            assert!(a.id == b.id && a.owner == b.owner && a.kind == b.kind);
            assert!(near(a.p, b.p, 0.1) && near(a.v, b.v, 0.03) && (a.t - b.t).abs() < 0.06);
        }
        assert!(jp.mines.iter().zip(&got.mines).all(|(a, b)| a.id == b.id && near(a.p, b.p, 0.1)));
    }

    #[test]
    fn cbu105_submunitions_and_skeets_reach_the_others() {
        use stealth_sim::sfw::{Blu108, Phase, Sfw, Skeet};
        let sfw = Sfw {
            blus: vec![Blu108 {
                id: 3,
                p: [100.0, 200.0, 900.5],
                v: [1.0, -2.0, -50.0],
                phase: Phase::Chute,
                t: 1.5,
                spin: 0.7,
                skeets: 4,
                owner: 1,
                salvo: 2,
            }],
            skeets: vec![Skeet { id: 9, p: [5.0, 6.0, 300.0], t: 0.4, ..Default::default() }],
            salvos: Vec::new(),
            next_id: 9,
        };
        let w = WorldFast { sfw: sfw.clone(), ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().sfw, sfw);
        // None in the air: nothing sent.
        assert_eq!(
            encode(&WorldFast::default()),
            encode(&WorldFast { sfw: Sfw::default(), ..Default::default() })
        );
    }

    #[test]
    fn other_pilots_keep_their_missile_slots_smoke_turret_and_stores() {
        use stealth_sim::Projectile;
        use stealth_sim::net::RemotePilot;
        let p = RemotePilot {
            mark: stealth_sim::ReportMark { frame: 70_000, rest: [-128, 5, 127], age: 40 },
            id: 2,
            view: Default::default(),
            gear_up: true,
            on_ground: false,
            door_anim: 2,
            lockheed: false,
            external_stores: true,
            helicopter: true,
            gunship: true,
            tornado: false,
            a10: false,
            comanche: false,
            harrier: false,
            nozzle: 0,
            kiowa: false,
            pylons: [0; 2],
            stores: Vec::new(),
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
            sweep: 0,
            gun_firing: true,
            gun_aim: Some((0x4000, -0x800)),
            catapult: 0,
            burning: false,
            smoke: 3,
            chute: None,
            missiles: vec![(3, Projectile { ttl: 40, spec: 5, ..Default::default() })],
            cms: Default::default(),
        };
        let w = WorldFast { pilots: vec![p.clone()], ..Default::default() };
        let back = decode::<WorldFast>(&encode(&w)).unwrap();
        assert_eq!(back.pilots, vec![p.clone()]);
        // The Tornado's flag.
        let t = RemotePilot { helicopter: false, gunship: false, tornado: true, ..p };
        let w = WorldFast { pilots: vec![t.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![t.clone()]);
        // On a catapult, the shooter's signal given.
        let c = RemotePilot { catapult: 0b1101, ..t.clone() };
        let w = WorldFast { pilots: vec![c.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![c]);
        // The A-10's, with its stores: two Mavericks left of three, a bomb rack, an empty station.
        let a =
            RemotePilot { tornado: false, a10: true, stores: vec![(5, 2), (9, 3), (255, 0)], ..t };
        let w = WorldFast { pilots: vec![a.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![a.clone()]);
        // The RAH-66's.
        let c = RemotePilot {
            a10: false,
            helicopter: true,
            gunship: true,
            comanche: true,
            stores: Vec::new(),
            ..a
        };
        let w = WorldFast { pilots: vec![c.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![c.clone()]);
        // The AV-8B's, with its nozzles down.
        let h = RemotePilot {
            helicopter: false,
            gunship: false,
            comanche: false,
            harrier: true,
            nozzle: 84,
            ..c
        };
        let w = WorldFast { pilots: vec![h.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![h.clone()]);
        // The OH-58D's, with one Hellfire fired on the left and a gun pod on the right.
        let k = RemotePilot {
            helicopter: true,
            harrier: false,
            nozzle: 0,
            kiowa: true,
            pylons: [5, 3],
            ..h
        };
        let w = WorldFast { pilots: vec![k.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![k.clone()]);
        // The CH-47's.
        let ch = RemotePilot { kiowa: false, pylons: [0; 2], chinook: true, ..k };
        let w = WorldFast { pilots: vec![ch.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![ch.clone()]);
        // The F-22A's, its bays open.
        let r = RemotePilot {
            helicopter: false,
            external_stores: false,
            chinook: false,
            raptor: true,
            door_anim: 2,
            ..ch
        };
        let w = WorldFast { pilots: vec![r.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![r.clone()]);
        // The C-5's, its gear down.
        let g = RemotePilot { raptor: false, galaxy: true, door_anim: 0, gear_up: false, ..r };
        let w = WorldFast { pilots: vec![g.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![g.clone()]);
        // The AC-130's.
        let s = RemotePilot { galaxy: false, spectre: true, ..g };
        let w = WorldFast { pilots: vec![s.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![s.clone()]);
        // The AH-64's, with its stores on the stations.
        let a = RemotePilot {
            spectre: false,
            helicopter: true,
            gunship: true,
            apache: true,
            external_stores: true,
            stores: vec![(21, 2), (20, 4), (20, 3), (20, 4), (255, 0), (21, 1)],
            ..s
        };
        let w = WorldFast { pilots: vec![a.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![a.clone()]);
        // The MH-60R's, with its Hellfires and torpedoes.
        let h = RemotePilot {
            gunship: false,
            apache: false,
            seahawk: true,
            stores: vec![(20, 4), (24, 1), (24, 0)],
            ..a
        };
        let w = WorldFast { pilots: vec![h.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![h.clone()]);
        // The F/A-18E's, with its wing stores.
        let f = RemotePilot {
            helicopter: false,
            gunship: false,
            seahawk: false,
            hornet: true,
            stores: vec![(0, 1), (1, 1), (255, 0), (17, 1), (255, 0), (1, 1), (0, 1)],
            ..h
        };
        let w = WorldFast { pilots: vec![f.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![f.clone()]);
        // The A-6's, with its four wing stations.
        let i = RemotePilot {
            hornet: false,
            intruder: true,
            stores: vec![(0, 1), (9, 3), (9, 2), (17, 1)],
            ..f
        };
        let w = WorldFast { pilots: vec![i.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![i.clone()]);
        // The F-14B's, its wings half swept, its ten stations.
        let t = RemotePilot {
            intruder: false,
            tomcat: true,
            sweep: 128,
            stores: vec![
                (0, 1),
                (1, 1),
                (17, 1),
                (1, 1),
                (1, 1),
                (9, 1),
                (9, 1),
                (17, 1),
                (1, 1),
                (0, 1),
            ],
            ..i
        };
        let w = WorldFast { pilots: vec![t.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![t.clone()]);
        // The F-111F's (the Tornado's flag with it), its wings swept back, its six stations.
        let a = RemotePilot {
            tomcat: false,
            tornado: true,
            aardvark: true,
            sweep: 255,
            stores: vec![(0, 1), (34, 1), (6, 2), (6, 2), (34, 1), (0, 1)],
            ..t
        };
        let w = WorldFast { pilots: vec![a.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![a.clone()]);
        // The F-4E's: its thirteen stations, Sparrows in the wells.
        let f = RemotePilot {
            tornado: false,
            aardvark: false,
            phantom: true,
            sweep: 0,
            stores: vec![(17, 1), (0, 1), (9, 3), (0, 1), (39, 1), (39, 1), (17, 1), (39, 1)],
            ..a
        };
        let w = WorldFast { pilots: vec![f.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![f.clone()]);
        // The F-15E's: its fifteen stations, bombs in rows on its conformal tanks.
        let e = RemotePilot {
            phantom: false,
            strike_eagle: true,
            stores: vec![(0, 1), (17, 1), (1, 1), (9, 3), (6, 2), (1, 1), (34, 1)],
            ..f
        };
        let w = WorldFast { pilots: vec![e.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![e.clone()]);
        // The F-35C's, its wing pylons loaded (then with `external_stores`) and clean.
        let l = RemotePilot { strike_eagle: false, lightning: true, ..e };
        let w = WorldFast { pilots: vec![l.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![l.clone()]);
        let l = RemotePilot { external_stores: false, stores: vec![], ..l };
        let w = WorldFast { pilots: vec![l.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![l.clone()]);
        // The Rafale's, with its stores outside.
        let r = RemotePilot { lightning: false, rafale: true, external_stores: true, ..l };
        let w = WorldFast { pilots: vec![r.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![r.clone()]);
        // The Typhoon's.
        let t = RemotePilot { rafale: false, typhoon: true, ..r };
        let w = WorldFast { pilots: vec![t.clone()], ..Default::default() };
        assert_eq!(decode::<WorldFast>(&encode(&w)).unwrap().pilots, vec![t]);
    }
}
