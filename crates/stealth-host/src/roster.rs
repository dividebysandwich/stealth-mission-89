//! The pilot roster's file ([`PilotRoster`]): every pilot's scores over all the campaigns,
//! apart from the campaigns' saves. The game keeps one for the campaigns it runs (alone and
//! as a listen server) in its store, `campaigns/pilots.roster.json`; a dedicated server one
//! beside its save (`<save>.roster.json`, `--pilots <file>`).
//!
//! A roster made for the first time takes in the campaigns saved before there was one: the
//! game's saves, a dedicated server's save and the finished campaigns it kept aside.

#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use stealth_campaign::{CampaignState, PilotRoster, RosterPilot};

use crate::store;

/// The game's roster in the store (a dot: no campaign's save is ever named so).
pub const KEY: &str = "campaigns/pilots.roster.json";
/// The end of a roster file's name.
pub const SUFFIX: &str = ".roster.json";

/// Seconds since the Unix epoch.
pub fn now() -> u64 {
    now_nanos().div_euclid(1_000_000_000) as u64
}

fn now_nanos() -> u128 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
}

/// A new campaign's uid (`CampaignState::uid`).
pub fn new_uid(seed: u32) -> u64 {
    stealth_campaign::new_uid(now_nanos(), seed)
}

/// The pilots' totals of the campaigns but `state`'s, with which a game or server starts
/// `state` (its own live records go on top: `stealth_campaign::all_time`).
pub fn earlier(roster: &PilotRoster, state: &CampaignState) -> Vec<RosterPilot> {
    roster.totals(Some(state.roster_uid()))
}

/// The game's roster (made from its saves the first time). A file that does not read is an
/// error, never an empty roster to write over it.
pub fn load() -> Result<PilotRoster> {
    match store::read(KEY)? {
        Some(text) => serde_json::from_str(&text).context(KEY),
        None => Ok(from_saves()),
    }
}

/// The game's roster from its campaigns saved before it had one.
fn from_saves() -> PilotRoster {
    let mut roster = PilotRoster::default();
    for (file, modified) in store::list("campaigns") {
        if !file.ends_with(".json") || file.ends_with(SUFFIX) {
            continue;
        }
        let Ok(Some(text)) = store::read(&format!("campaigns/{file}")) else { continue };
        if let Ok(state) = serde_json::from_str::<CampaignState>(&text) {
            roster.record(&state, modified as u64);
        }
    }
    roster
}

/// Records campaign `state` in the game's roster (written when it changed).
pub fn record(state: &CampaignState) -> Result<()> {
    let mut roster = load()?;
    if roster.record(state, now()) {
        store::write(KEY, &serde_json::to_string(&roster)?)?;
    }
    Ok(())
}

/// A dedicated server's roster beside its save: `campaign.json` has `campaign.roster.json`.
#[cfg(not(target_arch = "wasm32"))]
pub fn path_beside(save: &Path) -> PathBuf {
    let name = save.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = name.strip_suffix(".json").unwrap_or(&name);
    save.with_file_name(format!("{stem}{SUFFIX}"))
}

/// The roster in `path`; none there yet: made from the campaign in `save` and the ones the
/// server kept aside beside it (`<save>.<theater>.<won|lost>-<time>.json`,
/// `<save>.<theater>.bak.json`).
#[cfg(not(target_arch = "wasm32"))]
pub fn load_from(path: &Path, save: &Path) -> Result<PilotRoster> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).with_context(|| path.display().to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(from_files(path, save)),
        Err(e) => Err(e).with_context(|| path.display().to_string()),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn from_files(path: &Path, save: &Path) -> PilotRoster {
    let mut roster = PilotRoster::default();
    let Some(name) = save.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return roster;
    };
    let dir = save.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let Ok(files) = std::fs::read_dir(dir) else { return roster };
    let aside = format!("{name}.");
    let mut found: Vec<(u64, PathBuf)> = files
        .flatten()
        .filter(|f| {
            let n = f.file_name().to_string_lossy().into_owned();
            (n == name || (n.starts_with(&aside) && n.ends_with(".json")))
                && f.path() != path
                && !n.ends_with(SUFFIX)
        })
        .map(|f| {
            let modified = f
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            (modified, f.path())
        })
        .collect();
    found.sort();
    for (modified, file) in found {
        if let Ok(Some(state)) = crate::save::load_from(&file) {
            roster.record(&state, modified);
        }
    }
    roster
}

/// Writes a roster to `path` (aside first: a crash mid-write keeps the last one).
#[cfg(not(target_arch = "wasm32"))]
pub fn save_to(path: &Path, roster: &PilotRoster) -> Result<()> {
    if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    std::fs::write(&tmp, serde_json::to_string(roster)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// A dedicated server's first roster takes in its save and the campaigns it kept aside.
    #[test]
    fn a_new_roster_takes_in_the_saved_campaigns() {
        let dir = std::env::temp_dir().join(format!("sm89-roster-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = crate::theater::game_data().unwrap();
        let setup = stealth_campaign::CampaignSetup {
            theater: 3,
            theater_code: "central_europe".into(),
            roe: 1,
            opponents: 1,
            seed: 5,
            sky_ratio: 24.0,
            start_hour: 8.0,
            dynamic_weather: true,
            crew_scaling: true,
            era: Default::default(),
            any_aircraft: false,
        };
        let kills = |pilot: &str, air_kills| stealth_campaign::ConsoleKills {
            pilot: pilot.into(),
            air_kills,
            ground_kills: 0,
        };
        let mut old =
            crate::Host::new(setup.clone(), &data, crate::Rules::default()).unwrap().state;
        old.console_kills.push(kills("Viper", 3));
        let mut now = crate::Host::new(setup, &data, crate::Rules::default()).unwrap().state;
        now.console_kills.push(kills("viper", 1));
        assert_ne!(old.uid, now.uid);
        let save = dir.join("campaign.json");
        crate::save::save_to(&save, &now).unwrap();
        crate::save::save_to(&dir.join("campaign.json.central_europe.won-1.json"), &old).unwrap();
        // Another server's campaign in the same folder is not this one's.
        let mut other = old.clone();
        other.uid = 7;
        crate::save::save_to(&dir.join("other.json"), &other).unwrap();
        let path = path_beside(&save);
        let roster = load_from(&path, &save).unwrap();
        assert_eq!(roster.campaigns.len(), 2);
        let viper = &roster.totals(None)[0];
        assert_eq!((viper.air_kills, viper.campaigns), (4, 2));
        assert_eq!(earlier(&roster, &now)[0].air_kills, 3, "the other campaigns'");
        save_to(&path, &roster).unwrap();
        assert_eq!(load_from(&path, &save).unwrap(), roster);
        // A roster that does not read is an error, never an empty one to write over it.
        std::fs::write(&path, "{nope").unwrap();
        assert!(load_from(&path, &save).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_roster_lies_beside_the_save() {
        let p = |s: &str| path_beside(Path::new(s));
        assert_eq!(p("/srv/sm/campaign.json"), Path::new("/srv/sm/campaign.roster.json"));
        assert_eq!(p("war"), Path::new("war.roster.json"));
    }
}
