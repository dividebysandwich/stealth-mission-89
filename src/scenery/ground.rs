//! Where scenery may go, from the theater's own tile objects: the flat ground overlays (water,
//! fields, concrete, woods) decide land and water by painter's order, the
//! footprints of raised geometry (mountains, buildings, airbases, targets) are kept clear, and
//! the flat road lines of the coarse levels are picked up as highways. Overlays in a node named
//! `..._forest` (the remake's own theaters) are woods, which the scenery fills with trees.

use std::collections::HashMap;

use bevy::gltf::{Gltf, GltfMaterial, GltfNode};
use bevy::math::DVec2;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use stealth_formats::terrain::LEVEL_UNIT;
use stealth_sim::relief;

use crate::models::ModelAssets;
use crate::palette::{VgaPalette, index_from_name};
use crate::world::{ShapeHandles, Theater, WU};

use super::projection;

/// Bucket size of the spatial indexes (metres).
pub const CELL: f64 = 500.0;
/// Clearance around raised tile geometry and concrete (metres).
const RAISED_MARGIN: f32 = 25.0;
const SOLID_MARGIN: f32 = 45.0;
/// Sizes of raised tile objects (metres, with their clearance) the hills keep flat ground for;
/// concrete from the smallest up.
const FLAT_SIZE: std::ops::Range<f32> = 250.0..1500.0;

/// Ids of items overlapping each `CELL` square (ground positions in metres, x east, y north).
#[derive(Default)]
pub struct Index(HashMap<(i32, i32), Vec<u32>>);

impl Index {
    fn cell(p: DVec2) -> (i32, i32) {
        ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
    }

    pub fn insert(&mut self, min: DVec2, max: DVec2, id: u32) {
        let (a, b) = (Self::cell(min), Self::cell(max));
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                self.0.entry((x, y)).or_default().push(id);
            }
        }
    }

    pub fn at(&self, p: DVec2) -> &[u32] {
        self.0.get(&Self::cell(p)).map_or(&[], Vec::as_slice)
    }

    /// Ids in the cells overlapping a rectangle (an id may repeat).
    pub fn around(&self, min: DVec2, max: DVec2) -> impl Iterator<Item = u32> + '_ {
        let (a, b) = (Self::cell(min), Self::cell(max));
        (a.1..=b.1)
            .flat_map(move |y| (a.0..=b.0).map(move |x| (x, y)))
            .flat_map(|c| self.0.get(&c).into_iter().flatten().copied())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Surface {
    /// Blue overlays: the sea (OR with the sky bands, byte 49) and lakes (AND with the ground
    /// gradient into the blue 0x60 ramp, byte 57).
    Water,
    /// Other overlays mixed with the ground gradient.
    Land,
    /// Solid colour (runways, concrete, ...).
    Solid,
    /// Woods: no buildings, dense trees.
    Forest,
}

/// The surface a colour word gives a flat polygon (None: invisible), judged by the colour it
/// shows over the middle of the ground gradient in the day palette.
fn surface(word: u16, day: &VgaPalette) -> Option<Surface> {
    let lo = (word & 0xFF) as u8;
    let (shown, mixed) = match word >> 8 {
        0xFB => return None,
        0xFD => (0x78 | lo, true),
        0xFE => (0x78 & lo, true),
        _ => (lo, false),
    };
    let [r, g, b] = day.colors[shown as usize].map(i32::from);
    Some(if b > r + 8 && b > g + 8 {
        Surface::Water
    } else if mixed {
        Surface::Land
    } else {
        Surface::Solid
    })
}

struct FlatTri {
    p: [Vec2; 3],
    /// Painter's order: coarse levels first, then the cell's list order.
    order: u32,
    /// Its drawing key (`projection`).
    key: u32,
    surface: Surface,
    /// Model colour.
    colour: u8,
    /// Its height in its model (metres, the painter's order lift among the model's overlays).
    y: f32,
    /// Only its object draws it, the hills don't (`ShapeGeom::own_pad`).
    own: bool,
}

/// A flat ground polygon of the theater (metres), its drawing key, model colour and height in
/// its model (metres).
pub struct Overlay {
    pub p: [Vec2; 3],
    /// Its drawing key (`projection`): the same as on level ground.
    pub key: u32,
    pub colour: u8,
    pub y: f32,
}

