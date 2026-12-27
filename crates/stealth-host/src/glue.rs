//! Between the campaign (stealth-campaign) and the simulation (stealth-sim): what the
//! simulation shows the campaign, and the missions the campaign's sorties become.

use stealth_campaign::{
    AiTarget, Aircraft, CampaignSetup, CampaignState, ConvoyUnit, FlightView, GroundView,
    MissionKind, PlayerId, PlayerPos, RedJob, Report, Side, Sortie, SortieEnd, WorldView,
};
use stealth_i18n::t;
use stealth_mission::{GameData, Mission, MissionKind as GenKind, MissionSettings, Seed};
use stealth_sim::aaa::GroundKind;
use stealth_sim::ai_missions::{AiTask, RedType};
use stealth_sim::{Sim, fflags, oflags};

/// Metres per world unit.
const WU: f64 = 512_000.0 / 1_048_576.0;

pub fn side_of(blue: bool) -> Side {
    if blue { Side::Blue } else { Side::Red }
}

/// The campaign's mission: a strike mission of the theater (for its settings, briefing date,
/// time and weather) with the theater's own world and no aircraft of its own.
pub fn base_mission(setup: &CampaignSetup, data: &GameData) -> anyhow::Result<Mission> {
    let settings = MissionSettings {
        theater: setup.theater,
        roe: setup.roe,
        opponents: setup.opponents,
        kind: GenKind::Strike,
        era: setup.era,
        any_aircraft: setup.any_aircraft,
        ..Default::default()
    };
    let mut m =
        stealth_mission::generate(data, &settings, Seed::Srand((setup.seed & 0xFFFF) as u16))?;
    let td = data.theaters.get(setup.theater).ok_or_else(|| anyhow::anyhow!("no theater"))?;
    m.world = td.world_for(setup.era).clone();
    m.drones = None;
    m.time.deadline_ticks = 0;
    m.time.has_deadline = false;
    Ok(m)
}

/// The theater's land and water, for the campaign to put its forward batteries on land (flat
/// with the classic terrain).
pub fn terrain(setup: &CampaignSetup, data: &GameData, classic: bool) -> stealth_campaign::Terrain {
    let code = setup.theater_code.to_ascii_lowercase();
    let hills = if classic { Default::default() } else { crate::theater::hills(&code) };
    let relief = crate::theater::relief(&setup.theater_code.to_ascii_lowercase());
    let relief = (!relief.cells().is_empty()).then(|| std::sync::Arc::new(relief.cells().to_vec()));
    stealth_campaign::Terrain::new(
        data.theaters.get(setup.theater).cloned().map(std::sync::Arc::new),
        relief,
        hills,
    )
}

/// The simulation's vehicles of a side's convoy `id` (`garrison`: the side's tank and infantry
/// fighting vehicle in the era, `Sim::garrison_kinds`): the enemy columns are covered by a
/// Shilka, a ZSU-57-2 or an infrared missile vehicle (SA-13, SA-9) in turn, every other friendly
/// one by a Chaparral instead of its gun (in the years they served: the simulation gives a gun
/// back in the others).
pub fn convoy_kinds(
    id: u32,
    side: Side,
    units: &[ConvoyUnit],
    garrison: (GroundKind, GroundKind),
) -> Vec<GroundKind> {
    let blue = side == Side::Blue;
    let (tank, ifv) = garrison;
    units
        .iter()
        .map(|u| match u {
            ConvoyUnit::Tank => tank,
            ConvoyUnit::Carrier => ifv,
            ConvoyUnit::Escort if blue && id % 2 == 1 => GroundKind::Chaparral,
            ConvoyUnit::Escort if blue => GroundKind::Gepard,
            ConvoyUnit::Escort => match id % 6 {
                0 | 3 => GroundKind::Zsu,
                1 | 4 => GroundKind::Zsu572,
                2 => GroundKind::Sa13,
                _ => GroundKind::Sa9,
            },
            ConvoyUnit::CivTruck => GroundKind::CivTruck,
            ConvoyUnit::ArmyTruck => GroundKind::ArmyTruck,
            ConvoyUnit::Technical => GroundKind::Technical,
        })
        .collect()
}

