//! What makes a theater's towns and countryside its own: the houses' looks (`Look`: stilt and
//! thatched ones, flat desert roofs with their parapets and water tanks, wings, porches,
//! chimneys), its places of worship (steeples, onion domes, twin towers, mosques, pagodas), and
//! the things between the houses: car parks with their cars, filling stations, supermarkets,
//! sports grounds, grain elevators, greenhouses, haystacks, oil wells.
//!
//! The looks change only how a building of the layout is drawn, inside its footprint; the
//! rest is placed after everything else (`extras`), where there is room, so nothing of the
//! layout moves for it.

use bevy::math::DVec2;
use bevy::prelude::*;

use super::geom::{Geom, rect, ring};
use super::ground::Ground;
use super::network::{
    Building, Kind, Network, Rng, RoadKind, Roof, Town, TownKind, dist_to_segment, hash, point_at,
    street_spacing,
};
use super::projection;
use super::style::Style;

/// How a theater's houses and churches look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// Central Europe, the Suwalki Gap: chimneys, wings and porches; steeples and twin towers.
    Western,
    /// North Cape, the Gulf of Finland: wooden houses with porches; slim white steeples (and
    /// onion domes in the east).
    Nordic,
    /// Ukraine: single storey houses with their annex; onion domes.
    Slavic,
    /// The deserts: flat roofs with parapets, stair heads and water tanks; mosques.
    Desert,
    /// Vietnam: thatched and stilt houses; pagodas and a few twin-towered churches.
    Tropical,
    /// Cuba: arcades along the street; churches with a bell gable.
    Caribbean,
    /// Korea: wide eaves; tiered temples.
    Asian,
}

const ASPHALT: u8 = 0xEB;
const FORECOURT: u8 = 0xE9;
const PAINT: u8 = 0xE1;
const GLASS: u8 = 0x90;
const DARK: u8 = 0xEE;
const THATCH: [u8; 3] = [0xC7, 0xC8, 0xC9];
const TURF: u8 = 0xA5;
const CLAY: u8 = 0xC9;
const SAND: u8 = 0xC4;
/// The cars' paints: whites, greys, blues, reds, a green, a yellow.
pub const CAR_PAINT: [u8; 10] = [0xE1, 0xE0, 0xE6, 0xEC, 0xF9, 0xFB, 0xD8, 0xDA, 0xA8, 0xC5];

/// A unit direction as a horizontal vector, and the one across it.
fn axes(d: Vec2) -> (Vec3, Vec3) {
    (Vec3::new(d.x, 0.0, d.y), Vec3::new(-d.y, 0.0, d.x))
}

/// A car (length `l`) standing at `c` pointing along `d`: its body and its glazed cabin.
/// Vans and lorries are the long ones (over 5 and 6.5 m).
pub fn car(g: &mut Geom, c: Vec3, d: Vec2, l: f32, paint: u8) {
    let (along, _) = axes(d);
    if l > 6.5 {
        // A lorry: the cab, the box behind it.
        g.block(paint, paint, &rect(c + along * (l * 0.5 - 1.0), d, 2.0, 2.3), 0.5, 2.6);
        let load = c - along * 1.1;
        g.block(0xE3, 0xE2, &rect(load, d, l - 2.4, 2.4), 0.7, 3.2);
        return;
    }
    g.block(paint, paint, &rect(c, d, l, 1.8), 0.3, 0.95);
    let (len, back, top) = if l > 5.0 { (l * 0.78, -0.4, 2.0) } else { (l * 0.5, -0.25, 1.45) };
    let cabin = c + along * back;
    g.walls(if l > 5.0 { paint } else { DARK }, &rect(cabin, d, len, 1.6), 0.95, top);
    g.cap(paint, &rect(cabin, d, len, 1.6), top);
}