impl FlatTri {
    /// Whether the triangle overlaps an axis-aligned rectangle (separating axes).
    fn overlaps(&self, lo: Vec2, hi: Vec2) -> bool {
        let [a, b, c] = self.p;
        if a.x.max(b.x).max(c.x) < lo.x
            || a.x.min(b.x).min(c.x) > hi.x
            || a.y.max(b.y).max(c.y) < lo.y
            || a.y.min(b.y).min(c.y) > hi.y
        {
            return false;
        }
        let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let n = (q - p).perp();
            let tri = [a, b, c].map(|v| n.dot(v));
            let (tmin, tmax) = (tri[0].min(tri[1]).min(tri[2]), tri[0].max(tri[1]).max(tri[2]));
            let box_ = corners.map(|v| n.dot(v));
            let (bmin, bmax) = (
                box_[0].min(box_[1]).min(box_[2]).min(box_[3]),
                box_[0].max(box_[1]).max(box_[2]).max(box_[3]),
            );
            if bmax < tmin || bmin > tmax {
                return false;
            }
        }
        true
    }

    fn contains(&self, q: Vec2) -> bool {
        let [a, b, c] = self.p;
        let s = |p: Vec2, q0: Vec2, q1: Vec2| (q0 - p).perp_dot(q1 - p);
        let (d0, d1, d2) = (s(q, a, b), s(q, b, c), s(q, c, a));
        !((d0 < 0.0 || d1 < 0.0 || d2 < 0.0) && (d0 > 0.0 || d1 > 0.0 || d2 > 0.0))
    }
}

/// Geometry of one tile shape that matters here, in model units (x east, y north).
#[derive(Default)]
struct ShapeGeom {
    /// Flat polygons: corners, surface, model colour, height (model units), and whether a
    /// runway's marking.
    flat: Vec<([Vec2; 3], Surface, u8, f32, bool)>,
    /// The polygons' painter's rank (`projection::ranks`), by kind.
    ranks: Vec<u32>,
    /// A runway: the palette colours of its surfaces drawn in the runway layer
    /// (`models::GroundDecl`), none for other objects; its markings use the runway marking layer.
    runway: Vec<u8>,
    /// An apron its model puts over the runways (`models::GroundDecl::above_runways`).
    above_runways: bool,
    /// A SAM site's: its object brings its own walls and pad, which are another system's in many
    /// a mission (`sam_models::swaps`), so the hills must not show this model's.
    own_pad: bool,
    /// Footprint of the raised geometry.
    raised: Option<Rect>,
    /// Flat lines in the road greys.
    lines: Vec<(Vec2, Vec2)>,
    /// Flat lines in water colours (the classic theaters' rivers).
    water_lines: Vec<(Vec2, Vec2)>,
    /// Runway strips: long, narrow concrete rectangles.
    runways: Vec<Rect>,
    /// The raised triangles (x east, y north, z up).
    solid: Vec<[Vec3; 3]>,
}

/// A runway of the theater (metres, axis-aligned).
#[derive(Clone, Copy, Debug)]
pub struct Runway {
    pub c: DVec2,
    /// Unit direction along the runway.
    pub axis: DVec2,
    pub half_len: f64,
    pub half_width: f64,
}

/// A tile object of the theater as the ground sees it: its level, its place in its cell's list,
/// its shape, and where and at what scale it stands (metres).
struct Placed {
    lod: usize,
    k: usize,
    shape: u8,
    origin: Vec2,
    scale: f32,
}

/// What the ground is built from: the theater's tile objects and the geometry of their shapes,
/// taken from the theater and its loaded models (the build needs neither, so it can run on
/// another thread).
pub struct GroundSource {
    shapes: HashMap<u8, ShapeGeom>,
    objects: Vec<Placed>,
}

