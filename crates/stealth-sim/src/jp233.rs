//! The Tornado's JP233 airfield attack dispenser, simplified for the game.
//!
//! A JP233 stays on its pylon: the fire button with it selected sets it going, and for
//! `DISPENSE_SECS` it throws its submunitions down out of its tubes as the aircraft flies on,
//! laying them in a strip some 500 m long behind it. Each comes down on a small chute that
//! takes its speed off; the empty dispenser stays on its pylon (the station has no round left).
//!
//! - The SG-357 runway cratering bomblets, along the middle of the strip, go off as they hit:
//!   a runway they crater often enough is put out of action, and anything they land by
//!   (vehicles, parked aircraft, launchers) is likely destroyed. Every crater more, and the
//!   mines lying on the runway, make its repair longer ([`SimEvent::RunwayHit`]).
//! - The HB-876 area denial mines, spread wider, lie where they land and fire at the first
//!   enemy vehicle to come near; one landing next to a vehicle fires at once. Those left blow
//!   themselves up after a while.
//!
//! No two fall alike: they leave the tubes at their own moment, thrown a little harder or
//! softer, and their chutes open sooner or later and brake them more or less, so they come down
//! scattered over the strip, not in rows.
//!
//! It is meant for a level run low over the target: above `MAX_FT` over the ground the
//! submunitions would drift all over the place, so it refuses.
//!
//! Positions are in metres east, north and up (like [`crate::paradrop`]).

use serde::{Deserialize, Serialize};
use stealth_i18n::text;

use crate::Sim;
use crate::aaa::{GroundKind, M_PER_MAP};
use crate::types::*;

/// The JP233's weapon type: a dispenser a round.
pub const JP233_WEAPON: i32 = 30;
/// The highest it may be used from (ft over the ground).
pub const MAX_FT: i32 = 1000;
/// Seconds a dispenser throws out its load.
pub const DISPENSE_SECS: f64 = 2.0;
/// Submunitions in a dispenser, as in the real one: the cratering bomblets and the mines.
pub const CRATERING: u8 = 30;
pub const MINES: u8 = 215;
/// Seconds from leaving the tube to the chute opening (and up to so much more); the chute's
/// sink (m/s) and how fast it takes the forward speed off (1/s), and how much either differs
/// from one submunition to the next (a share).
const CHUTE_SECS: f32 = 0.12;
const CHUTE_LATE: f32 = 0.25;
const CHUTE_SINK: f32 = 18.0;
const CHUTE_DRAG: f32 = 1.6;
const CHUTE_DIFFERS: f32 = 0.15;
const GRAVITY: f32 = 9.81;
/// The dispenser under its lugs (where the station point is): the middle of its tubes behind
/// them and its depth (m).
const TUBES_AFT_M: f64 = 1.9;
const DEPTH_M: f64 = 0.6;
/// Thrown out of the tubes: down (m/s, more or less by so much), and across and along the
/// strip at most (m/s; most of them less): the craters narrowly, the mines wide.
const EJECT_DOWN: f32 = 12.0;
const EJECT_DIFFERS: f32 = 4.0;
const SPREAD_CRATER: [f32; 2] = [26.0, 8.0];
const SPREAD_MINE: [f32; 2] = [75.0, 20.0];
/// A cratering bomblet's blast: vehicles destroyed within this (m), the odds (percent) for a
/// tank and anything else, and the reach (m) to an object it may wreck.
const CRATER_BLAST_M: f64 = 18.0;
const CRATER_KILL_TANK: i32 = 35;
const CRATER_KILL_OTHER: i32 = 85;
const CRATER_OBJECT_M: f64 = 30.0;
/// Craters a runway takes before it is out of action, and the margin (m) round a runway a
/// crater still counts in.
pub const RUNWAY_CRATERS: u8 = 3;
const RUNWAY_MARGIN_M: f64 = 10.0;
/// A mine: a vehicle within this (m) sets it off; the odds (percent) its charge destroys a
/// tank and anything else; the reach (m) to an object it lands by.
const MINE_TRIGGER_M: f64 = 9.0;
const MINE_KILL_TANK: i32 = 70;
const MINE_KILL_OTHER: i32 = 95;
const MINE_OBJECT_M: f64 = 12.0;
/// Seconds a mine lies before it destroys itself: at least, and the spread over that.
const MINE_LIFE_SECS: i32 = 40;
const MINE_LIFE_SPREAD: i32 = 80;