/// A house's extras by its look (its body and roof are drawn already): none on ruins.
pub fn house(b: &Building, look: Look, c: Vec3, d: Vec2, g: &mut Geom) {
    let (along, across) = axes(d);
    let r = hash(b.seed, 0, 0, 41);
    let side = if r & 1 == 0 { 1.0 } else { -1.0 };
    let end = if r & 2 == 0 { 1.0 } else { -1.0 };
    let style = (r >> 4) % 8;
    let rise = b.w * 0.42;
    let chimney = |g: &mut Geom| {
        let at = c + along * (end * b.l * 0.28) + across * (side * b.w * 0.12);
        let top = b.h + if b.roof == Roof::Flat { 1.4 } else { rise + 0.7 };
        g.block(0xD8, DARK, &rect(at, d, 0.8, 0.8), b.h, top);
    };
    // A lower annex (a garage, a kitchen) on the gable end.
    let annex = |g: &mut Geom, len: f32| {
        let at = c + along * (end * (b.l + len) * 0.5) + across * (side * b.w * 0.14);
        g.block(b.wall, b.roof_colour, &rect(at, d, len, b.w * 0.6), 0.0, 2.5);
    };
    // A porch roof along part of a long side.
    let porch = |g: &mut Geom, share: f32| {
        let at = c + across * (side * (b.w * 0.5 + 0.9));
        let foot = rect(at, d, b.l * share, 1.8);
        g.cap(b.roof_colour, &foot, 2.5);
        for p in [foot[0], foot[1], foot[2], foot[3]] {
            g.line(0xE4, p, p + Vec3::Y * 2.5);
        }
    };
    match look {
        Look::Western | Look::Nordic | Look::Slavic => {
            if style != 7 {
                chimney(g);
            }
            match style {
                0 | 1 => annex(g, 3.2),
                2 | 3 => porch(g, if look == Look::Nordic { 0.6 } else { 0.35 }),
                // A dormer in the roof.
                4 if b.roof == Roof::Gable => {
                    let at = c + across * (side * b.w * 0.24);
                    g.block(
                        b.wall,
                        b.roof_colour,
                        &rect(at, d, 2.4, b.w * 0.3),
                        b.h,
                        b.h + rise * 0.8,
                    );
                }
                _ => {}
            }
        }
        Look::Desert => {
            if b.roof != Roof::Flat {
                return;
            }
            // The parapet round the roof, the stair head, a water tank or a smaller storey.
            let t = 0.35;
            for (s, l, o) in [(1.0, b.l, b.w), (-1.0, b.l, b.w)] {
                let at = c + across * (s * (o - t) * 0.5);
                g.block(b.wall, b.wall, &rect(at, d, l, t), b.h, b.h + 0.8);
                let at = c + along * (s * (l - t) * 0.5);
                g.block(b.wall, b.wall, &rect(at, d, t, o), b.h, b.h + 0.8);
            }
            let at = c + along * (end * b.l * 0.27) + across * (side * b.w * 0.22);
            match style {
                0..=2 => {
                    g.block(b.wall, b.roof_colour, &rect(at, d, 2.6, 2.6), b.h, b.h + 2.2);
                    let tank = c - along * (end * b.l * 0.2);
                    g.block(0xE1, 0xE2, &ring(tank, 0.8, 6, 0.0), b.h + 0.4, b.h + 1.9);
                }
                3 | 4 => {
                    let up = rect(c + along * (end * b.l * 0.2), d, b.l * 0.5, b.w * 0.8);
                    g.house_walls(b.wall, &up, b.h, b.h + 2.9);
                    g.cap(b.roof_colour, &up, b.h + 2.9);
                }
                // A small dome.
                5 => dome(g, b.wall, c, b.w * 0.3, b.h, b.w * 0.26),
                _ => {}
            }
        }
        Look::Tropical => match style {
            0..=2 => porch(g, 0.9),
            3 => annex(g, 2.6),
            _ => {}
        },
        Look::Caribbean => match style {
            0..=3 => porch(g, 1.0),
            4 => annex(g, 3.0),
            _ if b.roof == Roof::Flat => {
                let at = c + along * (end * b.l * 0.25);
                g.block(0xE2, 0xE4, &ring(at, 0.8, 6, 0.0), b.h, b.h + 1.5);
            }
            _ => {}
        },
        Look::Asian => match style {
            // The gate house of a walled yard.
            0 | 1 => annex(g, 3.0),
            2 => porch(g, 0.7),
            _ => {}
        },
    }
}

/// A house's roof in its look's own way: Vietnam's thatch, Korea's wide eaves (None: as the
/// building has it).
pub fn house_roof(b: &Building, look: Look, c: Vec3, d: Vec2, g: &mut Geom) -> bool {
    if b.roof == Roof::Flat || b.h > 4.0 {
        return false;
    }
    let r = hash(b.seed, 0, 0, 43);
    match look {
        Look::Tropical if r % 5 < 2 => {
            let c_ = THATCH[(r >> 8) as usize % THATCH.len()];
            g.hip(c_, &rect(c, d, b.l * 1.16, b.w * 1.24), b.h - 0.6, b.w * 0.62);
            true
        }
        Look::Asian if r % 5 < 3 => {
            let eaves = rect(c, d, b.l * 1.14, b.w * 1.22);
            g.hip(b.roof_colour, &eaves, b.h - 0.2, b.w * 0.36);
            true
        }
        _ => false,
    }
}

/// A dome of radius `r` whose foot is at height `y`, `h` high.
fn dome(g: &mut Geom, colour: u8, c: Vec3, r: f32, y: f32, h: f32) {
    // Its rings: (share of the radius, share of the height).
    shell(g, colour, c, y, &[(r, 0.0), (r * 0.86, h * 0.5), (r * 0.5, h * 0.86), (0.0, h)]);
}

/// An onion dome with its cross.
fn onion(g: &mut Geom, colour: u8, c: Vec3, r: f32, y: f32) {
    shell(
        g,
        colour,
        c,
        y,
        &[(r * 0.72, 0.0), (r * 1.12, r * 0.8), (r * 0.7, r * 1.6), (0.0, r * 2.7)],
    );
    let tip = c + Vec3::Y * (y + r * 2.7);
    g.line(0xC5, tip, tip + Vec3::Y * r * 0.8);
}

/// A shell of revolution, eight sided: (radius, height over `y`) from the foot to the apex.
fn shell(g: &mut Geom, colour: u8, c: Vec3, y: f32, rings: &[(f32, f32)]) {
    const N: usize = 8;
    for w in rings.windows(2) {
        let ((r0, h0), (r1, h1)) = (w[0], w[1]);
        let lo = ring(c + Vec3::Y * (y + h0), r0, N, 0.0);
        let hi = ring(c + Vec3::Y * (y + h1), r1.max(1e-3), N, 0.0);
        let mid = c + Vec3::Y * (y + (h0 + h1) * 0.5 - (r0 - r1) * 0.3);
        for i in 0..N {
            let j = (i + 1) % N;
            let out = (lo[i] + lo[j] + hi[i] + hi[j]) * 0.25 - mid;
            if r1 <= 0.0 {
                g.face(colour, &[lo[i], lo[j], c + Vec3::Y * (y + h1)], out);
            } else {
                g.face(colour, &[lo[i], lo[j], hi[j], hi[i]], out);
            }
        }
    }
}

/// How a place of worship is built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Worship {
    /// A nave with a steeple.
    Steeple,
    TwinTowers,
    Onion,
    Mosque,
    Pagoda,
    BellGable,
}

/// Which kind stands there: by the theater's look and the building's seed.
pub fn worship(b: &Building, look: Look) -> Worship {
    let r = hash(b.seed, 0, 0, 47) % 10;
    match look {
        Look::Western if r < 3 => Worship::TwinTowers,
        Look::Nordic if r < 3 => Worship::Onion,
        Look::Western | Look::Nordic => Worship::Steeple,
        Look::Slavic if r < 9 => Worship::Onion,
        Look::Slavic => Worship::Steeple,
        Look::Desert => Worship::Mosque,
        Look::Tropical if r < 7 => Worship::Pagoda,
        Look::Tropical => Worship::TwinTowers,
        Look::Asian if r < 6 => Worship::Pagoda,
        Look::Asian => Worship::Steeple,
        Look::Caribbean if r < 6 => Worship::BellGable,
        Look::Caribbean => Worship::TwinTowers,
    }
}

