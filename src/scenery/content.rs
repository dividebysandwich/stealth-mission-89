//! Geometry of one scenery block: the towns' and cities' paved ground, roads with lamp posts,
//! buildings, pylons and wires (main tier near the viewpoint, the simpler town tier beyond), and
//! trees (detail tier near the viewpoint, far tier beyond, the thinned distant tier of crossed
//! silhouettes furthest).
//! City lights stream independently, including the red beacons on tall buildings and masts.
//! Everything is generated from the network and per-position hashes, so a block looks the same
//! whenever it is streamed in, and the tree tiers place the same trees (the distant tier a
//! share of them).

use std::f32::consts::TAU;

use bevy::math::DVec2;
use bevy::prelude::*;

use super::Scenery;
use super::fields::{self, Farmland};
use super::geom::{self, Geom, rect, ring};
use super::network::{
    Building, Kind, Network, PowerLine, Rng, RoadKind, Roof, TownKind, hash, noise, street_spacing,
};
use super::projection;
use super::style::{Style, Tree};
use super::variety::{self, Look};
use crate::dots::{GlowKind, GlowTint, glow_word};

/// Block size (metres).
pub const BLOCK: f64 = 1000.0;
/// Block size of the farmland tier (metres).
pub const FIELD_BLOCK: f64 = 4000.0;
/// Block size of the coarse tiers (town, distant trees): 2x2 blocks in one mesh, a quarter of
/// the draws.
pub const COARSE_BLOCK: f64 = 2000.0;
const BELT: u8 = 0xAC;
/// The built-up ground of towns and cities: concrete in a few shades, between the fields and
/// the roads.
const PAVED: [u8; 4] = [0xE9, 0xEA, 0xE9, 0xE8];
/// Paved where a town's core (1 at the centre, 0 at the edge) is above this, give or take
/// `PAVED_RAGGED` (the edge of the paving wanders), so the outskirts' houses keep gardens.
const PAVED_EDGE: f64 = 0.22;
const PAVED_RAGGED: f64 = 0.3;
const ROAD: u8 = 0xEC;
pub(super) const LAMP: u8 = 0x94;
const WINDOW: u8 = 0x95;
const BEACON: u8 = 0x92;
const STEEL: u8 = 0xE7;
const WIRE: u8 = 0xEE;
const WOOD: u8 = 0xCE;
const LAMP_SPACING: f64 = 50.0;
/// Tree grid spacing (metres).
const TREE_GRID: f64 = 24.0;
/// Share of the trees the distant tier draws, each that much wider, so the woods keep their
/// cover.
const DISTANT_TREES: f64 = 0.35;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tier {
    /// Roads, lamp posts, buildings, power lines.
    Main,
    /// Main beyond its radius, in `COARSE_BLOCK` blocks: plain boxes and spires for the
    /// buildings, no lamp posts, poles or wires.
    Town,
    /// Street lamps, windows and building beacons, without any opaque geometry.
    Lights,
    /// Trees.
    Detail,
    /// Distant trees: one small 3-sided cone or double cone per tree (3-6 triangles instead
    /// of 10-30), no bushes or trunks.
    Far,
    /// Far trees beyond the far tier, in `COARSE_BLOCK` blocks: `DISTANT_TREES` of them,
    /// wider, each two crossed vertical silhouettes (`cross_tree`).
    Distant,
    /// Farmland: fields and the shelterbelt strips, in `FIELD_BLOCK` blocks.
    Fields,
}

impl Tier {
    pub fn block_size(self) -> f64 {
        match self {
            Tier::Fields => FIELD_BLOCK,
            Tier::Town | Tier::Distant | Tier::Lights => COARSE_BLOCK,
            _ => BLOCK,
        }
    }
}

/// How a tree is drawn.
#[derive(Clone, Copy, PartialEq)]
enum TreeLod {
    Near,
    Far,
    /// Far, `DISTANT_TREES` of them, wider, as crossed silhouettes.
    Distant,
}

/// Block-local frame: ground metres -> Bevy (x east, y up, z south) around the block centre.
pub(super) struct Frame {
    o: DVec2,
    min: DVec2,
    size: f64,
}

impl Frame {
    fn new(bx: i32, by: i32, size: f64) -> Self {
        let min = DVec2::new(bx as f64, by as f64) * size;
        Self { o: min + DVec2::splat(size * 0.5), min, size }
    }

    /// A frame around any origin (whole-airfield meshes).
    pub(super) fn around(o: DVec2) -> Self {
        Self { o, min: o - DVec2::splat(BLOCK * 0.5), size: BLOCK }
    }

    fn max(&self) -> DVec2 {
        self.min + DVec2::splat(self.size)
    }

    pub(super) fn at(&self, p: DVec2, y: f32) -> Vec3 {
        Vec3::new((p.x - self.o.x) as f32, y, -(p.y - self.o.y) as f32)
    }

    fn contains(&self, p: DVec2) -> bool {
        p.x >= self.min.x
            && p.y >= self.min.y
            && p.x < self.min.x + self.size
            && p.y < self.min.y + self.size
    }
}

/// Ground direction -> Bevy xz direction.
fn dir2(d: DVec2) -> Vec2 {
    Vec2::new(d.x as f32, -d.y as f32)
}

/// Bevy horizontal unit vector of a ground direction.
pub(super) fn dir3(d: DVec2) -> Vec3 {
    Vec3::new(d.x as f32, 0.0, -d.y as f32)
}

/// Block (`bx`, `by`) of `tier`; `houses`: the share of the small buildings the town tier
/// draws, `trees`: the share of its trees the distant tier draws (the automatic scenery detail
/// thins both).
pub fn build(sc: &Scenery, bx: i32, by: i32, tier: Tier, houses: f64, trees_share: f64) -> Geom {
    let crossed = DISTANT_TREES * trees_share.clamp(0.05, 1.0);
    let f = Frame::new(bx, by, tier.block_size());
    let mut g = Geom::default();
    let look = sc.style.as_ref().map(|s| s.country.look);
    match tier {
        Tier::Main | Tier::Town => {
            let low = tier == Tier::Town;
            paving(sc, &f, &mut g);
            roads(&sc.net, &f, &mut g, tier);
            for i in sc.net.building_index.around(f.min, f.max()) {
                let b = &sc.net.buildings[i as usize];
                // Not in a clearing (round the friendly air defence and its new sites).
                if !f.contains(b.p) || sc.cleared(b.p) {
                    continue;
                }
                if low {
                    if small(b) && (hash(b.seed, 0, 0, 7) % 1000) as f64 >= houses * 1000.0 {
                        continue;
                    }
                    low_building(b, look, &f, &mut g);
                } else {
                    building_mesh(b, look, &f, &mut g);
                }
            }
            power(&sc.net, &f, &mut g, low);
            black_out(sc, &f, &mut g);
        }
        Tier::Lights => {
            city_lights(sc, &f, &mut g);
            black_out(sc, &f, &mut g);
            // Most distant blocks are empty: don't sample their terrain or build geometry.
            if g.lamps.is_empty() {
                return g;
            }
        }
        Tier::Detail => trees(sc, &f, &mut g, TreeLod::Near, crossed),
        Tier::Far => trees(sc, &f, &mut g, TreeLod::Far, crossed),
        Tier::Distant => trees(sc, &f, &mut g, TreeLod::Distant, crossed),
        Tier::Fields => {
            let min = DVec2::new(bx as f64, by as f64) * FIELD_BLOCK;
            farmland(sc, &Frame::around(min + FIELD_BLOCK * 0.5), min, min + FIELD_BLOCK, &mut g);
            // On the hills the fields are drawn with their ground (`skin`).
            return g;
        }
    }
    drape(&sc.hills, &f, &mut g);
    g
}

/// Block (`bx`, `by`) of the lights tier as glowing lamps (`Effects::city_lights`): denser and
/// brighter towards the towns' centres, `share` of the optional ones (the automatic scenery
/// detail and the low-power builds thin them), the towers' LED accents only with `accents`
/// (today's cities).
pub fn build_lights(sc: &Scenery, bx: i32, by: i32, share: f64, accents: bool) -> Geom {
    let f = Frame::new(bx, by, Tier::Lights.block_size());
    let mut g = Geom::default();
    city_glow(sc, &f, &mut g, share.clamp(0.0, 1.0), accents);
    black_out(sc, &f, &mut g);
    if !g.glow.is_empty() {
        drape(&sc.hills, &f, &mut g);
    }
    g
}

/// Where the lights are out (`Scenery::blackouts`): no lamps, and the windows unlit.
fn black_out(sc: &Scenery, f: &Frame, g: &mut Geom) {
    if !sc.blackout_near(f.min, f.max()) {
        return;
    }
    let world = |p: Vec3| DVec2::new(f.o.x + p.x as f64, f.o.y - p.z as f64);
    g.lamps.retain(|&(_, p)| !sc.blacked_out(world(p)));
    g.glow.retain(|&(_, p)| !sc.blacked_out(world(p)));
    // The dark windows' walls under the plain wall's key.
    let lit: Vec<u32> =
        g.solid.keys().copied().filter(|&k| k as u16 & geom::WINDOWS != 0).collect();
    for key in lit {
        let tris = g.solid.remove(&key).unwrap_or_default();
        let (dark, on): (Vec<[Vec3; 3]>, Vec<[Vec3; 3]>) = tris
            .chunks_exact(3)
            .map(|t| [t[0], t[1], t[2]])
            .partition(|t| sc.blacked_out(world((t[0] + t[1] + t[2]) / 3.0)));
        if !on.is_empty() {
            g.solid.entry(key).or_default().extend(on.into_iter().flatten());
        }
        if !dark.is_empty() {
            let plain = (key as u16 & !(geom::WINDOWS | geom::FEW_WINDOWS)) as u32;
            g.solid.entry(plain).or_default().extend(dark.into_iter().flatten());
        }
    }
}

/// The same lamps at every range, without constructing their buildings or road surfaces.
fn city_lights(sc: &Scenery, f: &Frame, g: &mut Geom) {
    // Road segments and overlapping lamp posts are owned by 1 km blocks in the main tier.
    // Keep that ownership and deduplication here, using the light block's common origin.
    for y in 0..2 {
        for x in 0..2 {
            let roads_frame =
                Frame { o: f.o, min: f.min + DVec2::new(x as f64, y as f64) * BLOCK, size: BLOCK };
            roads(&sc.net, &roads_frame, g, Tier::Lights);
        }
    }
    let mut seen = std::collections::HashSet::new();
    for i in sc.net.building_index.around(f.min, f.max()) {
        // The index repeats a building in every bucket its footprint touches.
        if !seen.insert(i) {
            continue;
        }
        let b = &sc.net.buildings[i as usize];
        if f.contains(b.p) && !sc.cleared(b.p) {
            building_lights(b, f, g);
        }
    }
}

// Glowing lamps (`build_lights`). Brightness levels 0..15 (`dots::glow_word`).
/// Street lamps every this many metres at a town's edge and in its centre.
const GLOW_SPACING: (f64, f64) = (50.0, 26.0);
const GLOW_STREET: u8 = 7;
const GLOW_ARTERIAL: u8 = 12;
const GLOW_PORCH: u8 = 3;
const GLOW_WINDOW: u8 = 4;
const GLOW_FLOOD: u8 = 11;
const GLOW_BEACON: u8 = 12;
const GLOW_SIGN: u8 = 6;
/// Lit window lamps per storey and 10 metres of a long side, before the share.
const GLOW_WINDOWS: f64 = 0.45;

/// Whether an optional lamp of this seed is among `share` of them.
fn kept(seed: u64, share: f64) -> bool {
    (seed % 1024) as f64 / 1024.0 < share
}