impl GroundSource {
    pub fn gather(
        theater: &Theater,
        handles: &ShapeHandles,
        assets: &ModelAssets,
        files: &HashMap<String, Handle<Gltf>>,
        remap: &[u16],
        day: &VgaPalette,
    ) -> Self {
        let mut src = GroundSource { shapes: HashMap::new(), objects: vec![] };
        let library = crate::models::library_of(&theater.id);
        for lod in 1..=4usize {
            let unit = LEVEL_UNIT[lod];
            let scale = (unit * WU) as f32;
            let lo = if lod == 4 { -2 } else { 0 };
            for row in lo..theater.grid.dim(lod) + lo {
                for col in lo..theater.grid.dim(lod) + lo {
                    let tile = theater.grid.tile(lod, col, row) as usize;
                    let Some(objects) = theater.tiles.tiles.get(lod).and_then(|t| t.get(tile))
                    else {
                        continue;
                    };
                    let centre = |c: i32| (c as f64 * 4096.0 + 2048.0) * unit;
                    for (k, o) in objects.iter().enumerate() {
                        src.shapes.entry(o.shape).or_insert_with(|| {
                            let mut geom = handles
                                .model(o.shape as usize)
                                .and_then(|(file, name)| {
                                    Some(extract(
                                        assets,
                                        assets.gltfs.get(files.get(file)?)?,
                                        &name,
                                        remap,
                                        day,
                                    ))
                                })
                                .unwrap_or_default();
                            geom.own_pad = crate::sam_models::is_tile(library, o.shape);
                            geom
                        });
                        let origin = Vec2::new(
                            ((centre(col) + o.x as f64 * unit) * WU) as f32,
                            ((centre(row) + o.y as f64 * unit) * WU) as f32,
                        );
                        let scale = handles
                            .model(o.shape as usize)
                            .map_or(scale, |(_, n)| crate::models::tile_model_scale(&n, unit));
                        src.objects.push(Placed { lod, k, shape: o.shape, origin, scale });
                    }
                }
            }
        }
        src
    }
}

#[derive(Default)]
pub struct Ground {
    tris: Vec<FlatTri>,
    tri_index: Index,
    /// Areas kept clear (metres); `true` for raised objects, `false` for concrete margins.
    boxes: Vec<(Rect, bool)>,
    box_index: Index,
    /// Road lines of the theater terrain (polylines, metres).
    pub highways: Vec<Vec<DVec2>>,
    pub runways: Vec<Runway>,
    /// Rivers drawn as lines (metres), which the hills keep clear of.
    pub water_lines: Vec<(DVec2, DVec2)>,
    /// The highest raised ground of the coarse levels (mountains, hills) per relief cell, metres
    /// (`stealth_sim::relief`).
    pub relief: Vec<f32>,
    /// Their surface sampled finely in the relief cells it covers (`relief::SUB` x `SUB`
    /// metres per cell, row 0 north); only made for `--write-relief`.
    pub surface: HashMap<usize, Vec<f32>>,
}

impl Ground {
    fn top(&self, p: DVec2) -> Option<Surface> {
        let q = p.as_vec2();
        self.tri_index
            .at(p)
            .iter()
            .map(|&i| &self.tris[i as usize])
            .filter(|t| t.contains(q))
            .max_by_key(|t| t.order)
            .map(|t| t.surface)
    }

    /// Land, not concrete or woods, and at least `r` metres from raised tile geometry.
    pub fn is_free(&self, p: DVec2, r: f64) -> bool {
        if matches!(self.top(p), Some(Surface::Water | Surface::Solid | Surface::Forest)) {
            return false;
        }
        self.boxes_clear(p, r, false)
    }

    /// Land a road may cross (woods too), at least `r` metres from raised tile geometry.
    pub fn is_passable(&self, p: DVec2, r: f64) -> bool {
        if matches!(self.top(p), Some(Surface::Water | Surface::Solid)) {
            return false;
        }
        self.boxes_clear(p, r, false)
    }

    /// What lies at a point for the map pictures: Some(true) the theater's woods, Some(false)
    /// open land, None water or concrete.
    pub fn map_cover(&self, p: DVec2) -> Option<bool> {
        match self.top(p) {
            Some(Surface::Forest) => Some(true),
            None | Some(Surface::Land) => Some(false),
            _ => None,
        }
    }

    /// In the woods, at least `r` metres from raised tile geometry.
    pub fn is_forest(&self, p: DVec2, r: f64) -> bool {
        self.top(p) == Some(Surface::Forest) && self.boxes_clear(p, r, true)
    }

    /// No water, concrete or woods under an axis-aligned rectangle, and no raised geometry
    /// within `r` metres of it.
    pub fn rect_free(&self, min: DVec2, max: DVec2, r: f64) -> bool {
        let (lo, hi) = (min.as_vec2(), max.as_vec2());
        let blocked = self.tri_index.around(min, max).any(|i| {
            let t = &self.tris[i as usize];
            t.surface != Surface::Land && t.overlaps(lo, hi)
        });
        if blocked {
            return false;
        }
        let d = DVec2::splat(r);
        let (a, b) = ((min - d).as_vec2(), (max + d).as_vec2());
        !self.box_index.around(min - d, max + d).any(|i| {
            let (bx, _) = self.boxes[i as usize];
            bx.min.x < b.x && bx.max.x > a.x && bx.min.y < b.y && bx.max.y > a.y
        })
    }

