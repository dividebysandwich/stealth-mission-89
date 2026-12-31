//! Smooth motion between the server's frames.
//!
//! * [`Pace`]: another machine's clock as seen from here. What it sends comes late and unevenly;
//!   the middle of the last seconds' arrivals gives a clock that hardly moves with any one of
//!   them. (An aircraft at 500 kt is 17 m further on each frame: a clock that wavers by a
//!   tenth of a frame shakes it by 2 m against the player's own.)
//! * [`Playout`]: a client shows the server's frames a little behind the newest, at a steady
//!   pace, so packets that come late or bunched up don't make the world stutter. The delay
//!   follows the gap between the frames (the server sends a few a second) and their jitter.
//! * [`RemoteTrack`]: the other pilots' aircraft. Their reports carry the frame of the game
//!   they are from (`ReportMark`), so neither their way to the server nor their wait there
//!   shows. They are drawn where they are now: carried on from the newest report over the time
//!   it took to come here, a report that has it otherwise blended in.

use std::collections::{HashMap, VecDeque};

use bevy::math::{DVec3, Quat};
use stealth_sim::net::RemotePilot;
use stealth_sim::{PlayerView, ReportMark};

use crate::flight::Aircraft;

/// Seconds of arrivals a [`Pace`] is taken from.
const WINDOW: f64 = 6.0;
/// It gives way to them by this share of its own speed at most; faster while it is new.
const SLEW: f64 = 0.02;
const NEW_SLEW: f64 = 0.25;
const NEW: f64 = 1.5;
/// This many arrivals in a row off by this much (frames): the other clock was set anew (its
/// game or this one stood still).
const RESET_AFTER: usize = 8;
const RESET: f64 = 3.0;

/// A pilot is carried on this far past his newest report at most (frames, about a second).
const AHEAD: f64 = 15.0;
/// How long a turn goes on so, and a roll (frames).
const TURN_AHEAD: f64 = 5.0;
const ROLL_AHEAD: f64 = 2.0;
/// The hardest turn carried on (world units per frame per frame, about 12 g).
const MAX_ACCEL: f64 = 1.1;
/// A report that has him elsewhere than drawn is blended in over about this long (seconds).
const BLEND: f64 = 0.25;
/// Farther off than this (world units, 250 m) he is there at once.
const MAX_ERROR: f64 = 512.0;
/// How fast the longest wait for a report is forgotten (frames per frame).
const AGE_FADE: f64 = 0.004;
/// Samples kept per pilot.
const SAMPLES: usize = 16;
/// A jump this far (world units) or a gap this long (frames) between samples is a new start.
const JUMP: f64 = 16384.0;
const GAP: i32 = 45;

/// The other clock (frames) by the arrivals of what it stamps.
#[derive(Default)]
struct Pace {
    /// This side's clock (frames).
    here: f64,
    /// The arrivals: when, and how far the other clock is ahead of this one by them.
    seen: VecDeque<(f64, f64)>,
    /// The other clock less this one, as used.
    offset: Option<f64>,
    /// When the first arrival was.
    since: f64,
}

impl Pace {
    /// Something stamped `at` came in just now.
    fn arrived(&mut self, at: f64, fs: f64) {
        let ahead = at - self.here;
        self.seen.push_back((self.here, ahead));
        while self.seen.front().is_some_and(|s| self.here - s.0 > WINDOW * fs) {
            self.seen.pop_front();
        }
        let Some(offset) = self.offset else {
            self.offset = Some(ahead);
            self.since = self.here;
            return;
        };
        let last = self.seen.iter().rev().take(RESET_AFTER);
        let off = |sign: f64| last.clone().all(|s| (s.1 - offset) * sign > RESET);
        if self.seen.len() >= RESET_AFTER && (off(1.0) || off(-1.0)) {
            self.seen.drain(..self.seen.len() - RESET_AFTER);
            self.offset = Some(self.quantile(0.5));
            self.since = self.here;
        }
    }

