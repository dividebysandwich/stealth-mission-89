//! Control profiles: several input mappings (`hotas::InputConfig`) by name, one of them in use.
//! The one in use is `config/input.json`, as without profiles, and every change goes there; the
//! others wait in `config/profiles/<slug>.json`. Switching writes the one in use to its file
//! and takes the other's. An exported profile is the same JSON, on the desktop in
//! `exports/controls/`; an `input.json` from before the profiles imports too.

use anyhow::{Context, Result};

use crate::custom_mission::store::slug_or;
use crate::hotas::InputConfig;

const DIR: &str = "config/profiles";
/// The exports folder's subfolder of the control profiles.
pub const EXPORTS: &str = "controls";
/// The longest name a profile takes.
pub const NAME_MAX: usize = 32;

/// Where the profiles are kept: the player's folder; the tests' own.
pub trait Files {
    fn read(&self, key: &str) -> Result<Option<String>>;
    fn write(&mut self, key: &str, text: &str) -> Result<()>;
    fn remove(&mut self, key: &str) -> Result<()>;
    fn list(&self, dir: &str) -> Vec<String>;
}

/// The player's folder.
pub struct Disk;

impl Files for Disk {
    fn read(&self, key: &str) -> Result<Option<String>> {
        stealth_host::store::read(key)
    }

    fn write(&mut self, key: &str, text: &str) -> Result<()> {
        stealth_host::store::write(key, text)
    }

    fn remove(&mut self, key: &str) -> Result<()> {
        stealth_host::store::remove(key)
    }

    fn list(&self, dir: &str) -> Vec<String> {
        stealth_host::store::list(dir).into_iter().map(|(name, _)| name).collect()
    }
}

/// A profile's name as shown: the default one has none.
pub fn title(name: &str) -> &str {
    if name.is_empty() { stealth_i18n::t!("input-profile-default") } else { name }
}

/// The profiles' files: key, name. One that does not read is left out (and left alone).
fn files(f: &impl Files) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = f
        .list(DIR)
        .into_iter()
        .filter(|n| n.ends_with(".json"))
        .filter_map(|n| {
            let key = format!("{DIR}/{n}");
            let text = f.read(&key).ok().flatten()?;
            match InputConfig::from_json(&text) {
                Ok(c) => Some((key, c.profile)),
                Err(e) => {
                    bevy::log::warn!("{key}: {e:#}; ignored");
                    None
                }
            }
        })
        .collect();
    found.sort();
    found
}

/// The profiles' names, the default one first, then by name; the one in use among them.
pub fn names(f: &impl Files, current: &InputConfig) -> Vec<String> {
    let mut names: Vec<String> = files(f).into_iter().map(|(_, name)| name).collect();
    names.push(current.profile.clone());
    names.sort_by_key(|n| (n.to_lowercase(), n.clone()));
    names.dedup();
    names
}

/// `name` trimmed and cut to length, with a number after it if another profile has it.
fn free_name(names: &[String], name: &str) -> String {
    let cut = |s: &str, max: usize| s.trim().chars().take(max).collect::<String>();
    let taken = |s: &str| names.iter().any(|n| title(n).to_lowercase() == s.to_lowercase());
    let name = cut(name, NAME_MAX);
    if !taken(&name) {
        return name;
    }
    // A copy's name counts on from the original's: "Stick (2)" then "Stick (3)".
    let base = match name.rsplit_once(" (") {
        Some((base, n)) if n.strip_suffix(')').is_some_and(|n| n.parse::<u32>().is_ok()) => base,
        _ => name.as_str(),
    };
    (2..)
        .map(|n| format!("{} ({n})", cut(base, NAME_MAX - 5).trim_end()))
        .find(|c| !taken(c))
        .expect("a free name")
}

/// Writes a profile to its file (the one of its name, else a new one).
fn stash(f: &mut impl Files, c: &InputConfig) -> Result<()> {
    let key = match files(f).into_iter().find(|(_, name)| *name == c.profile) {
        Some((key, _)) => key,
        None => {
            let used = f.list(DIR);
            let base = slug_or(&c.profile, if c.profile.is_empty() { "default" } else { "profile" });
            std::iter::once(format!("{base}.json"))
                .chain((2..).map(|n| format!("{base}-{n}.json")))
                .find(|file| !used.contains(file))
                .map(|file| format!("{DIR}/{file}"))
                .expect("a free file name")
        }
    };
    f.write(&key, &serde_json::to_string_pretty(c)?)
}

