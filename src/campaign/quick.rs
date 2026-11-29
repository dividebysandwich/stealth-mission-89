//! Quick air defence missions: the single mission screen's Patriot battery, Gepard and drone
//! command center, for trying a console out without a campaign. Each is a campaign of its own
//! (`ActiveCampaign::quick`), never saved, with the campaign's AI missions off:
//! - once the war is up, the console is put where the enemy comes (a Patriot battery on the way
//!   from the enemy's nearest base to the friendly airfield nearest it, a Gepard close to that
//!   airfield, a drone command center short of the front's enemy air defence) and manned;
//! - the enemy attacks that airfield at once (strike aircraft; the Gepard's also attack drones
//!   in the drone theaters, else helicopters landing troops), and again when an attack is over;
//! - leaving the console (or losing it) ends the mission, back to the menu.

use bevy::prelude::*;
use stealth_campaign::{DefenceKind, QuickAttack, QuickFront, Side, dist};
use stealth_host::HostEvent;
use stealth_sim::aaa::M_PER_MAP;
use stealth_sim::station::StationCmd;

use super::{Action, ActiveCampaign, Phase, Session};

/// The consoles a quick mission mans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuickStation {
    #[default]
    Patriot,
    Gepard,
    Drones,
}

impl QuickStation {
    pub const ALL: [QuickStation; 3] = [Self::Patriot, Self::Gepard, Self::Drones];

    /// On the command line (`--quick-station`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Patriot => "patriot",
            Self::Gepard => "gepard",
            Self::Drones => "drones",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(s))
    }

    /// Its message id in the menu (`<id>` and `<id>.facts`).
    pub fn id(self) -> &'static str {
        match self {
            Self::Patriot => "quick-patriot",
            Self::Gepard => "quick-gepard",
            Self::Drones => "quick-drones",
        }
    }

    fn defence(self) -> DefenceKind {
        match self {
            Self::Patriot => DefenceKind::Patriot,
            Self::Gepard => DefenceKind::Gepard,
            Self::Drones => DefenceKind::Drones,
        }
    }
}

/// A quick mission under way.
#[derive(Debug, Clone, Default)]
pub struct Quick {
    pub station: QuickStation,
    front: Option<QuickFront>,
    /// The console's unit (`Sim::units`), once placed; manned since.
    unit: Option<usize>,
    manned: bool,
    /// Seconds to the next look at the enemy's attacks.
    wait: f32,
}

impl Quick {
    pub fn new(station: QuickStation) -> Self {
        Self { station, ..Default::default() }
    }
}

/// Seconds into the war before the console is put down (the host's first frames have run).
const SETTLE: f64 = 2.0;
/// Where the console goes (m): a Patriot battery this far out from the airfield toward the
/// enemy (at most `PATRIOT_SHARE` of the way), a Gepard this far, a drone command center this
/// far short of the enemy's air defence.
const PATRIOT_OUT_M: f64 = 12_000.0;
const PATRIOT_SHARE: f64 = 0.35;
const GEPARD_OUT_M: f64 = 2_500.0;
const GEPARD_SHARE: f64 = 0.2;
const DRONES_SHORT_M: f64 = 8_000.0;
/// Each next choice for a drone command center this much further back (m).
const DRONES_STEP_M: f64 = 3_000.0;
/// The spots tried round the first choice when it is no place for the site (m along, across).
const TRIES: [(f64, f64); 9] = [
    (0.0, 0.0),
    (0.0, 1_000.0),
    (0.0, -1_000.0),
    (1_500.0, 0.0),
    (-1_500.0, 0.0),
    (1_500.0, 1_500.0),
    (1_500.0, -1_500.0),
    (-1_500.0, 1_500.0),
    (-1_500.0, -1_500.0),
];
/// How often the enemy's next attack is looked for (s).
const ATTACK_EVERY: f32 = 10.0;