const FT: f64 = 0.3048;
const M_PER_WU: f64 = M_PER_MAP / 32.0;

/// What a submunition is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Kind {
    /// An SG-357 runway cratering bomblet.
    #[default]
    Crater,
    /// An HB-876 area denial mine.
    Mine,
}

/// A submunition on its way down.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Bomblet {
    /// Drawn as the same one from frame to frame.
    pub id: u16,
    pub kind: Kind,
    /// Position and velocity (m, m/s: east, north, up).
    pub p: [f32; 3],
    pub v: [f32; 3],
    /// Seconds since it left the dispenser.
    pub t: f32,
    /// The pilot who dropped it.
    pub owner: u8,
}

impl Bomblet {
    /// Its chute is out.
    pub fn open(&self) -> bool {
        self.t >= self.opens()
    }

    /// When its chute opens (s since it left the dispenser): its own moment.
    fn opens(&self) -> f32 {
        CHUTE_SECS + CHUTE_LATE * self.own(0)
    }

    /// A share (0..1) of its own, the same all its way down (`k`: which one).
    fn own(&self, k: u32) -> f32 {
        let h = (self.id as u32 + 1).wrapping_mul(0x9E37_79B1).rotate_left(11 * k + 7);
        (h.wrapping_mul(0x85EB_CA6B) >> 16) as f32 / 65535.0
    }

    /// Falls `dt` s on: free until its chute opens, then braked by it.
    fn fall(&mut self, dt: f32) {
        self.t += dt;
        let open = (self.t - self.opens()).clamp(0.0, dt);
        let free = dt - open;
        self.p[2] += (self.v[2] - 0.5 * GRAVITY * free) * free;
        self.v[2] -= GRAVITY * free;
        for a in 0..2 {
            self.p[a] += self.v[a] * free;
        }
        let differs = |x: f32| 1.0 + CHUTE_DIFFERS * (2.0 * x - 1.0);
        let drag = CHUTE_DRAG * differs(self.own(1));
        let sink = CHUTE_SINK * differs(self.own(2));
        let k = (-drag * open).exp();
        for a in 0..2 {
            self.p[a] += self.v[a] * (1.0 - k) / drag;
            self.v[a] *= k;
        }
        self.v[2] += (-sink - self.v[2]) * (1.0 - (-3.0 * open).exp());
        self.p[2] += self.v[2] * open;
    }
}

/// A mine lying on the ground.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Mine {
    pub id: u16,
    /// Where it lies (m: east, north, up).
    pub p: [f32; 3],
    pub owner: u8,
    /// Seconds before it destroys itself.
    pub left: f32,
}

/// A dispenser at work: its pilot, its station, the submunitions still in it, the time it has
/// been going.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Run {
    pub owner: u8,
    pub station: u8,
    pub craters: u8,
    pub mines: u8,
    pub t: f32,
}

/// What pilot `owner`'s JP233s laid on runway object `object`: the craters since it was
/// closed, the mines.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Laid {
    pub object: u16,
    pub owner: u8,
    pub craters: u16,
    pub mines: u16,
}

/// Every JP233 at work, its submunitions in the air, its mines on the ground.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Jp233 {
    pub runs: Vec<Run>,
    pub bomblets: Vec<Bomblet>,
    pub mines: Vec<Mine>,
    /// Craters in each runway object so far (only the host's simulation keeps them).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cratered: Vec<(u16, u8)>,
    /// What was laid on the runways by the submunitions coming down (the host's too),
    /// reported when all are down.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub laid: Vec<Laid>,
    #[serde(default)]
    pub next_id: u16,
}