/// What the simulation shows the campaign.
pub fn world_view(sim: &Sim) -> WorldView {
    let aaa = sim
        .units()
        .iter()
        .enumerate()
        .map(|(k, u)| {
            let convoy = sim.unit_convoy(k);
            let vehicle = match u.kind {
                k if k.tank() => Some(ConvoyUnit::Tank),
                k if k.carrier() => Some(ConvoyUnit::Carrier),
                GroundKind::CivTruck => Some(ConvoyUnit::CivTruck),
                GroundKind::ArmyTruck => Some(ConvoyUnit::ArmyTruck),
                GroundKind::Technical => Some(ConvoyUnit::Technical),
                _ if convoy != 0 => Some(ConvoyUnit::Escort),
                _ => None,
            };
            GroundView {
                x: u.x,
                y: u.y,
                side: side_of(sim.aaa_blue(k)),
                alive: !u.destroyed,
                vehicle,
                convoy,
                facility: None,
            }
        })
        .collect();
    let flights = sim
        .flights()
        .iter()
        .enumerate()
        .filter(|(_, u)| {
            u.flags & (fflags::EXISTS | fflags::AIRBORNE) == fflags::EXISTS | fflags::AIRBORNE
                && u.flags & fflags::DESTROYED == 0
                && u.speed > 0
        })
        .filter_map(|(i, u)| {
            let tag = sim.campaign_flight(i).map_or(0, |f| f.tag);
            let blue = sim.friendly_unit(i, u.spec);
            // The base traffic is no part of the war.
            (tag != 0 || !blue).then_some(FlightView { x: u.x, y: u.y, side: side_of(blue), tag })
        })
        .collect();
    let players = (0..sim.pilot_count() as u8)
        .filter_map(|id| {
            let p = sim.pilot_view(id)?;
            // A helicopter flies low: off the ground is airborne.
            let landed = sim.pilot_landed(id);
            let airborne = if sim.pilot_helicopter(id) { !landed } else { p.alt > 50 };
            let hover_over = sim.pilot_over_unit(id).map(|k| k as u32);
            Some(PlayerPos { id: PlayerId(id), x: p.mx, y: p.my, airborne, landed, hover_over })
        })
        .collect();
    WorldView { units: aaa, flights, players }
}

/// The simulation's ground units as the campaign sees them: `world_view`, with each strategic
/// facility's building tagged with its facility, as `Host::tag_facilities` does. A building
/// stands exactly where its facility is, so this works without the host (a coop client's frag
/// mode). Without the tags, the campaign takes the buildings for guns.
pub fn campaign_view(state: &CampaignState, sim: &Sim) -> WorldView {
    let mut view = world_view(sim);
    for (k, u) in sim.units().iter().enumerate() {
        if !u.kind.structure() {
            continue;
        }
        if let Some(f) = state.facilities.iter().find(|f| (f.x, f.y) == (u.x, u.y)) {
            view.units[k].facility = Some(f.id);
        }
    }
    view
}

/// Enemy SAM sites a friendly aircraft detects now: their radar painted a player (his RWR)
/// or they fire at friendly aircraft, or a friendly aircraft is within their radar's range and
/// above its horizon (its RWR picks the radar up), or a drone of a command center found it
/// (the drones carry cameras, not RWRs).
pub fn spotted(state: &CampaignState, sim: &Sim) -> Vec<Report> {
    let found: Vec<usize> = sim
        .uav_known()
        .iter()
        .filter_map(|s| match *s {
            stealth_sim::uav::Seen::Object(o) => Some(o as usize),
            stealth_sim::uav::Seen::Aaa(_) => None,
        })
        .collect();
    let eyes: Vec<(i32, i32, f64)> = sim
        .flights()
        .iter()
        .enumerate()
        .filter(|(_, u)| {
            u.flags & (fflags::EXISTS | fflags::AIRBORNE) == fflags::EXISTS | fflags::AIRBORNE
                && u.flags & fflags::DESTROYED == 0
                && u.speed > 0
        })
        .filter(|(i, u)| sim.friendly_unit(*i, u.spec) && sim.uav_of_flight(*i).is_none())
        .map(|(_, u)| (u.x, u.y, u.alt.max(0) as f64 * WU))
        .collect();
    let objects = sim.objects();
    state
        .sites
        .iter()
        .filter(|s| s.kind == stealth_campaign::SiteKind::Sam && s.alive() && !s.spotted)
        .filter_map(|s| {
            let i = s.object as usize;
            let o = objects.get(i)?;
            if o.unit_type == 0 {
                return None;
            }
            let rwr = o.flags & (oflags::PAINTED | oflags::TRACKING) != 0 || sim.site_engaging(i);
            let range = (sim.radar_range(o.unit_type) * 64) as f64;
            let seen = eyes.iter().any(|&(x, y, alt)| {
                // Radar horizon (map units) of a target at `alt` metres.
                let horizon = 4120.0 * (alt.sqrt() + 3.2) / 15.625;
                ((x - o.x) as f64).hypot((y - o.y) as f64) < range.min(horizon)
            });
            (rwr || seen || found.contains(&i)).then_some(Report::SiteSpotted { object: s.object })
        })
        .collect()
}

