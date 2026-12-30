//! Campaign weather: a sequence of phases of 10-22 hours of the
//! sky's clock, each a weather preset and one of its kinds of sky ([`Regime`]) rolled from the
//! campaign seed alone. Every computer of a session derives the same weather from the setup and
//! the campaign clock, so none of it is sent or saved.
//!
//! Between two phases the weather changes over a few minutes. A layer present in both (of the
//! same clouds, at about the same altitude) keeps them and only grows or thins; otherwise the
//! old layer thins out before the new one builds up. The cumulus the warm ground makes wane at
//! night ([`Layer::cover_at`]). Cumulus and cumulonimbus come and go in their rank
//! order ([`Cloud::rank`](stealth_mission::weather::Cloud)), stratus by its coverage
//! threshold, so at every moment one [`Weather`] holds for the lines of sight.

use stealth_mission::weather::{Conditions, Layer, Regime, Sky, Weather, climate, odds};
use stealth_mission::wind::{self, Wind, WindLevel};

use crate::CampaignSetup;

/// Cover points over which a cumulus or cumulonimbus fades in or out.
pub const FADE: f32 = 5.0;
/// Length of a phase in hours of the sky: this plus up to 12.
const PHASE_HOURS: f64 = 10.0;
/// Change between phases: real seconds, this plus up to 240.
const CHANGE_SECS: f64 = 240.0;

#[derive(Debug, Clone)]
struct Phase {
    /// Campaign clock at the start, length and the change from the previous phase (s).
    start: f64,
    len: f64,
    change: f64,
    weather: Weather,
    /// Cumulus, stratus, cumulonimbus and high layer kept from the previous phase.
    kept: [bool; LAYERS],
    /// The phase's mean wind.
    wind: Wind,
}

/// The weather at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    /// What the lines of sight see: the clouds at least half built up.
    pub weather: Weather,
    /// Cumulus, stratus, cumulonimbus and high cloud coverage (percent, unrounded) for drawing;
    /// a cloud of rank r is drawn with the opacity [`cloud_fade`].
    pub cover: [f32; LAYERS],
    /// Stratus field threshold 0..1 of the drawn deck.
    pub stratus_threshold: f32,
    /// Storm cells built up, 0..1.
    pub storm: f32,
    pub vis_km: f32,
    /// The next phase's preset and the campaign clock when it begins to build up.
    pub next: (Sky, f64),
    /// The wind now (veering and backing slowly within a phase).
    pub wind: Wind,
    /// The next phase's mean wind.
    pub next_wind: Wind,
    /// Sea state 0..8: follows the wind of the last few hours of the sky.
    pub sea: f32,
}

/// Opacity 0..1 of a cumulus or cumulonimbus of rank `rank` at layer coverage `cover`.
pub fn cloud_fade(cover: f32, rank: u8) -> f32 {
    ((cover * (100.0 + FADE) / 100.0 - rank as f32) / FADE).clamp(0.0, 1.0)
}