    /// The arrivals' `q`th quantile (0: the latest one, 1: the earliest).
    fn quantile(&self, q: f64) -> f64 {
        let mut v: Vec<f64> = self.seen.iter().map(|s| s.1).collect();
        v.sort_by(f64::total_cmp);
        v.get(((v.len().max(1) - 1) as f64 * q).round() as usize).copied().unwrap_or(0.0)
    }

    /// `frames` go by here.
    fn advance(&mut self, frames: f64, fs: f64) {
        self.here += frames;
        let Some(offset) = self.offset else { return };
        let slew = if self.here - self.since < NEW * fs { NEW_SLEW } else { SLEW };
        let err = self.quantile(0.5) - offset;
        self.offset = Some(offset + (err / fs).clamp(-slew, slew) * frames);
    }

    /// The other clock now.
    fn now(&self) -> Option<f64> {
        self.offset.map(|o| self.here + o)
    }

    /// How much later than usual the late ones come (frames).
    fn spread(&self) -> f64 {
        self.quantile(0.5) - self.quantile(0.04)
    }
}

#[derive(Default)]
pub struct Playout {
    pace: Pace,
    /// The server frame shown now (fractional); None until the first frame.
    clock: Option<f64>,
    /// How far behind the server's frames as they arrive it is.
    delay: Option<f64>,
    /// Server frames of the last two frames applied.
    prev: u32,
    cur: u32,
    /// The newest frame received.
    newest: Option<u32>,
    /// Typical frames between received frames.
    gap: f64,
}

impl Playout {
    /// Frame `step` came in: false if it was here before (each comes once, in order, but
    /// waits in the inbox until it is due).
    pub fn received(&mut self, step: u32, fs: f64) -> bool {
        if let Some(n) = self.newest {
            let d = step.wrapping_sub(n) as i32;
            if d <= 0 {
                return false;
            }
            self.gap = self.gap * 0.9 + (d as f64).min(fs) * 0.1;
        } else {
            self.gap = 2.0;
        }
        self.newest = Some(step);
        self.pace.arrived(step as f64, fs);
        true
    }

    /// Time goes on: the clock runs at the server's pace, a frame gap and the late frames'
    /// margin behind them.
    pub fn advance(&mut self, secs: f64, fs: f64) {
        let frames = secs * fs;
        self.pace.advance(frames, fs);
        let want = (self.gap + self.pace.spread() + 0.5).clamp(1.0, 15.0);
        let d = self.delay.get_or_insert(want);
        *d += ((want - *d) / fs).clamp(-SLEW, SLEW) * frames;
        let (Some(c), Some(now)) = (self.clock.as_mut(), self.pace.now()) else { return };
        let target = now - *d;
        let err = target - *c;
        // A little faster or slower when it is off (it never stands still or runs back).
        *c = if err.abs() > 2.0 * fs {
            target
        } else {
            *c + err.clamp(0.75 * frames, 1.25 * frames)
        };
    }

    /// May the next frame be applied (the clock has reached the current one)?
    pub fn due(&self) -> bool {
        self.clock.is_none_or(|c| c >= self.cur as f64)
    }

    /// Frame `step` was applied: the server frames it moves the world by.
    pub fn applied(&mut self, step: u32) -> u32 {
        let Some(c) = self.clock else {
            self.clock = Some(step as f64);
            (self.prev, self.cur) = (step, step);
            return 1;
        };
        let gap = step.wrapping_sub(self.cur).max(1);
        (self.prev, self.cur) = (self.cur, step);
        // Far behind (a pause): show the new frame at once.
        if c < self.prev as f64 - 1.0 {
            self.clock = Some(self.prev as f64);
        }
        gap
    }

    /// How far (frames) the clock is past the last frame but one: how late the last one was
    /// applied.
    pub fn past(&self) -> f64 {
        self.clock.map_or(0.0, |c| (c - self.prev as f64).clamp(0.0, 2.0))
    }

    /// How far the clock is from the frame before the current one to it (0..1).
    pub fn alpha(&self) -> f32 {
        let Some(c) = self.clock else { return 1.0 };
        let span = self.cur.wrapping_sub(self.prev);
        if span == 0 {
            return 1.0;
        }
        ((c - self.prev as f64) / span as f64).clamp(0.0, 1.0) as f32
    }

