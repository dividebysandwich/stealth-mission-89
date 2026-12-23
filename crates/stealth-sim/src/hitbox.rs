//! Gun rounds' hit boxes with realistic damage (`SimOptions::realistic_damage`): a player's
//! round hits only what its path passes through. An aircraft is the box its model fills as
//! drawn ([`AIRCRAFT`], without rotors, gear or stores) turned with it; a ground vehicle the box
//! of its hull along its heading (a cylinder round its middle when it has none); an object gun
//! rounds damage (parked aircraft, launchers, radars, boats, armour) a cylinder its size. In
//! classic damage a round hits within the hit radius of an aircraft (`GUN_HIT_RADIUS`) and
//! strikes now and then within the reach of what it lands by.

use crate::Sim;
use crate::aaa::{GroundKind, GroundUnit, M_PER_MAP};
use crate::types::*;

use crate::hitbox_table::AIRCRAFT;

/// Metres per foot (the rounds' and the aircraft's heights).
const FT: f64 = 0.3048;
/// How far over the ground (feet) a round looks for ground targets (the tallest a ship).
const LOW_FT: i32 = 130;
/// How far (m) a ground unit or an object may stand from a round's path to be tested.
const NEAR_M: f64 = 80.0;
/// A struck point counts this much (m) outside a ground target's outline (rounding).
const MARGIN_M: f64 = 0.5;

/// A box: half its span (right), length (forward) and height (up), metres, and how high its
/// middle stands over the target's origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HitBox {
    pub half: [f64; 3],
    pub up: f64,
}

/// The box of aircraft model `model` (None: not in the table).
pub(crate) fn aircraft(model: i32) -> Option<HitBox> {
    let (_, s) = AIRCRAFT.iter().find(|(m, _)| *m as i32 == model)?;
    Some(HitBox { half: [s[0] as f64, s[1] as f64, s[2] as f64], up: s[3] as f64 })
}

/// How high (m) the middle of aircraft model `model` stands over its origin as drawn (None: not
/// in the table): where a helicopter, its model origin on the ground, turns in the air.
pub fn aircraft_middle_m(model: i32) -> Option<f32> {
    aircraft(model).map(|b| b.up as f32)
}

/// Where the tail of aircraft model `model` (a missile's) is as drawn: metres above its origin
/// (its body's middle) and aft of it (half its length); None: not in the table.
pub fn aircraft_tail_m(model: i32) -> Option<[f32; 2]> {
    aircraft(model).map(|b| [b.up as f32, b.half[1] as f32])
}

/// A ground unit's hull: half its width, half its length and its height (m).
pub(crate) fn ground_unit(kind: GroundKind) -> [f64; 3] {
    use GroundKind::*;
    match kind {
        Zsu => [1.55, 3.25, 2.6],
        Zsu572 => [1.6, 3.2, 2.8],
        Gepard => [1.7, 3.5, 3.0],
        M163 => [1.4, 2.7, 2.7],
        Chaparral => [1.3, 3.0, 3.1],
        Sa9 => [1.2, 2.9, 2.5],
        Sa13 => [1.45, 3.25, 2.7],
        Sa8 => [1.4, 4.55, 4.0],
        Sa15 => [1.65, 3.75, 4.6],
        S60 => [1.0, 4.0, 2.4],
        Ks19 => [1.2, 4.5, 2.3],
        Manpads => [1.0, 1.0, 1.8],
        PatriotLauncher | PatriotRadar | IskanderTel => [1.5, 5.5, 3.4],
        NasamsLauncher | Fp7Launcher | FlamingoLauncher => [1.3, 4.5, 3.0],
        NasamsRadar | FireCan | HawkRadar => [1.3, 3.5, 3.4],
        HawkLauncher => [1.5, 2.5, 2.5],
        DroneCenter => [1.25, 3.0, 2.6],
        T90 | T72 => [1.8, 3.5, 2.3],
        Leopard2 | M48 => [1.85, 3.8, 2.9],
        T55 => [1.6, 3.1, 2.3],
        Bradley => [1.8, 3.3, 3.0],
        Bmp2 => [1.6, 3.4, 2.4],
        Btr60 => [1.45, 3.8, 2.3],
        M113 => [1.35, 2.45, 2.5],
        CivTruck | ArmyTruck => [1.25, 3.6, 3.0],
        Technical => [1.0, 2.7, 2.0],
        Usv => [1.0, 2.8, 1.2],
        // SAM batteries' radars and launchers.
        k if k.sam_site().is_some() => [1.7, 4.5, 5.0],
        SamLauncher => [1.6, 5.0, 4.0],
        // Ships (tools/models/placed.py).
        Burke => [11.2, 77.0, 30.0],
        Destroyer => [7.9, 78.0, 30.0],
        Frigate => [5.4, 62.0, 15.0],
        MissileBoat => [4.9, 29.5, 12.0],
        CargoShip => [12.8, 67.5, 25.0],
        Tanker => [17.0, 120.0, 22.0],
        // Structures take nothing from gun rounds.
        _ => [6.0, 6.0, 6.0],
    }
}