/// The layer coverage the lines of sight see: the clouds more than half faded in.
fn seen_cover(cover: f32) -> i32 {
    (cover * (100.0 + FADE) / 100.0 - FADE / 2.0).ceil() as i32
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The theater's odds of [`Sky::ALL`] made milder: overcast at most 15 %, storms 4-10 %; the
/// rest goes to scattered and broken clouds.
fn campaign_odds(theater: [u8; 5]) -> [u8; 5] {
    let [mut clear, mut scattered, mut broken, mut overcast, mut storm] = theater.map(i32::from);
    if overcast > 15 {
        scattered += overcast - 15;
        overcast = 15;
    }
    if storm > 10 {
        broken += storm - 10;
        storm = 10;
    }
    if storm < 4 {
        clear -= 4 - storm;
        storm = 4;
    }
    [clear, scattered, broken, overcast, storm].map(|v| v.max(0) as u8)
}

/// Cumulus, stratus, cumulonimbus and high clouds.
pub const LAYERS: usize = 4;

fn layers(w: &mut Weather) -> [&mut Layer; LAYERS] {
    [&mut w.cumulus, &mut w.stratus, &mut w.cumulonimbus, &mut w.high]
}

fn layer(w: &Weather, i: usize) -> Layer {
    [w.cumulus, w.stratus, w.cumulonimbus, w.high][i]
}

/// Hours of the sky over which the sea follows the wind, and the samples taken.
const SEA_HOURS: f64 = 3.0;
const SEA_SAMPLES: usize = 12;

/// The wind of a campaign without dynamic weather: light or moderate from about the
/// theater's prevailing direction, all campaign long.
pub fn steady_wind(setup: &CampaignSetup) -> Wind {
    let seed = mix((setup.seed as u64) << 8 ^ setup.theater as u64 ^ 0x5749_4E44_5354_4400);
    let level = if seed.is_multiple_of(3) { WindLevel::Moderate } else { WindLevel::Light };
    let from = wind::prevailing(setup.theater) + (wind::unit(seed, 7) - 0.5) * 90.0;
    Wind::of_level(level, from, seed)
}

/// The campaign's weather over time.
#[derive(Debug, Clone)]
pub struct Forecast {
    seed: u64,
    theater: usize,
    odds: [u8; 5],
    month: u8,
    /// Campaign seconds per hour of the sky, and the hour of the day it starts at.
    hour: f64,
    start_hour: f64,
    phases: Vec<Phase>,
    /// Stratus thresholds of the last layer seeds.
    tables: Vec<(u32, [u16; 101])>,
}

impl Forecast {
    /// The setup's weather; none for a campaign under a clear sky.
    pub fn new(setup: &CampaignSetup) -> Option<Self> {
        setup.dynamic_weather.then(|| Self {
            seed: mix((setup.seed as u64) << 8 ^ setup.theater as u64 ^ 0x5745_4154_4845_5200),
            theater: setup.theater,
            odds: campaign_odds(odds(setup.theater)),
            month: climate::month(setup.theater, setup.era),
            hour: 3600.0 / setup.sky_ratio.max(0.01) as f64,
            start_hour: setup.start_hour as f64,
            phases: Vec::new(),
            tables: Vec::new(),
        })
    }

    fn hash(&self, k: usize, i: u64) -> u64 {
        mix(mix(self.seed ^ k as u64) ^ i)
    }

    /// Phase `k` after the last one rolled.
    fn roll(&self, k: usize) -> Phase {
        let prev = self.phases.last();
        let h = |i| self.hash(k, i);
        let mut len = (PHASE_HOURS + (h(1) % 1200) as f64 / 100.0) * self.hour;
        let start = match prev {
            Some(p) => p.start + p.len,
            // The campaign starts somewhere in the first phase.
            None => {
                len *= 0.3 + 0.7 * (h(2) % 1000) as f64 / 1000.0;
                0.0
            }
        };
        let mut n = (h(3) % 100) as i32;
        let mut sky = Sky::ALL
            .into_iter()
            .zip(self.odds)
            .find(|&(_, p)| {
                n -= p as i32;
                n < 0
            })
            .map_or(Sky::Clear, |(s, _)| s);
        if sky == Sky::Storm && prev.is_some_and(|p| p.weather.sky == Sky::Storm) {
            sky = if h(4) % 2 == 0 { Sky::Scattered } else { Sky::Broken };
        }
        // The wind turns up to 60° either way from the last phase's, drawn back towards the
        // theater's prevailing direction; its strength fits the sky (storms blow hardest).
        let prevailing = wind::prevailing(self.theater);
        let last = prev.map_or(prevailing, |p| p.wind.from_deg);
        let back = ((prevailing - last + 540.0).rem_euclid(360.0)) - 180.0;
        let from = last + 0.3 * back + (wind::unit(h(40), 0) - 0.5) * 120.0;
        let wind = Wind::of_level(Wind::pick_level(sky, h(41)), from, h(42));
        // The kind of sky fits the middle of the phase.
        let conditions = Conditions {
            theater: self.theater,
            month: self.month,
            hour: self.hour_of_day(start + 0.5 * len),
            wind,
        };
        let seed = h(5) as u32;
        let mut weather =
            Weather::of_regime(Regime::pick(sky, &conditions, seed), &conditions, seed);
        let mut kept = [false; LAYERS];
        for (i, l) in layers(&mut weather).into_iter().enumerate() {
            if !l.present() {
                continue;
            }
            l.seed = h(20 + i as u64) as u32 | 1;
            // A layer of the same clouds at about the same altitude carries on.
            if let Some(p) = prev.map(|p| layer(&p.weather, i))
                && p.present()
                && p.species == l.species
                && (i >= 2 || (p.base_ft - l.base_ft).abs() <= 2000)
            {
                *l = Layer { cover: l.cover, ..p };
                kept[i] = true;
            }
        }
        let change = prev
            .map_or(0.0, |p| (CHANGE_SECS + (h(6) % 241) as f64).min(0.4 * len).min(0.4 * p.len));
        Phase { start, len, change, weather, kept, wind }
    }

    /// The hour of the day (0..24) at campaign second `clock`.
    fn hour_of_day(&self, clock: f64) -> f32 {
        (self.start_hour + clock / self.hour).rem_euclid(24.0) as f32
    }

    /// Index of the phase at `clock`, rolling phases up to the one after it.
    fn phase(&mut self, clock: f64) -> usize {
        while self.phases.last().is_none_or(|p| p.start <= clock) {
            let p = self.roll(self.phases.len());
            self.phases.push(p);
        }
        self.phases.iter().rposition(|p| p.start <= clock).unwrap_or(0)
    }

    fn thresholds(&mut self, w: &Weather) -> [u16; 101] {
        let seed = w.layer_seed(stealth_mission::CloudKind::Stratus);
        if let Some((_, t)) = self.tables.iter().find(|(s, _)| *s == seed) {
            return *t;
        }
        let t = w.stratus_thresholds();
        if self.tables.len() >= 4 {
            self.tables.remove(0);
        }
        self.tables.push((seed, t));
        t
    }

    /// The wind at campaign second `clock`: the phases' winds blended over the change, with
    /// a slow veer and swell of a few hours of the sky.
    pub fn wind_at(&mut self, clock: f64) -> Wind {
        let k = self.phase(clock);
        let cur = &self.phases[k];
        let a = if k > 0 { self.phases[k - 1].wind } else { cur.wind };
        let t =
            if cur.change > 0.0 { ((clock - cur.start) / cur.change).clamp(0.0, 1.0) } else { 1.0 };
        let p = (t * t * (3.0 - 2.0 * t)) as f32;
        let mut w = Wind::lerp(&a, &cur.wind, p);
        let hours = clock / self.hour;
        let ph = (self.seed % 1000) as f64 * 0.01;
        w.from_deg = (w.from_deg + 15.0 * (hours * 0.7 + ph).sin() as f32).rem_euclid(360.0);
        let swell = 1.0 + 0.15 * (hours * 1.1 + 2.0 * ph).sin() as f32;
        w.kt *= swell;
        w.gust_kt *= swell;
        // One gust and turbulence pattern all campaign, so a change of phase doesn't jump.
        w.seed = (self.seed >> 32) as u32;
        w
    }

    /// The sea state at `clock`: the mean of what the wind of the last [`SEA_HOURS`] would
    /// raise, so it builds and calms down gradually.
    pub fn sea_at(&mut self, clock: f64) -> f32 {
        let step = SEA_HOURS * self.hour / SEA_SAMPLES as f64;
        (0..SEA_SAMPLES)
            .map(|i| wind::sea_state(self.wind_at((clock - i as f64 * step).max(0.0)).kt))
            .sum::<f32>()
            / SEA_SAMPLES as f32
    }

    /// The weather at campaign second `clock`.
    pub fn at(&mut self, clock: f64) -> Now {
        let wind = self.wind_at(clock);
        let sea = self.sea_at(clock);
        let k = self.phase(clock);
        let cur = self.phases[k].clone();
        let next = &self.phases[k + 1];
        let next_wind = next.wind;
        let next = (next.weather.sky, next.start);
        let a = if k > 0 { self.phases[k - 1].weather } else { cur.weather };
        let b = cur.weather;
        let t =
            if cur.change > 0.0 { ((clock - cur.start) / cur.change).clamp(0.0, 1.0) } else { 1.0 };
        let p = (t * t * (3.0 - 2.0 * t)) as f32;
        let mut w = b;
        if p < 0.5 {
            w.sky = a.sky;
        }
        let hour = self.hour_of_day(clock);
        let mut cover = [0.0; LAYERS];
        for (i, l) in layers(&mut w).into_iter().enumerate() {
            let (la, lb) = (layer(&a, i), layer(&b, i));
            let (from, to) = (la.cover_at(hour), lb.cover_at(hour));
            let (src, c) = if cur.kept[i] {
                (lb, from + (to - from) * p)
            } else if !la.present() {
                (lb, to * p)
            } else if !lb.present() {
                (la, from * (1.0 - p))
            } else if p < 0.5 {
                (la, from * (1.0 - 2.0 * p))
            } else {
                (lb, to * (2.0 * p - 1.0))
            };
            let seen = if i % 2 == 1 { c.round() as i32 } else { seen_cover(c) };
            *l = Layer { cover: seen.clamp(0, 100) as u8, ..src };
            cover[i] = c;
        }
        let table = self.thresholds(&w);
        w.stratus_threshold = table[w.stratus.cover as usize];
        let c = cover[1].clamp(0.0, 100.0);
        let (lo, hi) = (table[c.floor() as usize] as f32, table[c.ceil() as usize] as f32);
        let stratus_threshold = (lo + (hi - lo) * c.fract()) / 65535.0;
        let storms = a.cumulonimbus.cover.max(b.cumulonimbus.cover);
        let storm = if storms > 0 { (cover[2] / storms as f32).min(1.0) } else { 0.0 };
        let vis_km = a.vis_km as f32 + (b.vis_km - a.vis_km) as f32 * p;
        w.vis_km = vis_km.round() as i32;
        Now { weather: w, cover, stratus_threshold, storm, vis_km, next, wind, next_wind, sea }
    }
}

#[cfg(test)]
mod tests {
    use stealth_mission::CloudKind;

    use super::*;

    fn forecast(seed: u32, theater: usize) -> Forecast {
        Forecast::new(&CampaignSetup {
            theater,
            theater_code: String::new(),
            roe: 1,
            opponents: 1,
            seed,
            sky_ratio: 24.0,
            start_hour: 8.0,
            dynamic_weather: true,
            crew_scaling: true,
            era: Default::default(),
            any_aircraft: false,
        })
        .unwrap()
    }

    /// One day of the sky in campaign seconds at sky ratio 24.
    const DAY: f64 = 3600.0;

    #[test]
    fn same_setup_same_weather() {
        let (mut a, mut b) = (forecast(77, 3), forecast(77, 3));
        // Asked in a different order.
        let clocks: Vec<f64> = (0..200).map(|i| i as f64 * 913.7).collect();
        let first: Vec<Now> = clocks.iter().map(|&c| a.at(c)).collect();
        for (i, &c) in clocks.iter().enumerate().rev() {
            assert_eq!(b.at(c), first[i]);
        }
    }

    #[test]
    fn changes_once_or_twice_a_day_mostly_fair() {
        for theater in 0..12 {
            let mut f = forecast(4242 + theater as u32, theater);
            f.at(1000.0 * DAY);
            let phases = &f.phases;
            let n = phases.iter().filter(|p| p.start < 1000.0 * DAY).count();
            assert!((1000..2000).contains(&n), "{n} phases in 1000 days");
            let storms = phases.iter().filter(|p| p.weather.sky == Sky::Storm).count();
            assert!(storms * 100 <= n * 11, "{storms} storms of {n}");
            assert!(storms > 0);
            let fair = phases
                .iter()
                .filter(|p| matches!(p.weather.sky, Sky::Clear | Sky::Scattered | Sky::Broken))
                .count();
            assert!(fair * 2 > n, "{fair} fair of {n}");
            assert!(
                phases
                    .windows(2)
                    .all(|w| w[0].weather.sky != Sky::Storm || w[1].weather.sky != Sky::Storm)
            );
        }
    }

    #[test]
    fn changes_are_gradual() {
        let mut f = forecast(99, 4);
        let mut prev = f.at(0.0);
        for s in 1..(30.0 * DAY) as i32 {
            let now = f.at(s as f64);
            for i in 0..LAYERS {
                assert!((now.cover[i] - prev.cover[i]).abs() < 2.0, "{s}: {i}");
            }
            // (The field's upper tail: the first percent covers few, high spots.)
            if now.cover[1].min(prev.cover[1]) >= 1.0 {
                assert!((now.stratus_threshold - prev.stratus_threshold).abs() < 0.05, "{s}");
            }
            prev = now;
        }
        let k = f.phase(30.0 * DAY);
        let changes = f.phases[1..k].iter().map(|p| p.change);
        assert!(changes.clone().all(|c| (60.0..=480.0).contains(&c)));
    }

    #[test]
    fn seen_clouds_are_half_faded_in() {
        let mut f = forecast(5, 4);
        for s in (0..(10.0 * DAY) as i32).step_by(37) {
            let now = f.at(s as f64);
            for (i, kind) in [(0, CloudKind::Cumulus), (2, CloudKind::Cumulonimbus)] {
                for g in 0..400 {
                    let Some(c) = now.weather.cloud(kind, g % 20, g / 20) else { continue };
                    assert!(cloud_fade(now.cover[i], c.rank) >= 0.5);
                }
            }
        }
        // Full and no coverage.
        assert!(seen_cover(100.0) >= 100);
        assert!(seen_cover(0.0) <= 0);
        assert_eq!(cloud_fade(100.0, 99), 1.0);
    }

    #[test]
    fn wind_and_sea_change_gradually_and_storms_blow_hardest() {
        let mut f = forecast(31, 3);
        let step = DAY / 24.0 / 60.0; // a minute of the sky
        let (mut w0, mut s0) = (f.wind_at(0.0), f.sea_at(0.0));
        let (mut storm, mut storm_n, mut fair, mut fair_n) = (0.0, 0, 0.0, 0);
        let (mut max_sea, mut min_sea) = (0.0f32, 9.0f32);
        for i in 1..(20 * 24 * 60) {
            let clock = i as f64 * step;
            let (w, s) = (f.wind_at(clock), f.sea_at(clock));
            let d = ((w.from_deg - w0.from_deg + 540.0).rem_euclid(360.0) - 180.0).abs();
            assert!(d < 5.0 && (w.kt - w0.kt).abs() < 3.0, "{clock}: {w0:?} -> {w:?}");
            assert!((s - s0).abs() < 0.2, "{clock}: sea {s0} -> {s}");
            let sky = f.at(clock).weather.sky;
            if sky == Sky::Storm {
                (storm, storm_n) = (storm + w.kt, storm_n + 1);
            } else {
                (fair, fair_n) = (fair + w.kt, fair_n + 1);
            }
            (max_sea, min_sea) = (max_sea.max(s), min_sea.min(s));
            (w0, s0) = (w, s);
        }
        assert!(storm_n > 0 && storm / storm_n as f32 > fair / fair_n as f32);
        assert!(max_sea - min_sea > 1.0, "sea {min_sea}..{max_sea}");
    }

    #[test]
    fn clear_sky_campaign_has_no_forecast() {
        let s = CampaignSetup {
            theater: 0,
            theater_code: String::new(),
            roe: 1,
            opponents: 1,
            seed: 1,
            sky_ratio: 24.0,
            start_hour: 8.0,
            dynamic_weather: false,
            crew_scaling: true,
            era: Default::default(),
            any_aircraft: false,
        };
        assert!(Forecast::new(&s).is_none());
    }
}