impl Jp233 {
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
            && self.bomblets.is_empty()
            && self.mines.is_empty()
            && self.cratered.is_empty()
            && self.laid.is_empty()
    }

    fn id(&mut self) -> u16 {
        self.next_id = self.next_id.wrapping_add(1);
        self.next_id
    }

    /// What the other pilots' simulations draw: the dispensers, submunitions and mines.
    pub fn for_clients(&self) -> Jp233 {
        Jp233 { cratered: Vec::new(), laid: Vec::new(), ..self.clone() }
    }

    /// Pilot `owner`'s dispenser on station `station` is at work.
    pub fn running(&self, owner: u8, station: usize) -> bool {
        self.runs.iter().any(|r| r.owner == owner && r.station as usize == station)
    }
}

/// Fine units (`ROUND_FINE` world units; true altitude in fine ft) of a point in metres.
fn fine(p: [f32; 3]) -> (i32, i32, i32) {
    let f = ROUND_FINE as f64;
    let wu = |m: f32| m as f64 / M_PER_WU;
    (
        (wu(p[0]) * f).round() as i32,
        ((0x10_0000 as f64 - wu(p[1])) * f).round() as i32,
        (p[2] as f64 / FT * f).round() as i32,
    )
}

/// A ground unit's position (m east, north).
fn unit_metres(u: &crate::aaa::GroundUnit) -> [f64; 2] {
    let (x, y) = u.map_xy();
    [x * M_PER_MAP, (0x8000 as f64 - y) * M_PER_MAP]
}

impl Sim {
    /// The JP233s at work and their submunitions (for drawing).
    pub fn jp233(&self) -> &Jp233 {
        &self.jp233
    }

    /// The fire button with the JP233 selected: the dispenser with the most left in it starts,
    /// low enough over the ground.
    pub(crate) fn release_jp233(&mut self) {
        let (w, count) = self.selected_weapon();
        if count <= 0 {
            return;
        }
        if self.height_above_ground() > MAX_FT {
            self.sound(0x20, 1);
            self.msg(text!("sim-jp233-too-high", feet = MAX_FT));
            return;
        }
        let me = self.pl.id;
        let Some(station) = (0..self.pl.bays.len()).find(|&i| {
            self.pl.bays[i].0 == w && self.pl.bays[i].1 > 0 && !self.jp233.running(me, i)
        }) else {
            return;
        };
        self.jp233.runs.push(Run {
            owner: me,
            station: station as u8,
            craters: CRATERING,
            mines: MINES,
            t: 0.0,
        });
        self.sound(0x10, 1);
        self.msg(text!("sim-jp233-dispensing"));
    }

    /// The ground (m) under a point (m east, north).
    fn jp233_ground(&self, e: f64, n: f64) -> f64 {
        let (x, y) = (e / M_PER_WU, 0x10_0000 as f64 - n / M_PER_WU);
        self.slam_ground(x, y) * FT
    }

    /// Where the active pilot's station `station` hangs its dispenser (m east, north, up) and
    /// the aircraft's velocity (m/s).
    fn jp233_motion(&self, station: usize) -> ([f64; 3], [f64; 3]) {
        let p = &self.pl.p;
        let v = crate::ballistics::release_velocity(p.heading, p.velocity, p.climb);
        // The world's ft/s east, south, up to m/s east, north, up.
        let v = [v[0] * M_PER_WU, -v[1] * M_PER_WU, v[2] * FT];
        let at = self.station_point(station).unwrap_or([
            p.wx as f64,
            (0x10_0000 - p.wy) as f64,
            p.alt as f64 - 5.0,
        ]);
        ([at[0] * M_PER_WU, (0x10_0000 as f64 - at[1]) * M_PER_WU, at[2] * FT], v)
    }