/// A new quick mission's campaign in the theater of `code`.
pub fn campaign(
    station: QuickStation,
    code: &str,
    roe: u8,
    opponents: u8,
    start_hour: Option<u8>,
    settings: &crate::settings::Settings,
    data: &crate::mission::MissionData,
) -> anyhow::Result<ActiveCampaign> {
    let setup = stealth_campaign::CampaignSetup {
        theater: crate::mission::theater_index(code).unwrap_or(3),
        theater_code: code.to_string(),
        roe,
        opponents,
        seed: rand::random(),
        sky_ratio: 24.0,
        start_hour: start_hour.map_or(8.0, |h| h as f32),
        dynamic_weather: true,
        crew_scaling: true,
        era: stealth_mission::Era::Native,
        any_aircraft: false,
    };
    let rules = stealth_host::Rules {
        no_ai_missions: true,
        airframe_losses: false,
        ..super::rules_of(settings, false)
    };
    let mut c = ActiveCampaign::new(format!("quick-{}", station.name()), setup, data, rules)?;
    c.quick = Some(Quick::new(station));
    Ok(c)
}

/// `--quick-station patriot|gepard|drones`: straight into a quick mission (`--theater`,
/// `--roe`, `--opponents`, `--start-hour` as for a campaign).
pub fn from_args() -> Option<QuickStation> {
    let a = std::env::args().skip_while(|a| a != "--quick-station").nth(1)?;
    QuickStation::parse(&a)
}

/// One frame of a quick mission (alone: the host's): the console put down and manned, the
/// enemy's attacks ordered, the end on leaving the console.
pub(super) fn frame(c: &mut ActiveCampaign, s: &mut Session, dt: f32) -> Vec<HostEvent> {
    let mut out = Vec::new();
    let Some(mut q) = c.quick.take() else { return out };
    // Left the console (or lost it): over, back to the menu.
    if q.manned && c.phase == Phase::Ops {
        c.quick = Some(q);
        c.exit = true;
        s.next.set(crate::settings::AppState::Menu);
        return out;
    }
    if matches!(c.phase, Phase::Station { .. }) {
        q.manned = true;
        // Test aid: `--quick-leave <s>` leaves the console so far into the war.
        let leave = std::env::args().skip_while(|a| a != "--quick-leave").nth(1);
        if let Some(at) = leave.and_then(|s| s.parse::<f64>().ok())
            && c.state().clock >= at
        {
            c.actions.push(Action::Station(StationCmd::Leave));
        }
    }
    let Some(host) = c.host.as_mut() else {
        c.quick = Some(q);
        return out;
    };
    let st = &mut host.state;
    if st.clock < SETTLE {
        c.quick = Some(q);
        return out;
    }
    if q.front.is_none() {
        q.front = st.quick_front();
    }
    // The console put down where the enemy comes, and manned.
    if q.unit.is_none() {
        let sim = &mut s.combat.sim;
        let spot = q.front.and_then(|f| spot(q.station, &f, st, sim));
        if let Some((x, y)) = spot {
            let unit = match q.station {
                QuickStation::Patriot => {
                    sim.place_patriot(x, y);
                    // The radar, then its three launchers.
                    sim.units().len().checked_sub(4)
                }
                QuickStation::Gepard => {
                    sim.place_gepard(x, y);
                    sim.units().len().checked_sub(1)
                }
                QuickStation::Drones => {
                    sim.place_drone_center(x, y);
                    sim.units().len().checked_sub(1)
                }
            };
            if let Some(k) = unit {
                info!("quick {}: console unit {k} at ({x}, {y})", q.station.name());
                q.unit = Some(k);
                c.actions.push(Action::Station(StationCmd::Man { unit: k as u16 }));
            }
        }
    }
    // The enemy attacks the place (again, once the last attack is over).
    q.wait -= dt;
    if let Some(f) = q.front.filter(|_| q.unit.is_some() && q.wait <= 0.0) {
        q.wait = ATTACK_EVERY;
        let drone_theater = stealth_mission::drone_theater(&st.setup.theater_code);
        let attacks: &[QuickAttack] = match q.station {
            QuickStation::Patriot => &[QuickAttack::Raid],
            QuickStation::Gepard if drone_theater => &[QuickAttack::Drones, QuickAttack::Raid],
            QuickStation::Gepard => &[QuickAttack::Insertion, QuickAttack::Raid],
            QuickStation::Drones if drone_theater => &[QuickAttack::Drones],
            QuickStation::Drones => &[],
        };
        let mut ev = Vec::new();
        for &how in attacks {
            st.quick_attack(f.place, how, &mut ev);
        }
        out.extend(ev.into_iter().map(HostEvent::Campaign));
    }
    c.quick = Some(q);
    out
}

