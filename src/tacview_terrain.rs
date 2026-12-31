//! The theaters' ground for Tacview. An ACMI file has no terrain: Tacview draws the real world's
//! under the recording, whose hills are not the game's, so that aircraft and vehicles are inside
//! them. Tacview takes other elevation maps from its own data folder, though; here the game's
//! ground is written there as one, under the name the recordings give in `Theater=`
//! ([`crate::tacview`]), with a small Tacview add-on that shows it for these recordings only.
//! (The way the Lazy SF2 Patch does it for Strike Fighters 2.)
//!
//! On Windows with Tacview installed a theater's files are written when a flight in it is first
//! recorded; `--export-tacview-terrain <folder>` writes all of them, for a Tacview elsewhere.

// (The browser build has the names only.)
#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use stealth_sim::relief::Terrain;

use crate::tacview::{Geo, tacview_height};

/// The start of the maps' names in Tacview (the add-on goes by it).
const PREFIX: &str = "StealthMission89.";
/// The files' folder in Tacview's, and the add-on's.
const FOLDER: &str = "StealthMission89";
/// Samples a side: 125 m apart (250 m in the large theaters), 32 MB. What stands on the hills is
/// within a metre or two of the map's ground.
const DIM: usize = 4096;
/// Changed when what is written for the same theater changes: the files are made anew.
const VERSION: u32 = 1;
const ADD_ON: &str = include_str!("tacview_terrain.lua");

/// The theater's name in Tacview: its own with the classic flat ground.
pub(crate) fn id(theater: &str) -> String {
    let classic = if stealth_host::theater::classic_terrain() { "-classic" } else { "" };
    format!("{PREFIX}{}{classic}", theater.to_ascii_lowercase())
}

/// The ground of a theater, by the rules of the flight.
pub(crate) fn ground(theater: &str) -> Terrain {
    Terrain {
        relief: stealth_host::theater::relief(theater),
        hills: stealth_host::theater::hills(theater),
    }
}

/// A theater's elevation map: a grid even in longitude and latitude, as Tacview lays it on the
/// globe (the theater itself is wider in degrees at its north edge).
struct Map {
    id: String,
    /// The south-west corner, and the size in degrees.
    corner: (f64, f64),
    size: (f64, f64),
    dim: usize,
    /// The theater's side (m).
    side: f64,
    geo: Geo,
    ground: Terrain,
}

impl Map {
    fn new(theater: &str) -> Self {
        let theater = theater.to_ascii_lowercase();
        let corner = crate::world::geo_origin(&theater);
        let geo = Geo::at(corner.1);
        let side = stealth_formats::theater_span(&theater).0 as f64 * 512_000.0;
        // (Widest at the edge nearest the pole: the theaters are all in the north.)
        let size = geo.offset(side, side);
        let ground = ground(&theater);
        Self { id: id(&theater), corner, size, dim: DIM, side, geo, ground }
    }

