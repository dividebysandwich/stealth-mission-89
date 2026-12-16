//! Theater data the simulation needs, without the renderer.

use anyhow::{Context, Result};
use stealth_mission::GameData;
use stealth_sim::{SimData, TheaterTiles};

/// Tile data of a remake theater (`assets/theaters/<code>.ron`).
pub fn load_tiles(code: &str) -> Result<TheaterTiles> {
    let rel = format!("theaters/{}.ron", code.to_ascii_lowercase());
    let mut tiles = TheaterTiles::read_ron(&crate::assets::read(&rel)?).context(rel)?;
    tiles.relief = relief(code);
    tiles.hills = hills(code);
    tiles.helipads = helipads(code);
    tiles.runways = runways(code);
    tiles.parking = parking(code);
    Ok(tiles)
}

/// A theater's helipads (`assets/theaters/<code>.helipads`; none without one).
pub fn helipads(code: &str) -> Vec<(i32, i32)> {
    TheaterTiles::read_helipads(|name| crate::assets::read(name.trim_start_matches("../")), code)
}

/// A theater's runways (`assets/theaters/<code>.runways`; none without one).
pub fn runways(code: &str) -> Vec<stealth_sim::Runway> {
    TheaterTiles::read_runways(|name| crate::assets::read(name.trim_start_matches("../")), code)
}

/// A theater's apron parking spots (`assets/theaters/<code>.parking`; none without one).
pub fn parking(code: &str) -> Vec<stealth_sim::Parking> {
    TheaterTiles::read_parking(|name| crate::assets::read(name.trim_start_matches("../")), code)
}

/// A theater's relief (`assets/theaters/<code>.relief`; flat without one).
pub fn relief(code: &str) -> stealth_sim::relief::Relief {
    TheaterTiles::read_relief(|name| crate::assets::read(name.trim_start_matches("../")), code)
}

/// The classic flat ground for everything of this process: the rules of the flight or
/// campaign being played (a coop server's for its players).
static CLASSIC_TERRAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_classic_terrain(on: bool) {
    CLASSIC_TERRAIN.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn classic_terrain() -> bool {
    CLASSIC_TERRAIN.load(std::sync::atomic::Ordering::Relaxed)
}

/// A theater's hills (`assets/theaters/<code>.hills`; flat without one, or with the classic
/// terrain).
pub fn hills(code: &str) -> stealth_sim::hills::Hills {
    if classic_terrain() {
        return Default::default();
    }
    TheaterTiles::read_hills(|name| crate::assets::read(name.trim_start_matches("../")), code)
}

/// The simulation's tables, with the tiles of theater `index` (`code`) if they are not among
/// the sim data's.
pub fn sim_data(index: usize, code: &str) -> Result<SimData> {
    let d = sim_tables()?;
    if d.theaters.get(index).is_some() {
        return Ok(d);
    }
    let tiles = load_tiles(code)?;
    Ok(d.with_theater(index, || tiles))
}

/// The mission generator's tables.
pub fn game_data() -> Result<GameData> {
    GameData::load_with(|name| match name.strip_prefix("../") {
        Some(rel) => crate::assets::read(rel),
        None => crate::assets::read(&format!("mission/{name}")),
    })
}

/// The simulation's tables and the classic theaters' tiles (`assets/sim`).
pub fn sim_tables() -> Result<SimData> {
    SimData::load_with(|name| match name.strip_prefix("../") {
        Some(rel) => crate::assets::read(rel),
        None => crate::assets::read(&format!("sim/{name}")),
    })
}

/// Index of a theater code ("central_europe").
pub fn theater_index(code: &str) -> Option<usize> {
    stealth_formats::ALL_THEATERS.iter().position(|t| t.eq_ignore_ascii_case(code))
}

/// The theater codes, lower case.
pub fn codes() -> Vec<String> {
    stealth_formats::ALL_THEATERS.iter().map(|t| t.to_ascii_lowercase()).collect()
}

/// The classic theaters first, then the remake's own (file prefix, display name).
pub const THEATERS: [(&str, &str); 12] = [
    ("libya", "Libya (1986)"),
    ("persian_gulf", "Persian Gulf (1984)"),
    ("north_cape", "North Cape"),
    ("central_europe", "Central Europe"),
    ("vietnam", "Vietnam"),
    ("middle_east", "Middle East"),
    ("desert_storm", "Desert Storm"),
    ("cuba", "Cuba"),
    ("korea", "Korea"),
    ("ukraine", "Ukraine (2026)"),
    ("gulf_of_finland", "Gulf of Finland (2027)"),
    ("suwalki", "Suwalki Gap (2027)"),
];

/// A theater's display name ("central_europe": "Central Europe"; the code itself if unknown).
pub fn theater_name(code: &str) -> String {
    THEATERS
        .iter()
        .find(|t| t.0.eq_ignore_ascii_case(code))
        .map_or_else(|| code.to_ascii_uppercase(), |t| t.1.to_string())
}