fn glow_seed(p: Vec3) -> u32 {
    hash(0x6C0F, (p.x * 4.0) as i64, (p.z * 4.0) as i64, (p.y * 4.0) as i64) as u32
}

fn glow(g: &mut Geom, colour: u8, level: u8, kind: GlowKind, tint: GlowTint, p: Vec3) {
    g.glow(glow_word(colour, level, kind, tint, glow_seed(p)), p);
}

/// How built up a point is (0 outside the towns).
fn town_density(net: &Network, p: DVec2) -> f64 {
    net.town_at(p, 1.0).map_or(0.0, |t| t.density(p))
}

fn city_glow(sc: &Scenery, f: &Frame, g: &mut Geom, share: f64, accents: bool) {
    for y in 0..2 {
        for x in 0..2 {
            let roads_frame =
                Frame { o: f.o, min: f.min + DVec2::new(x as f64, y as f64) * BLOCK, size: BLOCK };
            road_glow(&sc.net, &roads_frame, g, share);
        }
    }
    let mut seen = std::collections::HashSet::new();
    for i in sc.net.building_index.around(f.min, f.max()) {
        if !seen.insert(i) {
            continue;
        }
        let b = &sc.net.buildings[i as usize];
        if f.contains(b.p) && !sc.cleared(b.p) {
            building_glow(&sc.net, b, f, g, share, accents);
        }
    }
}

/// The roads' lamps (as `roads` places the lamp posts), closer together and brighter towards
/// the towns' centres; the through roads' brighter and whiter than the side streets'.
fn road_glow(net: &Network, f: &Frame, g: &mut Geom, share: f64) {
    let (min, max) = (f.min, f.max());
    let mut lamps: Vec<DVec2> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // Street lamps keep the towns' outline even thinned.
    let street_share = share.sqrt();
    for id in net.segment_index.around(min, max) {
        if !seen.insert(id) {
            continue;
        }
        let (ri, s) = net.segments[id as usize];
        let road = &net.roads[ri as usize];
        let s = s as usize;
        let (a, b) = (road.pts[s], road.pts[s + 1]);
        let mid = (a + b) * 0.5;
        if !f.contains(mid) {
            continue;
        }
        let town = net.town_at(mid, 1.0);
        let street = road.kind == RoadKind::Street;
        if !street && town.is_none() && !net.towns.iter().any(|t| t.near(mid, 1.0, 350.0)) {
            continue;
        }
        let density = town.map_or(0.0, |t| t.density(mid));
        let spacing = GLOW_SPACING.0 + (GLOW_SPACING.1 - GLOW_SPACING.0) * density;
        let (s0, s1) = (road.arc[s], road.arc[s + 1]);
        let dir = (b - a).normalize_or_zero();
        let half = road.width * 0.5;
        let mut k = (s0 / spacing).ceil();
        while k * spacing < s1 {
            let t = (k * spacing - s0) / (s1 - s0);
            // Alternate sides on the through roads; both sides of the centres' wide ones.
            let sd = if street || (k as i64) % 2 == 0 { 1.0 } else { -1.0 };
            let foot = a.lerp(b, t) + dir.perp() * sd * (half + 1.5);
            k += 1.0;
            let seed = hash(0x1A3B, foot.x as i64, foot.y as i64, 0);
            if lamps.iter().any(|l| l.distance(foot) < spacing * 0.3) || !kept(seed, street_share) {
                continue;
            }
            lamps.push(foot);
            let head = f.at(foot, 8.5) - dir3(dir.perp()) * sd as f32 * 1.8 - Vec3::Y * 0.2;
            // Orange-yellow sodium mostly; some white LEDs, more in the centres and on the
            // through roads; a few bluish mercury lamps on the side streets.
            let roll = (seed >> 10) % 100;
            let led = (if street { 8.0 } else { 15.0 } + 20.0 * density) as u64;
            let tint = if roll < led {
                GlowTint::Led
            } else if street && roll >= 96 {
                GlowTint::Mercury
            } else {
                GlowTint::Sodium
            };
            let level = if street { GLOW_STREET + (density * 2.0) as u8 } else { GLOW_ARTERIAL };
            glow(g, LAMP, level, GlowKind::Lamp, tint, head);
            if !street && density > 0.45 {
                let other = a.lerp(b, t) - dir.perp() * sd * (half + 1.5);
                let head = f.at(other, 8.5) + dir3(dir.perp()) * sd as f32 * 1.8 - Vec3::Y * 0.2;
                glow(g, LAMP, level, GlowKind::Lamp, tint, head);
            }
        }
    }
}

/// A building's lights: lit windows (for the towns beyond the walls' range), porch and
/// entrance lamps, floodlit yards and car parks, warning beacons.
fn building_glow(net: &Network, b: &Building, f: &Frame, g: &mut Geom, share: f64, accents: bool) {
    let c = f.at(b.p, 0.0);
    let d = dir2(b.dir);
    let along = Vec3::new(d.x, 0.0, d.y);
    let across = Vec3::new(-d.y, 0.0, d.x);
    let density = town_density(net, b.p);
    let mut rng = Rng::new(b.seed ^ 0x6C0F);
    let beacon = |g: &mut Geom, p: Vec3| {
        glow(g, BEACON, GLOW_BEACON, GlowKind::Beacon, GlowTint::Palette, p);
    };
    // A lamp by the door, on one of the long sides.
    let porch = |g: &mut Geom, rng: &mut Rng, level: u8| {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let p = c
            + along * rng.range(-0.3, 0.3) as f32 * b.l
            + across * side * (b.w * 0.5 + 1.2)
            + Vec3::Y * 2.6;
        let tint = if rng.chance(0.7) { GlowTint::WarmWindow } else { GlowTint::Led };
        glow(g, LAMP, level, GlowKind::Lamp, tint, p);
    };
    match b.kind {
        Kind::House => {
            if rng.chance((0.25 + 0.5 * density) * share) {
                porch(g, &mut rng, GLOW_PORCH);
            }
            if rng.chance(0.5 * share) {
                window_glow(b, c, along, across, 1, &mut rng, g);
            }
        }
        Kind::Apartment | Kind::Tower => {
            let floors = (b.h / 3.0).floor().max(1.0) as f64;
            let n = (floors * b.l as f64 / 10.0 * GLOW_WINDOWS * share).round() as usize;
            window_glow(b, c, along, across, n.min(40), &mut rng, g);
            if rng.chance((0.5 + 0.5 * density) * share) {
                porch(g, &mut rng, GLOW_PORCH + 2);
            }
            // A floodlit car park or forecourt by some of the big blocks.
            if b.l * b.w > 500.0 && rng.chance(0.25 * share) {
                flood_grid(c + across * (b.w * 0.5 + 18.0), along, across, 3, 2, 14.0, g);
            }
            // Shop signs and neon in the centres, the odd green or blue among the warm lights.
            if density > 0.55 && rng.chance(0.2 * share) {
                let tint = rng.pick(&[GlowTint::Green, GlowTint::Blue, GlowTint::Led]);
                let p = c + along * rng.range(-0.4, 0.4) as f32 * b.l + across * (b.w * 0.5 + 0.5);
                glow(g, LAMP, GLOW_SIGN, GlowKind::Lamp, tint, p + Vec3::Y * 3.5);
            }
            if b.kind == Kind::Tower {
                let shape = tower_shape(b, c, d);
                if b.h > 60.0 {
                    beacon(g, shape.needle.unwrap_or(c + Vec3::Y * b.h) + Vec3::Y * 1.0);
                }
                if accents
                    && density > TOWER_ACCENT_CORE
                    && kept(hash(b.seed, 0, 0, 29), TOWER_ACCENT_SHARE * share)
                {
                    tower_accents(b, &shape, c, g);
                }
            }
        }
        Kind::Barn | Kind::Shed => {
            // Farm and works yards: a light or two over the yard.
            if b.l * b.w > 300.0 && rng.chance(0.6 * share) {
                let n = if b.l * b.w > 800.0 { 3 } else { 1 };
                for i in 0..n {
                    let p = c
                        + along * ((i as f32 - (n - 1) as f32 * 0.5) * b.l * 0.4)
                        + across * (b.w * 0.5 + 4.0)
                        + Vec3::Y * (b.h.min(9.0) + 1.0);
                    glow(g, LAMP, GLOW_FLOOD - 2, GlowKind::Flood, GlowTint::Mercury, p);
                }
            } else if rng.chance(0.3 * share) {
                porch(g, &mut rng, GLOW_PORCH);
            }
        }
        Kind::Church => {
            // Floodlit walls.
            for side in [-1.0, 1.0] {
                let p = c + across * side * (b.w * 0.5 + 6.0) + Vec3::Y * 1.0;
                glow(g, LAMP, GLOW_FLOOD - 1, GlowKind::Flood, GlowTint::Sodium, p);
            }
        }
        Kind::Silo | Kind::Tank | Kind::WaterTower => {
            if rng.chance(0.5 * share) {
                let p = c + across * (b.l * 0.5 + 2.0) + Vec3::Y * 4.0;
                glow(g, LAMP, GLOW_FLOOD - 3, GlowKind::Flood, GlowTint::Sodium, p);
            }
        }
        // Lamps over the car parks and shop fronts, the bright canopy of a filling station.
        Kind::Parking => {
            if rng.chance((0.45 + 0.4 * density) * share) {
                let n = (b.l / 20.0).round().max(1.0) as i32;
                flood_grid(c, along, across, n, 1, 20.0, g);
            }
        }
        Kind::GasStation => {
            for x in [-0.27, 0.03] {
                let p = c + along * (b.l * x) + Vec3::Y * 4.4;
                glow(g, LAMP, GLOW_FLOOD, GlowKind::Flood, GlowTint::Led, p);
            }
        }
        Kind::Shop => {
            for x in [-0.25, 0.25] {
                let p = c + along * (b.l * x) + across * (b.w * 0.5 + 1.4) + Vec3::Y * 3.0;
                glow(g, LAMP, GLOW_SIGN + 2, GlowKind::Lamp, GlowTint::Led, p);
            }
        }
        Kind::Elevator => beacon(g, c + along * (b.l * 0.4) + Vec3::Y * (b.h * 1.35 + 0.5)),
        Kind::Chimney => beacon(g, c + Vec3::Y * (b.h + 0.5)),
        Kind::Mast => {
            beacon(g, c + Vec3::Y * (b.h + 0.5));
            beacon(g, c + Vec3::Y * (b.h * 0.5));
        }
        Kind::Radar => beacon(g, c + Vec3::Y * (b.h + 0.3)),
        Kind::Windsock => beacon(g, c + Vec3::Y * (b.h + 0.4)),
        _ => {}
    }
}

/// Towers in the city centres (by the town's density) lit up with accents at night, and their
/// share; the accents' lamps apart along the crown and up the corners (m), and how far down
/// the tower the corner strips reach (share of its height).
const TOWER_ACCENT_CORE: f64 = 0.55;
const TOWER_ACCENT_SHARE: f64 = 0.7;
const ACCENT_STEP: f32 = 1.7;
const ACCENT_CORNER_STEP: f32 = 2.0;
const ACCENT_REACH: f32 = 0.45;
const GLOW_ACCENT: u8 = 8;