    /// The samples, little-endian metres, the north row first, a row at a time.
    fn rows(&self) -> impl Iterator<Item = Vec<u8>> + '_ {
        let last = (self.dim - 1) as f64;
        (0..self.dim).map(move |row| {
            let lat = self.size.1 * (last - row as f64) / last;
            (0..self.dim)
                .flat_map(|col| {
                    let (e, n) = self.geo.metres(self.size.0 * col as f64 / last, lat);
                    let inside = e <= self.side && n <= self.side;
                    let m = if inside { self.ground.ground_m(e, n) } else { 0.0 };
                    (tacview_height(m).round().clamp(0.0, i16::MAX as f64) as u16).to_le_bytes()
                })
                .collect()
        })
    }

    /// What the files are made of: other hills in a later version of the game, other files.
    fn stamp(&self) -> String {
        let relief = self.ground.relief.bytes();
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &b in self.ground.hills.bytes().iter().chain(&relief) {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
        format!("<!-- Stealth Mission 89, version {VERSION}, ground {h:016x} -->")
    }

    fn xml(&self, raw: &str) -> String {
        let (west, south) = self.corner;
        let (east, north) = (west + self.size.0, south + self.size.1);
        let mut x = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\" standalone=\"yes\" ?>\n{}\n\
             <Resources>\n\t<CustomHeightmapList>\n\
             \t\t<CustomHeightmap Layer=\"Real World\" Id=\"{}\">\n\
             \t\t\t<File>{raw}</File>\n\t\t\t<Visible>true</Visible>\n\
             \t\t\t<BigEndian>0</BigEndian>\n\
             \t\t\t<Width>{dim}</Width>\n\t\t\t<Height>{dim}</Height>\n\
             \t\t\t<AltitudeFactor>1</AltitudeFactor>\n\t\t\t<AltitudeOffset>0</AltitudeOffset>\n\
             \t\t\t<Projection>Quad</Projection>\n",
            self.stamp(),
            self.id,
            dim = self.dim,
        );
        for (tag, lon, lat) in [
            ("BottomLeft", west, south),
            ("BottomRight", east, south),
            ("TopRight", east, north),
            ("TopLeft", west, north),
        ] {
            let _ = write!(
                x,
                "\t\t\t<{tag}>\n\t\t\t\t<Longitude>{lon:.9}</Longitude>\n\
                 \t\t\t\t<Latitude>{lat:.9}</Latitude>\n\t\t\t</{tag}>\n"
            );
        }
        x + "\t\t</CustomHeightmap>\n\t</CustomHeightmapList>\n</Resources>\n"
    }

    /// Writes the map into Tacview's folder `root`; false if it is there already.
    fn write(&self, root: &Path) -> std::io::Result<bool> {
        let dir =
            ["Data", "Terrain", "Custom", FOLDER].iter().fold(root.to_path_buf(), |p, s| p.join(s));
        // (Tacview cannot load every file with more than one dot in its name.)
        let stem = self.id.replace('.', "-");
        let (raw, xml) = (dir.join(format!("{stem}.raw")), dir.join(format!("{stem}.xml")));
        let text = self.xml(&format!("{stem}.raw"));
        let size = (self.dim * self.dim * 2) as u64;
        if std::fs::metadata(&raw).is_ok_and(|m| m.len() == size)
            && std::fs::read_to_string(&xml).is_ok_and(|t| t == text)
        {
            return Ok(false);
        }
        std::fs::create_dir_all(&dir)?;
        // The list last: it stands for complete samples.
        write_whole(&raw, self.rows())?;
        write_whole(&xml, [text.into_bytes()])?;
        Ok(true)
    }
}

/// Writes a file beside itself, then in place of the old one.
fn write_whole(path: &Path, parts: impl IntoIterator<Item = Vec<u8>>) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let write = || {
        let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        for part in parts {
            f.write_all(&part)?;
        }
        f.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        std::fs::rename(&tmp, path)
    };
    write().inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn write_add_on(root: &Path) -> std::io::Result<()> {
    let dir = root.join("AddOns").join(FOLDER);
    let path = dir.join("main.lua");
    if std::fs::read(&path).is_ok_and(|t| t == ADD_ON.as_bytes()) {
        return Ok(());
    }
    std::fs::create_dir_all(&dir)?;
    write_whole(&path, [ADD_ON.as_bytes().to_vec()])
}

/// A flight in `theater` is recorded: its ground for the Tacview of this computer, if there is
/// one (Windows), written in the background.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn install(theater: &str) {
    if !cfg!(windows) {
        return;
    }
    let Some(root) = dirs::config_dir().map(|d| d.join("Tacview")).filter(|d| d.is_dir()) else {
        return;
    };
    // One at a time (the recording and the telemetry both ask).
    static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // (By the rules of this flight, whatever is flown when the thread gets to it.)
    let map = Map::new(theater);
    let done = std::thread::Builder::new().name("tacview terrain".into()).spawn(move || {
        let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        match write_add_on(&root).and_then(|()| map.write(&root)) {
            Ok(true) => {
                bevy::log::info!("tacview terrain: {} written to {}", map.id, root.display())
            }
            Ok(false) => {}
            Err(e) => bevy::log::warn!("tacview terrain: {}: {e}", root.display()),
        }
    });
    if let Err(e) = done {
        bevy::log::warn!("tacview terrain: {e}");
    }
}

