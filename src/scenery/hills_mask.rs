//! The hills' mask (`stealth_sim::hills`, written with `--write-hills`): where the rolling
//! hills may rise. Flat at water (seas, lakes, river lines), concrete, the theater's raised
//! objects, towns and airfields (their approaches too), rising over `RAMP` cells from there,
//! scaled by the regional variety and the theater's own amount of hills. The highlands
//! (`hills::highland`) rise higher and steeper, well away from the cities and airfields.

use bevy::math::DVec2;
use stealth_sim::hills::{self, CELL_M};

use super::airfield::Airfield;
use super::ground::Ground;
use super::network::{Network, TownKind};

/// Mask cells per side of the theater being built, and its side in metres.
fn dim() -> usize {
    crate::world::span().cells(hills::DIM)
}

fn side() -> f64 {
    crate::world::theater_m()
}

/// Cells from flat ground to the full height.
const RAMP: f32 = 4.0;
/// The share of the hills left in towns and villages (their houses stand on gentle slopes),
/// and the cells from there to the full height.
const TOWN_HILLS: f32 = 0.25;
const VILLAGE_HILLS: f32 = 0.5;
const TOWN_RAMP: f32 = 2.0;
/// The highlands: cells from the cities and airfields where they may begin and where they
/// reach their full height, and from other flat ground (water, the theater's sites).
const HIGHLAND_FROM: f32 = 8.0;
const HIGHLAND_FULL: f32 = 20.0;
const HIGHLAND_RAMP: f32 = 10.0;
/// Samples per cell side for water and concrete.
const SAMPLES: usize = 4;
/// Flat ground round a town beyond its edge (metres), and round an airfield.
const TOWN_MARGIN: f64 = 300.0;
const FIELD_MARGIN: f64 = 700.0;
/// The approaches beyond the runway ends kept flat (metres along the runway).
const APPROACH: f64 = 3000.0;

/// How hilly each theater is (0..1, by theater id; the highlands too); flat if not listed. The
/// deserts are flatter, the Levant between them and the green theaters.
const THEATERS: [(&str, f32); 12] = [
    ("central_europe", 1.0),
    ("north_cape", 1.0),
    ("vietnam", 1.0),
    ("korea", 1.0),
    ("cuba", 1.0),
    ("ukraine", 1.0),
    ("gulf_of_finland", 0.6),
    ("suwalki", 0.8),
    ("middle_east", 0.6),
    ("libya", 0.35),
    ("persian_gulf", 0.35),
    ("desert_storm", 0.35),
];

pub fn amount(theater: &str) -> f32 {
    THEATERS.iter().find(|(t, _)| *t == theater).map_or(0.0, |&(_, a)| a)
}

/// The centre of a mask cell (metres east, north).
fn centre(col: usize, row: usize) -> DVec2 {
    DVec2::new((col as f64 + 0.5) * CELL_M, side() - (row as f64 + 0.5) * CELL_M)
}

/// The cell of a point, if inside the theater.
fn cell(p: DVec2) -> Option<usize> {
    let (c, r) = ((p.x / CELL_M).floor(), ((side() - p.y) / CELL_M).floor());
    let n = dim() as f64;
    ((0.0..n).contains(&c) && (0.0..n).contains(&r)).then(|| r as usize * dim() + c as usize)
}