/// A tower's light accents (a modern city's skyline at night): one colour each (blue the most, white,
/// violet, the odd green), a line of LEDs round its crown, and on some strips up its top
/// tier's corners, a band round a lower setback, or a floodlit needle.
fn tower_accents(b: &Building, shape: &TowerShape, c: Vec3, g: &mut Geom) {
    let r = hash(b.seed, 0, 0, 31);
    let tint = [
        GlowTint::Blue,
        GlowTint::Blue,
        GlowTint::Blue,
        GlowTint::Led,
        GlowTint::Led,
        GlowTint::Violet,
        GlowTint::Violet,
        GlowTint::Green,
    ][(r % 8) as usize];
    let style = (r >> 4) % 4;
    let lamp = |g: &mut Geom, p: Vec3| glow(g, LAMP, GLOW_ACCENT, GlowKind::Lamp, tint, p);
    // A line round a footprint at a height, just outside its walls.
    let outline = |g: &mut Geom, foot: &[Vec3], y: f32| {
        for i in 0..foot.len() {
            let (p, q) = (foot[i], foot[(i + 1) % foot.len()]);
            let out = ((p + q) * 0.5 - c).normalize_or_zero() * 0.3;
            let n = ((p - q).length() / ACCENT_STEP).ceil().max(1.0) as usize;
            for k in 0..n {
                lamp(g, p.lerp(q, k as f32 / n as f32) + out + Vec3::Y * y);
            }
        }
    };
    let Some((top, y0, y1)) = shape.tiers.last() else { return };
    outline(g, top, y1 + 0.2);
    // Corner strips (every corner of a box or cut tier, every other of a round one).
    if style == 1 || style == 3 {
        let every = if top.len() > 8 { 2 } else { 1 };
        let from = y0.max(y1 - b.h * ACCENT_REACH);
        let n = ((y1 - from) / ACCENT_CORNER_STEP).floor() as usize;
        for p in top.iter().step_by(every) {
            let out = (*p - c).normalize_or_zero() * 0.3;
            for k in 0..n {
                lamp(g, *p + out + Vec3::Y * (y1 - k as f32 * ACCENT_CORNER_STEP));
            }
        }
    }
    // A band round the next tier down's roof.
    if style == 2 && shape.tiers.len() > 1 {
        let (foot, _, y) = &shape.tiers[shape.tiers.len() - 2];
        outline(g, foot, y + 0.2);
    }
    // The needle floodlit from its base.
    if let Some(apex) = shape.needle {
        let n = ((apex.y - y1) / ACCENT_CORNER_STEP).floor() as usize;
        for k in 1..n {
            lamp(g, c + Vec3::Y * (y1 + k as f32 * ACCENT_CORNER_STEP));
        }
    }
}

/// `n` lit windows on random storeys of the long sides (seen only beyond the walls' range).
fn window_glow(
    b: &Building,
    c: Vec3,
    along: Vec3,
    across: Vec3,
    n: usize,
    rng: &mut Rng,
    g: &mut Geom,
) {
    let floors = (b.h / 3.0).floor().max(1.0);
    for _ in 0..n {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let floor = (rng.f() * floors as f64).floor() as f32;
        let x = rng.range(-0.45, 0.45) as f32 * b.l;
        let p = c + along * x + across * side * (b.w * 0.5 + 0.2) + Vec3::Y * (floor * 3.0 + 1.6);
        let tint = if rng.chance(0.7) { GlowTint::WarmWindow } else { GlowTint::CoolWindow };
        let level = GLOW_WINDOW + (rng.f() * 3.0) as u8;
        glow(g, WINDOW, level, GlowKind::Window, tint, p);
    }
}

/// Floodlights on masts in a grid of `nx` by `ny`, `step` metres apart, round `c`.
fn flood_grid(c: Vec3, along: Vec3, across: Vec3, nx: i32, ny: i32, step: f32, g: &mut Geom) {
    for i in 0..nx {
        for j in 0..ny {
            let p = c
                + along * ((i as f32 - (nx - 1) as f32 * 0.5) * step)
                + across * (j as f32 * step)
                + Vec3::Y * 10.0;
            glow(g, LAMP, GLOW_FLOOD, GlowKind::Flood, GlowTint::Led, p);
        }
    }
}

#[cfg(test)]
mod light_tests {
    use super::*;
    use crate::scenery::ground::Ground;
    use crate::scenery::network::Road;

    fn scenery() -> Scenery {
        let mut net = Network::default();
        for (kind, x, h) in [(Kind::Tower, 500.0, 80.0), (Kind::Mast, 1500.0, 60.0)] {
            let b = Building {
                p: DVec2::new(x, 500.0),
                dir: DVec2::X,
                kind,
                l: 20.0,
                w: 15.0,
                h,
                roof: Roof::Flat,
                wall: 0xE7,
                roof_colour: 0xE8,
                seed: 123,
            };
            // Each building straddles index buckets: its lights must still appear only once.
            net.building_index.insert(b.p - 20.0, b.p + 20.0, net.buildings.len() as u32);
            net.buildings.push(b);
        }
        let (a, b) = (DVec2::new(100.0, 100.0), DVec2::new(400.0, 100.0));
        net.roads.push(Road {
            pts: vec![a, b],
            arc: vec![0.0, 300.0],
            kind: RoadKind::Street,
            width: 8.0,
        });
        net.segments.push((0, 0));
        net.segment_index.insert(a, b, 0);
        Scenery {
            style: None,
            ground: Ground::default().into(),
            net: net.into(),
            airfields: vec![].into(),
            clearings: vec![],
            blackouts: vec![],
            hills: Default::default(),
            pads: Default::default(),
            structures: vec![],
            hills_gen: 0,
        }
    }

    #[test]
    fn city_lights_are_owned_once_and_build_no_surfaces() {
        let sc = scenery();
        let lights = build(&sc, 0, 0, Tier::Lights, 1.0, 1.0);
        assert!(lights.solid.is_empty() && lights.flat.is_empty() && lights.lines.is_empty());
        assert!(lights.papi.is_empty() && lights.strobes.is_empty());
        let count = |colour: u8| lights.lamps.iter().filter(|(c, _)| *c == colour).count();
        assert_eq!(count(LAMP), 6);
        assert_eq!(count(BEACON), 3); // One tower beacon, two on the mast.
        assert!(count(WINDOW) >= 2);
        assert_eq!(lights.lamps, build(&sc, 0, 0, Tier::Lights, 0.3, 1.0).lamps);
        for y in 0..2 {
            for x in 0..2 {
                assert!(build(&sc, x, y, Tier::Main, 1.0, 1.0).lamps.is_empty());
            }
        }
        assert!(build(&sc, 0, 0, Tier::Town, 1.0, 1.0).lamps.is_empty());
        assert!(build(&sc, 1, 0, Tier::Lights, 1.0, 1.0).lamps.is_empty());
    }

    #[test]
    fn building_lights_match_the_complete_airfield_building() {
        let sc = scenery();
        let f = Frame::new(0, 0, Tier::Lights.block_size());
        let mut complete = Geom::default();
        building(&sc.net.buildings[0], &f, &mut complete);
        let city = build(&sc, 0, 0, Tier::Lights, 1.0, 1.0);
        let windows =
            |g: &Geom| g.lamps.iter().filter(|(c, _)| *c == WINDOW).copied().collect::<Vec<_>>();
        assert_eq!(windows(&city), windows(&complete));
        let red: Vec<_> = complete.lamps.iter().filter(|(c, _)| *c == BEACON).collect();
        assert_eq!(red.len(), 1);
        assert!(city.lamps.contains(&(red[0].0, red[0].1)));
    }

    #[test]
    fn clearing_a_tower_removes_its_windows_and_beacon() {
        let mut sc = scenery();
        let before = build(&sc, 0, 0, Tier::Lights, 1.0, 1.0);
        sc.clearings.push((sc.net.buildings[0].p, 45.0));
        let after = build(&sc, 0, 0, Tier::Lights, 1.0, 1.0);
        assert!(after.lamps.iter().all(|(c, _)| *c != WINDOW));
        assert_eq!(after.lamps.iter().filter(|(c, _)| *c == BEACON).count(), 2);
        let streets =
            |g: &Geom| g.lamps.iter().filter(|(c, _)| *c == LAMP).copied().collect::<Vec<_>>();
        assert_eq!(streets(&before), streets(&after));
    }

    /// A city of a remake theater on open ground, nothing else generated round it.
    fn city() -> (Scenery, DVec2) {
        let mut style = Style::for_theater("central_europe", 0).unwrap();
        (style.towns, style.farms, style.pole_lines) = (0.0, 0.0, 0.0);
        let c = DVec2::new(51_000.0, 51_000.0);
        let site = crate::world::TownSite { x: c.x, y: c.y, r: 1300.0, kind: 2, ruined: 0.0 };
        let hills = Default::default();
        let ground = Ground::default();
        let net = Network::build(&ground, &style, &[site], &hills);
        let sc = Scenery {
            style: Some(style),
            ground: ground.into(),
            net: net.into(),
            airfields: vec![].into(),
            clearings: vec![],
            blackouts: vec![],
            hills,
            pads: Default::default(),
            structures: vec![],
            hills_gen: 0,
        };
        (sc, c)
    }

    /// The city's glowing lamps (packed words, ground positions in metres east, north).
    fn city_glow(sc: &Scenery, c: DVec2, share: f64, accents: bool) -> Vec<(u32, DVec2)> {
        let size = Tier::Lights.block_size();
        let (lo, hi) = (((c - 2500.0) / size).floor(), ((c + 2500.0) / size).floor());
        let mut out = Vec::new();
        for by in lo.y as i32..=hi.y as i32 {
            for bx in lo.x as i32..=hi.x as i32 {
                let o = Frame::new(bx, by, size).o;
                let g = build_lights(sc, bx, by, share, accents);
                out.extend(
                    g.glow.iter().map(|(w, p)| (*w, o + DVec2::new(p.x as f64, -p.z as f64))),
                );
            }
        }
        out
    }

    #[test]
    fn glowing_lamps_crowd_the_centre_and_thin_with_the_share() {
        let (sc, c) = city();
        let full = city_glow(&sc, c, 1.0, true);
        let town = &sc.net.towns[0];
        let per_km2 = |lo: f64, hi: f64| {
            let n = full
                .iter()
                .filter(|(_, p)| (lo..hi).contains(&(1.0 - town.core(*p)).clamp(0.0, 1.0)))
                .count();
            // The share of the town's area between those cores (1 - core: the edge distance).
            n as f64 / (hi * hi - lo * lo)
        };
        let (centre, edge) = (per_km2(0.0, 0.4), per_km2(0.7, 1.0));
        assert!(centre > 1.5 * edge, "centre {centre:.0}, edge {edge:.0}");
        // Deterministic, and thinned by the share (the street lamps less than the rest).
        assert_eq!(full, city_glow(&sc, c, 1.0, true));
        let some = city_glow(&sc, c, 0.35, true).len() as f64 / full.len() as f64;
        assert!((0.3..0.75).contains(&some), "share 0.35 kept {some:.2}");
        // Every kind and tint packed in its bits.
        let kind = |k: GlowKind| full.iter().filter(|(w, _)| (w >> 12) & 3 == k as u32).count();
        for k in [GlowKind::Lamp, GlowKind::Window, GlowKind::Flood] {
            assert!(kind(k) > 0, "no {k:?}");
        }
        assert!(full.iter().all(|(w, _)| (w >> 14) & 15 <= GlowTint::Violet as u32));
        assert!(full.iter().any(|(w, _)| (w >> 14) & 15 == GlowTint::Sodium as u32));
    }

    /// Without the accents (before the modern era) the towers' LEDs are gone, every other lamp
    /// stays as it was.
    #[test]
    fn only_modern_towers_have_accents() {
        let (sc, c) = city();
        let (modern, before) = (city_glow(&sc, c, 1.0, true), city_glow(&sc, c, 1.0, false));
        let violet = |g: &[(u32, DVec2)]| {
            g.iter().filter(|(w, _)| (w >> 14) & 15 == GlowTint::Violet as u32).count()
        };
        assert!(violet(&modern) > 0);
        assert_eq!(violet(&before), 0);
        let mut rest = modern.iter();
        assert!(before.iter().all(|l| rest.any(|m| m == l)));
    }