/// An object gun rounds damage, by its weapon category (`TARGET_CLASSES`): the radius and
/// height (m) of the cylinder it fills.
pub(crate) fn object(category: i32) -> (f64, f64) {
    match category {
        // Parked aircraft, launchers, radars, small and large ships, armour.
        2 => (7.0, 4.5),
        7 => (3.5, 3.5),
        8 => (4.0, 5.0),
        12 => (9.0, 6.0),
        13 => (30.0, 20.0),
        14 => (3.0, 2.6),
        _ => (4.0, 4.0),
    }
}

/// Where along the segment `p0`..`p1` (0..1) it first enters the box of half sizes `half` round
/// `centre` along the axes `axes` (right, forward, up; unit vectors), if it does.
pub(crate) fn segment_box(
    p0: [f64; 3],
    p1: [f64; 3],
    centre: [f64; 3],
    axes: [[f64; 3]; 3],
    half: [f64; 3],
) -> Option<f64> {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let d0 = [p0[0] - centre[0], p0[1] - centre[1], p0[2] - centre[2]];
    let step = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (axis, h) in axes.iter().zip(half) {
        let (s, v) = (dot(d0, *axis), dot(step, *axis));
        if v.abs() < 1e-12 {
            if s.abs() > h {
                return None;
            }
            continue;
        }
        let (a, b) = ((-h - s) / v, (h - s) / v);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

/// Where along the segment `p0`..`p1` (0..1) it first enters the upright cylinder of radius `r`
/// standing `h` high on `base`, if it does.
pub(crate) fn segment_cylinder(
    p0: [f64; 3],
    p1: [f64; 3],
    base: [f64; 3],
    r: f64,
    h: f64,
) -> Option<f64> {
    let (dx, dy) = (p0[0] - base[0], p0[1] - base[1]);
    let (vx, vy) = (p1[0] - p0[0], p1[1] - p0[1]);
    // Across: where |d + t v| <= r.
    let a = vx * vx + vy * vy;
    let (mut t0, mut t1) = if a < 1e-12 {
        if dx * dx + dy * dy > r * r {
            return None;
        }
        (0.0f64, 1.0f64)
    } else {
        let b = dx * vx + dy * vy;
        let c = dx * dx + dy * dy - r * r;
        let disc = b * b - a * c;
        if disc < 0.0 {
            return None;
        }
        let q = disc.sqrt();
        (((-b - q) / a).max(0.0), ((-b + q) / a).min(1.0))
    };
    // Up: between the base and the top.
    let (z, vz) = (p0[2] - base[2], p1[2] - p0[2]);
    if vz.abs() < 1e-12 {
        if !(0.0..=h).contains(&z) {
            return None;
        }
    } else {
        let (a, b) = (-z / vz, (h - z) / vz);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    (t0 <= t1).then_some(t0)
}

/// The axes (right, forward, up) of an aircraft at `heading`, `pitch`, `roll` (BAM) in the
/// rounds' frame (east, south, up).
fn attitude_axes(heading: i32, pitch: i32, roll: i32) -> [[f64; 3]; 3] {
    let axis = |o| crate::weapons::body_to_world(heading, pitch, roll, o);
    [axis([1.0, 0.0, 0.0]), axis([0.0, 1.0, 0.0]), axis([0.0, 0.0, 1.0])]
}

/// A height in the rounds' compressed viewZ (`math::view_z`: feet up to 8192, half as fine up
/// to 16384, a quarter above) in metres.
fn view_z_m(v: f64) -> f64 {
    let ft = if v < 8192.0 {
        v
    } else if v < 12288.0 {
        8192.0 + (v - 8192.0) * 2.0
    } else {
        16384.0 + (v - 12288.0) * 4.0
    };
    ft * FT
}

/// A round's path over this frame in metres (east, south, up).
fn path_m(b: &Bullet) -> ([f64; 3], [f64; 3]) {
    let f = ROUND_FINE as f64;
    let m = |x: i32, y: i32, z: i32| {
        [x as f64 / f * WU_METRES, y as f64 / f * WU_METRES, view_z_m(z as f64 / f)]
    };
    (m(b.x - b.vx, b.y - b.vy, b.alt - b.vz), m(b.x, b.y, b.alt))
}

/// A point (metres east, south, up) back in the rounds' fine units (x, y).
fn fine_xy(p: [f64; 3]) -> (i32, i32) {
    let f = ROUND_FINE as f64;
    ((p[0] / WU_METRES * f).round() as i32, (p[1] / WU_METRES * f).round() as i32)
}

/// The AI aircraft type of a pilot's airframe, from its flags in [`Sim::pilot_hitbox`]'s order
/// (the F-111 has the Tornado's flag too, the EA-18G the F/A-18E's; none: the F-16).
fn airframe_type(flags: [bool; 23]) -> i32 {
    use crate::ai_missions as t;
    let types = [
        t::F111,
        t::TORNADO,
        t::A10,
        t::RAH66,
        t::AV8B,
        t::OH58,
        t::CH47,
        t::F22,
        crate::munitions::C5,
        t::AH64,
        t::MH60R,
        t::EA18G,
        t::FA18E,
        t::A6,
        t::F14,
        t::F4E,
        t::F15E,
        t::F35C,
        t::RAFALE,
        t::TYPHOON,
        t::F117,
        t::AH1Z,
        t::UH60,
    ];
    flags.iter().zip(types).find(|(on, _)| **on).map_or(t::F16, |(_, spec)| spec)
}

/// A ground unit's middle (metres east, south) and the way its hull points (radians clockwise
/// from north; None: no heading of its own).
fn unit_place(u: &GroundUnit) -> ([f64; 2], Option<f64>) {
    let (x, y) = u.map_xy();
    ([x * M_PER_MAP, y * M_PER_MAP], u.fine.map(|f| f.heading as f64))
}

/// A ground unit's outline holds the point (metres east, south), `margin` m outside it too.
fn unit_holds(u: &GroundUnit, p: [f64; 2], margin: f64) -> bool {
    let ([cx, cy], heading) = unit_place(u);
    let [hw, hl, _] = ground_unit(u.kind);
    let (dx, dy) = (p[0] - cx, p[1] - cy);
    match heading {
        Some(h) => {
            // Forward (east, south) = (sin h, -cos h); right = (cos h, sin h).
            let along = dx * h.sin() - dy * h.cos();
            let across = dx * h.cos() + dy * h.sin();
            along.abs() <= hl + margin && across.abs() <= hw + margin
        }
        None => dx.hypot(dy) <= (hw + hl) / 2.0 + margin,
    }
}

impl Sim {
    /// The hit box of AI aircraft type `spec` (the model it is drawn with).
    pub(crate) fn type_hitbox(&self, spec: i32) -> HitBox {
        let t = self.ac_type(spec);
        // The Mi-24's type points at a missile's model (drawn as the remake's own Hind).
        let model = match (t.model, t.kind) {
            (15, crate::data::AircraftKind::Helicopter) => 102,
            (m, _) => m as i32,
        };
        aircraft(model).unwrap_or(HitBox { half: [6.0, 8.0, 2.0], up: 1.0 })
    }

    /// The hit box of pilot `k`'s aircraft (one of [`Self::other_pilots`]).
    pub(crate) fn pilot_hitbox(&self, k: u8) -> HitBox {
        let spec = if self.mirror {
            self.remote.iter().find(|p| p.id == k).map_or(crate::ai_missions::F16, |p| {
                airframe_type([
                    p.aardvark,
                    p.tornado,
                    p.a10,
                    p.comanche,
                    p.harrier,
                    p.kiowa,
                    p.chinook,
                    p.raptor,
                    p.galaxy || p.spectre,
                    p.apache,
                    p.seahawk,
                    p.growler,
                    p.hornet,
                    p.intruder,
                    p.tomcat,
                    p.phantom,
                    p.strike_eagle,
                    p.lightning,
                    p.rafale,
                    p.typhoon,
                    p.lockheed,
                    p.gunship,
                    p.helicopter,
                ])
            })
        } else {
            let p = self.pilot_ref(k as usize);
            airframe_type([
                p.aardvark,
                p.tornado,
                p.a10,
                p.comanche,
                p.harrier,
                p.kiowa,
                p.chinook,
                p.raptor,
                p.galaxy || p.spectre,
                p.apache,
                p.seahawk,
                p.growler,
                p.hornet,
                p.intruder,
                p.tomcat,
                p.phantom,
                p.strike_eagle,
                p.lightning,
                p.rafale,
                p.typhoon,
                p.lockheed,
                p.gunship,
                p.helicopter,
            ])
        };
        self.type_hitbox(spec)
    }

    /// A round's path over this frame passes through the box `hb` of an aircraft at `at`
    /// (world units like the rounds', its height in viewZ) flying `heading`, `pitch`, `roll`.
    pub(crate) fn round_in_box(
        b: &Bullet,
        at: (i32, i32, i32),
        hb: HitBox,
        (heading, pitch, roll): (i32, i32, i32),
    ) -> bool {
        let (p0, p1) = path_m(b);
        let axes = attitude_axes(heading, pitch, roll);
        let base = [at.0 as f64 * WU_METRES, at.1 as f64 * WU_METRES, view_z_m(at.2 as f64)];
        let centre: [f64; 3] = std::array::from_fn(|i| base[i] + axes[2][i] * hb.up);
        // (Far from it: no need to look closer.)
        let reach = hb.half.iter().map(|h| h * h).sum::<f64>().sqrt()
            + (0..3).map(|i| (p1[i] - p0[i]).powi(2)).sum::<f64>().sqrt();
        if (0..3).map(|i| (p1[i] - centre[i]).powi(2)).sum::<f64>() > reach * reach {
            return false;
        }
        segment_box(p0, p1, centre, axes, hb.half).is_some()
    }

    /// Realistic damage: where (fine units x, y) a round of the active pilot's low over the
    /// ground strikes a ground unit or an object gun rounds damage on its path this frame, if
    /// it does (the nearest along it).
    pub(crate) fn round_strikes_ground(&mut self, b: &Bullet) -> Option<(i32, i32)> {
        if b.x == 0 {
            return None;
        }
        let hills = self.hills();
        if b.alt.min(b.alt - b.vz) - b.ground(&hills) > LOW_FT * ROUND_FINE {
            return None;
        }
        let (p0, p1) = path_m(b);
        let near = |c: [f64; 2]| {
            let (vx, vy) = (p1[0] - p0[0], p1[1] - p0[1]);
            let len2 = (vx * vx + vy * vy).max(1e-9);
            let k = (((c[0] - p0[0]) * vx + (c[1] - p0[1]) * vy) / len2).clamp(0.0, 1.0);
            (p0[0] + k * vx - c[0]).hypot(p0[1] + k * vy - c[1]) < NEAR_M
        };
        let ground_m = |sim: &Self, c: [f64; 2]| {
            let (x, y) = ((c[0] / M_PER_MAP).floor() as i32, (c[1] / M_PER_MAP).floor() as i32);
            view_z_m(sim.ground_z(x, y) as f64)
        };
        let mut best: Option<f64> = None;
        let anti = crate::cannon::anti_armour(&self.pl);
        for u in self.units.iter().filter(|u| !u.destroyed && !u.gone) {
            if crate::cannon::unit_toughness(u.kind, anti).is_none() {
                continue;
            }
            let (c, heading) = unit_place(u);
            if !near(c) {
                continue;
            }
            let [hw, hl, h] = ground_unit(u.kind);
            let z = ground_m(self, c);
            let t = match heading {
                Some(hd) => {
                    let (s, co) = hd.sin_cos();
                    let axes = [[co, s, 0.0], [s, -co, 0.0], [0.0, 0.0, 1.0]];
                    segment_box(p0, p1, [c[0], c[1], z + h / 2.0], axes, [hw, hl, h / 2.0])
                }
                None => segment_cylinder(p0, p1, [c[0], c[1], z], (hw + hl) / 2.0, h),
            };
            if let Some(t) = t {
                best = Some(best.map_or(t, |b: f64| b.min(t)));
            }
        }
        // The object standing where the path ends and where it starts (the tile objects are
        // found by place).
        for p in [p1, p0] {
            let (mx, my) = ((p[0] / M_PER_MAP).floor() as i32, (p[1] / M_PER_MAP).floor() as i32);
            let o = self.find_object_at(mx, my);
            if o < 0 || self.obj(o).flags & oflags::DESTROYED != 0 || self.gun_effect(o) == 0 {
                continue;
            }
            if !self.tile_is_intact(&self.pl.last_tile) {
                continue;
            }
            let c = self.object_place(o);
            let (r, h) = object(self.category(o));
            let z = if matches!(self.category(o), 12 | 13) { 0.0 } else { ground_m(self, c) };
            if let Some(t) = segment_cylinder(p0, p1, [c[0], c[1], z], r, h) {
                best = Some(best.map_or(t, |b: f64| b.min(t)));
            }
        }
        let t = best?;
        let p: [f64; 3] = std::array::from_fn(|i| p0[i] + (p1[i] - p0[i]) * t);
        Some(fine_xy(p))
    }

    /// Where object `o` stands (metres east, south): its tile object's exact place when it is
    /// one (the last found, `find_object_at`).
    pub(crate) fn object_place(&self, o: i32) -> [f64; 2] {
        match self.pl.last_tile.filter(|_| o == 0 || self.tiles.is_some()) {
            Some(t) => [t.wx as f64 * WU_METRES, (0x10_0000 - t.wy) as f64 * WU_METRES],
            None => {
                let ob = self.obj(o);
                [ob.x as f64 * M_PER_MAP, ob.y as f64 * M_PER_MAP]
            }
        }
    }

    /// Realistic damage: a round of the active pilot's struck object `o` where it came down
    /// (fine units): inside its outline.
    pub(crate) fn round_struck_object(&self, o: i32, (x, y): (i32, i32)) -> bool {
        let f = ROUND_FINE as f64;
        let p = [x as f64 / f * WU_METRES, y as f64 / f * WU_METRES];
        let c = self.object_place(o);
        let (r, _) = object(self.category(o));
        (p[0] - c[0]).hypot(p[1] - c[1]) <= r + MARGIN_M
    }

    /// Realistic damage: a round came down on ground unit `u` at map point (`x`, `y`): inside
    /// its outline.
    pub(crate) fn round_struck_unit(u: &GroundUnit, (x, y): (f64, f64)) -> bool {
        unit_holds(u, [x * M_PER_MAP, y * M_PER_MAP], MARGIN_M)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    #[test]
    fn a_segment_enters_a_box_only_through_it() {
        let half = [5.0, 8.0, 2.0];
        // Straight through, from 20 m out: enters at a quarter of the way (15 m of 60).
        let t = segment_box([-20.0, 0.0, 0.0], [40.0, 0.0, 0.0], [0.0; 3], AXES, half);
        assert!((t.unwrap() - 0.25).abs() < 1e-9);
        // Over it by a metre, beside it, short of it.
        assert!(segment_box([-20.0, 0.0, 3.0], [40.0, 0.0, 3.0], [0.0; 3], AXES, half).is_none());
        assert!(segment_box([-20.0, 9.0, 0.0], [40.0, 9.0, 0.0], [0.0; 3], AXES, half).is_none());
        assert!(segment_box([-60.0, 0.0, 0.0], [-6.0, 0.0, 0.0], [0.0; 3], AXES, half).is_none());
        // Starting inside it.
        assert_eq!(segment_box([0.0; 3], [1.0, 1.0, 1.0], [0.0; 3], AXES, half), Some(0.0));
    }

    #[test]
    fn a_segment_enters_a_cylinder_from_the_side_or_the_top() {
        // From the side, a metre up: at 10 m of 40.
        let t = segment_cylinder([-20.0, 0.0, 1.0], [20.0, 0.0, 1.0], [0.0; 3], 10.0, 3.0);
        assert!((t.unwrap() - 0.25).abs() < 1e-9);
        // Coming down on it.
        let t = segment_cylinder([0.0, 0.0, 10.0], [0.0, 0.0, -10.0], [0.0; 3], 2.0, 4.0);
        assert!((t.unwrap() - 0.3).abs() < 1e-9);
        // Over it, beside it.
        assert!(
            segment_cylinder([-20.0, 0.0, 5.0], [20.0, 0.0, 5.0], [0.0; 3], 10.0, 3.0).is_none()
        );
        assert!(
            segment_cylinder([-20.0, 11.0, 1.0], [20.0, 11.0, 1.0], [0.0; 3], 10.0, 3.0).is_none()
        );
    }

    /// A round through an aircraft's box hits it; one passing 20 m beside it (inside the classic
    /// hit radius) misses.
    #[test]
    fn a_round_must_pass_through_the_aircraft() {
        let hb = HitBox { half: [5.0, 8.0, 2.0], up: 1.0 };
        let at = (100_000, 100_000, 1000);
        let f = ROUND_FINE;
        // Flying east level with the aircraft's middle, 100 world units a frame.
        let round = |south_m: f64, up_ft: i32| Bullet {
            x: (at.0 + 50) * f,
            y: (at.1 as f64 + south_m / WU_METRES) as i32 * f,
            alt: (at.2 + up_ft) * f,
            vx: 100 * f,
            vy: 0,
            vz: 0,
        };
        let level = (0, 0, 0);
        assert!(Sim::round_in_box(&round(0.0, 3), at, hb, level));
        assert!(!Sim::round_in_box(&round(20.0, 3), at, hb, level));
        // Over it: 30 ft up is 9 m, its top is 3 m up.
        assert!(!Sim::round_in_box(&round(0.0, 30), at, hb, level));
        // Banked 90 degrees its span stands up: 15 ft (4.6 m) up hits.
        assert!(Sim::round_in_box(&round(0.0, 15), at, hb, (0, 0, 0x4000)));
        assert!(!Sim::round_in_box(&round(0.0, 15), at, hb, level));
    }

    /// A vehicle's outline lies along its heading.
    #[test]
    fn a_vehicle_is_struck_inside_its_outline() {
        let mut u = GroundUnit { kind: GroundKind::ArmyTruck, ..Default::default() };
        // Heading north at 1000 m east, 1000 m north.
        u.fine = Some(crate::aaa::Fine { e: 1000.0, n: 1000.0, heading: 0.0 });
        let (x, y) = u.map_xy();
        let at = |east: f64, south: f64| (x + east / M_PER_MAP, y + south / M_PER_MAP);
        // 3 m ahead of its middle (it is 7.2 m long, 2.5 m wide), 3 m to its side.
        assert!(Sim::round_struck_unit(&u, at(0.0, -3.0)));
        assert!(!Sim::round_struck_unit(&u, at(3.0, 0.0)));
        // Heading east: the other way round.
        u.fine =
            Some(crate::aaa::Fine { e: 1000.0, n: 1000.0, heading: std::f32::consts::FRAC_PI_2 });
        assert!(!Sim::round_struck_unit(&u, at(0.0, -3.0)));
        assert!(Sim::round_struck_unit(&u, at(3.0, 0.0)));
    }

    /// The aircraft's boxes are about their real sizes.
    #[test]
    fn the_boxes_fit_the_models() {
        let f15 = aircraft(21).unwrap();
        assert!((f15.half[0] * 2.0 - 13.0).abs() < 0.5, "F-15 span {}", f15.half[0] * 2.0);
        assert!((f15.half[1] * 2.0 - 19.4).abs() < 0.5, "F-15 length {}", f15.half[1] * 2.0);
        let c5 = aircraft(30).unwrap();
        assert!(c5.half[0] * 2.0 > 60.0);
    }
}
