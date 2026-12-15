//! The server list's REST API (JSON over HTTPS), shared by the master server, the game
//! servers that report to it and the games that list them.
//!
//! * `POST /api/servers` with a [`ServerReport`]: a game server is there (again); the answer
//!   is a [`Registered`]. The server's address is where the request came from, with the
//!   report's UDP port.
//! * `DELETE /api/servers/<port>`: the game server at the request's address goes.
//! * `GET /api/servers`: the servers there now, as [`ServerEntry`]s.
//! * `GET /api/server/<id>`: one of them by its [`ServerEntry::id`].
//! * `GET /`: the same as a web page; `GET /server/<id>`: one server's page with its live map.
//! * `GET /maps/<theater>.png`: a theater's map picture (the whole theater, north up: map
//!   units `0..0x8000` both ways for a classic one, see [`LiveMap::blocks`]).

use serde::{Deserialize, Serialize};

/// The master server the game reports to and lists from.
pub const DEFAULT_MASTER: &str = "https://sm-master.playspoon.com";
/// Seconds between a game server's reports, and after which one not heard of is gone.
pub const REPORT_EVERY: u64 = 30;
pub const EXPIRE_AFTER: u64 = 90;
/// Limits on what a report may carry.
pub const MAX_TEXT: usize = 64;
pub const MAX_PLAYERS: usize = 64;
pub const MAX_PLACES: usize = 256;
/// The best pilots a report names.
pub const TOP_PILOTS: usize = 10;

/// A game server's state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerReport {
    /// The coop protocol (a game joins only its own).
    pub protocol: u16,
    /// The game's version.
    pub version: String,
    pub name: String,
    /// UDP port the players join on.
    pub port: u16,
    /// A dedicated server (else a player's game hosts).
    pub dedicated: bool,
    pub max_players: u16,
    /// Theater name, the campaign's clock ("day 3 14:05"), situation, enemy skill, rules.
    pub theater: String,
    pub clock: String,
    pub situation: String,
    pub opponents: String,
    pub rules: Vec<String>,
    /// Places (and airfields among them) each side holds.
    pub sides: Vec<SideHolding>,
    pub players: Vec<ReportPlayer>,
    /// The campaign's map (none from an older game).
    pub map: Option<LiveMap>,
    /// The server's best pilots over all its campaigns (its pilot roster), the most points
    /// first, at most [`TOP_PILOTS`] (none from an older game).
    pub top: Vec<TopPilot>,
}

/// A pilot's all-time totals on a server.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TopPilot {
    pub name: String,
    pub points: i64,
    /// Campaigns he flew in.
    pub campaigns: u32,
    pub sorties: u32,
    /// Objectives achieved.
    pub achieved: u32,
    pub air_kills: u32,
    pub ground_kills: u32,
}

/// The campaign's map: the theater and its places. Map units: x east, y south, `0..0x8000` in
/// a classic theater (512 km a side); a larger one grows east and north, so its x runs on past
/// 0x8000 and its y is negative in the north.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiveMap {
    /// Theater id ("central_europe"): its picture is `/maps/<theater>.png`.
    pub theater: String,
    /// The theater's side in 512 km blocks (0, from an older server: 1).
    pub span: u8,
    pub places: Vec<MapPlace>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MapPlace {
    pub name: String,
    pub x: i32,
    pub y: i32,
    /// "Friendly", "Enemy" or "Neutral".
    pub side: String,
    pub airfield: bool,
}

/// Where a flying player is: map units, heading in degrees (0 north, clockwise), feet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MapPos {
    pub x: i32,
    pub y: i32,
    pub heading: u16,
    pub alt: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SideHolding {
    pub side: String,
    pub places: u16,
    pub airfields: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReportPlayer {
    pub name: String,
    /// "On the mission board", "Flying Strike Tabor (F-16)", ...
    pub status: String,
    pub host: bool,
    /// In the air: where.
    pub pos: Option<MapPos>,
}

/// The master server's answer to a report: when to report again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Registered {
    pub every: u64,
}

/// A listed server: its address ("host:port", to join) and its last report, seconds ago.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerEntry {
    /// The server's page: `/server/<id>` (from its name and address, so it stays while the
    /// server does).
    pub id: String,
    pub addr: String,
    pub age: u64,
    pub report: ServerReport,
}

impl LiveMap {
    /// The theater's side in 512 km blocks.
    pub fn blocks(&self) -> f32 {
        self.span.max(1) as f32
    }
}

impl ServerReport {
    /// Cut to the limits (a master server takes nothing longer).
    pub fn trimmed(mut self) -> Self {
        let cut = |s: &mut String| {
            if let Some((i, _)) = s.char_indices().nth(MAX_TEXT) {
                s.truncate(i);
            }
        };
        for s in [
            &mut self.version,
            &mut self.name,
            &mut self.theater,
            &mut self.clock,
            &mut self.situation,
            &mut self.opponents,
        ] {
            cut(s);
        }
        self.rules.truncate(16);
        self.rules.iter_mut().for_each(cut);
        self.sides.truncate(4);
        self.sides.iter_mut().for_each(|s| cut(&mut s.side));
        self.players.truncate(MAX_PLAYERS);
        for p in &mut self.players {
            cut(&mut p.name);
            cut(&mut p.status);
        }
        self.top.truncate(TOP_PILOTS);
        self.top.iter_mut().for_each(|p| cut(&mut p.name));
        if let Some(m) = &mut self.map {
            m.theater.retain(|c| c.is_ascii_alphanumeric() || c == '_');
            cut(&mut m.theater);
            m.places.truncate(MAX_PLACES);
            for p in &mut m.places {
                cut(&mut p.name);
                cut(&mut p.side);
            }
        }
        self
    }
}

/// A server's id: FNV-1a (64 bit) of its name and IP address, in hex.
pub fn server_id(name: &str, ip: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.bytes().chain([0]).chain(ip.bytes()) {
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}