    #[test]
    fn blocks_of_flats_have_lit_window_walls() {
        let (sc, c) = city();
        let (bx, by) = ((c.x / BLOCK).floor() as i32, (c.y / BLOCK).floor() as i32);
        let g = build(&sc, bx, by, Tier::Main, 1.0, 1.0);
        assert!(g.solid.keys().any(|k| *k as u16 & geom::WINDOWS != 0));
        let town = build(&sc, bx.div_euclid(2), by.div_euclid(2), Tier::Town, 1.0, 1.0);
        assert!(town.solid.keys().any(|k| *k as u16 & geom::WINDOWS != 0));
    }

    /// A town blacked out (its power plant destroyed): no lamps, no lit windows; its walls
    /// still stand.
    #[test]
    fn a_blacked_out_town_is_dark() {
        let (mut sc, c) = city();
        let (bx, by) = ((c.x / BLOCK).floor() as i32, (c.y / BLOCK).floor() as i32);
        let lit = build(&sc, bx, by, Tier::Main, 1.0, 1.0);
        let walls = |g: &Geom| g.solid.values().map(Vec::len).sum::<usize>();
        let (lx, ly) = (bx.div_euclid(2), by.div_euclid(2));
        assert!(!build_lights(&sc, lx, ly, 1.0, true).glow.is_empty());
        sc.blackouts = vec![(c, 20_000.0)];
        let dark = build(&sc, bx, by, Tier::Main, 1.0, 1.0);
        assert!(!dark.solid.keys().any(|k| *k as u16 & geom::WINDOWS != 0));
        assert_eq!(walls(&dark), walls(&lit));
        assert!(dark.lamps.is_empty());
        assert!(build_lights(&sc, lx, ly, 1.0, true).glow.is_empty());
        assert!(build(&sc, lx, ly, Tier::Lights, 1.0, 1.0).lamps.is_empty());
    }
}

/// How far a block's geometry may reach past its edge (metres).
const DRAPE_MARGIN: f64 = 300.0;

/// Lays a block's geometry on the rolling hills: the flat parts split to follow the ground,
/// every point raised by the ground under it (so walls stay upright and trees stand on it).
pub(super) fn drape(hills: &stealth_sim::hills::Hills, f: &Frame, g: &mut Geom) {
    let (lo, hi) = (f.min - DRAPE_MARGIN, f.max() + DRAPE_MARGIN);
    let Some(patch) = stealth_sim::hills::Patch::new(hills, (lo.x, lo.y), (hi.x, hi.y)) else {
        return;
    };
    let raise = |v: &mut Vec3| v.y += patch.ground_m(f.o.x + v.x as f64, f.o.y - v.z as f64);
    for tris in g.flat.values_mut() {
        *tris = split_tris(tris, f.o);
        tris.iter_mut().for_each(raise);
    }
    for tris in g.solid.values_mut() {
        tris.iter_mut().for_each(raise);
    }
    for (&(priority, _), lines) in &mut g.lines {
        if priority != 0 {
            *lines = split_lines(lines, f.o);
        }
        lines.iter_mut().for_each(raise);
    }
    g.lamps.iter_mut().for_each(|(_, p)| raise(p));
    g.glow.iter_mut().for_each(|(_, p)| raise(p));
    g.strobes.values_mut().flatten().for_each(raise);
    g.papi.iter_mut().for_each(|l| raise(&mut l.pos));
}

/// Cut projected surfaces on the same grid and SW-NE diagonal as Patch::ground_m.
/// Merely subdividing long edges leaves chords cutting through convex slopes.
fn split_tris(tris: &[Vec3], origin: DVec2) -> Vec<Vec3> {
    use stealth_sim::hills::GRID_M;
    let mut out = Vec::with_capacity(tris.len());
    let offset = origin.rem_euclid(DVec2::splat(GRID_M)).as_vec2();
    let step = GRID_M as f32;
    for t in tris.as_chunks::<3>().0 {
        let p = t.map(|v| Vec2::new(v.x, -v.z));
        let cell = |v: Vec2| ((v + offset) / step).floor().as_ivec2();
        let lo = cell(p[0].min(p[1]).min(p[2]));
        let hi = cell(p[0].max(p[1]).max(p[2]));
        for y in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                let a = Vec2::new(x as f32, y as f32) * step - offset;
                let b = a + Vec2::X * step;
                let c = a + Vec2::splat(step);
                let d = a + Vec2::Y * step;
                for tri in [[a, b, c], [a, c, d]] {
                    let poly = super::skin::clip(&p, tri);
                    for i in 2..poly.len() {
                        let [u, v, w] = [poly[0], poly[i - 1], poly[i]];
                        if (v - u).perp_dot(w - u).abs() > 1e-6 {
                            out.extend([u, v, w].map(|q| Vec3::new(q.x, 0.0, -q.y)));
                        }
                    }
                }
            }
        }
    }
    out
}

/// Split paint at grid lines and diagonals. Wires and other 3D lines keep their endpoints.
fn split_lines(lines: &[Vec3], origin: DVec2) -> Vec<Vec3> {
    use stealth_sim::hills::GRID_M;
    let mut out = Vec::with_capacity(lines.len());
    let axes = |p: Vec3| {
        let v = (origin + DVec2::new(p.x as f64, -p.z as f64)) / GRID_M;
        [v.x, v.y, v.x - v.y]
    };
    let mut cuts = Vec::new();
    for &[a, b] in lines.as_chunks::<2>().0 {
        cuts.clear();
        cuts.extend([0.0f32, 1.0]);
        for (u, v) in axes(a).into_iter().zip(axes(b)) {
            for k in (u.min(v).floor() as i64 + 1)..(u.max(v).ceil() as i64) {
                cuts.push(((k as f64 - u) / (v - u)) as f32);
            }
        }
        cuts.sort_unstable_by(f32::total_cmp);
        cuts.dedup();
        for pair in cuts.windows(2) {
            out.extend([a.lerp(b, pair[0]), a.lerp(b, pair[1])]);
        }
    }
    out
}

#[test]
fn projected_geometry_follows_grid_and_diagonal() {
    use stealth_sim::hills::GRID_M;
    let origin = DVec2::new(-10007.25, 10010.0);
    let point = |x: f32, y: f32| Vec3::new(x, 0.0, -y);
    let (a, b, c) = (point(-30.0, -10.0), point(50.0, -10.0), point(-30.0, 50.0));
    let tris = split_tris(&[a, b, c], origin);
    let lines = split_lines(&[a, b], origin);
    let inside = |vertices: &[Vec3]| {
        let step = GRID_M as f32;
        let coords = |p: Vec3| {
            let v = origin.as_vec2() + Vec2::new(p.x, -p.z);
            Vec3::new(v.x, v.y, v.x - v.y) / step
        };
        let centre = vertices.iter().copied().map(coords).sum::<Vec3>() / vertices.len() as f32;
        let lo = centre.floor();
        for &v in vertices {
            let d = coords(v) - lo;
            assert!(d.min_element() >= -0.0001 && d.max_element() <= 1.0001);
        }
    };
    let mut area = 0.0;
    for t in tris.as_chunks::<3>().0 {
        inside(t);
        area += (t[1] - t[0]).cross(t[2] - t[0]).y * 0.5;
    }
    assert!((area - 2400.0).abs() < 0.01);
    let mut length = 0.0;
    for l in lines.as_chunks::<2>().0 {
        inside(l);
        length += l[0].distance(l[1]);
    }
    assert!((length - 80.0).abs() < 0.001);
}

/// What a farmland section is used for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Land {
    Fields,
    /// Grass with a few trees and copses.
    Meadow,
    /// Left to the trees (the forest noise grows them there).
    Woods,
}

/// The use of section (sx, sy), by the noise at its centre.
fn section_land(style: &Style, land: &Farmland, sx: i64, sy: i64) -> Land {
    let c = (DVec2::new(sx as f64, sy as f64) + 0.5) * land.section;
    if land.woods && noise(style.seed, c, 1600.0) > style.forest {
        Land::Woods
    } else if land.meadow > 0.0 && noise(style.seed ^ 0x3EAD0, c, 2600.0) < land.meadow {
        Land::Meadow
    } else {
        Land::Fields
    }
}

/// The use of the section `p` lies in.
fn land_at(style: &Style, land: &Farmland, p: DVec2) -> Land {
    let s = (p / land.section).floor();
    section_land(style, land, s.x as i64, s.y as i64)
}

/// Whether a rectangle of farmland is open land away from the towns.
fn farmland_ok(sc: &Scenery, min: DVec2, max: DVec2, r: f64) -> bool {
    let d = DVec2::splat(200.0);
    let clear_of_towns = !sc.net.town_index.around(min - d, max + d).any(|i| {
        let t = &sc.net.towns[i as usize];
        let q = t.c.clamp(min, max);
        t.near(q, 1.1, 60.0)
    });
    clear_of_towns && sc.ground.rect_free(min, max, r)
}

/// A shelterbelt's ground rectangle, if it may stand.
fn belt_rect(sc: &Scenery, land: &Farmland, a: DVec2, b: DVec2) -> Option<(DVec2, DVec2)> {
    let h = DVec2::splat(land.belt_width * 0.5);
    let (min, max) = (a.min(b) - h, a.max(b) + h);
    farmland_ok(sc, min, max, 4.0).then_some((min, max))
}

/// The field drawn at `p`, if any (as `farmland` draws it: the whole field or its middle).
fn field_rect(sc: &Scenery, land: &Farmland, seed: u64, p: DVec2) -> Option<(DVec2, DVec2)> {
    let s = (p / land.section).floor();
    if sc
        .style
        .as_ref()
        .is_some_and(|st| section_land(st, land, s.x as i64, s.y as i64) != Land::Fields)
    {
        return None;
    }
    let field = fields::section(land, seed, s.x as i64, s.y as i64)
        .into_iter()
        .find(|f| p.cmpge(f.min).all() && p.cmple(f.max).all())?;
    let (lo, hi) = (field.min, field.max);
    if farmland_ok(sc, lo, hi, 12.0) {
        return Some((lo, hi));
    }
    let inset = (hi - lo) * 0.22;
    let (lo, hi) = (lo + inset, hi - inset);
    farmland_ok(sc, lo, hi, 12.0).then_some((lo, hi))
}

/// Whether `p` lies on a field (no trees grow there).
fn in_field(sc: &Scenery, land: &Farmland, seed: u64, p: DVec2) -> bool {
    field_rect(sc, land, seed, p).is_some_and(|(lo, hi)| p.cmpge(lo).all() && p.cmple(hi).all())
}