    /// Server frames between the last two frames applied.
    pub fn span(&self) -> u32 {
        self.cur.wrapping_sub(self.prev).max(1)
    }
}

/// One report of a pilot: the frame of his game it is from, where he was and how he lay.
#[derive(Clone, Copy)]
struct Sample {
    frame: u32,
    /// World units (east, north, altitude).
    at: DVec3,
    rot: Quat,
    on_ground: bool,
}

/// A pilot's aircraft as drawn: world units (east, north, altitude) and attitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub at: DVec3,
    pub rot: Quat,
}

#[derive(Default)]
struct Pilot {
    samples: VecDeque<Sample>,
    pace: Pace,
    /// What is left of how far the newest reports had him from where he was drawn.
    error: DVec3,
    turned: Quat,
    /// How old the newest report gets before the next (frames).
    age: f64,
    /// How far behind his clock he is shown from inside his aircraft, following `age`.
    behind: Option<f64>,
    shown: Option<Shown>,
}

/// An aircraft's attitude from its angles (BAM).
fn attitude(v: &PlayerView) -> Quat {
    let a = |x: i32| (x as i16) as f32 * std::f32::consts::TAU / 65536.0;
    Aircraft::from_euler(a(v.heading), a(v.pitch), a(v.roll))
}

/// The turn from `a` to `b` the short way, `k` times.
fn turn(a: Quat, b: Quat, k: f64) -> Quat {
    let d = b * a.inverse();
    let d = if d.w < 0.0 { -d } else { d };
    Quat::from_scaled_axis(d.to_scaled_axis() * k as f32)
}

impl Pilot {
    /// Where he is at frame `t` of his game by the reports: between them, or carried on from
    /// the last at its speed and turn.
    fn at(&self, t: f64) -> Option<Shown> {
        let n = self.samples.back()?;
        let since = |s: &Sample| t - s.frame as f64;
        if self.samples.len() < 2 {
            return Some(Shown { at: n.at, rot: n.rot });
        }
        let i = self.samples.iter().position(|s| since(s) < 0.0);
        if let Some(i) = i {
            if i == 0 {
                let s = &self.samples[0];
                return Some(Shown { at: s.at, rot: s.rot });
            }
            let (a, b) = (&self.samples[i - 1], &self.samples[i]);
            let k = since(a) / b.frame.wrapping_sub(a.frame).max(1) as f64;
            return Some(Shown { at: a.at.lerp(b.at, k), rot: a.rot.slerp(b.rot, k as f32) });
        }
        let dt = since(n).min(AHEAD);
        let m = &self.samples[self.samples.len() - 2];
        let span = n.frame.wrapping_sub(m.frame).max(1) as f64;
        let mut v = (n.at - m.at) / span;
        let mut carry = DVec3::ZERO;
        if let Some(l) = self.samples.len().checked_sub(3).map(|i| &self.samples[i]) {
            let before = m.frame.wrapping_sub(l.frame).max(1) as f64;
            if span.max(before) <= 8.0 {
                let a = (v - (m.at - l.at) / before) / ((span + before) / 2.0);
                let a = a.clamp_length_max(MAX_ACCEL);
                v += a * (span / 2.0);
                let ta = dt.min(TURN_AHEAD);
                carry = a * (ta * dt - ta * ta / 2.0);
            }
        }
        let mut go = v * dt + carry;
        if n.on_ground {
            // On the ground he stays on it, and braking doesn't take him back.
            go.z = 0.0;
            if go.dot(n.at - m.at) < 0.0 {
                go = DVec3::ZERO;
            }
        }
        let rot = turn(m.rot, n.rot, dt.min(ROLL_AHEAD) / span) * n.rot;
        Some(Shown { at: n.at + go, rot })
    }
}

/// The other pilots' aircraft by their reports.
#[derive(Default)]
pub struct RemoteTrack {
    pilots: HashMap<u8, Pilot>,
    /// The pilot in whose aircraft the player sits: shown between his reports, a little late
    /// (the cockpit doesn't move with what is made up between them).
    pub aboard: Option<u8>,
}

