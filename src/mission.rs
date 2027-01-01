//! Missions: the mission generator (crate stealth-mission) running on the mission data
//! (assets/mission/*.json).

use std::sync::Arc;

use bevy::prelude::*;
use stealth_mission::{GameData, Mission, MissionKind, MissionSettings, Plane, Seed, Sky};

use crate::settings::{MissionSetup, StartPose};

/// Generator input data, loaded on first use.
#[derive(Resource, Clone)]
pub struct MissionData(pub Arc<GameData>);

impl MissionData {
    pub fn load() -> anyhow::Result<Self> {
        let data = stealth_host::theater::game_data()?;
        crate::era::remember(&data);
        crate::sam_models::remember(&data.tables.radars);
        Ok(Self(Arc::new(data)))
    }
}

/// The mission being flown.
#[derive(Resource, Clone)]
pub struct ActiveMission(pub Mission);

pub use stealth_campaign::{RouteKind, RoutePoint};

/// The route flown (mission planner); the mission's 4 waypoints unless the player changed it.
#[derive(Resource, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlannedRoute {
    /// The mission it belongs to (theater, kind, seed of the RNG on entry).
    pub mission: (String, u8, u32),
    pub points: Vec<RoutePoint>,
}

impl PlannedRoute {
    /// The mission's own route: midpoint, primary, secondary, landing base.
    pub fn of(m: &Mission) -> Self {
        if let Some(c) = &m.custom {
            return Self::of_custom(m, c);
        }
        // A free flight's places are only points to fly over.
        let kinds = if m.settings.free_flight {
            [RouteKind::Nav, RouteKind::Nav, RouteKind::Nav, RouteKind::Land]
        } else {
            [RouteKind::Nav, RouteKind::Primary, RouteKind::Secondary, RouteKind::Land]
        };
        Self {
            mission: Self::key(m),
            points: m
                .waypoints
                .iter()
                .zip(kinds)
                .map(|(p, kind)| RoutePoint { x: p.x, y: p.y, kind })
                .collect(),
        }
    }

    /// A custom mission's route: its author's waypoints (the ones nearest the targets mark
    /// them), then the landing base; without waypoints the targets.
    fn of_custom(m: &Mission, c: &stealth_mission::custom::CustomSetup) -> Self {
        let mut points: Vec<RoutePoint> =
            c.route.iter().map(|&(x, y)| RoutePoint { x, y, kind: RouteKind::Nav }).collect();
        let targets = [
            (RouteKind::Primary, m.primary.position, !c.primary.is_empty()),
            (RouteKind::Secondary, m.secondary.position, !c.secondary.is_empty()),
        ];
        for (kind, p, any) in targets.into_iter().filter(|t| t.2) {
            let _ = any;
            let d = |r: &RoutePoint| ((r.x - p.x) as i64).pow(2) + ((r.y - p.y) as i64).pow(2);
            let nearest = points
                .iter()
                .enumerate()
                .filter(|(_, r)| r.kind == RouteKind::Nav)
                .min_by_key(|(_, r)| d(r))
                .map(|(i, _)| i);
            match nearest {
                Some(i) => points[i].kind = kind,
                None => points.push(RoutePoint { x: p.x, y: p.y, kind }),
            }
        }
        let l = m.landing.position;
        points.push(RoutePoint { x: l.x, y: l.y, kind: RouteKind::Land });
        Self { mission: Self::key(m), points }
    }

    pub fn key(m: &Mission) -> (String, u8, u32) {
        (m.theater_code.clone(), m.settings.kind.id(), m.rng.holdrand_entry)
    }

    pub fn fits(&self, m: &Mission) -> bool {
        self.mission == Self::key(m)
    }

    /// Route index of the mission's waypoint k (0 midpoint/first point, 1 primary, 2 secondary,
    /// 3 landing base).
    pub fn anchors(&self) -> Vec<usize> {
        let find = |kind| self.points.iter().position(|p| p.kind == kind);
        vec![
            0,
            find(RouteKind::Primary).unwrap_or(0),
            // (A mission may have no secondary target.)
            find(RouteKind::Secondary).unwrap_or(crate::hud::NO_POINT),
            find(RouteKind::Land).unwrap_or(0),
        ]
    }

