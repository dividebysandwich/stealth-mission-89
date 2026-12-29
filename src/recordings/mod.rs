//! Recordings of flights: every flight is written to an ACMI file while it is flown (`record`,
//! OPTIONS > GAME), listed under TOOLS > RECORDINGS (`list`), read back (`acmi`) and played in
//! the flight's world (`play`) with a bar to move about its time (`bar`).
//!
//! The files are Tacview's (`tacview::AcmiWriter`), in `tacview` in the folder for the player's
//! files. What only the game needs to show the flight again as it was is in comment lines
//! (`tacview::OWN`), which Tacview leaves out: the mission (weather, special targets), the sky's
//! clock, the models drawn, the blasts, the tile objects destroyed and what was heard. A recording without them
//! (an older export) plays too, with less of that.

pub(crate) mod acmi;
mod bar;
mod list;
mod play;
#[cfg(not(target_arch = "wasm32"))]
mod record;
mod sounds;

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use stealth_i18n::t;

pub(crate) use list::{RecordingsWindow, ui};
pub(crate) use play::{Playback, start};

pub struct RecordingsPlugin;

impl Plugin for RecordingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RecordingsWindow>();
        #[cfg(not(target_arch = "wasm32"))]
        app.add_plugins(record::RecordPlugin);
        app.add_plugins((play::PlayPlugin, bar::BarPlugin));
    }
}

/// No recording is being played.
pub(crate) fn not_playing(playback: Option<Res<Playback>>) -> bool {
    playback.is_none()
}

/// What kind of game a recording is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GameType {
    Single,
    Career,
    Campaign,
    Online,
}

impl GameType {
    const ALL: [Self; 4] = [Self::Single, Self::Career, Self::Campaign, Self::Online];

    /// Its part of the file's name.
    fn slug(self) -> &'static str {
        match self {
            GameType::Single => "single-mission",
            GameType::Career => "career",
            GameType::Campaign => "campaign",
            GameType::Online => "online",
        }
    }

    fn label(self) -> &'static str {
        match self {
            GameType::Single => t!("menu-single-mission"),
            GameType::Career => t!("menu-career"),
            GameType::Campaign => t!("menu-campaign"),
            GameType::Online => t!("menu-multiplayer"),
        }
    }
}

/// A date and time of day: year, month, day, hour, minute, second.
type DateTime = [i64; 6];

/// What a recording's file name says.
#[derive(Debug, Clone, PartialEq)]
struct Named {
    theater: String,
    game: Option<GameType>,
    started: DateTime,
}

impl Named {
    /// `central-europe_single-mission_2026-12-28_14-57-03.acmi`.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn file_name(&self) -> String {
        let [y, mo, d, h, mi, s] = self.started;
        let game = self.game.unwrap_or(GameType::Single).slug();
        let theater = self.theater.replace('_', "-");
        format!("{theater}_{game}_{y:04}-{mo:02}-{d:02}_{h:02}-{mi:02}-{s:02}.acmi")
    }

    /// Reads a recording's name, or an export's of earlier versions
    /// (`20261121-201500_central_europe.acmi`).
    fn parse(name: &str) -> Option<Self> {
        let stem = name.strip_suffix(".acmi")?;
        let numbers = |s: &str, sep: char| -> Option<Vec<i64>> {
            s.split(sep).map(|n| n.parse().ok()).collect()
        };
        let parts: Vec<&str> = stem.split('_').collect();
        if let [theater, game, date, time, ..] = parts[..]
            && let Some(game) = GameType::ALL.into_iter().find(|g| g.slug() == game)
            && let (Some(d), Some(t)) = (numbers(date, '-'), numbers(time, '-'))
            && d.len() == 3
            && t.len() >= 3
        {
            return Some(Self {
                theater: theater.replace('-', "_"),
                game: Some(game),
                started: [d[0], d[1], d[2], t[0], t[1], t[2]],
            });
        }
        let (stamp, theater) = stem.split_once('_')?;
        let (date, time) = stamp.split_once('-')?;
        let part = |s: &str, a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
        Some(Self {
            theater: theater.to_string(),
            game: None,
            started: [
                part(date, 0, 4)?,
                part(date, 4, 6)?,
                part(date, 6, 8)?,
                part(time, 0, 2)?,
                part(time, 2, 4)?,
                part(time, 4, 6)?,
            ],
        })
    }
}

/// A recording in the folder.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub path: PathBuf,
    pub name: String,
    named: Option<Named>,
    pub size: u64,
    /// How long it is (s), if its end could be read.
    pub seconds: Option<f64>,
    modified: std::time::SystemTime,
}

/// The recordings there are, the newest first.
fn entries() -> Vec<Entry> {
    let Some(dir) = crate::tacview::folder() else { return Vec::new() };
    let mut list: Vec<Entry> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| {
            let name = f.file_name().into_string().ok()?;
            let meta = f.metadata().ok()?;
            if !meta.is_file() || !name.to_ascii_lowercase().ends_with(".acmi") {
                return None;
            }
            Some(Entry {
                named: Named::parse(&name),
                seconds: last_time(&f.path(), meta.len()),
                path: f.path(),
                name,
                size: meta.len(),
                modified: meta.modified().unwrap_or(std::time::UNIX_EPOCH),
            })
        })
        .collect();
    list.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| b.name.cmp(&a.name)));
    list
}

/// The last time (`#<seconds>`) in a recording, from its end.
fn last_time(path: &Path, size: u64) -> Option<f64> {
    use std::io::{Read, Seek, SeekFrom};
    // (More than a frame's worth of lines, whatever is in the air.)
    const TAIL: u64 = 128 * 1024;
    let mut file = std::fs::File::open(path).ok()?;
    file.seek(SeekFrom::Start(size.saturating_sub(TAIL))).ok()?;
    let mut tail = Vec::new();
    file.take(TAIL).read_to_end(&mut tail).ok()?;
    let tail = String::from_utf8_lossy(&tail);
    tail.lines().rev().find_map(|l| l.strip_prefix('#')?.trim().parse().ok())
}

/// Minutes and seconds, with the hours of a long time.
fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_say_theater_game_and_start() {
        let named = Named {
            theater: "central_europe".into(),
            game: Some(GameType::Single),
            started: [2026, 12, 28, 14, 57, 3],
        };
        let name = named.file_name();
        assert_eq!(name, "central-europe_single-mission_2026-12-28_14-57-03.acmi");
        assert_eq!(Named::parse(&name), Some(named));
        for game in GameType::ALL {
            let named = Named {
                theater: "gulf_of_finland".into(),
                game: Some(game),
                started: [2027, 1, 2, 3, 4, 5],
            };
            assert_eq!(Named::parse(&named.file_name()), Some(named));
        }
        // The second of the same second, and an earlier version's export.
        assert!(Named::parse("cuba_online_2026-12-28_14-57-03-2.acmi").is_some());
        let old = Named::parse("20261121-201500_central_europe.acmi").unwrap();
        assert_eq!((old.theater.as_str(), old.game), ("central_europe", None));
        assert_eq!(old.started, [2026, 11, 21, 20, 15, 0]);
        assert_eq!(Named::parse("my flight.acmi"), None);
    }

    #[test]
    fn times_read_as_a_clock() {
        assert_eq!(clock(65.4), "01:05");
        assert_eq!(clock(3725.0), "1:02:05");
    }
}
