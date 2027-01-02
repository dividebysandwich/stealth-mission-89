//! Custom missions (the mission editor's): the file round trip, what keeps one from being
//! flown, starts snapping to bases, and the mission it is flown as.

use std::path::Path;
use std::sync::OnceLock;

use stealth_mission::custom::*;
use stealth_mission::world::flags as F;
use stealth_mission::*;

fn data() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| {
        GameData::load_json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mission"))
            .expect("assets/mission")
    })
}

const CE: usize = 3;

#[test]
fn pickup_animation_survives_mission_and_recording_round_trips() {
    for (json, pose) in [
        (include_str!("../../../assets/mission/lynx-89.json"), WaitingSoldier::Lookout),
        (include_str!("../../../assets/mission/lynx-89-2.json"), WaitingSoldier::Kneeling),
        (include_str!("../../../assets/mission/lynx-89-3.json"), WaitingSoldier::Waving),
    ] {
        let cm = CustomMission::from_json(json).unwrap();
        let mission = to_mission(data(), &cm, "Pilot").unwrap();
        let recording = serde_json::to_string(&mission).unwrap();
        let restored: Mission = serde_json::from_str(&recording).unwrap();
        let setup = restored.custom.unwrap();
        assert_eq!(setup.soldiers().map(|u| u.pose).collect::<Vec<_>>(), [pose]);
        assert!(setup.only_pickups());
    }
}

fn world() -> &'static MissionWorld {
    &data().theaters[CE].world
}

/// Airfields (not carriers) of a side in Central Europe's stock world.
fn fields(blue: bool) -> Vec<usize> {
    let w = world();
    bases(w)
        .into_iter()
        .filter(|&i| {
            let f = w.objects[i].flags;
            f & F::AIRFIELD != 0
                && f & (F::CARRIER | F::NEUTRAL) == 0
                && (f & F::FRIENDLY != 0) == blue
        })
        .collect()
}

/// A mission: the player in the air over a blue field, a red fighter patrol looping between
/// two points, a red tank column, the primary target a red airfield, the secondary the tanks.
fn sample() -> CustomMission {
    let mut cm = CustomMission::new(data(), CE, Default::default());
    cm.name = "Test strike".into();
    cm.briefing = "Hit the airfield.".into();
    let (blue, red) = (fields(true)[0], fields(false)[0]);
    let (bo, ro) = (world().objects[blue], world().objects[red]);
    cm.units.push(Unit {
        id: 1,
        side: Side::Blue,
        x: bo.x,
        y: bo.y - 200,
        heading: 90,
        kind: UnitKind::Player { aircraft: "f117".into(), wingmen: 1 },
        start: Start::Airborne { alt_ft: 12000, kts: 400 },
        delay_min: 0,
        route: vec![Waypoint::at(ro.x - 300, ro.y), Waypoint::at(ro.x, ro.y)],
        looped: false,
        pose: Default::default(),
    });
    cm.units.push(Unit {
        id: 2,
        side: Side::Red,
        x: ro.x,
        y: ro.y,
        heading: 0,
        kind: UnitKind::Aircraft { ty: "mig29".into(), count: 2 },
        start: Start::Ground { base: red as i16 },
        delay_min: 1,
        route: vec![
            Waypoint {
                action: Action::Cap { minutes: 5, radius_km: 30 },
                ..Waypoint::at(ro.x, ro.y - 400)
            },
            Waypoint::at(ro.x + 400, ro.y),
        ],
        looped: true,
        pose: Default::default(),
    });
    cm.units.push(Unit {
        id: 3,
        side: Side::Red,
        x: ro.x + 100,
        y: ro.y + 100,
        heading: 0,
        kind: UnitKind::Ground { kind: "T90".into(), count: 3 },
        start: Start::default(),
        delay_min: 0,
        route: vec![Waypoint::at(ro.x + 300, ro.y + 100)],
        looped: false,
        pose: Default::default(),
    });
    cm.primary = vec![TargetRef::Object(red as i16)];
    cm.secondary = vec![TargetRef::Unit(3)];
    cm
}