impl RemoteTrack {
    /// Pilot `p`'s report came in, `way` frames old by its way here from the server.
    pub fn sample(&mut self, p: &RemotePilot, way: f64, fs: f64) {
        let ReportMark { frame, rest, age } = p.mark;
        let e = self.pilots.entry(p.id).or_default();
        let part = |k: usize| rest[k] as f64 / 256.0;
        let s = Sample {
            frame,
            at: DVec3::new(
                p.view.wx as f64 + part(0),
                p.view.wy as f64 + part(1),
                p.view.alt as f64 + part(2),
            ),
            rot: attitude(&p.view),
            on_ground: p.on_ground,
        };
        if let Some(n) = e.samples.back() {
            let d = frame.wrapping_sub(n.frame) as i32;
            if (-GAP..=0).contains(&d) {
                return;
            }
            if d.abs() > GAP || (s.at - n.at).abs().max_element() > JUMP {
                *e = Pilot::default();
            }
        }
        let now = e.pace.now();
        if let (Some(t), Some(n)) = (now, e.samples.back()) {
            e.age = e.age.max(t - n.frame as f64);
        }
        let was = now.and_then(|t| e.at(t));
        e.samples.push_back(s);
        while e.samples.len() > SAMPLES {
            e.samples.pop_front();
        }
        e.pace.arrived(frame as f64 + age as f64 / 16.0 + way, fs);
        // As drawn just now, whatever this one says: the difference goes bit by bit.
        if let (Some(was), Some(is)) = (was, e.pace.now().and_then(|t| e.at(t))) {
            e.error += was.at - is.at;
            e.turned = e.turned * was.rot * is.rot.inverse();
            if e.error.length() > MAX_ERROR {
                e.error = DVec3::ZERO;
                e.turned = Quat::IDENTITY;
            }
        }
    }

    /// Time goes on: where everybody is now.
    pub fn advance(&mut self, secs: f64, fs: f64) {
        for (id, p) in &mut self.pilots {
            p.pace.advance(secs * fs, fs);
            let left = (-secs / BLEND).exp();
            p.error *= left;
            p.turned = Quat::IDENTITY.slerp(p.turned, left as f32).normalize();
            p.age -= AGE_FADE * secs * fs;
            // The newest report is this old at least when the next comes.
            let want = p.age.clamp(0.0, 2.0 * AHEAD) + 0.5;
            let behind = p.behind.get_or_insert(want);
            *behind += ((want - *behind) / fs).clamp(-SLEW, SLEW) * secs * fs;
            let behind = *behind;
            let Some(t) = p.pace.now() else { continue };
            p.shown = if self.aboard == Some(*id) {
                p.at(t - behind)
            } else {
                p.at(t).map(|s| Shown { at: s.at + p.error, rot: (p.turned * s.rot).normalize() })
            };
        }
    }

    /// Only these pilots are still about.
    pub fn retain(&mut self, ids: &[u8]) {
        self.pilots.retain(|id, _| ids.contains(id));
    }

    /// Pilot `p`'s aircraft as drawn now (as the simulation has it without reports).
    pub fn shown(&self, p: &RemotePilot) -> Shown {
        self.pilots.get(&p.id).and_then(|t| t.shown).unwrap_or_else(|| {
            let v = &p.view;
            Shown { at: DVec3::new(v.wx as f64, v.wy as f64, v.alt as f64), rot: attitude(v) }
        })
    }

    /// [`Self::shown`] in the simulation's units.
    pub fn view(&self, p: &RemotePilot) -> PlayerView {
        let s = self.shown(p);
        let (h, pitch, roll) = Aircraft::angles(s.rot);
        let bam = |r: f32| (r / std::f32::consts::TAU * 65536.0).round() as i32;
        let [wx, wy, alt] = s.at.to_array().map(|v| v.round() as i32);
        PlayerView {
            wx,
            wy,
            mx: wx >> 5,
            my: 0x8000 - (wy >> 5),
            alt,
            view_z: crate::flight::view_z(s.at.z as f32) as i32,
            heading: bam(h) & 0xFFFF,
            pitch: bam(pitch),
            roll: bam(roll),
            height: alt,
            ..p.view
        }
    }

