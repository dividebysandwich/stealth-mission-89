//! The flight model files: the game's own and those free to pass on in `assets/fdm`, those not to
//! be sold in `assets/fdm-nc`. In the browser and on Android the first are compiled into the
//! program like its other data; the second must not be, and come over the asset server instead.

use anyhow::{Context, Result};

/// The files that are not to be sold.
const APART: [&str; 3] = ["f15e", "f4e", "c130"];

fn path(name: &str) -> String {
    let dir = if APART.contains(&name) { "fdm-nc" } else { "fdm" };
    format!("{dir}/{name}.xml")
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod by_server {
    pub fn read(_: &str) -> Option<String> {
        None
    }

    pub fn ready(_: &str) -> bool {
        true
    }
}

/// Fetched as the game starts.
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub mod by_server {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use bevy::asset::io::Reader;
    use bevy::asset::{AssetLoader, LoadContext};
    use bevy::prelude::*;

    static TEXTS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

    /// A file's text; it goes to `TEXTS` as it arrives.
    #[derive(Asset, TypePath)]
    pub struct FlightModelFile;

    #[derive(Default, TypePath)]
    struct Loader;

    impl AssetLoader for Loader {
        type Asset = FlightModelFile;
        type Settings = ();
        type Error = std::io::Error;

        async fn load(
            &self,
            reader: &mut dyn Reader,
            _: &(),
            context: &mut LoadContext<'_>,
        ) -> Result<FlightModelFile, std::io::Error> {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes).await?;
            let text = String::from_utf8(bytes).map_err(std::io::Error::other)?;
            let path = context.path().to_string();
            TEXTS.lock().unwrap().get_or_insert_default().insert(path, text);
            Ok(FlightModelFile)
        }

        fn extensions(&self) -> &[&str] {
            &["xml"]
        }
    }

    pub fn plugin(app: &mut App) {
        app.init_asset::<FlightModelFile>().register_asset_loader(Loader).add_systems(
            Startup,
            |server: Res<AssetServer>, mut held: Local<Vec<Handle<FlightModelFile>>>| {
                held.extend(super::APART.map(|name| server.load(super::path(name))));
            },
        );
    }

    pub fn read(path: &str) -> Option<String> {
        TEXTS.lock().unwrap().as_ref()?.get(path).cloned()
    }

    pub fn ready(name: &str) -> bool {
        !super::APART.contains(&name) || read(&super::path(name)).is_some()
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
pub use by_server::plugin;

/// Whether an aircraft's file is here to be read.
pub fn ready(name: &str) -> bool {
    by_server::ready(name)
}

/// The text of an aircraft's, an engine's or a propeller's file.
pub fn read(name: &str) -> Result<String> {
    let path = path(name);
    match by_server::read(&path) {
        Some(text) => Ok(text),
        None => crate::asset_path::read_to_string(&path).with_context(|| path.clone()),
    }
}
