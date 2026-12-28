//! SAM sites drawn as the system their radar type is: a site whose radar is another system than
//! its theater library's SAM models (an era's radars, `assets/mission/eras.ron` `sams`; the
//! S-200 sites of the S-75 theaters) has its radar and launchers drawn with the shared models
//! of `assets/models/sams.glb` (tools/models/sam_sites.py `SYSTEMS`). Render only: the
//! simulation's sites stay as built.

use std::collections::HashMap;
use std::sync::OnceLock;

use stealth_formats::terrain::LEVEL_UNIT;

use crate::world::Theater;

/// The shared models' file.
pub const FILE: &str = "sams";

/// A SAM system with models of its own, in `SYSTEMS` order of sam_sites.py.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum System {
    Sa2,
    S300,
    Hawk,
    Buk,
    Pantsir,
    Tor,
    Osa,
    Sa5,
    Kub,
}

/// The system a radar type (units.ron id) is drawn as: its own, or the nearest one with models
/// (the S-125 as the S-75, the S-300V and S-400 as the S-300PS, the Buk-M1 as the Buk-M2).
fn system_of(radar: &str) -> Option<System> {
    use System::*;
    Some(match radar {
        "sa2" | "sa3" => Sa2,
        "sa5" => Sa5,
        "sa6" => Kub,
        "sa8" => Osa,
        "sa10" | "sa12" | "sa21" => S300,
        "sa11" | "sa17" => Buk,
        "sa15" => Tor,
        "sa22" => Pantsir,
        "hawk" => Hawk,
        _ => return None,
    })
}

/// What a library's SAM tile model is: the battery's radar (its centre) or a launcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Radar,
    Launcher,
}

/// Per library (tools/theater/libraries `kinds`): its SAM models and the system each shows.
const TILES: &[(&str, &[(u8, Role, System)])] = &[
    (
        "central_europe",
        &[
            (33, Role::Launcher, System::S300),
            (38, Role::Radar, System::S300),
            (76, Role::Launcher, System::Tor),
            (83, Role::Radar, System::Tor),
            (87, Role::Launcher, System::Buk),
            (88, Role::Radar, System::Buk),
            (89, Role::Launcher, System::Pantsir),
            (90, Role::Radar, System::Pantsir),
        ],
    ),
    ("cuba", &[(33, Role::Launcher, System::Sa2), (38, Role::Radar, System::Sa2)]),
    ("desert_storm", &[(47, Role::Launcher, System::Sa2), (52, Role::Radar, System::Sa2)]),
    ("korea", &[(33, Role::Launcher, System::Sa2), (38, Role::Radar, System::Sa2)]),
    (
        "libya",
        &[
            (44, Role::Launcher, System::Sa2),
            (49, Role::Radar, System::Sa2),
            (76, Role::Launcher, System::Osa),
        ],
    ),
    ("middle_east", &[(47, Role::Launcher, System::Sa2), (52, Role::Radar, System::Sa2)]),
    ("north_cape", &[(31, Role::Launcher, System::S300), (36, Role::Radar, System::S300)]),
    ("persian_gulf", &[(47, Role::Launcher, System::Hawk), (52, Role::Radar, System::Hawk)]),
    ("vietnam", &[(33, Role::Launcher, System::Sa2), (38, Role::Radar, System::Sa2)]),
];

/// The tile model `shape` of library `library` is a SAM site's, which may stand there as
/// another system's model (`swaps`).
pub(crate) fn is_tile(library: &str, shape: u8) -> bool {
    TILES.iter().any(|t| t.0 == library && t.1.iter().any(|s| s.0 == shape))
}

/// The desert theaters' sites wear the sand paint.
const DESERT: &[&str] = &["desert_storm", "libya", "middle_east", "persian_gulf"];

/// Launchers further from their battery's radar than this (world units) are not its own (the
/// launchers stand 420 to 450 m out).
const REACH_WU: f64 = 1200.0;
/// A radar's tile object is within this of its world object (world units).
const RADAR_WU: f64 = 80.0;

/// The radar ids in type order (units.ron), kept when the mission data is loaded.
static RADARS: OnceLock<Vec<String>> = OnceLock::new();

pub fn remember(radars: &[String]) {
    let _ = RADARS.set(radars.to_vec());
}