    /// One frame of the JP233s: the dispensers throwing out their loads, the submunitions
    /// coming down, the mines lying in wait (the host's; a mirror draws what it is sent).
    pub(crate) fn update_jp233(&mut self, present: &[usize]) {
        if self.jp233.is_empty() || self.mirror {
            return;
        }
        let dt = 1.0 / self.fs.max(1) as f64;
        let back = self.pl.id as usize;
        // The dispensers at work, from their aircraft.
        for k in 0..self.jp233.runs.len() {
            let r = self.jp233.runs[k];
            let owner = r.owner as usize;
            if !present.contains(&owner) {
                self.jp233.runs[k].craters = 0;
                self.jp233.runs[k].mines = 0;
                continue;
            }
            self.activate(owner);
            let (p, v) = self.jp233_motion(r.station as usize);
            let t = r.t as f64 + dt;
            // What should be out by now, evenly over the run.
            let due = |all: u8| (all as f64 * (t / DISPENSE_SECS).min(1.0)).round() as u8;
            let craters = CRATERING - r.craters;
            let mines = MINES - r.mines;
            let out = [
                (Kind::Crater, due(CRATERING).saturating_sub(craters)),
                (Kind::Mine, due(MINES).saturating_sub(mines)),
            ];
            let h = v[0].atan2(v[1]);
            let (side_e, side_n) = (h.cos(), -h.sin());
            for (kind, n) in out {
                for _ in 0..n {
                    let spread = match kind {
                        Kind::Crater => SPREAD_CRATER,
                        Kind::Mine => SPREAD_MINE,
                    };
                    // Most of them near the middle of the spread.
                    let mut thrown =
                        || (self.rng.random(1001) + self.rng.random(1001) - 1000) as f32 / 1000.0;
                    let across = thrown() * spread[0];
                    let ahead = thrown() * spread[1];
                    let down = EJECT_DOWN + thrown() * EJECT_DIFFERS;
                    // Out at some moment of the frame.
                    let ago = self.rng.random(1000) as f32 / 1000.0 * dt as f32;
                    // Out of the tubes along the dispenser's underside: it reaches from 1.4 m
                    // ahead of its lugs to 5.2 m behind them.
                    let along = (self.rng.random(500) - 250) as f64 / 100.0 - TUBES_AFT_M;
                    let speed = v[0].hypot(v[1]).max(1.0);
                    let at =
                        [p[0] + v[0] / speed * along, p[1] + v[1] / speed * along, p[2] - DEPTH_M];
                    let id = self.jp233.id();
                    let mut b = Bomblet {
                        id,
                        kind,
                        // Where the aircraft was then.
                        p: std::array::from_fn(|a| at[a] as f32 - v[a] as f32 * ago),
                        v: [
                            v[0] as f32 + (side_e * across as f64 + h.sin() * ahead as f64) as f32,
                            v[1] as f32 + (side_n * across as f64 + h.cos() * ahead as f64) as f32,
                            v[2] as f32 - down,
                        ],
                        t: 0.0,
                        owner: r.owner,
                    };
                    b.fall(ago);
                    self.jp233.bomblets.push(b);
                }
            }
            let run = &mut self.jp233.runs[k];
            run.t = t as f32;
            run.craters -= out[0].1.min(run.craters);
            run.mines -= out[1].1.min(run.mines);
        }
        // Empty dispensers are done (they stay on their pylons, no round left).
        let mut k = 0;
        while k < self.jp233.runs.len() {
            let r = self.jp233.runs[k];
            if r.craters > 0 || r.mines > 0 {
                k += 1;
                continue;
            }
            self.jp233.runs.remove(k);
            if present.contains(&(r.owner as usize)) {
                self.activate(r.owner as usize);
                if let Some(b) = self.pl.bays.get_mut(r.station as usize) {
                    b.1 = (b.1 - 1).max(0);
                }
            }
        }
        // The submunitions on their chutes.
        let mut landed = Vec::new();
        let dtf = dt as f32;
        let mut bomblets = std::mem::take(&mut self.jp233.bomblets);
        bomblets.retain_mut(|b| {
            b.fall(dtf);
            let ground = self.jp233_ground(b.p[0] as f64, b.p[1] as f64) as f32;
            if b.p[2] <= ground {
                b.p[2] = ground;
                landed.push(*b);
                return false;
            }
            true
        });
        self.jp233.bomblets = bomblets;
        for b in landed {
            match b.kind {
                Kind::Crater => self.crater(&b),
                Kind::Mine => self.mine_lands(&b),
            }
        }
        self.report_laid();
        // The mines lying in wait: only the vehicles about them need a closer look.
        let about = self.vehicles_about_mines();
        let mut k = 0;
        while k < self.jp233.mines.len() {
            let m = self.jp233.mines[k];
            let left = m.left - dtf;
            if left <= 0.0 {
                self.jp233.mines.remove(k);
                self.emit(SimEvent::Jp233Burst { at: fine(m.p), crater: false, kill: false });
                continue;
            }
            self.jp233.mines[k].left = left;
            if !about.is_empty()
                && let Some(u) = self.vehicle_near(m.p, MINE_TRIGGER_M, &about)
            {
                self.jp233.mines.remove(k);
                self.mine_fires(&m, u);
                continue;
            }
            k += 1;
        }
        self.activate(back);
    }