    /// Whether wires strung from `a` to `b` stay off the airfields: no concrete under them, and
    /// clear of every runway and its approaches.
    pub fn span_clear(&self, a: DVec2, b: DVec2) -> bool {
        let crosses_runway = self.runways.iter().any(|r| {
            // The runway, its shoulders and 1.5 km of approach at each end.
            let (half_len, half_width) = (r.half_len + 1500.0, r.half_width + 150.0);
            let local = |p: DVec2| {
                let d = p - r.c;
                DVec2::new(d.dot(r.axis), d.dot(r.axis.perp()))
            };
            segment_hits_box(local(a), local(b), DVec2::new(half_len, half_width))
        });
        if crosses_runway {
            return false;
        }
        let n = (a.distance(b) / 10.0).ceil().max(1.0) as usize;
        (0..=n).all(|i| self.top(a.lerp(b, i as f64 / n as f64)) != Some(Surface::Solid))
    }

    /// Not water or concrete at the point, and at least `r` metres from raised geometry
    /// (concrete nearby is fine).
    pub fn is_clear(&self, p: DVec2, r: f64) -> bool {
        !matches!(self.top(p), Some(Surface::Water | Surface::Solid))
            && self.boxes_clear(p, r, true)
    }

    /// What a ground mapping radar sees at a point: water, concrete, woods or open land, and
    /// raised tile geometry (hangars, bridges, the theater's buildings) within `r` metres.
    pub fn radar_cover(&self, p: DVec2, r: f64) -> super::Cover {
        if !self.boxes_clear(p, r, true) {
            return super::Cover::Built;
        }
        self.radar_surface(p)
    }

    /// What the ground itself is to a radar at a point, whatever stands on it.
    pub fn radar_surface(&self, p: DVec2) -> super::Cover {
        match self.top(p) {
            Some(Surface::Water) => super::Cover::Water,
            Some(Surface::Solid) => super::Cover::Concrete,
            Some(Surface::Forest) => super::Cover::Forest,
            _ => super::Cover::Open,
        }
    }

    /// Land at the point (not water or concrete), whatever stands on it.
    pub fn is_land(&self, p: DVec2) -> bool {
        !matches!(self.top(p), Some(Surface::Water | Surface::Solid))
    }

    /// The sea or a lake at `p` (metres east, north).
    pub fn is_water(&self, p: DVec2) -> bool {
        self.top(p) == Some(Surface::Water)
    }

    /// What the ground is at `p` (metres east, north), whatever stands on it: an airbase's
    /// runway is concrete and its grass land, though its buildings' footprint covers them.
    pub fn surface_at(&self, p: DVec2) -> super::Surface {
        match self.top(p) {
            Some(Surface::Water) => super::Surface::Water,
            Some(Surface::Solid) => super::Surface::Concrete,
            _ => super::Surface::Land,
        }
    }

    /// Not water at the point and at least `r` metres from raised geometry.
    pub fn is_dry_clear(&self, p: DVec2, r: f64) -> bool {
        self.top(p) != Some(Surface::Water) && self.boxes_clear(p, r, true)
    }

    fn boxes_clear(&self, p: DVec2, r: f64, raised_only: bool) -> bool {
        let q = p.as_vec2();
        let r = r as f32;
        let d = DVec2::splat(r as f64);
        !self.box_index.around(p - d, p + d).any(|i| {
            let (b, raised) = self.boxes[i as usize];
            (raised || !raised_only)
                && q.x > b.min.x - r
                && q.x < b.max.x + r
                && q.y > b.min.y - r
                && q.y < b.max.y + r
        })
    }

    /// Whether the ground at a point must stay flat (the hills, `stealth_sim::hills`): water
    /// there, or within the clearance of concrete or a raised tile object of `FLAT_SIZE` (smaller
    /// ones stand on the slopes, mountains rise from the hills).
    pub fn needs_flat(&self, p: DVec2) -> bool {
        if self.top(p) == Some(Surface::Water) {
            return true;
        }
        let q = p.as_vec2();
        self.box_index.at(p).iter().any(|&i| {
            let (b, raised) = self.boxes[i as usize];
            let size = b.size().max_element();
            b.contains(q) && size >= FLAT_SIZE.start && (!raised || size < FLAT_SIZE.end)
        })
    }

