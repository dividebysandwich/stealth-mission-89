//! The pointer's way over the picture while a stroke is painted, and the brush's: the same,
//! smoothed (`Kit::smooth`).
//!
//! The brush follows a springy ruler held where the stroke began and at the pointer, and drawn to
//! the pointer's places in between: the stiffer it is, the longer the wobbles it evens out, until
//! it lies straight. (A brush pulled along behind the pointer would cut the wide turns as well.)
//! Far enough behind the pointer it lies still: there the stroke is settled.

use bevy::math::DVec2;
use bevy_egui::egui::{Pos2, Vec2, pos2};

/// Pixels between the brush's places, and how many there are at most.
const STEP: f32 = 5.0;
const PLACES: usize = 256;
/// The ruler's stiffness at 50 % (pixels as the stroke begins): waves six times as long lose half
/// their height, shorter ones nearly all of it, longer ones hardly any.
const STIFF: f32 = 30.0;
/// The ruler lies still this many times its stiffness behind the pointer.
const STILL: f32 = 6.0;

/// The pointer's way since the brush's last settled place.
#[derive(Debug, Default)]
pub struct Way {
    points: Vec<Pos2>,
    /// That place, and how the brush came there (its step for each pixel of the pointer's); not
    /// where the stroke begins.
    brush: Pos2,
    came: Option<Vec2>,
    /// How many times as large as when the stroke began the picture is.
    zoom: f32,
}

/// The brush's places from the last settled one (left out) to the pointer.
pub struct Places {
    pub at: Vec<Pos2>,
    /// So many of them are settled now, the others move as the pointer goes on.
    pub settled: usize,
    /// About how far apart they are at most (pixels).
    pub step: f32,
}

impl Way {
    /// The brush's last settled place.
    pub fn start(&self) -> Option<Pos2> {
        (!self.points.is_empty()).then_some(self.brush)
    }

    /// The picture is zoomed to `by` times its size, and what was at a place of it is at `to` of
    /// that place: the stroke stays as it is on what it is painted on.
    pub fn zoom_by(&mut self, by: f32, to: impl Fn(Pos2) -> Pos2) {
        self.zoom *= by;
        self.points.iter_mut().chain([&mut self.brush]).for_each(|p| *p = to(*p));
    }

    /// The pointer goes on to `to`, the brush after it, smoothed by `smooth` percent. None while
    /// the pointer stays where it is.
    pub fn go(&mut self, to: Pos2, smooth: f32) -> Option<Places> {
        match self.points.last() {
            None => {
                (self.points, self.brush, self.zoom) = (vec![to], to, 1.0);
                return Some(Places { at: vec![to], settled: 1, step: 0.0 });
            }
            Some(last) if *last == to => return None,
            Some(_) => {}
        }
        let stiff = STIFF * self.zoom * smooth / (100.0 - smooth);
        if stiff.is_infinite() {
            // Straight, whatever the way was.
            self.points.truncate(1);
        }
        self.points.push(to);
        // Places evenly along it.
        let (mut length, mut far) = (0.0, vec![0.0]);
        for w in self.points.windows(2) {
            length += w[0].distance(w[1]);
            far.push(length);
        }
        let n = ((length / STEP).ceil() as usize).clamp(1, PLACES);
        let step = length / n as f32;
        let mut i = 1;
        let mut at: Vec<Pos2> = (0..=n)
            .map(|k| {
                let s = k as f32 * step;
                while far[i] < s && i + 1 < far.len() {
                    i += 1;
                }
                let t = (s - far[i - 1]) / (far[i] - far[i - 1]).max(1e-6);
                self.points[i - 1].lerp(self.points[i], t.min(1.0))
            })
            .collect();
        (at[0], at[n]) = (self.brush, to);
        let settled = n.saturating_sub((STILL * stiff / step).ceil() as usize);
        let on = at[settled];
        if stiff > 0.0 && stiff.is_finite() {
            even_out(&mut at, stiff / step, self.came.map(|c| c * step));
        }
        if settled > 0 {
            let past = far.partition_point(|f| *f <= settled as f32 * step + 0.01);
            self.points.splice(..past, [on]);
            self.brush = at[settled];
            self.came = Some((at[settled] - at[settled - 1]) / step);
        }
        at.remove(0);
        Some(Places { at, settled, step })
    }
}

