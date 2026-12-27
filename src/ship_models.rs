//! A carrier group's escorts drawn as Arleigh Burke class destroyers: from 1991 on
//! (`stealth_formats::BURKE_YEARS`: the Cold War and today, not the Vietnam era), the theater
//! library's classic destroyers that escort a carrier are drawn with the shared model of
//! `assets/models/ships.glb` (tools/models/ships.py). The enemy's destroyers (armed: world
//! objects with a radar) and those sailing alone stay as they are. The simulation knows the
//! same ships as Burkes (`stealth_sim::Sim::burkes`: their missiles rise from the model's
//! launch cells).

use std::collections::HashMap;

use stealth_formats::terrain::LEVEL_UNIT;
use stealth_formats::{BURKE_YEARS, Era};

use crate::world::Theater;

/// The shared models' file: the Burke, model 0 with the bow north, 1 with it south (2: the
/// Krivak, which the North Cape's models refer to).
pub const FILE: &str = "ships";
/// A carrier's escorts are the ships this close to it (map units, either way): the
/// simulation's `naval::ESCORT_REACH`.
const ESCORT_REACH: i32 = 768;
/// World object flags (`stealth_mission::world::flags`).
const CARRIER: i16 = 0x200;

/// The destroyer tile objects of a theater drawn as Burkes: (lod, col, row, index) -> ships.glb
/// model number, for the world objects (map x, y, radar type, flags) of a mission or the
/// theater, flown in `era`.
pub fn swaps(
    theater: &Theater,
    library: &str,
    era: Era,
    objects: &[(i32, i32, i16, i16)],
) -> HashMap<(usize, i32, i32, u16), u16> {
    let mut out = HashMap::new();
    let Some((shape, north)) = stealth_formats::destroyer_shape(library) else { return out };
    if !era.in_theater(&theater.id).allows(BURKE_YEARS) {
        return out;
    }
    let carriers: Vec<(i32, i32)> =
        objects.iter().filter(|o| o.3 & CARRIER != 0).map(|o| (o.0, o.1)).collect();
    if carriers.is_empty() {
        return out;
    }
    let armed: Vec<(i32, i32)> = objects.iter().filter(|o| o.2 != 0).map(|o| (o.0, o.1)).collect();
    // The ships are on level 2.
    let lod = 2usize;
    let unit = LEVEL_UNIT[lod] as i32;
    for row in 0..theater.grid.dim(lod) {
        for col in 0..theater.grid.dim(lod) {
            let t = theater.grid.tile(lod, col, row) as usize;
            let Some(objs) = theater.tiles.tiles.get(lod).and_then(|l| l.get(t)) else { continue };
            for (k, o) in objs.iter().enumerate().filter(|(_, o)| o.shape & 0x7F == shape) {
                let east = (col * 4096 + 2048 + o.x as i32) * unit;
                let north_wu = (row * 4096 + 2048 + o.y as i32) * unit;
                let (x, y) = (east >> 5, 0x8000 - (north_wu >> 5));
                let near = |c: &(i32, i32)| {
                    (x - c.0).abs() < ESCORT_REACH && (y - c.1).abs() < ESCORT_REACH
                };
                if carriers.iter().any(near) && !armed.contains(&(x, y)) {
                    out.insert((lod, col, row, k as u16), if north { 0 } else { 1 });
                }
            }
        }
    }
    out
}