    /// Ground unit `k` is an enemy vehicle a mine fires at.
    fn sets_off_mines(&self, k: usize) -> bool {
        let u = &self.units[k];
        !u.destroyed
            && !u.gone
            && !matches!(u.kind, GroundKind::Manpads | GroundKind::DroneCenter)
            && !u.kind.structure()
            && !u.kind.ship()
            && !self.aaa_blue(k)
    }

    /// The enemy vehicles in the box round all the mines lying in wait.
    fn vehicles_about_mines(&self) -> Vec<usize> {
        if self.jp233.mines.is_empty() {
            return Vec::new();
        }
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for m in &self.jp233.mines {
            for a in 0..2 {
                lo[a] = lo[a].min(m.p[a] as f64 - MINE_TRIGGER_M);
                hi[a] = hi[a].max(m.p[a] as f64 + MINE_TRIGGER_M);
            }
        }
        (0..self.units.len())
            .filter(|&k| {
                let at = unit_metres(&self.units[k]);
                (0..2).all(|a| (lo[a]..=hi[a]).contains(&at[a])) && self.sets_off_mines(k)
            })
            .collect()
    }

    /// The nearest enemy vehicle of the ground units `among` within `reach` m of `p`.
    fn vehicle_near(&self, p: [f32; 3], reach: f64, among: &[usize]) -> Option<usize> {
        let (e, n) = (p[0] as f64, p[1] as f64);
        among
            .iter()
            .map(|&k| {
                let at = unit_metres(&self.units[k]);
                (k, (at[0] - e).hypot(at[1] - n))
            })
            .filter(|&(k, d)| d < reach && self.sets_off_mines(k))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }

    /// Ground unit `k` destroyed by pilot `owner`'s JP233.
    fn jp233_kills_unit(&mut self, k: usize, owner: u8) {
        if self.units[k].destroyed {
            return;
        }
        self.activate(owner as usize);
        let u = self.units[k];
        self.units[k].destroyed = true;
        self.units[k].burst = 0;
        let blue = self.aaa_blue(k);
        self.msg(text!("sim-destroyed", target = u.kind.name_on(blue)));
        self.emit(SimEvent::AaaDestroyed { unit: k, by: Some(owner) });
    }