/// A place of worship other than the plain steeple's (drawn by the caller: false), within the
/// church's outline: the nave `l` x `w`, the tower's place at the end of `-dir`, no higher than
/// the steeple's spire.
pub fn church(b: &Building, look: Look, c: Vec3, d: Vec2, g: &mut Geom) -> bool {
    let (along, across) = axes(d);
    let front = c - along * (b.l * 0.5 + 1.5);
    match worship(b, look) {
        Worship::Steeple => return false,
        Worship::TwinTowers => {
            let nave = rect(c, d, b.l, b.w);
            g.house_walls(b.wall, &nave, 0.0, b.h);
            g.gable(b.wall, b.roof_colour, &nave, b.h, b.w * 0.6);
            for s in [-1.0, 1.0] {
                let t = front + across * (s * (b.w * 0.5 - 2.0));
                let foot = rect(t, d, 4.4, 4.4);
                g.walls(b.wall, &foot, 0.0, b.h * 2.0);
                g.spire(b.roof_colour, &foot, b.h * 2.0, t + Vec3::Y * (b.h * 2.0 + 6.5));
            }
        }
        Worship::Onion => {
            let r = hash(b.seed, 0, 0, 53);
            let wall = if r % 3 == 0 { b.wall } else { 0xE1 };
            let gold = [0xC5, 0xC5, 0xB6, 0xF8][(r >> 4) as usize % 4];
            // A square church, a big dome amid four small ones, the bell tower in front.
            let side = b.w * 1.15;
            let nave = rect(c, d, b.l * 0.72, side);
            g.house_walls(wall, &nave, 0.0, b.h);
            g.hip(b.roof_colour, &nave, b.h, 2.2);
            let drum = |g: &mut Geom, at: Vec3, r: f32, y0: f32, y1: f32| {
                g.walls(wall, &ring(at, r, 8, 0.0), y0, y1);
                onion(g, gold, at, r, y1);
            };
            drum(g, c, 2.6, b.h, b.h + 5.5);
            for (u, v) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let at = c + along * (u * b.l * 0.24) + across * (v * side * 0.33);
                drum(g, at, 1.2, b.h, b.h + 3.4);
            }
            let tower = rect(front, d, 4.6, 4.6);
            g.block(wall, b.roof_colour, &tower, 0.0, b.h * 1.5);
            drum(g, front, 1.7, b.h * 1.5, b.h * 1.5 + 2.2);
        }
        Worship::Mosque => {
            let r = hash(b.seed, 0, 0, 53);
            let tint = [0xE1, 0xC5, 0xB5, 0xE2][(r >> 4) as usize % 4];
            let hall = rect(c, d, b.l * 0.7, b.w * 1.2);
            g.block(b.wall, 0xE2, &hall, 0.0, b.h * 0.75);
            g.walls(b.wall, &ring(c, b.w * 0.36, 8, 0.0), b.h * 0.75, b.h * 0.95);
            dome(g, tint, c, b.w * 0.38, b.h * 0.95, b.w * 0.36);
            // The arcaded forecourt's wall, and the minarets with their galleries.
            let court = c - along * (b.l * 0.42);
            g.block(b.wall, b.wall, &rect(court, d, b.l * 0.16, b.w * 1.2), 0.0, 3.6);
            for s in [-1.0, 1.0].into_iter().take(if r % 3 == 0 { 2 } else { 1 }) {
                let t = front + across * (s * b.w * 0.45);
                let top = b.h * 2.5;
                g.walls(b.wall, &ring(t, 1.5, 8, 0.0), 0.0, top * 0.8);
                g.block(b.wall, b.wall, &ring(t, 2.1, 8, 0.0), top * 0.8, top * 0.84);
                g.walls(b.wall, &ring(t, 1.1, 8, 0.0), top * 0.84, top);
                g.spire(tint, &ring(t, 1.3, 8, 0.0), top, t + Vec3::Y * (top + 4.0));
            }
        }
        Worship::Pagoda => {
            let r = hash(b.seed, 0, 0, 53);
            // A hall under a wide roof; every other one with its tiered tower in front.
            let hall = rect(c, d, b.l * 0.7, b.w);
            g.walls(0xD8, &hall, 0.0, b.h * 0.5);
            let eaves = rect(c, d, b.l * 0.86, b.w * 1.3);
            g.hip(b.roof_colour, &eaves, b.h * 0.45, b.w * 0.34);
            if r.is_multiple_of(2) {
                let tiers = 3 + (r >> 4) as usize % 3;
                let step = (b.h * 2.2 / tiers as f32).min(4.2);
                for k in 0..tiers {
                    let s = 1.0 - k as f32 * 0.13;
                    let y = k as f32 * step;
                    g.walls(0xD8, &ring(front, 2.7 * s, 8, 0.0), y, y + step);
                    let foot = ring(front, 4.0 * s, 8, 0.0);
                    let apex = front + Vec3::Y * (y + step + 1.9);
                    g.spire(b.roof_colour, &foot, y + step - 0.5, apex);
                }
            }
        }
        Worship::BellGable => {
            let nave = rect(c, d, b.l, b.w);
            g.house_walls(b.wall, &nave, 0.0, b.h);
            g.gable(b.wall, b.roof_colour, &nave, b.h, b.w * 0.35);
            // The tall front wall with its gable, the bells in it.
            let at = c - along * (b.l * 0.5 + 0.5);
            let wall = rect(at, Vec2::new(-d.y, d.x), b.w * 1.1, 1.2);
            g.block(b.wall, b.wall, &wall, 0.0, b.h * 1.25);
            let top = rect(at, Vec2::new(-d.y, d.x), b.w * 0.45, 1.1);
            g.walls(b.wall, &top, b.h * 1.25, b.h * 1.6);
            g.gable(b.wall, b.roof_colour, &top, b.h * 1.6, 1.8);
        }
    }
    true
}

