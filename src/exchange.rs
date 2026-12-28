//! JSON files the player shares (custom missions, control profiles, liveries): written to the `exports/`
//! folder on the desktop (and read from it, or dropped on the window), a download and an upload
//! in the browser, the clipboard and a paste field on Android.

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

impl Exported {
    /// What happened, for the player; the clipboard's text is put there.
    pub fn message(self, ctx: &bevy_egui::egui::Context) -> String {
        match self {
            Exported::File(path) => stealth_i18n::t!("cust-exported", path = path),
            Exported::Download => stealth_i18n::t!("cust-downloaded").to_string(),
            Exported::Clipboard(text) => {
                ctx.copy_text(text);
                stealth_i18n::t!("cust-copied").to_string()
            }
        }
    }
}

/// The folder exports go to (desktop): `sub` in `exports/` ("" itself).
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn export_dir(sub: &str) -> Option<std::path::PathBuf> {
    stealth_host::store::path(&format!("exports/{sub}"))
}

/// Exports `text` as `<name>.json` (on the desktop in `export_dir(sub)`).
#[allow(unused_variables)]
pub fn export(sub: &str, name: &str, text: String) -> anyhow::Result<Exported> {
    #[cfg(target_arch = "wasm32")]
    {
        web::download(&format!("{name}.json"), &text)?;
        Ok(Exported::Download)
    }
    #[cfg(target_os = "android")]
    {
        Ok(Exported::Clipboard(text))
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let dir = export_dir(sub).ok_or_else(|| anyhow::anyhow!("no home directory"))?;
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{name}.json"));
        std::fs::write(&path, text)?;
        Ok(Exported::File(path.display().to_string()))
    }
}

/// The JSON files in an exports folder (desktop): name, path.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn importable(sub: &str) -> Vec<(String, std::path::PathBuf)> {
    files(sub, &["json"])
}

/// The images there.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn pictures(sub: &str) -> Vec<(String, std::path::PathBuf)> {
    files(sub, &PICTURES)
}

#[cfg(not(target_arch = "wasm32"))]
const PICTURES: [&str; 3] = ["png", "jpg", "jpeg"];

/// Whether a file's name ends in one of these.
#[cfg(not(target_arch = "wasm32"))]
fn ends_in(path: &std::path::Path, kinds: &[&str]) -> bool {
    path.extension().is_some_and(|x| kinds.iter().any(|k| x.eq_ignore_ascii_case(k)))
}

/// An image file's content, unless it is far too large.
pub fn read_picture(path: &std::path::Path) -> anyhow::Result<Vec<u8>> {
    const MOST: u64 = 32 << 20;
    anyhow::ensure!(std::fs::metadata(path)?.len() <= MOST, "larger than {} MB", MOST >> 20);
    Ok(std::fs::read(path)?)
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn files(sub: &str, kinds: &[&str]) -> Vec<(String, std::path::PathBuf)> {
    let Some(Ok(entries)) = export_dir(sub).map(std::fs::read_dir) else { return Vec::new() };
    let mut files: Vec<(String, std::path::PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| ends_in(p, kinds))
        .filter_map(|p| Some((p.file_name()?.to_string_lossy().to_string(), p)))
        .collect();
    files.sort();
    files
}

/// JSON files dropped on the window since they were last taken (`dropped_files`).
#[cfg(not(target_arch = "wasm32"))]
static DROPPED: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());
/// Images dropped on the livery editor (`take_pictures`).
#[cfg(not(target_arch = "wasm32"))]
static DROPPED_PICTURES: std::sync::Mutex<Vec<std::path::PathBuf>> =
    std::sync::Mutex::new(Vec::new());

/// The texts of the files dropped on the window (desktop) or uploaded (browser) since the last
/// call, each with its file's name without `.json` ("" if unknown).
pub fn take_incoming() -> Vec<(String, anyhow::Result<String>)> {
    #[cfg(target_arch = "wasm32")]
    {
        web::take_upload().map(|t| (String::new(), Ok(t))).into_iter().collect()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::mem::take(&mut *DROPPED.lock().unwrap())
            .into_iter()
            .map(|p| (stem(&p), std::fs::read_to_string(&p).map_err(anyhow::Error::from)))
            .collect()
    }
}