/// Where the console goes (map units): on dry land in friendly territory, clear of the places,
/// sites and units, near the first choice.
fn spot(
    station: QuickStation,
    f: &QuickFront,
    st: &stealth_campaign::CampaignState,
    sim: &stealth_sim::Sim,
) -> Option<(i32, i32)> {
    let m = |p: (i32, i32)| (p.0 as f64 * M_PER_MAP, p.1 as f64 * M_PER_MAP);
    let ((ax, ay), (ex, ey)) = (m(f.at), m(f.enemy));
    let (dx, dy) = (ex - ax, ey - ay);
    let d = dx.hypot(dy).max(1.0);
    let (ux, uy) = (dx / d, dy / d);
    // The first choices, in order.
    let centres: Vec<(f64, f64)> = match station {
        QuickStation::Patriot => {
            let out = PATRIOT_OUT_M.min(d * PATRIOT_SHARE);
            vec![(ax + ux * out, ay + uy * out)]
        }
        QuickStation::Gepard => {
            let out = GEPARD_OUT_M.min(d * GEPARD_SHARE);
            vec![(ax + ux * out, ay + uy * out)]
        }
        QuickStation::Drones => {
            // Short of the enemy air defence unit nearest the airfield, further back toward
            // the airfield until on friendly ground.
            let enemy = (0..sim.units().len())
                .filter(|&k| !sim.aaa_blue(k) && !sim.units()[k].destroyed)
                .map(|k| m((sim.units()[k].x, sim.units()[k].y)))
                .min_by(|a, b| (a.0 - ax).hypot(a.1 - ay).total_cmp(&(b.0 - ax).hypot(b.1 - ay)));
            match enemy {
                Some((gx, gy)) => {
                    let (dx, dy) = (ax - gx, ay - gy);
                    let d = dx.hypot(dy).max(1.0);
                    let mut short = DRONES_SHORT_M.min(d * 0.5);
                    let mut all = Vec::new();
                    while short < d {
                        all.push((gx + dx / d * short, gy + dy / d * short));
                        short += DRONES_STEP_M;
                    }
                    all
                }
                None => vec![(ax + ux * GEPARD_OUT_M, ay + uy * GEPARD_OUT_M)],
            }
        }
    };
    let kind = station.defence();
    let at = |(cx, cy): (f64, f64), (along, across): (f64, f64)| {
        let (x, y) = (cx + ux * along - uy * across, cy + uy * along + ux * across);
        ((x / M_PER_MAP).round() as i32, (y / M_PER_MAP).round() as i32)
    };
    // Clear of the units already standing there (the air defence of the place).
    let clear = |(x, y): (i32, i32)| {
        (0..sim.units().len()).all(|k| {
            let u = &sim.units()[k];
            u.destroyed || dist(u.x - x, u.y - y) > 24
        })
    };
    let friendly = |(x, y): (i32, i32)| {
        let nearest = st.places.iter().min_by_key(|p| dist(p.x - x, p.y - y));
        nearest.is_some_and(|p| p.owner == Side::Blue)
    };
    let fine = centres.iter().find_map(|&c| {
        TRIES
            .iter()
            .map(|&t| at(c, t))
            .find(|&(x, y)| st.deploy_refusal(x, y, kind, &[]).is_none() && clear((x, y)))
    });
    // Nowhere fine: the first choice on friendly ground.
    fine.or_else(|| centres.iter().map(|&c| at(c, (0.0, 0.0))).find(|&p| friendly(p)))
}