/// How a sortie ended, from the simulation's end record (the message id of the debrief's
/// title).
pub fn sortie_end(e: &stealth_sim::MissionEnd) -> (SortieEnd, &'static str) {
    match (e.outcome, e.landing_type) {
        (0, 2) => (SortieEnd::Ejected, "debrief-sortie-ejected"),
        (0, 4) => (SortieEnd::Rescued, "debrief-sortie-rescued"),
        (8, _) => (SortieEnd::Captured, "debrief-sortie-captured"),
        (0, _) => (SortieEnd::Landed, "debrief-sortie-landed"),
        (6, _) => (SortieEnd::Crashed, "debrief-sortie-ejection-failed"),
        (7, _) => (SortieEnd::Aborted, "debrief-sortie-aborted"),
        (stealth_sim::OUTCOME_HANDED_OVER, _) => {
            (SortieEnd::HandedOver, "debrief-sortie-handed-over")
        }
        (5, _) => (SortieEnd::Crashed, "debrief-sortie-bad-landing"),
        _ => (SortieEnd::Crashed, "debrief-sortie-crashed"),
    }
}

/// The simulation's AI type of a player's aircraft.
pub fn ai_spec(aircraft: Aircraft) -> i32 {
    use stealth_sim::ai_missions as t;
    match aircraft {
        Aircraft::F117 => t::F117,
        Aircraft::F16 => t::F16,
        Aircraft::UH60 => t::UH60,
        Aircraft::AH1Z => t::AH1Z,
        Aircraft::Tornado => t::TORNADO,
        Aircraft::A10 => t::A10,
        Aircraft::RAH66 => t::RAH66,
        Aircraft::AV8B => t::AV8B,
        Aircraft::OH58 => t::OH58,
        Aircraft::CH47 => t::CH47,
        Aircraft::F22 => t::F22,
        Aircraft::AH64 => t::AH64,
        Aircraft::FA18E => t::FA18E,
        Aircraft::EA18G => t::EA18G,
        Aircraft::A6 => t::A6,
        Aircraft::F14 => t::F14,
        Aircraft::F111 => t::F111,
        Aircraft::F4E => t::F4E,
        Aircraft::F15E => t::F15E,
        Aircraft::F35C => t::F35C,
        Aircraft::Rafale => t::RAFALE,
        Aircraft::Typhoon => t::TYPHOON,
        Aircraft::MH60R => t::MH60R,
        // Player-only: the AI flies it (a player who left it) as a transport.
        Aircraft::C5 | Aircraft::AC130 => stealth_sim::munitions::C5,
    }
}

/// What an AI flight goes for, as the simulation flies it.
pub fn ai_task(target: AiTarget) -> AiTask {
    match target {
        AiTarget::Object(o) => AiTask::Strike(o as usize),
        AiTarget::Ground { x, y } => AiTask::Ground(x, y),
        AiTarget::Recon { object } => AiTask::Recon(object as usize),
        AiTarget::Patrol { x, y } => AiTask::Patrol(x, y),
        AiTarget::Hunt { tag, x, y } => AiTask::Hunt(tag, x, y),
    }
}

/// The ground units (air defence unit indices) of the objective of the AI flight one of whose
/// aircraft has campaign tag `tag`, for its CAS passes (none for other missions).
pub fn cas_units(state: &CampaignState, tag: u32) -> Vec<u32> {
    use stealth_campaign::Objective;
    let Some(m) = state.ai_mission_of_tag(tag) else { return Vec::new() };
    match &m.offer.objective {
        Objective::Cas { aaa, .. }
        | Objective::Battery { aaa, .. }
        | Objective::Facility { aaa, .. }
        | Objective::Armour { aaa, .. }
        | Objective::Support { aaa, .. } => aaa.clone(),
        _ => Vec::new(),
    }
}