/// The kinds of this file as buildings: near (`low` false) and as the town tier draws them.
/// The flat ones are paint on the ground.
pub fn mesh(b: &Building, c: Vec3, d: Vec2, low: bool, g: &mut Geom) {
    let (along, across) = axes(d);
    let (l, w) = (b.l, b.w);
    let mut rng = Rng::new(b.seed);
    let at = |x: f32, z: f32| c + along * x + across * z;
    match b.kind {
        Kind::Parking => {
            g.ground(projection::ROAD, ASPHALT, &rect(c, d, l, w));
            if low {
                return;
            }
            // Two rows of bays, the lane between them.
            const BAY: f32 = 2.7;
            let n = (l / BAY).floor() as i32;
            for s in [-1.0, 1.0] {
                for i in 0..=n {
                    let x = (i as f32 - n as f32 * 0.5) * BAY;
                    let (a, e) = (at(x, s * w * 0.5), at(x, s * (w * 0.5 - 5.0)));
                    g.paint(projection::ROAD_LINE, PAINT, a, e);
                }
                for i in 0..n {
                    if !rng.chance(0.55) {
                        continue;
                    }
                    let x = (i as f32 + 0.5 - n as f32 * 0.5) * BAY;
                    let nose = if rng.chance(0.7) { s } else { -s };
                    let len = if rng.chance(0.1) { 5.4 } else { rng.range(3.9, 4.7) as f32 };
                    let facing = Vec2::new(across.x, across.z) * nose;
                    car(g, at(x, s * (w * 0.5 - 2.6)), facing, len, rng.pick(&CAR_PAINT));
                }
            }
        }
        Kind::Pitch => {
            // A football ground (a sand one in the deserts, `wall`), its lines and goals.
            g.ground(projection::ROAD, b.wall, &rect(c, d, l, w));
            if low {
                return;
            }
            let (x, z) = (l * 0.5 - 3.0, w * 0.5 - 3.0);
            let mut line = |a: Vec3, e: Vec3| g.paint(projection::ROAD_LINE, 0xE0, a, e);
            let corners = [at(-x, -z), at(x, -z), at(x, z), at(-x, z)];
            for i in 0..4 {
                line(corners[i], corners[(i + 1) % 4]);
            }
            line(at(0.0, -z), at(0.0, z));
            let circle = ring(c, w * 0.13, 12, 0.0);
            for i in 0..12 {
                line(circle[i], circle[(i + 1) % 12]);
            }
            for s in [-1.0f32, 1.0] {
                let box_x = s * (x - l * 0.15);
                line(at(s * x, -w * 0.28), at(box_x, -w * 0.28));
                line(at(box_x, -w * 0.28), at(box_x, w * 0.28));
                line(at(box_x, w * 0.28), at(s * x, w * 0.28));
            }
            for s in [-1.0f32, 1.0] {
                let (p, q) = (at(s * x, -3.6), at(s * x, 3.6));
                let up = Vec3::Y * 2.4;
                g.line(0xE0, p, p + up);
                g.line(0xE0, q, q + up);
                g.line(0xE0, p + up, q + up);
            }
            // A stand along one side.
            if b.seed.is_multiple_of(3) {
                let stand = rect(at(0.0, w * 0.5 + 3.5), d, l * 0.5, 5.0);
                g.block(0xE5, 0xE6, &stand, 0.0, 2.2);
            }
        }
        Kind::GasStation => {
            g.ground(projection::ROAD, FORECOURT, &rect(c, d, l, w));
            let roof = rect(at(-l * 0.12, 0.0), d, l * 0.5, w * 0.62);
            g.block(b.roof_colour, 0xE1, &roof, 4.6, 5.4);
            let shop = rect(at(l * 0.36, 0.0), d, l * 0.2, w * 0.7);
            g.block(b.wall, 0xE6, &shop, 0.0, 3.4);
            if low {
                return;
            }
            g.face(0xE3, &roof.map(|p| p + Vec3::Y * 4.6), -Vec3::Y);
            for x in [-0.27, 0.03] {
                let foot = at(l * x, 0.0);
                g.walls(0xE4, &rect(foot, d, 0.5, 0.5), 0.0, 4.6);
                g.block(b.roof_colour, 0xE1, &rect(foot + across * 2.2, d, 0.8, 0.6), 0.0, 1.7);
                g.block(b.roof_colour, 0xE1, &rect(foot - across * 2.2, d, 0.8, 0.6), 0.0, 1.7);
            }
            // The price sign, a car or two at the pumps.
            let sign = at(-l * 0.46, w * 0.42);
            g.walls(0xE6, &rect(sign, d, 0.3, 0.3), 0.0, 4.0);
            g.block(b.roof_colour, 0xE1, &rect(sign, d, 0.4, 2.0), 4.0, 7.0);
            for (x, z) in [(-0.27, 4.2), (0.03, -4.2)] {
                if rng.chance(0.6) {
                    let paint = rng.pick(&CAR_PAINT);
                    car(g, at(l * x, z), d, rng.range(3.9, 4.7) as f32, paint);
                }
            }
        }
        Kind::Shop => {
            // A supermarket: a flat box, its glazed front under a coloured band.
            let foot = rect(c, d, l, w);
            g.block(b.wall, b.roof_colour, &foot, 0.0, b.h);
            if low {
                return;
            }
            let front = rect(at(0.0, w * 0.5 + 0.1), d, l * 0.7, 0.3);
            g.walls(GLASS, &front, 0.0, 2.8);
            let band = rng.pick(&[0xD8, 0xFA, 0xC5, 0xA8]);
            g.block(band, band, &rect(at(0.0, w * 0.5 + 0.5), d, l * 0.76, 1.2), 2.8, 4.0);
            for x in [-0.3, 0.05, 0.32] {
                g.block(0xE4, 0xE5, &rect(at(l * x, -w * 0.15), d, 2.6, 2.0), b.h, b.h + 1.3);
            }
        }
        Kind::Elevator => {
            // A grain elevator: a row of silos, the head house over its end.
            let r = w * 0.5;
            let n = ((l - 7.0) / w).floor().max(1.0) as i32;
            for i in 0..n {
                let s = at(-l * 0.5 + r + i as f32 * w, 0.0);
                let silo = ring(s, r * 0.97, if low { 6 } else { 10 }, 0.0);
                g.walls(b.wall, &silo, 0.0, b.h);
                if b.roof == Roof::Flat {
                    g.cap(b.roof_colour, &silo, b.h);
                } else {
                    g.spire(b.roof_colour, &silo, b.h, s + Vec3::Y * (b.h + r * 0.6));
                }
            }
            let head = at(-l * 0.5 + n as f32 * w + 3.2, 0.0);
            g.block(b.wall, b.roof_colour, &rect(head, d, 6.0, w * 0.8), 0.0, b.h * 1.35);
            if !low {
                // The conveyor's gallery along the tops.
                let gallery = rect(at(-l * 0.5 + n as f32 * w * 0.5, 0.0), d, n as f32 * w, 2.4);
                let y = b.h + if b.roof == Roof::Flat { 0.0 } else { r * 0.6 };
                g.block(0xE5, 0xE6, &gallery, y, y + 2.4);
            }
        }
        Kind::Greenhouse => {
            // Rows of long tunnels, glass or white sheeting.
            let row = w / (w / 8.0).floor().max(1.0);
            let n = (w / row).round() as i32;
            for i in 0..n {
                let z = (i as f32 + 0.5) * row - w * 0.5;
                let foot = rect(at(0.0, z), d, l, row * 0.86);
                g.walls(b.wall, &foot, 0.0, 1.7);
                g.gable(b.wall, b.roof_colour, &foot, 1.7, if low { 1.2 } else { 1.6 });
            }
        }
        Kind::Haystack => {
            for i in 0..3 {
                let p = at((i as f32 - 1.0) * l * 0.34, rng.range(-0.2, 0.2) as f32 * w);
                let r = rng.range(1.7, 2.5) as f32;
                shell(
                    g,
                    0xC6,
                    p,
                    0.0,
                    &[(r, 0.0), (r * 1.05, b.h * 0.4), (r * 0.6, b.h * 0.8), (0.0, b.h)],
                );
            }
        }
        Kind::PumpJack => {
            g.ground(projection::ROAD, SAND, &rect(c, d, l + 6.0, w + 8.0));
            // The beam on its frame, the horse head over the well, the motor's house.
            let pivot = c + Vec3::Y * b.h * 0.75;
            let nod = rng.range(-0.25, 0.25) as f32;
            let (head, tail) = (
                pivot + along * (l * 0.45) + Vec3::Y * nod * l * 0.5,
                pivot - along * (l * 0.4) - Vec3::Y * nod * l * 0.45,
            );
            for s in [-0.9, 0.9] {
                g.line(DARK, at(-0.9, s), pivot);
                g.line(DARK, at(0.9, s), pivot);
            }
            let up = Vec3::Y * 0.35;
            g.face(b.wall, &[tail - up, head - up, head + up, tail + up], across);
            g.face(b.wall, &[tail - up, head - up, head + up, tail + up], -across);
            if low {
                return;
            }
            let (hx, hz) = (across * 0.4, Vec3::Y * 1.0);
            g.face(b.roof_colour, &[head - hx - hz, head + hx - hz, head + hx + hz], along);
            g.line(DARK, head - Vec3::Y, at(l * 0.45, 0.0));
            g.block(b.wall, 0xE7, &rect(at(-l * 0.42, 0.0), d, 2.2, 1.8), 0.0, 1.8);
        }
        _ => {}
    }
}