/// Fields and shelterbelt strips of the sections whose corner lies in the block.
fn farmland(sc: &Scenery, f: &Frame, min: DVec2, max: DVec2, g: &mut Geom) {
    let Some(style) = &sc.style else { return };
    let Some(land) = style.farmland else { return };
    let quad = |g: &mut Geom, lo: DVec2, hi: DVec2, priority: u32, c: u16| {
        g.ground_detail(
            priority,
            c,
            &[
                f.at(lo, 0.0),
                f.at(DVec2::new(hi.x, lo.y), 0.0),
                f.at(hi, 0.0),
                f.at(DVec2::new(lo.x, hi.y), 0.0),
            ],
        );
    };
    for (sx, sy) in fields::sections(land, min, max - 1.0) {
        let corner = DVec2::new(sx as f64, sy as f64) * land.section;
        if corner.x < min.x || corner.y < min.y {
            continue;
        }
        let kind = section_land(style, land, sx, sy);
        if kind == Land::Woods {
            continue;
        }
        let ploughed = if kind == Land::Fields {
            fields::section(land, style.seed, sx, sy)
        } else {
            Vec::new()
        };
        for field in ploughed {
            let (mut lo, mut hi) = (field.min, field.max);
            if !farmland_ok(sc, lo, hi, 12.0) {
                // A smaller field in the middle, short of the obstacle.
                let inset = (hi - lo) * 0.22;
                (lo, hi) = (lo + inset, hi - inset);
                if !farmland_ok(sc, lo, hi, 12.0) {
                    continue;
                }
            }
            // The crop rows run along the field's length.
            let size = hi - lo;
            let rows = if size.x >= size.y { geom::FURROW_X } else { geom::FURROW_Z };
            quad(g, lo, hi, projection::FIELD, field.colour as u16 | rows);
        }
        for (a, b) in fields::belts(land, style.seed, sx, sy) {
            if let Some((lo, hi)) = belt_rect(sc, land, a, b) {
                quad(g, lo, hi, projection::BELT, BELT as u16);
            }
        }
    }
}

/// The towns' and cities' built-up ground: squares between the streets (half a block each)
/// paved with concrete, but for the parks and the outskirts.
fn paving(sc: &Scenery, f: &Frame, g: &mut Geom) {
    let scale = sc.style.as_ref().map_or(1.0, |s| s.street_scale);
    let (min, max) = (f.min, f.max());
    let mut seen = std::collections::HashSet::new();
    for id in sc.net.town_index.around(min, max) {
        let town = &sc.net.towns[id as usize];
        if town.kind == TownKind::Village || !seen.insert(id) {
            continue;
        }
        let cell = street_spacing(town.kind) * scale * 0.5;
        let (u, v) = (town.u, town.u.perp());
        let n = (town.reach() / cell).ceil() as i64;
        for i in -n..n {
            for j in -n..n {
                let q = town.c + u * ((i as f64 + 0.5) * cell) + v * ((j as f64 + 0.5) * cell);
                if !f.contains(q) {
                    continue;
                }
                let edge = PAVED_EDGE + PAVED_RAGGED * (noise(id as u64 ^ 0x9A7E, q, 300.0) - 0.5);
                if town.core(q) < edge || town.park(q) {
                    continue;
                }
                let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .map(|(a, b)| q + u * (a * cell * 0.5) + v * (b * cell * 0.5));
                if !corners.iter().all(|&p| sc.ground.is_land(p)) {
                    continue;
                }
                let shade = PAVED[(hash(id as u64, i, j, 0x9A) % PAVED.len() as u64) as usize];
                g.ground(projection::PAVING, shade, &corners.map(|p| f.at(p, 0.0)));
            }
        }
    }
}

/// Road surfaces in Main/Town, lamp posts in Main, and the lights alone in Lights.
fn roads(net: &Network, f: &Frame, g: &mut Geom, tier: Tier) {
    let (min, max) = (f.min, f.max());
    let mut lamps: Vec<DVec2> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for id in net.segment_index.around(min, max) {
        if !seen.insert(id) {
            continue;
        }
        let (ri, s) = net.segments[id as usize];
        let road = &net.roads[ri as usize];
        let s = s as usize;
        let (a, b) = (road.pts[s], road.pts[s + 1]);
        if !f.contains((a + b) * 0.5) {
            continue;
        }
        let half = road.width * 0.5;
        if tier != Tier::Lights {
            strip(g, f, &road.pts, s, half, projection::ROAD, ROAD);
            // Centre line: keeps distant roads visible like the theaters' line roads.
            g.paint(projection::ROAD_LINE, ROAD, f.at(a, 0.0), f.at(b, 0.0));
        }
        if tier == Tier::Town {
            continue;
        }

        let (s0, s1) = (road.arc[s], road.arc[s + 1]);
        let mid = (a + b) * 0.5;
        let lit = match road.kind {
            RoadKind::Street => true,
            _ => {
                net.town_at(mid, 1.0).is_some() || net.towns.iter().any(|t| t.near(mid, 1.0, 350.0))
            }
        };
        if !lit {
            continue;
        }
        let dir = (b - a).normalize_or_zero();
        let mut k = (s0 / LAMP_SPACING).ceil();
        while k * LAMP_SPACING < s1 {
            let t = (k * LAMP_SPACING - s0) / (s1 - s0);
            // Alternate sides on wide roads.
            let sd = if road.kind == RoadKind::Street || (k as i64) % 2 == 0 { 1.0 } else { -1.0 };
            let foot = a.lerp(b, t) + dir.perp() * sd * (half + 1.5);
            k += 1.0;
            if lamps.iter().any(|l| l.distance(foot) < 14.0) {
                continue;
            }
            lamps.push(foot);
            let top = f.at(foot, 8.5);
            let head = top - dir3(dir.perp()) * sd as f32 * 1.8;
            if tier == Tier::Main {
                g.line(STEEL, f.at(foot, 0.0), top);
                g.line(STEEL, top, head);
            } else {
                g.lamp(LAMP, head - Vec3::Y * 0.2);
            }
        }
    }
}

/// Ground surface of segment `s` of a polyline, `half` wide on each side, with mitred ends so
/// consecutive segments join without gaps.
pub(super) fn strip(
    g: &mut Geom,
    f: &Frame,
    pts: &[DVec2],
    s: usize,
    half: f64,
    priority: u32,
    colour: u8,
) {
    let side = |i: usize| -> DVec2 {
        let prev = if i > 0 { (pts[i] - pts[i - 1]).normalize_or_zero() } else { DVec2::ZERO };
        let next =
            if i + 1 < pts.len() { (pts[i + 1] - pts[i]).normalize_or_zero() } else { DVec2::ZERO };
        let n = (prev + next).normalize_or_zero().perp();
        let cos = n.dot((if next != DVec2::ZERO { next } else { prev }).perp()).max(0.5);
        n * half / cos
    };
    let (a, b) = (pts[s], pts[s + 1]);
    let (na, nb) = (side(s), side(s + 1));
    g.ground(
        priority,
        colour,
        &[f.at(a - na, 0.0), f.at(b - nb, 0.0), f.at(b + nb, 0.0), f.at(a + na, 0.0)],
    );
}

pub(super) fn building(b: &Building, f: &Frame, g: &mut Geom) {
    building_mesh(b, None, f, g);
    building_lights(b, f, g);
}

/// Building geometry only; city lights have their own streaming tier.
/// The glass of the city towers' curtain walls (the aircraft canopies' colour, mirroring the
/// sky with `Effects::glass`).
const GLASS: u8 = 0x90;

/// A building's wall colour: a third of the city towers are clad in glass.
fn wall_colour(b: &Building) -> u8 {
    if b.kind == Kind::Tower && hash(b.seed, 0, 0, 11) % 3 == 0 { GLASS } else { b.wall }
}

/// A city tower's shape (by its seed, inside its box, which `obstacles` keeps): tiers bottom
/// up (footprint, from, to in metres) and a needle's apex over the top. The low ones are
/// prisms, some with their corners cut; the tall ones also set back in tiers, round, or with
/// a narrower crown and a needle.
struct TowerShape {
    tiers: Vec<(Vec<Vec3>, f32, f32)>,
    needle: Option<Vec3>,
}

/// A rectangle with its corners cut by `k` metres (an octagon).
fn chamfered(c: Vec3, d: Vec2, l: f32, w: f32, k: f32) -> Vec<Vec3> {
    let r = rect(c, d, l, w);
    let mut out = Vec::with_capacity(8);
    for i in 0..4 {
        let (prev, p, next) = (r[(i + 3) % 4], r[i], r[(i + 1) % 4]);
        out.push(p + (prev - p).normalize() * k);
        out.push(p + (next - p).normalize() * k);
    }
    out
}

fn tower_shape(b: &Building, c: Vec3, d: Vec2) -> TowerShape {
    let h = b.h;
    let boxed = |s: f32| rect(c, d, b.l * s, b.w * s).to_vec();
    let cut = |s: f32| chamfered(c, d, b.l * s, b.w * s, 0.22 * b.l.min(b.w) * s);
    let r = hash(b.seed, 0, 0, 23);
    // Where the tiers step in (shares of the height).
    let a = 0.45 + ((r >> 8) % 16) as f32 / 16.0 * 0.2;
    let k = a + (1.0 - a) * 0.55;
    let pick = if h < 40.0 { [0, 0, 0, 5][(r % 4) as usize] } else { r % 10 };
    let mut needle = None;
    let tiers = match pick {
        3 | 4 => {
            vec![(boxed(1.0), 0.0, h * a), (boxed(0.78), h * a, h * k), (boxed(0.56), h * k, h)]
        }
        5 => vec![(cut(1.0), 0.0, h)],
        6 => {
            let phase = d.y.atan2(d.x) + TAU / 32.0;
            vec![(ring(c, b.l.min(b.w) * 0.5, 16, phase), 0.0, h)]
        }
        7 | 8 => {
            needle = Some(c + Vec3::Y * (h * 1.18));
            vec![(boxed(1.0), 0.0, h * 0.88), (cut(0.72), h * 0.88, h)]
        }
        9 => vec![(cut(1.0), 0.0, h * 0.72), (cut(0.7), h * 0.72, h)],
        _ => vec![(boxed(1.0), 0.0, h)],
    };
    TowerShape { tiers, needle }
}

/// A tower's tiers with their windows, flat roofs and its needle.
fn tower_mesh(b: &Building, c: Vec3, d: Vec2, g: &mut Geom) {
    let shape = tower_shape(b, c, d);
    for (foot, y0, y1) in &shape.tiers {
        walls(b, wall_colour(b), foot, *y0, *y1, g);
        g.cap(b.roof_colour, foot, *y1);
    }
    if let Some(apex) = shape.needle {
        g.spire(STEEL, &ring(c, 1.4, 4, 0.3), b.h, apex);
    }
}

