//! Which of a model's faces are paint. The model files have a palette colour a face and nothing
//! else, but the builders shade every painted face by its direction along a ramp of the palette
//! (tools/models/mklib.py `Ramp`): a face in the colour its direction gives on one of its model's
//! paint ramps is paint; glass, dark intakes and nozzles, tyres and bays are not.

use glam::Vec3;

use crate::unwrap::Face;

/// The light the ramps are shaded by (mklib.py `LIGHT`, in the model's frame here).
const LIGHT: Vec3 = Vec3::new(-0.3, 1.0, -0.2);

/// The paint ramps of each model (lit, shaded): the builders' (tools/models/aircraft.py,
/// ah1z.py, ...), as measured on the model files' faces by area.
const RAMPS: &[(&str, &[(u8, u8)])] = &[
    ("aircraft_000", &[(224, 234)]),
    ("aircraft_002", &[(224, 234)]),
    ("aircraft_003", &[(225, 235)]),
    ("aircraft_004", &[(224, 234)]),
    ("aircraft_005", &[(230, 236)]),
    ("aircraft_006", &[(224, 234)]),
    ("aircraft_007", &[(229, 239)]),
    ("aircraft_008", &[(231, 237)]),
    ("aircraft_009", &[(224, 234), (232, 238)]),
    ("aircraft_013", &[(229, 239)]),
    ("aircraft_014", &[(224, 234), (229, 239)]),
    ("aircraft_016", &[(225, 235), (224, 234)]),
    ("aircraft_017", &[(229, 239)]),
    ("aircraft_018", &[(224, 234), (229, 239)]),
    ("aircraft_019", &[(225, 235)]),
    ("aircraft_020", &[(225, 235)]),
    ("aircraft_021", &[(226, 236), (226, 231), (230, 236)]),
    ("aircraft_022", &[(225, 235), (229, 239)]),
    ("aircraft_023", &[(231, 237)]),
    ("aircraft_024", &[(152, 158), (156, 158)]),
    ("aircraft_025", &[(167, 174), (168, 175)]),
    ("aircraft_026", &[(225, 235)]),
    ("aircraft_027", &[(230, 236)]),
    ("aircraft_028", &[(224, 234)]),
    ("aircraft_029", &[(232, 238), (230, 236)]),
    ("aircraft_030", &[(231, 237), (229, 235)]),
    ("aircraft_031", &[(225, 235), (230, 236)]),
    ("aircraft_032", &[(233, 239)]),
    ("aircraft_033", &[(226, 236)]),
    ("aircraft_034", &[(226, 236), (224, 232), (230, 236)]),
    ("aircraft_037", &[(232, 238)]),
    ("aircraft_038", &[(225, 235), (229, 239)]),
    ("aircraft_039", &[(225, 235), (229, 239)]),
    ("aircraft_040", &[(225, 235), (229, 239)]),
    ("aircraft_043", &[(225, 231), (226, 232)]),
    ("aircraft_045", &[(232, 238), (230, 236)]),
    ("aircraft_046", &[(228, 238), (226, 232)]),
    ("aircraft_047", &[(232, 238)]),
    ("aircraft_048", &[(230, 237)]),
    ("aircraft_049", &[(167, 174), (168, 175)]),
    ("aircraft_075", &[(230, 236)]),
    ("aircraft_076", &[(232, 238)]),
    ("aircraft_077", &[(171, 175), (172, 175)]),
    ("aircraft_078", &[(226, 234), (228, 234)]),
    ("aircraft_079", &[(230, 236)]),
    ("aircraft_081", &[(230, 236)]),
    ("aircraft_200", &[(227, 233), (231, 237)]),
    ("aircraft_205", &[(227, 233), (231, 237)]),
    ("aircraft_211", &[(226, 236)]),
    ("drones_102", &[(170, 175), (164, 169), (241, 243)]),
    ("drones_107", &[(170, 175), (164, 169), (241, 243)]),
];

/// The ground units' greens (tools/models/air_defence.py `OLIVE`, `OLIVE_DARK`, `NATO`,
/// `NATO_DARK`; sam_sites.py `FOREST`), those with patches of khaki too, and the sand of the
/// desert theaters' SAM sites (`DESERT`).
const GREEN: &[(u8, u8)] = &[(166, 175), (170, 175), (169, 175), (172, 175)];
const GREEN_KHAKI: &[(u8, u8)] = &[(166, 175), (170, 175), (161, 165)];
const SAND: &[(u8, u8)] = &[(193, 197), (195, 197)];

/// The ground units painted, by their number in aaa.glb (`aaa_117`), of each side: vehicles,
/// guns and launchers; not people, buildings, boats and civilian trucks.
const BLUE_UNITS: &[u16] =
    &[113, 114, 115, 118, 119, 121, 122, 130, 131, 145, 146, 147, 151, 152, 154];
const RED_UNITS: &[u16] = &[110, 111, 117, 120, 129, 133, 135, 144, 148, 149, 150, 153, 155, 156];
/// Those with khaki patches: T-90, T-55, T-72.
const KHAKI_UNITS: &[u16] = &[117, 148, 150];