/// The height of the solid parts of one of this file's kinds (None: nothing to fly into).
pub fn top(b: &Building) -> Option<f64> {
    match b.kind {
        Kind::GasStation => Some(5.4),
        Kind::Shop => Some(b.h as f64 + 1.3),
        Kind::Elevator => Some(b.h as f64 * 1.35),
        Kind::Greenhouse => Some(3.3),
        Kind::Haystack | Kind::PumpJack => Some(b.h as f64),
        _ => None,
    }
}

/// Which of the countryside's things a theater has, and how many.
#[derive(Clone, Copy)]
pub struct Country {
    pub look: Look,
    /// Chance of a grain elevator by a village or town, its silos (concrete, or steel ones with
    /// pointed roofs).
    pub elevators: f64,
    pub concrete: bool,
    /// Chance of greenhouses, and of haystacks, by a farm.
    pub greenhouses: f64,
    pub hay: f64,
    /// Chance of an oil field per 14 km square.
    pub oil: f64,
    /// The sports grounds' surface.
    pub turf: u8,
}

impl Country {
    pub fn of(id: &str) -> Country {
        let base = Country {
            look: Look::Western,
            elevators: 0.35,
            concrete: false,
            greenhouses: 0.12,
            hay: 0.35,
            oil: 0.0,
            turf: TURF,
        };
        match id {
            "north_cape" => {
                Country { look: Look::Nordic, elevators: 0.0, greenhouses: 0.05, ..base }
            }
            "gulf_of_finland" => Country {
                look: Look::Nordic,
                elevators: 0.15,
                concrete: true,
                greenhouses: 0.08,
                ..base
            },
            "ukraine" => Country {
                look: Look::Slavic,
                elevators: 0.6,
                concrete: true,
                greenhouses: 0.08,
                hay: 0.45,
                ..base
            },
            "suwalki" => Country { elevators: 0.4, concrete: true, ..base },
            "vietnam" => Country {
                look: Look::Tropical,
                elevators: 0.0,
                greenhouses: 0.0,
                hay: 0.45,
                turf: CLAY,
                ..base
            },
            "cuba" => Country {
                look: Look::Caribbean,
                elevators: 0.12,
                greenhouses: 0.05,
                hay: 0.1,
                ..base
            },
            "korea" => Country {
                look: Look::Asian,
                elevators: 0.08,
                greenhouses: 0.6,
                hay: 0.2,
                turf: CLAY,
                ..base
            },
            "libya" | "persian_gulf" | "desert_storm" => Country {
                look: Look::Desert,
                elevators: 0.08,
                concrete: true,
                greenhouses: 0.05,
                hay: 0.0,
                oil: 0.16,
                turf: SAND,
            },
            "middle_east" => Country {
                look: Look::Desert,
                elevators: 0.1,
                concrete: true,
                greenhouses: 0.3,
                hay: 0.05,
                oil: 0.0,
                turf: SAND,
            },
            _ => base,
        }
    }
}