/// (`look`: how the theater's houses and churches look.)
fn building_mesh(b: &Building, look: Option<Look>, f: &Frame, g: &mut Geom) {
    let c = f.at(b.p, 0.0);
    let d = dir2(b.dir);
    if b.kind == Kind::Tower {
        tower_mesh(b, c, d, g);
        return;
    }
    let along = Vec3::new(d.x, 0.0, d.y);
    let mut rng = Rng::new(b.seed);
    let foot = rect(c, d, b.l, b.w);
    match b.kind {
        Kind::Church if look.is_some_and(|l| variety::church(b, l, c, d, g)) => {}
        Kind::House if look.is_some_and(|l| variety::house_roof(b, l, c, d, g)) => {
            walls(b, b.wall, &foot, 0.0, b.h, g);
        }
        Kind::House | Kind::Apartment | Kind::Shed | Kind::Barn | Kind::Church | Kind::Tower => {
            walls(b, wall_colour(b), &foot, 0.0, b.h, g);
            let rise = match b.kind {
                Kind::Shed => b.w * 0.18,
                Kind::Church => b.w * 0.6,
                _ => b.w * 0.42,
            };
            match b.roof {
                Roof::Flat => g.cap(b.roof_colour, &foot, b.h),
                Roof::Gable => g.gable(b.wall, b.roof_colour, &foot, b.h, rise),
                Roof::Hip => g.hip(b.roof_colour, &foot, b.h, rise * 0.85),
            }
            if let (Kind::House, Some(look)) = (b.kind, look) {
                variety::house(b, look, c, d, g);
            }
            if b.kind == Kind::Church {
                let t = c - along * (b.l * 0.5 + 3.2);
                let tower = rect(t, d, 6.5, 6.5);
                let th = b.h * 2.4;
                g.block(b.wall, b.wall, &tower, 0.0, th);
                g.spire(b.roof_colour, &tower, th, t + Vec3::Y * (th + 11.0));
            }
        }
        Kind::Ruin => ruin(b, c, d, &mut rng, g),
        Kind::Silo => {
            let r = ring(c, b.l * 0.5, 8, 0.0);
            g.walls(b.wall, &r, 0.0, b.h);
            g.spire(b.roof_colour, &r, b.h, c + Vec3::Y * (b.h + 2.5));
        }
        Kind::Chimney => {
            let r = ring(c, 2.4, 8, 0.0);
            g.block(b.wall, b.roof_colour, &r, 0.0, b.h);
        }
        Kind::Tank => {
            let r = ring(c, b.l * 0.5, 12, 0.0);
            g.block(b.wall, b.roof_colour, &r, 0.0, b.h);
        }
        Kind::WaterTower => {
            let tank = b.h - 7.0;
            g.walls(b.wall, &ring(c, 1.6, 6, 0.0), 0.0, tank);
            let r = ring(c, 4.5, 10, 0.0);
            g.walls(b.wall, &r, tank, b.h);
            g.face(b.wall, &r.iter().map(|p| *p + Vec3::Y * tank).collect::<Vec<_>>(), -Vec3::Y);
            g.spire(b.roof_colour, &r, b.h, c + Vec3::Y * (b.h + 2.0));
        }
        Kind::Mast => {
            lattice(g, c, along, &[(0.0, 1.2), (b.h, 0.4)], 3, (b.h / 8.0) as usize);
        }
        Kind::Shelter => {
            // Hardened aircraft shelter: an arched vault along `dir`, door at the front.
            let across = Vec3::new(-d.y, 0.0, d.x);
            let profile: Vec<Vec3> = (0..=6)
                .map(|i| {
                    let a = i as f32 / 6.0 * std::f32::consts::PI;
                    across * (a.cos() * b.w * 0.5) + Vec3::Y * (a.sin() * b.h)
                })
                .collect();
            let (front, back) = (c + along * (b.l * 0.5), c - along * (b.l * 0.5));
            for i in 0..6 {
                let (p, q) = (profile[i], profile[i + 1]);
                let out = (p + q) * 0.5 - Vec3::Y * 0.01;
                g.face(b.wall, &[back + p, back + q, front + q, front + p], out);
            }
            g.face(b.roof_colour, &profile.iter().map(|p| front + *p).collect::<Vec<_>>(), along);
            g.face(b.wall, &profile.iter().map(|p| back + *p).collect::<Vec<_>>(), -along);
        }
        Kind::Radar => {
            // Radome on a square tower.
            let top = b.h - 9.0;
            g.block(b.wall, b.wall, &rect(c, d, 6.0, 6.0), 0.0, top);
            let rings = [(4.6, 0.0), (5.6, 2.5), (5.0, 5.5), (3.2, 7.8)];
            for w in rings.windows(2) {
                let (lo, hi) = (
                    ring(c + Vec3::Y * (top + w[0].1), w[0].0, 10, 0.0),
                    ring(c + Vec3::Y * (top + w[1].1), w[1].0, 10, 0.0),
                );
                for i in 0..10 {
                    let j = (i + 1) % 10;
                    let out = (lo[i] + lo[j] + hi[i] + hi[j]) * 0.25 - (c + Vec3::Y * (top + 4.0));
                    g.face(b.roof_colour, &[lo[i], lo[j], hi[j], hi[i]], out);
                }
            }
            g.spire(b.roof_colour, &ring(c, 3.2, 10, 0.0), top + 7.8, c + Vec3::Y * b.h);
        }
        Kind::Windsock => {
            let top = c + Vec3::Y * b.h;
            g.line(STEEL, c, top);
            // Cone hanging half-inflated along `dir`.
            let across = Vec3::new(-d.y, 0.0, d.x);
            let rim: Vec<Vec3> = (0..6)
                .map(|i| {
                    let a = i as f32 / 6.0 * TAU;
                    top + across * (a.cos() * 0.7) + Vec3::Y * (a.sin() * 0.7 - 0.2)
                })
                .collect();
            let tip = top + along * 5.0 - Vec3::Y * 1.6;
            for i in 0..6 {
                let (p, q) = (rim[i], rim[(i + 1) % 6]);
                // Seen from inside and outside.
                g.face(b.wall, &[p, q, tip], (p + q) * 0.5 - top);
                g.face(b.wall, &[p, q, tip], top - (p + q) * 0.5);
            }
        }
        Kind::Sign => {
            let foot = rect(c, d, b.l, b.w);
            g.block(b.wall, b.roof_colour, &foot, 0.4, b.h);
            g.face(
                b.roof_colour,
                &foot.iter().map(|p| *p + Vec3::Y * 0.4).collect::<Vec<_>>(),
                -Vec3::Y,
            );
        }
        _ => variety::mesh(b, c, d, false, g),
    }
}

/// Buildings whose walls show rows of windows (`geom::WINDOWS`): the blocks of flats and the
/// towers, several storeys of rooms.
fn lit_walls(b: &Building) -> bool {
    matches!(b.kind, Kind::Apartment | Kind::Tower) && b.h >= 6.0
}

/// A building's walls from `y0` to `y1`: with windows (`lit_walls`), a house's few windows,
/// or plain.
fn walls(b: &Building, c: u8, foot: &[Vec3], y0: f32, y1: f32, g: &mut Geom) {
    if lit_walls(b) {
        g.window_walls(c, foot, y0, y1);
    } else if b.kind == Kind::House {
        g.house_walls(c, foot, y0, y1);
    } else {
        g.walls(c, foot, y0, y1);
    }
}

/// Houses, sheds and barns: the town tier thins them first.
fn small(b: &Building) -> bool {
    matches!(b.kind, Kind::House | Kind::Shed | Kind::Barn)
}

/// A building of the town tier: its outline as a box (a gabled roof for the pitched ones),
/// towers and tanks as prisms, masts as lines; small sheds, windsocks and signs left out.
fn low_building(b: &Building, look: Option<Look>, f: &Frame, g: &mut Geom) {
    let c = f.at(b.p, 0.0);
    let d = dir2(b.dir);
    if b.kind == Kind::Tower {
        tower_mesh(b, c, d, g);
        return;
    }
    let foot = rect(c, d, b.l, b.w);
    match b.kind {
        // (Landmarks: as near.)
        Kind::Church if look.is_some_and(|l| variety::church(b, l, c, d, g)) => {}
        Kind::House | Kind::Apartment | Kind::Shed | Kind::Barn | Kind::Church | Kind::Tower => {
            if b.l * b.w < 30.0 {
                return;
            }
            match b.roof {
                Roof::Flat if lit_walls(b) || b.kind == Kind::House => {
                    walls(b, wall_colour(b), &foot, 0.0, b.h, g);
                    g.cap(b.roof_colour, &foot, b.h);
                }
                Roof::Flat => g.block(wall_colour(b), b.roof_colour, &foot, 0.0, b.h),
                Roof::Gable | Roof::Hip => {
                    let rise = match b.kind {
                        Kind::Shed => b.w * 0.18,
                        Kind::Church => b.w * 0.6,
                        _ => b.w * 0.42,
                    };
                    walls(b, b.wall, &foot, 0.0, b.h, g);
                    g.gable(b.wall, b.roof_colour, &foot, b.h, rise);
                }
            }
            if b.kind == Kind::Church {
                let t = c - Vec3::new(d.x, 0.0, d.y) * (b.l * 0.5 + 3.2);
                let tower = rect(t, d, 6.5, 6.5);
                let th = b.h * 2.4;
                g.walls(b.wall, &tower, 0.0, th);
                g.spire(b.roof_colour, &tower, th, t + Vec3::Y * (th + 11.0));
            }
        }
        Kind::Ruin => g.block(SOOT, RUBBLE, &foot, 0.0, b.h * 0.4),
        Kind::Silo | Kind::Tank => {
            g.block(b.wall, b.roof_colour, &ring(c, b.l * 0.5, 6, 0.0), 0.0, b.h)
        }
        Kind::Chimney => {
            g.walls(b.wall, &ring(c, 2.4, 4, 0.0), 0.0, b.h);
        }
        Kind::WaterTower => {
            g.block(b.wall, b.roof_colour, &ring(c, 4.5, 6, 0.0), b.h - 7.0, b.h);
            g.line(b.wall, c, c + Vec3::Y * (b.h - 7.0));
        }
        Kind::Mast => {
            g.line(STEEL, c, c + Vec3::Y * b.h);
        }
        Kind::Shelter => g.block(b.wall, b.wall, &foot, 0.0, b.h * 0.8),
        Kind::Radar => {
            g.walls(b.wall, &rect(c, d, 6.0, 6.0), 0.0, b.h - 9.0);
            g.spire(b.roof_colour, &ring(c, 5.0, 6, 0.0), b.h - 9.0, c + Vec3::Y * b.h);
        }
        Kind::Windsock | Kind::Sign => {}
        _ => variety::mesh(b, c, d, true, g),
    }
}

/// Wall colour of burnt-out walls and of the inside faces of ruins.
const SOOT: u8 = 0xEB;
const RUBBLE: u8 = 0xE8;

/// A gutted building: wall panels broken off at random heights with gaps blown in them, soot
/// grey inside, a floor slab hanging down here and there, rubble mounds in the shell.
fn ruin(b: &Building, c: Vec3, d: Vec2, rng: &mut Rng, g: &mut Geom) {
    let along = Vec3::new(d.x, 0.0, d.y);
    let across = Vec3::new(-d.y, 0.0, d.x);
    let foot = rect(c, d, b.l, b.w);
    // How much still stands: one end usually more than the other.
    let (s0, s1) = (rng.range(0.15, 1.0) as f32, rng.range(0.1, 0.8) as f32);
    let wall = if rng.chance(0.3) { SOOT } else { b.wall };
    let panel = if b.h > 8.0 { 4.0 } else { 3.0 };
    for i in 0..4 {
        let (p, q) = (foot[i], foot[(i + 1) % 4]);
        let len = p.distance(q);
        let n = (len / panel).ceil().max(1.0) as usize;
        let out = (p + q) * 0.5 - c;
        let out = Vec3::new(out.x, 0.0, out.z).normalize_or_zero();
        let mut prev = b.h * rng.range(0.2, 1.0) as f32;
        for k in 0..n {
            let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (a, e) = (p.lerp(q, t0), p.lerp(q, t1));
            // Standing share along the building's length.
            let x = ((e - c).dot(along) / b.l + 0.5).clamp(0.0, 1.0);
            let stand = s0 + (s1 - s0) * x;
            let h = (b.h * stand * rng.range(0.4, 1.1) as f32).clamp(0.6, b.h);
            if rng.chance(0.15) {
                prev = 0.6;
                continue;
            }
            let (h0, h1) = (prev.min(h + 2.0), h);
            prev = h1;
            g.face(wall, &[a, e, e + Vec3::Y * h1, a + Vec3::Y * h0], out);
            let inset = -out * 0.3;
            g.face(
                SOOT,
                &[a + inset, e + inset, e + inset + Vec3::Y * h1, a + inset + Vec3::Y * h0],
                -out,
            );
        }
    }
    // A slab hanging from a floor that still stands.
    if b.h > 8.0 && rng.chance(0.6) {
        let y = 3.0 * (rng.range(1.0, (b.h * s0 / 3.0).max(1.5) as f64)).floor() as f32;
        let x0 = rng.range(-0.45, 0.1) as f32 * b.l;
        let x1 = x0 + rng.range(0.15, 0.35) as f32 * b.l;
        let drop = rng.range(1.5, 5.0) as f32;
        let at = |x: f32, s: f32, dy: f32| {
            c + along * x + across * s * (b.w * 0.5 - 0.4) + Vec3::Y * (y - dy)
        };
        let pts =
            [at(x0, -1.0, 0.0), at(x1, -1.0, drop), at(x1, 1.0, drop * 0.4), at(x0, 1.0, 0.0)];
        g.face(0xE6, &pts, Vec3::Y);
        g.face(SOOT, &pts, -Vec3::Y);
    }
    // Rubble inside and spilling out.
    let mounds = 2 + (b.l / 25.0) as usize;
    for _ in 0..mounds {
        let p = c
            + along * rng.range(-0.5, 0.5) as f32 * b.l
            + across * rng.range(-0.7, 0.7) as f32 * b.w;
        let r = rng.range(2.5, 6.0) as f32 + b.w * 0.15;
        let h = (b.h * (1.0 - s0.min(s1)) * 0.25 + rng.range(0.8, 2.5) as f32).min(r * 0.9);
        g.spire(
            rng.pick(&[RUBBLE, 0xE7, 0xE9, 0xEA]),
            &ring(p, r, 5, rng.range(0.0, 6.3) as f32),
            0.0,
            p + Vec3::Y * h,
        );
    }
}