    /// The flat ground polygons over a rectangle but water and what only its object draws
    /// (metres), in painter's order.
    pub fn overlays(&self, min: DVec2, max: DVec2) -> Vec<Overlay> {
        let (lo, hi) = (min.as_vec2(), max.as_vec2());
        let mut ids: Vec<u32> = self.tri_index.around(min, max).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut tris: Vec<&FlatTri> = ids
            .into_iter()
            .map(|i| &self.tris[i as usize])
            .filter(|t| t.surface != Surface::Water && !t.own && t.overlaps(lo, hi))
            .collect();
        tris.sort_by_key(|t| t.order);
        tris.into_iter().map(|t| Overlay { p: t.p, key: t.key, colour: t.colour, y: t.y }).collect()
    }

    /// The footprints of the raised tile objects the hills don't keep flat ground for (smaller
    /// than `FLAT_SIZE`), metres.
    pub fn small_raised(&self) -> impl Iterator<Item = Rect> + '_ {
        self.boxes
            .iter()
            .filter(|(b, raised)| *raised && b.size().max_element() < FLAT_SIZE.start)
            .map(|(b, _)| *b)
    }

    /// Keeps an area clear of later scenery (counts as a raised object).
    pub fn claim(&mut self, r: Rect) {
        self.add_box(r, true);
    }

    pub fn build(src: &GroundSource) -> Ground {
        let mut g = Ground {
            tris: vec![],
            tri_index: Index::default(),
            boxes: vec![],
            box_index: Index::default(),
            highways: vec![],
            runways: vec![],
            water_lines: vec![],
            relief: vec![0.0; crate::world::span().cells(relief::DIM).pow(2)],
            surface: HashMap::new(),
        };
        let sample = std::env::args().any(|a| a == "--write-relief");
        let mut road_segments = Vec::new();
        let none = ShapeGeom::default();
        for &Placed { lod, k, shape, origin, scale } in &src.objects {
            let geom = src.shapes.get(&shape).unwrap_or(&none);
            let place = |p: Vec2| origin + p * scale;
            for (j, (tri, s, colour, y, paint)) in geom.flat.iter().enumerate() {
                let rank = geom.ranks.get(j).copied().unwrap_or(0);
                let key = if *paint {
                    projection::ranked(projection::RUNWAY_PAINT, rank)
                } else if geom.runway.contains(colour) {
                    projection::ranked(projection::RUNWAY, rank)
                } else if geom.above_runways {
                    projection::ranked(projection::APRON_OVER, rank)
                } else {
                    projection::tile(lod as u32, k as u32, rank)
                };
                let p = tri.map(place);
                let id = g.tris.len() as u32;
                let (min, max) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
                g.tri_index.insert(min.as_dvec2(), max.as_dvec2(), id);
                let order =
                    ((4 - lod as u32) << 28) | ((k as u32 & 0xFFF) << 16) | (j as u32 & 0xFFFF);
                g.tris.push(FlatTri {
                    p,
                    order,
                    key,
                    surface: *s,
                    colour: *colour,
                    y: y * scale,
                    own: geom.own_pad,
                });
                if *s == Surface::Solid {
                    g.add_box(Rect::from_corners(min, max).inflate(SOLID_MARGIN), false);
                }
            }
            for r in &geom.runways {
                let r = Rect::from_corners(place(r.min), place(r.max));
                let (c, size) = (r.center().as_dvec2(), r.size().as_dvec2());
                let along_north = size.y > size.x;
                let (len, width) = if along_north { (size.y, size.x) } else { (size.x, size.y) };
                if len >= 1200.0
                    && len >= 6.0 * width
                    && width <= 250.0
                    && !g.runways.iter().any(|w| w.c.distance(c) < 50.0)
                {
                    let axis = if along_north { DVec2::Y } else { DVec2::X };
                    g.runways.push(Runway {
                        c,
                        axis,
                        half_len: len * 0.5,
                        half_width: width * 0.5,
                    });
                }
            }
            g.water_lines.extend(
                geom.water_lines.iter().map(|&(a, b)| (place(a).as_dvec2(), place(b).as_dvec2())),
            );
            if lod >= 2 {
                for t in &geom.solid {
                    let t = t.map(|v| place(v.xy()).extend(v.z * scale));
                    raise(&mut g.relief, t);
                    if sample {
                        cover(&mut g.surface, t);
                    }
                }
            }
            if let Some(r) = geom.raised {
                g.add_box(
                    Rect::from_corners(place(r.min), place(r.max)).inflate(RAISED_MARGIN),
                    true,
                );
            } else if lod >= 2 {
                road_segments.extend(
                    geom.lines.iter().map(|&(a, b)| (place(a).as_dvec2(), place(b).as_dvec2())),
                );
            }
        }
        g.highways = chain(road_segments);
        // Parallel taxiway strips of some bases look like runways too: keep the longest strip
        // of each airfield.
        g.runways.sort_by(|a, b| b.half_len.total_cmp(&a.half_len));
        let mut kept: Vec<Runway> = Vec::new();
        for r in std::mem::take(&mut g.runways) {
            let near = kept.iter().any(|k| {
                let d = r.c - k.c;
                d.dot(k.axis).abs() < k.half_len + 200.0
                    && d.dot(k.axis.perp()).abs() < k.half_width + 400.0
            });
            if !near {
                kept.push(r);
            }
        }
        g.runways = kept;
        g
    }

    fn add_box(&mut self, r: Rect, raised: bool) {
        let id = self.boxes.len() as u32;
        self.box_index.insert(r.min.as_dvec2(), r.max.as_dvec2(), id);
        self.boxes.push((r, raised));
    }
}