    /// How far (world units: east, north, up) pilot `p` is drawn from where the simulation's
    /// frame shown has him.
    pub fn shift(&self, p: &RemotePilot) -> DVec3 {
        self.shown(p).at - DVec3::new(p.view.wx as f64, p.view.wy as f64, p.view.alt as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stealth_net::reports::Reports;
    use stealth_sim::PlayerState;

    const FS: f64 = 15.0;
    /// 500 kt (world units a second).
    const SPEED: f64 = 527.0;

    /// Another player's flight, his reports to the server and the server's frames to this one,
    /// over lines that take `way` seconds and up to `jitter` more and lose a share `loss`.
    struct Lines {
        way: f64,
        jitter: f64,
        loss: f64,
        rng: u32,
    }

    impl Lines {
        fn random(&mut self) -> f64 {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            (self.rng % 10_000) as f64 / 10_000.0
        }

        fn arrival(&mut self, now: f64) -> f64 {
            if self.random() < self.loss {
                return f64::MAX;
            }
            now + self.way + self.jitter * self.random()
        }

        /// What this player sees of `path` (seconds to world units) at each drawn frame: the
        /// time, and how far off it is. `aboard`: from his gunner's seat.
        fn watch(&mut self, path: &dyn Fn(f64) -> DVec3, aboard: bool) -> Vec<(f64, DVec3)> {
            let step = 1.0 / FS;
            let (mut up, mut down) = (Vec::new(), Vec::new());
            let mut reports = Reports::default();
            let mut track = RemoteTrack { aboard: aboard.then_some(1), ..Default::default() };
            let mut pilot = RemotePilot { id: 1, ..Default::default() };
            let (mut sent, mut accum, mut drawn, mut served) = (0u32, 0.0, 0.0, 0u32);
            let mut seen = Vec::new();
            // Milliseconds; each machine draws or steps when its time has come.
            for ms in 0..40_000 {
                let now = ms as f64 / 1000.0;
                if ms % 17 == 0 {
                    accum += 0.017;
                    while accum >= step {
                        accum -= step;
                        sent += 1;
                        let at = path(now - accum);
                        let whole = at.round().as_ivec3();
                        let mut ps = PlayerState { x: whole.x, y: whole.y, ..Default::default() };
                        ps.altitude = whole.z as u16;
                        ps.mark.rest = ReportMark::rest_of(at.into(), whole.into());
                        up.push((self.arrival(now), sent, ps));
                    }
                }
                if now >= served as f64 * step {
                    served += 1;
                    up.retain(|(at, seq, ps)| {
                        if *at <= now {
                            reports.received(*seq, ps.clone(), &[]);
                        }
                        *at > now
                    });
                    if let Some(ps) = reports.step() {
                        let v = &mut pilot.view;
                        (v.wx, v.wy, v.alt) = (ps.x, ps.y, ps.altitude as i32);
                        pilot.mark = ps.mark;
                        let way = (self.way + self.jitter / 2.0) * FS + 0.5;
                        let age = reports.behind() as f64 + way;
                        pilot.mark.age = (age * 16.0).round() as u8;
                    }
                    if served.is_multiple_of(2) {
                        down.push((self.arrival(now), pilot.clone()));
                    }
                }
                if ms % 13 == 0 {
                    track.advance(now - drawn, FS);
                    drawn = now;
                    down.retain(|(at, p)| {
                        if *at <= now {
                            track.sample(p, (self.way + self.jitter / 2.0) * FS, FS);
                        }
                        *at > now
                    });
                    if now > 10.0 {
                        seen.push((now, track.shown(&pilot).at - path(now)));
                    }
                }
            }
            seen
        }
    }

    /// The mean distance off (m), and the largest shudder: how far from the mean of the second
    /// about it (m).
    fn off(seen: &[(f64, DVec3)]) -> (f64, f64) {
        let mean = seen.iter().map(|s| s.1.length()).sum::<f64>() / seen.len() as f64;
        let half = 38;
        let shudder = (half..seen.len() - half)
            .map(|i| {
                let about = &seen[i - half..=i + half];
                let m = about.iter().map(|s| s.1).sum::<DVec3>() / about.len() as f64;
                seen[i].1.distance(m)
            })
            .fold(0.0, f64::max);
        (mean * crate::world::WU, shudder * crate::world::WU)
    }

    #[test]
    fn others_fly_smoothly_at_a_200_ms_ping() {
        let straight = |t: f64| DVec3::new(SPEED * t, 0.37 * SPEED * t, 20_000.0);
        // A 5 g turn (49 m/s2).
        let rate = 49.0 / crate::world::WU / SPEED;
        let r = SPEED / rate;
        let round = |t: f64| DVec3::new(r * (rate * t).sin(), r * (rate * t).cos(), 9_000.0);
        for (jitter, loss) in [(0.0, 0.0), (0.03, 0.01), (0.06, 0.05)] {
            let mut lines = Lines { way: 0.1 - jitter / 2.0, jitter, loss, rng: 7 };
            let (mean, shudder) = off(&lines.watch(&straight, false));
            println!("straight, jitter {jitter}: {mean:.2} m off, shudder {shudder:.2} m");
            assert!(mean < 10.0 && shudder < 0.6, "{mean} {shudder}");
            let (mean, shudder) = off(&lines.watch(&round, false));
            println!("5 g turn, jitter {jitter}: {mean:.2} m off, shudder {shudder:.2} m");
            assert!(mean < 12.0 && shudder < 3.0, "{mean} {shudder}");
            let (mean, shudder) = off(&lines.watch(&straight, true));
            println!("aboard, jitter {jitter}: {mean:.2} m off, shudder {shudder:.2} m");
            assert!(mean < 200.0 && shudder < 1.5, "{mean} {shudder}");
        }
    }

    #[test]
    fn a_pilot_gone_quiet_is_carried_on_a_second_and_a_new_start_is_there_at_once() {
        let mut t = RemoteTrack::default();
        let mut p = RemotePilot { id: 1, ..Default::default() };
        for k in 1..40u32 {
            p.view.wx = k as i32 * 10;
            p.mark.frame = k;
            t.sample(&p, 0.0, FS);
            t.advance(1.0 / FS, FS);
        }
        for _ in 0..100 {
            t.advance(1.0 / FS, FS);
        }
        let x = t.shown(&p).at.x;
        assert!((x - 540.0).abs() < 2.0, "{x}");
        p.view.wx = 500_000;
        p.mark.frame += 100;
        t.sample(&p, 0.0, FS);
        t.advance(1.0 / FS, FS);
        assert_eq!(t.shown(&p).at.x, 500_000.0);
        // Without reports: where the simulation has him.
        t.retain(&[]);
        p.view.wx = 7;
        assert_eq!(t.view(&p).wx, 7);
    }

    #[test]
    fn the_drawn_attitude_reads_back() {
        let p = RemotePilot {
            view: PlayerView { heading: 0xE000, pitch: -0x500, roll: 0x2100, ..Default::default() },
            ..Default::default()
        };
        let v = RemoteTrack::default().view(&p);
        let near = |a: i32, b: i32| (a - b).abs() <= 1;
        assert!(near(v.heading, 0xE000) && near(v.pitch, -0x500) && near(v.roll, 0x2100), "{v:?}");
    }

    #[test]
    fn the_playout_keeps_a_steady_distance() {
        let mut p = Playout::default();
        let mut step = 0u32;
        let mut applied = Vec::new();
        let mut pending = VecDeque::new();
        // Frames every second server frame, every other pair arriving together.
        for f in 0..300 {
            let secs = 1.0 / FS;
            if f % 4 == 3 {
                for _ in 0..2 {
                    step += 2;
                    p.received(step, FS);
                    pending.push_back(step);
                }
            }
            p.advance(secs, FS);
            while p.due()
                && let Some(s) = pending.pop_front()
            {
                p.applied(s);
                applied.push((f, s));
            }
        }
        // Once settled, a frame is applied every other server frame, never two at once.
        let late: Vec<_> = applied.iter().filter(|(f, _)| *f > 100).collect();
        for w in late.windows(2) {
            assert!(w[1].0 > w[0].0, "{late:?}");
        }
        assert!(p.alpha() >= 0.0 && p.alpha() <= 1.0);
    }
}