/// A plain thing of this file at `p` along `dir`.
fn thing(kind: Kind, p: DVec2, dir: DVec2, (l, w, h): (f64, f64, f64), seed: u64) -> Building {
    Building {
        p,
        dir,
        kind,
        l: l as f32,
        w: w as f32,
        h: h as f32,
        roof: Roof::Flat,
        wall: 0xE2,
        roof_colour: 0xE6,
        seed,
    }
}

/// Room for `b` there: free land, off the roads, the other buildings and the power lines.
fn room(net: &Network, ground: &Ground, b: &Building) -> bool {
    let r = (b.l as f64).hypot(b.w as f64) * 0.5;
    ground.is_free(b.p, r) && net.building_clear(b.p, r + 2.0) && net.lines_clear(b.p, r + 3.0) && {
        // The roads against the outline itself: many of these are long.
        let (u, v) = (b.dir * (b.l as f64 * 0.5), b.dir.perp() * (b.w as f64 * 0.5));
        let n = (b.l / 6.0).ceil().max(1.0) as i32;
        (0..=n).all(|i| {
            let x = u * (2.0 * i as f64 / n as f64 - 1.0);
            [-1.0, 0.0, 1.0].iter().all(|&s| net.road_clear(b.p + x + v * s, 1.5))
        })
    }
}

/// Puts the theater's things into the finished layout, where there is room.
pub fn extras(net: &mut Network, ground: &Ground, style: &Style) {
    let mut add = |net: &mut Network, b: Building| -> bool {
        let ok = room(net, ground, &b);
        if ok {
            net.add_building(b);
        }
        ok
    };
    for t in 0..net.towns.len() {
        in_town(net, t, style, &mut add);
        by_town(net, t, style, &mut add);
    }
    by_roads(net, style, &mut add);
    farmyards(net, style, &mut add);
    if style.country.oil > 0.0 {
        oil_fields(net, style, &mut add);
    }
}

type Add<'a> = dyn FnMut(&mut Network, Building) -> bool + 'a;

/// Car parks, supermarkets and sports grounds inside a town's blocks, off the streets.
fn in_town(net: &mut Network, t: usize, style: &Style, add: &mut Add) {
    let town = &net.towns[t];
    if town.kind == TownKind::Village {
        return;
    }
    let mut rng = Rng::new(hash(style.seed, t as i64, 0, 51));
    let spacing = street_spacing(town.kind) * style.street_scale;
    let n = (town.reach() / spacing) as i32 + 1;
    let (c, u, v) = (town.c, town.u, town.u.perp());
    // Share of the blocks with a place of worship.
    let worship = if town.kind == TownKind::City { 0.02 } else { 0.05 };
    let mut wanted = Vec::new();
    for i in -n..n {
        for j in -n..n {
            let q = c + u * ((i as f64 + 0.5) * spacing) + v * ((j as f64 + 0.5) * spacing);
            let density = town.density(q);
            // (Each block draws its numbers, there or not.)
            let (roll, turn, seed) = (rng.f(), rng.chance(0.5), rng.u64());
            let (du, dv) = (rng.range(-0.18, 0.18), rng.range(-0.18, 0.18));
            if density <= 0.05 || town.park(q) && roll > 0.4 {
                continue;
            }
            let dir = if turn { u } else { v };
            let p = q + u * du * spacing + v * dv * spacing;
            let park = town.park(q);
            let b = match roll {
                _ if park => thing(Kind::Pitch, q, dir, (56.0, 36.0, 0.1), seed),
                r if r < 0.38 * density.max(0.25) + 0.1 => {
                    thing(Kind::Parking, p, dir, (32.4, 16.5, 0.1), seed)
                }
                r if r < 0.3 && density < 0.5 => {
                    let mut b = thing(Kind::Shop, p, dir, (30.0, 18.0, 5.0), seed);
                    b.wall = [0xE1, 0xC2, 0xE3][(seed % 3) as usize];
                    b
                }
                // (The town's own stands in its middle, if the towers left it room.)
                r if (0.5..0.5 + worship).contains(&r) => style.church(&mut Rng::new(seed), p, dir),
                r if r > 0.94 => thing(Kind::Pitch, p, dir, (46.0, 30.0, 0.1), seed),
                _ => continue,
            };
            wanted.push(b);
        }
    }
    for mut b in wanted {
        if b.kind == Kind::Pitch {
            b.wall = style.country.turf;
        }
        // Where the block is too full for it, a small car park between the houses.
        if !add(net, b) && b.kind == Kind::Parking {
            (b.l, b.w) = (18.9, 14.5);
            add(net, b);
        }
    }
}

/// A place outside a town in a random direction, `gap` metres past its edge, and along it.
fn outside(town: &Town, rng: &mut Rng, gap: f64) -> (DVec2, DVec2) {
    let d = DVec2::from_angle(rng.range(0.0, std::f64::consts::TAU));
    (town.c + d * (town.edge(d) + gap), d.perp())
}