/// Relief cell size and the spacing of the points sampled inside large triangles (metres).
const RELIEF_CELL: f32 = (super::network::THEATER_M / relief::DIM as f64) as f32;
const RELIEF_SAMPLE: f32 = 400.0;

/// Raises the relief cells under a triangle (ground metres, z up) to its height there.
fn raise(relief: &mut [f32], t: [Vec3; 3]) {
    let top = crate::world::theater_m() as f32;
    let dim = crate::world::span().cells(relief::DIM);
    let mut at = |p: Vec3| {
        let (col, row) = ((p.x / RELIEF_CELL).floor(), ((top - p.y) / RELIEF_CELL).floor());
        let n = dim as f32;
        if (0.0..n).contains(&col) && (0.0..n).contains(&row) {
            let h = &mut relief[row as usize * dim + col as usize];
            *h = h.max(p.z);
        }
    };
    let size = (t[1] - t[0]).length().max((t[2] - t[1]).length()).max((t[0] - t[2]).length());
    let n = (size / RELIEF_SAMPLE).ceil().max(1.0) as usize;
    for i in 0..=n {
        for j in 0..=n - i {
            let (a, b) = (i as f32 / n as f32, j as f32 / n as f32);
            at(t[0] + (t[1] - t[0]) * a + (t[2] - t[0]) * b);
        }
    }
}

/// Raises the fine surface samples under a triangle (ground metres, z up) to its height there.
fn cover(surface: &mut HashMap<usize, Vec<f32>>, t: [Vec3; 3]) {
    let top = crate::world::theater_m();
    let dim = crate::world::span().cells(relief::DIM);
    let step = RELIEF_CELL as f64 / relief::SUB as f64;
    let n = (dim * relief::SUB) as i64;
    let p = t.map(|v| v.as_dvec3());
    let (a, b, c) = (p[0], p[1], p[2]);
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    // Upright faces (walls) cover nothing.
    if area.abs() < 1e-3 {
        return;
    }
    let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
    let i0 = ((lo.x / step - 0.5).ceil() as i64).max(0);
    let i1 = ((hi.x / step - 0.5).floor() as i64).min(n - 1);
    let j0 = (((top - hi.y) / step - 0.5).ceil() as i64).max(0);
    let j1 = (((top - lo.y) / step - 0.5).floor() as i64).min(n - 1);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let (x, y) = ((i as f64 + 0.5) * step, top - (j as f64 + 0.5) * step);
            let wb = ((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / area;
            let wc = ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / area;
            let wa = 1.0 - wb - wc;
            if wa < -1e-6 || wb < -1e-6 || wc < -1e-6 {
                continue;
            }
            let z = (a.z * wa + b.z * wb + c.z * wc) as f32;
            let (sub, cell) = (relief::SUB as i64, dim as i64);
            let k = ((j / sub) * cell + i / sub) as usize;
            let samples = surface.entry(k).or_insert_with(|| vec![0.0; relief::SUB * relief::SUB]);
            let h = &mut samples[((j % sub) * sub + i % sub) as usize];
            *h = h.max(z);
        }
    }
}

