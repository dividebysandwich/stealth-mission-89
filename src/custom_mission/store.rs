//! The custom missions on disk (`missions/<slug>.json` in the player's folder, localStorage in
//! the browser), and their export and import as JSON files (`crate::exchange`).

use stealth_host::store;
use stealth_mission::custom::CustomMission;

/// The folder of the saved missions.
const DIR: &str = "missions";
/// The longest name a mission takes.
pub const NAME_MAX: usize = 48;

/// A saved mission as the list shows it.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Its file's name without `.json`.
    pub slug: String,
    /// When it was last saved (seconds since the Unix epoch).
    pub modified: f64,
    /// The mission, or why it could not be read.
    pub mission: Result<CustomMission, String>,
}

/// A file name for a mission's name.
pub fn slug(name: &str) -> String {
    slug_or(name, "mission")
}

/// A file name for a name: lower case letters, digits and dashes; `fallback` if none are left.
pub fn slug_or(name: &str, fallback: &str) -> String {
    let mut s: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .filter(|c| c.is_ascii())
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s = s.trim_matches('-').to_string();
    if s.is_empty() { fallback.into() } else { s.chars().take(40).collect() }
}

fn key(slug: &str) -> String {
    format!("{DIR}/{slug}.json")
}

/// The saved missions, newest first.
pub fn list() -> Vec<Entry> {
    let mut entries: Vec<Entry> = store::list(DIR)
        .into_iter()
        .filter_map(|(name, modified)| {
            let slug = name.strip_suffix(".json")?.to_string();
            let mission = match store::read(&key(&slug)) {
                Ok(Some(text)) => CustomMission::from_json(&text).map_err(|e| format!("{e:#}")),
                Ok(None) => return None,
                Err(e) => Err(format!("{e:#}")),
            };
            Some(Entry { slug, modified, mission })
        })
        .collect();
    entries.sort_by(|a, b| b.modified.total_cmp(&a.modified));
    entries
}

/// Reads a saved mission.
pub fn load(slug: &str) -> anyhow::Result<CustomMission> {
    let text =
        store::read(&key(slug))?.ok_or_else(|| anyhow::anyhow!("{slug}: no such mission"))?;
    CustomMission::from_json(&text)
}

/// Saves `m` under `slug` (its previous file `old`, renamed, removed). Returns its slug.
pub fn save(m: &CustomMission, old: Option<&str>) -> anyhow::Result<String> {
    let mut slug = slug(&m.name);
    // Another mission's file of the same name: a number after it.
    let taken = |s: &str| Some(s) != old && store::read(&key(s)).ok().flatten().is_some();
    if taken(&slug) {
        let base = slug.clone();
        let mut n = 2;
        while taken(&format!("{base}-{n}")) {
            n += 1;
        }
        slug = format!("{base}-{n}");
    }
    store::write(&key(&slug), &m.to_json())?;
    if let Some(old) = old.filter(|&o| o != slug) {
        store::remove(&key(old))?;
    }
    Ok(slug)
}

pub fn delete(slug: &str) -> anyhow::Result<()> {
    store::remove(&key(slug))
}

/// A name no saved mission has: `name`, else `name (2)`, `name (3)`...
pub fn free_name(name: &str) -> String {
    let names: Vec<String> =
        list().into_iter().filter_map(|e| e.mission.ok()).map(|m| m.name).collect();
    if !names.iter().any(|n| n == name) {
        return name.to_string();
    }
    (2..).map(|n| format!("{name} ({n})")).find(|c| !names.contains(c)).expect("a free name")
}

/// Takes in a mission's JSON (an import): checked, renamed if its name is taken, saved.
/// Returns its name.
pub fn import(text: &str) -> anyhow::Result<String> {
    let mut m = CustomMission::from_json(text)?;
    if m.name.trim().is_empty() {
        m.name = "Imported mission".into();
    }
    m.name = free_name(m.name.trim());
    save(&m, None)?;
    Ok(m.name)
}

/// Exports `m` as a JSON file.
pub fn export(m: &CustomMission) -> anyhow::Result<crate::exchange::Exported> {
    crate::exchange::export("", &slug(&m.name), m.to_json())
}