/// At a town's edge: its football ground, a supermarket with its car park, a grain elevator.
fn by_town(net: &mut Network, t: usize, style: &Style, add: &mut Add) {
    let mut rng = Rng::new(hash(style.seed, t as i64, 0, 52));
    let country = style.country;
    let kind = net.towns[t].kind;
    if rng.chance(if kind == TownKind::Village { 0.35 } else { 0.9 }) {
        for _ in 0..3 {
            let (p, dir) = outside(&net.towns[t], &mut rng, 50.0);
            let mut b = thing(Kind::Pitch, p, dir, (96.0, 60.0, 0.1), rng.u64());
            b.wall = country.turf;
            if add(net, b) {
                break;
            }
        }
    }
    for _ in 0..if kind == TownKind::City { 3 } else { 1 } {
        if kind == TownKind::Village {
            break;
        }
        let (p, dir) = outside(&net.towns[t], &mut rng, 45.0);
        let mut b = thing(Kind::Shop, p, dir, (54.0, 32.0, 6.5), rng.u64());
        b.wall = rng.pick(&[0xE1, 0xE3, 0xC2]);
        if add(net, b) {
            // (Its glazed front is on the `dir.perp()` side.)
            let lot = p + dir.perp() * 33.0;
            add(net, thing(Kind::Parking, lot, dir, (59.4, 24.0, 0.1), rng.u64()));
        }
    }
    if rng.chance(country.elevators) {
        for _ in 0..3 {
            let (p, dir) = outside(&net.towns[t], &mut rng, 90.0);
            let (d, h, n) = if country.concrete {
                (9.0, rng.range(20.0, 28.0), rng.range(3.0, 6.99).floor())
            } else {
                (8.0, rng.range(11.0, 16.0), rng.range(2.0, 4.99).floor())
            };
            let mut b = thing(Kind::Elevator, p, dir, (n * d + 7.0, d, h), rng.u64());
            b.wall = if country.concrete { 0xE4 } else { rng.pick(&[0xE2, 0xF2, 0xE1]) };
            if !country.concrete {
                b.roof = Roof::Hip;
            }
            if add(net, b) {
                break;
            }
        }
    }
}

/// Filling stations by the roads into the towns.
fn by_roads(net: &mut Network, style: &Style, add: &mut Add) {
    let mut wanted = Vec::new();
    for (ri, road) in net.roads.iter().enumerate() {
        if road.kind == RoadKind::Street {
            continue;
        }
        let mut rng = Rng::new(hash(style.seed, ri as i64, 0, 53));
        let total = *road.arc.last().unwrap();
        // One near either end of a road, on the highways one every 20 to 40 km.
        let mut at = Vec::new();
        if road.kind == RoadKind::Highway {
            let mut s = rng.range(2_000.0, 20_000.0);
            while s < total {
                at.push(s);
                s += rng.range(20_000.0, 40_000.0);
            }
        } else if total > 800.0 {
            at.extend([rng.range(60.0, 260.0), total - rng.range(60.0, 260.0)]);
            at.retain(|_| rng.chance(0.3));
        }
        for s in at {
            let (p, dir) = point_at(road, s);
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let off = road.width * 0.5 + 12.5;
            let seed = rng.u64();
            let q = p + dir.perp() * side * off;
            let mut b = thing(Kind::GasStation, q, dir, (32.0, 18.0, 5.4), seed);
            b.roof_colour = rng.pick(&[0xD8, 0xFA, 0xC5, 0xA7, 0xB7]);
            wanted.push(b);
        }
    }
    for b in wanted {
        add(net, b);
    }
}

/// Greenhouses and haystacks by the farms.
fn farmyards(net: &mut Network, style: &Style, add: &mut Add) {
    let country = style.country;
    if country.greenhouses <= 0.0 && country.hay <= 0.0 {
        return;
    }
    let barns: Vec<(DVec2, DVec2, u64)> = net
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::Barn)
        .map(|b| (b.p, b.dir, b.seed))
        .collect();
    for (p, dir, seed) in barns {
        let mut rng = Rng::new(seed ^ 0x5E51);
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let (l, rows) = (rng.range(28.0, 48.0), rng.range(2.0, 5.99).floor());
        let (green, hay) = (rng.chance(country.greenhouses), rng.chance(country.hay));
        if green {
            let at = p + dir.perp() * 38.0 + dir * side * 30.0;
            let mut b = thing(Kind::Greenhouse, at, dir, (l, rows * 8.0, 3.3), rng.u64());
            (b.wall, b.roof_colour) = (0xE1, if rng.chance(0.4) { GLASS } else { 0xE0 });
            add(net, b);
        }
        if hay {
            let at = p + dir.perp() * 20.0 - dir * side * 24.0;
            add(net, thing(Kind::Haystack, at, dir, (15.0, 6.0, 3.4), rng.u64()));
        }
    }
}

/// Oil fields in the open desert: pump jacks in loose rows, the tanks they fill.
fn oil_fields(net: &mut Network, style: &Style, add: &mut Add) {
    const CELL: f64 = 14_000.0;
    let cells = (crate::world::theater_m() / CELL) as i64;
    for gy in 0..cells {
        for gx in 0..cells {
            let mut rng = Rng::new(hash(style.seed, gx, gy, 54));
            if !rng.chance(style.country.oil) {
                continue;
            }
            let c = DVec2::new(gx as f64 + rng.range(0.2, 0.8), gy as f64 + rng.range(0.2, 0.8));
            let c = c * CELL;
            if net.town_at(c, 1.5).is_some() {
                continue;
            }
            let dir = DVec2::from_angle(rng.range(0.0, std::f64::consts::PI));
            let (nx, ny) = (rng.range(2.0, 4.99) as i32, rng.range(2.0, 3.99) as i32);
            for i in 0..nx {
                for j in 0..ny {
                    let p = c
                        + dir * ((i as f64 + rng.range(-0.2, 0.2)) * 130.0)
                        + dir.perp() * ((j as f64 + rng.range(-0.2, 0.2)) * 130.0);
                    let mut b = thing(Kind::PumpJack, p, dir, (9.0, 2.4, 6.0), rng.u64());
                    b.wall = rng.pick(&[0xD8, 0xC6, 0xFA]);
                    b.roof_colour = b.wall;
                    add(net, b);
                }
            }
            for i in 0..rng.range(2.0, 4.99) as i32 {
                let p = c - dir * 90.0 + dir.perp() * (i as f64 * 26.0);
                add(net, thing(Kind::Tank, p, dir, (18.0, 18.0, 9.0), rng.u64()));
            }
        }
    }
}