    /// World object `k` destroyed by pilot `owner`'s JP233.
    fn jp233_kills_object(&mut self, k: usize, owner: u8) {
        if self.objects[k].flags & oflags::DESTROYED != 0 {
            return;
        }
        self.activate(owner as usize);
        let long = self.weapon_types[(JP233_WEAPON as usize).min(self.weapon_types.len() - 1)]
            .long_name
            .clone();
        self.credit = Some(owner);
        self.destroy_ground(k as i32);
        self.credit = None;
        let place = self.place_name(k);
        self.msg(text!("sim-destroyed-by", target = place, weapon = long));
    }

    /// The world objects (not runways) the JP233 can harm within `reach` m of `p`.
    fn objects_near(&self, p: [f32; 3], reach: f64) -> Vec<usize> {
        let (e, n) = (p[0] as f64, p[1] as f64);
        (1..self.objects.len())
            .filter(|&k| {
                let o = &self.objects[k];
                if o.flags & oflags::DESTROYED != 0
                    || self.category(k as i32) == 1
                    || self.compat(JP233_WEAPON, k as i32) <= 0
                {
                    return false;
                }
                let at = crate::asw::object_metres(o);
                (at[0] - e).hypot(at[1] - n) < reach
            })
            .collect()
    }

    /// A cratering bomblet goes off: vehicles and objects by it, and a crater in the runway
    /// under it.
    fn crater(&mut self, b: &Bomblet) {
        let (e, n) = (b.p[0] as f64, b.p[1] as f64);
        let mut kill = false;
        let near: Vec<usize> = (0..self.units.len())
            .filter(|&k| {
                let u = &self.units[k];
                !u.destroyed && !u.gone && {
                    let at = unit_metres(u);
                    (at[0] - e).hypot(at[1] - n) < CRATER_BLAST_M
                }
            })
            .collect();
        for k in near {
            let odds = if self.units[k].kind.tank() { CRATER_KILL_TANK } else { CRATER_KILL_OTHER };
            if self.rng.random(100) < odds {
                self.jp233_kills_unit(k, b.owner);
                kill = true;
            }
        }
        for k in self.objects_near(b.p, CRATER_OBJECT_M) {
            if self.rng.random(100) < self.compat(JP233_WEAPON, k as i32) * 10 {
                self.jp233_kills_object(k, b.owner);
                kill = true;
            }
        }
        if let Some(k) = self.runway_under(JP233_WEAPON, e, n, RUNWAY_MARGIN_M) {
            if self.runway_closed(k) {
                self.laid_on(k, b.owner).craters += 1;
            } else {
                self.crater_runway(k, b.owner);
            }
        }
        self.emit(SimEvent::Jp233Burst { at: fine(b.p), crater: true, kill });
    }

    /// A crater in runway object `k`, still open: enough of them close it.
    fn crater_runway(&mut self, k: usize, owner: u8) {
        let all = &mut self.jp233.cratered;
        let i = all.iter().position(|c| c.0 as usize == k).unwrap_or_else(|| {
            all.push((k as u16, 0));
            all.len() - 1
        });
        all[i].1 = all[i].1.saturating_add(1);
        if all[i].1 >= RUNWAY_CRATERS {
            all.remove(i);
            self.jp233_kills_object(k, owner);
        }
    }

    /// The count of what pilot `owner`'s JP233s laid on runway object `k`.
    fn laid_on(&mut self, k: usize, owner: u8) -> &mut Laid {
        let all = &mut self.jp233.laid;
        let i = all.iter().position(|l| l.object as usize == k && l.owner == owner);
        let i = i.unwrap_or_else(|| {
            all.push(Laid { object: k as u16, owner, ..Default::default() });
            all.len() - 1
        });
        &mut all[i]
    }

    /// With the last submunition down: what they laid on the runways they closed (or that were
    /// closed before).
    fn report_laid(&mut self) {
        if self.jp233.laid.is_empty()
            || !self.jp233.runs.is_empty()
            || !self.jp233.bomblets.is_empty()
        {
            return;
        }
        for l in std::mem::take(&mut self.jp233.laid) {
            let k = l.object as usize;
            if !self.runway_closed(k) {
                continue;
            }
            self.activate(l.owner as usize);
            self.msg(self.runway_hit_text(JP233_WEAPON, k));
            self.emit(SimEvent::RunwayHit {
                object: k,
                weapon: JP233_WEAPON as u8,
                closing: false,
                craters: l.craters,
                mines: l.mines,
                by: Some(l.owner),
            });
        }
    }