/// Where an AI flight's target is (map units).
pub fn ai_target_point(state: &CampaignState, target: AiTarget) -> (i32, i32) {
    match target {
        AiTarget::Object(o) | AiTarget::Recon { object: o } => {
            state.site(o).map_or((0, 0), |s| (s.x, s.y))
        }
        AiTarget::Ground { x, y } | AiTarget::Patrol { x, y } | AiTarget::Hunt { x, y, .. } => {
            (x, y)
        }
    }
}

/// The simulation's job of an enemy AI flight.
pub fn red_type(job: RedJob) -> RedType {
    match job {
        RedJob::Strike => RedType::Strike,
        RedJob::Fighter => RedType::Fighter,
        RedJob::Recon => RedType::Recon,
        RedJob::Helicopter => RedType::Helicopter,
    }
}

/// Stores for a kind of mission (weapon table indices, the generator's bays).
pub fn stores(kind: MissionKind) -> [i16; 4] {
    match kind {
        MissionKind::Recon => [16, 0, 2, 0],
        MissionKind::Sead => [2, 2, 5, 0],
        MissionKind::Cas => [5, 7, 5, 0],
        // Mavericks and Rockeyes at the boats (a gunship takes its own load).
        MissionKind::FleetDefence => [5, 7, 5, 0],
        MissionKind::Strike | MissionKind::Interdiction => [6, 8, 6, 0],
        MissionKind::AntiShip => [4, 3, 5, 0],
        // The Seahawk's own: Hellfires and two torpedoes (`loadout::PlannedLoadout::of`).
        MissionKind::Asw => [20, 24, 24, -1],
        MissionKind::Cap
        | MissionKind::Escort
        | MissionKind::Insertion
        | MissionKind::Intercept
        | MissionKind::Defend
        | MissionKind::Csar
        | MissionKind::Awacs
        | MissionKind::Resupply
        | MissionKind::Logistics => [1, 0, 1, 0],
        // The cargo jet carries no stores: its load is the cargo run's.
        MissionKind::Airlift => [-1, -1, -1, -1],
    }
}

/// The submarine hunt of an ASW objective as the simulation sets it up: a carrier's group to
/// close on, or a barrier line to slip past from the enemy's side (the enemy place nearest it).
pub fn hunt_target(
    state: &CampaignState,
    objective: &stealth_campaign::Objective,
) -> Option<stealth_sim::asw::HuntTarget> {
    use stealth_campaign::{Objective, Side};
    use stealth_sim::asw::HuntTarget;
    match *objective {
        Objective::Asw { carrier } => Some(HuntTarget::Carrier(carrier as usize)),
        Objective::Barrier { a, b } => {
            let (sa, sb) = (state.site(a)?, state.site(b)?);
            let (mx, my) = ((sa.x + sb.x) / 2, (sa.y + sb.y) / 2);
            let enemy = state
                .places
                .iter()
                .filter(|p| p.owner == Side::Red)
                .min_by_key(|p| ((p.x - mx) as i64).pow(2) + ((p.y - my) as i64).pow(2))
                .map(|p| (p.x, p.y))?;
            Some(HuntTarget::Barrier { a: a as usize, b: b as usize, enemy })
        }
        _ => None,
    }
}

/// The objective a sortie puts in the simulation's primary slot (mission type 1 photo, 2
/// destroy; object).
pub fn sim_objective(sortie: &Sortie) -> Option<(i32, usize)> {
    use stealth_campaign::Objective;
    match sortie.offer.objective {
        Objective::Recon { object, .. } => Some((1, object as usize)),
        Objective::Strike { airfield, .. } => Some((2, airfield as usize)),
        Objective::Interdict { object, .. } => Some((2, object as usize)),
        Objective::AntiShip { ship } => Some((2, ship as usize)),
        Objective::Asw { carrier } => Some((stealth_sim::asw::HUNT_MISSION, carrier as usize)),
        Objective::Barrier { a, .. } => Some((stealth_sim::asw::HUNT_MISSION, a as usize)),
        Objective::FleetDefence { carrier } => {
            Some((stealth_sim::naval::RAID_MISSION, carrier as usize))
        }
        Objective::Sead { ref sites, .. } => sites.first().map(|&o| (2, o as usize)),
        _ => None,
    }
}

