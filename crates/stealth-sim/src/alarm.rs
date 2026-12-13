//! The ALARM (the Tornado's air-launched anti-radiation missile), simplified for the game.
//!
//! Fired with a radar locked that it can home on (an enemy SAM site's radar, the lock valid),
//! it flies straight at that radar as the HARM does: the ordinary missile code flies it
//! (**direct mode**).
//!
//! Fired at anything else (another object, the targeting pod's ground point, a radar it cannot
//! lock), or with nothing locked, it goes into its **loiter mode** ([`Loiter`]): it climbs on
//! its motor toward that point (with nothing locked, a point straight ahead) until it is high
//! above it, opens its parachute there and hangs under it, sinking slowly, for about half a
//! minute while its seeker listens below. A radar coming on the air underneath, within the
//! cone it can still reach falling free with its fins steering it ([`REACH`]), makes it cut
//! the parachute away and fall onto that radar. If none comes on before its time is up it
//! destroys itself in the air.

use serde::{Deserialize, Serialize};

use crate::Sim;
use crate::math::approx;
use crate::types::*;
use stealth_i18n::text;

/// The point a loiter shot climbs over when nothing is locked: this far straight ahead (wu,
/// some 15 km).
const AHEAD: f64 = 30_000.0;
/// The height above the ground at its point it climbs to before it opens its chute
/// (altitude units, "ft").
pub const LOITER_HEIGHT: f64 = 30_000.0;
/// Speed on its motor (wu/s, about Mach 2), its turn rate and its steepest climb.
const CLIMB_SPEED: f64 = 1300.0;
const CLIMB_TURN_DEG: f64 = 10.0;
const CLIMB_GAMMA_DEG: f64 = 80.0;
/// It opens its chute once within this of its point (wu, horizontally) and that high, or when
/// its motor has burnt this long.
const OVER: f64 = 4000.0;
const BURN_SECS: f64 = 150.0;
/// Under the chute: the speed it sinks at (wu/s, about 20 m/s), how fast the chute slows it
/// (1/s), and for how long it hangs there listening (s).
const CHUTE_SINK: f64 = 40.0;
const CHUTE_DRAG: f64 = 2.0;
pub const CHUTE_SECS: f64 = 30.0;
/// It falls onto a radar no farther out to the side than this times its height above it
/// (some 30 degrees off the vertical: moderate steering on its fins).
pub const REACH: f64 = 0.6;
/// Falling free: its fastest (wu/s) and how fast its fins turn it (degrees/s).
const FALL_MAX: f64 = 1100.0;
const FALL_TURN_DEG: f64 = 15.0;
/// A radar this close to where it comes down (map units) is destroyed (as the warhead's effect
/// against it allows).
const BLAST_MAP: i32 = 4;

/// Where a loiter shot is in its program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Phase {
    /// Climbing on its motor toward its point.
    #[default]
    Climb,
    /// Hanging under its parachute, listening for a radar below.
    Chute,
    /// The chute cut away: falling onto the radar.
    Fall,
}

/// An ALARM in its loiter mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Loiter {
    pub phase: Phase,
    /// The point it loiters over (wu: east, south).
    pub tx: i32,
    pub ty: i32,
    /// The altitude it climbs to (altitude units).
    pub top: i32,
    /// Frames in its present phase.
    pub frames: i32,
    /// The radar (object index) it falls on; -1 none yet.
    pub radar: i32,
}

type V3 = [f64; 3];