    /// Route length in map units.
    pub fn length(&self) -> f64 {
        self.points
            .windows(2)
            .map(|w| {
                (((w[1].x - w[0].x) as f64).powi(2) + ((w[1].y - w[0].y) as f64).powi(2)).sqrt()
            })
            .sum()
    }
}

/// File the menu hands a planned route to the VR process in (`--route`).
pub const ROUTE_FILE: &str = "route.json";

/// Menu choices -> generator settings.
pub fn settings(
    theater: usize,
    roe: u8,
    kind: MissionKind,
    opponents: u8,
    lockheed: bool,
    weather: Option<Sky>,
    cloud_cover: Option<u8>,
) -> MissionSettings {
    MissionSettings {
        theater,
        roe,
        kind,
        opponents,
        plane: if lockheed { Plane::Lockheed } else { Plane::Fictional },
        weather,
        cloud_cover,
        ..default()
    }
}

pub fn generate(
    data: &MissionData,
    settings: &MissionSettings,
    seed: u16,
) -> anyhow::Result<Mission> {
    stealth_mission::generate(&data.0, settings, Seed::Srand(seed))
}

/// The generator's options for an aircraft: a helicopter's short missions, the land bases of
/// the cargo jet, the gunship and a ground vehicle.
pub fn settings_for(s: &mut MissionSettings, aircraft: crate::aircraft::AircraftKind) {
    s.helicopter = aircraft.spec().helicopter;
    s.land_bases = aircraft.airlifter() || aircraft.spectre() || aircraft.spec().vehicle();
}

/// A generated mission as an aircraft flies it: a ground vehicle's as a short drive (a supply
/// run, a pickup, raiders to stop), a troop helicopter's targets as insertions, the
/// cargo jet's as an airdrop and a delivery, the gunship's as an enemy column to destroy, the
/// Seahawk's as a submarine hunt from a carrier.
pub fn for_aircraft(m: &mut Mission, data: &GameData, aircraft: crate::aircraft::AircraftKind) {
    // A free flight is the same for every aircraft; a custom mission is its author's.
    if m.settings.free_flight || m.custom.is_some() {
        return;
    }
    if aircraft.spec().vehicle() {
        // `--humvee-scenario supply|rescue|ambush` picks the mission (else the seed does).
        let choice = std::env::args()
            .skip_while(|a| a != "--humvee-scenario")
            .nth(1)
            .and_then(|s| stealth_mission::humvee::Scenario::parse(&s));
        stealth_mission::humvee::for_vehicle(m, data, choice);
    } else if aircraft.spec().transport() {
        stealth_mission::insertion::for_helicopter(m);
    } else if aircraft.airlifter() {
        stealth_mission::airlift::for_transport(m, data);
    } else if aircraft.spectre() {
        stealth_mission::gunship::for_gunship(m, data);
    } else if aircraft.seahawk() {
        // `--asw-scenario blockade|convoy|carrier` picks the hunt (else the seed does).
        let choice = std::env::args()
            .skip_while(|a| a != "--asw-scenario")
            .nth(1)
            .and_then(|s| stealth_mission::asw::Scenario::parse(&s));
        stealth_mission::asw::for_asw(m, data, choice);
    }
}

/// Strips text control bytes (the classic colour switches 0x80-0x9F, CR); the translations'
/// letters stay.
pub fn clean_text(s: &str) -> String {
    s.chars().filter(|&c| !('\u{80}'..='\u{9f}').contains(&c) && c != '\r').collect()
}

/// Base object `b` of the mission's world is an airfield with an apron (not a carrier, not a
/// forward arming and refuelling point): a flight from it may start on the apron.
pub fn has_apron(m: &Mission, b: usize) -> bool {
    use stealth_mission::world::flags;
    m.world.objects.get(b).is_some_and(|o| o.flags & (flags::CARRIER | flags::FARP) == 0)
}