/// The sortie as a mission (briefing, kneeboard, route, stores): from the base to the target
/// and back.
pub fn sortie_mission(base: &Mission, state: &CampaignState, sortie: &Sortie) -> Mission {
    use stealth_mission::{Base, Bay, MapPoint, OrdersLine, Plane};
    let mut m = base.clone();
    // The real F-117A (not the Retro F-117), chosen for the sortie.
    let realistic = sortie.aircraft == Aircraft::F117 && sortie.realistic;
    m.settings.plane = if realistic { Plane::Lockheed } else { Plane::Fictional };
    let o = &sortie.offer;
    let b = state.site(sortie.base);
    let (bx, by) = b.map_or((0x4000, 0x4000), |s| (s.x, s.y));
    let home = Base {
        object_index: sortie.base as i16,
        name: b.map(|s| s.name.clone()).unwrap_or_default(),
        position: MapPoint { x: bx, y: by },
        carrier: b.is_some_and(|s| s.kind == stealth_campaign::SiteKind::Carrier),
        neutral: false,
        distance: 0,
    };
    // The briefing's times name the generated mission's bases: the sortie's instead.
    let bl = &mut m.briefing;
    for l in [&mut bl.base_date_line, &mut bl.depart_line] {
        *l = l.replace(&m.takeoff.name, &home.name);
    }
    bl.land_line = bl.land_line.replace(&m.landing.name, &home.name);
    // It leaves now (the campaign's clock), not at the generated mission's time.
    let secs = (state.sky_hours().rem_euclid(24.0) * 3600.0) as i32;
    let depart = format!("{:02}:{:02}", secs / 3600, secs / 60 % 60);
    bl.depart_line = bl.depart_line.replace(&m.time.depart, &depart);
    m.time.base_hour = (secs / 3600) as u8;
    m.time.tod_ticks = secs % 3600 / 2;
    m.time.depart = depart;
    m.takeoff = home.clone();
    // An airlift lands at the base its cargo is for.
    let dest = match o.objective {
        stealth_campaign::Objective::Airlift { run } => state
            .cargo_runs
            .iter()
            .find(|r| r.id == run)
            .and_then(|r| state.site(r.to).map(|s| (r.to, s))),
        _ => None,
    };
    m.landing = match dest {
        Some((k, s)) => Base {
            object_index: k as i16,
            name: s.name.clone(),
            position: MapPoint { x: s.x, y: s.y },
            ..home
        },
        None => home,
    };
    m.briefing.land_line = m.briefing.land_line.replace(&m.takeoff.name, &m.landing.name);
    let target = MapPoint { x: o.x, y: o.y };
    let mid = MapPoint { x: (bx + o.x) / 2, y: (by + o.y) / 2 };
    // An intercept meets the helicopters on their track, then follows them to their goal.
    let then = match o.objective {
        stealth_campaign::Objective::Intercept { insertion } => state
            .insertion(insertion)
            .and_then(|i| state.site(i.target))
            .map_or(target, |s| MapPoint { x: s.x, y: s.y }),
        _ => target,
    };
    let back = MapPoint { x: m.landing.position.x, y: m.landing.position.y };
    m.waypoints = [mid, target, then, back];
    // The fuel planned for that route (as for the drone missions), not the generated one's.
    let mut at = (bx, by);
    let mut length = 0.0;
    for p in &m.waypoints {
        length += ((p.x - at.0) as f64).hypot((p.y - at.1) as f64);
        at = (p.x, p.y);
    }
    m.route_length = (length / 64.0) as i16;
    let old_fuel = m.fuel_lbs.to_string();
    m.fuel_lbs = 12 * m.route_length;
    m.briefing.fuel_line = m.briefing.fuel_line.replace(&old_fuel, &m.fuel_lbs.to_string());
    // The targets are the campaign's: nothing of the generated strike mission's stays.
    let (object, shape_name, area) = primary_target(state, &o.objective);
    let p = &mut m.primary;
    // "SEAD - Wittstock": the place (the kneeboard puts the kind before it).
    p.place_name = o.title.arg_text("place").unwrap_or_else(|| o.title.tr());
    p.position = object.and_then(|k| state.site(k)).map_or(target, |s| MapPoint { x: s.x, y: s.y });
    p.mission_type = match o.kind {
        MissionKind::Recon => 1,
        MissionKind::Airlift => 4,
        k if airborne(k) => 8,
        _ => 2,
    };
    p.type_name = o.kind.name().into();
    p.object_index = object.map_or(-1, |k| k as i16);
    p.shape_name = shape_name;
    p.area_target = area;
    p.placed_by_generator = false;
    p.special_model = None;
    let s = &mut m.secondary;
    s.position = MapPoint { x: 0, y: 0 };
    s.mission_type = 0;
    s.object_index = -1;
    s.shape_name = String::new();
    s.place_name = String::new();
    s.special_model = None;
    let what = match o.objective {
        stealth_campaign::Objective::Battery { .. } => t!(BATTERY_TASK),
        stealth_campaign::Objective::Facility { .. } => t!(FACILITY_TASK),
        stealth_campaign::Objective::Armour { .. } => t!(ARMOUR_TASK),
        stealth_campaign::Objective::Support { .. } => t!(SUPPORT_TASK),
        stealth_campaign::Objective::Defend { raid }
            if state.raid(raid).is_some_and(|r| r.sam.is_some()) =>
        {
            t!(SEAD_DEFENCE_TASK)
        }
        _ if sortie.aircraft.cargo() => describe_heli(o.kind),
        _ => describe(o.kind),
    };
    // In this process's language: the briefing is built where it is shown.
    let title = o.title.tr();
    m.briefing.title = title.clone();
    m.briefing.primary_summary = summary(state, sortie);
    m.briefing.primary_objective = what.to_string();
    m.briefing.secondary_summary = String::new();
    m.briefing.secondary_objective = String::new();
    m.orders.primary = title.to_uppercase();
    m.orders.secondary = String::new();
    m.orders.return_to = format!("RETURN TO {}", m.landing.name.to_ascii_uppercase());
    m.orders.lines = vec![
        OrdersLine { text: title.clone(), color: 15 },
        OrdersLine { text: what.into(), color: 11 },
        OrdersLine { text: m.orders.return_to.clone(), color: 11 },
    ];
    // The real F-117A's two bays: the briefed stores without the air-to-air missiles.
    m.loadout.bays = stores(o.kind)
        .into_iter()
        .filter(|&w| !realistic || !matches!(w, 0 | 1))
        .map(|w| Bay { weapon: w, name: String::new(), count: 1 })
        .collect();
    m.loadout.usable_bays = if sortie.aircraft.cargo() || sortie.aircraft.airlifter() {
        0
    } else if realistic {
        2
    } else {
        4
    };
    m
}