/// Makes `next` the mapping in use.
fn put(f: &mut impl Files, current: &mut InputConfig, next: InputConfig) -> Result<()> {
    f.write("config/input.json", &serde_json::to_string_pretty(&next)?)?;
    *current = next;
    Ok(())
}

fn load(f: &impl Files, name: &str) -> Result<InputConfig> {
    let (key, _) =
        files(f).into_iter().find(|(_, n)| n == name).with_context(|| title(name).to_string())?;
    InputConfig::from_json(&f.read(&key)?.with_context(|| title(name).to_string())?)
}

/// Switches to another profile, keeping the one in use.
pub fn switch(f: &mut impl Files, current: &mut InputConfig, name: &str) -> Result<()> {
    if name == current.profile {
        return Ok(());
    }
    let next = load(f, name)?;
    stash(f, current)?;
    put(f, current, next)
}

/// A new profile, a copy of the one in use, and switches to it.
pub fn create(f: &mut impl Files, current: &mut InputConfig) -> Result<()> {
    let name = free_name(&names(f, current), title(&current.profile));
    let next = InputConfig { profile: name, ..current.clone() };
    stash(f, current)?;
    put(f, current, next)
}

/// Renames the profile in use (an empty name changes nothing).
pub fn rename(f: &mut impl Files, current: &mut InputConfig, name: &str) -> Result<()> {
    if name.trim().is_empty() || name.trim() == title(&current.profile) {
        return Ok(());
    }
    let old = current.profile.clone();
    let others: Vec<String> = names(f, current).into_iter().filter(|n| *n != old).collect();
    let next = InputConfig { profile: free_name(&others, name), ..current.clone() };
    put(f, current, next)?;
    forget(f, &old)
}

/// Removes a profile's file, if it has one.
fn forget(f: &mut impl Files, name: &str) -> Result<()> {
    for (key, _) in files(f).into_iter().filter(|(_, n)| n == name) {
        f.remove(&key)?;
    }
    Ok(())
}

/// Deletes the profile in use and switches to the first of the others (nothing without one).
pub fn delete(f: &mut impl Files, current: &mut InputConfig) -> Result<()> {
    let old = current.profile.clone();
    let Some(name) = names(f, current).into_iter().find(|n| *n != old) else { return Ok(()) };
    let next = load(f, &name)?;
    put(f, current, next)?;
    forget(f, &old)
}

/// Takes in an exported profile and switches to it; one without a name (the default one's, an
/// older `input.json`) is named by its file.
pub fn import(
    f: &mut impl Files,
    current: &mut InputConfig,
    text: &str,
    file: &str,
) -> Result<()> {
    let mut next = InputConfig::from_json(text)?;
    let name = [next.profile.trim(), file.trim()].into_iter().find(|n| !n.is_empty());
    next.profile = free_name(&names(f, current), name.unwrap_or(title("")));
    stash(f, current)?;
    put(f, current, next)
}