/// The image files dropped on the window (desktop) or uploaded (browser) since the last call.
pub fn take_pictures() -> Vec<anyhow::Result<Vec<u8>>> {
    #[cfg(target_arch = "wasm32")]
    {
        web::take_picture().map(Ok).into_iter().collect()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dropped = std::mem::take(&mut *DROPPED_PICTURES.lock().unwrap());
        dropped.iter().map(|p| read_picture(p)).collect()
    }
}

/// A file's name without its extension.
#[cfg(not(target_arch = "wasm32"))]
pub fn stem(path: &std::path::Path) -> String {
    path.file_stem().map_or(String::new(), |s| s.to_string_lossy().to_string())
}

/// Bevy's file drops: the JSON files kept for the window that imports them, while it is open
/// (the custom missions', the controls', the livery editor).
#[cfg(not(target_arch = "wasm32"))]
pub fn dropped_files(
    mut events: bevy::prelude::MessageReader<bevy::window::FileDragAndDrop>,
    missions: bevy::prelude::Res<crate::custom_mission::CustomMissionWindow>,
    controls: bevy::prelude::Res<crate::input_dialog::InputDialog>,
    livery: bevy::prelude::Res<crate::livery::LiveryEditor>,
    state: bevy::prelude::Res<bevy::prelude::State<crate::settings::AppState>>,
) {
    let missions = missions.open && *state.get() == crate::settings::AppState::Menu;
    for e in events.read() {
        let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = e else { continue };
        if (missions || controls.open || livery.open()) && ends_in(path_buf, &["json"]) {
            DROPPED.lock().unwrap().push(path_buf.clone());
        } else if livery.open() && ends_in(path_buf, &PICTURES) {
            DROPPED_PICTURES.lock().unwrap().push(path_buf.clone());
        }
    }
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
    static PICTURE: Mutex<Option<Vec<u8>>> = Mutex::new(None);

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
        pick(".json,application/json", false)
    }

    /// The same for an image, read into [`take_picture`].
    pub fn upload_picture() -> Result<()> {
        pick(".png,.jpg,.jpeg,image/png,image/jpeg", true)
    }

    fn pick(accept: &str, picture: bool) -> Result<()> {
        let js = |e: wasm_bindgen::JsValue| anyhow!("{e:?}");
        let window = web_sys::window().ok_or_else(|| anyhow!("no window"))?;
        let doc = window.document().ok_or_else(|| anyhow!("no document"))?;
        let input: web_sys::HtmlInputElement =
            doc.create_element("input").map_err(js)?.dyn_into().map_err(|_| anyhow!("no input"))?;
        input.set_type("file");
        input.set_accept(accept);
        let picked = input.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || {
            let Some(file) = picked.files().and_then(|f| f.get(0)) else { return };
            let Ok(reader) = web_sys::FileReader::new() else { return };
            let done = reader.clone();
            let on_load = Closure::<dyn FnMut()>::new(move || {
                let Ok(result) = done.result() else { return };
                if picture {
                    *PICTURE.lock().unwrap() = Some(js_sys::Uint8Array::new(&result).to_vec());
                } else if let Some(text) = result.as_string() {
                    *UPLOADED.lock().unwrap() = Some(text);
                }
            });
            reader.set_onload(Some(on_load.as_ref().unchecked_ref()));
            on_load.forget();
            let _ = if picture {
                reader.read_as_array_buffer(&file)
            } else {
                reader.read_as_text(&file)
            };
        });
        input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
        on_change.forget();
        input.click();
        Ok(())
    }

    /// The image uploaded since the last call.
    pub fn take_picture() -> Option<Vec<u8>> {
        PICTURE.lock().ok()?.take()
    }

    /// The text of the file uploaded since the last call.
    pub fn take_upload() -> Option<String> {
        UPLOADED.lock().ok()?.take()
    }
}