/// The guns in pits of earth (S-60, KS-19), whose walls share some of the paint's colours.
const IN_PITS: &[&str] = &["aaa_111", "aaa_144"];

/// The theater libraries' own SAM sites (tools/theater/libraries' `sa_missile`, `sam_radar`,
/// `mobile_sam`, and Central Europe's SA-15/17/22 models), and whether they are sand.
const SITES: &[(&str, &[u16], bool)] = &[
    ("central_europe", CENTRAL_EUROPE, false),
    ("ukraine", CENTRAL_EUROPE, false),
    ("suwalki", CENTRAL_EUROPE, false),
    ("gulf_of_finland", CENTRAL_EUROPE, false),
    ("cuba", &[33, 38], false),
    ("korea", &[33, 38], false),
    ("vietnam", &[33, 38], false),
    ("north_cape", &[31, 36], false),
    ("desert_storm", &[47, 52], true),
    ("libya", &[44, 49, 76], true),
    ("middle_east", &[47, 52], true),
    ("persian_gulf", &[47, 52], true),
];
const CENTRAL_EUROPE: &[u16] = &[33, 38, 76, 83, 87, 88, 89, 90];
/// The SAM systems' shared models (sams.glb): of each four the last two are sand.
const SAMS: u16 = 36;

/// The types (`Catalogue::automatic`) all ground units of a side have.
pub const BLUE_VEHICLE: &str = "vehicle_blue";
pub const RED_VEHICLE: &str = "vehicle_red";

/// A ground unit's type and paint ramps, by its root node's name; None for another model.
fn ground(node: &str) -> Option<(&'static str, &'static [(u8, u8)])> {
    let (family, n) = node.rsplit_once('_')?;
    let n: u16 = n.parse().ok()?;
    match family {
        "aaa" if BLUE_UNITS.contains(&n) => Some((BLUE_VEHICLE, GREEN)),
        "aaa" if KHAKI_UNITS.contains(&n) => Some((RED_VEHICLE, GREEN_KHAKI)),
        "aaa" if RED_UNITS.contains(&n) => Some((RED_VEHICLE, GREEN)),
        "sams" if n < SAMS => Some((RED_VEHICLE, if n % 4 < 2 { GREEN } else { SAND })),
        _ => {
            let (.., sand) = SITES.iter().find(|s| s.0 == family && s.1.contains(&n))?;
            Some((RED_VEHICLE, if *sand { SAND } else { GREEN }))
        }
    }
}

/// The type of ground unit `node` is, None for an aircraft or one that takes no paint.
pub fn vehicle(node: &str) -> Option<&'static str> {
    ground(node).map(|g| g.0)
}

/// Whether `node` is a SAM site's of the scenery or the systems' shared ones (not a unit of
/// aaa.glb).
pub fn sam_site(node: &str) -> bool {
    !node.starts_with("aaa_") && ground(node).is_some()
}

/// The ground units that take a livery.
pub fn vehicles() -> impl Iterator<Item = String> {
    let aaa = BLUE_UNITS.iter().chain(RED_UNITS).map(|n| format!("aaa_{n:03}"));
    let sites = SITES.iter().flat_map(|s| s.1.iter().map(move |n| format!("{}_{n:03}", s.0)));
    aaa.chain((0..SAMS).map(|n| format!("sams_{n:03}"))).chain(sites)
}

/// The aircraft models that take a livery (their root nodes' names).
pub fn models() -> impl Iterator<Item = &'static str> {
    RAMPS.iter().map(|r| r.0)
}

/// The paint ramps of model `node`, None for one that takes no livery.
pub fn of(node: &str) -> Option<&'static [(u8, u8)]> {
    RAMPS.iter().find(|r| r.0 == node).map(|r| r.1).or_else(|| ground(node).map(|g| g.1))
}

/// How far down its ramp a face turned to `n` is shaded, 0 lit .. 1 in the shade.
fn turned(n: Vec3) -> f32 {
    (((1.0 - n.dot(LIGHT.normalize())) / 2.0 - 0.05) / 0.9).clamp(0.0, 1.0)
}

/// Whether a face of palette colour `colour` turned to `n` is painted in one of `ramps`, `off` by
/// no more shades than that. (Some models' left halves are mirrored copies in the right half's
/// shades.)
fn matches(ramps: &[(u8, u8)], colour: u8, n: Vec3, off: f32) -> bool {
    [n, n * Vec3::new(-1.0, 1.0, 1.0)].map(turned).iter().any(|t| {
        ramps.iter().any(|&(lo, hi)| {
            let c = lo as f32 + t * (hi - lo) as f32;
            (lo..=hi).contains(&colour) && (c - colour as f32).abs() < off
        })
    })
}

/// The most triangles of one polygon looked for.
const POLYGON: usize = 8;