/// Exports the profile in use.
pub fn export(c: &InputConfig) -> Result<crate::exchange::Exported> {
    let name = slug_or(title(&c.profile), "controls");
    crate::exchange::export(EXPORTS, &name, serde_json::to_string_pretty(c)?)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::hotas::{AxisControl, ButtonTarget};
    use crate::input::Action;

    #[derive(Default)]
    struct Memory(BTreeMap<String, String>);

    impl Files for Memory {
        fn read(&self, key: &str) -> Result<Option<String>> {
            Ok(self.0.get(key).cloned())
        }

        fn write(&mut self, key: &str, text: &str) -> Result<()> {
            self.0.insert(key.into(), text.into());
            Ok(())
        }

        fn remove(&mut self, key: &str) -> Result<()> {
            self.0.remove(key);
            Ok(())
        }

        fn list(&self, dir: &str) -> Vec<String> {
            let dir = format!("{dir}/");
            self.0.keys().filter_map(|k| k.strip_prefix(&dir)).map(String::from).collect()
        }
    }

    /// What the next start of the game reads.
    fn in_use(f: &Memory) -> InputConfig {
        InputConfig::from_json(&f.0["config/input.json"]).unwrap()
    }

    /// A stick's profile and a HOTAS's: each keeps its own bindings, over a restart too.
    #[test]
    fn profiles_keep_their_own_bindings() {
        let mut f = Memory::default();
        let mut c = InputConfig::default();
        c.bind_axis(AxisControl::Roll, "Stick".into(), 0);
        let stick = c.clone();
        create(&mut f, &mut c).unwrap();
        rename(&mut f, &mut c, " Full HOTAS ").unwrap();
        c.bind_axis(AxisControl::Throttle, "Throttle".into(), 2);
        c.keys.retain(|k| k.target != ButtonTarget::Action(Action::Brakes));
        let hotas = c.clone();
        assert_eq!(names(&f, &c), ["", "Full HOTAS"]);
        switch(&mut f, &mut c, "").unwrap();
        assert_eq!(c, stick);
        assert_eq!(in_use(&f), stick);
        switch(&mut f, &mut c, "Full HOTAS").unwrap();
        assert_eq!(c, hotas);
        assert_eq!(in_use(&f), hotas);
        // One that isn't there: nothing changes.
        assert!(switch(&mut f, &mut c, "Gone").is_err());
        assert_eq!(c, hotas);
        assert_eq!(names(&f, &c), ["", "Full HOTAS"]);
    }

    /// Renaming leaves no second profile, names stay apart, and the last one can't be deleted.
    #[test]
    fn profiles_rename_and_delete() {
        let mut f = Memory::default();
        let mut c = InputConfig::default();
        delete(&mut f, &mut c).unwrap();
        assert_eq!(names(&f, &c), [""]);
        create(&mut f, &mut c).unwrap();
        rename(&mut f, &mut c, "Stick").unwrap();
        create(&mut f, &mut c).unwrap();
        assert_eq!(c.profile, "Stick (2)");
        create(&mut f, &mut c).unwrap();
        assert_eq!(c.profile, "Stick (3)");
        rename(&mut f, &mut c, "stick").unwrap();
        assert_eq!(c.profile, "stick (3)");
        rename(&mut f, &mut c, "  ").unwrap();
        assert_eq!(c.profile, "stick (3)");
        switch(&mut f, &mut c, "Stick").unwrap();
        rename(&mut f, &mut c, "Джойстик").unwrap();
        assert_eq!(names(&f, &c), ["", "Stick (2)", "stick (3)", "Джойстик"]);
        for left in [3, 2, 1, 1] {
            delete(&mut f, &mut c).unwrap();
            assert_eq!(names(&f, &c).len(), left);
        }
        assert_eq!(in_use(&f), c);
    }

    /// An export reads back as a profile of its own; an old mapping's file too, named by the
    /// file; other JSON is refused.
    #[test]
    fn exports_import() {
        let mut f = Memory::default();
        let mut c = InputConfig { profile: "Stick".into(), ..Default::default() };
        c.bind_axis(AxisControl::Roll, "Stick".into(), 0);
        let text = serde_json::to_string(&c).unwrap();
        import(&mut f, &mut c, &text, "stick").unwrap();
        assert_eq!(c.profile, "Stick (2)");
        assert_eq!(c.axes.len(), 1);
        assert_eq!(names(&f, &c), ["Stick", "Stick (2)"]);
        let old = r#"{"axes": [], "buttons": [], "keys": [], "version": 3}"#;
        import(&mut f, &mut c, old, "input").unwrap();
        assert_eq!(c.profile, "input");
        // Brought up to date: the newer actions' keys.
        assert!(!c.keys.is_empty());
        let before = c.clone();
        for bad in ["", "[]", r#"{"name": "a mission", "units": []}"#] {
            assert!(import(&mut f, &mut c, bad, "bad").is_err(), "{bad}");
        }
        assert_eq!(c, before);
    }
}