/// Joins line segments sharing end points into polylines (duplicates dropped).
fn chain(segments: Vec<(DVec2, DVec2)>) -> Vec<Vec<DVec2>> {
    let key = |p: DVec2| ((p.x * 0.5).round() as i64, (p.y * 0.5).round() as i64);
    let mut seen = std::collections::HashSet::new();
    let mut at: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let segs: Vec<_> = segments
        .into_iter()
        .filter(|&(a, b)| {
            a.distance(b) > 1.0 && seen.insert((key(a).min(key(b)), key(a).max(key(b))))
        })
        .collect();
    for (i, &(a, b)) in segs.iter().enumerate() {
        at.entry(key(a)).or_default().push(i);
        at.entry(key(b)).or_default().push(i);
    }
    let mut used = vec![false; segs.len()];
    let mut out = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut line = vec![segs[start].0, segs[start].1];
        for forward in [true, false] {
            loop {
                let end = if forward { *line.last().unwrap() } else { line[0] };
                let Some(&next) = at[&key(end)].iter().find(|&&i| !used[i]) else { break };
                used[next] = true;
                let (a, b) = segs[next];
                let p = if key(a) == key(end) { b } else { a };
                if forward { line.push(p) } else { line.insert(0, p) }
            }
        }
        out.push(line);
    }
    out
}

/// Collects the finest detail level of a model: flat polygons, raised footprint, road lines.
fn extract(
    assets: &ModelAssets,
    gltf: &Gltf,
    name: &str,
    remap: &[u16],
    day: &VgaPalette,
) -> ShapeGeom {
    let mut geom = ShapeGeom::default();
    let Some(node) = gltf.named_nodes.get(name) else { return geom };
    let materials: HashMap<AssetId<GltfMaterial>, &str> =
        gltf.named_materials.iter().map(|(n, h)| (h.id(), n.as_ref())).collect();
    walk(assets, node, Transform::IDENTITY, false, false, false, &materials, remap, day, &mut geom);
    // Painter's ranks like the flat world's tile objects (`models::TileLayout`), among the
    // surfaces and among a runway's markings.
    geom.ranks = vec![0; geom.flat.len()];
    for paint in [false, true] {
        let of: Vec<usize> = (0..geom.flat.len()).filter(|&j| geom.flat[j].4 == paint).collect();
        let ranks = projection::ranks(&of.iter().map(|&j| geom.flat[j].3).collect::<Vec<_>>());
        for (&j, r) in of.iter().zip(ranks) {
            geom.ranks[j] = r;
        }
    }
    geom
}

#[allow(clippy::too_many_arguments)]
fn walk(
    assets: &ModelAssets,
    handle: &Handle<GltfNode>,
    parent: Transform,
    in_lod0: bool,
    in_forest: bool,
    in_paint: bool,
    materials: &HashMap<AssetId<GltfMaterial>, &str>,
    remap: &[u16],
    day: &VgaPalette,
    geom: &mut ShapeGeom,
) {
    let Some(node) = assets.nodes.get(handle) else { return };
    let name = node.name.as_str();
    let lod0 = in_lod0 || name.contains("_lod0");
    // Other detail levels, the wreck state and the light dots don't count.
    if (name.contains("_lod") && !lod0) || name.contains("_s1v1") || name.contains("_dots_") {
        return;
    }
    let decl = crate::models::ground_decl(node);
    if !decl.runway.is_empty() {
        geom.runway = decl.runway;
    }
    geom.above_runways |= decl.above_runways;
    let paint = in_paint || decl.paint;
    let tf = parent.mul_transform(node.transform);
    let forest = in_forest || name.ends_with("_forest");
    if lod0 && let Some(mesh) = node.mesh.as_ref().and_then(|m| assets.meshes.get(m)) {
        for prim in &mesh.primitives {
            let Some(m) = assets.mesh_data.get(&prim.mesh) else { continue };
            let Some(VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                continue;
            };
            let pos: Vec<Vec3> = pos.iter().map(|&p| tf.transform_point(Vec3::from(p))).collect();
            let idx: Vec<usize> =
                m.indices().map_or_else(|| (0..pos.len()).collect(), |i| i.iter().collect());
            let ground = |p: Vec3| Vec2::new(p.x, -p.z);
            let colour = index_from_name(name)
                .or_else(|| {
                    prim.material
                        .as_ref()
                        .and_then(|h| materials.get(&h.id()))
                        .and_then(|n| index_from_name(n))
                })
                .unwrap_or(15);
            let word = remap.get(colour as usize).copied().unwrap_or(0xFF00 | colour as u16);
            if m.primitive_topology() == PrimitiveTopology::LineList {
                for l in idx.as_chunks::<2>().0 {
                    let (a, b) = (pos[l[0]], pos[l[1]]);
                    if a.y.abs() < 1.0 && b.y.abs() < 1.0 && (0xE0..=0xEF).contains(&(word & 0xFF))
                    {
                        geom.lines.push((ground(a), ground(b)));
                    } else if a.y.abs() < 1.0
                        && b.y.abs() < 1.0
                        && surface(word, day) == Some(Surface::Water)
                    {
                        geom.water_lines.push((ground(a), ground(b)));
                    }
                }
                continue;
            }
            if m.primitive_topology() != PrimitiveTopology::TriangleList {
                continue;
            }
            for t in idx.as_chunks::<3>().0 {
                let p = [pos[t[0]], pos[t[1]], pos[t[2]]];
                if p.iter().all(|v| v.y.abs() < 1.0) {
                    if let Some(s) =
                        surface(word, day).map(|s| if forest { Surface::Forest } else { s })
                    {
                        let q = p.map(ground);
                        if s == Surface::Solid {
                            let r = Rect::from_corners(
                                q[0].min(q[1]).min(q[2]),
                                q[0].max(q[1]).max(q[2]),
                            );
                            let size = r.size();
                            if size.max_element() >= 6.0 * size.min_element()
                                && !geom.runways.contains(&r)
                            {
                                geom.runways.push(r);
                            }
                        }
                        geom.flat.push((q, s, colour, (p[0].y + p[1].y + p[2].y) / 3.0, paint));
                    }
                } else {
                    geom.solid.push(p.map(|v| Vec3::new(v.x, -v.z, v.y)));
                    for v in p {
                        let q = ground(v);
                        geom.raised = Some(
                            geom.raised.map_or(Rect::from_corners(q, q), |r| r.union_point(q)),
                        );
                    }
                }
            }
        }
    }
    for c in &node.children {
        walk(assets, c, tf, lod0, forest, paint, materials, remap, day, geom);
    }
}

