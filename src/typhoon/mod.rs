//! The Eurofighter Typhoon's cockpit: its keys with dot-matrix legends (`keys`: the MHDDs'
//! bezel keys, which carry the pages' button legends the screens leave out, and the keys round
//! the panel) and its small displays (`small`: the up-front display under the HUD, the engine
//! and fuel panel under it).

pub mod keys;
pub mod small;

use bevy::prelude::*;

pub use keys::Key;

pub struct TyphoonPlugin;

impl Plugin for TyphoonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<keys::KeyFaces>().add_message::<PressKey>();
    }
}

/// Presses a Typhoon key (scripts: `press=Typhoon(ApAt)`, `press=Typhoon(Mhdd(Left:13))`).
#[derive(Message, Debug, Clone, Copy)]
pub struct PressKey(pub Key);

/// Test aid: with `SM89_TYPHOON_PNG=<dir>` a canvas (the instrument atlas with the keys, a
/// display) is written to `<dir>/typhoon_<name>.png`, once a second.
pub fn dump_png(c: &crate::canvas::Canvas, palette: &crate::palette::Palette, name: &str) {
    use std::sync::Mutex;
    static LAST: Mutex<Vec<(String, std::time::Instant)>> = Mutex::new(Vec::new());
    let Ok(dir) = std::env::var("SM89_TYPHOON_PNG") else { return };
    let Ok(mut last) = LAST.lock() else { return };
    let now = std::time::Instant::now();
    match last.iter_mut().find(|l| l.0 == name) {
        Some(l) if now.duration_since(l.1).as_secs_f32() < 1.0 => return,
        Some(l) => l.1 = now,
        None => last.push((name.to_string(), now)),
    }
    let colour = |i: u8| {
        let c = palette.color(i).to_srgba();
        [(c.red * 255.0) as u8, (c.green * 255.0) as u8, (c.blue * 255.0) as u8]
    };
    let px: Vec<u8> = c.px.iter().flat_map(|&i| colour(i)).collect();
    if let Some(img) = image::RgbImage::from_raw(c.pw() as u32, c.ph() as u32, px) {
        let _ = img.save(format!("{dir}/typhoon_{}.png", name.to_lowercase()));
    }
}