/// Building lights without geometry, shared by the city light tier and complete airfields.
fn building_lights(b: &Building, f: &Frame, g: &mut Geom) {
    let c = f.at(b.p, 0.0);
    match b.kind {
        Kind::House | Kind::Apartment | Kind::Tower => {
            if b.kind == Kind::Tower && b.h > 60.0 {
                g.lamp(BEACON, c + Vec3::Y * (b.h + 1.0));
            }
            windows(b, c, dir2(b.dir), &mut Rng::new(b.seed), g);
        }
        Kind::GasStation => g.lamp(LAMP, c + Vec3::Y * 5.6),
        Kind::Chimney => g.lamp(BEACON, c + Vec3::Y * (b.h + 0.5)),
        Kind::Mast => {
            g.lamp(BEACON, c + Vec3::Y * (b.h + 0.5));
            g.lamp(BEACON, c + Vec3::Y * (b.h * 0.5));
        }
        Kind::Radar => g.lamp(BEACON, c + Vec3::Y * (b.h + 0.3)),
        Kind::Windsock => g.lamp(BEACON, c + Vec3::Y * (b.h + 0.4)),
        _ => {}
    }
}

/// Lit windows at night on the long sides.
fn windows(b: &Building, c: Vec3, d: Vec2, rng: &mut Rng, g: &mut Geom) {
    let n = match b.kind {
        Kind::Apartment => rng.range(1.0, 7.0) as i32,
        Kind::Tower => rng.range(2.0, 10.0) as i32,
        Kind::House if rng.chance(0.45) => 1,
        _ => 0,
    };
    let along = Vec3::new(d.x, 0.0, d.y);
    let across = Vec3::new(-d.y, 0.0, d.x);
    let floors = (b.h / 3.0).floor().max(1.0);
    for _ in 0..n {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let floor = (rng.f() * floors as f64).floor() as f32;
        let x = rng.range(-0.4, 0.4) as f32 * b.l;
        g.lamp(
            WINDOW,
            c + along * x + across * side * (b.w * 0.5 + 0.15) + Vec3::Y * (floor * 3.0 + 1.6),
        );
    }
}

/// Lattice tower: legs through the given (height, half width) sections, rings and bracing.
fn lattice(g: &mut Geom, c: Vec3, along: Vec3, sections: &[(f32, f32)], legs: usize, steps: usize) {
    let corners = |y: f32, hw: f32| -> Vec<Vec3> {
        let phase = along.z.atan2(along.x);
        (0..legs)
            .map(|i| {
                let a = phase
                    + TAU / 8.0 * if legs == 4 { 1.0 } else { 0.0 }
                    + i as f32 * TAU / legs as f32;
                c + Vec3::new(a.cos(), 0.0, a.sin())
                    * hw
                    * if legs == 4 { std::f32::consts::SQRT_2 } else { 1.0 }
                    + Vec3::Y * y
            })
            .collect()
    };
    for w in sections.windows(2) {
        let ((y0, h0), (y1, h1)) = (w[0], w[1]);
        let n = steps.max(1);
        let mut prev = corners(y0, h0);
        for s in 1..=n {
            let t = s as f32 / n as f32;
            let cur = corners(y0 + (y1 - y0) * t, h0 + (h1 - h0) * t);
            for i in 0..legs {
                let j = (i + 1) % legs;
                g.line(STEEL, prev[i], cur[i]);
                g.line(STEEL, cur[i], cur[j]);
                g.line(STEEL, prev[i], cur[j]);
            }
            prev = cur;
        }
    }
}

/// Conductor attachment points of a pylon (relative, `across` = horizontal unit across the line).
pub(super) fn conductors(big: bool, across: Vec3) -> Vec<Vec3> {
    if big {
        vec![
            across * -8.5 + Vec3::Y * 23.0,
            across * 8.5 + Vec3::Y * 23.0,
            across * -5.5 + Vec3::Y * 29.0,
            across * 5.5 + Vec3::Y * 29.0,
        ]
    } else {
        vec![across * -1.1 + Vec3::Y * 8.6, across * 1.1 + Vec3::Y * 8.6]
    }
}

/// Pylons and wires; `low`: the transmission lines' pylons as single lines, their wires
/// straight, no pole lines.
fn power(net: &Network, f: &Frame, g: &mut Geom, low: bool) {
    let (min, max) = (f.min, f.max());
    for id in net.pylon_index.around(min, max) {
        let (li, k) = net.pylons[id as usize];
        let line = &net.lines[li as usize];
        let k = k as usize;
        let p = line.pylons[k];
        if !f.contains(p) {
            continue;
        }
        let dir_at = |k: usize| line_dir(line, k);
        let dir = dir_at(k);
        let across = dir3(dir.perp());
        let c = f.at(p, 0.0);
        if low {
            if line.big {
                g.line(STEEL, c, c + Vec3::Y * 31.0);
                if let Some(&q) = line.pylons.get(k + 1) {
                    g.line(STEEL, c + Vec3::Y * 29.0, f.at(q, 29.0));
                }
            }
            continue;
        }
        if line.big {
            lattice(g, c, dir3(dir), &[(0.0, 4.0), (15.0, 1.6), (31.0, 0.8)], 4, 3);
            for (y, w) in [(23.0, 9.0), (29.0, 6.0)] {
                let base = c + Vec3::Y * y;
                g.line(STEEL, base - across * w, base + across * w);
                g.line(STEEL, base - across * w, base + Vec3::Y * 2.0);
                g.line(STEEL, base + across * w, base + Vec3::Y * 2.0);
            }
        } else {
            g.line(WOOD, c, c + Vec3::Y * 9.0);
            g.line(WOOD, c + across * -1.3 + Vec3::Y * 8.6, c + across * 1.3 + Vec3::Y * 8.6);
        }
        if k + 1 < line.pylons.len() {
            let q = line.pylons[k + 1];
            let cq = f.at(q, 0.0);
            let aq = dir3(dir_at(k + 1).perp());
            let span = p.distance(q) as f32;
            let sag = sag(line.big, span);
            for (pa, pb) in conductors(line.big, across).into_iter().zip(conductors(line.big, aq)) {
                let (a, b) = (c + pa, cq + pb);
                let n = if line.big { 6 } else { 2 };
                let pt = |i: usize| {
                    let t = i as f32 / n as f32;
                    a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t)
                };
                for i in 0..n {
                    g.line(WIRE, pt(i), pt(i + 1));
                }
            }
        }
    }
}

/// Unit ground direction of a power line at its pylon `k`.
pub(super) fn line_dir(line: &PowerLine, k: usize) -> DVec2 {
    let a = line.pylons[k.saturating_sub(1)];
    let b = line.pylons[(k + 1).min(line.pylons.len() - 1)];
    (b - a).normalize_or_zero()
}

/// How far a wire sags at mid-span (metres).
pub(super) fn sag(big: bool, span: f32) -> f32 {
    if big { span * 0.025 } else { 0.5 }
}

/// The tree or bush growing in tree grid cell (`gx`, `gy`), if one does: where, whether it is
/// a bush, and the cell's random numbers to draw it with.
fn tree_in_cell(sc: &Scenery, style: &Style, gx: i64, gy: i64) -> Option<(DVec2, bool, Rng)> {
    let seed = style.seed;
    let mut rng = Rng::new(hash(seed, gx, gy, 9));
    let p = DVec2::new(
        (gx as f64 + rng.range(0.1, 0.9)) * TREE_GRID,
        (gy as f64 + rng.range(0.1, 0.9)) * TREE_GRID,
    );
    // The theater's own woods are dense, elsewhere the noise decides.
    let wood = sc.ground.is_forest(p, 3.0);
    let cover = noise(seed, p, 1600.0);
    let forest = if wood { 1.0 } else { ((cover - style.forest) / 0.1).clamp(0.0, 1.0) };
    let roll = rng.f();
    let in_town = sc.net.town_at(p, 0.95).is_some();
    // Meadows: lone trees and copses.
    let meadow =
        !wood && style.farmland.is_some_and(|land| land_at(style, land, p) == Land::Meadow);
    let copse = meadow && noise(seed ^ 0xC0B5E, p, 90.0) > 0.66;
    let (tree, bush) = if in_town {
        (roll < 0.05, false)
    } else if meadow {
        (roll < forest * 0.85 || roll > 0.98 || (copse && roll < 0.7), (0.96..0.98).contains(&roll))
    } else {
        (roll < forest * 0.85 || roll > 0.995, forest > 0.0 && forest < 0.5 && roll > 0.97)
    };
    if !tree && !bush {
        return None;
    }
    if !(wood || sc.ground.is_free(p, 3.0))
        || sc.cleared(p)
        || !sc.net.road_clear(p, 4.0)
        || !sc.net.building_clear(p, 3.0)
        || (!wood && style.farmland.is_some_and(|land| in_field(sc, land, seed, p)))
    {
        return None;
    }
    Some((p, bush, rng))
}

/// What grows in a tree grid cell.
enum Grows {
    /// A bush of this radius.
    Bush(f32),
    /// A tree: its kind, height and turn.
    Tree(Tree, f32, f32),
}

/// The tree or bush in tree grid cell (`gx`, `gy`), if one grows there: where, what, and the
/// cell's random numbers left to draw it with.
fn grid_tree(sc: &Scenery, style: &Style, gx: i64, gy: i64) -> Option<(DVec2, Grows, Rng)> {
    let (p, bush, mut rng) = tree_in_cell(sc, style, gx, gy)?;
    let grows = if bush {
        Grows::Bush(rng.range(1.5, 3.0) as f32)
    } else {
        let h = rng.range(8.0, 18.0) as f32;
        let phase = rng.range(0.0, 6.3) as f32;
        Grows::Tree(style.tree(&mut rng), h, phase)
    };
    Some((p, grows, rng))
}

/// A tree or bush (of the tree grid) within `r` metres of `p`.
pub(super) fn tree_near(sc: &Scenery, p: DVec2, r: f64) -> bool {
    let Some(style) = &sc.style else { return false };
    let (lo, hi) = ((p - r) / TREE_GRID, (p + r) / TREE_GRID);
    let cells = (lo.y.floor() as i64..=hi.y.floor() as i64)
        .flat_map(|gy| (lo.x.floor() as i64..=hi.x.floor() as i64).map(move |gx| (gx, gy)));
    cells.filter_map(|(gx, gy)| tree_in_cell(sc, style, gx, gy)).any(|(q, ..)| q.distance(p) < r)
}