/// Per-theater runway direction, exported in assets/sim/tables.ron.
pub fn start_pose(m: &Mission, start_dir: &[i16]) -> StartPose {
    let t = start_dir.get(m.settings.theater).copied().unwrap_or(1) as f64;
    let (bx, by) = (m.takeoff.position.x as f64, m.takeoff.position.y as f64);
    // ViewX = x<<5 + 2, ViewY = (0x8000 - y) << 5; land base: ViewY -= t*0x708; a carrier: on
    // a catapult (`stealth_sim::catapult`). Heading 0 (t = +1) or 0x8000.
    let mut east = bx * 32.0 + 2.0;
    let mut north = (32768.0 - by) * 32.0;
    let mut heading = if t > 0.0 { 0.0 } else { 0x8000 as f64 };
    let mut catapult = 0;
    if m.takeoff.carrier {
        // The first catapult (the simulation's start state picks a free one).
        use stealth_sim::catapult::{Phase, pose, report};
        let p = pose((m.takeoff.position.x, m.takeoff.position.y), t as i32, 0);
        (east, north, heading) = (p.east, p.north, p.heading as f64);
        catapult = report(0, Phase::Tension);
    } else if m
        .world
        .objects
        .get(m.takeoff.object_index.max(0) as usize)
        .is_some_and(|o| o.flags & stealth_mission::world::flags::FARP != 0)
    {
        // A forward arming and refuelling point: on its middle pad (the object).
        east = bx * 32.0;
    } else {
        north -= t * 0x708 as f64;
    }
    // A custom mission's start in the air: where its author put the aircraft.
    if let Some((alt, kts, heading, x, y)) = m.custom.as_ref().and_then(|c| c.airborne) {
        return StartPose {
            east_wu: (x as f64) * 32.0 + 16.0,
            north_wu: (32768.0 - y as f64) * 32.0,
            heading: (heading as f32).to_radians(),
            carrier: false,
            catapult: 0,
            airborne: Some((alt as f32, kts as f32)),
        };
    }
    StartPose {
        east_wu: east,
        north_wu: north,
        heading: (heading / 65536.0 * std::f64::consts::TAU) as f32,
        carrier: m.takeoff.carrier,
        catapult,
        airborne: None,
    }
}

/// How the classic time of day starts (`TimeOfDay::seed`): at dawn (the day's palette comes up
/// out of the night's) or in the dusk it fades, `templates` steps along; at any other hour it is
/// day or night from the start.
fn fade_seed(hour: u8, templates: i16) -> u8 {
    match hour {
        6 | 18 | 19 => (templates & 15) as u8,
        _ => crate::palette::TOD_SETTLED,
    }
}

/// Fills the flight setup from a generated mission.
pub fn setup_from_mission(m: &Mission, start_dir: &[i16]) -> MissionSetup {
    MissionSetup {
        theater: m.theater_code.to_ascii_lowercase(),
        night: m.night,
        // Palette fade seed k = (template0 + template1) & 15; `--tod-seed` overrides it (screenshots).
        tod_seed: std::env::args()
            .skip_while(|a| a != "--tod-seed")
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| {
                fade_seed(m.time.base_hour, m.primary.template + m.secondary.template)
            }),
        start_base: Some(m.takeoff.name.clone()),
        start: Some(start_pose(m, start_dir)),
        freecam: false,
        weather: Some(m.weather.sky),
        regime: m.settings.regime,
        cloud_cover: m.settings.cloud_cover,
        wind: m.settings.wind,
    }
}