#[test]
fn a_custom_mission_survives_the_json_round_trip() {
    let cm = sample();
    let back = CustomMission::from_json(&cm.to_json()).expect("parses");
    assert_eq!(back, cm);
    // A newer format is refused, an unknown theater too.
    let mut newer = cm.clone();
    newer.format = FORMAT + 1;
    assert!(CustomMission::from_json(&newer.to_json()).is_err());
    let mut lost = cm;
    lost.theater = "XX".into();
    assert!(CustomMission::from_json(&lost.to_json()).is_err());
}

#[test]
fn validation_names_what_keeps_a_mission_from_flying() {
    let cm = sample();
    assert_eq!(cm.validate(world()), vec![]);
    let mut none = cm.clone();
    none.units.retain(|u| !u.kind.is_player());
    none.primary.clear();
    let issues = none.validate(world());
    assert!(issues.contains(&Issue::NoPlayer) && issues.contains(&Issue::NoPrimary), "{issues:?}");
    // A unit removed takes its target with it; a target of a gone object is named.
    let mut gone = cm.clone();
    gone.remove_unit(3);
    assert!(gone.secondary.is_empty());
    gone.primary = vec![TargetRef::Object(30_000)];
    assert!(gone.validate(world()).contains(&Issue::MissingTarget(TargetRef::Object(30_000))));
    // A red fighter on a blue airfield.
    let mut wrong = cm;
    let blue = fields(true)[0] as i16;
    wrong.unit_mut(2).unwrap().start = Start::Ground { base: blue };
    assert!(wrong.validate(world()).contains(&Issue::EnemyBase(2)));
}

#[test]
fn a_ground_start_snaps_to_the_nearest_airfield_of_its_side() {
    let cm = sample();
    let w = world();
    let red = fields(false);
    let o = w.objects[red[0]];
    let (i, other) =
        snap_to_base(&cm, w, o.x + 30, o.y - 20, Side::Red, SnapTo::Field { farp: false }).unwrap();
    assert_eq!((i, other), (red[0] as i16, false));
    // Blue near a red field: the nearest blue one instead.
    let (j, other) =
        snap_to_base(&cm, w, o.x, o.y, Side::Blue, SnapTo::Field { farp: false }).unwrap();
    assert!(!other && w.objects[j as usize].flags & F::FRIENDLY != 0);
    // A red field made blue takes blue aircraft.
    let mut flipped = cm.clone();
    flipped.set_owner(w, red[0], Owner::Blue);
    let (k, _) =
        snap_to_base(&flipped, w, o.x, o.y, Side::Blue, SnapTo::Field { farp: false }).unwrap();
    assert_eq!(k, red[0] as i16);
    // Setting it back to the theater's own side drops the choice.
    flipped.set_owner(w, red[0], Owner::Red);
    assert!(flipped.bases.is_empty());
}

