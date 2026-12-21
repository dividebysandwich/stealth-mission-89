//! The custom missions on disk (`missions/<slug>.json` in the player's folder, localStorage in
//! the browser), and their export and import as JSON files: an `exports/` folder on the desktop
//! (and a file dropped on the window), a download and an upload in the browser, the clipboard
//! on Android.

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

/// A file name for a mission's name: lower case letters, digits and dashes.
pub fn slug(name: &str) -> String {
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
    if s.is_empty() { "mission".into() } else { s.chars().take(40).collect() }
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

/// What an export did (each platform does one of them).
#[allow(dead_code)]
pub enum Exported {
    /// Written to this file.
    File(String),
    /// Handed to the browser as a download.
    Download,
    /// On the clipboard (Android: the app's folder is out of the player's reach).
    Clipboard(String),
}

/// The folder exports go to (desktop).
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn export_dir() -> Option<std::path::PathBuf> {
    store::path("exports")
}

/// Exports `m` as a JSON file.
pub fn export(m: &CustomMission) -> anyhow::Result<Exported> {
    let text = m.to_json();
    let file = format!("{}.json", slug(&m.name));
    #[cfg(target_arch = "wasm32")]
    {
        web::download(&file, &text)?;
        Ok(Exported::Download)
    }
    #[cfg(target_os = "android")]
    {
        let _ = file;
        Ok(Exported::Clipboard(text))
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let dir = export_dir().ok_or_else(|| anyhow::anyhow!("no home directory"))?;
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(file);
        std::fs::write(&path, text)?;
        Ok(Exported::File(path.display().to_string()))
    }
}

/// The JSON files in the exports folder (desktop): name, path.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn importable() -> Vec<(String, std::path::PathBuf)> {
    let Some(Ok(entries)) = export_dir().map(std::fs::read_dir) else { return Vec::new() };
    let mut files: Vec<(String, std::path::PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")))
        .filter_map(|p| Some((p.file_name()?.to_string_lossy().to_string(), p)))
        .collect();
    files.sort();
    files
}

/// The browser's side of export and import: a download, a file chosen in an upload dialog.
#[cfg(target_arch = "wasm32")]
pub mod web {
    use std::sync::Mutex;

    use anyhow::{Result, anyhow};
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    /// What the last upload brought (taken once).
    static UPLOADED: Mutex<Option<String>> = Mutex::new(None);

    /// The browser saves `text` as file `name`.
    pub fn download(name: &str, text: &str) -> Result<()> {
        let js = |e: wasm_bindgen::JsValue| anyhow!("{e:?}");
        let window = web_sys::window().ok_or_else(|| anyhow!("no window"))?;
        let doc = window.document().ok_or_else(|| anyhow!("no document"))?;
        let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(text));
        let opts = web_sys::BlobPropertyBag::new();
        opts.set_type("application/json");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts).map_err(js)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js)?;
        let a: web_sys::HtmlAnchorElement =
            doc.create_element("a").map_err(js)?.dyn_into().map_err(|_| anyhow!("no anchor"))?;
        a.set_href(&url);
        a.set_download(name);
        a.click();
        web_sys::Url::revoke_object_url(&url).map_err(js)?;
        Ok(())
    }

    /// Opens the browser's file dialog; the file chosen is read into [`take_upload`].
    pub fn upload() -> Result<()> {
        let js = |e: wasm_bindgen::JsValue| anyhow!("{e:?}");
        let window = web_sys::window().ok_or_else(|| anyhow!("no window"))?;
        let doc = window.document().ok_or_else(|| anyhow!("no document"))?;
        let input: web_sys::HtmlInputElement =
            doc.create_element("input").map_err(js)?.dyn_into().map_err(|_| anyhow!("no input"))?;
        input.set_type("file");
        input.set_accept(".json,application/json");
        let picked = input.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || {
            let Some(file) = picked.files().and_then(|f| f.get(0)) else { return };
            let Ok(reader) = web_sys::FileReader::new() else { return };
            let done = reader.clone();
            let on_load = Closure::<dyn FnMut()>::new(move || {
                if let Some(text) = done.result().ok().and_then(|r| r.as_string()) {
                    *UPLOADED.lock().unwrap() = Some(text);
                }
            });
            reader.set_onload(Some(on_load.as_ref().unchecked_ref()));
            on_load.forget();
            let _ = reader.read_as_text(&file);
        });
        input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
        on_change.forget();
        input.click();
        Ok(())
    }

    /// The text of the file uploaded since the last call.
    pub fn take_upload() -> Option<String> {
        UPLOADED.lock().ok()?.take()
    }
}