/// Finds which of the `faces` of a mesh of `model`, all of palette colour `colour`, are paint.
pub fn find_paint(model: &str, colour: u8, faces: &mut [Face]) {
    let Some(ramps) = of(model) else { return };
    if ground(model).is_some() && !IN_PITS.contains(&model) {
        // Their paint's colours are nothing else's, and some are turned after their shading (a
        // battery's vans and trucks).
        let paint = ramps.iter().any(|r| (r.0..=r.1).contains(&colour));
        faces.iter_mut().for_each(|f| f.paint = paint);
    } else {
        shaded(ramps, colour, faces);
    }
}

/// Finds the faces in the shades their directions give on one of `ramps`. The builders shade whole polygons: the triangles of a warped one face their own ways
/// and only their mean direction gives its colour. (They follow one another in the file.)
fn shaded(ramps: &[(u8, u8)], colour: u8, faces: &mut [Face]) {
    for f in faces.iter_mut() {
        f.paint = matches(ramps, colour, f.normal(), 1.01);
    }
    if !ramps.iter().any(|r| (r.0..=r.1).contains(&colour)) {
        return;
    }
    let corner = |a: Vec3, b: Vec3| a.distance_squared(b) < 1e-8;
    let joined = |a: &Face, b: &Face| {
        a.p.iter().filter(|p| b.p.iter().any(|q| corner(**p, *q))).count() >= 2
    };
    for i in 0..faces.len() {
        let mut sum = faces[i].area();
        for j in i + 1..faces.len().min(i + POLYGON) {
            if !faces[i..j].iter().any(|f| joined(f, &faces[j])) {
                break;
            }
            sum += faces[j].area();
            let n = sum.normalize_or_zero();
            let run = &mut faces[i..=j];
            if run.iter().any(|f| !f.paint)
                && run.iter().all(|f| f.normal().dot(n) > 0.5 || f.area().length() < 0.02)
                && matches(ramps, colour, n, 0.52)
            {
                run.iter_mut().for_each(|f| f.paint = true);
            }
        }
    }
}

/// How bright a painted face turned to `n` is drawn, times its paint's colour: the shading the
/// ramps give the plain model, gentler.
pub fn shade(n: Vec3) -> f32 {
    1.08 - 0.42 * turned(n)
}

/// What of a model takes part, by its node's name: not its lights and lines, flames, nozzles'
/// glow, a sonar or MAD bird let down on its cable (slots 30, 31: far below); the rotors (turned
/// by state slot 17) have their own look. Of a ground unit only the intact vehicle: not its
/// wreck, nor the earth walls round it.
pub fn node_takes_paint(name: &str, rotor: bool) -> bool {
    let aircraft = name.starts_with("aircraft_") || name.starts_with("drones_");
    !rotor
        && (aircraft || name.contains("_s1v0"))
        && !name.contains("_pal_")
        && !["_exhaust", "_s13v1", "_s14v1", "_s30v1", "_s31v1"].iter().any(|s| name.contains(s))
}

/// Whether a node (`.._s12v1`: only with 1 in the model's state slot 12) is there on an aircraft in
/// flight, as the editor shows it: the gear up, the bays shut.
pub fn in_flight(name: &str) -> bool {
    name.split("_s").skip(1).all(|part| {
        let Some((slot, rest)) = part.split_once('v') else { return true };
        let Ok(slot) = slot.parse::<u8>() else { return true };
        let value: String = rest.chars().take_while(char::is_ascii_digit).collect();
        value == if slot == 12 { "1" } else { "0" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_is_there_in_flight() {
        for n in ["aircraft_024", "aircraft_024_part3", "a_s12v1", "a_s5v0_lod1", "a_s5v0_s12v1"] {
            assert!(in_flight(n), "{n}");
        }
        for n in ["a_s12v0", "a_s5v1", "a_s12v1_s8v2", "a_s5v0_s8v1_pal_3"] {
            assert!(!in_flight(n), "{n}");
        }
    }

    /// A warped quad in its mean direction's shade is paint, both halves of it; in another
    /// shade it is not.
    #[test]
    fn a_warped_polygon_is_paint() {
        let ramps = [(225, 235)];
        let q =
            [[0.0, 0.0, 0.0], [0.0, 0.7, 1.0], [1.0, 0.0, 1.0], [1.0, 0.7, 0.0]].map(Vec3::from);
        let face = |p| Face { p, paint: false, weight: 1.0, shown: true };
        let faces = [face([q[0], q[1], q[2]]), face([q[0], q[2], q[3]])];
        let n = (faces[0].area() + faces[1].area()).normalize();
        let colour = (225.0 + turned(n) * 10.0).round() as u8;
        assert!(faces.iter().any(|f| !matches(&ramps, colour, f.normal(), 1.01)));
        let paint = |colour| {
            let mut f = faces;
            shaded(&ramps, colour, &mut f);
            f.map(|f| f.paint)
        };
        assert_eq!(paint(colour), [true; 2]);
        assert_eq!(paint(235), [false; 2]);
        assert_eq!(paint(144), [false; 2]);
    }
}