/// Missions against aircraft or over a point: nothing on the ground to photograph.
pub fn airborne(kind: MissionKind) -> bool {
    matches!(
        kind,
        MissionKind::Cap
            | MissionKind::Escort
            | MissionKind::Insertion
            | MissionKind::Intercept
            | MissionKind::Defend
            | MissionKind::Csar
            | MissionKind::Awacs
            | MissionKind::Resupply
            | MissionKind::Logistics
    )
}

/// The base an airlift lands at and what it carries, for its briefing.
fn airlift_summary(state: &CampaignState, run: u32) -> Option<String> {
    let r = state.cargo_runs.iter().find(|r| r.id == run)?;
    let site = |k: u16| state.site(k).map_or(String::new(), |s| s.name.clone());
    let load: u32 = r.load.iter().map(|&(_, n)| n).sum();
    Some(t!("brief-airlift", base = site(r.to), from = site(r.from), count = load))
}

/// What an enemy forward battery's offer asks for (message id).
pub const BATTERY_TASK: &str = "brief-battery-task";
/// What an offer on an enemy strategic facility asks for (message id).
pub const FACILITY_TASK: &str = "brief-facility-task";
/// What the defence of a SAM battery against enemy SEAD asks for (message id).
pub const SEAD_DEFENCE_TASK: &str = "brief-sead-defence-task";
/// What the armour columns' offers ask for (message ids).
pub const ARMOUR_TASK: &str = "brief-armour-task";
pub const SUPPORT_TASK: &str = "brief-support-task";