#[test]
fn the_mission_is_flown_from_a_clean_slate_with_the_units_and_targets() {
    let cm = sample();
    let m = custom::to_mission(data(), &cm, "Pilot").expect("a mission");
    let w = &m.world;
    // No SAM site is on, no fighters based anywhere, no enemy of the generator's.
    let sites = site_slots(w);
    assert!(sites.iter().all(|&i| w.objects[i].unit_type == 0));
    assert!(w.objects.iter().all(|o| o.occupant_type == 0 && o.patrol_count == 0));
    assert!(m.quiet && m.special_aircraft.is_none() && m.drones.is_none());
    // The targets are the custom evaluator's.
    assert_eq!(m.primary.mission_type, CUSTOM_TARGET);
    assert_eq!(m.secondary.mission_type, CUSTOM_TARGET);
    let red = fields(false)[0];
    assert_eq!(m.primary.object_index, red as i16);
    // Time and date.
    assert_eq!((m.time.base_hour, m.time.tod_ticks), (8, 0));
    assert!(!m.time.has_deadline);
    assert!(m.briefing.title.contains("Test strike"));
    assert!(m.briefing.lines.iter().any(|l| l.contains("Hit the airfield.")));
    // The player starts in the air; the units and targets go to the simulation.
    let s = m.custom.as_ref().expect("custom setup");
    assert_eq!(s.airborne.map(|a| a.0), Some(12000));
    assert_eq!(s.units.len(), 2);
    let fighter = s.units.iter().find(|u| u.id == 2).unwrap();
    assert!(matches!(fighter.kind, SetupKind::Aircraft { count: 2, .. }));
    assert_eq!(fighter.delay_s, 60);
    assert!(fighter.looped && !fighter.blue);
    assert_eq!(s.secondary, vec![TargetRef::Unit(3)]);
    // It survives a JSON round trip (a save of the flight).
    let back: Mission = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
    assert_eq!(back.custom, m.custom);
}

#[test]
fn bases_sides_and_sam_sites_go_into_the_world() {
    let mut cm = sample();
    let w = world();
    let red = fields(false)[0];
    cm.set_owner(w, red, Owner::Blue);
    // (Its red fighters start in the air now.)
    cm.unit_mut(2).unwrap().start = Start::default();
    let site = site_slots(w)[0];
    cm.sam_sites.push(SamSite { object: site as i16, radar: "sa6".into() });
    // (The primary target must be something of the enemy's: the site.)
    cm.primary = vec![TargetRef::Object(site as i16)];
    let m = custom::to_mission(data(), &cm, "Pilot").expect("a mission");
    let o = m.world.objects[red];
    assert!(o.flags & F::FRIENDLY != 0, "the red field is blue now");
    let s = m.world.objects[site];
    let sa6 = data().tables.radars.iter().position(|r| r == "sa6").unwrap();
    assert_eq!(s.unit_type as usize, sa6);
    assert_eq!(s.flags & (F::FRIENDLY | F::NEUTRAL), 0, "a switched on site is the enemy's");
    // With the theater's defences, its sites stand.
    let mut def = sample();
    def.theater_defences = true;
    let m = custom::to_mission(data(), &def, "Pilot").expect("a mission");
    assert!(site_slots(&m.world).iter().any(|&i| m.world.objects[i].unit_type != 0));
    assert_eq!(m.settings.air_defences, Amount::Normal);
}

/// A target to defend is briefed as one, is saved, and goes with its unit.
#[test]
fn a_target_to_defend_is_briefed_and_kept() {
    let mut cm = sample();
    let own = TargetRef::Object(fields(true)[0] as i16);
    cm.primary.push(own);
    cm.set_defended(own, Some(15));
    cm.set_defended(TargetRef::Unit(3), Some(5));
    let cm2 = CustomMission::from_json(&cm.to_json()).expect("read back");
    assert_eq!(cm2, cm);
    let m = to_mission(data(), &cm, "Pilot").expect("a mission");
    let b = &m.briefing;
    assert!(b.primary_objective.starts_with("Destroy: "), "{}", b.primary_objective);
    assert!(b.primary_objective.contains(". Defend: "), "{}", b.primary_objective);
    assert!(b.primary_objective.ends_with("(15 min)"), "{}", b.primary_objective);
    assert!(b.secondary_objective.contains("Defend: "), "{}", b.secondary_objective);
    assert!(m.orders.primary.starts_with("DESTROY ") && m.orders.primary.contains(" / DEFEND "));
    assert_eq!(m.custom.as_ref().unwrap().defend, cm.defend);
    cm.remove_unit(3);
    assert_eq!(cm.defended(TargetRef::Unit(3)), None);
    assert_eq!(cm.defended(own), Some(15));
}