/// `--mission <seed> [--theater-index N]`: generate a mission at startup and fly it directly.
pub fn from_args(app: &mut App) {
    let args: Vec<String> = std::env::args().collect();
    let get = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let Some(seed) = get("--mission").and_then(|s| s.parse::<u16>().ok()) else { return };
    let theater = get("--theater-index")
        .and_then(|s| s.parse().ok())
        .or_else(|| get("--theater").and_then(|c| theater_index(&c)))
        .unwrap_or(3);
    // The menu's other choices (also used when the menu relaunches the game in VR).
    let roe = get("--roe").and_then(|s| s.parse().ok()).unwrap_or(1);
    let kind = get("--kind")
        .and_then(|s| s.parse::<u8>().ok())
        .and_then(MissionKind::from_id)
        .unwrap_or(MissionKind::Strike);
    let opponents = get("--opponents").and_then(|s| s.parse().ok()).unwrap_or(1);
    // The real F-117A's limits (not the Retro F-117's).
    let aircraft = get("--aircraft").and_then(|s| crate::aircraft::AircraftKind::parse(&s));
    let lockheed = aircraft.unwrap_or_default().lockheed();
    let weather = crate::settings::weather_arg(&args);
    let cloud_cover = crate::settings::cover_arg(&args);
    let data = MissionData::load().expect("mission data");
    let mut settings = settings(theater, roe, kind, opponents, lockheed, weather, cloud_cover);
    settings.regime = crate::settings::regime_arg(&args);
    settings.wind = crate::settings::wind_arg(&args);
    // `--free-flight`: no enemy, a route over random places (single missions).
    if args.iter().any(|a| a == "--free-flight") {
        settings.free_flight = true;
        settings.opponents = 0;
    }
    // `--air-defences|--enemy-aircraft none|low|normal|high`, `--sead`: the enemy's air
    // defences and fighters, a SEAD package ahead of the player.
    let amount = |f: &str| get(f).and_then(|s| stealth_mission::Amount::parse(&s));
    if !settings.free_flight {
        settings.air_defences = amount("--air-defences").unwrap_or_default();
        settings.enemy_aircraft = amount("--enemy-aircraft").unwrap_or_default();
        settings.sead = args.iter().any(|a| a == "--sead");
    }
    // `--length short|medium|long`: how long the mission's route is.
    settings.length =
        get("--length").and_then(|s| stealth_mission::Length::parse(&s)).unwrap_or_default();
    // `--era <native|vietnam|cold_war|modern>`, `--any-aircraft`: the era flown in.
    settings.era = get("--era").and_then(|e| stealth_mission::Era::parse(&e)).unwrap_or_default();
    settings.any_aircraft = args.iter().any(|a| a == "--any-aircraft");
    // `--start-hour <0-23>`: takeoff time.
    settings.start_hour = get("--start-hour").and_then(|s| s.parse::<u8>().ok()).map(|h| h.min(23));
    // `--moon <0-7>`: the moon's phase in eighths (0 new, 4 full).
    settings.moon = get("--moon").and_then(|s| s.parse::<u8>().ok()).map(|m| m % 8);
    if let Some(k) = aircraft {
        settings_for(&mut settings, k);
    }
    let mut m = generate(&data, &settings, seed).expect("mission");
    if let Some(k) = aircraft {
        for_aircraft(&mut m, &data.0, k);
    }
    // `--start-base <name>`: take off from another airfield (also an enemy one; for tests).
    if let Some(name) = get("--start-base") {
        let w = &m.world;
        match (0..w.objects.len()).find(|&i| {
            w.objects[i].flags & stealth_mission::world::flags::AIRFIELD != 0
                && w.name(w.objects[i].name as i32).eq_ignore_ascii_case(&name)
        }) {
            Some(i) => {
                let o = w.objects[i];
                // The simulation starts at the primary target's base.
                m.primary.base_index = i as i16;
                m.takeoff = stealth_mission::Base {
                    object_index: i as i16,
                    name: w.name(o.name as i32).into(),
                    position: stealth_mission::MapPoint { x: o.x, y: o.y },
                    carrier: o.flags & stealth_mission::world::flags::CARRIER != 0,
                    neutral: false,
                    distance: 0,
                };
            }
            None => warn!("--start-base {name}: no such airfield"),
        }
    }
    let tables = crate::flight::SimTables::load();
    if args.iter().any(|a| a == "--print-mission") {
        println!(
            "{} -> {}: {} / {} night={} {}",
            m.takeoff.name,
            m.landing.name,
            m.orders.primary,
            m.orders.secondary,
            m.night,
            m.weather.describe()
        );
    }
    // `--career <pilot>`: a tour sortie (the pilot's tour damage applies).
    if let Some(key) = get("--career") {
        app.insert_resource(crate::career::CareerFlight(key));
    }
    // `--route <file>`: the route planned in the menu (when it is for this mission).
    if let Some(route) = get("--route")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<PlannedRoute>(&t).ok())
        .filter(|r| r.fits(&m))
    {
        app.insert_resource(route);
    }
    // `--loadout <file>`: the stores chosen in the menu.
    if let Some(lo) = get("--loadout")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<crate::loadout::PlannedLoadout>(&t).ok())
    {
        app.insert_resource(lo);
    }
    let mut setup = setup_from_mission(&m, &tables.start_dir);
    setup.freecam = args.iter().any(|a| a == "--freecam");
    app.insert_resource(setup)
        .insert_resource(ActiveMission(m))
        .insert_resource(data)
        .insert_state(crate::settings::AppState::Flight);
}