/// The world object an objective is about (None: aircraft or an area), what it is for the
/// kneeboard, and whether it is an area target.
fn primary_target(
    state: &CampaignState,
    o: &stealth_campaign::Objective,
) -> (Option<u16>, String, bool) {
    use stealth_campaign::{Objective, SiteKind};
    let object = match *o {
        Objective::Recon { object, .. }
        | Objective::Interdict { object, .. }
        | Objective::AntiShip { ship: object }
        | Objective::Strike { airfield: object, .. } => Some(object),
        Objective::Sead { ref sites, .. } => sites.first().copied(),
        Objective::Cas { .. } => return (None, t!("brief-shape-guns").into(), true),
        Objective::Battery { .. } => return (None, t!("brief-shape-battery").into(), true),
        Objective::Facility { .. } => return (None, t!("brief-shape-facility").into(), true),
        Objective::Armour { .. } => return (None, t!("brief-shape-armour").into(), true),
        Objective::Support { .. } => return (None, t!("brief-shape-armour-guns").into(), true),
        Objective::Airlift { run } => state.cargo_runs.iter().find(|r| r.id == run).map(|r| r.to),
        _ => return (None, String::new(), false),
    };
    let name = object.and_then(|k| state.site(k)).map_or(String::new(), |s| {
        t!(match s.kind {
            SiteKind::Airfield | SiteKind::Farp => "brief-shape-airfield",
            SiteKind::Carrier => "brief-shape-carrier",
            SiteKind::City => "brief-shape-city",
            SiteKind::Sam => "brief-shape-sam",
            SiteKind::Ship => "brief-shape-ship",
        })
        .into()
    });
    (object, name, false)
}

/// The intelligence summary of a sortie's target, in this process's language.
pub fn summary(state: &CampaignState, sortie: &Sortie) -> String {
    use stealth_campaign::Objective;
    let o = &sortie.offer;
    let site = |k: u16| state.site(k).map_or(String::new(), |s| s.name.clone());
    match o.objective {
        Objective::Recon { object, .. } => t!("brief-recon", place = site(object)),
        Objective::Sead { ref sites, .. } => t!("brief-sead", count = sites.len()),
        Objective::Cas { ref aaa, .. } => t!("brief-cas", count = aaa.len()),
        Objective::Battery { ref aaa, .. } => t!("brief-battery", count = aaa.len()),
        Objective::Facility { facility, .. } => match state.facility(facility) {
            Some(f) => {
                let place = f.place.and_then(|p| state.place(p)).map_or("", |p| p.name.as_str());
                t!("brief-facility", what = t!(f.kind.name_id()), place = place)
            }
            None => String::new(),
        },
        Objective::Armour { ref aaa, convoy } => {
            let to = state
                .convoys
                .iter()
                .find(|v| v.id == convoy)
                .map_or(String::new(), |v| state.places[v.place as usize].name.clone());
            t!("brief-armour", count = aaa.len(), place = to)
        }
        Objective::Support { ref aaa, place, .. } => t!(
            "brief-support",
            place = state.places[place as usize].name.clone(),
            count = aaa.len()
        ),
        Objective::Strike { airfield, .. } => t!("brief-strike", place = site(airfield)),
        Objective::Interdict { object, .. } => t!("brief-interdict", place = site(object)),
        Objective::AntiShip { .. } => t!("brief-anti-ship").into(),
        Objective::Asw { carrier } => t!("brief-asw", carrier = site(carrier)),
        Objective::FleetDefence { carrier } => t!("brief-fleet-defence", carrier = site(carrier)),
        Objective::Barrier { a, b } => t!("brief-asw-barrier", a = site(a), b = site(b)),
        Objective::Resupply { request } => match state.supply_request(request) {
            Some(r) => t!("brief-resupply", unit = r.title().tr(), task = describe(o.kind)),
            None => describe(o.kind).into(),
        },
        Objective::Logistics { site, leg } => match state.deployment(site) {
            Some(d) => format!(
                "Cargo {} of {} for the new {}. {}",
                leg + 1,
                d.loads,
                d.title(),
                describe(o.kind)
            ),
            None => describe(o.kind).into(),
        },
        Objective::Airlift { run } => match airlift_summary(state, run) {
            Some(s) => format!("{s} {}", describe(o.kind)),
            None => describe(o.kind).into(),
        },
        Objective::Intercept { insertion } | Objective::Escort { insertion } => {
            match state.insertion_status(insertion) {
                Some(s) => t!("brief-status", status = s.tr(), task = describe(o.kind)),
                None => describe(o.kind).into(),
            }
        }
        _ => describe(o.kind).into(),
    }
}

/// What a kind of mission asks the pilot for, in this process's language.
pub fn describe(kind: MissionKind) -> &'static str {
    t!(&format!("brief-task-{}", kind.name().to_ascii_lowercase()))
}

/// What a kind of mission asks of the helicopter pilot (insertions and rescues).
pub fn describe_heli(kind: MissionKind) -> &'static str {
    match kind {
        MissionKind::Insertion => t!("brief-task-heli-insertion"),
        MissionKind::Csar => t!("brief-task-heli-csar"),
        k => describe(k),
    }
}