/// `--export-tacview-terrain <folder>`: every theater's ground and the add-on, laid out as in
/// Tacview's folder, and out.
#[cfg(not(target_arch = "wasm32"))]
pub fn export_if_asked() {
    let mut args = std::env::args().skip_while(|a| a != "--export-tacview-terrain");
    if args.next().is_none() {
        return;
    }
    let Some(root) = args.next().filter(|a| !a.starts_with("--")).map(PathBuf::from) else {
        eprintln!("--export-tacview-terrain <folder>: which folder?");
        std::process::exit(2);
    };
    let write = || -> std::io::Result<()> {
        write_add_on(&root)?;
        for theater in stealth_host::theater::codes() {
            let map = Map::new(&theater);
            let what = if map.write(&root)? { "written" } else { "there already" };
            println!("{}: {what}", map.id);
        }
        Ok(())
    };
    if let Err(e) = write() {
        eprintln!("{}: {e}", root.display());
        std::process::exit(1);
    }
    println!(
        "Copy what is in {} into %APPDATA%\\Tacview, restart Tacview and switch the add-on\n\
         \"Stealth Mission 89\" on in its Add-ons menu.",
        root.display()
    );
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map's height at a place in degrees off the corner, between its samples as Tacview
    /// draws it.
    fn read(map: &Map, rows: &[Vec<u8>], (lon, lat): (f64, f64)) -> f64 {
        let last = (map.dim - 1) as f64;
        let (x, y) = (lon / map.size.0 * last, (1.0 - lat / map.size.1) * last);
        let (i, j) = ((x as usize).min(map.dim - 2), (y as usize).min(map.dim - 2));
        let (tx, ty) = (x - i as f64, y - j as f64);
        let at =
            |i: usize, j: usize| u16::from_le_bytes([rows[j][2 * i], rows[j][2 * i + 1]]) as f64;
        (at(i, j) * (1.0 - tx) + at(i + 1, j) * tx) * (1.0 - ty)
            + (at(i, j + 1) * (1.0 - tx) + at(i + 1, j + 1) * tx) * ty
    }

    /// What stands on the game's ground stands on the map's, all over a theater, to a few metres.
    #[test]
    fn the_map_is_the_ground() {
        std::thread::scope(|s| {
            for theater in ["korea", "ukraine", "suwalki"] {
                s.spawn(move || is_the_ground(theater));
            }
        });
    }

    fn is_the_ground(theater: &str) {
        let map = Map::new(theater);
        let rows: Vec<_> = map.rows().collect();
        assert_eq!((rows.len(), rows[0].len()), (map.dim, map.dim * 2));
        let (mut off, mut highest) = (Vec::new(), 0f64);
        for k in 0..40_000 {
            // Scattered evenly.
            let f = |a: f64| (k as f64 * a).fract() * (map.side - 2000.0) + 1000.0;
            let (e, n) = (f(0.754_877_666), f(0.569_840_291));
            let ground = tacview_height(map.ground.ground_m(e, n));
            highest = highest.max(ground);
            off.push((read(&map, &rows, map.geo.offset(e, n)) - ground).abs());
        }
        off.sort_by(f64::total_cmp);
        let part = |p: f64| off[(off.len() as f64 * p) as usize];
        assert!(highest > 100.0, "{highest}");
        assert!(part(0.5) < 1.0 && part(0.95) < 2.5, "{} {}", part(0.5), part(0.95));
    }

    #[test]
    fn written_once_and_again_when_it_changes() {
        let root = std::env::temp_dir().join(format!("sm89-tacview-{}", std::process::id()));
        let mut map = Map::new("korea");
        map.dim = 16;
        assert!(map.write(&root).unwrap());
        assert!(!map.write(&root).unwrap());
        map.ground.hills = Default::default();
        assert!(map.write(&root).unwrap());
        let dir = root.join("Data/Terrain/Custom/StealthMission89");
        let raw = dir.join("StealthMission89-korea.raw");
        assert_eq!(std::fs::metadata(raw).unwrap().len(), 16 * 16 * 2);
        let xml = std::fs::read_to_string(dir.join("StealthMission89-korea.xml")).unwrap();
        assert!(xml.contains("Id=\"StealthMission89.korea\""));
        assert!(xml.contains("<File>StealthMission89-korea.raw</File>"));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "no .tmp left");
        std::fs::remove_dir_all(root).unwrap();
    }
}