fn len(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn norm(a: V3) -> V3 {
    let l = len(a).max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Heading (radians clockwise from north) and climb angle of a direction (east, south, up).
fn angles(d: V3) -> (f64, f64) {
    (d[0].atan2(-d[1]), d[2].atan2(d[0].hypot(d[1])))
}

fn from_angles(h: f64, g: f64) -> V3 {
    [g.cos() * h.sin(), -g.cos() * h.cos(), g.sin()]
}

fn wrap(d: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    (d + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI
}

/// Turns direction `d` toward `want` by at most `rate` radians in heading and in climb
/// (straight down or up the heading is free).
fn turn_toward(d: V3, want: V3, rate: f64) -> V3 {
    let (h, g) = angles(d);
    let (wh, wg) = angles(want);
    let h = if d[0].hypot(d[1]) < 1e-3 { wh } else { h + wrap(wh - h).clamp(-rate, rate) };
    let g = g + (wg - g).clamp(-rate, rate);
    from_angles(h, g)
}

/// Turns vector `d` toward `want` by at most `rate` radians (about the axis between them):
/// the fall's steering, which passes through the vertical without a turn of heading.
fn rotate_toward(d: V3, want: V3, rate: f64) -> V3 {
    let (d, want) = (norm(d), norm(want));
    let cos = (d[0] * want[0] + d[1] * want[1] + d[2] * want[2]).clamp(-1.0, 1.0);
    let angle = cos.acos();
    if angle <= rate {
        return want;
    }
    let t = rate / angle;
    norm([d[0] + (want[0] - d[0]) * t, d[1] + (want[1] - d[1]) * t, d[2] + (want[2] - d[2]) * t])
}

impl Sim {
    /// Object `i` is an enemy SAM site's radar an anti-radiation missile can home on.
    pub(crate) fn enemy_radar(&self, i: usize) -> bool {
        i < self.ground_units
            && self.objects.get(i).is_some_and(|o| {
                o.unit_type != 0
                    && o.flags & (oflags::DESTROYED | oflags::FRIENDLY | oflags::NEUTRAL) == 0
            })
    }

    /// Fires an ALARM: straight at the radar locked (direct mode), else into its loiter mode
    /// over the point locked (the targeting pod's, else the ground lock), or straight ahead
    /// with nothing locked.
    pub(crate) fn release_alarm(&mut self, ps: &PlayerState) {
        let lock = usize::try_from(self.pl.gnd_lock).ok();
        if lock.is_some_and(|g| self.enemy_radar(g)) && self.pl.targeting.lock_valid {
            self.fire_missile();
            return;
        }
        let (px, py) = (self.pl.p.wx as f64, (0x100000 - self.pl.p.wy) as f64);
        let (tx, ty) = match self.ccrp_aim_of(ps) {
            Some((x, y)) => (x * 32.0, y * 32.0),
            None => {
                let d = crate::guidance::direction(self.pl.p.heading, 0);
                (px + d[0] * AHEAD, py + d[1] * AHEAD)
            }
        };
        self.pl.last_missile_slot = -1;
        self.fire_missile();
        let Ok(slot) = usize::try_from(self.pl.last_missile_slot) else { return };
        let bay = self.proj[slot].station.map_or(0, |b| b as usize);
        let (pos, vel) = self.store_motion(bay, self.proj[slot].drop > 0);
        self.start_flight(slot, pos, vel);
        let top = self.slam_ground(tx, ty) + LOITER_HEIGHT;
        let fs = self.fs;
        let pm = &mut self.proj[slot];
        pm.target = -1;
        pm.ttl = ((BURN_SECS + CHUTE_SECS + 120.0) * fs as f64) as i32;
        pm.loiter = Some(Loiter {
            phase: Phase::Climb,
            tx: tx as i32,
            ty: ty as i32,
            top: top as i32,
            frames: 0,
            radar: -1,
        });
        self.msg(text!("sim-alarm-loiter"));
    }

    /// The radar below a loiter shot at `p` it can still fall onto: the emitting enemy radar
    /// nearest under it within [`REACH`] of its height above it.
    pub(crate) fn alarm_radar_below(&self, p: V3) -> Option<usize> {
        (0..self.ground_units)
            .filter(|&i| self.enemy_radar(i) && !self.site_silent(i))
            .filter_map(|i| {
                let o = self.objects[i];
                let (x, y) = (o.x as f64 * 32.0 + 16.0, o.y as f64 * 32.0 + 16.0);
                let side = (x - p[0]).hypot(y - p[1]);
                let height = p[2] - self.slam_ground(x, y);
                (height > 0.0 && side <= REACH * height).then_some((i, side))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// One frame of the loiter shot in slot `s`.
    pub(crate) fn loiter_frame(&mut self, s: usize) {
        let m = self.proj[s];
        let (Some(mut g), Some(mut f)) = (m.loiter, m.flight) else {
            self.proj[s].ttl = 0;
            return;
        };
        let fs = self.fs.max(1) as f64;
        let dt = 1.0 / fs;
        let fine = ROUND_FINE as f64;
        let mut p = [f.x as f64 / fine, f.y as f64 / fine, f.alt as f64 / fine];
        let mut v = [f.vx as f64 / fine, f.vy as f64 / fine, f.vz as f64 / fine];
        g.frames += 1;
        let secs = g.frames as f64 * dt;
        if m.drop > 0 {
            // Falling clear of the pylon before its motor lights.
            f.sink += (crate::ballistics::GRAVITY * dt * fine) as i32;
            p[2] -= f.sink as f64 / fine * dt;
            p[0] += v[0] * dt;
            p[1] += v[1] * dt;
            self.proj[s].drop -= 1;
            if self.proj[s].drop == 0 {
                f.sink = 0;
            }
        } else {
            match g.phase {
                Phase::Climb => {
                    let d = if len(v) > 1.0 {
                        norm(v)
                    } else {
                        crate::guidance::direction(m.heading, m.pitch)
                    };
                    let speed = len(v) + (CLIMB_SPEED - len(v)).clamp(-80.0 * dt, 200.0 * dt);
                    let to = [g.tx as f64 - p[0], g.ty as f64 - p[1]];
                    let far = to[0].hypot(to[1]);
                    let high = p[2] >= g.top as f64 - 500.0;
                    if (far < OVER && high) || secs > BURN_SECS {
                        g.phase = Phase::Chute;
                        g.frames = 0;
                        self.emit(SimEvent::CancelTimeAccel);
                    }
                    // Up toward its height over the point: as steep as the way left needs.
                    let gmax = CLIMB_GAMMA_DEG.to_radians();
                    let gamma = (g.top as f64 - p[2]).atan2(far.max(1.0)).clamp(0.0, gmax);
                    let want = from_angles(to[0].atan2(-to[1]), gamma);
                    let d = turn_toward(d, want, CLIMB_TURN_DEG.to_radians() * dt);
                    v = [d[0] * speed, d[1] * speed, d[2] * speed];
                }
                Phase::Chute => {
                    // The chute takes its speed off; then it sinks, listening.
                    let k = (CHUTE_DRAG * dt).min(1.0);
                    v = [v[0] * (1.0 - k), v[1] * (1.0 - k), v[2] + (-CHUTE_SINK - v[2]) * k];
                    if let Some(r) = self.alarm_radar_below(p) {
                        g.phase = Phase::Fall;
                        g.frames = 0;
                        g.radar = r as i32;
                        self.proj[s].target = r as i32;
                        let o = self.objects[r];
                        (self.proj[s].tgt_x, self.proj[s].tgt_y) = (o.x, o.y);
                        let place = self.place_name(r);
                        self.msg(text!("sim-alarm-dives", target = place));
                        self.emit(SimEvent::CancelTimeAccel);
                    } else if secs >= CHUTE_SECS {
                        self.alarm_self_destruct(s);
                        return;
                    }
                }
                Phase::Fall => {
                    // Free fall, its fins steering it at the radar.
                    let o = self.objects[g.radar.max(0) as usize];
                    let (x, y) = (o.x as f64 * 32.0 + 16.0, o.y as f64 * 32.0 + 16.0);
                    let want = [x - p[0], y - p[1], self.slam_ground(x, y) - p[2]];
                    let speed = (len(v) + crate::ballistics::GRAVITY * dt).min(FALL_MAX);
                    let d = if len(v) > 1.0 { norm(v) } else { [0.0, 0.0, -1.0] };
                    let d = rotate_toward(d, want, FALL_TURN_DEG.to_radians() * dt);
                    v = [d[0] * speed, d[1] * speed, d[2] * speed];
                }
            }
            p = [p[0] + v[0] * dt, p[1] + v[1] * dt, p[2] + v[2] * dt];
        }
        // Its motor burns (and trails smoke) only while it climbs.
        f.smoke = if g.phase == Phase::Climb { f.smoke.max(1) } else { 0 };
        let q = |a: f64| (a * fine).round() as i32;
        (f.x, f.y, f.alt, f.vx, f.vy, f.vz) =
            (q(p[0]), q(p[1]), q(p[2]), q(v[0]), q(v[1]), q(v[2]));
        f.t += 1;
        let pm = &mut self.proj[s];
        pm.flight = Some(f);
        pm.loiter = Some(g);
        pm.x = (p[0] / 32.0).floor() as i32;
        pm.y = (p[1] / 32.0).floor() as i32;
        pm.alt = crate::math::view_z_f(p[2]) as i32;
        pm.speed = (len(v) / 128.0).round() as i32;
        // Under its chute it hangs nose down (its heading kept).
        let chute = g.phase == Phase::Chute;
        let d = if chute || len(v) < 1.0 { [0.0, 0.0, -1.0] } else { norm(v) };
        let (heading, pitch) = crate::guidance::heading_pitch(d);
        if !chute && d[0].hypot(d[1]) > 1e-3 {
            pm.heading = heading;
        }
        pm.pitch = pitch;
        pm.roll = 0;
        pm.ttl -= 1;
        if pm.ttl <= 0 {
            self.alarm_self_destruct(s);
            return;
        }
        if p[2] <= self.slam_ground(p[0], p[1]) {
            self.alarm_impact(s, p);
        }
    }

    /// The loiter shot in slot `s` found no radar: it blows itself up in the air.
    fn alarm_self_destruct(&mut self, s: usize) {
        let m = self.proj[s];
        self.proj[s].ttl = 0;
        self.emit(SimEvent::Explosion { x: m.x, y: m.y, alt: m.alt, kind: 0x10 });
        self.msg(text!("sim-alarm-no-radar"));
    }

    /// The loiter shot in slot `s` comes down at `p`: the radar it fell on is destroyed when it
    /// is close enough (as the warhead's effect allows), the blast is seen.
    fn alarm_impact(&mut self, s: usize, p: V3) {
        let m = self.proj[s];
        self.proj[s].ttl = 0;
        let (ex, ey) = ((p[0] / 32.0).floor() as i32, (p[1] / 32.0).floor() as i32);
        self.flash = Flash { x: ex, y: ey, alt: 0, timer: 0x10 };
        self.emit(SimEvent::Explosion { x: ex, y: ey, alt: 0, kind: 0x10 });
        let long = self.weapon_types[(m.weapon.max(0) as usize).min(self.weapon_types.len() - 1)]
            .long_name
            .to_string();
        let radar = m.loiter.map_or(-1, |g| g.radar);
        let hit = usize::try_from(radar).ok().filter(|&r| {
            let o = self.objects[r];
            o.flags & oflags::DESTROYED == 0 && approx(o.x - ex, o.y - ey) <= BLAST_MAP
        });
        let text = match hit {
            Some(r) if self.compat(m.weapon, r as i32) > self.rng.random(4) => {
                self.destroy_ground(r as i32);
                self.alarm_timer = self.alarm_init();
                let place = self.place_name(r);
                text!("sim-destroyed-by", target = place, weapon = long)
            }
            _ => text!("sim-misses", weapon = long),
        };
        self.msg(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fall_turns_through_the_vertical() {
        let down = [0.0, 0.0, -1.0];
        let want = norm([1.0, 0.0, -1.0]);
        let d = rotate_toward(down, want, 0.1);
        assert!((angles(d).1 + std::f64::consts::FRAC_PI_2 - 0.1).abs() < 0.01, "{d:?}");
        assert!(d[0] > 0.0 && d[1].abs() < 1e-9);
        let all = rotate_toward(down, want, 1.0);
        assert!((0..3).all(|k| (all[k] - want[k]).abs() < 1e-12), "{all:?}");
    }

    #[test]
    fn climbing_turns_at_its_rate() {
        let d = from_angles(0.0, 0.0);
        let (h, g) = angles(turn_toward(d, from_angles(1.0, 1.0), 0.1));
        assert!((h - 0.1).abs() < 1e-9 && (g - 0.1).abs() < 1e-9);
    }
}