/// The friendly side's base nearest the front (where a player waits between sorties).
pub fn default_base(state: &CampaignState) -> Option<usize> {
    let front = state.front(Side::Blue);
    let (x, y) =
        front.first().and_then(|&p| state.place(p)).map_or((0x4000, 0x4000), |p| (p.x, p.y));
    state.nearest_player_base(x, y).map(|b| b as usize)
}

/// The kind of player site a mannable unit is (a Patriot or NASAMS battery: its radar).
pub fn defence_kind(kind: stealth_sim::aaa::GroundKind) -> Option<stealth_campaign::DefenceKind> {
    use stealth_campaign::DefenceKind;
    use stealth_sim::aaa::GroundKind;
    match kind {
        // The M163 and the Hawk stand in for them in the eras before them.
        GroundKind::Gepard | GroundKind::M163 => Some(DefenceKind::Gepard),
        GroundKind::PatriotRadar | GroundKind::HawkRadar => Some(DefenceKind::Patriot),
        GroundKind::DroneCenter => Some(DefenceKind::Drones),
        GroundKind::NasamsRadar => Some(DefenceKind::Nasams),
        GroundKind::Chaparral => Some(DefenceKind::Chaparral),
        _ => None,
    }
}

/// The unit that keeps a site's stockpile (a Patriot battery's radar).
pub fn station_unit(kind: stealth_campaign::DefenceKind) -> stealth_sim::aaa::GroundKind {
    use stealth_campaign::DefenceKind;
    use stealth_sim::aaa::GroundKind;
    match kind {
        DefenceKind::Gepard => GroundKind::Gepard,
        DefenceKind::Patriot => GroundKind::PatriotRadar,
        DefenceKind::Drones => GroundKind::DroneCenter,
        DefenceKind::Nasams => GroundKind::NasamsRadar,
        DefenceKind::Fp7Site => GroundKind::Fp7Launcher,
        DefenceKind::FlamingoSite => GroundKind::FlamingoLauncher,
        DefenceKind::IskanderSite => GroundKind::IskanderTel,
        DefenceKind::Chaparral => GroundKind::Chaparral,
    }
}

/// A new site the players supplied stands at (x, y): a launch site's launcher is its ground unit
/// (returned).
pub fn place_site(
    sim: &mut Sim,
    kind: stealth_campaign::DefenceKind,
    x: i32,
    y: i32,
) -> Option<usize> {
    use stealth_campaign::DefenceKind;
    match kind {
        DefenceKind::Gepard => sim.place_gepard(x, y),
        DefenceKind::Patriot => sim.place_patriot(x, y),
        DefenceKind::Drones => sim.place_drone_center(x, y),
        DefenceKind::Nasams => sim.place_nasams(x, y),
        DefenceKind::Chaparral => sim.place_chaparral(x, y),
        // (The enemy's Iskander site: its TEL parked there.)
        DefenceKind::Fp7Site | DefenceKind::FlamingoSite | DefenceKind::IskanderSite => {
            let blue = kind.side() == stealth_campaign::Side::Blue;
            return Some(sim.spawn_launcher(station_unit(kind), (x, y), (x, y), blue, true));
        }
    }
    None
}

/// The simulation's missile of a campaign missile strike.
pub fn sim_missile(
    m: stealth_campaign::missile_strikes::StrikeMissile,
) -> stealth_sim::strike_missiles::MissileKind {
    use stealth_campaign::missile_strikes::StrikeMissile as C;
    use stealth_sim::strike_missiles::MissileKind as S;
    match m {
        C::Iskander => S::Iskander,
        C::Kh101 => S::Kh101,
        C::Fp7 => S::Fp7,
        C::Flamingo => S::Flamingo,
        C::Tomahawk => S::Tomahawk,
    }
}

/// The launcher a missile strike's missiles leave from (a bomber's: none, the TEL's kind).
pub fn launcher_kind(
    m: stealth_campaign::missile_strikes::StrikeMissile,
) -> stealth_sim::aaa::GroundKind {
    use stealth_campaign::missile_strikes::StrikeMissile as C;
    use stealth_sim::aaa::GroundKind as K;
    match m {
        C::Iskander | C::Kh101 => K::IskanderTel,
        C::Fp7 => K::Fp7Launcher,
        // (A Tomahawk leaves a ship's cells: no launcher of its own.)
        C::Flamingo | C::Tomahawk => K::FlamingoLauncher,
    }
}