impl Network {
    /// Whether a circle stays clear of the pylons and out from under the wires.
    fn lines_clear(&self, p: DVec2, r: f64) -> bool {
        // (The longest span between two pylons: `pylon_route`.)
        let d = DVec2::splat(r + 720.0);
        !self.pylon_index.around(p - d, p + d).any(|i| {
            let (line, k) = self.pylons[i as usize];
            let pylons = &self.lines[line as usize].pylons;
            let a = pylons[k as usize];
            let b = pylons.get(k as usize + 1).copied().unwrap_or(a);
            dist_to_segment(p, a, b) < r
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::TownSite;

    /// A country with a city, two towns and some villages on open ground.
    fn net(id: &str) -> Network {
        let index = stealth_formats::ALL_THEATERS.iter().position(|t| *t == id).unwrap_or(0);
        let mut style = Style::for_theater(id, index).expect("a style");
        style.towns = 0.0;
        let site = |x, y, r, kind| TownSite { x, y, r, kind, ruined: 0.0 };
        let sites = [
            site(51_000.0, 51_000.0, 1300.0, 2),
            site(58_000.0, 53_000.0, 600.0, 1),
            site(47_000.0, 58_000.0, 550.0, 1),
            site(55_000.0, 45_000.0, 250.0, 0),
            site(44_000.0, 48_000.0, 220.0, 0),
            site(62_000.0, 47_000.0, 260.0, 0),
        ];
        Network::build(&Ground::default(), &style, &sites, &Default::default())
    }

    const THEATERS: [&str; 12] = [
        "libya",
        "persian_gulf",
        "north_cape",
        "vietnam",
        "middle_east",
        "desert_storm",
        "cuba",
        "korea",
        "central_europe",
        "ukraine",
        "gulf_of_finland",
        "suwalki",
    ];

    /// Every theater's towns have car parks, shops, sports grounds and filling stations; the
    /// countryside its own things.
    #[test]
    fn every_theater_has_its_things() {
        for id in THEATERS {
            let n = net(id);
            let count = |k: Kind| n.buildings.iter().filter(|b| b.kind == k).count();
            for k in [Kind::Parking, Kind::Shop, Kind::Pitch] {
                assert!(count(k) > 0, "{id}: no {k:?}");
            }
            let desert = Country::of(id).look == Look::Desert;
            assert_eq!(count(Kind::PumpJack) > 0, desert && id != "middle_east", "{id}");
            if id == "ukraine" {
                assert!(count(Kind::Elevator) > 0);
            }
            if id == "korea" {
                assert!(count(Kind::Greenhouse) > 0);
            }
        }
    }

    /// The things stand clear of the roads, of each other and of the houses.
    #[test]
    fn the_things_stand_clear() {
        for id in ["central_europe", "korea", "libya"] {
            let n = net(id);
            for (i, b) in n.buildings.iter().enumerate() {
                if top(b).is_none() && !matches!(b.kind, Kind::Parking | Kind::Pitch) {
                    continue;
                }
                assert!(n.road_clear(b.p, 1.0), "{id}: {b:?} on a road");
                for (j, o) in n.buildings.iter().enumerate() {
                    let apart = o.p.distance(b.p) > (o.w.min(o.l) + b.w.min(b.l)) as f64 * 0.5;
                    assert!(i == j || apart, "{id}: {b:?} in {o:?}");
                }
            }
        }
    }

    /// Each place of worship and each thing draws something, no higher than what an aircraft
    /// hits there (`obstacles`).
    #[test]
    fn everything_draws_within_its_outline() {
        let looks = [
            Look::Western,
            Look::Nordic,
            Look::Slavic,
            Look::Desert,
            Look::Tropical,
            Look::Caribbean,
            Look::Asian,
        ];
        let highest = |g: &Geom| g.solid.values().flatten().map(|p| p.y).fold(0.0, f32::max);
        for look in looks {
            for seed in 0..40 {
                let mut b = thing(Kind::Church, DVec2::ZERO, DVec2::X, (28.0, 13.0, 10.0), seed);
                b.roof = Roof::Gable;
                let mut g = Geom::default();
                if church(&b, look, Vec3::ZERO, Vec2::X, &mut g) {
                    let h = highest(&g);
                    assert!(h > 8.0 && h <= 35.0, "{look:?} {seed}: {h}");
                }
                b.kind = Kind::House;
                (b.l, b.w, b.h) = (11.0, 8.0, 3.2);
                house(&b, look, Vec3::ZERO, Vec2::X, &mut g);
                assert!(g.solid.values().flatten().all(|p| p.is_finite()));
            }
        }
        for (kind, size) in [
            (Kind::GasStation, (32.0, 18.0, 5.4)),
            (Kind::Shop, (30.0, 18.0, 5.0)),
            (Kind::Elevator, (43.0, 9.0, 24.0)),
            (Kind::Greenhouse, (40.0, 24.0, 3.3)),
            (Kind::Haystack, (15.0, 6.0, 3.4)),
            (Kind::PumpJack, (9.0, 2.4, 6.0)),
        ] {
            for low in [false, true] {
                let b = thing(kind, DVec2::ZERO, DVec2::X, size, 5);
                let mut g = Geom::default();
                mesh(&b, Vec3::ZERO, Vec2::X, low, &mut g);
                let h = highest(&g) as f64;
                assert!(h > 1.0 && h <= top(&b).unwrap() + 3.0, "{kind:?}: {h}");
            }
        }
    }
}