    /// A mine comes down: by a vehicle it fires at once, by an object it may wreck it, else it
    /// lies in wait.
    fn mine_lands(&mut self, b: &Bomblet) {
        let mine = Mine {
            id: b.id,
            p: b.p,
            owner: b.owner,
            left: (MINE_LIFE_SECS + self.rng.random(MINE_LIFE_SPREAD)) as f32,
        };
        let (e, n) = (b.p[0] as f64, b.p[1] as f64);
        if let Some(k) = self.runway_under(JP233_WEAPON, e, n, 0.0) {
            self.laid_on(k, b.owner).mines += 1;
        }
        let all: Vec<usize> = (0..self.units.len()).collect();
        if let Some(u) = self.vehicle_near(b.p, MINE_TRIGGER_M * 0.5, &all) {
            self.mine_fires(&mine, u);
            return;
        }
        if let Some(&k) = self.objects_near(b.p, MINE_OBJECT_M).first() {
            let kill = self.rng.random(100) < self.compat(JP233_WEAPON, k as i32) * 10;
            if kill {
                self.jp233_kills_object(k, b.owner);
            }
            self.emit(SimEvent::Jp233Burst { at: fine(b.p), crater: false, kill });
            return;
        }
        self.jp233.mines.push(mine);
    }

    /// Mine `m` fires at ground unit `u`.
    fn mine_fires(&mut self, m: &Mine, u: usize) {
        let odds = if self.units[u].kind.tank() { MINE_KILL_TANK } else { MINE_KILL_OTHER };
        let kill = self.rng.random(100) < odds;
        if kill {
            self.jp233_kills_unit(u, m.owner);
        }
        self.emit(SimEvent::Jp233Burst { at: fine(m.p), crater: false, kill });
    }
}

/// The JP233s in the messages to the other pilots' machines (`#[serde(with)]`): hundreds of
/// submunitions, so each packed into a few bytes, its place to a decimetre from the first one's
/// of its group.
pub mod wire {
    use serde::de::{SeqAccess, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::{Bomblet, Jp233, Kind, Mine, Run};

    /// Steps to a metre, to a metre a second, to a second in the air.
    const PLACE: f32 = 10.0;
    const SPEED: f32 = 20.0;
    const TIME: f32 = 10.0;

    #[derive(Serialize, Deserialize)]
    struct Packed {
        runs: Vec<Run>,
        bomblets: Bytes,
        mines: Bytes,
        next_id: u16,
    }

    struct Bytes(Vec<u8>);

    impl Serialize for Bytes {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_bytes(&self.0)
        }
    }

