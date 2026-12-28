//! The player's own liveries on disk (`liveries/<slug>.json` in the player's folder,
//! localStorage in the browser), and their export and import (`crate::exchange`).

use std::collections::BTreeMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use stealth_host::store;
use stealth_livery::Livery;

use super::shop::Paint;
use crate::custom_mission::store::slug_or;

const DIR: &str = "liveries";
/// The exports folder's subfolder of the liveries.
pub const EXPORTS: &str = "liveries";
/// And the one images for insignia are imported from.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub const INSIGNIA: &str = "insignia";

fn key(slug: &str) -> String {
    format!("{DIR}/{slug}.json")
}

/// The player's liveries, by file name without `.json`.
pub fn list() -> BTreeMap<String, Arc<Paint>> {
    let read = |name: &str| -> Result<Option<Livery>> {
        store::read(&format!("{DIR}/{name}"))?.map(|t| Livery::from_json(&t)).transpose()
    };
    store::list(DIR)
        .into_iter()
        .filter_map(|(name, _)| {
            let slug = name.strip_suffix(".json")?.to_string();
            let l = read(&name).map_err(|e| warn(&name, e)).ok()??;
            Some((slug, Paint::new(l)))
        })
        .collect()
}

fn warn(name: &str, e: anyhow::Error) {
    bevy::log::warn!("livery {name}: {e:#}");
}

/// Saves `l` (its previous file `old`, renamed, removed). Returns its file's name.
pub fn save(l: &Livery, old: Option<&str>) -> Result<String> {
    l.check()?;
    let base = slug_or(&format!("{} {}", l.aircraft, l.name), "livery");
    // (Another livery's file of the same name: a number after it.)
    let free = |s: &String| Some(s.as_str()) == old || !matches!(store::read(&key(s)), Ok(Some(_)));
    let slug = std::iter::once(base.clone())
        .chain((2..).map(|n| format!("{base}-{n}")))
        .find(free)
        .context("no free name")?;
    store::write(&key(&slug), &l.to_json())?;
    if let Some(old) = old.filter(|&o| o != slug) {
        store::remove(&key(old))?;
    }
    Ok(slug)
}

pub fn delete(slug: &str) -> Result<()> {
    store::remove(&key(slug))
}

pub fn export(l: &Livery) -> Result<crate::exchange::Exported> {
    l.check()?;
    let name = slug_or(&format!("{} {}", l.aircraft, l.name), "livery");
    crate::exchange::export(EXPORTS, &name, l.to_json())
}