/// OnEnter(Flight), after `ensure_mission`: a troop helicopter flies the mission's targets as
/// insertions, the cargo jet as an airdrop and a delivery (`for_aircraft`; a campaign's sorties
/// are set up by the campaign).
pub fn helicopter_mission(
    settings: Res<crate::settings::Settings>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mission: Option<ResMut<ActiveMission>>,
    data: Option<Res<MissionData>>,
) {
    if let Some(mut m) = mission
        && let Some(data) = data
        && campaign.is_none()
    {
        for_aircraft(&mut m.0, &data.0, settings.aircraft);
    }
}

/// Theater index of a theater code ("central_europe" -> 3).
pub fn theater_index(code: &str) -> Option<usize> {
    stealth_formats::ALL_THEATERS.iter().position(|t| t.eq_ignore_ascii_case(code))
}

/// OnEnter(Flight): every flight flies a mission. Without one (`--fly`, `--theater`, `--script`)
/// a strike mission is generated for the chosen theater with a random seed; the flight setup
/// (theater, night, time of day, start pose) then follows the mission.
pub fn ensure_mission(
    mut commands: Commands,
    settings: Res<crate::settings::Settings>,
    existing: Option<Res<ActiveMission>>,
    data: Option<Res<MissionData>>,
    tables: Res<crate::flight::SimTables>,
    mut setup: ResMut<MissionSetup>,
) {
    if existing.is_some() {
        return;
    }
    let data = match data {
        Some(d) => d.clone(),
        None => match MissionData::load() {
            Ok(d) => {
                commands.insert_resource(d.clone());
                d
            }
            Err(e) => {
                warn!("no mission generator data, flying without a mission: {e}");
                return;
            }
        },
    };
    let theater = theater_index(&setup.theater).unwrap_or(3);
    for _ in 0..16 {
        let seed: u16 = rand::random();
        let mut s = self::settings(
            theater,
            1,
            MissionKind::Strike,
            1,
            false,
            setup.weather,
            setup.cloud_cover,
        );
        s.regime = setup.regime;
        s.wind = setup.wind;
        settings_for(&mut s, settings.aircraft);
        match generate(&data, &s, seed) {
            Ok(m) => {
                info!("generated mission {seed} for {}: {}", m.theater_code, m.orders.primary);
                let freecam = setup.freecam;
                *setup = setup_from_mission(&m, &tables.start_dir);
                setup.freecam = freecam;
                commands.insert_resource(ActiveMission(m));
                return;
            }
            Err(e) => warn!("mission generation failed for seed {seed}: {e:#}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{TimeOfDay, load_theater_palettes};

    /// With the classic time of day a mission in the middle of the day starts under the day's sky,
    /// one at night under the night's; only dawn and dusk fade.
    #[test]
    fn the_sky_starts_at_the_hour_chosen() {
        let p = load_theater_palettes("vietnam");
        let sky = |hour: u8| {
            let night_mission = !(6..18).contains(&hour);
            let mut tod = TimeOfDay::default();
            (tod.night_mission, tod.seed) = (night_mission, fade_seed(hour, 5));
            tod.initial(&p).colors
        };
        for hour in 7..18 {
            assert_eq!(sky(hour), p.day.colors, "{hour}:00");
        }
        for hour in (20..24).chain(0..6) {
            assert_eq!(sky(hour), p.night.colors, "{hour}:00");
        }
        for hour in [6, 18, 19] {
            assert!(sky(hour) != p.day.colors && sky(hour) != p.night.colors, "{hour}:00");
        }
    }
}