/// Evens out places a step apart as a ruler `stiff` steps stiff does, held at the first and the
/// last one, and at the first in the direction of the step before it if there was one.
fn even_out(p: &mut [Pos2], stiff: f32, before: Option<Vec2>) {
    // A smoothing spline (Whittaker's): the places y with the least sum of (y - p)² and
    // stiff⁴ (y")². Measured from the straight line between the ends, they solve a system of
    // equations with five diagonals: stiff⁴ times 1, -4, 6, -4, 1, and one more in the middle.
    // Each row is freed of the two before it on the way down, of the two after it on the way up.
    let n = p.len() - 1;
    let k = f64::from(stiff).powi(4);
    let v = |x: f32, y: f32| DVec2::new(x.into(), y.into());
    let first = v(p[0].x, p[0].y);
    let step = (v(p[n].x, p[n].y) - first) / n as f64;
    // (The middle of a row, its part of the row before, its right side.)
    let mut rows = vec![(f64::INFINITY, 0.0, DVec2::ZERO); 2];
    for i in 1..n {
        let [(mid2, _, right2), (mid1, part1, right1)] = [rows[i - 1], rows[i]];
        let mut mid = 1.0 + 6.0 * k;
        let mut right = v(p[i].x, p[i].y) - first - step * i as f64;
        if i == 1 {
            match before {
                Some(b) => right -= (step - v(b.x, b.y)) * k,
                // An end free to turn does not bend.
                None => mid -= k,
            }
        }
        if i == n - 1 {
            mid -= k;
        }
        let next = -k * (4.0 + part1);
        let (part, part2) = (next / mid1, k / mid2);
        mid -= part * next + part2 * k;
        rows.push((mid, part, right - right1 * part - right2 * part2));
    }
    let (mut y1, mut y2) = (DVec2::ZERO, DVec2::ZERO);
    for i in (1..n).rev() {
        let (mid, part, right) = rows[i + 1];
        (y1, y2) = ((right + (y1 * (4.0 + part) - y2) * k) / mid, y1);
        let y = first + step * i as f64 + y1;
        p[i] = pos2(y.x as f32, y.y as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The brush's places when the pointer goes over `points` and is let go at the last.
    fn drawn(points: impl IntoIterator<Item = Pos2>, smooth: f32) -> Vec<Pos2> {
        let (mut way, mut done, mut loose) = (Way::default(), vec![], vec![]);
        for p in points {
            if let Some(mut places) = way.go(p, smooth) {
                loose = places.at.split_off(places.settled);
                done.append(&mut places.at);
                assert_eq!(way.start(), done.last().copied());
            }
        }
        done.append(&mut loose);
        done
    }

    /// How far a place is from the nearest of a line's.
    fn off(p: Pos2, line: &[Pos2]) -> f32 {
        line.windows(2)
            .map(|w| {
                let d = w[1] - w[0];
                let t = ((p - w[0]).dot(d) / d.length_sq().max(1e-9)).clamp(0.0, 1.0);
                p.distance(w[0] + d * t)
            })
            .fold(f32::MAX, f32::min)
    }

    /// Half a circle 200 pixels across a frame's 11 at a time, `wobble` pixels off it to and fro.
    fn arc(wobble: f32) -> Vec<Pos2> {
        (0..=57)
            .map(|k| {
                let a = k as f32 / 57.0 * std::f32::consts::PI;
                let r = 200.0 + wobble * (k as f32 * 1.1).sin();
                pos2(300.0 - r * a.cos(), 300.0 - r * a.sin())
            })
            .collect()
    }

    #[test]
    fn unsmoothed_the_brush_is_under_the_pointer() {
        let way = [pos2(10.0, 10.0), pos2(12.0, 10.0), pos2(52.0, 10.0), pos2(52.0, 40.0)];
        let mut w = Way::default();
        for p in way {
            let places = w.go(p, 0.0).unwrap();
            assert_eq!(places.settled, places.at.len());
            assert_eq!(places.at.last(), Some(&p));
            assert!(w.go(p, 0.0).is_none(), "it stays");
        }
        let brush = drawn(way, 0.0);
        assert!(brush.iter().all(|p| off(*p, &way) < 1e-3));
        assert!(brush.windows(2).all(|w| w[0].distance(w[1]) <= STEP + 1e-3));
        assert!(way.iter().all(|p| off(*p, &brush) < 1e-3), "no corner cut");
    }

    #[test]
    fn wobbles_go_and_the_shape_stays() {
        let (meant, shaky) = (arc(0.0), arc(6.0));
        let worst = |smooth| {
            drawn(shaky.iter().copied(), smooth).iter().map(|p| off(*p, &meant)).fold(0.0, f32::max)
        };
        assert!(worst(0.0) > 5.0);
        assert!(worst(50.0) < 2.0, "{}", worst(50.0));
        let brush = drawn(shaky.iter().copied(), 50.0);
        assert_eq!((brush[0], *brush.last().unwrap()), (shaky[0], shaky[57]));
    }

    /// More is smoother: the brush turns less, down to not at all.
    #[test]
    fn at_most_the_brush_goes_straight() {
        let shaky = arc(6.0);
        let bend = |smooth| -> f32 {
            let brush = drawn(shaky.iter().copied(), smooth);
            let steps: Vec<Vec2> = brush.windows(2).map(|w| w[1] - w[0]).collect();
            let turn = |a: Vec2, b: Vec2| (a.x * b.y - a.y * b.x).atan2(a.dot(b)).abs();
            steps.windows(2).map(|w| turn(w[0], w[1])).sum()
        };
        let bends = [0.0, 10.0, 25.0, 50.0, 75.0, 90.0, 97.0, 100.0].map(bend);
        assert!(bends.is_sorted_by(|a, b| a > b), "{bends:?}");
        let ends = [shaky[0], shaky[57]];
        for smooth in [99.0, 100.0] {
            let brush = drawn(shaky.iter().copied(), smooth);
            assert!(brush.iter().all(|p| off(*p, &ends) < 0.1), "{smooth}");
            assert_eq!((brush[0], *brush.last().unwrap()), (ends[0], ends[1]));
        }
        // Also when the pointer comes back to where it began.
        let mut way = Way::default();
        for p in [shaky[0], shaky[30], shaky[0]] {
            assert_eq!(way.go(p, 100.0).unwrap().at.last(), Some(&p));
        }
    }

    /// Settled a little at a time the stroke is the same as smoothed all at once.
    #[test]
    fn what_is_settled_is_where_it_ends_up() {
        let long: Vec<Pos2> = (0..100)
            .map(|k| {
                let k = k as f32;
                pos2(k * 9.0, 300.0 + 60.0 * (k * 0.13).sin() + 5.0 * (k * 1.3).sin())
            })
            .collect();
        let settling = drawn(long.iter().copied(), 40.0);
        let mut at_once =
            Way { points: long[..99].to_vec(), brush: long[0], came: None, zoom: 1.0 };
        let whole = at_once.go(long[99], 40.0).unwrap().at;
        assert!(whole.len() > 200);
        let worst = settling[1..].iter().map(|p| off(*p, &whole)).fold(0.0, f32::max);
        assert!(worst < 0.5, "{worst}");
        // Most of it is, while the pointer still goes on.
        let mut way = Way::default();
        let last = long.iter().filter_map(|p| way.go(*p, 40.0)).last().unwrap();
        assert!(last.at.len() < 40 && last.settled > 0);
    }
}