    impl<'de> Deserialize<'de> for Bytes {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Bytes;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("bytes")
                }
                fn visit_bytes<E: serde::de::Error>(self, b: &[u8]) -> Result<Bytes, E> {
                    Ok(Bytes(b.to_vec()))
                }
                fn visit_byte_buf<E: serde::de::Error>(self, b: Vec<u8>) -> Result<Bytes, E> {
                    Ok(Bytes(b))
                }
                fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Bytes, A::Error> {
                    let mut out = Vec::new();
                    while let Some(b) = a.next_element()? {
                        out.push(b);
                    }
                    Ok(Bytes(out))
                }
            }
            d.deserialize_byte_buf(V)
        }
    }

    /// `items` in groups, each its first one's place, its number and its items: their places
    /// from it, then what `rest` writes.
    fn pack<T>(
        items: &[T],
        place: impl Fn(&T) -> [f32; 3],
        rest: impl Fn(&T, &mut Vec<u8>),
    ) -> Bytes {
        let mut out = Vec::new();
        let mut i = 0;
        while i < items.len() {
            let from = place(&items[i]);
            let off = |t: &T| place(t).into_iter().zip(from).map(|(c, f)| (c - f) * PLACE);
            let n = items[i..]
                .iter()
                .take(u16::MAX as usize)
                .take_while(|t| off(t).all(|d| d.abs() < i16::MAX as f32))
                .count()
                // (A place that is no number is still sent, by itself.)
                .max(1);
            from.iter().for_each(|c| out.extend(c.to_le_bytes()));
            out.extend((n as u16).to_le_bytes());
            for t in &items[i..i + n] {
                off(t).for_each(|d| out.extend((d.round() as i16).to_le_bytes()));
                rest(t, &mut out);
            }
            i += n;
        }
        Bytes(out)
    }

    /// Reads the bytes [`pack`] wrote; None past their end.
    struct Reader<'a>(&'a [u8]);

    impl Reader<'_> {
        fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
            let (a, rest) = self.0.split_first_chunk::<N>()?;
            self.0 = rest;
            Some(*a)
        }
        fn u8(&mut self) -> Option<u8> {
            self.take::<1>().map(|b| b[0])
        }
        fn u16(&mut self) -> Option<u16> {
            self.take().map(u16::from_le_bytes)
        }
        fn steps(&mut self, per: f32) -> Option<[f32; 3]> {
            let mut out = [0.0; 3];
            for c in &mut out {
                *c = i16::from_le_bytes(self.take()?) as f32 / per;
            }
            Some(out)
        }
    }

    fn unpack<T>(b: &Bytes, item: impl Fn([f32; 3], &mut Reader) -> Option<T>) -> Option<Vec<T>> {
        let mut r = Reader(&b.0);
        let mut out = Vec::new();
        while !r.0.is_empty() {
            let mut from = [0.0; 3];
            for c in &mut from {
                *c = f32::from_le_bytes(r.take()?);
            }
            for _ in 0..r.u16()? {
                let off = r.steps(PLACE)?;
                out.push(item(std::array::from_fn(|a| from[a] + off[a]), &mut r)?);
            }
        }
        Some(out)
    }

    pub fn serialize<S: Serializer>(jp: &Jp233, s: S) -> Result<S::Ok, S::Error> {
        Packed {
            runs: jp.runs.clone(),
            bomblets: pack(
                &jp.bomblets,
                |b| b.p,
                |b, out| {
                    out.extend(b.id.to_le_bytes());
                    out.extend([(b.kind == Kind::Mine) as u8, b.owner, (b.t * TIME).round() as u8]);
                    b.v.iter().for_each(|c| {
                        out.extend(((c * SPEED).round() as i16).to_le_bytes());
                    });
                },
            ),
            mines: pack(
                &jp.mines,
                |m| m.p,
                |m, out| {
                    out.extend(m.id.to_le_bytes());
                    out.extend([m.owner, m.left.round() as u8]);
                },
            ),
            next_id: jp.next_id,
        }
        .serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Jp233, D::Error> {
        let w = Packed::deserialize(d)?;
        let bomblets = unpack(&w.bomblets, |p, r| {
            Some(Bomblet {
                id: r.u16()?,
                kind: if r.u8()? == 0 { Kind::Crater } else { Kind::Mine },
                p,
                owner: r.u8()?,
                t: r.u8()? as f32 / TIME,
                v: r.steps(SPEED)?,
            })
        });
        let mines = unpack(&w.mines, |p, r| {
            Some(Mine { id: r.u16()?, p, owner: r.u8()?, left: r.u8()? as f32 })
        });
        let (Some(bomblets), Some(mines)) = (bomblets, mines) else {
            return Err(serde::de::Error::custom("JP233 submunitions cut short"));
        };
        Ok(Jp233 { runs: w.runs, bomblets, mines, next_id: w.next_id, ..Default::default() })
    }
}