/// Whether the segment `a`-`b` meets the box centred on the origin with half extents `h`.
fn segment_hits_box(a: DVec2, b: DVec2, h: DVec2) -> bool {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, v, e) in [(a.x, d.x, h.x), (a.y, d.y, h.y)] {
        if v.abs() < 1e-12 {
            if p.abs() > e {
                return false;
            }
            continue;
        }
        let (mut s0, mut s1) = ((-e - p) / v, (e - p) / v);
        if s0 > s1 {
            std::mem::swap(&mut s0, &mut s1);
        }
        t0 = t0.max(s0);
        t1 = t1.min(s1);
        if t0 > t1 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A strike or a blast on an airbase finds its runway's concrete and its grass, not water:
    /// the base's raised geometry (hangars, tower, lights) spans both.
    #[test]
    fn an_airbase_is_concrete_and_land_under_its_buildings_footprint() {
        let square = |x0: f32, x1: f32, s: Surface| {
            let (a, b, c, d) =
                (Vec2::new(x0, 0.0), Vec2::new(x1, 0.0), Vec2::new(x1, 10.0), Vec2::new(x0, 10.0));
            [([a, b, c], s, 238, 0.0, false), ([a, c, d], s, 238, 0.0, false)]
        };
        let mut geom =
            ShapeGeom { raised: Some(Rect::new(0.0, 0.0, 30.0, 10.0)), ..Default::default() };
        geom.flat.extend(square(0.0, 10.0, Surface::Solid));
        geom.flat.extend(square(10.0, 20.0, Surface::Land));
        geom.flat.extend(square(20.0, 30.0, Surface::Water));
        let src = GroundSource {
            shapes: [(1, geom)].into(),
            objects: vec![Placed { lod: 2, k: 0, shape: 1, origin: Vec2::ZERO, scale: 10.0 }],
        };
        let g = Ground::build(&src);
        let at = |x: f64| g.surface_at(DVec2::new(x, 50.0));
        assert_eq!(at(50.0), crate::scenery::Surface::Concrete);
        assert_eq!(at(150.0), crate::scenery::Surface::Land);
        assert_eq!(at(250.0), crate::scenery::Surface::Water);
        // Bare ground outside every overlay.
        assert_eq!(at(900.0), crate::scenery::Surface::Land);
        // The buildings' footprint still keeps the scenery off.
        assert!(!g.is_dry_clear(DVec2::new(50.0, 50.0), 0.0));
    }
}