/// The model of a ground unit of a SAM system: a vehicle's (SA-8, SA-15) the system's
/// launcher; a placed battery's radar, and its launcher (`radar`: its battery's radar).
pub(crate) fn vehicle(
    kind: stealth_sim::aaa::GroundKind,
    radar: Option<stealth_sim::aaa::GroundKind>,
    desert: bool,
) -> Option<u16> {
    use stealth_sim::aaa::GroundKind as K;
    let system = match kind {
        K::Sa8 => System::Osa,
        K::Sa15 => System::Tor,
        _ => {
            let (role, site) = match radar {
                Some(r) => (Role::Launcher, r),
                None => (Role::Radar, kind),
            };
            return Some(model(system_of(site.sam_site()?.0)?, role, desert));
        }
    };
    Some(model(system, Role::Launcher, desert))
}

/// The desert paint in theater library `library`.
pub(crate) fn desert(library: &str) -> bool {
    DESERT.contains(&library)
}

/// The shared model (sams.glb number) of a system's launcher or radar.
fn model(system: System, role: Role, desert: bool) -> u16 {
    system as u16 * 4 + if desert { 2 } else { 0 } + if role == Role::Radar { 1 } else { 0 }
}

/// The SAM tile objects of a theater drawn with a shared model: (lod, col, row, index) ->
/// sams.glb model number, for the world objects (map x, y, radar type) of a mission or the
/// theater.
pub fn swaps(
    theater: &Theater,
    library: &str,
    objects: impl Iterator<Item = (i32, i32, i16)>,
) -> HashMap<(usize, i32, i32, u16), u16> {
    let mut out = HashMap::new();
    let Some(radars) = RADARS.get() else { return out };
    let Some((_, tiles)) = TILES.iter().find(|t| t.0 == library) else { return out };
    let desert = desert(library);
    // The library's SAM tile objects: key, position (world units), role, system.
    let lod = 1usize;
    let unit = LEVEL_UNIT[lod];
    let mut sam = Vec::new();
    for row in 0..theater.grid.dim(lod) {
        for col in 0..theater.grid.dim(lod) {
            let t = theater.grid.tile(lod, col, row) as usize;
            let Some(objs) = theater.tiles.tiles.get(lod).and_then(|l| l.get(t)) else { continue };
            for (k, o) in objs.iter().enumerate() {
                if let Some(&(_, role, system)) = tiles.iter().find(|s| s.0 == o.shape) {
                    let east = (col as f64 * 4096.0 + 2048.0 + o.x as f64) * unit;
                    let north = (row as f64 * 4096.0 + 2048.0 + o.y as f64) * unit;
                    sam.push(((lod, col, row, k as u16), (east, north), role, system));
                }
            }
        }
    }
    // Each SAM radar's site: its radar tile and the system its radar type is drawn as.
    let mut batteries: Vec<((f64, f64), System)> = Vec::new();
    for (x, y, unit_type) in objects {
        let Some(system) = radars.get(unit_type.max(0) as usize).and_then(|r| system_of(r)) else {
            continue;
        };
        let (east, north) = crate::world::map_to_wu(x, y);
        let near = sam
            .iter()
            .filter(|s| s.2 == Role::Radar)
            .map(|s| (s, (s.1.0 - east).hypot(s.1.1 - north)))
            .filter(|(_, d)| *d < RADAR_WU)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((&(key, at, _, shown), _)) = near else { continue };
        batteries.push((at, system));
        if shown != system {
            out.insert(key, model(system, Role::Radar, desert));
        }
    }
    // The launchers round them, each its nearest battery's.
    for &(key, (east, north), role, shown) in &sam {
        if role != Role::Launcher {
            continue;
        }
        let nearest = batteries
            .iter()
            .map(|&(at, system)| ((at.0 - east).hypot(at.1 - north), system))
            .filter(|(d, _)| *d < REACH_WU)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, system)) = nearest
            && system != shown
        {
            out.insert(key, model(system, Role::Launcher, desert));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_has_its_models() {
        // sams.glb holds 4 models per system (tools/models/sam_sites.py `SYSTEMS`).
        assert_eq!(model(System::Kub, Role::Radar, true), 35);
        assert_eq!(model(System::Sa5, Role::Launcher, false), 28);
        use stealth_sim::aaa::GroundKind as K;
        for k in stealth_sim::custom::placeable_kinds(false) {
            if k.sam_site().is_some() {
                assert!(vehicle(k, None, false).is_some_and(|n| n % 2 == 1), "{k:?}");
                let launcher = vehicle(K::SamLauncher, Some(k), false);
                assert!(launcher.is_some_and(|n| n % 2 == 0), "{k:?}");
            }
        }
        for r in ["sa2", "sa3", "sa5", "sa6", "sa8", "sa10", "sa11", "sa12", "sa15", "sa17"] {
            assert!(system_of(r).is_some(), "{r}");
        }
    }
}