/// The distant tier draws this tree (`share` of them, by position: a smaller share keeps a
/// subset of a larger one's).
fn distant_keeps(seed: u64, p: DVec2, share: f64) -> bool {
    hash(seed ^ 0xD157, p.x as i64, p.y as i64, 3) % 1000 < (share * 1000.0) as u64
}

/// The trees of a block; `share`: the distant tier's share of them.
fn trees(sc: &Scenery, f: &Frame, g: &mut Geom, lod: TreeLod, share: f64) {
    let Some(style) = &sc.style else { return };
    let n = (f.size / TREE_GRID) as i64;
    let (gx0, gy0) = ((f.min.x / TREE_GRID) as i64, (f.min.y / TREE_GRID) as i64);
    let far = lod != TreeLod::Near;
    for j in 0..n {
        for i in 0..n {
            let Some((p, grows, mut rng)) = grid_tree(sc, style, gx0 + i, gy0 + j) else {
                continue;
            };
            if lod == TreeLod::Distant && !distant_keeps(style.seed, p, share) {
                continue;
            }
            let c = f.at(p, 0.0);
            match grows {
                Grows::Bush(_) if far => {}
                Grows::Bush(s) => g.spire(
                    0xAC,
                    &ring(c, s, 5, rng.range(0.0, 6.3) as f32),
                    0.0,
                    c + Vec3::Y * s * 1.2,
                ),
                Grows::Tree(kind, h, phase) => tree_at(g, &mut rng, kind, c, h, phase, lod, share),
            }
        }
    }
    if let Some(land) = style.farmland {
        belt_trees(sc, land, f, g, lod, share);
    }
}

/// Two staggered rows of trees along the shelterbelts crossing a block.
fn belt_trees(sc: &Scenery, land: &Farmland, f: &Frame, g: &mut Geom, lod: TreeLod, share: f64) {
    let seed = sc.style.as_ref().map_or(0, |s| s.seed);
    belt_tree_list(sc, land, f.min, f.max(), |p, kind, h, phase, rng| {
        if lod != TreeLod::Distant || distant_keeps(seed, p, share) {
            tree_at(g, rng, kind, f.at(p, 0.0), h, phase, lod, share);
        }
    });
}

/// The shelterbelt trees standing in [`min`, `max`): where, their kind, height and turn, and
/// the random numbers to draw them with.
fn belt_tree_list(
    sc: &Scenery,
    land: &Farmland,
    min: DVec2,
    max: DVec2,
    mut visit: impl FnMut(DVec2, Tree, f32, f32, &mut Rng),
) {
    let Some(style) = &sc.style else { return };
    let inside = |p: DVec2| p.x >= min.x && p.y >= min.y && p.x < max.x && p.y < max.y;
    let m = DVec2::splat(land.section);
    for (sx, sy) in fields::sections(land, min - m, max) {
        if section_land(style, land, sx, sy) == Land::Woods {
            continue;
        }
        for (a, b) in fields::belts(land, style.seed, sx, sy) {
            // Only the part of the belt in the box.
            let (lo, hi) = (a.max(min - 10.0), b.min(max + 10.0));
            if lo.x > hi.x || lo.y > hi.y || belt_rect(sc, land, a, b).is_none() {
                continue;
            }
            let dir = (b - a).normalize();
            let side = dir.perp();
            let (s0, s1) = ((lo - a).dot(dir), (hi - a).dot(dir));
            let mut k = (s0 / 8.0).ceil();
            while k * 8.0 < s1 {
                for row in [-1.0, 1.0] {
                    let mut rng = Rng::new(hash(
                        style.seed,
                        (a.x + k * 8.0 * dir.x) as i64,
                        (a.y + k * 8.0 * dir.y) as i64,
                        row as i64 + 20,
                    ));
                    let p = a
                        + dir * (k * 8.0 + row * 2.0 + rng.range(-1.5, 1.5))
                        + side * row * rng.range(2.0, 4.5);
                    if !inside(p) || rng.chance(0.08) || !sc.net.road_clear(p, 4.0) || sc.cleared(p)
                    {
                        continue;
                    }
                    let kind = if rng.chance(0.9) { Tree::Broadleaf } else { Tree::Conifer };
                    let (h, phase) = (rng.range(9.0, 20.0) as f32, rng.range(0.0, 6.3) as f32);
                    visit(p, kind, h, phase, &mut rng);
                }
                k += 1.0;
            }
        }
    }
}

/// The trees within `r` metres of `p` (and their crowns' reach): where, the crown's radius and
/// the height (metres). Not the bushes.
pub(super) fn trees_near(sc: &Scenery, p: DVec2, r: f64, mut visit: impl FnMut(DVec2, f32, f32)) {
    let Some(style) = &sc.style else { return };
    let r = r + 8.0;
    let (lo, hi) = ((p - r) / TREE_GRID, (p + r) / TREE_GRID);
    for gy in lo.y.floor() as i64..=hi.y.floor() as i64 {
        for gx in lo.x.floor() as i64..=hi.x.floor() as i64 {
            if let Some((q, Grows::Tree(kind, h, _), _)) = grid_tree(sc, style, gx, gy) {
                visit(q, crown(kind, h), h);
            }
        }
    }
    if let Some(land) = style.farmland {
        belt_tree_list(sc, land, p - r, p + r, |q, kind, h, _, _| visit(q, crown(kind, h), h));
    }
}

/// Radius of a tree's crown (`tree_at`'s near shape).
fn crown(kind: Tree, h: f32) -> f32 {
    h * match kind {
        Tree::Conifer => 0.27,
        Tree::Broadleaf => 0.33,
        Tree::Palm => 0.38,
    }
}

/// One tree of height `h` at ground point `c`, turned by `phase`; `share`: the distant tier's
/// share of the trees.
#[allow(clippy::too_many_arguments)]
fn tree_at(
    g: &mut Geom,
    rng: &mut Rng,
    kind: Tree,
    c: Vec3,
    h: f32,
    phase: f32,
    lod: TreeLod,
    share: f64,
) {
    let far = lod != TreeLod::Near;
    // The distant tier's fewer trees cover as much ground (up to twice as wide).
    let w = if lod == TreeLod::Distant { (1.0 / share).sqrt().min(2.0) as f32 } else { 1.0 };
    if lod == TreeLod::Distant {
        return cross_tree(g, rng, kind, c, h, phase, w);
    }
    match kind {
        Tree::Conifer if far => {
            let col = rng.pick(&[0xAD, 0xAE]);
            g.spire(col, &ring(c, h * 0.26 * w, 3, phase), h * 0.08, c + Vec3::Y * h);
        }
        Tree::Broadleaf if far => {
            let col = rng.pick(&[0xAB, 0xAC, 0xAD]);
            let crown = ring(c, h * 0.33 * w, 3, phase);
            g.spire(col, &crown, h * 0.58, c + Vec3::Y * h);
            g.spire(col, &crown, h * 0.58, c + Vec3::Y * h * 0.28);
        }
        Tree::Palm if far => {
            let crown = ring(c, h * 0.3 * w, 3, phase);
            g.spire(0xA8, &crown, h * 0.9, c + Vec3::Y * h * 1.02);
            g.spire(0xA8, &crown, h * 0.9, c + Vec3::Y * h * 0.7);
        }
        Tree::Conifer => {
            let col = rng.pick(&[0xAD, 0xAE]);
            g.spire(col, &ring(c, h * 0.27, 5, phase), h * 0.08, c + Vec3::Y * h * 0.72);
            g.spire(col, &ring(c, h * 0.19, 5, phase + 0.6), h * 0.45, c + Vec3::Y * h);
        }
        Tree::Broadleaf => {
            let col = rng.pick(&[0xAB, 0xAC, 0xAD]);
            let crown = ring(c, h * 0.33, 6, phase);
            let mid = h * 0.58;
            g.walls(0xCD, &ring(c, 0.35, 3, phase), 0.0, h * 0.35);
            g.spire(col, &crown, mid, c + Vec3::Y * h);
            g.spire(col, &crown, mid, c + Vec3::Y * h * 0.28);
        }
        Tree::Palm => {
            let lean =
                Vec3::new(rng.range(-1.0, 1.0) as f32, 0.0, rng.range(-1.0, 1.0) as f32) * h * 0.08;
            let top = c + lean + Vec3::Y * h;
            let base = ring(c, 0.35, 3, phase);
            for k in 0..3 {
                let (a, b) = (base[k], base[(k + 1) % 3]);
                let out = (a + b) * 0.5 - c;
                g.face(0xCC, &[a, b, top + (b - c) * 0.5, top + (a - c) * 0.5], out);
            }
            for k in 0..6 {
                let a = phase + k as f32 * TAU / 6.0;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let tip = top + d * h * 0.38 - Vec3::Y * h * 0.18;
                let side = Vec3::new(-d.z, 0.0, d.x) * h * 0.06;
                let mid = top + d * h * 0.2 + Vec3::Y * 0.4;
                // Fronds are seen from above and below.
                g.face(0xA8, &[top, mid + side, tip], Vec3::Y);
                g.face(0xA8, &[top, mid + side, tip], -Vec3::Y);
                g.face(0xA8, &[top, tip, mid - side], Vec3::Y);
                g.face(0xA8, &[top, tip, mid - side], -Vec3::Y);
            }
        }
    }
}

/// A distant tree as two crossed vertical silhouettes (`w` times as wide): each plane is drawn
/// from both sides (back faces are culled), so the tree keeps its outline from every
/// direction, half of it lit and half in shade like the near shapes.
fn cross_tree(g: &mut Geom, rng: &mut Rng, kind: Tree, c: Vec3, h: f32, phase: f32, w: f32) {
    // The outline in a plane: (across, up) in metres, a convex polygon.
    let (col, outline): (u8, &[(f32, f32)]) = match kind {
        Tree::Conifer => {
            let r = h * 0.27 * w;
            (rng.pick(&[0xAD, 0xAE]), &[(-r, h * 0.06), (r, h * 0.06), (0.0, h)])
        }
        Tree::Broadleaf => {
            let r = h * 0.33 * w;
            let col = rng.pick(&[0xAB, 0xAC, 0xAD]);
            (
                col,
                &[
                    (-r * 0.35, h * 0.22),
                    (r * 0.35, h * 0.22),
                    (r, h * 0.5),
                    (r * 0.75, h * 0.85),
                    (0.0, h),
                    (-r * 0.75, h * 0.85),
                    (-r, h * 0.5),
                ],
            )
        }
        Tree::Palm => {
            let r = h * 0.38 * w;
            (0xA8, &[(-r, h * 0.82), (0.0, h * 0.7), (r, h * 0.82), (0.0, h * 1.05)])
        }
    };
    // Palms keep a trunk: a thin wedge in each plane.
    let trunk = kind == Tree::Palm;
    for k in 0..2 {
        let a = phase + k as f32 * std::f32::consts::FRAC_PI_2;
        let across = Vec3::new(a.cos(), 0.0, a.sin());
        let out = Vec3::new(-across.z, 0.0, across.x);
        let pts: Vec<Vec3> = outline.iter().map(|&(x, y)| c + across * x + Vec3::Y * y).collect();
        g.face(col, &pts, out);
        g.face(col, &pts, -out);
        if trunk {
            let t = [c - across * 0.5, c + across * 0.5, c + Vec3::Y * h * 0.8];
            g.face(0xCC, &t, out);
            g.face(0xCC, &t, -out);
        }
    }
}