pub fn build(ground: &Ground, net: &Network, fields: &[Airfield], amount: f32) -> Vec<u8> {
    let dim = dim();
    let mut flat = vec![false; dim * dim];
    // Water and concrete under the cell, and the raised objects' clearances.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let rows = dim.div_ceil(threads);
    let span = crate::world::span();
    std::thread::scope(|s| {
        for (k, chunk) in flat.chunks_mut(rows * dim).enumerate() {
            s.spawn(move || {
                for (i, f) in chunk.iter_mut().enumerate() {
                    let (col, row) = (i % dim, k * rows + i / dim);
                    let centre =
                        |col: usize, row: usize| crate::world::with_span(span, || centre(col, row));
                    let base = centre(col, row) - DVec2::splat(CELL_M * 0.5);
                    let step = CELL_M / SAMPLES as f64;
                    *f = (0..=SAMPLES).any(|a| {
                        (0..=SAMPLES).any(|b| {
                            ground.needs_flat(base + DVec2::new(a as f64, b as f64) * step)
                        })
                    });
                }
            });
        }
    });
    let (mut town, mut village) = (vec![false; dim * dim], vec![false; dim * dim]);
    // The cities and airfields, which the highlands keep well away from.
    let mut major = vec![false; dim * dim];
    let mut mark = |p: DVec2| {
        if let Some(i) = cell(p) {
            flat[i] = true;
        }
    };
    for &(a, b) in &ground.water_lines {
        let n = (a.distance(b) / (CELL_M * 0.25)).ceil().max(1.0) as usize;
        for i in 0..=n {
            mark(a.lerp(b, i as f64 / n as f64));
        }
    }
    // Areas: every cell whose centre is inside.
    let area = |flat: &mut [bool], min: DVec2, max: DVec2, inside: &dyn Fn(DVec2) -> bool| {
        let (Some(a), Some(b)) = (cell(DVec2::new(min.x, max.y)), cell(DVec2::new(max.x, min.y)))
        else {
            return;
        };
        for row in a / dim..=b / dim {
            for col in a % dim..=b % dim {
                if inside(centre(col, row)) {
                    flat[row * dim + col] = true;
                }
            }
        }
    };
    let clamp = |p: DVec2| p.clamp(DVec2::ZERO, DVec2::splat(side() - 1.0));
    for t in &net.towns {
        let r = DVec2::splat(t.r * 2.0 + TOWN_MARGIN + CELL_M);
        let (lo, hi) = (clamp(t.c - r), clamp(t.c + r));
        match t.kind {
            TownKind::Village => area(&mut village, lo, hi, &|p| t.near(p, 1.0, 0.0)),
            TownKind::Town => area(&mut town, lo, hi, &|p| t.near(p, 1.0, 0.0)),
            TownKind::City => {
                area(&mut flat, lo, hi, &|p| t.near(p, 1.0, TOWN_MARGIN));
                area(&mut major, lo, hi, &|p| t.near(p, 1.0, TOWN_MARGIN));
            }
        }
    }
    // The theater's small objects stand on gentle slopes, as the villages' houses.
    for b in ground.small_raised() {
        let (lo, hi) = (b.min.as_dvec2(), b.max.as_dvec2());
        area(&mut village, clamp(lo), clamp(hi), &|_| true);
        if let Some(i) = cell(b.center().as_dvec2()) {
            village[i] = true;
        }
    }
    for f in fields {
        let w = &f.runway;
        let (along, across) = (w.half_len + APPROACH, w.half_width + FIELD_MARGIN);
        let r = DVec2::splat(along + across);
        let runway = |p: DVec2| {
            let d = p - w.c;
            d.dot(w.axis).abs() < along && d.dot(w.axis.perp()).abs() < across
        };
        area(&mut flat, clamp(w.c - r), clamp(w.c + r), &runway);
        area(&mut major, clamp(w.c - r), clamp(w.c + r), &runway);
        let pts = f.pads.iter().flatten().copied().chain(f.buildings.iter().map(|b| b.p));
        let (mut lo, mut hi) = (w.c, w.c);
        for p in pts {
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        let m = DVec2::splat(FIELD_MARGIN);
        area(&mut flat, clamp(lo - m), clamp(hi + m), &|_| true);
        area(&mut major, clamp(lo - m), clamp(hi + m), &|_| true);
    }
    let (dist, town, village) = (distance(&flat), distance(&town), distance(&village));
    let major = distance(&major);
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    (0..dim * dim)
        .map(|i| {
            // The towns' and villages' gentle slopes, whatever the hills round them (rising on
            // from there at the same pace into the highlands).
            let homes = (TOWN_HILLS + (1.0 - TOWN_HILLS) * town[i] / TOWN_RAMP)
                .min(VILLAGE_HILLS + (1.0 - VILLAGE_HILLS) * village[i] / TOWN_RAMP);
            let c = centre(i % dim, i / dim);
            let ramp = ((dist[i] - 1.0) / RAMP).clamp(0.0, 1.0);
            let rolling = ramp * hills::region(c.x, c.y) * hills::ROLLING;
            let away = smooth((major[i] - HIGHLAND_FROM) / (HIGHLAND_FULL - HIGHLAND_FROM));
            let high = hills::highland(c.x, c.y) * away * smooth(dist[i] / HIGHLAND_RAMP);
            let v = (rolling + high * (1.0 - hills::ROLLING))
                .min(homes * hills::ROLLING)
                .clamp(0.0, 1.0)
                * amount;
            (v * 255.0).round() as u8
        })
        .collect()
}

/// Cells to the nearest flat cell (chamfer distance; 0 on them).
fn distance(flat: &[bool]) -> Vec<f32> {
    let mut d: Vec<f32> = flat.iter().map(|&f| if f { 0.0 } else { 1e6 }).collect();
    let n = dim() as isize;
    let diag = std::f32::consts::SQRT_2;
    let at = |c: isize, r: isize| (0..n).contains(&c) && (0..n).contains(&r);
    for pass in 0..2 {
        let (rows, cols): (Vec<isize>, Vec<isize>) = if pass == 0 {
            ((0..n).collect(), (0..n).collect())
        } else {
            ((0..n).rev().collect(), (0..n).rev().collect())
        };
        let s: isize = if pass == 0 { -1 } else { 1 };
        for &r in &rows {
            for &c in &cols {
                let i = (r * n + c) as usize;
                let mut v = d[i];
                for (dc, dr, w) in [(s, 0, 1.0), (0, s, 1.0), (s, s, diag), (-s, s, diag)] {
                    let (cc, rr) = (c + dc, r + dr);
                    if at(cc, rr) {
                        v = v.min(d[(rr * n + cc) as usize] + w);
                    }
                }
                d[i] = v;
            }
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_from_flat() {
        let mut flat = vec![false; dim() * dim()];
        flat[500 * dim() + 500] = true;
        let d = distance(&flat);
        assert_eq!(d[500 * dim() + 500], 0.0);
        assert_eq!(d[500 * dim() + 503], 3.0);
        assert_eq!(d[497 * dim() + 500], 3.0);
        assert!((d[502 * dim() + 502] - 2.0 * std::f32::consts::SQRT_2).abs() < 1e-4);
    }
}
