use stealth_mission::TheaterData;

/// The tests read the campaign's texts in English.
trait English {
    fn en(&self) -> String;
    fn contains(&self, s: &str) -> bool {
        self.en().contains(s)
    }
    fn starts_with(&self, s: &str) -> bool {
        self.en().starts_with(s)
    }
    fn ends_with(&self, s: &str) -> bool {
        self.en().ends_with(s)
    }
}

impl English for stealth_i18n::Text {
    fn en(&self) -> String {
        self.tr_in(stealth_i18n::Language::En)
    }
}

use super::*;

fn theater(code: &str) -> TheaterData {
    let path = format!("{}/../../assets/mission/theaters/{code}.json", env!("CARGO_MANIFEST_DIR"));
    TheaterData::from_json(&std::fs::read(path).expect("theater file")).expect("theater")
}

/// The theater's relief file's bytes.
fn relief(code: &str) -> Option<std::sync::Arc<Vec<u8>>> {
    let path = format!("{}/../../assets/theaters/{code}.relief", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).ok().map(std::sync::Arc::new)
}

fn campaign(code: &str, index: usize) -> CampaignState {
    let t = theater(code);
    let setup = CampaignSetup {
        theater: index,
        theater_code: code.into(),
        roe: 1,
        opponents: 1,
        seed: 1234,
        sky_ratio: 24.0,
        start_hour: 8.0,
        dynamic_weather: true,
        crew_scaling: true,
        era: Default::default(),
        any_aircraft: false,
    };
    CampaignState::new(setup, &t.world)
}

const P0: PlayerId = PlayerId(0);

/// Fly an offer in the fictional loadout.
fn take_offer(offer: u32, base: Option<ObjectId>, aircraft: Aircraft) -> Command {
    Command::TakeMission { offer, base, aircraft, realistic: false }
}

/// Player `p` flies over object `at` long enough to count as there.
fn be_there(c: &mut CampaignState, p: PlayerId, at: ObjectId) {
    let s = c.site(at).unwrap();
    let me = WorldView {
        players: vec![PlayerPos {
            id: p,
            x: s.x,
            y: s.y,
            airborne: true,
            landed: false,
            hover_over: None,
        }],
        ..Default::default()
    };
    c.tick(tuning::PRESENCE_SECONDS + 1.0, &me, &[]);
}

fn place_named(c: &CampaignState, name: &str) -> PlaceId {
    c.places.iter().position(|p| p.name == name).expect(name) as PlaceId
}

#[test]
fn places_and_sides_from_the_theater() {
    for (code, index) in
        [("central_europe", 3), ("ukraine", 9), ("persian_gulf", 1), ("vietnam", 4)]
    {
        let c = campaign(code, index);
        assert!(c.held(Side::Blue) > 0, "{code}: no friendly places");
        assert!(c.held(Side::Red) > 0, "{code}: no enemy places");
        assert!(!c.bases(Side::Blue).is_empty(), "{code}: no friendly bases");
        assert!(!c.front(Side::Blue).is_empty(), "{code}: no front");
        // Every SAM site that belongs to a place is one of its defences.
        for s in c.sites.iter().filter(|s| s.kind == SiteKind::Sam) {
            if let Some(p) = s.place {
                assert!(c.places[p as usize].defences.contains(&s.object));
            }
        }
    }
    // Central Europe: Tabor is a city with an airfield and a SAM site.
    let c = campaign("central_europe", 3);
    let tabor = &c.places[place_named(&c, "Tabor") as usize];
    assert_eq!(tabor.owner, Side::Red);
    assert!(tabor.airfield.is_some());
    assert_eq!(tabor.defences.len(), 1);
    assert_eq!(c.places[place_named(&c, "Ramstein") as usize].owner, Side::Blue);
    assert_eq!(c.places[place_named(&c, "Vienna") as usize].owner, Side::Neutral);
}

#[test]
fn the_board_offers_missions_on_the_front() {
    let mut c = campaign("central_europe", 3);
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::BoardChanged));
    let kinds: Vec<MissionKind> = c.board.iter().map(|o| o.kind).collect();
    for k in [MissionKind::Recon, MissionKind::Insertion, MissionKind::Cap] {
        assert!(kinds.contains(&k), "no {k:?} in {kinds:?}");
    }
    assert!(kinds.contains(&MissionKind::Sead) || kinds.contains(&MissionKind::Strike));
    assert!(c.board.len() <= tuning::BOARD_SIZE);
    // Offers keep their ids from one rebuild to the next.
    let ids: Vec<u32> = c.board.iter().map(|o| o.id).collect();
    let ev = c.tick(tuning::BOARD_REFRESH + 1.0, &WorldView::default(), &[]);
    assert!(!ev.contains(&CampaignEvent::BoardChanged));
    assert_eq!(ids, c.board.iter().map(|o| o.id).collect::<Vec<_>>());
}

/// Orders an insertion against the first front place and lifts the helicopters off.
fn launch(c: &mut CampaignState) -> (PlaceId, u32, ObjectId, Vec<u32>) {
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::OrderInsertion { place }).expect("order");
    assert!(c.apply(P0, Command::OrderInsertion { place }).is_err(), "ordered twice");
    let ev = c.tick(tuning::INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    let (id, target, tags) = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { id, target, tags, .. } => {
                Some((*id, *target, tags.clone()))
            }
            _ => None,
        })
        .expect("launched");
    assert_eq!(tags.len(), tuning::INSERTION_HELOS);
    (place, id, target, tags)
}

#[test]
fn a_landed_helicopter_captures_the_place() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (place, _, target, tags) = launch(&mut c);
    let defences = c.places[place as usize].defences.clone();
    let t = c.site(target).unwrap().clone();
    // Three shot down, the last one lands.
    let mut reports: Vec<Report> = tags[..3]
        .iter()
        .map(|&tag| Report::FlightDestroyed { tag, side: Side::Blue, x: 0, y: 0, by: None })
        .collect();
    reports.push(Report::FlightLanded { tag: tags[3], x: t.x + 10, y: t.y - 10 });
    let ev = c.tick(1.0, &WorldView::default(), &reports);
    let captured = ev.iter().find_map(|e| match e {
        CampaignEvent::PlaceCaptured { place: p, side, removed, .. } => {
            Some((*p, *side, removed.clone()))
        }
        _ => None,
    });
    assert_eq!(captured, Some((place, Side::Blue, defences.clone())));
    assert_eq!(c.places[place as usize].owner, Side::Blue);
    assert_eq!(c.owner(target), Some(Side::Blue));
    for d in defences {
        assert!(c.site(d).unwrap().removed);
    }
    // The airfield is a friendly base now, and the board moved on.
    if c.places[place as usize].airfield.is_some() {
        assert!(c.bases(Side::Blue).contains(&target));
    }
    assert!(!c.front(Side::Blue).contains(&place));
}

#[test]
fn an_insertion_fails_when_every_helicopter_is_lost() {
    let mut c = campaign("central_europe", 3);
    let (place, id, _, tags) = launch(&mut c);
    let reports: Vec<Report> = tags
        .iter()
        .map(|&tag| Report::FlightDestroyed { tag, side: Side::Blue, x: 0, y: 0, by: None })
        .collect();
    let ev = c.tick(1.0, &WorldView::default(), &reports);
    assert!(ev.contains(&CampaignEvent::InsertionFailed { id, place }));
    assert_eq!(c.places[place as usize].owner, Side::Red);
    // A landing somewhere else takes nothing either.
    assert_eq!(c.insertion(id).unwrap().state, InsertionState::Failed);
}

#[test]
fn a_recon_sortie_gives_intelligence() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Recon).unwrap().clone();
    let Objective::Recon { place, object } = offer.objective else { unreachable!() };
    c.apply(P0, take_offer(offer.id, None, Aircraft::F117)).expect("take");
    assert!(c.apply(P0, take_offer(offer.id, None, Aircraft::F117)).is_err());
    let ev = c.tick(1.0, &WorldView::default(), &[Report::PhotoTaken { player: P0, object }]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::IntelGained { place: p, .. } if *p == place))
    );
    assert!(c.has_intel(object));
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap();
    let CampaignEvent::SortieFinished { record, .. } = &ev[0] else { panic!() };
    assert_eq!(record.result, SortieResult::Success);
    // The intelligence goes stale.
    let ev = c.tick(tuning::INTEL_SECONDS, &WorldView::default(), &[]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::IntelExpired { .. })));
    assert!(!c.has_intel(object));
}

#[test]
fn strikes_stop_and_repairs_restore_an_airfield() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Strike).unwrap().clone();
    let Objective::Strike { airfield, .. } = offer.objective else { unreachable!() };
    c.apply(P0, take_offer(offer.id, None, Aircraft::F117)).unwrap();
    let ev = c.tick(
        1.0,
        &WorldView::default(),
        &[Report::ObjectDestroyed { object: airfield, by: Some(P0) }],
    );
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    assert!(!c.bases(Side::Red).contains(&airfield));
    let ev = c.tick(tuning::REPAIR_AIRFIELD, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::Repaired { object: airfield }));
    assert!(c.bases(Side::Red).contains(&airfield));
}

#[test]
fn an_escort_is_settled_by_its_insertion() {
    let mut c = campaign("central_europe", 3);
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::OrderInsertion { place }).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let escort = c.board.iter().find(|o| o.kind == MissionKind::Escort).unwrap().clone();
    c.apply(P0, take_offer(escort.id, None, Aircraft::F117)).unwrap();
    let Objective::Escort { insertion } = escort.objective else { unreachable!() };
    let from = c.insertion(insertion).unwrap().from;
    be_there(&mut c, P0, from);
    // The escort lands before the helicopters get there: pending.
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
    let CampaignEvent::SortieFinished { record, .. } = &ev[0] else { panic!() };
    assert_eq!(record.result, SortieResult::Pending);
    let ev = c.tick(tuning::INSERTION_LEAD, &WorldView::default(), &[]);
    let tags = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, target, .. } => Some((tags.clone(), *target)),
            _ => None,
        })
        .unwrap();
    let t = c.site(tags.1).unwrap().clone();
    c.tick(1.0, &WorldView::default(), &[Report::FlightLanded { tag: tags.0[0], x: t.x, y: t.y }]);
    assert_eq!(c.history.last().unwrap().result, SortieResult::Success);
}

#[test]
fn enemy_patrols_and_scrambles() {
    let mut c = campaign("central_europe", 3);
    let ev = c.tick(tuning::PATROL_EVERY + 1.0, &WorldView::default(), &[]);
    let patrol = ev.iter().find_map(|e| match e {
        CampaignEvent::LaunchFighters { tag, side: Side::Red, from, .. } => Some((*tag, *from)),
        _ => None,
    });
    let (tag, from) = patrol.expect("a patrol");
    assert_eq!(c.owner(from), Some(Side::Red));
    // The patrol stays tracked while the simulation has it.
    let view = WorldView {
        flights: vec![FlightView { x: 0, y: 0, side: Side::Red, tag }],
        ..Default::default()
    };
    c.tick(60.0, &view, &[]);
    assert!(c.patrols.iter().any(|p| p.0 == tag));
    c.tick(60.0, &WorldView::default(), &[]);
    assert!(c.patrols.is_empty());
}

#[test]
fn the_campaign_saves_and_loads() {
    let mut c = campaign("ukraine", 9);
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, id, _, _) = launch(&mut c);
    let json = serde_json::to_string(&c).unwrap();
    let mut d: CampaignState = serde_json::from_str(&json).unwrap();
    assert_eq!(c, d);
    d.after_load();
    assert!(matches!(d.insertion(id).unwrap().state, InsertionState::Pending { .. }));
}

#[test]
fn the_same_inputs_give_the_same_campaign() {
    let run = || {
        let mut c = campaign("central_europe", 3);
        for k in 0..200 {
            c.tick(30.0, &WorldView::default(), &[]);
            if k == 10 {
                let place = c.front(Side::Blue)[0];
                let _ = c.apply(P0, Command::OrderInsertion { place });
            }
        }
        serde_json::to_string(&c).unwrap()
    };
    assert_eq!(run(), run());
}

#[test]
fn sites_are_spotted_by_rwr_and_recon() {
    let mut c = campaign("central_europe", 3);
    let wittstock = place_named(&c, "Wittstock");
    let sam = c.places[wittstock as usize].defences[0];
    assert!(!c.site(sam).unwrap().spotted);
    c.tick(1.0, &WorldView::default(), &[Report::SiteSpotted { object: sam }]);
    assert!(c.site(sam).unwrap().spotted);
    // Recon photos map a place's defences.
    let tabor = place_named(&c, "Tabor");
    let other = c.places[tabor as usize].defences[0];
    let mut ev = Vec::new();
    c.gain_intel(tabor, &mut ev);
    assert!(c.site(other).unwrap().spotted);
}

#[test]
fn a_full_campaign_hands_an_idle_slot_to_a_new_name() {
    // Slot 0 is the local player's.
    let mut c = campaign("central_europe", 3);
    let b = PlayerId(1);
    assert_eq!(c.join("Alpha", 3, |_| false), Some(b));
    assert_eq!(c.join("Bravo", 3, |_| false), Some(PlayerId(2)));
    assert_eq!(c.join("alpha", 3, |_| false), Some(b), "the same name, the same slot");
    // Everybody connected: no room.
    assert_eq!(c.join("Charlie", 3, |_| true), None);
    // Alpha left: Charlie gets his slot.
    assert_eq!(c.join("Charlie", 3, |id| id != b), Some(b));
    assert_eq!(c.player_name(b), Some("Charlie"));
}

#[test]
fn players_share_a_plan_locked_while_it_is_flown() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let b = PlayerId(1);
    c.join("Bravo", 3, |_| false);
    let offer = c.board.iter().find(|o| !o.kind.ai_flown()).unwrap().clone();
    let bases = c.bases(Side::Blue);
    let other = *bases.iter().find(|&&x| x != offer.base).expect("two bases");
    let select = |base| Command::Select { offer: Some(offer.id), base };
    c.apply(P0, select(offer.base)).expect("select");
    // The second player joins on the plan's base, whatever he chose.
    let ev = c.apply(b, select(other)).expect("join");
    let CampaignEvent::PlansChanged(plans) = &ev[0] else { panic!() };
    assert_eq!(plans[0].crew, vec![P0, b]);
    assert_eq!(plans[0].base, offer.base);
    let route = vec![
        RoutePoint { x: 100, y: 100, kind: RouteKind::Nav },
        RoutePoint { x: offer.x, y: offer.y, kind: RouteKind::Primary },
    ];
    let plan = |route: Vec<RoutePoint>| Command::Plan { offer: offer.id, base: offer.base, route };
    c.apply(b, plan(route.clone())).expect("edit");
    assert_eq!(c.plan(offer.id).unwrap().route, route);
    // Flown: locked; the pilot leaves the crew.
    c.apply(P0, take_offer(offer.id, None, Aircraft::F117)).expect("take");
    assert_eq!(c.plan(offer.id).unwrap().flying, vec![P0]);
    assert_eq!(c.plan(offer.id).unwrap().crew, vec![b]);
    assert!(c.apply(b, plan(Vec::new())).is_err());
    // Nobody flying any more: editable again, the route kept.
    c.apply(P0, Command::EndSortie { end: SortieEnd::Aborted }).expect("end");
    assert_eq!(c.plan(offer.id).unwrap().route, route);
    c.apply(b, plan(Vec::new())).expect("edit again");
    // A new base resets the route.
    c.apply(b, plan(route.clone())).unwrap();
    c.apply(b, Command::Plan { offer: offer.id, base: other, route: route.clone() }).unwrap();
    assert_eq!(c.plan(offer.id).unwrap().base, other);
    assert!(c.plan(offer.id).unwrap().route.is_empty());
    // Leaving; the plan stays while its offer is on the board.
    c.apply(b, Command::Select { offer: None, base: 0 }).unwrap();
    assert!(c.plan(offer.id).unwrap().crew.is_empty());
    c.board.retain(|o| o.id != offer.id);
    assert!(c.prune_plans());
    assert!(c.plan(offer.id).is_none());
}

#[test]
fn the_planner_shares_his_loadout_with_the_plan() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let b = PlayerId(1);
    c.join("Bravo", 3, |_| false);
    let offer = c.board.iter().find(|o| !o.kind.ai_flown()).unwrap().clone();
    let select = Command::Select { offer: Some(offer.id), base: offer.base };
    c.apply(P0, select.clone()).expect("select");
    c.apply(b, select).expect("join");
    let share = |stores: Vec<Option<u8>>| Command::ShareLoadout {
        offer: offer.id,
        aircraft: Aircraft::F16,
        realistic: true,
        stores,
    };
    // Only the planner (the first on the plan).
    assert!(c.apply(b, share(vec![Some(1)])).is_err());
    assert!(c.plan(offer.id).unwrap().loadout.is_none());
    let ev = c.apply(P0, share(vec![Some(1), None])).expect("share");
    let CampaignEvent::PlansChanged(plans) = &ev[0] else { panic!() };
    let l = plans[0].loadout.as_ref().expect("shared");
    assert_eq!(
        (l.aircraft, l.realistic, l.stores.clone(), l.serial),
        (Aircraft::F16, false, vec![Some(1), None], 1)
    );
    // Each share counts.
    c.apply(P0, share(vec![None, None])).expect("again");
    assert_eq!(c.plan(offer.id).unwrap().loadout.as_ref().unwrap().serial, 2);
    // The planner gone, the next on the plan plans it.
    c.apply(P0, Command::Select { offer: None, base: 0 }).unwrap();
    assert!(c.apply(P0, share(Vec::new())).is_err());
    c.apply(b, share(Vec::new())).expect("new planner");
}

/// The friendly CAPs launched from `base` by these events (tags).
fn caps_from(ev: &[CampaignEvent], base: ObjectId) -> Vec<u32> {
    ev.iter()
        .filter_map(|e| match e {
            CampaignEvent::LaunchFighters { tag, side: Side::Blue, from, task, .. } => {
                assert_eq!(*task, FighterTask::Cap);
                (*from == base).then_some(*tag)
            }
            _ => None,
        })
        .collect()
}

/// A friendly airfield with enemy aircraft 20 km off it.
fn raided_base(c: &CampaignState, raiders: u32) -> (ObjectId, WorldView) {
    let base = c.bases(Side::Blue)[0];
    let s = c.site(base).unwrap();
    let flights = (0..raiders)
        .map(|k| FlightView {
            x: s.x + 0x500,
            y: s.y + k as i32 * 0x20,
            side: Side::Red,
            tag: 900 + k,
        })
        .collect();
    (base, WorldView { flights, ..Default::default() })
}

/// The view with these friendly fighters in the air too.
fn with_caps(view: &WorldView, tags: &[u32]) -> WorldView {
    let mut v = view.clone();
    v.flights.extend(tags.iter().map(|&tag| FlightView { x: 0, y: 0, side: Side::Blue, tag }));
    v
}

#[test]
fn a_raid_scrambles_a_cap() {
    let mut c = campaign("central_europe", 3);
    let (base, view) = raided_base(&c, 1);
    let caps = caps_from(&c.tick(1.0, &view, &[]), base);
    assert!((1..=2).contains(&caps.len()), "{caps:?}");
    // None more while it flies.
    assert!(caps_from(&c.tick(60.0, &with_caps(&view, &caps), &[]), base).is_empty());
    // Two raiders: two fighters.
    let mut c = campaign("central_europe", 3);
    let (base, view) = raided_base(&c, 2);
    assert_eq!(caps_from(&c.tick(1.0, &view, &[]), base).len(), 2);
    // Nothing near: no CAP.
    let mut c = campaign("central_europe", 3);
    assert!(caps_from(&c.tick(1.0, &WorldView::default(), &[]), base).is_empty());
}

#[test]
fn a_lost_cap_is_not_replaced_for_five_minutes() {
    let mut c = campaign("central_europe", 3);
    let (base, view) = raided_base(&c, 2);
    let caps = caps_from(&c.tick(1.0, &view, &[]), base);
    let lost = Report::FlightDestroyed { tag: caps[0], side: Side::Blue, x: 0, y: 0, by: None };
    let landed = Report::FlightLanded { tag: caps[1], x: 0, y: 0 };
    assert!(caps_from(&c.tick(1.0, &view, &[lost, landed]), base).is_empty());
    assert!(c.caps.iter().all(|cap| cap.base != base));
    // The raiders are still there.
    assert!(caps_from(&c.tick(tuning::AI_CAP_RESPAWN - 10.0, &view, &[]), base).is_empty());
    assert!(!caps_from(&c.tick(20.0, &view, &[]), base).is_empty());
}

#[test]
fn a_landed_cap_can_go_again() {
    let mut c = campaign("central_europe", 3);
    let (base, view) = raided_base(&c, 1);
    let caps = caps_from(&c.tick(1.0, &view, &[]), base);
    let landed: Vec<Report> =
        caps.iter().map(|&tag| Report::FlightLanded { tag, x: 0, y: 0 }).collect();
    c.tick(1.0, &WorldView::default(), &landed);
    assert!(c.caps.iter().all(|cap| cap.base != base));
    assert!(c.cap_lockout.iter().all(|l| l.0 != base));
    assert!(!caps_from(&c.tick(1.0, &view, &[]), base).is_empty());
}

#[test]
fn a_cap_fighter_gone_from_the_air_counts_as_lost() {
    let mut c = campaign("central_europe", 3);
    let (base, view) = raided_base(&c, 2);
    let caps = caps_from(&c.tick(1.0, &view, &[]), base);
    c.tick(40.0, &with_caps(&view, &caps), &[]);
    // One vanishes before its loss is reported; the report comes after.
    c.tick(1.0, &with_caps(&view, &caps[1..]), &[]);
    let lost = Report::FlightDestroyed { tag: caps[0], side: Side::Blue, x: 0, y: 0, by: None };
    c.tick(1.0, &with_caps(&view, &caps[1..]), &[lost]);
    assert_eq!(c.cap_lockout.iter().filter(|l| l.0 == base).count(), 1);
    assert!(caps_from(&c.tick(60.0, &with_caps(&view, &caps[1..]), &[]), base).is_empty());
}

#[test]
fn patriots_stand_in_the_rear() {
    for (code, index) in
        [("central_europe", 3), ("ukraine", 9), ("persian_gulf", 1), ("vietnam", 4)]
    {
        let c = campaign(code, index);
        let sites = c.patriot_sites();
        assert!(!sites.is_empty(), "{code}: no Patriots");
        assert!(sites.len() <= tuning::PATRIOT_BATTERIES + c.setup.roe as usize);
        let front = |p: PlaceId| {
            let p = &c.places[p as usize];
            c.places
                .iter()
                .filter(|q| q.owner == Side::Red)
                .map(|q| dist(q.x - p.x, q.y - p.y))
                .min()
                .unwrap_or(i32::MAX)
        };
        for &(p, x, y) in &sites {
            let place = &c.places[p as usize];
            assert!(
                place.owner == Side::Blue && place.airfield.is_some(),
                "{code}: {}",
                place.name
            );
            assert!(sites.len() == 1 || front(p) >= tuning::PATRIOT_REAR, "{code}: {}", place.name);
            assert!(dist(x - place.x, y - place.y) <= 2 * tuning::PATRIOT_OFFSET);
        }
    }
}

/// Ticks until the enemy orders its first insertion; the order's place.
fn enemy_order(c: &mut CampaignState) -> PlaceId {
    c.tick(1.0, &WorldView::default(), &[]);
    let every = c.offensive_paced(tuning::ENEMY_INSERT_EVERY[c.setup.opponents as usize]);
    c.tick(every, &WorldView::default(), &[]);
    let ins = c.insertions.iter().find(|i| i.side == Side::Red).expect("an enemy insertion");
    assert_eq!(c.places[ins.place as usize].owner, Side::Blue);
    ins.place
}

/// Lifts the enemy's helicopters off: their insertion id, target and tags.
fn enemy_launch(c: &mut CampaignState) -> (u32, ObjectId, Vec<u32>) {
    let ev = c.tick(tuning::ENEMY_INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    ev.iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { id, side: Side::Red, target, tags, .. } => {
                Some((*id, *target, tags.clone()))
            }
            _ => None,
        })
        .expect("enemy helicopters launched")
}

#[test]
fn the_enemy_takes_a_friendly_place() {
    let mut c = campaign("central_europe", 3);
    let place = enemy_order(&mut c);
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.board.iter().any(|o| o.kind == MissionKind::Intercept), "an intercept offer");
    // No escort or insertion offers for the enemy's insertion.
    assert!(c.board.iter().all(|o| o.objective != Objective::Insertion { place }));
    let (_, target, tags) = enemy_launch(&mut c);
    let t = c.site(target).unwrap().clone();
    let ev = c.tick(
        1.0,
        &WorldView::default(),
        &[Report::FlightLanded { tag: tags[0], x: t.x, y: t.y }],
    );
    assert!(ev.iter().any(|e| matches!(
        e,
        CampaignEvent::PlaceCaptured { place: p, side: Side::Red, .. } if *p == place
    )));
    assert_eq!(c.places[place as usize].owner, Side::Red);
    assert!(!c.player_bases().contains(&target));
}

#[test]
fn an_intercept_succeeds_when_the_helicopters_go_down() {
    let mut c = campaign("central_europe", 3);
    let place = enemy_order(&mut c);
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Intercept).unwrap().clone();
    c.apply(P0, take_offer(offer.id, None, Aircraft::F16)).unwrap();
    let (id, _, tags) = enemy_launch(&mut c);
    let down: Vec<Report> = tags
        .iter()
        .map(|&tag| Report::FlightDestroyed { tag, side: Side::Red, x: 0, y: 0, by: Some(P0) })
        .collect();
    let ev = c.tick(1.0, &WorldView::default(), &down);
    assert!(ev.contains(&CampaignEvent::InsertionFailed { id, place }));
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    assert_eq!(c.places[place as usize].owner, Side::Blue);
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
    let CampaignEvent::SortieFinished { record, .. } = &ev[0] else { panic!() };
    assert_eq!(record.result, SortieResult::Success);
    assert_eq!(record.air_kills, tuning::INSERTION_HELOS as u32);
}

/// The intercept is offered on the helicopters' track, with their timing.
#[test]
fn an_intercept_meets_the_helicopters_on_their_way() {
    let mut c = campaign("central_europe", 3);
    enemy_order(&mut c);
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let o = c.board.iter().find(|o| o.kind == MissionKind::Intercept).unwrap().clone();
    let Objective::Intercept { insertion } = o.objective else { unreachable!() };
    let ins = c.insertion(insertion).unwrap().clone();
    let (a, b) = (c.site(ins.from).unwrap(), c.site(ins.target).unwrap());
    let track = dist(a.x - b.x, a.y - b.y);
    // Between the enemy's base and its goal, well away from both.
    assert!(dist(o.x - a.x, o.y - a.y) < track && dist(o.x - b.x, o.y - b.y) < track);
    assert!(dist(o.x - b.x, o.y - b.y) > track / 4, "{o:?}");
    let t = c.insertion_status(insertion).unwrap();
    assert!(t.contains("lift off") && t.contains(&a.name), "{t}");
    enemy_launch(&mut c);
    assert!(c.insertion_status(insertion).unwrap().contains("due in"));
}

/// An enemy insertion without helicopters is not flown, and nobody stopped it.
#[test]
fn an_insertion_without_helicopters_is_called_off() {
    let mut c = campaign("central_europe", 3);
    enemy_order(&mut c);
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    take(&mut c, P0, MissionKind::Intercept);
    c.red.helicopters = 0;
    let ev = c.tick(tuning::ENEMY_INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    let ins = c.insertions.iter().find(|i| i.side == Side::Red).unwrap();
    assert_eq!(ins.state, InsertionState::CalledOff);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("called off"))));
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    let r = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert_eq!(r.result, SortieResult::Failed);
}

/// Ticks until the enemy's first raid takes off: the raid's id, target and tags.
fn raid(c: &mut CampaignState) -> (u32, ObjectId, Vec<u32>) {
    c.tick(1.0, &WorldView::default(), &[]);
    let every = c.offensive_paced(tuning::RAID_EVERY[c.setup.opponents as usize]);
    c.tick(every, &WorldView::default(), &[]);
    assert!(c.raids.iter().any(|r| r.open()), "a raid ordered");
    // The escort takes off first.
    let ev = c.tick(tuning::RAID_LEAD - tuning::RAID_ESCORT_LEAD + 1.0, &WorldView::default(), &[]);
    let escorts = ev
        .iter()
        .filter(|e| matches!(e, CampaignEvent::LaunchFighters { side: Side::Red, .. }))
        .count();
    assert!(escorts >= tuning::RAID_ESCORTS, "{ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::RaidLaunched { .. })));
    let ev = c.tick(tuning::RAID_ESCORT_LEAD, &WorldView::default(), &[]);
    ev.iter()
        .find_map(|e| match e {
            CampaignEvent::RaidLaunched { id, side: Side::Red, target, tags, .. } => {
                Some((*id, *target, tags.clone()))
            }
            _ => None,
        })
        .expect("strike aircraft launched")
}

/// A friendly Patriot radar (AAA index 0) at a rear airfield, alive or not.
fn patriot_view(c: &CampaignState, alive: bool) -> WorldView {
    let (_, x, y) = c.patriot_sites()[0];
    WorldView { units: vec![GroundView::gun(x, y, Side::Blue, alive)], ..Default::default() }
}

#[test]
fn a_sam_kill_draws_enemy_sead_at_the_battery() {
    let mut c = campaign("central_europe", 3);
    let view = patriot_view(&c, true);
    c.tick(1.0, &view, &[]);
    let kill = Report::SamKill { aaa: 0, side: Side::Red };
    c.tick(1.0, &view, std::slice::from_ref(&kill));
    let sead: Vec<&Raid> = c.raids.iter().filter(|r| r.sam.is_some()).collect();
    assert_eq!(sead.len(), 1, "{:?}", c.raids);
    let (id, sam) = (sead[0].id, sead[0].sam.unwrap());
    assert_eq!((sead[0].side, sam.aaa), (Side::Red, 0));
    let offer = c.board.iter().find(|o| o.objective == Objective::Defend { raid: id });
    assert!(
        offer.is_some_and(|o| o.title.ends_with("SAM battery") && (o.x, o.y) == (sam.x, sam.y))
    );
    // One raid per battery, and not again so soon.
    c.tick(1.0, &view, std::slice::from_ref(&kill));
    assert_eq!(c.raids.iter().filter(|r| r.sam.is_some()).count(), 1);
    // The escort, then the SEAD aircraft.
    c.tick(tuning::RAID_LEAD - tuning::RAID_ESCORT_LEAD + 1.0, &view, &[]);
    let ev = c.tick(tuning::RAID_ESCORT_LEAD, &view, &[]);
    let tags =
        ev.iter()
            .find_map(|e| match e {
                CampaignEvent::RaidLaunched {
                    id: i, side: Side::Red, sam: Some(0), tags, ..
                } if *i == id => Some(tags.clone()),
                _ => None,
            })
            .expect("SEAD aircraft launched");
    assert_eq!(tags.len(), tuning::RAID_AIRCRAFT);
    // Their missiles take out the radar.
    let dead = patriot_view(&c, false);
    c.tick(1.0, &dead, &[Report::AaaDestroyed { index: 0, by: None }]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::Hit);
}

#[test]
fn no_enemy_sead_for_a_kill_by_a_dead_radar_or_an_enemy_one() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let kill = |side| Report::SamKill { aaa: 0, side };
    c.tick(1.0, &patriot_view(&c, false), &[kill(Side::Red)]);
    c.tick(1.0, &patriot_view(&c, true), &[kill(Side::Blue)]);
    assert!(c.raids.iter().all(|r| r.sam.is_none()));
}

#[test]
fn enemy_sead_is_called_off_once_its_radar_is_gone() {
    let mut c = campaign("central_europe", 3);
    let view = patriot_view(&c, true);
    c.tick(1.0, &view, &[Report::SamKill { aaa: 0, side: Side::Red }]);
    let id = c.raids.iter().find(|r| r.sam.is_some()).expect("SEAD ordered").id;
    c.tick(1.0, &patriot_view(&c, false), &[]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::CalledOff);
}

#[test]
fn enemy_sead_finds_its_radar_anew_after_a_reload() {
    let mut c = campaign("central_europe", 3);
    let view = patriot_view(&c, true);
    c.tick(1.0, &view, &[Report::SamKill { aaa: 0, side: Side::Red }]);
    let id = c.raids.iter().find(|r| r.sam.is_some()).expect("SEAD ordered").id;
    // The reloaded simulation numbers the radar 2.
    let mut moved = view.clone();
    moved.units.insert(0, GroundView::gun(1, 1, Side::Blue, true));
    moved.units.insert(0, GroundView::gun(2, 2, Side::Blue, true));
    c.tick(1.0, &moved, &[]);
    assert_eq!(c.raid(id).unwrap().sam.unwrap().aaa, 2);
    assert!(c.raid(id).unwrap().open());
    c.tick(1.0, &moved, &[Report::AaaDestroyed { index: 0, by: None }]);
    assert!(c.raid(id).unwrap().open(), "another unit's loss is no hit");
}

#[test]
fn enemy_sead_scores_no_hit_on_a_radar_a_player_destroyed() {
    let mut c = campaign("central_europe", 3);
    let view = patriot_view(&c, true);
    c.tick(1.0, &view, &[Report::SamKill { aaa: 0, side: Side::Red }]);
    let id = c.raids.iter().find(|r| r.sam.is_some()).expect("SEAD ordered").id;
    c.tick(tuning::RAID_LEAD + 1.0, &view, &[]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::Enroute);
    let ev =
        c.tick(1.0, &patriot_view(&c, false), &[Report::AaaDestroyed { index: 0, by: Some(P0) }]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::CalledOff);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Recall { .. })));
}

#[test]
fn a_destroyed_patriot_battery_is_gone_until_its_repair() {
    let mut c = campaign("central_europe", 3);
    let (place, x, y) = c.patriot_sites()[0];
    let guns: Vec<u8> = c.places.iter().map(|p| p.guns_lost).collect();
    let dead = patriot_view(&c, false);
    c.tick(1.0, &dead, &[Report::AaaDestroyed { index: 0, by: None }]);
    assert!(c.patriot_sites().iter().all(|s| s.0 != place));
    // No garrison gun to replace.
    assert_eq!(c.places.iter().map(|p| p.guns_lost).collect::<Vec<_>>(), guns);
    // Saved with the campaign.
    let d: CampaignState = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(d.patriots_lost, vec![place]);
    assert_eq!(d.patriot_repairs.len(), 1);
    // Back in action once repaired (and paid for), where it stood.
    let ev = c.tick(tuning::PATRIOT_REPAIR / 2.0, &dead, &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::BatteryRestored { .. })));
    let materiel = c.blue.materiel;
    let ev = c.tick(tuning::PATRIOT_REPAIR / 2.0, &dead, &[]);
    assert!(ev.contains(&CampaignEvent::BatteryRestored { place, x, y }), "{ev:?}");
    assert!(c.patriot_sites().iter().any(|s| s.0 == place));
    assert!(c.patriots_lost.is_empty() && c.patriot_repairs.is_empty());
    assert!(c.blue.materiel < materiel);
}

#[test]
fn a_patriot_battery_lost_in_an_older_save_gets_its_repair() {
    let mut c = campaign("central_europe", 3);
    let (place, x, y) = c.patriot_sites()[0];
    c.patriots_lost.push(place);
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.patriot_repairs.len(), 1);
    let ev = c.tick(tuning::PATRIOT_REPAIR, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::BatteryRestored { place, x, y }), "{ev:?}");
}

#[test]
fn a_full_board_keeps_the_sead_of_the_nearest_sam_sites() {
    // Ukraine's front places have no SAM sites of their own: those behind them get the SEAD.
    for code in ["central_europe", "ukraine", "korea", "suwalki"] {
        let mut c = campaign(code, 3);
        c.tick(1.0, &WorldView::default(), &[]);
        let sead: Vec<&Vec<ObjectId>> = c
            .board
            .iter()
            .filter_map(|o| match &o.objective {
                Objective::Sead { sites, .. } => Some(sites),
                _ => None,
            })
            .collect();
        assert!(sead.len() >= tuning::SEAD_OFFERS_KEPT, "{code}: {} SEAD offers", sead.len());
        // The red SAM sites nearest the friendly places are among them.
        let mut reach: Vec<(i32, ObjectId)> = c
            .sites
            .iter()
            .filter(|s| s.kind == SiteKind::Sam && s.alive() && s.side == Side::Red)
            .map(|s| (c.sam_reach(&[s.object]), s.object))
            .collect();
        reach.sort();
        assert!(sead.iter().any(|v| v.contains(&reach[0].1)), "{code}: nearest SAM site left out");
    }
}

#[test]
fn a_raid_grounds_the_ai_but_never_the_players() {
    let mut c = campaign("central_europe", 3);
    let (id, target, tags) = raid(&mut c);
    assert_eq!(tags.len(), tuning::RAID_AIRCRAFT);
    assert_eq!(c.owner(target), Some(Side::Blue));
    assert!(c.board.iter().any(|o| o.objective == Objective::Defend { raid: id }));
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: target, by: None }]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::Hit);
    // The AI does not fly from the bombed airfield; the players still do.
    assert!(!c.bases(Side::Blue).contains(&target));
    assert!(c.player_bases().contains(&target));
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| !o.kind.ai_flown()).unwrap().clone();
    c.apply(P0, take_offer(offer.id, Some(target), Aircraft::F117))
        .expect("take off from the bombed airfield");
}

#[test]
fn a_defended_airfield_repels_the_raid() {
    let mut c = campaign("central_europe", 3);
    let (id, target, tags) = raid(&mut c);
    let offer = c.board.iter().find(|o| o.objective == Objective::Defend { raid: id }).unwrap();
    c.apply(P0, take_offer(offer.id, None, Aircraft::F16)).unwrap();
    // One shot down, the other turns back: repelled.
    let ev = c.tick(
        1.0,
        &WorldView::default(),
        &[
            Report::FlightDestroyed { tag: tags[0], side: Side::Red, x: 0, y: 0, by: Some(P0) },
            Report::FlightLanded { tag: tags[1], x: 0, y: 0 },
        ],
    );
    assert_eq!(c.raid(id).unwrap().state, RaidState::Repelled);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    assert!(c.bases(Side::Blue).contains(&target));
}

#[test]
fn a_defence_ended_early_is_settled_by_the_raid() {
    let mut c = campaign("central_europe", 3);
    let (id, target, _) = raid(&mut c);
    let offer = c.board.iter().find(|o| o.objective == Objective::Defend { raid: id }).unwrap();
    c.apply(P0, take_offer(offer.id, None, Aircraft::F16)).unwrap();
    be_there(&mut c, P0, target);
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
    let CampaignEvent::SortieFinished { record, .. } = &ev[0] else { panic!() };
    assert_eq!(record.result, SortieResult::Pending);
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: target, by: None }]);
    assert_eq!(c.history.last().unwrap().result, SortieResult::Failed);
}

#[test]
fn the_war_is_won_and_lost() {
    let mut c = campaign("central_europe", 3);
    for p in c.places.iter_mut().filter(|p| p.owner == Side::Red) {
        p.owner = Side::Blue;
    }
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::Ended { winner: Side::Blue }));
    assert!(c.board.is_empty());
    assert_eq!(c.ended_for(), Some(0.0));
    // Over: nothing happens any more.
    let ev = c.tick(tuning::RAID_EVERY[3] * 4.0, &WorldView::default(), &[]);
    assert!(ev.is_empty(), "{ev:?}");
    assert_eq!(c.ended_for(), Some(tuning::RAID_EVERY[3] * 4.0));

    let mut c = campaign("central_europe", 3);
    for p in c.places.iter_mut().filter(|p| p.owner == Side::Blue && p.airfield.is_some()) {
        p.owner = Side::Red;
    }
    for s in c.sites.iter_mut().filter(|s| s.kind == SiteKind::Carrier) {
        s.removed = true;
    }
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::Ended { winner: Side::Red }));
    // A sunk carrier is no refuge either.
    let mut c = campaign("persian_gulf", 1);
    for p in c.places.iter_mut().filter(|p| p.owner == Side::Blue && p.airfield.is_some()) {
        p.owner = Side::Red;
    }
    let carriers: Vec<ObjectId> = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Carrier && s.side == Side::Blue)
        .map(|s| s.object)
        .collect();
    assert!(!carriers.is_empty());
    let sunk: Vec<Report> =
        carriers.iter().map(|&object| Report::ObjectDestroyed { object, by: None }).collect();
    let ev = c.tick(1.0, &WorldView::default(), &sunk);
    assert!(ev.contains(&CampaignEvent::Ended { winner: Side::Red }), "{ev:?}");
    // No theater is over before it starts.
    for (code, index) in
        [("central_europe", 3), ("ukraine", 9), ("persian_gulf", 1), ("vietnam", 4)]
    {
        let mut c = campaign(code, index);
        c.tick(1.0, &WorldView::default(), &[]);
        assert!(c.outcome.is_none(), "{code}");
    }
}

#[test]
fn lost_guns_stay_lost_until_replaced() {
    let mut c = campaign("central_europe", 3);
    let tabor = place_named(&c, "Tabor");
    let (x, y) = (c.places[tabor as usize].x, c.places[tabor as usize].y);
    let gun = GroundView::gun(x + 20, y, Side::Red, false);
    let view = WorldView { units: vec![gun], ..Default::default() };
    c.tick(1.0, &view, &[Report::AaaDestroyed { index: 0, by: Some(P0) }]);
    assert_eq!(c.places[tabor as usize].guns_lost, 1);
    // Saved with the campaign.
    let d: CampaignState = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(d.places[tabor as usize].guns_lost, 1);
    let ev = c.tick(tuning::REPAIR_GUN, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::GunRepaired { place: tabor }));
    assert_eq!(c.places[tabor as usize].guns_lost, 0);
}

#[test]
fn an_older_save_still_loads() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    launch(&mut c);
    let mut v = serde_json::to_value(&c).unwrap();
    let o = v.as_object_mut().unwrap();
    for k in [
        "raids",
        "enemy_insert_at",
        "raid_at",
        "outcome",
        "blue",
        "red",
        "resupply_at",
        "income_at",
        "downed",
        "rules",
        "awacs",
        "awacs_at",
        "awacs_down",
        "drones_at",
    ] {
        o.remove(k);
    }
    for p in o["places"].as_array_mut().unwrap() {
        p.as_object_mut().unwrap().remove("guns_lost");
        p.as_object_mut().unwrap().remove("guns_repair_at");
    }
    for i in o["insertions"].as_array_mut().unwrap() {
        i.as_object_mut().unwrap().remove("side");
    }
    let d: CampaignState = serde_json::from_value(v).expect("an older save");
    assert!(d.insertions.iter().all(|i| i.side == Side::Blue));
    assert!(d.outcome.is_none() && d.raids.is_empty());
}

#[test]
fn places_and_cities_bring_in_materiel() {
    let mut c = campaign("central_europe", 3);
    let (places, cities) = c.producers(Side::Red);
    assert_eq!(places, c.held(Side::Red));
    assert!(cities > 0);
    let income = c.income(Side::Red);
    assert_eq!(
        income,
        tuning::INCOME_BASE
            + tuning::INCOME_PLACE * places as f64
            + tuning::INCOME_CITY * cities as f64
    );
    c.red.materiel = 0.0;
    c.tick(1800.0, &WorldView::default(), &[]);
    // Half an hour of income (less what the enemy spent meanwhile).
    assert!((c.red.ledger.earned - income / 2.0).abs() < 1.0, "{:?}", c.red.ledger);
    let spent = c.red.ledger.repairs + c.red.ledger.operations + c.red.ledger.aircraft;
    assert!((c.red.materiel - (c.red.ledger.earned - spent)).abs() < 0.01);
    // A city bombed: materiel lost at once, and less income while it is in ruins.
    let city = c
        .sites
        .iter()
        .find(|s| s.kind == SiteKind::City && c.owner(s.object) == Some(Side::Red))
        .unwrap()
        .object;
    c.red.materiel = 100.0;
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: city, by: Some(P0) }]);
    assert_eq!(c.red.ledger.lost, tuning::CITY_LOSS);
    assert_eq!(c.income(Side::Red), income - tuning::INCOME_CITY);
}

#[test]
fn repairs_wait_for_materiel() {
    let mut c = campaign("central_europe", 3);
    let airfield = c.bases(Side::Red)[0];
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: airfield, by: None }]);
    c.red.materiel = 0.0;
    c.red.fighters = 0;
    c.income_at = f64::MAX;
    c.tick(tuning::REPAIR_AIRFIELD, &WorldView::default(), &[]);
    assert!(!c.bases(Side::Red).contains(&airfield), "repaired without materiel");
    c.red.materiel = tuning::REPAIR_COST_AIRFIELD;
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::Repaired { object: airfield }));
    assert_eq!(c.red.ledger.repairs, tuning::REPAIR_COST_AIRFIELD);
}

#[test]
fn the_ai_flies_the_aircraft_it_has() {
    let mut c = campaign("central_europe", 3);
    // Only the fighters a raid needs: no patrol.
    let reserve = (tuning::RAID_AIRCRAFT + tuning::RAID_ESCORTS) as u32;
    c.red.fighters = reserve;
    let ev = c.tick(tuning::PATROL_EVERY + 1.0, &WorldView::default(), &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::LaunchFighters { side: Side::Red, .. })));
    // One more: it goes, and comes back to the ground when it lands.
    c.red.fighters = reserve + 1;
    let ev = c.tick(tuning::PATROL_EVERY + 1.0, &WorldView::default(), &[]);
    let tag = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::LaunchFighters { tag, side: Side::Red, .. } => Some(*tag),
            _ => None,
        })
        .expect("a patrol");
    assert_eq!(c.red.fighters, reserve);
    assert_eq!(c.airborne(Side::Red).0, 1);
    c.tick(1.0, &WorldView::default(), &[Report::FlightLanded { tag, x: 0, y: 0 }]);
    assert_eq!(c.red.fighters, reserve + 1);
    // A friendly CAP only with fighters left.
    let mut c = campaign("central_europe", 3);
    c.blue.fighters = 0;
    let (base, view) = raided_base(&c, 2);
    assert!(caps_from(&c.tick(1.0, &view, &[]), base).is_empty());
}

#[test]
fn a_players_insertion_always_has_helicopters() {
    let mut c = campaign("central_europe", 3);
    c.blue.helicopters = 0;
    // The campaign's own needs them.
    let place = c.front(Side::Blue)[0];
    assert!(c.order_insertion(None, place).is_err());
    c.apply(P0, Command::OrderInsertion { place }).expect("a player's order");
    let ev = c.tick(tuning::INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    let tags = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, side: Side::Blue, .. } => Some(tags.clone()),
            _ => None,
        })
        .expect("launched");
    assert_eq!(tags.len(), tuning::RESERVE_HELICOPTERS);
    assert_eq!(c.blue.helicopters, 0);
}

#[test]
fn deep_strikes_hit_the_enemys_rear() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let deep: Vec<_> =
        c.board.iter().filter(|o| o.kind == MissionKind::Interdiction).cloned().collect();
    assert!(!deep.is_empty(), "{:?}", c.board.iter().map(|o| &o.title).collect::<Vec<_>>());
    assert!(deep.len() <= tuning::DEEP_TARGETS);
    let front = c.front(Side::Blue);
    for o in &deep {
        let (Objective::Interdict { place, .. } | Objective::Strike { place, .. }) = o.objective
        else {
            panic!("{o:?}");
        };
        assert!(!front.contains(&place));
    }
    // A city where there is one in reach (Ukraine has plenty), else an airfield.
    let mut c = campaign("ukraine", 9);
    c.tick(1.0, &WorldView::default(), &[]);
    let o = c
        .board
        .iter()
        .find(|o| matches!(o.objective, Objective::Interdict { .. }))
        .expect("a city to interdict")
        .clone();
    let Objective::Interdict { object, .. } = o.objective else { unreachable!() };
    c.apply(P0, take_offer(o.id, None, Aircraft::F117)).unwrap();
    let before = c.red.materiel;
    let ev =
        c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object, by: Some(P0) }]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    assert!(c.red.materiel < before);
}

/// Player 0 ejects over the enemy's place `name`.
fn eject_over(c: &mut CampaignState, name: &str) -> (Vec<CampaignEvent>, i32, i32) {
    c.tick(1.0, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| !o.kind.ai_flown()).unwrap().id;
    c.apply(P0, take_offer(offer, None, Aircraft::F16)).unwrap();
    let p = &c.places[place_named(c, name) as usize];
    let (x, y) = (p.x + 30, p.y);
    let view = WorldView {
        players: vec![PlayerPos { id: P0, x, y, airborne: true, landed: false, hover_over: None }],
        ..Default::default()
    };
    c.tick(1.0, &view, &[]);
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Ejected }).unwrap();
    (ev, x, y)
}

#[test]
fn a_pilot_down_behind_the_lines_is_rescued() {
    let mut c = campaign("central_europe", 3);
    c.income_at = f64::MAX;
    c.resupply_at = f64::MAX;
    let (materiel, fighters) = (c.blue.materiel, c.blue.fighters);
    let (ev, x, y) = eject_over(&mut c, "Tabor");
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("down near"))));
    // He is missing: his worth is lost until he is out.
    assert_eq!(c.blue.fighters, fighters - 1);
    assert!(c.blue.materiel <= materiel - tuning::CAPTURE_COST + 0.01);
    let d = c.downed[0].clone();
    assert_eq!((d.x, d.y, d.state), (x, y, DownedState::Waiting));
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Csar).unwrap().clone();
    assert_eq!(offer.objective, Objective::Rescue { downed: d.id });
    // The wingman covers the helicopter in.
    let b = PlayerId(1);
    c.join("Bravo", 4, |_| false);
    c.apply(b, take_offer(offer.id, None, Aircraft::F16)).unwrap();
    let over = WorldView {
        players: vec![PlayerPos {
            id: b,
            x: x + 0x40,
            y,
            airborne: true,
            landed: false,
            hover_over: None,
        }],
        ..Default::default()
    };
    let mut rescued = false;
    for _ in 0..(tuning::RESCUE_SECONDS as i32 / 10 + 1) {
        rescued |= c
            .tick(10.0, &over, &[])
            .iter()
            .any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { player, .. } if *player == b));
    }
    assert!(rescued);
    assert_eq!(c.downed_pilot(d.id).unwrap().state, DownedState::Rescued);
    assert_eq!((c.blue.materiel, c.blue.fighters), (materiel, fighters));
    // Over friendly territory: no rescue needed.
    let mut c = campaign("central_europe", 3);
    eject_over(&mut c, "Ramstein");
    assert!(c.downed.is_empty());
}

#[test]
fn a_pilot_nobody_rescues_is_captured() {
    let mut c = campaign("central_europe", 3);
    c.income_at = f64::MAX;
    c.resupply_at = f64::MAX;
    let (materiel, fighters) = (c.blue.materiel, c.blue.fighters);
    eject_over(&mut c, "Tabor");
    // No helicopter left for the campaign's own try.
    c.blue.helicopters = 0;
    let ev = c.tick(tuning::RESCUE_WINDOW, &WorldView::default(), &[]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("captured"))));
    assert_eq!(c.downed[0].state, DownedState::Captured);
    // What he cost when he came down stays lost (and no more).
    assert!(c.blue.materiel <= materiel - tuning::CAPTURE_COST + 0.01);
    assert!(c.blue.materiel >= materiel - tuning::CAPTURE_COST - 0.01);
    assert_eq!(c.blue.fighters, fighters - 1);
    // The players still fly.
    let offer = c.board.iter().find(|o| !o.kind.ai_flown()).unwrap().id;
    c.apply(P0, take_offer(offer, None, Aircraft::F16)).unwrap();
}

/// Player 0's parachute comes down near the enemy's place `name` and the simulation sends its
/// rescue helicopter.
fn down_over(c: &mut CampaignState, name: &str) -> (i32, i32) {
    c.income_at = f64::MAX;
    c.resupply_at = f64::MAX;
    c.tick(1.0, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| !o.kind.ai_flown()).unwrap().id;
    c.apply(P0, take_offer(offer, None, Aircraft::F16)).unwrap();
    let p = &c.places[place_named(c, name) as usize];
    let (x, y) = (p.x + 30, p.y);
    c.tick(1.0, &WorldView::default(), &[Report::PilotDown { player: P0, x, y }]);
    (x, y)
}

#[test]
fn an_extracted_pilot_gives_back_what_he_cost() {
    let mut c = campaign("central_europe", 3);
    let (materiel, fighters) = (c.blue.materiel, c.blue.fighters);
    down_over(&mut c, "Tabor");
    assert_eq!(c.blue.fighters, fighters - 1);
    assert!(c.blue.materiel < materiel);
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Rescued }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("extracted"))));
    assert_eq!((c.blue.materiel, c.blue.fighters), (materiel, fighters));
    assert!(c.downed.is_empty());
    // Captured waiting for the helicopter: lost.
    let mut c = campaign("central_europe", 3);
    let (materiel, fighters) = (c.blue.materiel, c.blue.fighters);
    down_over(&mut c, "Tabor");
    c.apply(P0, Command::EndSortie { end: SortieEnd::Captured }).unwrap();
    assert_eq!(c.blue.fighters, fighters - 1);
    assert!(c.blue.materiel <= materiel - tuning::CAPTURE_COST + 0.01);
    assert!(c.downed.is_empty());
}

#[test]
fn skipping_the_extraction_leaves_the_rescue_to_the_board() {
    let mut c = campaign("central_europe", 3);
    let (materiel, fighters) = (c.blue.materiel, c.blue.fighters);
    let (x, y) = down_over(&mut c, "Tabor");
    c.apply(P0, Command::EndSortie { end: SortieEnd::Ejected }).unwrap();
    let d = c.downed[0].clone();
    assert_eq!((d.x, d.y, d.state), (x, y, DownedState::Waiting));
    // Charged once, given back by the board's rescue.
    assert_eq!(c.blue.fighters, fighters - 1);
    let mut ev = Vec::new();
    c.rescued(d.id, &mut ev);
    assert_eq!((c.blue.materiel, c.blue.fighters), (materiel, fighters));
    // Ending the sortie from the menu (or leaving the game) skips it too.
    let mut c = campaign("central_europe", 3);
    down_over(&mut c, "Tabor");
    c.apply(P0, Command::EndSortie { end: SortieEnd::Aborted }).unwrap();
    assert_eq!(c.downed.len(), 1);
}

#[test]
fn aircraft_in_the_air_are_back_on_the_ground_after_a_load() {
    let mut c = campaign("central_europe", 3);
    let fighters = c.red.fighters;
    c.tick(tuning::PATROL_EVERY + 1.0, &WorldView::default(), &[]);
    assert_eq!(c.red.fighters, fighters - 1);
    let mut d: CampaignState = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    d.after_load();
    assert_eq!(d.red.fighters, fighters);
}

/// Player `p` takes the first offer of `kind` (its id and objective).
fn take(c: &mut CampaignState, p: PlayerId, kind: MissionKind) -> (u32, Objective) {
    let o = c.board.iter().find(|o| o.kind == kind).unwrap_or_else(|| panic!("no {kind:?}"));
    let (id, obj) = (o.id, o.objective.clone());
    c.apply(p, take_offer(id, None, Aircraft::F16)).unwrap();
    (id, obj)
}

fn finished(ev: &[CampaignEvent]) -> SortieRecord {
    ev.iter()
        .find_map(|e| match e {
            CampaignEvent::SortieFinished { record, .. } => Some(record.clone()),
            _ => None,
        })
        .expect("finished")
}

/// The debrief lists what the pilot destroyed and where (the host's lines), not another's.
#[test]
fn the_sortie_record_lists_the_pilots_kills() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    take(&mut c, P0, MissionKind::Recon);
    let line = stealth_i18n::text!(
        "ops-kill-weapon",
        what = "A-50",
        place = "Orsha",
        weapon = "AIM-174",
        km = 287
    );
    let other = stealth_i18n::text!("ops-kill-near", what = "ZSU-23-4", place = "Orsha");
    let kills = [
        Report::Kill { by: P0, line: line.clone() },
        Report::Kill { by: PlayerId(P0.0 + 1), line: other },
    ];
    c.tick(1.0, &WorldView::default(), &kills);
    let r = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert_eq!(r.kills, vec![line]);
}

#[test]
fn sorties_earn_points_and_pilots_keep_their_record() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, obj) = take(&mut c, P0, MissionKind::Recon);
    let Objective::Recon { object, .. } = obj else { unreachable!() };
    let kill = Report::FlightDestroyed { tag: 999, side: Side::Red, x: 0, y: 0, by: Some(P0) };
    c.tick(1.0, &WorldView::default(), &[Report::PhotoTaken { player: P0, object }, kill]);
    let r = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert_eq!(
        r.points,
        MissionKind::Recon.points() + tuning::POINTS_AIR_KILL + tuning::POINTS_LANDED
    );
    assert_eq!(r.pilot, "Player");
    // The leaderboard; a newcomer taking the idle slot does not take the record.
    let alpha = c.join("Alpha", 2, |_| false).unwrap();
    assert_eq!(c.pilot_records()[0].points, r.points);
    let charlie = c.join("Charlie", 2, |id| id != P0).unwrap();
    assert_eq!(charlie, P0);
    assert_eq!(c.records(charlie).count(), 0);
    let board = c.pilot_records();
    assert_eq!(board[0].name, "Player");
    assert_eq!(board[0].points, r.points);
    assert!(board.iter().any(|p| p.name == "Charlie" && p.points == 0));
    assert!(board.iter().any(|p| p.name == "Alpha"));
    let _ = alpha;
}

/// A player at an air defence or a drone console (no sortie) gets his kills on the leaderboard.
#[test]
fn console_kills_count_on_the_leaderboard() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let reports = [
        Report::FlightDestroyed { tag: 999, side: Side::Red, x: 0, y: 0, by: Some(P0) },
        Report::AaaDestroyed { index: 3, by: Some(P0) },
        // A friendly aircraft is nobody's kill.
        Report::FlightDestroyed { tag: 998, side: Side::Blue, x: 0, y: 0, by: Some(P0) },
    ];
    c.tick(1.0, &WorldView::default(), &reports);
    let p = c.pilot_record(P0);
    assert_eq!((p.sorties, p.air_kills, p.ground_kills), (0, 1, 1));
    assert_eq!(p.points, tuning::POINTS_AIR_KILL + tuning::POINTS_GROUND_KILL);
    // Flying a sortie, his kills are the sortie's (not counted twice).
    take(&mut c, P0, MissionKind::Recon);
    let kill = Report::FlightDestroyed { tag: 997, side: Side::Red, x: 0, y: 0, by: Some(P0) };
    c.tick(1.0, &WorldView::default(), &[kill]);
    finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    let p = c.pilot_record(P0);
    assert_eq!((p.sorties, p.air_kills, p.ground_kills), (1, 2, 1));
}

/// The pilot roster keeps every campaign's scores: recording one again replaces its tally,
/// another campaign adds to the totals.
#[test]
fn the_pilot_roster_keeps_scores_over_campaigns() {
    let kill = |tag| Report::FlightDestroyed { tag, side: Side::Red, x: 0, y: 0, by: Some(P0) };
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[kill(999)]);
    let mut roster = PilotRoster::default();
    assert!(roster.record(&c, 100));
    assert!(!roster.record(&c, 200), "nothing new: nothing changes");
    take(&mut c, P0, MissionKind::Recon);
    c.tick(1.0, &WorldView::default(), &[kill(998)]);
    finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert!(roster.record(&c, 300));
    let first = c.pilot_record(P0);
    let t = &roster.totals(None)[0];
    assert_eq!((t.name.as_str(), t.points), ("Player", first.points as i64), "replaced, not added");
    assert_eq!((t.campaigns, t.sorties, t.air_kills, t.last_flown), (1, 1, 2, 300));
    // The campaign is reset: a new one with its own uid, the totals go on.
    let mut next = campaign("central_europe", 3);
    next.uid = new_uid(12345, next.setup.seed);
    assert_ne!(next.roster_uid(), c.roster_uid());
    next.tick(1.0, &WorldView::default(), &[kill(997)]);
    roster.record(&next, 400);
    let t = &roster.totals(None)[0];
    assert_eq!(t.campaigns, 2);
    assert_eq!(t.points, (first.points + tuning::POINTS_AIR_KILL) as i64);
    assert_eq!(t.best, first.best);
    // Live: the other campaigns' totals and this one's records, as recorded.
    let earlier = roster.totals(Some(next.roster_uid()));
    assert_eq!(all_time(&earlier, &next)[0].points, t.points);
    // A save from before uids: the same uid on every load, the file keeps it.
    let json = serde_json::to_string(&c).unwrap();
    let back: CampaignState = serde_json::from_str(&json).unwrap();
    assert_eq!((back.uid, back.roster_uid()), (0, c.roster_uid()));
    let json = serde_json::to_string(&next).unwrap();
    assert_eq!(serde_json::from_str::<CampaignState>(&json).unwrap().uid, next.uid);
    let json = serde_json::to_string(&roster).unwrap();
    assert_eq!(serde_json::from_str::<PilotRoster>(&json).unwrap(), roster);
}

#[test]
fn a_pending_sortie_earns_its_points_when_settled() {
    let mut c = campaign("central_europe", 3);
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::OrderInsertion { place }).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, obj) = take(&mut c, P0, MissionKind::Escort);
    let Objective::Escort { insertion } = obj else { unreachable!() };
    let from = c.insertion(insertion).unwrap().from;
    be_there(&mut c, P0, from);
    let r = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap());
    assert_eq!(r.points, 0);
    let ev = c.tick(tuning::INSERTION_LEAD, &WorldView::default(), &[]);
    let (tags, target) = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, target, .. } => Some((tags.clone(), *target)),
            _ => None,
        })
        .unwrap();
    let t = c.site(target).unwrap().clone();
    c.tick(1.0, &WorldView::default(), &[Report::FlightLanded { tag: tags[0], x: t.x, y: t.y }]);
    assert_eq!(c.history.last().unwrap().points, MissionKind::Escort.points());
}

#[test]
fn objectives_flown_together_are_a_package() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let b = PlayerId(1);
    c.join("Bravo", 4, |_| false);
    // SEAD and strike on the same place.
    let sead = c
        .board
        .iter()
        .find(|o| {
            o.kind == MissionKind::Sead
                && c.board.iter().any(|s| {
                    s.kind == MissionKind::Strike
                        && c.objective_place(&s.objective) == c.objective_place(&o.objective)
                })
        })
        .expect("SEAD and strike on one place")
        .clone();
    let place = c.objective_place(&sead.objective).unwrap();
    let strike = c
        .board
        .iter()
        .find(|o| o.kind == MissionKind::Strike && c.objective_place(&o.objective) == Some(place))
        .unwrap()
        .clone();
    for (p, o) in [(P0, &sead), (b, &strike)] {
        c.apply(p, take_offer(o.id, None, Aircraft::F16)).unwrap();
    }
    let Objective::Sead { sites, .. } = &sead.objective else { unreachable!() };
    let down: Vec<Report> =
        sites.iter().map(|&object| Report::ObjectDestroyed { object, by: Some(P0) }).collect();
    c.tick(1.0, &WorldView::default(), &down);
    // The SEAD pilot lands before the strike: the bonus reaches him all the same.
    let first = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert_eq!(first.bonus, 0);
    c.tick(60.0, &WorldView::default(), &[]);
    let Objective::Strike { airfield, .. } = strike.objective else { unreachable!() };
    let ev = c.tick(
        1.0,
        &WorldView::default(),
        &[Report::ObjectDestroyed { object: airfield, by: Some(b) }],
    );
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.starts_with("Package"))));
    let sead_record = c.history.iter().find(|r| r.id == first.id).unwrap();
    assert_eq!(sead_record.bonus, tuning::PACKAGE_BONUS);
    assert_eq!(sead_record.points, first.points + tuning::PACKAGE_BONUS);
    let second = finished(&c.apply(b, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert_eq!(second.bonus, tuning::PACKAGE_BONUS);
}

#[test]
fn ai_sead_goes_for_the_sam_sites_on_request() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let o = c.board.iter().find(|o| o.kind == MissionKind::Sead).unwrap().clone();
    let place = c.objective_place(&o.objective).unwrap();
    let (materiel, fighters) = (c.blue.materiel, c.blue.fighters);
    c.apply(P0, Command::RequestSupport { offer: o.id }).expect("support");
    assert!(c.apply(P0, Command::RequestSupport { offer: o.id }).is_err(), "twice");
    assert_eq!(c.blue.materiel, materiel - tuning::SUPPORT_COST);
    c.income_at = f64::MAX;
    let ev = c.tick(tuning::SUPPORT_LEAD + 1.0, &WorldView::default(), &[]);
    let (id, target) = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::RaidLaunched { id, side: Side::Blue, target, drones: false, .. } => {
                Some((*id, *target))
            }
            _ => None,
        })
        .expect("AI SEAD launched");
    assert!(c.places[place as usize].defences.contains(&target));
    assert!(c.blue.fighters <= fighters - tuning::RAID_AIRCRAFT as u32);
    // No defence offers for the friendly side's own raid.
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.board.iter().all(|o| o.objective != Objective::Defend { raid: id }));
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: target, by: None }]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::Hit);
    assert!(!c.site(target).unwrap().alive());
}

#[test]
fn the_enemy_awacs_is_worth_shooting_down() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let ev = c.tick(tuning::AWACS_EVERY, &WorldView::default(), &[]);
    let tag = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::LaunchAwacs { tag, side: Side::Red, from, .. } => {
                assert_eq!(c.owner(*from), Some(Side::Red));
                Some(*tag)
            }
            _ => None,
        })
        .expect("an AWACS");
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, obj) = take(&mut c, P0, MissionKind::Awacs);
    assert_eq!(obj, Objective::Awacs { tag });
    let red = c.red.materiel;
    let ev = c.tick(
        1.0,
        &WorldView::default(),
        &[Report::FlightDestroyed { tag, side: Side::Red, x: 0, y: 0, by: Some(P0) }],
    );
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
    assert!(c.awacs.is_none());
    assert!(c.red.materiel < red);
    // Not shot down: called home after its time.
    let mut c = campaign("central_europe", 3);
    c.tick(tuning::AWACS_EVERY + 1.0, &WorldView::default(), &[]);
    let tag = c.awacs.as_ref().unwrap().tag;
    let ev = c.tick(tuning::AWACS_ENDURANCE, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::Recall { tag }));
    assert!(c.awacs.is_none());
}

#[test]
fn drone_waves_hit_ukraine() {
    let mut c = campaign("ukraine", 9);
    c.tick(1.0, &WorldView::default(), &[]);
    c.tick(c.offensive_paced(tuning::DRONES_EVERY[1]), &WorldView::default(), &[]);
    let r = c.raids.iter().find(|r| r.drones).expect("a drone wave").clone();
    assert_eq!(c.owner(r.target), Some(Side::Blue));
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let o = c.board.iter().find(|o| o.objective == Objective::Defend { raid: r.id }).unwrap();
    assert!(o.title.starts_with("Drone defense"), "{}", o.title);
    let fighters = c.red.fighters;
    let ev = c.tick(tuning::DRONE_LEAD, &WorldView::default(), &[]);
    let tags = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::RaidLaunched { tags, drones: true, .. } => Some(tags.clone()),
            _ => None,
        })
        .expect("launched");
    assert_eq!(tags.len(), tuning::DRONE_WAVE);
    // Drones are no fighters: only the fighters launched meanwhile are gone.
    let launched = ev
        .iter()
        .filter(|e| matches!(e, CampaignEvent::LaunchFighters { side: Side::Red, .. }))
        .count() as u32;
    let strike: u32 = ev
        .iter()
        .filter_map(|e| match e {
            CampaignEvent::RaidLaunched { side: Side::Red, drones: false, tags, .. } => {
                Some(tags.len() as u32)
            }
            _ => None,
        })
        .sum();
    assert_eq!(c.red.fighters + launched + strike, fighters);
    // Not in other theaters.
    let mut c = campaign("central_europe", 3);
    c.tick(tuning::DRONES_EVERY[1] + 1.0, &WorldView::default(), &[]);
    assert!(c.raids.iter().all(|r| !r.drones));
}

#[test]
fn no_drones_in_the_vietnam_era_or_the_cold_war() {
    for era in [stealth_mission::Era::Vietnam, stealth_mission::Era::ColdWar] {
        let mut c = campaign("ukraine", 9);
        c.setup.era = era;
        c.tick(1.0, &WorldView::default(), &[]);
        c.tick(c.offensive_paced(tuning::DRONES_EVERY[1]), &WorldView::default(), &[]);
        assert!(c.raids.iter().all(|r| !r.drones), "{era:?}");
        assert!(!c.made(crate::Munition::Geran) && !c.made(crate::Munition::Stork));
        assert!(!c.fields(Side::Blue, DefenceKind::Drones));
    }
    let c = campaign("ukraine", 9);
    assert!(c.made(crate::Munition::Geran) && c.fields(Side::Blue, DefenceKind::Drones));
}

/// Taking an escort and aborting on the runway earns nothing, however the insertion goes.
#[test]
fn a_sortie_nobody_flew_is_not_settled() {
    let mut c = campaign("central_europe", 3);
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::OrderInsertion { place }).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    take(&mut c, P0, MissionKind::Escort);
    let r = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Aborted }).unwrap());
    assert_eq!(r.result, SortieResult::Failed);
    let ev = c.tick(tuning::INSERTION_LEAD, &WorldView::default(), &[]);
    let (tags, target) = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, target, .. } => Some((tags.clone(), *target)),
            _ => None,
        })
        .unwrap();
    let t = c.site(target).unwrap().clone();
    c.tick(1.0, &WorldView::default(), &[Report::FlightLanded { tag: tags[0], x: t.x, y: t.y }]);
    let r = c.history.last().unwrap();
    assert_eq!((r.result, r.points), (SortieResult::Failed, 0));
}

/// A destroyed target leaves the board at once: nobody takes a mission that is already done.
#[test]
fn a_destroyed_target_leaves_the_board_at_once() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let o = c.board.iter().find(|o| o.kind == MissionKind::Strike).unwrap().clone();
    let Objective::Strike { airfield, .. } = o.objective else { unreachable!() };
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: airfield, by: None }]);
    assert!(c.board.iter().all(|b| b.id != o.id));
    let take = take_offer(o.id, None, Aircraft::F117);
    assert!(c.apply(P0, take).is_err());
}

/// A friendly loss over the CAP point starts its clock again; kills there still count.
#[test]
fn a_cap_survives_a_friendly_loss() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, obj) = take(&mut c, P0, MissionKind::Cap);
    let Objective::Cap { x, y } = obj else { unreachable!() };
    let me = WorldView {
        players: vec![PlayerPos { id: P0, x, y, airborne: true, landed: false, hover_over: None }],
        ..Default::default()
    };
    c.tick(300.0, &me, &[]);
    let lost = Report::FlightDestroyed { tag: 4242, side: Side::Blue, x, y, by: None };
    c.tick(1.0, &me, &[lost]);
    assert!(c.sortie(P0).unwrap().progress.on_station < 2.0, "the clock starts again");
    let kills: Vec<Report> = (1..=2)
        .map(|k| Report::FlightDestroyed { tag: 5000 + k, side: Side::Red, x, y, by: Some(P0) })
        .collect();
    let ev = c.tick(1.0, &me, &kills);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })));
}

/// The players order insertions on the front only (what the board offers).
#[test]
fn insertions_go_where_the_board_offers_them() {
    let mut c = campaign("central_europe", 3);
    let front = c.front(Side::Blue);
    let far = (0..c.places.len() as PlaceId)
        .find(|&p| c.places[p as usize].owner == Side::Red && !front.contains(&p))
        .unwrap();
    assert!(c.apply(P0, Command::OrderInsertion { place: far }).is_err());
    assert!(c.apply(P0, Command::OrderInsertion { place: front[0] }).is_ok());
}

/// Drones in the air when the campaign is saved are spent, not fighters back home.
#[test]
fn drones_in_the_air_are_no_fighters_after_a_load() {
    let mut c = campaign("central_europe", 3);
    let before = c.red.fighters;
    let target = c.places[0].members[0];
    c.raids.push(Raid {
        id: 9999,
        due: Vec::new(),
        side: Side::Red,
        place: 0,
        target,
        from: 0,
        aircraft: (1..=6).map(|k| 90000 + k).collect(),
        alive: vec![true; 6],
        state: RaidState::Enroute,
        ended: None,
        escorted: true,
        drones: true,
        enroute_at: Some(0.0),
        sam: None,
        feint: false,
    });
    c.after_load();
    assert_eq!(c.red.fighters, before);
}

/// An insertion still in the air after an hour is called home; helicopters landing short of
/// the place take nothing.
#[test]
fn insertions_in_the_air_do_not_go_on_for_ever() {
    let mut c = campaign("central_europe", 3);
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::OrderInsertion { place }).unwrap();
    let ev = c.tick(tuning::INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    let tags = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, side: Side::Blue, .. } => Some(tags.clone()),
            _ => None,
        })
        .unwrap();
    let ev = c.tick(tuning::INSERTION_TIMEOUT + 1.0, &WorldView::default(), &[]);
    assert_eq!(c.insertions[0].state, InsertionState::Failed);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Recall { tag } if *tag == tags[0])));
    // The next one (the campaign may have ordered it meanwhile) lands short.
    let _ = c.apply(P0, Command::OrderInsertion { place });
    let k = c.insertions.iter().rposition(|i| i.place == place).unwrap();
    assert!(matches!(c.insertions[k].state, InsertionState::Pending { .. }));
    let ev = c.tick(tuning::INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    let tags = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, side: Side::Blue, .. } => Some(tags.clone()),
            _ => None,
        })
        .unwrap();
    let short: Vec<Report> =
        tags.iter().map(|&tag| Report::FlightLanded { tag, x: 0, y: 0 }).collect();
    c.tick(1.0, &WorldView::default(), &short);
    assert_eq!(c.insertions[k].state, InsertionState::Failed);
    assert_eq!(c.places[place as usize].owner, Side::Red);
}

/// A player's insertion flies on the reserve, but the reserve does not swell the pool.
#[test]
fn the_reserve_helicopters_do_not_swell_the_pool() {
    let mut c = campaign("central_europe", 3);
    let most = c.aircraft_limits(Side::Blue).1;
    c.blue.helicopters = most;
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::OrderInsertion { place }).unwrap();
    let ev = c.tick(tuning::INSERTION_LEAD + 1.0, &WorldView::default(), &[]);
    let tags = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { tags, .. } => Some(tags.clone()),
            _ => None,
        })
        .unwrap();
    // Topped up meanwhile; every helicopter comes home.
    c.blue.helicopters = most;
    let home: Vec<Report> =
        tags.iter().map(|&tag| Report::FlightLanded { tag, x: 0, y: 0 }).collect();
    c.tick(1.0, &WorldView::default(), &home);
    assert_eq!(c.blue.helicopters, most);
}

/// Player 0 at (x, y): in the air or landed in his helicopter.
fn heli_at(x: i32, y: i32, landed: bool) -> WorldView {
    WorldView {
        players: vec![PlayerPos { id: P0, x, y, airborne: !landed, landed, hover_over: None }],
        ..Default::default()
    }
}

/// Player 0 takes the board's insertion in the UH-60 and lifts off with his wingmen: the
/// insertion, its target and the wingmen's tags.
fn fly_insertion(c: &mut CampaignState) -> (u32, ObjectId, Vec<u32>) {
    c.tick(1.0, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Insertion).unwrap().id;
    c.apply(P0, take_offer(offer, None, Aircraft::UH60)).unwrap();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    let (id, target, tags) = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::InsertionLaunched { id, target, tags, .. } => {
                Some((*id, *target, tags.clone()))
            }
            _ => None,
        })
        .expect("launched");
    assert_eq!(tags.len(), tuning::INSERTION_HELOS - 1, "the wingmen");
    assert_eq!(c.insertion(id).unwrap().pilots, vec![P0]);
    (id, target, tags)
}

#[test]
fn the_helicopter_flies_insertions_and_rescues() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let insertion = c.board.iter().find(|o| o.kind == MissionKind::Insertion).unwrap().id;
    let recon = c.board.iter().find(|o| o.kind == MissionKind::Recon).unwrap().id;
    let take =
        |c: &mut CampaignState, offer, aircraft| c.apply(P0, take_offer(offer, None, aircraft));
    assert!(take(&mut c, recon, Aircraft::UH60).is_err());
    assert!(take(&mut c, insertion, Aircraft::F16).is_err());
    assert!(
        MissionKind::Csar.flyable_by(Aircraft::UH60) && MissionKind::Csar.flyable_by(Aircraft::F16)
    );
    take(&mut c, insertion, Aircraft::UH60).unwrap();
}

#[test]
fn aircraft_fly_the_missions_they_are_made_for() {
    use MissionKind::*;
    assert!(!Insertion.flyable_by(Aircraft::AH64));
    assert!(Aircraft::AH64.gunner_seat());
    assert!(Aircraft::OH58.gunner_seat());
    assert!(Aircraft::RAH66.gunner_seat());
    assert!(Aircraft::F111.gunner_seat());
    // The CH-47 and the C-5 drop paratroopers on an insertion's place.
    assert!(Insertion.flyable_by(Aircraft::C5) && !Cas.flyable_by(Aircraft::C5));
    assert!(Insertion.flyable_by(Aircraft::CH47) && !Csar.flyable_by(Aircraft::CH47));
    assert!(!Cas.flyable_by(Aircraft::CH47) && !Escort.flyable_by(Aircraft::CH47));
}

/// The briefing starts with an aircraft that fits the mission and the era, whatever the player
/// flew before.
#[test]
fn missions_are_fragged_for_a_fitting_aircraft_of_the_era() {
    use stealth_mission::Era;
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let mut o = c.board.iter().find(|o| o.kind == MissionKind::Recon).unwrap().clone();
    let mut pick = |c: &CampaignState, kind, threat| {
        (o.kind, o.threat) = (kind, threat);
        c.fragged_aircraft(&o)
    };
    let heavy = tuning::HEAVY_SAM_THREAT;
    assert_eq!(pick(&c, MissionKind::Cas, 0), Aircraft::A10);
    assert_eq!(pick(&c, MissionKind::Cap, 0), Aircraft::F16);
    assert_eq!(pick(&c, MissionKind::Strike, heavy), Aircraft::F117);
    assert_eq!(pick(&c, MissionKind::Sead, heavy), Aircraft::Tornado);
    assert_eq!(pick(&c, MissionKind::Csar, 0), Aircraft::UH60);
    assert_eq!(pick(&c, MissionKind::Insertion, 0), Aircraft::UH60);
    assert_eq!(pick(&c, MissionKind::Asw, 0), Aircraft::MH60R);
    c.setup.era = Era::Vietnam;
    use MissionKind::*;
    let kinds =
        [Recon, Sead, Cap, Cas, AntiShip, Strike, Escort, Intercept, Defend, Interdiction, Awacs];
    for kind in kinds {
        for threat in [0, heavy] {
            let a = pick(&c, kind, threat);
            assert!(kind.suited().contains(&a), "{kind:?}: {a:?}");
            assert!(Era::Vietnam.allows(a.years()), "{kind:?}: {a:?}");
        }
    }
    assert_eq!(pick(&c, Cap, 0), Aircraft::F4E);
}

#[test]
fn a_player_insertion_takes_the_place_by_landing() {
    let mut c = campaign("central_europe", 3);
    let (id, target, _) = fly_insertion(&mut c);
    let place = c.insertion(id).unwrap().place;
    let t = c.site(target).unwrap().clone();
    // Hovering over it takes nothing.
    for _ in 0..4 {
        c.tick(10.0, &heli_at(t.x + 0x20, t.y, false), &[]);
    }
    assert_eq!(c.places[place as usize].owner, Side::Red);
    // Landed within the capture radius: the troops are out after the unload time.
    c.tick(10.0, &heli_at(t.x + 0x20, t.y, true), &[]);
    assert_eq!(c.places[place as usize].owner, Side::Red);
    let ev = c.tick(10.0, &heli_at(t.x + 0x20, t.y, true), &[]);
    assert_eq!(c.places[place as usize].owner, Side::Blue);
    assert_eq!(c.insertion(id).unwrap().state, InsertionState::Captured);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { player: P0, .. })));
}

/// Troops landed among the place's garrison take nothing: the insertion fails and the place
/// stays the enemy's.
#[test]
fn a_garrison_holds_its_place_against_an_insertion() {
    let mut c = campaign("central_europe", 3);
    let (id, target, _) = fly_insertion(&mut c);
    let place = c.insertion(id).unwrap().place;
    let t = c.site(target).unwrap().clone();
    let p = c.places[place as usize].clone();
    let gun = GroundView {
        x: p.x + 0x40,
        y: p.y,
        side: Side::Red,
        alive: true,
        vehicle: None,
        convoy: 0,
        facility: None,
    };
    let view = |landed| WorldView { units: vec![gun], ..heli_at(t.x + 0x20, t.y, landed) };
    for _ in 0..3 {
        c.tick(10.0, &view(true), &[]);
    }
    assert_eq!(c.places[place as usize].owner, Side::Red);
    assert_eq!(c.insertion(id).unwrap().state, InsertionState::Failed);
}

#[test]
fn a_player_insertion_goes_on_without_the_wingmen_and_fails_with_him() {
    let mut c = campaign("central_europe", 3);
    let (id, _, tags) = fly_insertion(&mut c);
    let reports: Vec<Report> = tags
        .iter()
        .map(|&tag| Report::FlightDestroyed { tag, side: Side::Blue, x: 0, y: 0, by: None })
        .collect();
    c.tick(1.0, &WorldView::default(), &reports);
    assert_eq!(c.insertion(id).unwrap().state, InsertionState::Enroute);
    c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap();
    assert_eq!(c.insertion(id).unwrap().state, InsertionState::Failed);
}

#[test]
fn a_helicopter_rescue_lands_by_the_pilot_and_brings_him_home() {
    for lost in [false, true] {
        let mut c = campaign("central_europe", 3);
        let (_, x, y) = eject_over(&mut c, "Tabor");
        let d = c.downed[0].id;
        c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
        let offer = c.board.iter().find(|o| o.kind == MissionKind::Csar).unwrap().clone();
        c.apply(P0, take_offer(offer.id, None, Aircraft::UH60)).unwrap();
        // Hovering over him (long enough to cover a jet's rescue): he waits.
        for _ in 0..20 {
            c.tick(10.0, &heli_at(x + 5, y, false), &[]);
        }
        assert_eq!(c.downed_pilot(d).unwrap().state, DownedState::Waiting);
        // Landed by him: he boards.
        for _ in 0..4 {
            c.tick(10.0, &heli_at(x + 5, y, true), &[]);
        }
        assert_eq!(c.downed_pilot(d).unwrap().state, DownedState::Aboard);
        // Long past the rescue window: he stays aboard.
        c.tick(tuning::RESCUE_WINDOW, &heli_at(x + 0x400, y, false), &[]);
        assert_eq!(c.downed_pilot(d).unwrap().state, DownedState::Aboard);
        if lost {
            c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap();
            assert_eq!(c.downed_pilot(d).unwrap().state, DownedState::Captured);
            continue;
        }
        // Landed at home.
        let home = c.site(offer.base).unwrap().clone();
        let ev = c.tick(1.0, &heli_at(home.x, home.y, true), &[]);
        assert!(
            ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { player: P0, .. }))
        );
        assert_eq!(c.downed_pilot(d).unwrap().state, DownedState::Rescued);
    }
}

/// A campaign that knows the theater's land and water (the host's).
fn campaign_on_terrain(code: &str, index: usize) -> CampaignState {
    let mut c = campaign(code, index);
    let hills =
        std::fs::read(format!("{}/../../assets/theaters/{code}.hills", env!("CARGO_MANIFEST_DIR")))
            .ok()
            .and_then(stealth_mission::hills::Hills::from_bytes)
            .unwrap_or_default();
    c.terrain = Terrain::new(Some(std::sync::Arc::new(theater(code))), relief(code), hills);
    c
}

/// The battery the enemy pushes forward on the second tick (the first builds the board).
fn deployed(c: &mut CampaignState) -> Option<(u32, i32, i32)> {
    c.tick(1.0, &WorldView::default(), &[]);
    c.tick(1.0, &WorldView::default(), &[]).iter().find_map(|e| match *e {
        CampaignEvent::BatteryDeployed { id, x, y } => Some((id, x, y)),
        _ => None,
    })
}

/// Where nothing is a short helicopter flight from a player base, the enemy pushes a battery
/// forward: on land, 15 to 35 km from a base. Cuba has none: the sea is all there is that near
/// Key West. Nor have the Middle East, the Gulf of Finland and the Suwalki Gap: southern
/// Lebanon and the Golan are in reach of Israel's bases already, as Vyborg and Ivangorod are of
/// Lappeenranta and Tartu, and Grodno and Sejny of Bialystok and Vilnius.
#[test]
fn forward_batteries_go_on_land_near_a_base() {
    for (code, index) in [
        ("libya", 0),
        ("persian_gulf", 1),
        ("north_cape", 2),
        ("central_europe", 3),
        ("middle_east", 5),
        ("desert_storm", 6),
        ("cuba", 7),
        ("korea", 8),
        ("ukraine", 9),
        ("gulf_of_finland", 10),
        ("suwalki", 11),
    ] {
        let mut c = campaign_on_terrain(code, index);
        let battery = deployed(&mut c);
        if matches!(code, "cuba" | "middle_east" | "gulf_of_finland" | "suwalki") {
            assert_eq!(battery, None, "{code}");
            continue;
        }
        let Some((_, x, y)) = battery else { panic!("{code}: no battery") };
        let t = c.terrain.0.clone().unwrap();
        assert!(!t.is_water(x, y), "{code}: battery in the water at {x}, {y}");
        let near = c
            .player_bases()
            .iter()
            .filter_map(|&b| c.site(b))
            .map(|s| dist(s.x - x, s.y - y))
            .min()
            .unwrap();
        assert!(
            (tuning::BATTERY_NEAR..=tuning::BATTERY_FAR + 2).contains(&near),
            "{code}: {near} from the nearest base"
        );
        eprintln!("{code}: battery near {} {} km from a base", c.batteries[0].name, near / 64);
    }
}

/// A target already in reach of a base: no battery.
#[test]
fn no_battery_with_a_target_in_reach() {
    // Vientiane is 32 km from Udorn.
    let mut c = campaign_on_terrain("vietnam", 4);
    assert_eq!(deployed(&mut c), None);
    assert!(c.batteries.is_empty());
}

/// Without the theater's terrain (a coop client's state) the campaign puts none anywhere.
#[test]
fn no_battery_without_terrain() {
    let mut c = campaign("cuba", 7);
    assert_eq!(deployed(&mut c), None);
}

/// The battery's guns stand: it is on the board, flown like CAS; once they are all down it is
/// gone.
#[test]
fn a_forward_battery_is_offered_until_its_guns_are_down() {
    let mut c = campaign_on_terrain("desert_storm", 6);
    let (id, x, y) = deployed(&mut c).expect("battery");
    let guns = |alive: bool| WorldView {
        units: (0..4).map(|k| GroundView::gun(x + 10 * k, y, Side::Red, alive)).collect(),
        ..Default::default()
    };
    c.tick(1.0, &guns(true), &[]);
    let o = c
        .board
        .iter()
        .find(|o| matches!(o.objective, Objective::Battery { battery, .. } if battery == id))
        .expect("battery offer")
        .clone();
    assert_eq!(o.kind, MissionKind::Cas);
    assert!(o.title.starts_with("CAS - battery near"), "{}", o.title);
    assert!(matches!(&o.objective, Objective::Battery { aaa, .. } if aaa.len() == 4));
    let ev = c.tick(1.0, &guns(false), &[]);
    assert!(c.batteries.is_empty());
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("destroyed"))));
    assert!(!c.board.iter().any(|o| matches!(o.objective, Objective::Battery { .. })));
}

/// A friendly Patriot radar (AAA unit 0) 4 km east of Ramstein: the campaign, its view, where
/// it stands.
fn battery_view() -> (CampaignState, WorldView, (i32, i32)) {
    let mut c = campaign("central_europe", 3);
    let p = &c.places[place_named(&c, "Ramstein") as usize];
    let (x, y) = (p.x + 0x100, p.y);
    let view =
        WorldView { units: vec![GroundView::gun(x, y, Side::Blue, true)], ..Default::default() };
    c.tick(1.0, &view, &[]);
    (c, view, (x, y))
}

fn request(c: &mut CampaignState, (x, y): (i32, i32)) -> Vec<CampaignEvent> {
    c.apply(P0, Command::RequestResupply { aaa: 0, x, y, kind: DefenceKind::Patriot }).unwrap()
}

#[test]
fn nobody_takes_a_resupply_and_the_ai_flies_it() {
    let (mut c, view, at) = battery_view();
    request(&mut c, at);
    assert!(
        c.apply(
            P0,
            Command::RequestResupply { aaa: 0, x: at.0, y: at.1, kind: DefenceKind::Patriot }
        )
        .is_err()
    );
    c.tick(1.0, &view, &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Resupply).unwrap().clone();
    assert_eq!((offer.x, offer.y), at);
    // From the nearest airfield, in the UH-60 only.
    assert_eq!(c.site(offer.base).unwrap().kind, SiteKind::Airfield);
    assert!(MissionKind::Resupply.flyable_by(Aircraft::UH60));
    assert!(!MissionKind::Resupply.flyable_by(Aircraft::F16));
    assert!(!MissionKind::Resupply.flyable_by(Aircraft::AH1Z));
    assert!(MissionKind::Resupply.flyable_by(Aircraft::CH47));
    // Not yet: the players have five minutes.
    let ev = c.tick(tuning::SUPPLY_AI_WAIT - 10.0, &view, &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::SupplyLaunched { .. })));
    let ev = c.tick(11.0, &view, &[]);
    let Some(&CampaignEvent::SupplyLaunched { from, aaa, tag, .. }) =
        ev.iter().find(|e| matches!(e, CampaignEvent::SupplyLaunched { .. }))
    else {
        panic!("no AI helicopter: {ev:?}")
    };
    assert_eq!((from, aaa), (offer.base, 0));
    // Off the board at once.
    assert!(!c.board.iter().any(|o| o.kind == MissionKind::Resupply));
    // Shot down: back on the board.
    let lost = Report::FlightDestroyed { tag, side: Side::Blue, x: at.0, y: at.1, by: None };
    c.tick(1.0, &view, &[lost]);
    assert!(c.board.iter().any(|o| o.kind == MissionKind::Resupply));
    let ev = c.tick(tuning::SUPPLY_AI_WAIT + 1.0, &view, &[]);
    let Some(&CampaignEvent::SupplyLaunched { tag, .. }) =
        ev.iter().find(|e| matches!(e, CampaignEvent::SupplyLaunched { .. }))
    else {
        panic!("no second helicopter")
    };
    let ev = c.tick(1.0, &view, &[Report::SupplyDelivered { tag }]);
    assert!(ev.contains(&CampaignEvent::Restocked { aaa: 0 }));
    assert!(c.supply_requests.is_empty());
    // A new request is possible again.
    request(&mut c, at);
}

#[test]
fn a_player_delivers_a_resupply_by_hovering_at_the_unit() {
    let (mut c, view, at) = battery_view();
    request(&mut c, at);
    c.tick(1.0, &view, &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Resupply).unwrap().id;
    let take = |a| take_offer(offer, None, a);
    assert!(c.apply(P0, take(Aircraft::F16)).is_err());
    c.apply(P0, take(Aircraft::UH60)).unwrap();
    // While he flies it, no AI helicopter.
    let flying = WorldView {
        players: vec![PlayerPos {
            id: P0,
            x: at.0 + 0x200,
            y: at.1,
            airborne: true,
            landed: false,
            hover_over: None,
        }],
        ..view.clone()
    };
    for _ in 0..40 {
        let ev = c.tick(10.0, &flying, &[]);
        assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::SupplyLaunched { .. })));
    }
    let hover = WorldView {
        players: vec![PlayerPos {
            id: P0,
            x: at.0,
            y: at.1,
            airborne: true,
            landed: false,
            hover_over: Some(0),
        }],
        ..view.clone()
    };
    let mut ev = Vec::new();
    for _ in 0..(tuning::SUPPLY_HOVER_SECONDS as i32 + 1) {
        ev.extend(c.tick(1.0, &hover, &[]));
    }
    assert!(ev.contains(&CampaignEvent::Restocked { aaa: 0 }), "{ev:?}");
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { player: P0, .. })));
    assert!(c.supply_requests.is_empty());
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
    let Some(CampaignEvent::SortieFinished { record, .. }) =
        ev.iter().find(|e| matches!(e, CampaignEvent::SortieFinished { .. }))
    else {
        panic!()
    };
    assert_eq!(record.result, SortieResult::Success);
}

#[test]
fn a_resupply_for_a_lost_unit_is_called_off() {
    let (mut c, mut view, at) = battery_view();
    request(&mut c, at);
    c.tick(1.0, &view, &[]);
    assert!(c.board.iter().any(|o| o.kind == MissionKind::Resupply));
    view.units[0].alive = false;
    c.tick(1.0, &view, &[]);
    c.tick(tuning::BOARD_REFRESH, &view, &[]);
    assert!(c.supply_requests.is_empty());
    assert!(!c.board.iter().any(|o| o.kind == MissionKind::Resupply));
}

#[test]
fn a_unit_out_of_stock_orders_its_resupply_once() {
    let (mut c, view, at) = battery_view();
    let ev = c.order_resupply(0, at.0, at.1, DefenceKind::Patriot);
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("out of missiles")))
    );
    assert_eq!(c.supply_requests[0].by, None);
    assert!(c.order_resupply(0, at.0, at.1, DefenceKind::Patriot).is_empty());
    // A player's request for it is the same one.
    assert!(
        c.apply(
            P0,
            Command::RequestResupply { aaa: 0, x: at.0, y: at.1, kind: DefenceKind::Patriot }
        )
        .is_err()
    );
    c.tick(1.0, &view, &[]);
    assert_eq!(c.board.iter().filter(|o| o.kind == MissionKind::Resupply).count(), 1);
}

/// The nearest spot to Ramstein where a new site may go.
fn deploy_spot(c: &CampaignState, kind: DefenceKind, aaa: &[GroundView]) -> (i32, i32) {
    let p = &c.places[place_named(c, "Ramstein") as usize];
    (1..40)
        .flat_map(|r| (0..16).map(move |k| (r, k)))
        .map(|(r, k)| {
            let t = k as f64 / 16.0 * std::f64::consts::TAU;
            (p.x + (t.cos() * r as f64 * 32.0) as i32, p.y + (t.sin() * r as f64 * 32.0) as i32)
        })
        .find(|&(x, y)| c.deploy_refusal(x, y, kind, aaa).is_none())
        .expect("a free spot")
}

fn designate(c: &mut CampaignState, (x, y): (i32, i32), kind: DefenceKind) -> Result<u32, String> {
    c.apply(P0, Command::DesignateSite { x, y, kind }).map_err(|t| t.en())?;
    Ok(c.deployments.last().unwrap().id)
}

fn landed_at(x: i32, y: i32) -> WorldView {
    WorldView {
        players: vec![PlayerPos { id: P0, x, y, airborne: false, landed: true, hover_over: None }],
        ..Default::default()
    }
}

fn flying_at(x: i32, y: i32) -> WorldView {
    WorldView {
        players: vec![PlayerPos { id: P0, x, y, airborne: true, landed: false, hover_over: None }],
        ..Default::default()
    }
}

#[test]
fn new_sites_keep_clear_of_places_units_and_the_enemy() {
    let c = campaign("central_europe", 3);
    let ramstein = &c.places[place_named(&c, "Ramstein") as usize];
    let why = c.deploy_refusal(ramstein.x, ramstein.y, DefenceKind::Gepard, &[]).unwrap();
    assert!(why.contains("Too close"), "{why}");
    let enemy = c.places.iter().find(|p| p.owner == Side::Red).unwrap();
    let off = (enemy.x + 0x100, enemy.y + 0x100);
    let why = c.deploy_refusal(off.0, off.1, DefenceKind::Gepard, &[]).unwrap();
    assert!(why.contains("friendly territory") || why.contains("Too close"), "{why}");
    let at = deploy_spot(&c, DefenceKind::Patriot, &[]);
    let gun = [GroundView::gun(at.0 + 4, at.1, Side::Blue, true)];
    assert!(c.deploy_refusal(at.0, at.1, DefenceKind::Patriot, &gun).unwrap().contains("units"));
    // A wreck is no unit.
    let wreck = [GroundView { alive: false, ..gun[0] }];
    assert!(c.deploy_refusal(at.0, at.1, DefenceKind::Patriot, &wreck).is_none());
}

#[test]
fn eras_without_gepard_and_patriot_build_m163s_and_hawks() {
    let mut c = campaign("central_europe", 3);
    let mut roster = stealth_mission::eras::Roster::default();
    roster.blue.air_defence = vec!["M163".into(), "Hawk".into(), "Manpads".into()];
    c.roster = Some(roster.clone());
    for (kind, label) in
        [(DefenceKind::Gepard, "M163 near"), (DefenceKind::Patriot, "Hawk battery near")]
    {
        assert!(c.fields(Side::Blue, kind) && c.stands_in(Side::Blue, kind), "{kind:?}");
        let at = deploy_spot(&c, kind, &[]);
        designate(&mut c, at, kind).unwrap();
        let d = c.deployments.last().unwrap();
        assert!(d.stand_in && d.label().en().starts_with(label), "{}", d.label().en());
    }
    // Without them either: no site.
    roster.blue.air_defence = vec!["Manpads".into()];
    c.roster = Some(roster.clone());
    assert!(!c.fields(Side::Blue, DefenceKind::Gepard));
    // With the Gepard: a Gepard.
    roster.blue.air_defence = vec!["Gepard".into(), "M163".into()];
    c.roster = Some(roster);
    assert!(
        c.fields(Side::Blue, DefenceKind::Gepard) && !c.stands_in(Side::Blue, DefenceKind::Gepard)
    );
}

#[test]
fn only_three_sites_wait_for_cargo_at_once() {
    let mut c = campaign("central_europe", 3);
    for _ in 0..tuning::DEPLOY_OPEN_MAX {
        let at = deploy_spot(&c, DefenceKind::Gepard, &[]);
        designate(&mut c, at, DefenceKind::Gepard).unwrap();
    }
    let p = &c.places[place_named(&c, "Ramstein") as usize];
    let why = c.deploy_refusal(p.x + 0x400, p.y + 0x400, DefenceKind::Gepard, &[]).unwrap();
    assert!(why.contains("waiting"), "{why}");
}

#[test]
fn a_gepard_site_is_built_by_one_load_of_cargo() {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Gepard, &[]);
    let id = designate(&mut c, at, DefenceKind::Gepard).unwrap();
    // Not twice in one place.
    assert!(designate(&mut c, at, DefenceKind::Gepard).is_err());
    c.tick(1.0, &WorldView::default(), &[]);
    let offers: Vec<_> = c.board.iter().filter(|o| o.kind == MissionKind::Logistics).collect();
    assert_eq!(offers.len(), 1);
    let offer = offers[0].clone();
    assert_eq!((offer.x, offer.y), at);
    assert_eq!(c.site(offer.base).unwrap().kind, SiteKind::Airfield);
    let take = |a| take_offer(offer.id, None, a);
    assert!(c.apply(P0, take(Aircraft::F16)).is_err());
    c.apply(P0, take(Aircraft::UH60)).unwrap();
    // Landed at the pad without the cargo: nothing.
    let mut ev = Vec::new();
    for _ in 0..30 {
        ev.extend(c.tick(1.0, &landed_at(at.0, at.1), &[]));
    }
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::SiteBuilt { .. })));
    // Hooked at the base, set down by the pad.
    let base = c.site(offer.base).unwrap();
    let over_base = flying_at(base.x, base.y);
    let far = flying_at(base.x + 0x200, base.y);
    assert_eq!(c.hook_refusal(P0, id, 0, &far).unwrap(), "Too far from the cargo");
    assert_eq!(c.hook_refusal(P0, id, 0, &over_base), None);
    c.apply(P0, Command::HookCrate { id, leg: 0 }).unwrap();
    assert_eq!(c.deployment(id).unwrap().crate_state(0), CrateState::Carried(P0));
    c.tick(1.0, &over_base, &[]);
    assert!(c.hook_refusal(P0, id, 0, &over_base).is_some());
    let drop = |east| Command::DropCrate { id, leg: 0, east, north: 3.0, heading: 0.0 };
    assert!(c.apply(P0, drop(400.0)).is_err());
    ev.extend(c.apply(P0, drop(5.0)).unwrap());
    ev.extend(c.tick(1.0, &flying_at(at.0, at.1), &[]));
    let unit = (at.0, at.1 - tuning::DEPLOY_UNIT_OFFSET);
    assert!(
        ev.contains(&CampaignEvent::SiteBuilt {
            id,
            x: unit.0,
            y: unit.1,
            kind: DefenceKind::Gepard
        }),
        "{ev:?}"
    );
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { player: P0, .. })));
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(!c.board.iter().any(|o| o.kind == MissionKind::Logistics));
    // It stands, then it is destroyed: the site is gone.
    let mut gun = WorldView {
        units: vec![GroundView::gun(unit.0, unit.1, Side::Blue, true)],
        ..Default::default()
    };
    c.tick(1.0, &gun, &[]);
    assert!(c.deployment(id).is_some_and(|d| d.built && d.seen));
    gun.units[0].alive = false;
    c.tick(1.0, &gun, &[]);
    assert!(c.deployments.is_empty());
}

#[test]
fn a_drone_command_center_takes_one_load() {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Drones, &[]);
    let id = designate(&mut c, at, DefenceKind::Drones).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let offers: Vec<_> = c.board.iter().filter(|o| o.kind == MissionKind::Logistics).collect();
    assert_eq!(offers.len(), 1);
    assert!(offers[0].title.starts_with("Drones 1/1"), "{}", offers[0].title);
    assert!(c.deployment(id).unwrap().title().starts_with("Drone command center near"));
}

#[test]
fn a_nasams_site_takes_two_loads() {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Nasams, &[]);
    let id = designate(&mut c, at, DefenceKind::Nasams).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let offers: Vec<_> = c.board.iter().filter(|o| o.kind == MissionKind::Logistics).collect();
    assert_eq!(offers.len(), 2);
    assert!(offers[0].title.starts_with("NASAMS 1/2"), "{}", offers[0].title);
    assert!(c.deployment(id).unwrap().title().starts_with("NASAMS site near"));
    let s = DefenceStock {
        x: 1,
        y: 2,
        kind: DefenceKind::Nasams,
        stock: 9,
        stock2: 0,
        stock3: 0,
        stock4: 0,
    };
    let back: DefenceStock = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

#[test]
fn saves_from_before_the_drones_say_patriot() {
    let old = r#"{"x":1,"y":2,"patriot":true,"stock":5}"#;
    let s: DefenceStock = serde_json::from_str(old).unwrap();
    assert_eq!(
        (s.kind, s.stock, s.stock2, s.stock3, s.stock4),
        (DefenceKind::Patriot, 5, 0, -1, -1)
    );
    let old = r#"{"x":1,"y":2,"patriot":false,"stock":5}"#;
    assert_eq!(serde_json::from_str::<DefenceStock>(old).unwrap().kind, DefenceKind::Gepard);
    let new = DefenceStock {
        x: 1,
        y: 2,
        kind: DefenceKind::Drones,
        stock: 3,
        stock2: 7,
        stock3: 2,
        stock4: 1,
    };
    let back: DefenceStock = serde_json::from_str(&serde_json::to_string(&new).unwrap()).unwrap();
    assert_eq!(back, new);
}

#[test]
fn a_patriot_site_takes_three_loads_and_the_ai_brings_the_untaken_ones() {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Patriot, &[]);
    let id = designate(&mut c, at, DefenceKind::Patriot).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.board.iter().filter(|o| o.kind == MissionKind::Logistics).count(), 3);
    let mut built = false;
    for n in 1..=3 {
        let ev = c.tick(tuning::DEPLOY_AI_WAIT + 1.0, &WorldView::default(), &[]);
        let Some(&CampaignEvent::CargoLaunched { tag, x, y, .. }) =
            ev.iter().find(|e| matches!(e, CampaignEvent::CargoLaunched { .. }))
        else {
            panic!("no cargo helicopter: {ev:?}")
        };
        assert_eq!((x, y), at);
        assert_eq!(c.board.iter().filter(|o| o.kind == MissionKind::Logistics).count(), 3 - n);
        let ev = c.tick(1.0, &WorldView::default(), &[Report::SupplyDelivered { tag }]);
        assert_eq!(c.deployment(id).unwrap().delivered.len(), n);
        built = ev
            .iter()
            .any(|e| matches!(e, CampaignEvent::SiteBuilt { kind: DefenceKind::Patriot, .. }));
        assert_eq!(built, n == 3);
    }
    assert!(built);
}

#[test]
fn a_site_not_supplied_in_a_day_loses_its_helipad() {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Patriot, &[]);
    designate(&mut c, at, DefenceKind::Patriot).unwrap();
    // Lost cargo helicopters don't bring it: the loads stay open.
    let mut t = 0.0;
    while t < tuning::DEPLOY_TIMEOUT - 3600.0 {
        let ev = c.tick(600.0, &WorldView::default(), &[]);
        let lost: Vec<Report> = ev
            .iter()
            .filter_map(|e| match *e {
                CampaignEvent::CargoLaunched { tag, .. } => {
                    Some(Report::FlightDestroyed { tag, side: Side::Blue, x: 0, y: 0, by: None })
                }
                _ => None,
            })
            .collect();
        c.tick(1.0, &WorldView::default(), &lost);
        t += 601.0;
    }
    assert_eq!(c.deployments.len(), 1);
    let ev = c.tick(3600.0, &WorldView::default(), &[]);
    assert!(c.deployments.is_empty());
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("helipad"))));
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(!c.board.iter().any(|o| o.kind == MissionKind::Logistics));
}

#[test]
fn deployments_save_and_load() {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Gepard, &[]);
    designate(&mut c, at, DefenceKind::Gepard).unwrap();
    let json = serde_json::to_string(&c).unwrap();
    let back: CampaignState = serde_json::from_str(&json).unwrap();
    assert_eq!(back.deployments, c.deployments);
}

/// A Patriot site on the board with P0 on its first load's sortie, over the crates' base.
fn patriot_sortie() -> (CampaignState, u32, WorldView) {
    let mut c = campaign("central_europe", 3);
    let at = deploy_spot(&c, DefenceKind::Patriot, &[]);
    let id = designate(&mut c, at, DefenceKind::Patriot).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let offer = c.board.iter().find(|o| o.kind == MissionKind::Logistics).unwrap().clone();
    c.apply(P0, take_offer(offer.id, None, Aircraft::UH60)).unwrap();
    let b = c.site(c.deployment(id).unwrap().base.unwrap()).unwrap();
    let view = flying_at(b.x, b.y);
    (c, id, view)
}

#[test]
fn a_crate_in_the_air_is_back_at_its_base_after_a_reload_and_set_down_ones_stay() {
    let (mut c, id, view) = patriot_sortie();
    assert_eq!(c.deployment(id).unwrap().crates, vec![CrateState::AtBase; 3]);
    c.apply(P0, Command::HookCrate { id, leg: 1 }).unwrap();
    c.apply(P0, Command::DropCrate { id, leg: 1, east: 4.0, north: -6.0, heading: 1.0 }).unwrap();
    // Not his sortie's load, but it is in.
    assert_eq!(c.deployment(id).unwrap().delivered, vec![1]);
    c.apply(P0, Command::HookCrate { id, leg: 2 }).unwrap();
    // Taken: not on the board, and no AI helicopter brings it.
    c.tick(tuning::BOARD_REFRESH, &view, &[]);
    let legs: Vec<_> = c
        .board
        .iter()
        .filter_map(|o| match o.objective {
            Objective::Logistics { leg, .. } => Some(leg),
            _ => None,
        })
        .collect();
    assert_eq!(legs, vec![0]);
    let ev = c.tick(tuning::DEPLOY_AI_WAIT + 1.0, &view, &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::CargoLaunched { .. })), "{ev:?}");
    let json = serde_json::to_string(&c).unwrap();
    let mut back: CampaignState = serde_json::from_str(&json).unwrap();
    back.after_load();
    let d = back.deployment(id).unwrap();
    assert_eq!(
        d.crates,
        vec![
            CrateState::AtBase,
            CrateState::Delivered { east: 4.0, north: -6.0, heading: 1.0 },
            CrateState::AtBase
        ]
    );
}

#[test]
fn a_crate_goes_back_when_its_helicopter_is_gone() {
    let (mut c, id, view) = patriot_sortie();
    c.apply(P0, Command::HookCrate { id, leg: 0 }).unwrap();
    c.tick(1.0, &view, &[]);
    assert_eq!(c.deployment(id).unwrap().crate_state(0), CrateState::Carried(P0));
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.deployment(id).unwrap().crate_state(0), CrateState::AtBase);
}

#[test]
fn the_last_crate_builds_the_site_and_its_crates_go() {
    let (mut c, id, _) = patriot_sortie();
    let mut ev = Vec::new();
    for leg in 0..3 {
        c.apply(P0, Command::HookCrate { id, leg }).unwrap();
        let drop = Command::DropCrate { id, leg, east: leg as f32 * 5.0, north: 0.0, heading: 0.0 };
        ev.extend(c.apply(P0, drop).unwrap());
    }
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::SiteBuilt { kind: DefenceKind::Patriot, .. }))
    );
    let d = c.deployment(id).unwrap();
    assert!(d.built && d.crates.is_empty());
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { player: P0, .. })));
}

#[test]
fn a_fast_tracked_site_is_built_for_materiel_and_its_helicopters_fly_home() {
    let (mut c, id, _) = patriot_sortie();
    // One load in by the player, one on its way by AI helicopter.
    c.apply(P0, Command::HookCrate { id, leg: 0 }).unwrap();
    c.apply(P0, Command::DropCrate { id, leg: 0, east: 0.0, north: 0.0, heading: 0.0 }).unwrap();
    let ev = c.tick(tuning::DEPLOY_AI_WAIT + 1.0, &WorldView::default(), &[]);
    let Some(&CampaignEvent::CargoLaunched { tag, .. }) =
        ev.iter().find(|e| matches!(e, CampaignEvent::CargoLaunched { .. }))
    else {
        panic!("no cargo helicopter: {ev:?}")
    };
    let cost = fast_track_cost(c.deployment(id).unwrap());
    assert_eq!(cost, 2.0 * tuning::DEPLOY_FAST_TRACK_COST);
    // Not enough materiel: nothing happens.
    c.blue.materiel = cost - 1.0;
    assert!(c.apply(P0, Command::FastTrackSite { id }).is_err());
    assert!(!c.deployment(id).unwrap().built);
    c.blue.materiel = cost + 5.0;
    let ev = c.apply(P0, Command::FastTrackSite { id }).unwrap();
    assert_eq!(c.blue.materiel, 5.0);
    assert!(ev.contains(&CampaignEvent::Recall { tag }));
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::SiteBuilt { kind: DefenceKind::Patriot, .. }))
    );
    let d = c.deployment(id).unwrap();
    assert!(d.built && d.ai.is_empty() && d.crates.is_empty());
    // Its loads leave the board.
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let load =
        |o: &MissionOffer| matches!(o.objective, Objective::Logistics { site, .. } if site == id);
    assert!(!c.board.iter().any(load));
    // Built already: not again.
    assert!(c.apply(P0, Command::FastTrackSite { id }).is_err());
}

#[test]
fn a_save_from_before_the_crates_places_them() {
    let (mut c, id, _) = patriot_sortie();
    let ev = c.tick(tuning::DEPLOY_AI_WAIT + 1.0, &WorldView::default(), &[]);
    let Some(&CampaignEvent::CargoLaunched { tag, .. }) =
        ev.iter().find(|e| matches!(e, CampaignEvent::CargoLaunched { .. }))
    else {
        panic!("no cargo helicopter: {ev:?}")
    };
    c.tick(1.0, &WorldView::default(), &[Report::SupplyDelivered { tag }]);
    let leg = c.deployment(id).unwrap().delivered[0];
    let d = c.deployments.iter_mut().find(|d| d.id == id).unwrap();
    d.crates.clear();
    d.base = None;
    c.after_load();
    let d = c.deployment(id).unwrap();
    assert!(d.base.is_some());
    assert_eq!(d.crates.len(), 3);
    assert_eq!(d.crates[leg as usize], crate_slot(leg));
}

/// Convoy routes in every theater: from every place to the enemy places in reach, never over
/// mountains or wide water (checked every 100 m), and each theater with some. `GROUND_PGM=<dir>`
/// writes each theater's grid (black blocked, grey fords, white land).
#[test]
fn convoy_routes_stay_on_passable_ground() {
    let codes = [
        "libya",
        "persian_gulf",
        "north_cape",
        "central_europe",
        "vietnam",
        "middle_east",
        "desert_storm",
        "cuba",
        "korea",
        "ukraine",
        "gulf_of_finland",
        "suwalki",
    ];
    for (index, code) in codes.iter().enumerate() {
        let c = campaign_on_terrain(code, index);
        let t0 = std::time::Instant::now();
        let g = c.terrain.ground().expect("grid");
        let built = t0.elapsed();
        if let Ok(dir) = std::env::var("GROUND_PGM") {
            let d = ground::DIM;
            let mut out = format!("P5 {d} {d} 255\n").into_bytes();
            for r in 0..d as i32 {
                for col in 0..d as i32 {
                    let (x, y) = (col * ground::CELL + 8, r * ground::CELL + 8);
                    out.push(if g.dry(x, y) {
                        255
                    } else if g.passable(x, y) {
                        128
                    } else {
                        0
                    });
                }
            }
            std::fs::write(format!("{dir}/{code}.pgm"), out).unwrap();
        }
        let (mut pairs, mut routes) = (0, 0);
        let t1 = std::time::Instant::now();
        for a in &c.places {
            for b in &c.places {
                if a.owner == b.owner || a.owner == Side::Neutral || b.owner == Side::Neutral {
                    continue;
                }
                if dist(a.x - b.x, a.y - b.y) > tuning::CONVOY_MAX_ROUTE {
                    continue;
                }
                pairs += 1;
                let Some(r) = g.route((a.x, a.y), (b.x, b.y), tuning::CONVOY_MAX_ROUTE) else {
                    continue;
                };
                routes += 1;
                for w in r.windows(2) {
                    let n = (dist(w[1].0 - w[0].0, w[1].1 - w[0].1) / 6).max(1);
                    // The ends are the places' centres (a town may stand on a hill).
                    let inner = r.len() > 2 || n > 2;
                    for k in 0..=n {
                        let (x, y) = (
                            w[0].0 + (w[1].0 - w[0].0) * k / n,
                            w[0].1 + (w[1].1 - w[0].1) * k / n,
                        );
                        let end = (w[0] == r[0] && k * 6 < 0x60)
                            || (w[1] == *r.last().unwrap() && (n - k) * 6 < 0x60);
                        if inner && !end {
                            assert!(
                                g.passable(x, y),
                                "{code}: {} to {} crosses ({x}, {y})",
                                a.name,
                                b.name
                            );
                        }
                    }
                }
            }
        }
        eprintln!(
            "{code}: grid {built:?}, {routes} of {pairs} pairs in reach have a route ({:?})",
            t1.elapsed()
        );
    }
}

/// A Ukraine campaign that has just launched both sides' convoys: the blue one.
fn launched() -> (CampaignState, usize) {
    let mut c = campaign_on_terrain("ukraine", 9);
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    let n = ev.iter().filter(|e| matches!(e, CampaignEvent::ConvoyLaunched { .. })).count();
    assert_eq!(n, 2, "{ev:?}");
    // Not another while these are on their way.
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::ConvoyLaunched { .. })));
    let k = c.convoys.iter().position(|v| v.side == Side::Blue).unwrap();
    (c, k)
}

/// The blue convoy at its target with these vehicles, and the place's garrison alive or not.
fn at_target(c: &CampaignState, k: usize, units: &[ConvoyUnit], garrison: bool) -> WorldView {
    let v = &c.convoys[k];
    let p = &c.places[v.place as usize];
    let mut view = WorldView::default();
    for &u in units {
        let mut g = GroundView::gun(p.x + 40, p.y, Side::Blue, true);
        g.vehicle = Some(u);
        g.convoy = v.id;
        view.units.push(g);
    }
    let mut g = GroundView::gun(p.x - 30, p.y, Side::Red, garrison);
    g.vehicle = Some(ConvoyUnit::Tank);
    view.units.push(g);
    view
}

#[test]
fn a_convoy_with_troops_takes_a_place_without_a_garrison() {
    let (mut c, k) = launched();
    let place = c.convoys[k].place;
    assert!(c.convoys[k].route.len() >= 2);
    let view = at_target(&c, k, &[ConvoyUnit::Tank, ConvoyUnit::Carrier], true);
    c.tick(1.0, &view, &[]);
    assert_eq!(c.places[place as usize].owner, Side::Red, "the garrison holds");
    let view = at_target(&c, k, &[ConvoyUnit::Tank, ConvoyUnit::Carrier], false);
    let ev = c.tick(1.0, &view, &[]);
    assert_eq!(c.places[place as usize].owner, Side::Blue);
    assert_eq!(c.convoys[k].state, ConvoyState::Captured);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::PlaceCaptured { .. })));
    assert!(
        ev.iter().any(|e| matches!(*e, CampaignEvent::ConvoyEnded { id } if id == c.convoys[k].id))
    );
}

#[test]
fn a_convoy_without_troops_calls_for_helicopters() {
    let (mut c, k) = launched();
    let place = c.convoys[k].place;
    let view = at_target(&c, k, &[ConvoyUnit::Tank, ConvoyUnit::Escort], false);
    c.tick(1.0, &view, &[]);
    assert_eq!(c.places[place as usize].owner, Side::Red);
    assert!(
        c.insertions.iter().any(|i| i.place == place && i.side == Side::Blue),
        "{:?} {:?}",
        c.convoys[k].state,
        c.log.last()
    );
    assert_eq!(c.convoys[k].state, ConvoyState::Captured);
}

#[test]
fn a_destroyed_convoy_fails_and_the_next_one_comes() {
    let (mut c, k) = launched();
    let view = at_target(&c, k, &[], true);
    let mut view2 = view.clone();
    let mut dead = GroundView::gun(0, 0, Side::Blue, false);
    dead.vehicle = Some(ConvoyUnit::Tank);
    dead.convoy = c.convoys[k].id;
    view2.units.push(dead);
    c.tick(1.0, &view2, &[]);
    assert_eq!(c.convoys[k].state, ConvoyState::Failed);
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ConvoyLaunched { side: Side::Blue, .. })));
}

/// No convoy where no enemy place can be driven to: Cuba's are over the sea.
#[test]
fn no_convoy_over_the_sea() {
    let mut c = campaign_on_terrain("cuba", 7);
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::ConvoyLaunched { .. })));
    assert!(c.convoys.is_empty());
}

#[test]
fn a_convoy_resumes_from_where_it_was() {
    let (mut c, k) = launched();
    let r = c.convoys[k].route.clone();
    let mid = ((r[0].0 + r[1].0) / 2, (r[0].1 + r[1].1) / 2);
    c.convoys[k].at = mid;
    let left = c.convoys[k].route_left();
    assert_eq!(left[0], mid);
    assert_eq!(left[1..], r[1..]);
    let json = serde_json::to_string(&c).unwrap();
    let back: CampaignState = serde_json::from_str(&json).unwrap();
    assert_eq!(back.convoys, c.convoys);
}

/// The board asks to stop the enemy's column and to clear the way for ours.
#[test]
fn the_board_offers_cas_for_the_columns() {
    let (mut c, k) = launched();
    let red = c.convoys.iter().find(|v| v.side == Side::Red).unwrap().id;
    let mut view = at_target(&c, k, &[ConvoyUnit::Tank, ConvoyUnit::Carrier], true);
    let mut enemy = GroundView::gun(1000, 1000, Side::Red, true);
    enemy.vehicle = Some(ConvoyUnit::Tank);
    enemy.convoy = red;
    view.units.push(enemy);
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    let armour = c.board.iter().find(|o| matches!(o.objective, Objective::Armour { .. }));
    let support = c.board.iter().find(|o| matches!(o.objective, Objective::Support { .. }));
    let Some(Objective::Armour { convoy, aaa }) = armour.map(|o| o.objective.clone()) else {
        panic!("{:?}", c.board)
    };
    assert_eq!((convoy, aaa), (red, vec![3]));
    let Some(Objective::Support { aaa, .. }) = support.map(|o| o.objective.clone()) else {
        panic!("{:?}", c.board)
    };
    assert_eq!(aaa, vec![2], "the garrison's tank");
    assert!(armour.unwrap().kind == MissionKind::Cas && support.unwrap().kind == MissionKind::Cas);
}

#[test]
fn sorties_get_unique_callsigns_by_mission() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (b, d, e) = (PlayerId(1), PlayerId(2), PlayerId(3));
    for name in ["Bravo", "Delta", "Echo"] {
        c.join(name, 4, |_| false);
    }
    let offers: Vec<u32> = c
        .board
        .iter()
        .filter(|o| !o.kind.ai_flown() && o.kind.flyable_by(Aircraft::F16))
        .map(|o| o.id)
        .collect();
    assert!(offers.len() >= 2, "two missions");
    let fly = |c: &mut CampaignState, p: PlayerId, offer: u32| {
        let cmd = take_offer(offer, None, Aircraft::F16);
        c.apply(p, cmd).unwrap();
        let s = c.sortie(p).unwrap();
        (s.flight, s.position)
    };
    assert_eq!(fly(&mut c, P0, offers[0]), (1, 1));
    // The same mission: the same flight, the next position.
    assert_eq!(fly(&mut c, b, offers[0]), (1, 2));
    // Another mission: a flight of its own.
    assert_eq!(fly(&mut c, d, offers[1]), (2, 1));
    // The first one home, his position is free again; flight 1 stays with the mission.
    c.apply(P0, Command::EndSortie { end: SortieEnd::Aborted }).unwrap();
    assert_eq!(fly(&mut c, e, offers[0]), (1, 1));
}

#[test]
fn the_crew_sets_the_enemys_pace() {
    // Up to eight players the enemy keeps its tempo; beyond, it follows the crew.
    for n in [1.0, 2.0, 4.0, 8.0] {
        assert_eq!(crew_scale(n), 1.0, "{n} players");
    }
    assert!((crew_scale(12.0) - 1.5).abs() < 1e-9);
    assert!((crew_scale(16.0) - 2.0).abs() < 1e-9);
    assert_eq!(crew_scale(64.0), tuning::CREW_SCALE_MAX);
    let mut c = campaign("central_europe", 3);
    assert_eq!(c.pace(), 1.0);
    // Four players: the count rises one player per CREW_RISE; more offers, the same enemy.
    c.set_crew(4);
    c.tick(tuning::CREW_RISE, &WorldView::default(), &[]);
    assert!((c.crew.level - 2.0).abs() < 1e-9);
    c.tick(2.0 * tuning::CREW_RISE, &WorldView::default(), &[]);
    assert_eq!(c.crew.level, 4.0);
    assert_eq!(c.pace(), 1.0);
    assert_eq!(c.board_size(), tuning::BOARD_SIZE + 3 * tuning::CREW_OFFERS);
    // Sixteen: twice the tempo.
    c.set_crew(16);
    c.tick(12.0 * tuning::CREW_RISE, &WorldView::default(), &[]);
    assert_eq!(c.pace(), 2.0);
    // One drops out for a minute: the pace hardly moves.
    c.set_crew(15);
    c.tick(60.0, &WorldView::default(), &[]);
    assert!(c.crew.level > 15.8);
    // Saved with the campaign; an older save plays as one player.
    let d: CampaignState = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(d.crew, c.crew);
    let mut v = serde_json::to_value(&c).unwrap();
    v.as_object_mut().unwrap().remove("crew");
    v["setup"].as_object_mut().unwrap().remove("crew_scaling");
    let d: CampaignState = serde_json::from_value(v).unwrap();
    assert_eq!((d.crew, d.pace()), (Crew::default(), 1.0));
    // Off: the same war for any crew.
    c.setup.crew_scaling = false;
    assert_eq!((c.pace(), c.board_size()), (1.0, tuning::BOARD_SIZE));
}

#[test]
fn more_players_draw_more_enemy_patrols() {
    let patrols = |players: usize| {
        let mut c = campaign("central_europe", 3);
        c.set_crew(players);
        // The fighters stay up.
        for _ in 0..60 {
            let flights =
                c.patrols.iter().map(|p| FlightView { x: 0, y: 0, side: p.1, tag: p.0 }).collect();
            c.tick(60.0, &WorldView { flights, ..Default::default() }, &[]);
        }
        c.patrols.iter().filter(|p| p.1 == Side::Red).count()
    };
    let (one, four, sixteen) = (patrols(1), patrols(4), patrols(16));
    assert_eq!(four, one, "four players meet the enemy as one does");
    assert!(sixteen >= one + 2, "{one} patrols alone, {sixteen} for sixteen");
    // Sixteen: a pace of 2, one step of 2 more.
    let mut c = campaign("central_europe", 3);
    let roe = 1;
    assert_eq!(c.patrol_cap(), tuning::PATROLS + roe);
    c.set_crew(16);
    c.tick(15.0 * tuning::CREW_RISE, &WorldView::default(), &[]);
    assert_eq!(c.patrol_cap(), tuning::PATROLS + roe + 2);
}

#[test]
fn repair_crews_work_on_a_few_sites_at_a_time_and_slower_each_time() {
    let mut c = campaign("central_europe", 3);
    let crews = c.repair_crews(Side::Red);
    assert!((1..=tuning::REPAIR_CREWS_MAX).contains(&crews));
    // More SAM sites destroyed than the enemy has crews: the rest wait.
    let sams: Vec<ObjectId> = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Sam && s.alive() && c.owner(s.object) == Some(Side::Red))
        .map(|s| s.object)
        .take(crews + 2)
        .collect();
    assert_eq!(sams.len(), crews + 2);
    let hit: Vec<Report> =
        sams.iter().map(|&object| Report::ObjectDestroyed { object, by: Some(P0) }).collect();
    c.red.materiel = tuning::MATERIEL_MAX;
    c.tick(1.0, &WorldView::default(), &hit);
    let at_work = |c: &CampaignState| c.sites.iter().filter(|s| s.repair_from.is_some()).count();
    assert_eq!(at_work(&c), crews);
    let ev = c.tick(tuning::REPAIR_SITE, &WorldView::default(), &[]);
    let repaired = ev.iter().filter(|e| matches!(e, CampaignEvent::Repaired { .. })).count();
    assert_eq!(repaired, crews);
    // The next ones are under way now.
    assert_eq!(at_work(&c), 2.min(crews));
    // A site destroyed again soon after its repair takes longer.
    let again = sams.iter().copied().find(|&o| c.site(o).unwrap().alive()).unwrap();
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: again, by: None }]);
    let s = c.site(again).unwrap();
    assert_eq!(s.hits, 2);
    assert_eq!(s.repair_time(), tuning::REPAIR_SITE * tuning::REPAIR_SLOWDOWN);
}

#[test]
fn the_awacs_sends_patrols_at_each_player_in_turn() {
    let mut c = campaign("central_europe", 3);
    c.tick(tuning::AWACS_EVERY + 1.0, &WorldView::default(), &[]);
    assert!(c.awacs.is_some());
    let at = |id, x, y| PlayerPos {
        id: PlayerId(id),
        x,
        y,
        airborne: true,
        landed: false,
        hover_over: None,
    };
    let players = vec![at(0, 0x4000, 0x4000), at(1, 0x5000, 0x3000)];
    c.patrols.clear();
    let mut goals = Vec::new();
    for _ in 0..30 {
        // Fighters to spare (none ever land here).
        c.red.fighters = 30;
        c.red.materiel = tuning::MATERIEL_MAX;
        // No raids (their escorts patrol too); the patrols stay up.
        c.raids.clear();
        c.raid_at = c.clock;
        let flights =
            c.patrols.iter().map(|p| FlightView { x: 0, y: 0, side: p.1, tag: p.0 }).collect();
        let view = WorldView { players: players.clone(), flights, ..Default::default() };
        for e in c.tick(60.0, &view, &[]) {
            if let CampaignEvent::LaunchFighters { side: Side::Red, x, y, .. } = e {
                goals.push((x, y));
            }
        }
    }
    for p in &players {
        assert!(goals.contains(&(p.x, p.y)), "no patrol at {:?}: {goals:?}", (p.x, p.y));
    }
}

#[test]
fn enemy_patrols_guard_the_place_the_players_strike() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let sam = c
        .sites
        .iter()
        .find(|s| {
            s.kind == SiteKind::Sam
                && s.alive()
                && s.place.is_some()
                && c.owner(s.object) == Some(Side::Red)
        })
        .unwrap();
    let (object, place) = (sam.object, sam.place.unwrap());
    let (px, py) = (c.places[place as usize].x, c.places[place as usize].y);
    c.red.fighters = 30;
    c.raid_at = f64::MAX;
    c.patrol_at = f64::MIN;
    let ev =
        c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object, by: Some(P0) }]);
    let goal = ev.iter().find_map(|e| match e {
        CampaignEvent::LaunchFighters { side: Side::Red, x, y, .. } => Some((*x, *y)),
        _ => None,
    });
    assert_eq!(goal, Some((px, py)));
    // Long after, the patrols go back to the front.
    c.tick(tuning::PRESSURE_MEMORY, &WorldView::default(), &[]);
    assert!(c.places[place as usize].struck_at.is_some());
    c.patrols.clear();
    c.patrol_at = f64::MIN;
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    let goal = ev.iter().find_map(|e| match e {
        CampaignEvent::LaunchFighters { side: Side::Red, x, y, .. } => Some((*x, *y)),
        _ => None,
    });
    assert!(goal.is_some_and(|g| g != (px, py)), "{goal:?}");
}

/// Player `p` airborne at (x, y).
fn up_at(p: PlayerId, x: i32, y: i32) -> PlayerPos {
    PlayerPos { id: p, x, y, airborne: true, landed: false, hover_over: None }
}

#[test]
fn a_struck_airfield_holds_back_the_enemys_raids_and_the_debrief_says_so() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, obj) = take(&mut c, P0, MissionKind::Strike);
    let Objective::Strike { airfield, .. } = obj else { unreachable!() };
    c.raid_at = f64::MIN / 2.0;
    c.tick(
        1.0,
        &WorldView::default(),
        &[Report::ObjectDestroyed { object: airfield, by: Some(P0) }],
    );
    // No raid for the delay, whatever its interval says.
    let every = c.offensive_paced(tuning::RAID_EVERY[1]);
    assert!(c.raid_at >= c.clock + tuning::STRUCK_AIRFIELD_DELAY - every - 2.0);
    let record = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert!(
        record.effects.iter().any(|e| e.contains("airfield out of action")),
        "{:?}",
        record.effects
    );
}

/// Closes enemy airfield `object` with `weapon`, then hits its runway as `more` says (weapon,
/// craters, mines).
fn bomb_runway(c: &mut CampaignState, object: ObjectId, weapon: u8, more: &[(u8, u16, u16)]) {
    let by = Some(P0);
    let hit = |weapon, closing, craters, mines| Report::RunwayHit {
        object,
        weapon,
        closing,
        craters,
        mines,
        by,
    };
    let mut r = vec![Report::ObjectDestroyed { object, by }];
    if weapon != 30 {
        r.push(hit(weapon, true, 0, 0));
    }
    r.extend(more.iter().map(|&(w, craters, mines)| hit(w, false, craters, mines)));
    c.tick(1.0, &WorldView::default(), &r);
}

#[test]
fn a_runway_takes_longer_to_repair_the_worse_it_was_bombed() {
    let mins = |weapon: u8, more: &[(u8, u16, u16)]| {
        let mut c = campaign("central_europe", 3);
        c.tick(1.0, &WorldView::default(), &[]);
        let (_, obj) = take(&mut c, P0, MissionKind::Strike);
        let Objective::Strike { airfield, .. } = obj else { unreachable!() };
        bomb_runway(&mut c, airfield, weapon, more);
        let t = c.site(airfield).unwrap().repair_time();
        // Back in action then, not before, and as good as new.
        c.tick(t - 60.0, &WorldView::default(), &[]);
        assert!(!c.site(airfield).unwrap().alive());
        c.tick(120.0, &WorldView::default(), &[]);
        let s = c.site(airfield).unwrap();
        assert!(s.alive() && s.damage == 0.0);
        // The debrief says how long, once.
        let record = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
        let said: Vec<_> =
            record.effects.iter().filter(|e| e.contains("airfield out of action")).collect();
        let m = (t / 60.0).round() as i32;
        assert!(said.len() == 1 && said[0].contains(&format!("{m} min or more")), "{said:?}");
        m
    };
    assert_eq!(mins(6, &[]), 60, "one Paveway");
    assert_eq!(mins(6, &[(6, 0, 0)]), 70);
    assert_eq!(mins(8, &[]), 75, "one Durandal");
    assert_eq!(mins(8, &[(8, 0, 0), (8, 0, 0)]), 125);
    assert_eq!(mins(30, &[(30, 27, 0)]), 101, "a JP233's craters");
    assert_eq!(mins(30, &[(30, 57, 425)]), 175, "both JP233s with their mines");
    assert_eq!(mins(8, &[(8, 0, 0); 9]), 180, "at most");
}

#[test]
fn a_badly_bombed_runway_costs_more_and_holds_the_raids_back_longer() {
    let run = |more: &[(u8, u16, u16)]| {
        let mut c = campaign("central_europe", 3);
        c.tick(1.0, &WorldView::default(), &[]);
        let (_, obj) = take(&mut c, P0, MissionKind::Strike);
        let Objective::Strike { airfield, .. } = obj else { unreachable!() };
        c.raid_at = f64::MIN / 2.0;
        bomb_runway(&mut c, airfield, 6, more);
        (c.raid_at - c.clock, c.site(airfield).unwrap().runway_damage())
    };
    let (light, heavy) = (run(&[]), run(&[(8, 0, 0); 9]));
    assert_eq!((light.1, heavy.1), (1.0, 3.0));
    assert!((heavy.0 - light.0 - 2.0 * tuning::STRUCK_AIRFIELD_DELAY).abs() < 1.0);
}

#[test]
fn more_hits_on_a_friendly_runway_change_nothing() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let object = c.bases(Side::Blue)[0];
    bomb_runway(&mut c, object, 8, &[(8, 0, 0), (30, 57, 260)]);
    let s = c.site(object).unwrap();
    assert!(!s.alive() && s.damage == 0.0);
}

#[test]
fn a_struck_city_holds_back_the_enemys_convoys_and_insertions() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    take(&mut c, P0, MissionKind::Strike);
    let object = c
        .sites
        .iter()
        .find(|s| s.kind == SiteKind::City && c.owner(s.object) == Some(Side::Red))
        .unwrap()
        .object;
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object, by: Some(P0) }]);
    let now = c.clock;
    let insert = tuning::ENEMY_INSERT_EVERY[1];
    let convoy = tuning::ENEMY_CONVOY_EVERY[1];
    assert!(c.enemy_insert_at >= now + tuning::STRUCK_CITY_DELAY - insert - 1.0);
    assert!(c.convoy_at[1] >= now + tuning::STRUCK_CITY_DELAY - convoy - 1.0);
    let s = c.sortie(P0).unwrap();
    assert!(s.progress.effects.iter().any(|e| e.contains("in ruins")), "{:?}", s.progress.effects);
}

#[test]
fn a_player_on_cap_keeps_enemy_raids_off_the_places_under_it() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, _) = take(&mut c, P0, MissionKind::Cap);
    // Over a friendly airfield: the enemy raids it no more.
    let (x, y) = c
        .places
        .iter()
        .find(|p| p.owner == Side::Blue && p.airfield.is_some())
        .map(|p| (p.x, p.y))
        .unwrap();
    c.slot_mut(P0).sortie.as_mut().unwrap().offer.objective = Objective::Cap { x, y };
    let view = WorldView { players: vec![up_at(P0, x, y)], ..Default::default() };
    c.tick(1.0, &view, &[]);
    let place = c.places.iter().position(|p| (p.x, p.y) == (x, y)).unwrap() as PlaceId;
    assert!(c.capped(place));
    let mut raided = 0;
    for _ in 0..8 {
        c.raid_at = f64::MIN / 2.0;
        c.tick(1.0, &view, &[]);
        raided += c.raids.iter().filter(|r| r.side == Side::Red && r.place == place).count();
    }
    assert_eq!(raided, 0);
    let s = c.sortie(P0).unwrap();
    assert!(
        s.progress.effects.iter().any(|e| e.contains("Your CAP kept")),
        "{:?}",
        s.progress.effects
    );
}

#[test]
fn an_escort_keeps_the_enemys_fighters_off_the_helicopters() {
    let scrambled = |escorted: bool| {
        let mut c = campaign("central_europe", 3);
        let place = c.front(Side::Blue)[0];
        c.apply(P0, Command::OrderInsertion { place }).unwrap();
        c.tick(1.0, &WorldView::default(), &[]);
        let escort = c.board.iter().find(|o| o.kind == MissionKind::Escort).unwrap().clone();
        c.apply(P0, take_offer(escort.id, None, Aircraft::F16)).unwrap();
        let Objective::Escort { insertion } = escort.objective else { unreachable!() };
        c.tick(tuning::INSERTION_LEAD, &WorldView::default(), &[]);
        let ins = c.insertion(insertion).unwrap().clone();
        assert_eq!(ins.state, InsertionState::Enroute);
        // The helicopters over an enemy airfield, the escort with them (or not).
        let t = c.site(ins.target).unwrap();
        let b = c.nearest_base(Side::Red, t.x, t.y).unwrap();
        let (x, y) = (c.site(b).unwrap().x, c.site(b).unwrap().y);
        let flights =
            ins.helicopters.iter().map(|&tag| FlightView { x, y, side: Side::Blue, tag }).collect();
        let players = if escorted { vec![up_at(P0, x, y)] } else { Vec::new() };
        let view = WorldView { players, flights, ..Default::default() };
        c.tick(1.0, &view, &[]);
        let ev = c.tick(1.0, &view, &[]);
        let fx = c.sortie(P0).unwrap().progress.effects.clone();
        (c.insertion(insertion).unwrap().scrambled, ev, fx)
    };
    let (alone, _, fx) = scrambled(false);
    assert!(alone && fx.is_empty());
    let (_, ev, fx) = scrambled(true);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::LaunchFighters { side: Side::Red, .. })));
    assert!(fx.iter().any(|e| e.contains("Your escort kept")), "{fx:?}");
}

#[test]
fn under_the_airframe_rule_a_crashed_jet_is_one_fighter_fewer() {
    for rule in [false, true] {
        let mut c = campaign("central_europe", 3);
        c.rules = Some(CampaignRules { airframe_losses: rule, ..Default::default() });
        c.tick(1.0, &WorldView::default(), &[]);
        take(&mut c, P0, MissionKind::Strike);
        let fighters = c.blue.fighters;
        let record =
            finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap());
        assert_eq!(c.blue.fighters, fighters - rule as u32);
        assert_eq!(record.effects.iter().any(|e| e.contains("one fighter fewer")), rule);
        // Landed: nothing lost.
        take(&mut c, P0, MissionKind::Strike);
        c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
        assert_eq!(c.blue.fighters, fighters - rule as u32);
    }
}

#[test]
fn urgent_missions_say_when_they_are_due() {
    let mut c = campaign("central_europe", 3);
    let (id, _, _) = {
        // An enemy raid ordered: its Defend offer is due at lift-off, then now.
        c.tick(1.0, &WorldView::default(), &[]);
        c.raid_at = f64::MIN / 2.0;
        c.tick(1.0, &WorldView::default(), &[]);
        let r = c.raids.iter().find(|r| r.side == Side::Red).expect("a raid");
        (r.id, r.place, r.target)
    };
    let RaidState::Pending { launch_at } = c.raid(id).unwrap().state else { panic!() };
    assert_eq!(c.due(&Objective::Defend { raid: id }), Some(Due::At(launch_at)));
    c.tick(launch_at - c.clock + 1.0, &WorldView::default(), &[]);
    assert_eq!(c.due(&Objective::Defend { raid: id }), Some(Due::Now));
    assert_eq!(c.due(&Objective::Cap { x: 0, y: 0 }), None);
}

#[test]
fn the_front_moves_for_who_takes_places_and_destroys_sites() {
    let mut c = campaign("central_europe", 3);
    assert_eq!(c.momentum(), 0);
    let place = c.front(Side::Blue)[0];
    let mut ev = Vec::new();
    c.capture_place(place, Side::Blue, &mut ev);
    assert_eq!(c.momentum(), tuning::MOMENTUM_CAPTURE as i32);
    let city = c
        .sites
        .iter()
        .find(|s| s.kind == SiteKind::City && s.alive() && c.owner(s.object) == Some(Side::Blue))
        .unwrap()
        .object;
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: city, by: None }]);
    assert_eq!(c.momentum(), tuning::MOMENTUM_CAPTURE as i32 - 1);
    // Forgotten after a while.
    c.clock += tuning::MOMENTUM_WINDOW + 1.0;
    assert_eq!(c.momentum(), 0);
}

/// A lone SAM site (Az Zarqa's, just out of `SITE_ASSOCIATION` of Amman) is gone with the
/// place nearest it when the other side takes that: no more repairs next to the new owner's
/// place. One nearer another place of its side stays.
#[test]
fn a_lone_sam_site_goes_with_the_place_taken() {
    let mut c = campaign("middle_east", 5);
    let amman = place_named(&c, "Amman");
    let zarqa = c.sites.iter().find(|s| s.kind == SiteKind::Sam && s.name == "Az Zarqa").unwrap();
    assert_eq!((zarqa.place, zarqa.side), (None, Side::Red));
    let zarqa = zarqa.object;
    let lone_elsewhere: Vec<ObjectId> = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Sam && s.place.is_none() && s.object != zarqa)
        .map(|s| s.object)
        .collect();
    // Destroyed, a crew on it.
    let s = c.sites.iter_mut().find(|s| s.object == zarqa).unwrap();
    s.destroyed_at = Some(c.clock);
    s.repair_from = Some(c.clock);
    let mut ev = Vec::new();
    c.capture_place(amman, Side::Blue, &mut ev);
    let removed = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::PlaceCaptured { removed, .. } => Some(removed.clone()),
            _ => None,
        })
        .unwrap();
    assert!(removed.contains(&zarqa));
    assert!(c.site(zarqa).unwrap().removed);
    assert!(lone_elsewhere.iter().all(|&o| !c.site(o).unwrap().removed));
    // Never repaired.
    c.red.materiel = 1000.0;
    let ev = c.tick(4.0 * 3600.0, &WorldView::default(), &[]);
    assert!(
        !ev.iter().any(|e| matches!(e, CampaignEvent::Repaired { object } if *object == zarqa))
    );
    assert!(!c.site(zarqa).unwrap().alive());
    assert!(c.overrun_sites().is_empty());
}

#[test]
fn a_prepared_operation_sends_the_insertion_in_at_once() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    // A front place with SAM sites to take down.
    let front = c.front(Side::Blue);
    let place = *front.iter().find(|&&p| !c.places[p as usize].defences.is_empty()).unwrap();
    let op = c.operation(place).unwrap();
    assert_eq!(op.done(), 0);
    assert!(op.steps.iter().any(|s| s.0 == MissionKind::Sead));
    // Not on the front: no operation.
    let rear = (0..c.places.len() as PlaceId).find(|p| !front.contains(p)).unwrap();
    assert!(c.operation(rear).is_none());
    // SEAD, recon and the strike done (the guns are not in the view).
    c.places[place as usize].intel_until = Some(c.clock + 3600.0);
    let targets: Vec<ObjectId> = c.places[place as usize]
        .defences
        .iter()
        .copied()
        .chain(c.places[place as usize].airfield)
        .collect();
    let hit: Vec<Report> =
        targets.iter().map(|&object| Report::ObjectDestroyed { object, by: None }).collect();
    c.auto_insert_at = c.clock;
    let ev = c.tick(1.0, &WorldView::default(), &hit);
    let op = c.operation(place).unwrap();
    assert!(op.ready(), "{op:?}");
    let ev: Vec<_> = ev.into_iter().chain(c.tick(1.0, &WorldView::default(), &[])).collect();
    assert!(c.insertions.iter().any(|i| i.side == Side::Blue && i.place == place), "{:?}", ev);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("prepared"))));
}

/// An operation starts with SEAD (on the SAM sites its board's SEAD offer covers, a lone one's
/// too), then recon.
#[test]
fn an_operation_takes_the_sams_down_before_its_recon() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let front = c.front(Side::Blue);
    let place = *front.iter().find(|&&p| !c.places[p as usize].defences.is_empty()).unwrap();
    let kinds: Vec<MissionKind> = c.operation(place).unwrap().steps.iter().map(|s| s.0).collect();
    assert_eq!(kinds[..2], [MissionKind::Sead, MissionKind::Recon]);
    // A front place without SAM sites of its own, a lone one standing next to it.
    let bare = *front.iter().find(|&&p| c.places[p as usize].defences.is_empty()).unwrap();
    assert!(c.operation(bare).unwrap().steps.iter().all(|s| s.0 != MissionKind::Sead));
    let sam = c.places[place as usize].defences[0];
    c.places[place as usize].defences.retain(|&d| d != sam);
    let (bx, by) = (c.places[bare as usize].x, c.places[bare as usize].y);
    let s = c.sites.iter_mut().find(|s| s.object == sam).unwrap();
    (s.place, s.x, s.y) = (None, bx + 0x10, by);
    let op = c.operation(bare).unwrap();
    assert_eq!(op.steps[0], (MissionKind::Sead, false), "{op:?}");
    let offers = c.sead_targets(&front);
    assert!(offers.iter().any(|g| g.0 == bare && g.1 == [sam]), "{offers:?}");
}

#[test]
fn the_awacs_diverts_a_pilot_to_a_raid_near_him() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (_, strike) = take(&mut c, P0, MissionKind::Strike);
    // An enemy raid ordered: its Defend offer on the board.
    c.raid_at = f64::MIN / 2.0;
    c.tick(1.0, &WorldView::default(), &[]);
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let defend =
        c.board.iter().find(|o| matches!(o.objective, Objective::Defend { .. })).unwrap().clone();
    // Not seen in the air yet: nothing to divert.
    assert!(c.divert_for(P0, true, |_| false).is_none());
    let view = WorldView { players: vec![up_at(P0, defend.x, defend.y)], ..Default::default() };
    c.tick(1.0, &view, &[Report::ObjectDestroyed { object: 0, by: Some(P0) }]);
    let kills = c.sortie(P0).unwrap().progress.sites_destroyed.clone();
    assert_eq!(c.divert_for(P0, true, |_| false).map(|o| o.id), Some(defend.id));
    // Without a missile for it, or called for it already: not again.
    let id = |o: Option<&MissionOffer>| o.map(|o| o.id);
    assert_ne!(id(c.divert_for(P0, false, |_| false)), Some(defend.id));
    assert_ne!(id(c.divert_for(P0, true, |o| o.id == defend.id)), Some(defend.id));
    // Nor a helicopter, whatever it carries.
    let mut heli = c.clone();
    heli.slot_mut(P0).sortie.as_mut().unwrap().aircraft = Aircraft::AH64;
    assert_ne!(id(heli.divert_for(P0, true, |_| false)), Some(defend.id));
    let ev = c.apply(P0, Command::Retask { offer: defend.id }).unwrap();
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::SortieRetasked { .. })));
    let s = c.sortie(P0).unwrap();
    assert_eq!(s.offer.id, defend.id);
    assert_eq!(s.progress.sites_destroyed, kills);
    assert!(c.plans.iter().any(|p| p.offer == defend.id && p.flying.contains(&P0)));
    // On an urgent mission now: no divert from it, none back to the strike.
    assert!(c.divert_for(P0, true, |_| false).is_none());
    let back = c.board.iter().find(|o| o.objective == strike).map(|o| o.id);
    if let Some(back) = back {
        assert!(c.apply(P0, Command::Retask { offer: back }).is_err());
    }
}

#[test]
fn the_enemy_raids_the_sites_the_players_built() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let spot = deploy_spot(&c, DefenceKind::Gepard, &[]);
    let id = designate(&mut c, spot, DefenceKind::Gepard).unwrap();
    let k = c.deployments.iter().position(|d| d.id == id).unwrap();
    c.deployments[k].built = true;
    let (x, y) = c.deployments[k].unit_at();
    let view =
        WorldView { units: vec![GroundView::gun(x, y, Side::Blue, true)], ..Default::default() };
    // One raid in a few goes for it.
    let mut raid = None;
    for _ in 0..40 {
        c.red.fighters = 30;
        c.red.materiel = tuning::MATERIEL_MAX;
        c.raid_at = f64::MIN / 2.0;
        c.tick(1.0, &view, &[]);
        raid = c.raids.iter().find(|r| r.sam.is_some_and(|s| s.site == Some(id))).cloned();
        if raid.is_some() {
            break;
        }
        c.raids.retain(|r| r.sam.is_some());
    }
    let r = raid.expect("a raid on the Gepard");
    assert_eq!(r.sam.unwrap().aaa, 0);
    c.tick(tuning::BOARD_REFRESH, &view, &[]);
    let o = c.board.iter().find(|o| o.objective == Objective::Defend { raid: r.id }).unwrap();
    assert!(o.title.contains("Gepard near"), "{}", o.title.en());
}

#[test]
fn a_feint_turns_back_on_its_way() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let mut feint = None;
    for _ in 0..40 {
        c.red.fighters = 30;
        c.red.materiel = tuning::MATERIEL_MAX;
        c.raid_at = f64::MIN / 2.0;
        c.tick(1.0, &WorldView::default(), &[]);
        feint = c.raids.iter().find(|r| r.feint && r.open()).map(|r| r.id);
        if feint.is_some() {
            break;
        }
        c.raids.clear();
    }
    let id = feint.expect("a feint");
    // It goes with a real raid on another airfield.
    let real: Vec<&Raid> = c.raids.iter().filter(|r| r.open() && !r.feint).collect();
    assert!(real.iter().any(|r| r.target != c.raid(id).unwrap().target));
    c.tick(tuning::RAID_LEAD + 1.0, &WorldView::default(), &[]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::Enroute);
    let ev = c.tick(tuning::FEINT_TURN + 1.0, &WorldView::default(), &[]);
    assert_eq!(c.raid(id).unwrap().state, RaidState::Repelled);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Recall { .. })));
}

#[test]
fn enemy_insertions_go_for_what_a_place_is_worth() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let front = c.front(Side::Red);
    let with_airfield = front.iter().copied().find(|&p| {
        c.places[p as usize].airfield.is_some_and(|a| c.site(a).is_some_and(Site::alive))
    });
    if let Some(p) = with_airfield {
        let v = c.place_value(p);
        let a = c.places[p as usize].airfield.unwrap();
        c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: a, by: None }]);
        assert_eq!(c.place_value(p), v - tuning::AIRFIELD_VALUE);
    }
    // Undefended (no guns in the view), the most valuable ones are the targets.
    let mut values: Vec<(i32, PlaceId)> = front.iter().map(|&p| (c.place_value(p), p)).collect();
    values.sort_by_key(|v| std::cmp::Reverse(v.0));
    let best = values[tuning::ENEMY_TARGET_CHOICE.min(values.len()) - 1].0;
    c.enemy_insert_at = f64::MIN / 2.0;
    c.tick(1.0, &WorldView::default(), &[]);
    let ins = c.insertions.iter().find(|i| i.side == Side::Red).expect("an enemy insertion");
    assert!(c.place_value(ins.place) >= best, "{values:?} -> {}", ins.place);
}

/// A campaign with the AI flying the boards (the default rules).
fn ai_campaign() -> CampaignState {
    let mut c = campaign("central_europe", 3);
    c.rules = Some(CampaignRules::default());
    c.tick(1.0, &WorldView::default(), &[]);
    c
}

fn ai_launched(ev: &[CampaignEvent]) -> Vec<(Side, Vec<u32>)> {
    ev.iter()
        .filter_map(|e| match e {
            CampaignEvent::AiMissionLaunched { side, tags, .. } => Some((*side, tags.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn the_ai_flies_an_offer_five_minutes_after_it_was_posted() {
    let mut c = ai_campaign();
    let recon = c.board.iter().find(|o| o.kind == MissionKind::Recon).expect("recon").clone();
    let due = c.ai_launch_at(&recon).expect("the AI flies it");
    assert!(due >= recon.posted + tuning::AI_MISSION_WAIT);
    let first = c.board.iter().filter_map(|o| c.ai_launch_at(o)).fold(f64::MAX, f64::min);
    c.tick(first - c.clock - 1.0, &WorldView::default(), &[]);
    assert!(!c.ai_missions.iter().any(|m| m.side == Side::Blue), "not before its time");
    // Then a quarter hour: each side's aircraft take off one at a time, 10 s apart at least,
    // no more than the quarter hour's.
    let mut takeoffs: Vec<(Side, f64)> = Vec::new();
    for _ in 0..15 * 60 {
        let ev = c.tick(1.0, &WorldView::default(), &[]);
        for (side, tags) in ai_launched(&ev) {
            assert_eq!(tags.len(), 1, "one at a time");
            takeoffs.push((side, c.clock));
        }
    }
    for side in [Side::Blue, Side::Red] {
        let times: Vec<f64> = takeoffs.iter().filter(|t| t.0 == side).map(|t| t.1).collect();
        assert!(!times.is_empty(), "{side:?} flies");
        // (Seen at the end of 1 s steps.)
        assert!(times.windows(2).all(|w| w[1] - w[0] >= tuning::AI_STAGGER - 1.0), "{times:?}");
        let pooled: usize = c
            .ai_missions
            .iter()
            .filter(|m| m.side == side)
            .map(|m| m.pooled.iter().filter(|&&p| p).count())
            .sum();
        assert!(pooled <= tuning::AI_AIRCRAFT_PER_WINDOW, "{side:?}: {pooled}");
    }
    // Not every offer gets a flight; a recon flies alone, every other mission a pair.
    assert!(c.board.iter().filter(|o| ai_flown(o.kind)).any(|o| c.ai_mission_for(o.id).is_none()));
    for m in &c.ai_missions {
        let n = if m.offer.kind == MissionKind::Recon { 1 } else { 2 };
        assert_eq!(m.tags.len(), n, "{:?}", m.offer.kind);
    }
}

#[test]
fn the_ai_leaves_an_offer_a_player_flies_and_flies_one_a_player_only_plans() {
    let mut c = ai_campaign();
    let (flown, _) = take(&mut c, P0, MissionKind::Recon);
    let planned = c.board.iter().find(|o| o.kind == MissionKind::Sead).expect("sead").clone();
    c.apply(PlayerId(1), Command::Select { offer: Some(planned.id), base: planned.base }).unwrap();
    for _ in 0..7 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    assert!(c.ai_mission_for(flown).is_none(), "a player flies it");
    assert!(c.ai_mission_for(planned.id).is_some(), "planning does not keep the AI home");
}

#[test]
fn without_the_rule_nobody_flies_the_boards() {
    let mut c = campaign("central_europe", 3);
    c.rules = Some(CampaignRules { no_ai_missions: true, ..Default::default() });
    for _ in 0..8 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    assert!(c.ai_missions.is_empty());
    assert!(c.red_board.is_empty());
}

#[test]
fn the_ai_picks_the_aircraft_for_the_job() {
    use Aircraft::*;
    let heavy = tuning::HEAVY_SAM_THREAT;
    let fighters = tuning::HEAVY_AIR_THREAT;
    // Heavy air defences: the stealthy ones, the Tornado low against the SAMs.
    assert_eq!(pick_blue(MissionKind::Strike, heavy, 0, false), F117);
    assert_eq!(pick_blue(MissionKind::Recon, heavy, 0, false), F117);
    assert_eq!(pick_blue(MissionKind::Sead, heavy, 0, false), Tornado);
    assert_eq!(pick_blue(MissionKind::Sead, heavy, fighters, false), F22);
    // The enemy's fighters up: the fighters.
    assert_eq!(pick_blue(MissionKind::Strike, 0, fighters, false), F16);
    assert_eq!(pick_blue(MissionKind::Cas, 0, fighters, false), AV8B);
    assert_eq!(pick_blue(MissionKind::Cap, 0, fighters, false), F22);
    assert_eq!(pick_blue(MissionKind::Cap, 0, 0, false), F16);
    // Close to the base: the helicopters.
    assert_eq!(pick_blue(MissionKind::Recon, 0, 0, true), OH58);
    assert_eq!(pick_blue(MissionKind::Cas, 0, 0, true), AH64);
    assert_eq!(pick_blue(MissionKind::Cas, heavy, 0, true), RAH66);
    // Else the one made for it.
    assert_eq!(pick_blue(MissionKind::Cas, 0, 0, false), A10);
    assert_eq!(pick_red(MissionKind::Cas, true), RedJob::Helicopter);
    assert_eq!(pick_red(MissionKind::Strike, false), RedJob::Strike);
}

#[test]
fn the_enemy_flies_its_own_board_and_strikes_what_it_scouted() {
    let mut c = ai_campaign();
    let recon =
        c.red_board.iter().find(|o| o.kind == MissionKind::Recon).expect("red recon").clone();
    assert!(!c.red_board.iter().any(|o| o.kind == MissionKind::Strike), "nothing scouted yet");
    let mut ev = Vec::new();
    for _ in 0..6 {
        ev.extend(c.tick(60.0, &WorldView::default(), &[]));
    }
    assert!(ai_launched(&ev).iter().any(|(s, _)| *s == Side::Red), "the enemy's AI flies");
    let m = c.ai_mission_for(recon.id).expect("red recon flight").clone();
    assert_eq!(m.side, Side::Red);
    assert_eq!(m.airframe, AiAirframe::Red(RedJob::Recon));
    // Its photo: the place is known, a strike on its airfield goes on its board.
    let Objective::Recon { place, .. } = recon.objective else { unreachable!() };
    c.tick(1.0, &WorldView::default(), &[Report::Photographed { tag: m.tags[0] }]);
    assert!(c.places[place as usize].red_intel(c.clock));
    c.tick(1.0, &WorldView::default(), &[]);
    if c.places[place as usize].airfield.is_some() {
        assert!(
            c.red_board
                .iter()
                .any(|o| matches!(o.objective, Objective::Strike { place: p, .. } if p == place))
        );
    }
}

/// Friendly units at every place of the enemy's front: its board holds no more than
/// `RED_CAS_OFFERS` close air support missions, and keeps the ones it posted first.
#[test]
fn the_enemy_board_holds_a_few_close_air_support_missions() {
    let mut c = ai_campaign();
    let front = c.front(Side::Red);
    assert!(front.len() > tuning::RED_CAS_OFFERS, "{} front places", front.len());
    let units: Vec<GroundView> = front
        .iter()
        .map(|&p| GroundView::gun(c.places[p as usize].x, c.places[p as usize].y, Side::Blue, true))
        .collect();
    let view = WorldView { units, ..Default::default() };
    c.rebuild_red_board(&view);
    let cas = |c: &CampaignState| {
        c.red_board.iter().filter(|o| o.kind == MissionKind::Cas).map(|o| o.id).collect::<Vec<_>>()
    };
    let first = cas(&c);
    assert_eq!(first.len(), tuning::RED_CAS_OFFERS);
    c.tick(60.0, &view, &[]);
    c.rebuild_red_board(&view);
    assert_eq!(cas(&c), first, "the same ones stay");
}

#[test]
fn a_friendly_recon_flight_brings_the_intelligence() {
    let mut c = ai_campaign();
    let recon = c.board.iter().find(|o| o.kind == MissionKind::Recon).expect("recon").clone();
    let Objective::Recon { place, .. } = recon.objective else { unreachable!() };
    for _ in 0..6 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    let tag = c.ai_mission_for(recon.id).expect("launched").tags[0];
    let ev = c.tick(1.0, &WorldView::default(), &[Report::Photographed { tag }]);
    assert!(c.places[place as usize].intel(c.clock));
    assert!(c.ai_mission_for(recon.id).unwrap().achieved);
    assert!(ev.contains(&CampaignEvent::Recall { tag }), "it flies home");
    // Back on the ground: the flight is over, the aircraft back with the side.
    let (fighters, helicopters) = (c.blue.fighters, c.blue.helicopters);
    c.ai_mission_report(&Report::FlightLanded { tag, x: 0, y: 0 }, &mut Vec::new());
    let heli = c.ai_mission_for(recon.id).unwrap().airframe.helicopter();
    assert_eq!(
        (c.blue.fighters, c.blue.helicopters),
        (fighters + !heli as u32, helicopters + heli as u32)
    );
    c.tick(1.0, &WorldView::default(), &[]);
    assert!(!c.ai_mission_for(recon.id).unwrap().open());
}

#[test]
fn a_player_takes_over_an_ai_aircraft_and_hands_it_back() {
    let mut c = ai_campaign();
    for _ in 0..6 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    let m =
        c.ai_missions.iter().find(|m| m.side == Side::Blue && m.open()).expect("flight").clone();
    let tag = m.takeable().expect("an aircraft to take");
    let ev = c.apply(P0, Command::TakeControl { tag }).unwrap();
    let sortie = c.sortie(P0).expect("flying").clone();
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::ControlTaken { tag: t, .. } if *t == tag))
    );
    assert_eq!(sortie.offer.id, m.offer.id);
    assert_eq!(AiAirframe::Blue(sortie.aircraft), m.airframe);
    // Nobody else gets it, and the AI is not flying it.
    assert!(c.apply(PlayerId(1), Command::TakeControl { tag }).is_err());
    assert!(!c.ai_mission_for(m.offer.id).unwrap().flying().any(|t| t == tag));
    // Back to the AI: the same aircraft flies on, his sortie ends handed over.
    let ev = c.apply(P0, Command::LeaveAircraft).unwrap();
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ControlLeft { tag: t, .. } if *t == tag)));
    let record = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::HandedOver }).unwrap());
    assert_eq!(record.end, SortieEnd::HandedOver);
    assert!(c.sortie(P0).is_none());
    assert!(c.ai_mission_for(m.offer.id).unwrap().flying().any(|t| t == tag));
}

#[test]
fn a_player_leaves_his_own_aircraft_to_the_ai() {
    let mut c = ai_campaign();
    let (offer, _) = take(&mut c, P0, MissionKind::Strike);
    let ev = c.apply(P0, Command::LeaveAircraft).unwrap();
    let tag = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::ControlLeft { tag, aircraft, .. } => {
                assert_eq!(*aircraft, Aircraft::F16);
                Some(*tag)
            }
            _ => None,
        })
        .expect("left");
    c.apply(P0, Command::EndSortie { end: SortieEnd::HandedOver }).unwrap();
    let m = c.ai_mission_for(offer).expect("the AI flies it on");
    assert_eq!(m.tags, vec![tag]);
    assert_eq!(m.pooled, vec![false], "his own aircraft, not the side's");
    // A crash in a taken-over aircraft: it is gone from its flight.
    let tag = m.takeable().unwrap();
    c.apply(P0, Command::TakeControl { tag }).unwrap();
    c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap();
    let m = c.ai_mission_for(offer).unwrap();
    assert!(m.alive.iter().all(|a| !a));
}

#[test]
fn a_loaded_save_has_no_ai_flight_in_the_air() {
    let mut c = ai_campaign();
    for _ in 0..6 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    assert!(c.ai_missions.iter().any(AiMission::open));
    let (fighters, helicopters) = (c.blue.fighters, c.blue.helicopters);
    c.after_load();
    assert!(!c.ai_missions.iter().any(AiMission::open));
    assert!(c.blue.fighters + c.blue.helicopters > fighters + helicopters, "back on the ground");
    // Their offers go up again after the wait (in their turn).
    let queue = c.ai_schedule(Side::Blue);
    assert!(!queue.is_empty());
    for (id, t) in queue {
        if c.ai_mission_for(id).is_some() {
            assert!(t >= c.clock + tuning::AI_MISSION_WAIT, "{t}");
        }
    }
}

#[test]
fn the_ais_offers_take_off_in_turn() {
    let c = ai_campaign();
    for side in [Side::Blue, Side::Red] {
        let queue = c.ai_schedule(side);
        assert!(!queue.is_empty(), "{side:?}");
        assert!(queue.len() <= tuning::AI_MISSIONS_MAX);
        // Each its own turn, a flight's aircraft one after the other.
        assert!(queue.windows(2).all(|w| w[1].1 - w[0].1 >= tuning::AI_STAGGER), "{queue:?}");
        let board = if side == Side::Blue { &c.board } else { &c.red_board };
        let aircraft: usize = queue
            .iter()
            .map(|(id, _)| board.iter().find(|o| o.id == *id).unwrap())
            .map(|o| if o.kind == MissionKind::Recon { 1 } else { 2 })
            .sum();
        // More than the quarter hour's aircraft: the last ones wait for it.
        if aircraft > tuning::AI_AIRCRAFT_PER_WINDOW {
            let (first, last) = (queue[0].1, queue.last().unwrap().1);
            assert!(last >= first + tuning::AI_LAUNCH_WINDOW, "{queue:?}");
        }
    }
}

#[test]
fn a_sead_offer_the_ai_does_not_fly_yet_goes_at_once_on_request() {
    let mut c = ai_campaign();
    let sead: Vec<u32> =
        c.board.iter().filter(|o| o.kind == MissionKind::Sead).map(|o| o.id).collect();
    let id = sead[0];
    // One the AI flies on its turn: nothing to ask for.
    let queued = c.board.iter().find(|o| sead.contains(&o.id) && c.ai_scheduled(o)).cloned();
    let queued = queued.expect("a SEAD offer in the queue");
    assert!(c.apply(P0, Command::RequestSupport { offer: queued.id }).is_err());
    // Last in the queue, after the flights the AI may have out.
    c.board.iter_mut().find(|o| o.id == id).unwrap().posted = c.clock + 1e6;
    let o = c.board.iter().find(|o| o.id == id).unwrap().clone();
    assert!(
        c.board.iter().filter(|o| ai_missions::ai_flown(o.kind)).count() > tuning::AI_MISSIONS_MAX
    );
    assert!(!c.ai_scheduled(&o), "not in the queue");
    let materiel = c.blue.materiel;
    c.apply(P0, Command::RequestSupport { offer: id }).expect("at once");
    assert!(c.ai_scheduled(&o));
    assert!(c.apply(P0, Command::RequestSupport { offer: id }).is_err(), "twice");
    assert!(c.raids.iter().all(|r| r.side != Side::Blue), "no raid of its own");
    c.tick(1.0, &WorldView::default(), &[]);
    let m = c.ai_mission_for(id).expect("the AI flies it");
    assert!(m.open());
    assert_eq!(c.blue.materiel, materiel - tuning::AI_MISSION_COST);
}

/// A base of `side` other than its production base.
fn other_base(c: &CampaignState, side: Side) -> ObjectId {
    let p = c.production_base(side).expect("production base");
    c.stocks
        .iter()
        .find(|(b, s)| **b != p && s.side == Some(side) && c.site(**b).is_some_and(Site::alive))
        .map(|(b, _)| *b)
        .expect("another base")
}

/// Empties a base's stock of `m`.
fn run_out(c: &mut CampaignState, base: ObjectId, m: Munition) {
    let n = c.available(base, m);
    c.draw(base, m, n);
    assert_eq!(c.available(base, m), 0);
}

#[test]
fn the_war_starts_with_every_airfield_stocked_and_a_production_base_in_the_rear() {
    let c = ai_campaign();
    for side in [Side::Blue, Side::Red] {
        let p = c.production_base(side).expect("a production base");
        assert_eq!(c.owner(p), Some(side));
        assert_eq!(c.site(p).unwrap().kind, SiteKind::Airfield);
        // The furthest of the side's airfields from the other side's places.
        let rear = |b: ObjectId| {
            let s = c.site(b).unwrap();
            c.places
                .iter()
                .filter(|q| q.owner == side.enemy())
                .map(|q| dist(q.x - s.x, q.y - s.y))
                .min()
                .unwrap()
        };
        for (&b, s) in c.stocks.iter().filter(|(_, s)| s.side == Some(side)) {
            assert!(rear(b) <= rear(p), "{b} is further back than {p}");
            for &m in Munition::of_side(side) {
                // The production base has already made a little (the enemy keeps Gerans on the
                // drone theaters only).
                let full = c.full_stock(b, m) as u32;
                assert!(s.count(m) == full || b == p && s.count(m) >= full, "{m:?} at {b}");
            }
        }
    }
    // The Sidewinders and iron bombs never run out.
    let b = other_base(&c, Side::Blue);
    assert_eq!(c.available(b, Munition::of_weapon(1).unwrap()), 32);
    assert!(Munition::of_weapon(0).is_none() && Munition::of_weapon(9).is_none());
    // The SLAM-ER, the JSOW, the MALD and the JP233 come out of the stock.
    for (w, m, n) in [
        (25, Munition::SlamEr, 8),
        (26, Munition::Jsow, 12),
        (27, Munition::Mald, 12),
        (30, Munition::Jp233, 8),
        (31, Munition::Hydra, 152),
        (32, Munition::Apkws, 76),
        (35, Munition::Shrike, 16),
        (36, Munition::Zuni, 64),
        (37, Munition::Sidearm, 16),
        (38, Munition::Aim54, 24),
        (40, Munition::Aim174, 12),
        (41, Munition::Alarm, 8),
        (42, Munition::MicaIr, 16),
        (43, Munition::MicaEm, 12),
        (44, Munition::Hammer, 12),
        (45, Munition::Meteor, 12),
        (46, Munition::Asraam, 16),
    ] {
        assert_eq!(Munition::of_weapon(w), Some(m));
        assert!(Munition::of_side(Side::Blue).contains(&m));
        assert_eq!(c.available(b, m), n, "{m:?}");
    }
    assert!(
        Munition::of_spec(17, Side::Red).is_none() && Munition::of_spec(23, Side::Blue).is_none()
    );
}

#[test]
fn the_production_base_makes_simple_munitions_faster_than_complex_ones() {
    let mut c = ai_campaign();
    let p = c.production_base(Side::Blue).unwrap();
    run_out(&mut c, p, Munition::Hellfire);
    run_out(&mut c, p, Munition::Harpoon);
    for _ in 0..60 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    let (hellfire, harpoon) =
        (c.available(p, Munition::Hellfire), c.available(p, Munition::Harpoon));
    assert!(hellfire >= 18 && (2..=4).contains(&harpoon), "{hellfire} {harpoon}");
    // Up to three full stocks.
    for _ in 0..24 * 6 {
        c.tick(600.0, &WorldView::default(), &[]);
    }
    assert_eq!(c.available(p, Munition::Hellfire), 3 * 32);
}

#[test]
fn a_base_out_of_a_munition_gets_one_cargo_flight_and_the_enemy_goes_for_it() {
    let mut c = ai_campaign();
    let b = other_base(&c, Side::Blue);
    let p = c.production_base(Side::Blue).unwrap();
    run_out(&mut c, b, Munition::Aim120);
    let before = c.available(p, Munition::Aim120);
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("Cargo flight")))
    );
    assert_eq!(c.cargo_runs.len(), 1);
    let r = c.cargo_runs[0].clone();
    assert_eq!((r.from, r.to, r.side), (p, b, Side::Blue));
    assert_eq!(r.launch_at(), Some(r.posted + tuning::CARGO_WAIT));
    // Half a full stock of what it lacks, out of the production base's now.
    assert!(r.load.contains(&(Munition::Aim120, 16)), "{:?}", r.load);
    assert_eq!(c.available(p, Munition::Aim120), before - 16);
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.cargo_runs.len(), 1, "one at a time");
    // The enemy's interceptors take off two minutes after it was scheduled.
    let o = c
        .red_board
        .iter()
        .find(|o| o.objective == Objective::Cargo { tag: r.tag })
        .expect("an intercept on the enemy's board")
        .clone();
    assert_eq!(o.kind, MissionKind::Intercept);
    assert_eq!(c.ai_launch_at(&o), Some(r.posted + tuning::CARGO_INTERCEPT_WAIT));
    let mut launched = None;
    let mut hunters = None;
    for _ in 0..700 {
        for e in c.tick(1.0, &WorldView::default(), &[]) {
            match e {
                CampaignEvent::CargoPlaneLaunched { tag, from, to, .. } => {
                    assert_eq!((tag, from, to), (r.tag, p, b));
                    launched = Some(c.clock);
                }
                CampaignEvent::AiMissionLaunched {
                    side: Side::Red,
                    target: AiTarget::Hunt { tag, x, y },
                    ..
                } => {
                    assert_eq!((tag, x, y), (r.tag, o.x, o.y));
                    hunters.get_or_insert(c.clock);
                }
                _ => {}
            }
        }
    }
    let (launched, hunters) = (launched.expect("it took off"), hunters.expect("hunters"));
    assert!((launched - (r.posted + tuning::CARGO_WAIT)).abs() <= 1.0);
    assert!(hunters - r.posted >= tuning::CARGO_INTERCEPT_WAIT && hunters - r.posted < 200.0);
    assert_eq!(c.cargo_runs[0].state, CargoState::Airborne);
    // It lands: the load is the base's.
    let s = c.site(b).unwrap().clone();
    let land = Report::FlightLanded { tag: r.tag, x: s.x, y: s.y };
    let ev = c.tick(1.0, &WorldView::default(), &[land]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("delivered"))));
    assert_eq!(c.available(b, Munition::Aim120), 16);
    assert!(c.cargo_runs.iter().all(|x| x.tag != r.tag));
    // The hunters are called home.
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Recall { .. })));
}

#[test]
fn a_cargo_aircraft_shot_down_loses_its_load() {
    let mut c = ai_campaign();
    // The enemy's: the friendly board has the intercept.
    let b = other_base(&c, Side::Red);
    run_out(&mut c, b, Munition::SamLong);
    c.tick(1.0, &WorldView::default(), &[]);
    let r = c.cargo_runs.iter().find(|r| r.side == Side::Red).expect("a cargo flight").clone();
    let o = c.board.iter().find(|o| o.objective == Objective::Cargo { tag: r.tag }).cloned();
    let o = o.expect("an intercept on the board");
    assert!(o.title.contains("cargo"), "{}", o.title.en());
    c.tick(tuning::CARGO_WAIT, &WorldView::default(), &[]);
    let s = c.site(b).unwrap();
    let down =
        Report::FlightDestroyed { tag: r.tag, side: Side::Red, x: s.x, y: s.y, by: Some(P0) };
    let ev = c.tick(1.0, &WorldView::default(), &[down]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(_))));
    assert_eq!(c.available(b, Munition::SamLong), 0);
    assert!(c.objective_met(&o.objective, &Progress::default()));
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.board.iter().all(|x| x.objective != o.objective));
    // The next one waits out the cooldown.
    assert!(c.cargo_runs.iter().all(|x| x.to != b), "none right after the loss");
    for _ in 0..(tuning::CARGO_LOST_COOLDOWN / 60.0) as usize {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    assert!(c.cargo_runs.iter().any(|x| x.to == b), "another after the cooldown");
}

#[test]
fn a_cargo_flight_saved_in_the_air_takes_off_again_with_its_load() {
    let mut c = ai_campaign();
    let b = other_base(&c, Side::Blue);
    run_out(&mut c, b, Munition::Harm);
    c.tick(1.0, &WorldView::default(), &[]);
    c.tick(tuning::CARGO_WAIT, &WorldView::default(), &[]);
    let r = c.cargo_runs[0].clone();
    assert_eq!(r.state, CargoState::Airborne);
    let json = serde_json::to_string(&c).unwrap();
    let mut back: CampaignState = serde_json::from_str(&json).unwrap();
    back.after_load();
    let again = &back.cargo_runs[0];
    assert_eq!(again.load, r.load);
    assert_eq!(again.launch_at(), Some(back.clock + tuning::CARGO_RELAUNCH));
    let ev = back.tick(tuning::CARGO_RELAUNCH, &WorldView::default(), &[]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::CargoPlaneLaunched { .. })));
    // A save from before the munitions loads, and stocks up.
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    for k in ["stocks", "production", "cargo_runs", "cargo_lost", "site_magazines"] {
        v.as_object_mut().unwrap().remove(k);
    }
    let mut old: CampaignState = serde_json::from_value(v).unwrap();
    old.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(old.available(b, Munition::Harm), Munition::Harm.full() as u32);
}

#[test]
fn a_save_from_before_a_munition_was_added_stocks_it_up_on_load() {
    let mut c = ai_campaign();
    let b = other_base(&c, Side::Blue);
    run_out(&mut c, b, Munition::Harm);
    let red = other_base(&c, Side::Red);
    // The save knew neither the Meteor nor the Iskander.
    let mut v = serde_json::to_value(&c).unwrap();
    for s in v["stocks"].as_object_mut().unwrap().values_mut() {
        let counts = s["counts"].as_object_mut().unwrap();
        counts.remove("Meteor");
        counts.remove("Iskander");
    }
    let mut old: CampaignState = serde_json::from_value(v).unwrap();
    assert_eq!(old.available(b, Munition::Meteor), 0);
    old.after_load();
    for (&base, s) in &old.stocks {
        if s.side == Some(Side::Blue) {
            assert_eq!(s.count(Munition::Meteor), Munition::Meteor.full() as u32, "{base}");
        } else {
            assert_eq!(
                s.count(Munition::Iskander),
                old.full_stock(base, Munition::Iskander) as u32
            );
        }
    }
    assert!(old.stocks[&red].counts.contains_key(&Munition::Iskander));
    // What the save had is left as it was, and loading again changes nothing.
    assert_eq!(old.available(b, Munition::Harm), 0);
    run_out(&mut old, b, Munition::Meteor);
    old.after_load();
    assert_eq!(old.available(b, Munition::Meteor), 0);
}

#[test]
fn an_empty_base_falls_back_to_the_next_munition() {
    let mut c = ai_campaign();
    let b = other_base(&c, Side::Blue);
    run_out(&mut c, b, Munition::Aim120);
    assert_eq!(c.draw_with_fallback(b, Munition::Aim120, 4), vec![(Munition::Aim7, 4)]);
    run_out(&mut c, b, Munition::Aim7);
    assert!(c.draw_with_fallback(b, Munition::Aim120, 4).is_empty(), "AIM-9s then");
    run_out(&mut c, b, Munition::Harm);
    assert_eq!(c.draw_with_fallback(b, Munition::Harm, 1), vec![(Munition::Agm65, 1)]);
    // Without the munitions (an older test state) nothing runs out.
    let mut plain = campaign("central_europe", 3);
    assert_eq!(plain.draw(b, Munition::Aim120, 1000), 1000);
}

#[test]
fn the_enemy_stocks_sam_missiles_where_its_sites_need_them() {
    let mut c = campaign("central_europe", 3);
    c.rules = Some(CampaignRules::default());
    let reds: Vec<ObjectId> = c.bases(Side::Red);
    let (a, b) = (reds[0], reds[1]);
    // `a` supplies two long range sites and a gun, `b` nothing.
    c.site_demand.insert(a, [2, 0, 0, 1]);
    c.site_demand.insert(b, [0; 4]);
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.full_stock(a, Munition::SamLong), 2.0 * tuning::SAM_STOCK_PER_SITE);
    assert_eq!(c.available(a, Munition::SamLong), 16);
    assert_eq!(c.available(b, Munition::SamLong), 0);
    // A base without sites is not out of their missiles; one with them is when they are gone.
    assert!(c.out_of(b, Side::Red).is_empty());
    run_out(&mut c, a, Munition::SamLong);
    assert_eq!(c.out_of(a, Side::Red), vec![Munition::SamLong]);
    // The production base makes enough for the theater's sites.
    assert_eq!(c.production_rate(Munition::SamLong), 2.0 * tuning::SAM_LONG_PER_SITE_HOUR);
    assert_eq!(c.production_rate(Munition::Aa11), Munition::Aa11.per_hour());
}

/// `cargo test -p stealth-campaign theater_survey -- --ignored --nocapture`: each theater's
/// bases and production bases at the start.
#[test]
#[ignore]
fn theater_survey() {
    for code in [
        "central_europe",
        "cuba",
        "desert_storm",
        "korea",
        "libya",
        "middle_east",
        "north_cape",
        "persian_gulf",
        "ukraine",
        "vietnam",
    ] {
        let mut c = campaign(code, 0);
        c.rules = Some(CampaignRules::default());
        c.tick(1.0, &WorldView::default(), &[]);
        for side in [Side::Blue, Side::Red] {
            let kinds = |k: SiteKind| {
                c.sites
                    .iter()
                    .filter(|s| s.kind == k && !s.removed && c.owner(s.object) == Some(side))
                    .map(|s| s.name.clone())
                    .collect::<Vec<_>>()
            };
            let sams = c
                .sites
                .iter()
                .filter(|s| s.kind == SiteKind::Sam && c.owner(s.object) == Some(side))
                .count();
            let p = c.production_base(side).and_then(|b| c.site(b)).map(|s| s.name.clone());
            println!(
                "{code:15} {side:?}: airfields {:?} carriers {:?} sams {sams} production {p:?}",
                kinds(SiteKind::Airfield),
                kinds(SiteKind::Carrier)
            );
        }
    }
}

#[test]
fn a_side_left_with_carriers_takes_its_next_production_base() {
    let mut c = campaign("korea", 0);
    c.rules = Some(CampaignRules::default());
    c.tick(1.0, &WorldView::default(), &[]);
    let chunchon = c.production_base(Side::Blue).expect("Chunchon");
    // The enemy takes the only friendly airfield: the carriers fly on, never short of anything.
    let place = c.site(chunchon).unwrap().place.unwrap();
    let mut ev = Vec::new();
    c.capture_place(place, Side::Red, &mut ev);
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.production_base(Side::Blue), None);
    let target = c.production_target(Side::Blue).expect("an airfield to take");
    assert_eq!(c.owner(target), Some(Side::Red));
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("capture"))));
    let carrier = c.bases(Side::Blue)[0];
    assert_eq!(c.site(carrier).unwrap().kind, SiteKind::Carrier);
    assert_eq!(c.available(carrier, Munition::Aim120), u32::MAX);
    // Taken, it is the production base, with a full stock.
    let place = c.site(target).unwrap().place.unwrap();
    c.capture_place(place, Side::Blue, &mut Vec::new());
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.production_base(Side::Blue), Some(target));
    assert_eq!(c.production_target(Side::Blue), None);
    assert!(c.available(target, Munition::Aim120) >= 32);
}

/// A friendly cargo run waiting at the production base, its airlift offer on the board.
fn airlift_offer(c: &mut CampaignState, m: Munition) -> (ObjectId, ObjectId, MissionOffer) {
    let b = other_base(c, Side::Blue);
    let p = c.production_base(Side::Blue).unwrap();
    run_out(c, b, m);
    c.tick(1.0, &WorldView::default(), &[]);
    c.tick(1.0, &WorldView::default(), &[]);
    let o = c
        .board
        .iter()
        .find(|o| o.kind == MissionKind::Airlift)
        .expect("an airlift on the board")
        .clone();
    assert_eq!(o.base, p, "flown from the production base");
    (p, b, o)
}

#[test]
fn the_player_flies_a_cargo_run_in_the_cargo_jet() {
    let mut c = ai_campaign();
    let (p, b, o) = airlift_offer(&mut c, Munition::Aim120);
    // The cargo jet flies airlifts only, and only it does.
    let take = |c: &mut CampaignState, a: Aircraft| c.apply(P0, take_offer(o.id, None, a));
    assert!(take(&mut c, Aircraft::F16).is_err());
    let strike = c.board.iter().find(|x| x.kind == MissionKind::Strike).unwrap().id;
    assert!(c.apply(P0, take_offer(strike, None, Aircraft::C5)).is_err());
    let ev = take(&mut c, Aircraft::C5).expect("take");
    let s = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::SortieStarted { sortie, .. } => Some(sortie.clone()),
            _ => None,
        })
        .expect("started");
    assert_eq!(s.base, p);
    let r = c.flown_cargo(P0).expect("his run").clone();
    assert_eq!(r.to, b);
    // The AI does not fly it meanwhile.
    for _ in 0..(tuning::CARGO_WAIT as usize + 60) {
        let ev = c.tick(1.0, &WorldView::default(), &[]);
        assert!(
            !ev.iter().any(
                |e| matches!(e, CampaignEvent::CargoPlaneLaunched { tag, .. } if *tag == r.tag)
            )
        );
    }
    // A stop elsewhere delivers nothing; at its base it does.
    c.tick(1.0, &WorldView::default(), &[Report::PlayerLanded { player: P0, base: p }]);
    assert!(c.flown_cargo(P0).is_some());
    let ev = c.tick(1.0, &WorldView::default(), &[Report::PlayerLanded { player: P0, base: b }]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ObjectiveAchieved { .. })), "{ev:?}");
    assert_eq!(c.available(b, Munition::Aim120), 16);
    assert!(c.cargo_runs.iter().all(|x| x.id != r.id));
    let ev = c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
    assert_eq!(finished(&ev).result, SortieResult::Success);
}

#[test]
fn a_cargo_run_the_player_crashes_with_is_lost_and_one_he_aborts_goes_back_to_the_ai() {
    let mut c = ai_campaign();
    let (_, b, o) = airlift_offer(&mut c, Munition::Harm);
    c.apply(P0, take_offer(o.id, None, Aircraft::C5)).unwrap();
    let r = c.flown_cargo(P0).unwrap().clone();
    // Aborted: the AI's cargo aircraft flies it soon after.
    c.apply(P0, Command::EndSortie { end: SortieEnd::Aborted }).unwrap();
    let back = c.cargo_runs.iter().find(|x| x.id == r.id).expect("still there");
    assert_eq!(back.launch_at(), Some(c.clock + tuning::CARGO_RELAUNCH));
    // Taken again, and crashed: the load is lost, the enemy's intercept is met.
    c.tick(1.0, &WorldView::default(), &[]);
    let o = c.board.iter().find(|x| x.kind == MissionKind::Airlift).unwrap().clone();
    c.apply(P0, take_offer(o.id, None, Aircraft::C5)).unwrap();
    c.apply(P0, Command::EndSortie { end: SortieEnd::Crashed }).unwrap();
    assert!(c.cargo_runs.iter().all(|x| x.id != r.id));
    assert!(c.objective_met(&Objective::Cargo { tag: r.tag }, &Progress::default()));
    assert_eq!(c.available(b, Munition::Harm), 0);
}

/// The AC-130 flies close air support only, never for the AI, and only with its target out of
/// the immediate reach of the enemy's SAM sites.
#[test]
fn the_gunship_flies_close_support_clear_of_the_sams() {
    use MissionKind::*;
    let kinds = [
        Recon,
        Sead,
        Cap,
        Cas,
        AntiShip,
        Strike,
        Escort,
        Insertion,
        Intercept,
        Defend,
        Interdiction,
        Csar,
        Awacs,
        Resupply,
        Logistics,
        Airlift,
    ];
    for k in kinds {
        assert_eq!(k.flyable_by(Aircraft::AC130), k == Cas, "{k:?}");
        assert!(!k.suited().contains(&Aircraft::AC130), "the AI would fly it on {k:?}");
    }
    let c = campaign("central_europe", 3);
    let sams: Vec<(i32, i32)> = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Sam && s.alive() && c.owner(s.object) == Some(Side::Red))
        .map(|s| (s.x, s.y))
        .collect();
    assert!(!sams.is_empty());
    let mut o = MissionOffer {
        id: 1,
        kind: Cas,
        title: stealth_i18n::text!("ce-ac130-only"),
        objective: Objective::Cas { place: 0, aaa: Vec::new() },
        x: sams[0].0 + 64,
        y: sams[0].1,
        base: 0,
        threat: 0,
        posted: 0.0,
        fragged_by: None,
    };
    assert!(c.offer_flyable(&o, Aircraft::AC130).is_err());
    assert!(c.offer_flyable(&o, Aircraft::A10).is_ok());
    // Somewhere well clear of every SAM site.
    let clear = (0..64 * 64)
        .map(|i| ((i % 64) * 512 + 256, (i / 64) * 512 + 256))
        .find(|&(x, y)| {
            sams.iter()
                .all(|&(sx, sy)| dist(sx - x, sy - y) > 2 * crate::missions::GUNSHIP_SAM_CLEARANCE)
        })
        .expect("a point clear of the SAMs");
    (o.x, o.y) = clear;
    assert!(c.offer_flyable(&o, Aircraft::AC130).is_ok());
}

#[test]
fn patriots_stand_on_land() {
    let codes = [
        "libya",
        "persian_gulf",
        "north_cape",
        "central_europe",
        "vietnam",
        "middle_east",
        "desert_storm",
        "cuba",
        "korea",
        "ukraine",
        "gulf_of_finland",
        "suwalki",
    ];
    for (index, code) in codes.iter().enumerate() {
        let c = campaign_on_terrain(code, index);
        for (p, x, y) in c.patriot_sites() {
            let name = &c.places[p as usize].name;
            assert_eq!(c.terrain.is_water(x, y), Some(false), "{code}: {name}'s Patriots in water");
        }
    }
}

/// Only the MH-60R hunts submarines, and it flies nothing else; its sortie is achieved when the
/// submarine it hunts is reported sunk.
#[test]
fn only_the_seahawk_hunts_submarines() {
    use crate::{Aircraft, MissionKind, Objective, Progress};
    assert!(MissionKind::Asw.flyable_by(Aircraft::MH60R));
    for k in [Aircraft::F16, Aircraft::UH60, Aircraft::AH64, Aircraft::F117] {
        assert!(!MissionKind::Asw.flyable_by(k), "{k:?}");
    }
    for m in [MissionKind::Cas, MissionKind::Insertion, MissionKind::AntiShip, MissionKind::Recon] {
        assert!(!m.flyable_by(Aircraft::MH60R), "{m:?}");
    }
    assert!(Aircraft::MH60R.gunner_seat() && Aircraft::MH60R.helicopter());
    let mut state = campaign("persian_gulf", 1);
    state.tick(1.0, &WorldView::default(), &[]);
    let o = Objective::Asw { carrier: 3 };
    assert!(!state.objective_met(&o, &Progress::default()));
    assert!(state.objective_met(&o, &Progress { sub_sunk: true, ..Default::default() }));
    // A theater with a friendly carrier has the hunt on its board.
    assert!(
        state.board.iter().any(|o| o.kind == MissionKind::Asw),
        "{:?}",
        state.board.iter().map(|o| o.kind).collect::<Vec<_>>()
    );
}

/// Nobody takes the hunt: the AI flies it in its Seahawks, and the submarine's sinking
/// (reported by the simulation) achieves it.
#[test]
fn the_ai_hunts_the_submarine_nobody_took() {
    use crate::{Aircraft, MissionKind};
    let mut c = campaign("persian_gulf", 1);
    c.rules = Some(CampaignRules::default());
    c.tick(1.0, &WorldView::default(), &[]);
    let asw = c.board.iter().find(|o| o.kind == MissionKind::Asw).expect("the hunt").clone();
    let mut ev = Vec::new();
    for _ in 0..12 {
        ev.extend(c.tick(60.0, &WorldView::default(), &[]));
        if c.ai_mission_for(asw.id).is_some() {
            break;
        }
    }
    let m = c.ai_mission_for(asw.id).expect("an AI flight on the hunt").clone();
    assert_eq!(m.airframe, AiAirframe::Blue(Aircraft::MH60R));
    for _ in 0..3 {
        ev.extend(c.tick(30.0, &WorldView::default(), &[]));
    }
    assert!(!c.ai_mission_for(asw.id).expect("flying").achieved);
    let ev = c.tick(1.0, &WorldView::default(), &[Report::AiSubSunk { tag: m.tags[0] }]);
    let m = c.ai_mission_for(asw.id).expect("flying");
    assert!(m.achieved, "the submarine sunk");
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Recall { .. })), "home again");
}

/// The Gulf of Finland has no carrier: its hunt is a submarine slipping out of the gulf past
/// the line from Helsinki to Tallinn.
#[test]
fn the_gulf_of_finland_hunts_a_submarine_breaking_out() {
    use crate::{MissionKind, Objective};
    let mut state = campaign("gulf_of_finland", 10);
    state.tick(1.0, &WorldView::default(), &[]);
    let o = state.board.iter().find(|o| o.kind == MissionKind::Asw).expect("a hunt on the board");
    let Objective::Barrier { a, b } = o.objective else { panic!("{:?}", o.objective) };
    let name = |k| state.site(k).map(|s| s.name.clone()).unwrap_or_default();
    assert_eq!((name(a).as_str(), name(b).as_str()), ("Helsinki", "Tallinn"));
    assert!(
        state
            .objective_met(&o.objective, &crate::Progress { sub_sunk: true, ..Default::default() })
    );
}

/// A Ukraine campaign on its terrain (with its supply roads), munitions on.
fn road_campaign() -> CampaignState {
    let mut c = campaign_on_terrain("ukraine", 9);
    c.rules = Some(CampaignRules::default());
    c.tick(1.0, &WorldView::default(), &[]);
    c
}

fn airfield_named(c: &CampaignState, name: &str) -> ObjectId {
    c.sites
        .iter()
        .find(|s| s.kind == SiteKind::Airfield && s.name == name)
        .unwrap_or_else(|| panic!("no airfield {name}"))
        .object
}

/// The supply convoys launched in some events: (tag, units, route).
fn convoys_launched(ev: &[CampaignEvent]) -> Vec<(u32, Vec<ConvoyUnit>, Vec<[f64; 2]>)> {
    ev.iter()
        .filter_map(|e| match e {
            CampaignEvent::SupplyConvoyLaunched { tag, units, route, .. } => {
                Some((*tag, units.clone(), route.clone()))
            }
            _ => None,
        })
        .collect()
}

fn route_length(route: &[[f64; 2]]) -> f64 {
    route.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
}

#[test]
fn the_enemy_s_bases_along_the_roads_are_supplied_by_truck() {
    let c = road_campaign();
    for name in [
        "Taganrog",
        "Berdiansk",
        "Melitopol",
        "Dzhankoi",
        "Kirovske",
        "Hvardiiske",
        "Saky",
        "Belbek",
    ] {
        assert!(c.road_served(airfield_named(&c, name), Side::Red), "{name}");
    }
    for name in ["Krasnodar", "Millerovo", "Dnipro"] {
        let b = airfield_named(&c, name);
        assert!(!c.road_served(b, Side::Red) && !c.road_served(b, Side::Blue), "{name}");
    }
    // Without the theater's terrain (a coop client's state) there are no roads.
    assert!(campaign("ukraine", 9).road_net().is_none());
}

#[test]
fn a_supply_convoy_delivers_what_its_trucks_get_there_with() {
    let mut c = road_campaign();
    let b = airfield_named(&c, "Melitopol");
    let p = c.production_base(Side::Red).unwrap();
    run_out(&mut c, b, Munition::SamMedium);
    let before = c.available(p, Munition::SamMedium);
    c.tick(1.0, &WorldView::default(), &[]);
    let runs: Vec<_> = c.cargo_runs.iter().filter(|r| r.to == b).cloned().collect();
    assert_eq!(runs.len(), 1, "{runs:?}");
    let r = &runs[0];
    let road = r.road.as_ref().expect("by road");
    assert_eq!(road.trucks(), 3);
    let load = r.load.iter().find(|l| l.0 == Munition::SamMedium).expect("SAMs").1;
    assert_eq!(c.available(p, Munition::SamMedium), before - load);
    // No other while the first is fresh, nor an intercept offer for the other side.
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.cargo_runs.iter().filter(|r| r.to == b).count(), 1);
    assert!(c.board.iter().all(|o| o.objective != Objective::Cargo { tag: r.tag }));
    let mut launched = Vec::new();
    for _ in 0..tuning::SUPPLY_WAIT as i32 + 5 {
        launched.extend(convoys_launched(&c.tick(1.0, &WorldView::default(), &[])));
    }
    let (tag, units, route) = launched.into_iter().find(|l| l.0 == r.tag).expect("it set off");
    assert_eq!(units, road.units);
    // From where R-280 comes in at Rostov, to beside the base.
    let net = c.road_net().unwrap();
    let rostov = &net.nodes[net.node("Rostov").unwrap()];
    assert!((route[0][0] - rostov.x).hypot(route[0][1] - rostov.y) < 1.0);
    let s = c.site(b).unwrap();
    let end = *route.last().unwrap();
    let to = [s.x as f64 * 15.625, (0x8000 - s.y) as f64 * 15.625];
    assert!((end[0] - to[0]).hypot(end[1] - to[1]) < 3000.0);
    // Two of its three trucks get there: two thirds of the load.
    c.tick(1.0, &WorldView::default(), &[Report::SupplyConvoyArrived { tag, trucks: 2 }]);
    assert_eq!(c.available(b, Munition::SamMedium), load * 2 / 3);
    assert!(c.cargo_runs.iter().all(|x| x.tag != tag));
    assert_eq!(c.supply_log.trucks_lost, 1);
}

#[test]
fn a_whole_convoy_lost_is_news_and_does_not_hold_up_the_next() {
    let mut c = road_campaign();
    let b = airfield_named(&c, "Berdiansk");
    run_out(&mut c, b, Munition::SamShort);
    let mut tag = None;
    for _ in 0..tuning::SUPPLY_WAIT as i32 + 5 {
        let ev = c.tick(1.0, &WorldView::default(), &[]);
        tag = tag.or(convoys_launched(&ev)
            .into_iter()
            .find(|l| c.cargo_runs.iter().any(|r| r.tag == l.0 && r.to == b))
            .map(|l| l.0));
    }
    let tag = tag.expect("a convoy");
    let ev = c.tick(1.0, &WorldView::default(), &[Report::SupplyConvoyArrived { tag, trucks: 0 }]);
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("convoy"))),
        "{ev:?}"
    );
    assert_eq!(c.available(b, Munition::SamShort), 0);
    // The next one goes (no cooldown as after a cargo aircraft shot down).
    for _ in 0..(tuning::SUPPLY_SPACING / 60.0) as i32 + 2 {
        c.tick(60.0, &WorldView::default(), &[]);
    }
    assert!(c.cargo_runs.iter().any(|r| r.to == b && r.road.is_some()));
}

#[test]
fn the_kerch_bridge_cut_sends_the_trucks_for_crimea_round_by_the_isthmus() {
    let mut c = road_campaign();
    let b = airfield_named(&c, "Kirovske");
    let net = c.road_net().unwrap().clone();
    let bridge = net.edges.iter().position(|e| e.arch.is_some()).expect("the Kerch bridge");
    let (ax, ay, _) = net.edges[bridge].arch.unwrap();
    let over = |route: &[[f64; 2]]| route.iter().any(|p| (p[0] - ax).hypot(p[1] - ay) < 200.0);
    let before = c.road_route(b).expect("a way to Kirovske");
    assert!(over(&before), "over the bridge from Krymsk");
    let ev = c.tick(1.0, &WorldView::default(), &[Report::RoadCut { edge: bridge }]);
    assert!(
        ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("cut"))),
        "{ev:?}"
    );
    assert_eq!(c.cut_roads, [bridge]);
    let after = c.road_route(b).expect("still a way, the long one");
    assert!(!over(&after));
    let (l0, l1) = (route_length(&before), route_length(&after));
    assert!(l1 > 1.3 * l0, "{l0} -> {l1}");
    // For good: a save keeps it.
    let back: CampaignState = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(back.cut_roads, [bridge]);
}

#[test]
fn trucks_that_turn_back_bring_their_loads_back() {
    let mut c = road_campaign();
    let b = airfield_named(&c, "Belbek");
    let p = c.production_base(Side::Red).unwrap();
    run_out(&mut c, b, Munition::SamShort);
    let full = c.available(p, Munition::SamShort);
    let mut tag = None;
    for _ in 0..tuning::SUPPLY_WAIT as i32 + 5 {
        let ev = c.tick(1.0, &WorldView::default(), &[]);
        tag = tag.or(convoys_launched(&ev)
            .into_iter()
            .find(|l| c.cargo_runs.iter().any(|r| r.tag == l.0 && r.to == b))
            .map(|l| l.0));
    }
    let tag = tag.expect("a convoy");
    let load = c.cargo_runs.iter().find(|r| r.tag == tag).unwrap().load.clone();
    let n = load.iter().find(|l| l.0 == Munition::SamShort).unwrap().1;
    let at_pool = c.available(p, Munition::SamShort);
    c.tick(1.0, &WorldView::default(), &[Report::SupplyTurnedBack { tag, trucks: 3 }]);
    assert_eq!(c.available(p, Munition::SamShort), at_pool + n);
    c.tick(1.0, &WorldView::default(), &[Report::SupplyConvoyArrived { tag, trucks: 0 }]);
    assert_eq!(c.supply_log.trucks_lost, 0);
    assert!(full >= at_pool);
}

#[test]
fn convoys_due_together_set_off_apart() {
    let mut c = road_campaign();
    for name in ["Melitopol", "Berdiansk"] {
        let b = airfield_named(&c, name);
        run_out(&mut c, b, Munition::SamShort);
        run_out(&mut c, b, Munition::SamMedium);
    }
    let mut at = Vec::new();
    for _ in 0..tuning::SUPPLY_WAIT as i32 + 120 {
        let ev = c.tick(1.0, &WorldView::default(), &[]);
        at.extend(convoys_launched(&ev).iter().map(|_| c.clock));
    }
    assert!(at.len() >= 2, "{at:?}");
    assert!(at.windows(2).all(|w| w[1] - w[0] >= tuning::SUPPLY_GAP_S - 1.0), "{at:?}");
}

/// Enemy aircraft keep killing the units by a friendly place: with materiel to spare the
/// command orders a Gepard there (and pays for it), its cargo goes on the board; a kill with
/// no enemy aircraft near does not count, and no second site goes up beside the first.
#[test]
fn the_command_builds_air_defence_where_units_die_to_air_attack() {
    let mut c = ai_campaign();
    let k = c
        .places
        .iter()
        .position(|p| {
            p.owner == Side::Blue
                && c.deploy_refusal(p.x, p.y + 0x100, DefenceKind::Gepard, &[]).is_none()
        })
        .expect("a friendly place with room");
    let (x, y) = (c.places[k].x, c.places[k].y);
    let mut view = WorldView {
        units: vec![GroundView::gun(x + 0x40, y, Side::Blue, false)],
        ..WorldView::default()
    };
    c.blue.materiel = 50.0;
    c.tick(1.0, &view, &[Report::AaaDestroyed { index: 0, by: None }]);
    assert_eq!(c.places[k].air_hits, 0, "nothing in the air near it");
    view.flights = vec![FlightView { x: x + 0x60, y, side: Side::Red, tag: 7 }];
    for _ in 0..tuning::AUTO_SITE_HITS {
        c.tick(1.0, &view, &[Report::AaaDestroyed { index: 0, by: None }]);
    }
    assert_eq!(c.places[k].air_hits, tuning::AUTO_SITE_HITS);
    let own = |c: &CampaignState| {
        c.deployments.iter().filter(|d| d.by.is_none() && d.side() == Side::Blue).count()
    };
    assert_eq!(own(&c), 0, "not while materiel is short");
    c.blue.materiel = 150.0;
    let ev = c.tick(1.0, &view, &[]);
    let d = c.deployments.iter().find(|d| d.by.is_none()).expect("a site ordered").clone();
    assert_eq!(d.kind, DefenceKind::Gepard);
    assert!(dist(d.x - x, d.y - y) <= tuning::AUTO_SITE_COVER);
    assert!(c.blue.materiel < 150.0 - tuning::AUTO_SITE_COST_GEPARD + 1.0, "{}", c.blue.materiel);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(_))));
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    assert!(
        c.board
            .iter()
            .any(|o| matches!(o.objective, Objective::Logistics { site, .. } if site == d.id))
    );
    c.blue.materiel = 300.0;
    c.tick(1.0, &view, &[]);
    assert_eq!(own(&c), 1, "the place is covered now");
}

/// The command's own sites take turns: after a Gepard, a NASAMS battery, though the hourly
/// purchase keeps materiel under the reserve.
#[test]
fn the_command_orders_nasams_too() {
    let mut c = ai_campaign();
    let room = |c: &CampaignState, p: &crate::Place| {
        p.owner == Side::Blue
            && c.deploy_refusal(p.x, p.y + 0x100, DefenceKind::Nasams, &[]).is_none()
    };
    let a = c.places.iter().position(|p| room(&c, p)).expect("a friendly place with room");
    let b = c
        .places
        .iter()
        .position(|p| {
            room(&c, p)
                && dist(p.x - c.places[a].x, p.y - c.places[a].y) > tuning::AUTO_SITE_COVER * 2
        })
        .expect("a second one far from it");
    let mut kinds = Vec::new();
    for k in [a, b] {
        let (x, y) = (c.places[k].x, c.places[k].y);
        let view = WorldView {
            units: vec![GroundView::gun(x + 0x40, y, Side::Blue, false)],
            flights: vec![FlightView { x: x + 0x60, y, side: Side::Red, tag: 7 }],
            ..WorldView::default()
        };
        c.blue.materiel = 50.0;
        for _ in 0..tuning::AUTO_SITE_HITS {
            c.tick(1.0, &view, &[Report::AaaDestroyed { index: 0, by: None }]);
        }
        c.blue.materiel = 150.0;
        c.tick(1.0, &view, &[]);
        let d = c.deployments.iter().filter(|d| d.by.is_none()).last().expect("a site ordered");
        assert!(dist(d.x - x, d.y - y) <= tuning::AUTO_SITE_COVER);
        kinds.push(d.kind);
    }
    assert_eq!(kinds, [DefenceKind::Gepard, DefenceKind::Nasams]);
}

/// While one or two players are on, the friendly side's AI earns `BLUE_FEW_PLAYERS` times its
/// income; with four the bonus is gone and both sides follow the players' tempo alike.
#[test]
fn the_friendly_ai_earns_more_while_few_players_are_on() {
    let mut c = ai_campaign();
    let (places, cities) = c.producers(Side::Blue);
    let base = (tuning::INCOME_BASE
        + tuning::INCOME_PLACE * places as f64
        + tuning::INCOME_CITY * cities as f64)
        * c.friendly_relief();
    assert!((c.income(Side::Blue) - base * tuning::BLUE_FEW_PLAYERS).abs() < 1e-9);
    c.crew.level = 2.0;
    assert!((c.income(Side::Blue) - base * tuning::BLUE_FEW_PLAYERS).abs() < 1e-9);
    c.crew.level = 3.0;
    let half = 1.0 + (tuning::BLUE_FEW_PLAYERS - 1.0) / 2.0;
    assert!((c.income(Side::Blue) - base * half).abs() < 1e-9);
    c.crew.level = 4.0;
    assert!((c.income(Side::Blue) - base * c.pace()).abs() < 1e-9);
    // Without the AI flying the boards (an older campaign), as before.
    let mut old = campaign("central_europe", 3);
    old.tick(1.0, &WorldView::default(), &[]);
    assert!((old.income(Side::Blue) - base).abs() < 1e-9);
}

/// With no fighters left the friendly AI's queue does not stall behind a jet mission: its
/// helicopters fly what they reach.
#[test]
fn the_friendly_ai_flies_its_helicopters_while_its_fighters_are_out() {
    let mut c = ai_campaign();
    c.blue.fighters = 0;
    // A close air support offer 60 km from its base: beyond the helicopters' usual reach.
    let k = c.board.iter().position(|o| ai_flown(o.kind)).expect("an offer");
    let b = c.site(c.board[k].base).unwrap();
    let (bx, by) = (b.x, b.y);
    let o = &mut c.board[k];
    o.kind = MissionKind::Cas;
    o.objective = Objective::Cas { place: 0, aaa: Vec::new() };
    (o.x, o.y) = (bx + tuning::AI_HELO_RANGE * 3 / 2, by);
    let id = o.id;
    // (The same board all along, before the hourly purchase of aircraft.)
    c.board_at = f64::MAX;
    for _ in 0..40 * 60 {
        c.tick(1.0, &WorldView::default(), &[]);
    }
    let blue: Vec<&AiMission> = c.ai_missions.iter().filter(|m| m.side == Side::Blue).collect();
    assert!(blue.iter().any(|m| m.offer.id == id), "{:?}", c.ai_schedule(Side::Blue));
    assert!(blue.iter().all(|m| m.airframe.helicopter()), "{blue:?}");
}

/// A flight shot down to the last aircraft for nothing: the AI does not send the next one at
/// that offer for `AI_FAILED_WAIT`.
#[test]
fn the_ai_waits_before_it_tries_an_offer_that_cost_a_whole_flight() {
    let mut c = ai_campaign();
    let mut launched = None;
    for _ in 0..30 * 60 {
        let ev = c.tick(1.0, &WorldView::default(), &[]);
        launched = ev.iter().find_map(|e| match e {
            CampaignEvent::AiMissionLaunched { id, side: Side::Blue, .. } => Some(*id),
            _ => None,
        });
        if launched.is_some() {
            break;
        }
    }
    let id = launched.expect("a friendly AI flight");
    // Its other aircraft up too, then all shot down.
    for _ in 0..60 {
        c.tick(1.0, &WorldView::default(), &[]);
    }
    let m = c.ai_missions.iter().find(|m| m.id == id).unwrap().clone();
    let lost: Vec<Report> = m
        .tags
        .iter()
        .map(|&tag| Report::FlightDestroyed { tag, side: Side::Blue, x: 0, y: 0, by: None })
        .collect();
    c.tick(1.0, &WorldView::default(), &lost);
    let m = c.ai_missions.iter().find(|m| m.id == id).expect("remembered").clone();
    assert!(m.wiped_out() && !m.open());
    let offer = c.board.iter().find(|o| o.id == m.offer.id).expect("still on the board").clone();
    if let Some(at) = c.ai_launch_at(&offer) {
        assert!(at >= m.ended.unwrap() + tuning::AI_FAILED_WAIT, "{at} {:?}", m.ended);
    }
    for _ in 0..40 * 60 {
        c.tick(1.0, &WorldView::default(), &[]);
    }
    assert!(!c.ai_missions.iter().any(|x| x.offer.id == offer.id && x.open()));
}

/// Enemy aircraft over a friendly place whose units they are killing scramble a CAP from the
/// nearest airfield, its orbit over the place.
#[test]
fn a_place_under_air_attack_gets_air_cover() {
    let mut c = ai_campaign();
    let bases: Vec<(ObjectId, i32, i32)> =
        c.bases(Side::Blue).into_iter().filter_map(|b| c.site(b).map(|s| (b, s.x, s.y))).collect();
    let near_base = |x: i32, y: i32| bases.iter().map(|b| dist(b.1 - x, b.2 - y)).min().unwrap();
    let k = c
        .places
        .iter()
        .position(|p| {
            let d = near_base(p.x, p.y);
            p.owner == Side::Blue && d > tuning::AI_CAP_TRIGGER + 0x200 && d <= tuning::AI_CAP_REACH
        })
        .expect("a friendly place away from the airfields");
    let (x, y) = (c.places[k].x, c.places[k].y);
    let base = bases.iter().min_by_key(|b| dist(b.1 - x, b.2 - y)).unwrap().0;
    let view = WorldView {
        flights: vec![FlightView { x: x + 0x100, y, side: Side::Red, tag: 7 }],
        ..WorldView::default()
    };
    let ev = c.tick(1.0, &view, &[]);
    assert!(caps_from(&ev, base).is_empty(), "nothing lost there yet");
    c.places[k].air_hits = 1;
    c.places[k].air_struck_at = Some(c.clock);
    let ev = c.tick(1.0, &view, &[]);
    assert!(!caps_from(&ev, base).is_empty());
    let at = ev
        .iter()
        .find_map(|e| match e {
            CampaignEvent::LaunchFighters { x, y, .. } => Some((*x, *y)),
            _ => None,
        })
        .unwrap();
    assert!(dist(at.0 - x, at.1 - y) <= tuning::AI_CAP_STATION, "{at:?}");
}

/// Several enemy jets on their way to a friendly place far from any airfield scramble fighters
/// from the airfields in reach before they strike; jets passing by, or one far off, do not.
#[test]
fn jets_on_their_way_to_a_place_call_a_cap() {
    let launched = |jets: u32, toward: bool| {
        let mut c = ai_campaign();
        let bases: Vec<(i32, i32)> = c
            .bases(Side::Blue)
            .into_iter()
            .filter_map(|b| c.site(b).map(|s| (s.x, s.y)))
            .collect();
        let near = |x: i32, y: i32| bases.iter().map(|b| dist(b.0 - x, b.1 - y)).min().unwrap();
        // From 70 km off, away from every airfield.
        let (x, y, dx, dy) = c
            .places
            .iter()
            .filter(|p| p.owner == Side::Blue && near(p.x, p.y) <= tuning::AI_CAP_REACH)
            .flat_map(|p| [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(a, b)| (p.x, p.y, a, b)))
            .find(|&(x, y, dx, dy)| near(x + dx * 0x1180, y + dy * 0x1180) > 0xA80)
            .expect("a place to come at");
        let mut n = 0;
        for k in 0..25 {
            // 200 m/s.
            let way = 0x1180 - k * 13;
            let flights = (0..jets)
                .map(|j| {
                    let side = j as i32 * 0x20;
                    let (x, y) = if toward {
                        (x + dx * way + dy * side, y + dy * way + dx * side)
                    } else {
                        let along = k * 13 + side;
                        (x + dx * 0x1180 + dy * along, y + dy * 0x1180 + dx * along)
                    };
                    FlightView { x, y, side: Side::Red, tag: 700 + j }
                })
                .collect();
            let view = WorldView { flights, ..Default::default() };
            n += c
                .tick(1.0, &view, &[])
                .iter()
                .filter(|e| matches!(e, CampaignEvent::LaunchFighters { side: Side::Blue, .. }))
                .count();
            if n > 0 {
                break;
            }
        }
        n
    };
    let n = launched(4, true);
    assert!((2..=4).contains(&n), "{n} against four");
    assert_eq!(launched(4, false), 0, "passing by");
    assert_eq!(launched(1, true), 0, "one, far off");
}

/// Theaters that start the friendly side far outnumbered help it; the even ones hardly.
#[test]
fn an_outnumbered_friendly_side_gets_help() {
    let mut seen = Vec::new();
    for code in [
        "libya",
        "persian_gulf",
        "north_cape",
        "central_europe",
        "vietnam",
        "middle_east",
        "desert_storm",
        "cuba",
        "korea",
        "ukraine",
        "gulf_of_finland",
        "suwalki",
    ] {
        let c = campaign(code, 0);
        seen.push(format!(
            "{code}: {:?} underdog {:.2} fighters {} limits {:?}",
            c.start,
            c.underdog(),
            c.blue.fighters,
            c.aircraft_limits(Side::Blue)
        ));
    }
    let all = seen.join("\n");
    println!("{all}");
    let of = |code: &str| campaign(code, 0).underdog();
    for even in ["central_europe", "gulf_of_finland", "suwalki"] {
        assert!(of(even) < 1.1, "{all}");
    }
    for outnumbered in ["korea", "cuba", "libya"] {
        assert!(of(outnumbered) > 1.5, "{all}");
    }
    assert_eq!(campaign("central_europe", 0).garrison_extra(), 0);
    assert!(campaign("korea", 0).garrison_extra() >= 2);
    let mut c = campaign("korea", 0);
    let k = c.underdog();
    assert_eq!(c.blue.fighters, (tuning::FIGHTERS_START as f64 * k).round() as u32);
    // Ground lost: help on top, the enemy's offensive slower, repairs faster.
    assert_eq!(c.comeback(), 1.0);
    let every = c.offensive_paced(3600.0);
    let p = c.places.iter().position(|p| p.owner == Side::Blue).unwrap();
    c.places[p].owner = Side::Red;
    assert!(c.comeback() > 1.0 && c.comeback() <= tuning::COMEBACK_MAX);
    assert!(c.offensive_paced(3600.0) > every);
    assert!(c.repair_relief(Side::Blue) > 1.0);
    assert_eq!(c.repair_relief(Side::Red), 1.0);
    // An older save without the start measures it on load.
    let mut v = serde_json::to_value(&c).unwrap();
    v.as_object_mut().unwrap().remove("start");
    let mut d: CampaignState = serde_json::from_value(v).unwrap();
    assert_eq!(d.underdog(), 1.0);
    d.after_load();
    assert_eq!(d.start.held[0] as usize, d.held(Side::Blue));
}

/// The battery of `battery_view` with the AI flying the boards, its resupply requested and
/// due: the campaign, the view and the supply base's position.
fn due_resupply(view: impl Fn((i32, i32), (i32, i32)) -> WorldView) -> (CampaignState, WorldView) {
    let (mut c, _, at) = battery_view();
    c.rules = Some(CampaignRules::default());
    let base = c.supply_base(at.0, at.1).unwrap();
    let b = c.site(base).map(|s| (s.x, s.y)).unwrap();
    let view = view(b, at);
    request(&mut c, at);
    c.tick(1.0, &view, &[]);
    (c, view)
}

fn supply_launched(ev: &[CampaignEvent]) -> Option<u32> {
    ev.iter().find_map(|e| match e {
        CampaignEvent::SupplyLaunched { tag, .. } => Some(*tag),
        _ => None,
    })
}

/// Enemy guns by the way to a battery: a pair of gunships goes ahead of its resupply
/// helicopter, which follows `HELO_COVER_LEAD` after them.
#[test]
fn gunships_go_ahead_of_a_resupply_past_enemy_guns() {
    let (mut c, view) = due_resupply(|b, at| {
        let mid = ((b.0 + at.0) / 2, (b.1 + at.1) / 2 + 0x40);
        WorldView {
            units: vec![
                GroundView::gun(at.0, at.1, Side::Blue, true),
                GroundView::gun(mid.0, mid.1, Side::Red, true),
            ],
            ..Default::default()
        }
    });
    let ev = c.tick(tuning::SUPPLY_AI_WAIT, &view, &[]);
    assert_eq!(supply_launched(&ev), None, "the helicopter waits for its cover");
    assert_eq!(c.helo_cover.len(), 1);
    let m = c.ai_missions.iter().find(|m| m.id == c.helo_cover[0].mission).expect("gunships");
    assert_eq!((m.side, m.offer.kind), (Side::Blue, MissionKind::Cas));
    assert!(matches!(&m.offer.objective, Objective::Cas { aaa, .. } if aaa == &vec![1]));
    assert!(m.airframe.helicopter(), "{:?}", m.airframe);
    let ev = c.tick(tuning::HELO_COVER_LEAD, &view, &[]);
    assert!(supply_launched(&ev).is_some(), "the helicopter follows them");
    assert!(c.helo_cover.is_empty());
}

/// A SAM site by the way holds the resupply helicopter, for `HELO_HOLD_MAX` at most.
#[test]
fn a_resupply_waits_while_a_sam_site_covers_the_way() {
    let (mut c, view) = due_resupply(|_, at| WorldView {
        units: vec![GroundView::gun(at.0, at.1, Side::Blue, true)],
        ..Default::default()
    });
    let at = (view.units[0].x, view.units[0].y);
    let sam = c
        .sites
        .iter()
        .position(|s| s.kind == SiteKind::Sam && s.alive() && c.owner(s.object) == Some(Side::Red))
        .unwrap();
    (c.sites[sam].x, c.sites[sam].y) = (at.0 + 0x100, at.1);
    let ev = c.tick(tuning::SUPPLY_AI_WAIT, &view, &[]);
    assert_eq!(supply_launched(&ev), None);
    let ev = c.tick(tuning::HELO_HOLD_MAX - 60.0, &view, &[]);
    assert_eq!(supply_launched(&ev), None);
    let ev = c.tick(61.0, &view, &[]);
    assert!(supply_launched(&ev).is_some(), "it flies in the end");
}

/// Enemy fighters about the way: a pair of fighters flies with the resupply helicopter and
/// comes home when it has delivered.
#[test]
fn fighters_fly_with_a_resupply_when_enemy_fighters_are_about() {
    let (mut c, view) = due_resupply(|b, at| WorldView {
        units: vec![GroundView::gun(at.0, at.1, Side::Blue, true)],
        flights: vec![FlightView { x: b.0 + 0x400, y: b.1, side: Side::Red, tag: 999 }],
        ..Default::default()
    });
    let ev = c.tick(tuning::SUPPLY_AI_WAIT, &view, &[]);
    let tag = supply_launched(&ev).expect("launched");
    let escorts: Vec<u32> = ev
        .iter()
        .filter_map(|e| match *e {
            CampaignEvent::LaunchFighters { tag: f, escort, .. } if escort == Some(tag) => Some(f),
            _ => None,
        })
        .collect();
    assert_eq!(escorts.len(), tuning::HELO_ESCORTS);
    let flights = escorts
        .iter()
        .map(|&f| FlightView { x: 0, y: 0, side: Side::Blue, tag: f })
        .chain(view.flights.iter().copied())
        .collect();
    let view = WorldView { flights, ..view };
    let ev = c.tick(1.0, &view, &[Report::SupplyDelivered { tag }]);
    for f in escorts {
        assert!(ev.contains(&CampaignEvent::Recall { tag: f }), "{f} recalled: {ev:?}");
    }
}

// ------------------------------------------------------------------- strategic facilities

const THEATERS: [(&str, usize); 12] = [
    ("libya", 0),
    ("persian_gulf", 1),
    ("north_cape", 2),
    ("central_europe", 3),
    ("vietnam", 4),
    ("middle_east", 5),
    ("desert_storm", 6),
    ("cuba", 7),
    ("korea", 8),
    ("ukraine", 9),
    ("gulf_of_finland", 10),
    ("suwalki", 11),
];

/// Every side with places gets one drone factory, tank factory and headquarters, an ammo
/// storage at each airfield, fuel depots and power plants, all on dry land; the same each time.
#[test]
fn facilities_stand_on_land_on_every_theater() {
    for (code, index) in THEATERS {
        let mut c = campaign_on_terrain(code, index);
        c.ensure_facilities(&[]);
        let mut again = campaign_on_terrain(code, index);
        again.ensure_facilities(&[]);
        assert_eq!(c.facilities, again.facilities, "{code}");
        let t = c.terrain.0.clone().unwrap();
        for f in &c.facilities {
            assert!(!t.is_water(f.x, f.y), "{code}: {:?} in the water at {}, {}", f.kind, f.x, f.y);
        }
        for side in [Side::Blue, Side::Red] {
            if c.held(side) == 0 {
                continue;
            }
            let n = |k| c.facilities_of(side, k).count();
            for k in [FacilityKind::DroneFactory, FacilityKind::TankFactory] {
                assert_eq!(n(k), 1, "{code} {side:?} {k:?}");
            }
            let hq = side == Side::Red || !c.no_friendly_hq();
            assert_eq!(n(FacilityKind::Headquarters), hq as usize, "{code} {side:?}");
            let fields = c
                .sites
                .iter()
                .filter(|s| s.kind == SiteKind::Airfield && s.place.is_some())
                .filter(|s| c.owner(s.object) == Some(side))
                .count();
            assert_eq!(n(FacilityKind::AmmoStorage), fields, "{code} {side:?}");
            assert!(n(FacilityKind::FuelDepot) <= tuning::FUEL_DEPOTS_MAX, "{code} {side:?}");
            assert!((1..=tuning::POWER_PLANTS.1).contains(&n(FacilityKind::PowerPlant)), "{code}");
            eprintln!(
                "{code} {side:?}: {} fuel depots, {} power plants, {} ammo storages",
                n(FacilityKind::FuelDepot),
                n(FacilityKind::PowerPlant),
                fields
            );
        }
    }
}

/// A facility's unit destroyed puts it out of action for its days, then it is back.
#[test]
fn a_destroyed_facility_is_back_after_its_days() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let f = c.facilities_of(Side::Red, FacilityKind::FuelDepot).next().unwrap().clone();
    let view = WorldView {
        units: vec![GroundView {
            facility: Some(f.id),
            ..GroundView::gun(f.x, f.y, Side::Red, false)
        }],
        ..Default::default()
    };
    let ev = c.tick(1.0, &view, &[Report::AaaDestroyed { index: 0, by: Some(P0) }]);
    assert!(ev.contains(&CampaignEvent::FacilityDestroyed { id: f.id }));
    // Reported again (by another pilot): once is enough.
    let ev = c.tick(1.0, &view, &[Report::AaaDestroyed { index: 0, by: None }]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::FacilityDestroyed { .. })));
    assert!(!c.facility(f.id).unwrap().alive());
    // A gun's loss is not counted against the place.
    assert!(c.places.iter().all(|p| p.guns_lost == 0));
    let day = c.game_days(tuning::FUEL_DEPOT_DAYS);
    assert_eq!(day, 3600.0);
    c.tick(day - 10.0, &WorldView::default(), &[]);
    assert!(!c.facility(f.id).unwrap().alive());
    let ev = c.tick(20.0, &WorldView::default(), &[]);
    assert!(ev.contains(&CampaignEvent::FacilityRestored { id: f.id }));
    assert!(c.facility(f.id).unwrap().alive());
}

/// An in-game day follows the sky's clock, within limits.
#[test]
fn game_days_follow_the_sky() {
    let mut c = campaign("central_europe", 3);
    assert_eq!(c.game_days(3.0), 3.0 * 3600.0);
    c.setup.sky_ratio = 1.0;
    assert_eq!(c.game_days(1.0), 86_400.0 / tuning::FACILITY_SKY_MIN);
    c.setup.sky_ratio = 0.0;
    assert!(c.game_days(1.0).is_finite());
    c.setup.sky_ratio = 1000.0;
    assert_eq!(c.game_days(1.0), 86_400.0 / tuning::FACILITY_SKY_MAX);
}

/// An older save without facilities gets them when the host places them.
#[test]
fn an_older_save_gets_facilities() {
    let mut c = campaign("central_europe", 3);
    let json = serde_json::to_string(&c).unwrap();
    assert!(!json.contains("\"facilities\""));
    c = serde_json::from_str(&json).unwrap();
    c.ensure_facilities(&[]);
    assert!(!c.facilities.is_empty());
    let placed = c.facilities.clone();
    let mut d: CampaignState = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    d.ensure_facilities(&[]);
    assert_eq!(d.facilities, placed);
}

/// A place taken: the facilities in its ground change sides (the factory too: the side that
/// lost it makes nothing more); a headquarters there is overrun and built again in its side's
/// rear.
#[test]
fn facilities_change_hands_with_the_front() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let ammo = c.facilities_of(Side::Red, FacilityKind::AmmoStorage).next().unwrap().clone();
    let place = ammo.place.unwrap();
    let (px, py) = (c.places[place as usize].x, c.places[place as usize].y);
    // The red tank factory and headquarters moved next to that place.
    let factory = c.facilities_of(Side::Red, FacilityKind::TankFactory).next().unwrap().id;
    let hq = c.facilities_of(Side::Red, FacilityKind::Headquarters).next().unwrap().id;
    for (id, dx) in [(factory, 0x60), (hq, -0x60)] {
        let f = c.facilities.iter_mut().find(|f| f.id == id).unwrap();
        (f.x, f.y) = (px + dx, py);
    }
    assert!(c.factory_works(Side::Red, FacilityKind::TankFactory));
    let mut ev = Vec::new();
    c.capture_place(place, Side::Blue, &mut ev);
    assert_eq!(c.facility_side(c.facility(ammo.id).unwrap()), Side::Blue);
    assert_eq!(c.facility_side(c.facility(factory).unwrap()), Side::Blue);
    assert!(ev.contains(&CampaignEvent::FacilityChanged { id: factory }));
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("is ours now"))));
    // The enemy has lost its only tank factory: no more armour for it.
    assert!(!c.factory_works(Side::Red, FacilityKind::TankFactory));
    assert_eq!(c.armour_rate(Side::Red), 0.0);
    // Its headquarters never changes hands: overrun, it is built again in the rear.
    assert!(ev.contains(&CampaignEvent::FacilityMoved { id: hq }));
    let f = c.facility(hq).unwrap();
    assert_eq!(c.facility_side(f), Side::Red);
    assert!(!f.alive());
    assert_eq!(c.territory(f.x, f.y), Some(Side::Red));
}

/// A headquarters the front came near moves back, standing.
#[test]
fn a_headquarters_keeps_away_from_the_front() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let hq = c.facilities_of(Side::Red, FacilityKind::Headquarters).next().unwrap().id;
    // Within reach of a friendly place, still in its own ground.
    let p = c.front(Side::Red)[0];
    let (bx, by) = (c.places[p as usize].x, c.places[p as usize].y);
    let enemy = c
        .places
        .iter()
        .filter(|q| q.owner == Side::Red)
        .min_by_key(|q| dist(q.x - bx, q.y - by))
        .unwrap()
        .clone();
    // Just past the middle, on the enemy's side.
    let d = dist(enemy.x - bx, enemy.y - by);
    let t = (d / 2 + 0x100) as f64 / d as f64;
    assert!(d / 2 + 0x100 < tuning::HQ_FRONT_CLEAR);
    let f = c.facilities.iter_mut().find(|f| f.id == hq).unwrap();
    (f.x, f.y) = (bx + ((enemy.x - bx) as f64 * t) as i32, by + ((enemy.y - by) as f64 * t) as i32);
    assert_eq!(c.territory(c.facility(hq).unwrap().x, c.facility(hq).unwrap().y), Some(Side::Red));
    // (Looked at whenever a place changes hands.)
    let mut ev = Vec::new();
    c.keep_headquarters_back(&mut ev);
    assert!(ev.contains(&CampaignEvent::FacilityMoved { id: hq }), "{ev:?}");
    let f = c.facility(hq).unwrap();
    assert!(f.alive());
    let front = c
        .places
        .iter()
        .filter(|q| q.owner == Side::Blue)
        .map(|q| dist(q.x - f.x, q.y - f.y))
        .min()
        .unwrap();
    assert!(front >= tuning::HQ_FRONT_CLEAR, "{front}");
}

/// The friendly side far outnumbered at the start has no headquarters (and no penalty for
/// it); its factories it has.
#[test]
fn an_outnumbered_friendly_side_has_no_headquarters() {
    let mut c = campaign("central_europe", 3);
    c.start.strength = [10.0, 10.0 * tuning::HQ_OMIT_RATIO];
    c.ensure_facilities(&[]);
    assert_eq!(c.facilities_of(Side::Blue, FacilityKind::Headquarters).count(), 0);
    assert_eq!(c.facilities_of(Side::Red, FacilityKind::Headquarters).count(), 1);
    assert_eq!(c.facilities_of(Side::Blue, FacilityKind::DroneFactory).count(), 1);
    assert_eq!(c.hq_slow(Side::Blue), 1.0);
}

/// A Ukraine campaign keeping munitions at its bases, its facilities placed.
fn ukraine_stocked() -> CampaignState {
    let mut c = campaign("ukraine", 9);
    c.rules = Some(CampaignRules::default());
    c.ensure_facilities(&[]);
    c.tick(1.0, &WorldView::default(), &[]);
    c
}

/// Drones are made at the production base while the drone factory stands; with it destroyed
/// none are made and none are shipped.
#[test]
fn the_drone_factory_makes_the_drones() {
    let mut c = ukraine_stocked();
    let p = c.production_base(Side::Blue).unwrap();
    let before = c.stocks[&p].counts[&Munition::Fp2];
    c.tick(1800.0, &WorldView::default(), &[]);
    let made = c.stocks[&p].counts[&Munition::Fp2] - before;
    assert!((made - tuning::DRONES_PER_HOUR[1] / 2.0).abs() < 0.01, "{made}");
    let f = c.facilities_of(Side::Blue, FacilityKind::DroneFactory).next().unwrap().id;
    let mut ev = Vec::new();
    c.facility_destroyed(f, None, &mut ev);
    assert!(!c.made(Munition::Fp2) && c.made(Munition::Geran) && c.made(Munition::Aim120));
    assert_eq!(c.production_rate(Munition::Stork), 0.0);
    // A base out of FP-2s gets no cargo of them.
    let b = other_base(&c, Side::Blue);
    let n = c.available(b, Munition::Fp2);
    c.draw(b, Munition::Fp2, n);
    let n = c.available(b, Munition::Aim120);
    c.draw(b, Munition::Aim120, n);
    let at = c.stocks[&p].counts[&Munition::Fp2];
    c.tick(60.0, &WorldView::default(), &[]);
    assert_eq!(c.stocks[&p].counts[&Munition::Fp2], at);
    let run = c.cargo_runs.iter().find(|r| r.to == b).expect("a cargo run for the AIM-120s");
    assert!(run.load.iter().all(|l| !l.0.drone()), "{:?}", run.load);
    // Three days on it makes them again.
    c.tick(c.game_days(tuning::FACTORY_DAYS), &WorldView::default(), &[]);
    assert!(c.made(Munition::Fp2));
}

/// The enemy's drone waves take their Gerans from the base they leave from; with none left
/// there are no waves.
#[test]
fn drone_waves_need_gerans() {
    let mut c = ukraine_stocked();
    for (_, s) in c.stocks.iter_mut().filter(|(_, s)| s.side == Some(Side::Red)) {
        s.counts.insert(Munition::Geran, 0.0);
    }
    let f = c.facilities_of(Side::Red, FacilityKind::DroneFactory).next().unwrap().id;
    let mut ev = Vec::new();
    c.facility_destroyed(f, None, &mut ev);
    for _ in 0..8 {
        c.tick(c.offensive_paced(tuning::DRONES_EVERY[1]), &WorldView::default(), &[]);
    }
    assert!(c.raids.iter().all(|r| !r.drones), "a drone wave without drones");
    // Stocked again: a wave goes, its drones out of the stock.
    let from: Vec<ObjectId> =
        c.stocks.iter().filter(|(_, s)| s.side == Some(Side::Red)).map(|(&b, _)| b).collect();
    for b in &from {
        c.stocks.get_mut(b).unwrap().counts.insert(Munition::Geran, 6.0);
    }
    let mut launched = None;
    for _ in 0..8 {
        let ev = c.tick(c.offensive_paced(tuning::DRONES_EVERY[1]), &WorldView::default(), &[]);
        launched = launched.or(ev.iter().find_map(|e| match e {
            CampaignEvent::RaidLaunched { from, tags, drones: true, .. } => {
                Some((*from, tags.len()))
            }
            _ => None,
        }));
    }
    let (base, n) = launched.expect("a drone wave");
    assert_eq!(n, tuning::DRONE_WAVE);
    assert!(c.available(base, Munition::Geran) < 6);
}

/// The tank factory fills the armour reserve, up to its most; destroyed, it makes none.
#[test]
fn the_tank_factory_fills_the_armour_reserve() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    c.armour = [0.0; 2];
    c.tick(1800.0, &WorldView::default(), &[]);
    assert_eq!(c.armour_reserve(Side::Blue), (tuning::ARMOUR_PER_HOUR / 2.0) as u32);
    let f = c.facilities_of(Side::Blue, FacilityKind::TankFactory).next().unwrap().id;
    let mut ev = Vec::new();
    c.facility_destroyed(f, None, &mut ev);
    let before = c.armour[0];
    c.tick(3600.0, &WorldView::default(), &[]);
    assert_eq!(c.armour[0], before);
    assert!(c.armour[1] > 0.0, "the enemy's factory works on");
    c.tick(c.game_days(tuning::FACTORY_DAYS), &WorldView::default(), &[]);
    c.tick(10.0 * 3600.0, &WorldView::default(), &[]);
    assert_eq!(c.armour[0], tuning::ARMOUR_RESERVE_MAX);
}

/// A convoy takes its tanks and infantry fighting vehicles out of the reserve: without them it
/// waits (and the players hear of it once).
#[test]
fn a_convoy_needs_armour_in_reserve() {
    let mut c = campaign_on_terrain("ukraine", 9);
    c.ensure_facilities(&[]);
    c.armour = [2.0, 30.0];
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    let sides: Vec<Side> = ev
        .iter()
        .filter_map(|e| match e {
            CampaignEvent::ConvoyLaunched { side, .. } => Some(*side),
            _ => None,
        })
        .collect();
    assert_eq!(sides, [Side::Red]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("tanks"))));
    assert!(c.armour[1] <= 24.0 + 0.1);
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::Message(t) if t.contains("tanks"))));
    c.armour[0] = 10.0;
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::ConvoyLaunched { side: Side::Blue, .. })));
    assert!(c.armour[0] < 5.0);
}

/// A garrison's lost tank is replaced out of the reserve: with none there, it waits.
#[test]
fn a_garrison_waits_for_armour() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let f = c.facilities_of(Side::Red, FacilityKind::TankFactory).next().unwrap().id;
    let mut ev = Vec::new();
    c.facility_destroyed(f, None, &mut ev);
    c.armour[1] = 0.0;
    let k = c.places.iter().position(|p| p.owner == Side::Red).unwrap();
    c.places[k].armour_lost = 1;
    c.places[k].armour_repair_at = Some(0.0);
    let ev = c.tick(10.0, &WorldView::default(), &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::ArmourRepaired { .. })));
    assert_eq!(c.places[k].armour_lost, 1);
    c.armour[1] = 1.0;
    c.tick(tuning::ARMOUR_WAIT, &WorldView::default(), &[]);
    assert_eq!(c.places[k].armour_lost, 0);
    assert_eq!(c.armour_reserve(Side::Red), 0);
}

/// An airfield's ammo storage destroyed: its munitions are gone, and none come or are kept
/// there until it is rebuilt a day later.
#[test]
fn an_ammo_storage_destroyed_empties_its_airfield() {
    let mut c = ai_campaign();
    c.ensure_facilities(&[]);
    let b = other_base(&c, Side::Blue);
    let f = c.facilities.iter().find(|f| f.airfield == Some(b)).expect("its storage").id;
    assert!(c.available(b, Munition::Aim120) > 0);
    let mut ev = Vec::new();
    c.facility_destroyed(f, None, &mut ev);
    assert!(c.store_down(b));
    for &m in Munition::of_side(Side::Blue) {
        assert_eq!(c.available(b, m), 0, "{m:?}");
    }
    // Landed aircraft's weapons have nowhere to go; no cargo is flown in.
    c.put_back(b, Munition::Aim120, 4);
    assert_eq!(c.available(b, Munition::Aim120), 0);
    c.tick(60.0, &WorldView::default(), &[]);
    assert!(c.cargo_runs.iter().all(|r| r.to != b), "{:?}", c.cargo_runs);
    // Rebuilt: it is supplied again.
    c.tick(c.game_days(tuning::AMMO_STORAGE_DAYS), &WorldView::default(), &[]);
    assert!(!c.store_down(b));
    c.tick(60.0, &WorldView::default(), &[]);
    assert!(c.cargo_runs.iter().any(|r| r.to == b));
}

/// Knocks out a side's power plant and fuel depot nearest to (x, y).
fn cut_off(c: &mut CampaignState, side: Side, x: i32, y: i32, power: bool, fuel: bool) {
    let mut ev = Vec::new();
    for (kind, on) in [(FacilityKind::PowerPlant, power), (FacilityKind::FuelDepot, fuel)] {
        if on {
            let id = c.nearest_facility(side, kind, x, y).unwrap().id;
            c.facility_destroyed(id, None, &mut ev);
        }
    }
}

/// An air defence unit is offline with both its power plant and its fuel depot destroyed.
#[test]
fn air_defence_runs_on_power_and_fuel() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    // A place with a city.
    let p = c
        .places
        .iter()
        .find(|p| {
            p.owner == Side::Red
                && p.members.iter().any(|&o| c.site(o).is_some_and(|s| s.kind == SiteKind::City))
        })
        .unwrap()
        .clone();
    assert_eq!(c.ad_cut(Side::Red, p.x, p.y), 0);
    cut_off(&mut c, Side::Red, p.x, p.y, true, false);
    assert_eq!(c.ad_cut(Side::Red, p.x, p.y), 1);
    assert!(c.dark(Side::Red, p.x, p.y) && !c.dry(Side::Red, p.x, p.y));
    assert!(c.dark_cities().iter().any(|&(x, y)| dist(x - p.x, y - p.y) < tuning::PLACE_MERGE));
    cut_off(&mut c, Side::Red, p.x, p.y, false, true);
    assert_eq!(c.ad_cut(Side::Red, p.x, p.y), 3);
    // The friendly side's are on their own plants and depots.
    let q = c.places.iter().find(|q| q.owner == Side::Blue).unwrap();
    assert_eq!(c.ad_cut(Side::Blue, q.x, q.y), 0);
    let dry = c.dry_areas();
    assert!(dry.iter().any(|&(s, at, r)| s == Side::Red && dist(at.0 - p.x, at.1 - p.y) < r));
}

/// Without power a place's lost guns are replaced more slowly.
#[test]
fn repairs_are_slower_without_power() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let k = c.places.iter().position(|p| p.owner == Side::Red).unwrap();
    let (x, y) = (c.places[k].x, c.places[k].y);
    cut_off(&mut c, Side::Red, x, y, true, false);
    c.places[k].guns_lost = 2;
    c.places[k].guns_repair_at = Some(0.0);
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.places[k].guns_lost, 1);
    let next = c.places[k].guns_repair_at.unwrap() - c.clock;
    let relief = c.repair_relief(Side::Red);
    let want = tuning::REPAIR_GUN * tuning::POWER_SLOW / relief;
    assert!((next - want).abs() < 2.0, "{next} s, not {want}");
}

/// No convoy sets off from a place without fuel.
#[test]
fn no_convoy_without_fuel() {
    let mut c = campaign_on_terrain("ukraine", 9);
    c.ensure_facilities(&[]);
    for p in c.places.clone().iter().filter(|p| p.owner == Side::Blue) {
        if !c.dry(Side::Blue, p.x, p.y) {
            cut_off(&mut c, Side::Blue, p.x, p.y, false, true);
        }
    }
    c.convoys_due();
    let ev = c.tick(1.0, &WorldView::default(), &[]);
    let launched = |side| {
        ev.iter().any(|e| matches!(e, CampaignEvent::ConvoyLaunched { side: s, .. } if *s == side))
    };
    assert!(!launched(Side::Blue) && launched(Side::Red));
}

/// A side's headquarters destroyed: its operations come half as often, its income halves and
/// its fighters scramble later, until it is rebuilt.
#[test]
fn a_destroyed_headquarters_slows_its_side() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let paced = c.offensive_paced(3600.0);
    let income = c.income(Side::Red);
    let base = c.bases(Side::Red)[0];
    assert_eq!(c.scramble_delay(base), 0.0);
    let hq = c.facilities_of(Side::Red, FacilityKind::Headquarters).next().unwrap().id;
    let mut ev = Vec::new();
    c.facility_destroyed(hq, None, &mut ev);
    assert_eq!(c.offensive_paced(3600.0), paced * tuning::HQ_SLOWDOWN);
    assert_eq!(c.income(Side::Red), income * tuning::HQ_INCOME);
    assert_eq!(c.scramble_delay(base), tuning::HQ_SCRAMBLE_DELAY);
    // The friendly side's is untouched.
    assert_eq!(c.hq_slow(Side::Blue), 1.0);
    c.tick(c.game_days(tuning::HEADQUARTERS_DAYS) + 1.0, &WorldView::default(), &[]);
    assert_eq!(c.offensive_paced(3600.0), paced);
}

/// A fighter base scrambles only after its delay (power out) has passed since the threat was
/// first seen.
#[test]
fn a_dark_base_scrambles_late() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let base = c.bases(Side::Red)[0];
    let s = c.site(base).unwrap().clone();
    cut_off(&mut c, Side::Red, s.x, s.y, true, false);
    assert_eq!(c.scramble_delay(base), tuning::POWER_SCRAMBLE_DELAY);
    // Seen all along (each tick).
    let mut waited = 0.0;
    while !c.scramble_ready(base) {
        c.clock += 10.0;
        waited += 10.0;
    }
    assert_eq!(waited, tuning::POWER_SCRAMBLE_DELAY);
    // Out of sight for long, it is forgotten: the next threat waits again.
    c.clock += 60.0;
    assert!(!c.scramble_ready(base));
}

/// A view with every facility's building standing (its unit index: its place in the list).
fn facility_view(c: &CampaignState) -> WorldView {
    let units = c
        .facilities
        .iter()
        .map(|f| GroundView {
            facility: Some(f.id),
            ..GroundView::gun(f.x, f.y, c.facility_side(f), f.alive())
        })
        .collect();
    WorldView { units, ..Default::default() }
}

/// The board offers strikes on the enemy's most valuable facilities in reach, and the enemy's
/// own board on the friendly ones; destroyed, the offer's objective is met.
#[test]
fn the_boards_offer_strikes_on_facilities() {
    let mut c = ai_campaign();
    c.ensure_facilities(&[]);
    // (Late enough into the war for the enemy's: `red_facility_due`.)
    c.clock = 6.0 * 3600.0;
    let view = facility_view(&c);
    c.rebuild_board(&view);
    c.rebuild_red_board(&view);
    let offers: Vec<u32> = c
        .board
        .iter()
        .filter_map(|o| match o.objective {
            Objective::Facility { facility, .. } => Some(facility),
            _ => None,
        })
        .collect();
    assert!(!offers.is_empty() && offers.len() <= tuning::FACILITY_OFFERS, "{offers:?}");
    for &f in &offers {
        assert_eq!(c.facility_side(c.facility(f).unwrap()), Side::Red);
    }
    let o = c.board.iter().find(|o| matches!(o.objective, Objective::Facility { .. })).unwrap();
    assert_eq!(o.kind, MissionKind::Interdiction);
    assert!(o.title.starts_with("Strike - "), "{}", o.title);
    assert!(c.red_board.iter().any(|o| match o.objective {
        Objective::Facility { facility, .. } => {
            c.facility_side(c.facility(facility).unwrap()) == Side::Blue
        }
        _ => false,
    }));
    let objective = o.objective.clone();
    assert!(!c.objective_met(&objective, &Progress::default()));
    let mut ev = Vec::new();
    c.facility_destroyed(offers[0], None, &mut ev);
    assert!(c.objective_met(&objective, &Progress::default()));
    // Gone from the board while it is down.
    let view = facility_view(&c);
    c.rebuild_board(&view);
    assert!(!c.board.iter().any(|o| o.objective == objective));
}

/// Now and then an enemy missile strike goes for a friendly facility.
#[test]
fn missile_strikes_go_for_facilities_too() {
    let mut c = campaign("ukraine", 9);
    c.ensure_facilities(&[]);
    let mut aimed = 0;
    for _ in 0..12 {
        c.missile_strikes.clear();
        let mut ev = Vec::new();
        c.order_red_strike(missile_strikes::StrikeMissile::Kh101, &mut ev);
        let Some(s) = c.missile_strikes.last() else { continue };
        if let Some(f) = s.facility {
            let f = c.facility(f).unwrap();
            assert_eq!(c.facility_side(f), Side::Blue);
            let aims = c.strike_aims(s);
            assert_eq!(aims[0], ((f.x, f.y), None));
            aimed += 1;
        }
    }
    assert!((1..12).contains(&aimed), "{aimed} of 12");
}

/// A place taken gets its garrison's armour out of the new owner's reserve; what the reserve
/// has not, it replaces later.
#[test]
fn a_place_taken_draws_its_garrison_from_the_reserve() {
    let mut c = campaign("central_europe", 3);
    c.ensure_facilities(&[]);
    let place = c.front(Side::Blue)[0];
    c.armour[0] = 1.0;
    let mut ev = Vec::new();
    c.capture_place(place, Side::Blue, &mut ev);
    assert_eq!(c.armour_reserve(Side::Blue), 0);
    assert_eq!(c.places[place as usize].armour_lost, tuning::GARRISON_ARMOUR - 1);
    assert!(c.places[place as usize].armour_repair_at.is_some());
}

/// The enemy goes for the friendly facilities at its own pace, not before the war is a while
/// on and not again for a while after it destroyed one; and for the one it has left alone
/// longest, not the headquarters again each time it is rebuilt.
#[test]
fn the_enemy_strikes_the_friendly_facilities_in_turn() {
    let mut c = ai_campaign();
    c.ensure_facilities(&[]);
    let red_offers = |c: &CampaignState| -> Vec<u32> {
        c.red_board
            .iter()
            .filter_map(|o| match o.objective {
                Objective::Facility { facility, .. } => Some(facility),
                _ => None,
            })
            .collect()
    };
    let view = facility_view(&c);
    c.rebuild_red_board(&view);
    assert!(red_offers(&c).is_empty(), "at the start");
    c.clock = 6.0 * 3600.0;
    c.rebuild_red_board(&view);
    let first = red_offers(&c);
    let hq = c.facility(first[0]).unwrap().clone();
    assert_eq!(hq.kind, FacilityKind::Headquarters);
    let mut ev = Vec::new();
    c.facility_destroyed(hq.id, None, &mut ev);
    c.rebuild_red_board(&facility_view(&c));
    assert!(red_offers(&c).is_empty(), "just after one was destroyed");
    // Rebuilt, and long after: the headquarters is last in line.
    c.clock = c.facility(hq.id).unwrap().back_at.unwrap();
    c.run_facilities(&mut ev);
    c.clock += 6.0 * 3600.0;
    c.rebuild_red_board(&facility_view(&c));
    let next = red_offers(&c);
    assert!(!next.is_empty() && !next.contains(&hq.id), "{next:?}");
}

/// A quick air defence mission: the friendly airfield nearest the enemy is the place defended;
/// a raid on it takes off within `QUICK_LEAD`, and asking again while it is under way orders
/// no second one.
#[test]
fn a_quick_mission_raids_its_place_at_once() {
    let mut c = campaign("central_europe", 3);
    let f = c.quick_front().expect("a front");
    let p = &c.places[f.place as usize];
    assert_eq!(p.owner, Side::Blue);
    assert!(p.airfield.is_some(), "{}: no airfield", p.name);
    let raids = c.raids.len();
    let mut ev = Vec::new();
    assert!(c.quick_attack(f.place, QuickAttack::Raid, &mut ev));
    assert_eq!(c.raids.len(), raids + 1);
    let r = c.raids.last().unwrap();
    assert_eq!((r.side, r.place, r.drones), (Side::Red, f.place, false));
    assert!(
        matches!(r.state, RaidState::Pending { launch_at } if launch_at <= c.clock + QUICK_LEAD)
    );
    assert!(c.quick_attack(f.place, QuickAttack::Raid, &mut ev));
    assert_eq!(c.raids.len(), raids + 1);
    assert_eq!(ev.len(), 1);
}

/// A live enemy SAM site in frag range that no SEAD offer of the board's covers (a deep one,
/// or one without a place), spotted.
fn deep_sam(c: &mut CampaignState) -> ObjectId {
    let bases: Vec<(i32, i32)> =
        c.player_bases().iter().filter_map(|&b| c.site(b)).map(|s| (s.x, s.y)).collect();
    let covered: Vec<ObjectId> = c
        .board
        .iter()
        .filter_map(|o| match &o.objective {
            Objective::Sead { sites, .. } => Some(sites.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    let sam = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Sam && s.alive() && c.owner(s.object) == Some(Side::Red))
        .filter(|s| !covered.contains(&s.object))
        .find(|s| bases.iter().any(|b| dist(b.0 - s.x, b.1 - s.y) <= tuning::FRAG_RANGE))
        .expect("a deep SAM site in range")
        .object;
    c.tick(0.1, &WorldView::default(), &[Report::SiteSpotted { object: sam }]);
    sam
}

fn frag_offer(c: &CampaignState, id: u32) -> MissionOffer {
    c.board.iter().find(|o| o.id == id).expect("the frag's offer").clone()
}

/// The frag a command made (the last).
fn fragged(c: &CampaignState) -> u32 {
    c.frags.last().expect("a frag").id
}

#[test]
fn a_player_frags_sead_on_a_sam_site_the_board_leaves_out() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let sam = deep_sam(&mut c);
    let ev = c
        .apply(P0, Command::Frag { kind: MissionKind::Sead, target: FragTarget::Sites(vec![sam]) });
    assert!(
        ev.unwrap().iter().any(|e| matches!(e, CampaignEvent::Message(m) if m.contains("fragged")))
    );
    let id = fragged(&c);
    c.tick(1.0, &WorldView::default(), &[]);
    let o = frag_offer(&c, id);
    assert_eq!(o.kind, MissionKind::Sead);
    assert_eq!(o.fragged_by, Some(P0));
    let Objective::Sead { sites, .. } = &o.objective else { panic!("{:?}", o.objective) };
    assert_eq!(sites, &vec![sam]);
    assert!(o.threat >= tuning::SAM_THREAT);
    // Not one of the campaign's offers: they stay as many as before.
    assert!(c.board.iter().filter(|o| o.fragged_by.is_none()).count() <= c.board_size());
    // Flown like any offer, its objective met when the site is down.
    c.apply(P0, take_offer(id, None, Aircraft::F16)).unwrap();
    c.tick(1.0, &WorldView::default(), &[Report::ObjectDestroyed { object: sam, by: Some(P0) }]);
    assert!(c.sortie(P0).unwrap().progress.achieved);
    let rec = finished(&c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap());
    assert!(rec.points >= MissionKind::Sead.points());
    // Its target gone, the frag closes.
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.frags.is_empty());
    assert!(c.board.iter().all(|o| o.id != id));
    assert!(c.log.iter().any(|l| l.text.starts_with("Frag closed")));
}

#[test]
fn a_frag_needs_a_known_enemy_target_in_range() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let refuse = |c: &CampaignState, kind, target: FragTarget| {
        c.frag_refusal(P0, kind, &target).map(|t| t.en()).unwrap_or_default()
    };
    // A SAM site nobody has seen (nor a SEAD offer of the board's names).
    let hidden = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Sam && s.alive() && c.owner(s.object) == Some(Side::Red))
        .find(|s| !c.site_known(s))
        .unwrap()
        .object;
    assert!(refuse(&c, MissionKind::Sead, FragTarget::Sites(vec![hidden])).contains("not known"));
    // A friendly airfield, a city for a strike, the wrong kind of target, no site at all.
    let ours = c.player_bases()[0];
    let tabor = place_named(&c, "Tabor");
    let city = c
        .sites
        .iter()
        .find(|s| s.kind == SiteKind::City && s.alive() && c.owner(s.object) == Some(Side::Red))
        .filter(|s| {
            c.frag_refusal(P0, MissionKind::Interdiction, &FragTarget::Object(s.object)).is_none()
        })
        .expect("an enemy city in range")
        .object;
    for (kind, target) in [
        (MissionKind::Strike, FragTarget::Object(ours)),
        (MissionKind::Strike, FragTarget::Object(city)),
        (MissionKind::Recon, FragTarget::Object(city)),
        (MissionKind::Escort, FragTarget::Place(tabor)),
    ] {
        assert!(!refuse(&c, kind, target.clone()).is_empty(), "{kind:?} {target:?}");
    }
    assert!(refuse(&c, MissionKind::Sead, FragTarget::Sites(Vec::new())).contains("SAM sites"));
    // Too far from every friendly base.
    assert!(
        refuse(&c, MissionKind::Cap, FragTarget::Point { x: -0x10000, y: -0x10000 })
            .contains("out of range")
    );
    // The right ones.
    assert_eq!(refuse(&c, MissionKind::Interdiction, FragTarget::Object(city)), "");
    assert_eq!(refuse(&c, MissionKind::Recon, FragTarget::Place(tabor)), "");
    let airfield = c.places[tabor as usize].airfield.unwrap();
    assert_eq!(refuse(&c, MissionKind::Strike, FragTarget::Object(airfield)), "");
}

#[test]
fn sead_frag_sites_stay_close_together() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let red: Vec<(ObjectId, i32, i32)> = c
        .sites
        .iter()
        .filter(|s| s.kind == SiteKind::Sam && s.alive() && c.owner(s.object) == Some(Side::Red))
        .map(|s| (s.object, s.x, s.y))
        .collect();
    let far = red
        .iter()
        .flat_map(|a| red.iter().map(move |b| (a, b)))
        .find(|(a, b)| dist(a.1 - b.1, a.2 - b.2) > tuning::FRAG_SPREAD)
        .map(|(a, b)| (a.0, b.0))
        .unwrap();
    for k in [far.0, far.1] {
        c.tick(0.1, &WorldView::default(), &[Report::SiteSpotted { object: k }]);
    }
    let why = c.frag_refusal(P0, MissionKind::Sead, &FragTarget::Sites(vec![far.0, far.1]));
    assert!(why.unwrap().contains("too far apart"));
    let five = FragTarget::Sites(red.iter().take(tuning::FRAG_SITES + 1).map(|s| s.0).collect());
    assert!(c.frag_refusal(P0, MissionKind::Sead, &five).unwrap().contains("SAM sites"));
    let twice = FragTarget::Sites(vec![far.0, far.0]);
    assert!(c.frag_refusal(P0, MissionKind::Sead, &twice).is_some());
}

#[test]
fn frags_are_limited_per_player_and_not_doubled() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let b = c.join("Bravo", 8, |_| false).unwrap();
    let front = c.front(Side::Blue);
    for &p in front.iter().take(tuning::FRAG_PER_PLAYER) {
        c.apply(P0, Command::Frag { kind: MissionKind::Recon, target: FragTarget::Place(p) })
            .unwrap();
    }
    let more = c.apply(
        P0,
        Command::Frag {
            kind: MissionKind::Cap,
            target: FragTarget::Point {
                x: c.places[front[0] as usize].x,
                y: c.places[front[0] as usize].y,
            },
        },
    );
    assert!(more.unwrap_err().contains("open frags"));
    // Another player: not the same one again.
    let again =
        c.apply(b, Command::Frag { kind: MissionKind::Recon, target: FragTarget::Place(front[0]) });
    assert!(again.unwrap_err().contains("already fragged"));
    // A frag of his own he cancels; another's he may not.
    let mine = c.frags[0].id;
    assert!(c.apply(b, Command::CancelFrag { id: mine }).unwrap_err().contains("Only the pilot"));
    c.apply(P0, Command::CancelFrag { id: mine }).unwrap();
    assert_eq!(c.frags_of(P0).count(), tuning::FRAG_PER_PLAYER - 1);
    assert!(c.log.iter().any(|l| l.text.contains("cancelled the frag")));
}

#[test]
fn a_frag_takes_the_place_of_the_same_board_offer() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let strike = c
        .board
        .iter()
        .find(|o| o.kind == MissionKind::Strike)
        .expect("a strike on the board")
        .clone();
    let Objective::Strike { airfield, .. } = strike.objective else { unreachable!() };
    c.apply(P0, Command::Frag { kind: MissionKind::Strike, target: FragTarget::Object(airfield) })
        .unwrap();
    assert_eq!(fragged(&c), strike.id);
    for _ in 0..3 {
        c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
        let same: Vec<&MissionOffer> = c
            .board
            .iter()
            .filter(
                |o| matches!(o.objective, Objective::Strike { airfield: a, .. } if a == airfield),
            )
            .collect();
        assert_eq!(same.len(), 1);
        assert_eq!((same[0].id, same[0].fragged_by), (strike.id, Some(P0)));
    }
    let ids: Vec<u32> = c.board.iter().map(|o| o.id).collect();
    let unique: std::collections::BTreeSet<u32> = ids.iter().copied().collect();
    assert_eq!(ids.len(), unique.len());
}

#[test]
fn frags_are_never_trimmed_off_the_board() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let b = c.join("Bravo", 8, |_| false).unwrap();
    let size = c.board_size();
    // Four CAP frags on points behind the front, where the board has none.
    let ours: Vec<(i32, i32)> = c
        .places
        .iter()
        .filter(|p| p.owner == Side::Blue)
        .map(|p| (p.x + 0x40, p.y))
        .take(4)
        .collect();
    for (k, &(x, y)) in ours.iter().enumerate() {
        let p = if k < 2 { P0 } else { b };
        c.apply(p, Command::Frag { kind: MissionKind::Cap, target: FragTarget::Point { x, y } })
            .unwrap();
    }
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    let frags = c.board.iter().filter(|o| o.fragged_by.is_some()).count();
    assert_eq!(frags, 4);
    assert!(c.board.len() - frags <= size);
}

#[test]
fn a_frag_nobody_flies_expires_and_a_flown_one_stays() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let front = c.front(Side::Blue);
    let (a, b) = (front[0], front[1]);
    c.apply(P0, Command::Frag { kind: MissionKind::Recon, target: FragTarget::Place(a) }).unwrap();
    let idle = fragged(&c);
    c.apply(P0, Command::Frag { kind: MissionKind::Recon, target: FragTarget::Place(b) }).unwrap();
    let flown = fragged(&c);
    c.tick(1.0, &WorldView::default(), &[]);
    c.apply(P0, take_offer(flown, None, Aircraft::F16)).unwrap();
    // A flown frag is not taken back.
    assert!(c.apply(P0, Command::CancelFrag { id: flown }).unwrap_err().contains("being flown"));
    for _ in 0..(tuning::FRAG_EXPIRY / tuning::BOARD_REFRESH) as usize + 2 {
        c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    }
    assert!(c.frag_for(idle).is_none());
    assert!(c.log.iter().any(|l| l.text.starts_with("Frag expired")));
    assert!(c.frag_for(flown).is_some());
    assert!(c.board.iter().any(|o| o.id == flown));
    // Back home without the photos: it stays for its time again, then expires.
    c.apply(P0, Command::EndSortie { end: SortieEnd::Landed }).unwrap();
    c.tick(tuning::FRAG_EXPIRY - tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.frag_for(flown).is_some());
    c.tick(2.0 * tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.frag_for(flown).is_none());
}

#[test]
fn a_recon_frag_closes_with_new_photos() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::Frag { kind: MissionKind::Recon, target: FragTarget::Place(place) })
        .unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let mut ev = Vec::new();
    c.gain_intel(place, &mut ev);
    c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
    assert!(c.frags.is_empty());
}

#[test]
fn the_ai_flies_a_frag_nobody_takes_once() {
    let mut c = campaign("central_europe", 3);
    c.rules = Some(CampaignRules::default());
    c.tick(1.0, &WorldView::default(), &[]);
    let sam = deep_sam(&mut c);
    c.apply(P0, Command::Frag { kind: MissionKind::Sead, target: FragTarget::Sites(vec![sam]) })
        .unwrap();
    let id = fragged(&c);
    // Ahead of the campaign's offers in the AI's queue.
    c.tick(1.0, &WorldView::default(), &[]);
    assert_eq!(c.ai_schedule(Side::Blue).first().map(|s| s.0), Some(id));
    for _ in 0..10 {
        c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
        if c.frag_for(id).is_some_and(|f| f.ai_flown) {
            break;
        }
    }
    let f = c.frag_for(id).expect("still open while the AI flies it").clone();
    assert!(f.ai_flown);
    assert!(c.ai_mission_for(id).is_some_and(AiMission::open));
    // Its flight done (the site stands), the AI does not go again.
    let m = c.ai_missions.iter_mut().find(|m| m.offer.id == id).unwrap();
    m.alive.iter_mut().for_each(|a| *a = false);
    m.due.iter_mut().for_each(|d| *d = None);
    for _ in 0..10 {
        c.tick(tuning::BOARD_REFRESH, &WorldView::default(), &[]);
        assert!(c.ai_missions.iter().filter(|m| m.offer.id == id).count() <= 1);
    }
    assert!(!c.ai_schedule(Side::Blue).iter().any(|s| s.0 == id));
}

#[test]
fn frags_are_saved_with_the_campaign() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let place = c.front(Side::Blue)[0];
    c.apply(P0, Command::Frag { kind: MissionKind::Cas, target: FragTarget::Place(place) })
        .unwrap();
    let json = serde_json::to_string(&c).unwrap();
    let d: CampaignState = serde_json::from_str(&json).unwrap();
    assert_eq!(c, d);
    assert_eq!(d.frags.len(), 1);
    // A save from before the frags loads without them.
    let mut old: serde_json::Value = serde_json::from_str(&json).unwrap();
    old.as_object_mut().unwrap().remove("frags");
    let e: CampaignState = serde_json::from_value(old).unwrap();
    assert!(e.frags.is_empty());
}

/// What a frag of a board offer's kind goes for to take on the offer's target (None: not a
/// kind players frag). An objective of such an offer that frags have no target for fails the
/// parity test: a new kind of board target needs its frag target too.
fn board_frag_target(o: &MissionOffer) -> Option<FragTarget> {
    if !FRAG_KINDS.contains(&o.kind) {
        return None;
    }
    Some(match &o.objective {
        Objective::Sead { sites, .. } => FragTarget::Sites(vec![*sites.first()?]),
        Objective::Strike { airfield, .. } => FragTarget::Object(*airfield),
        Objective::Interdict { object, .. } => FragTarget::Object(*object),
        Objective::AntiShip { ship } => FragTarget::Object(*ship),
        Objective::Recon { place, .. } | Objective::Cas { place, .. } => FragTarget::Place(*place),
        Objective::Battery { battery, .. } => FragTarget::Battery(*battery),
        Objective::Armour { convoy, .. } | Objective::Support { convoy, .. } => {
            FragTarget::Convoy(*convoy)
        }
        Objective::Facility { facility, .. } => FragTarget::Facility(*facility),
        Objective::Cap { x, y } => FragTarget::Point { x: *x, y: *y },
        other => panic!("{}: a {:?} offer frags have no target for: {other:?}", o.title, o.kind),
    })
}

/// Every board offer of a kind players frag: a frag of that kind may go for its target (in
/// frag range), the map rings it, and the frag's offer has the board's objective. The names
/// of the objectives checked.
fn frags_cover_the_board(
    c: &CampaignState,
    view: &WorldView,
) -> std::collections::BTreeSet<String> {
    let mut seen = std::collections::BTreeSet::new();
    for o in c.board.iter().filter(|o| o.fragged_by.is_none()) {
        let Some(t) = board_frag_target(o) else { continue };
        let why = c.frag_refusal(P0, o.kind, &t).map(|w| w.en());
        if why.as_deref().is_some_and(|w| w.contains("out of range")) {
            continue;
        }
        assert_eq!(why, None, "{}: {t:?}", o.title);
        if o.kind != MissionKind::Cap {
            let map = c.frag_candidates(o.kind, view);
            assert!(map.iter().any(|(k, ..)| *k == t), "{}: {t:?} not on the map", o.title);
        }
        let mut f = c.clone();
        f.apply(P0, Command::Frag { kind: o.kind, target: t.clone() }).unwrap();
        f.board_at = f64::MIN;
        f.tick(0.1, view, &[]);
        let id = f.frags.last().unwrap().id;
        let mine = f.board.iter().find(|m| m.id == id).expect("the frag's offer");
        assert_eq!(
            std::mem::discriminant(&mine.objective),
            std::mem::discriminant(&o.objective),
            "{}",
            o.title
        );
        let name = format!("{:?}", o.objective);
        seen.insert(name.split([' ', '{']).next().unwrap_or("").to_string());
    }
    seen
}

/// The frags go for every kind of target the board offers for their kinds of mission (deep
/// cities and airfields, strategic facilities, a place's guns, batteries, TELs and launch
/// sites, armour columns, ...).
#[test]
fn frags_go_for_every_target_the_board_offers() {
    let mut seen = std::collections::BTreeSet::new();
    // The enemy's places with guns, its strategic facilities, an Iskander TEL on its way to
    // fire and an Iskander launch site.
    let mut c = ai_campaign();
    c.ensure_facilities(&[]);
    let mut view = facility_view(&c);
    for p in c.places.iter().filter(|p| p.owner == Side::Red) {
        view.units.push(GroundView::gun(p.x + 10, p.y, Side::Red, true));
    }
    let red = c.places.iter().find(|p| p.owner == Side::Red && p.airfield.is_some()).unwrap();
    let (rx, ry, airfield) = (red.x, red.y, red.airfield.unwrap());
    let tel = c.id();
    c.missile_strikes.push(crate::missile_strikes::MissileStrike {
        id: tel,
        side: Side::Red,
        missile: crate::missile_strikes::StrikeMissile::Iskander,
        target: c.player_bases()[0],
        place: None,
        from: (rx, ry),
        base: airfield,
        firing: (rx + 0x40, ry),
        count: 2,
        state: crate::missile_strikes::StrikeState::Moving,
        unit: Some(0),
        hits: 0,
        down: 0,
        site: None,
        ended_at: 0.0,
        away: false,
        facility: None,
        ordered: None,
    });
    let mut site = c.new_site(DefenceKind::IskanderSite, rx - 0x40, ry);
    (site.built, site.seen, site.unit) = (true, true, Some(1));
    c.deployments.push(site);
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    seen.extend(frags_cover_the_board(&c, &view));
    // The columns: the enemy's to stop, ours to clear the way for.
    let (mut c, k) = launched();
    let red = c.convoys.iter().find(|v| v.side == Side::Red).unwrap().id;
    let mut view = at_target(&c, k, &[ConvoyUnit::Tank, ConvoyUnit::Carrier], true);
    let mut enemy = GroundView::gun(1000, 1000, Side::Red, true);
    enemy.vehicle = Some(ConvoyUnit::Tank);
    enemy.convoy = red;
    view.units.push(enemy);
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    seen.extend(frags_cover_the_board(&c, &view));
    // A forward battery.
    let mut c = campaign_on_terrain("desert_storm", 6);
    let (_, x, y) = deployed(&mut c).expect("battery");
    let view = WorldView {
        units: (0..4).map(|k| GroundView::gun(x + 10 * k, y, Side::Red, true)).collect(),
        ..Default::default()
    };
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    seen.extend(frags_cover_the_board(&c, &view));
    for kind in
        ["Sead", "Strike", "Interdict", "Facility", "Recon", "Cas", "Battery", "Armour", "Support"]
    {
        assert!(seen.contains(kind), "no {kind} offer checked: {seen:?}");
    }
}

/// An interdiction frag on a strategic facility: its building's unit is the objective, and
/// the frag closes once it is destroyed. One just rebuilt is left alone a while, as the board
/// does.
#[test]
fn an_interdiction_frag_goes_for_a_facility() {
    let mut c = ai_campaign();
    c.ensure_facilities(&[]);
    let view = facility_view(&c);
    let (target, ..) = c
        .frag_candidates(MissionKind::Interdiction, &view)
        .into_iter()
        .find(|(t, ..)| matches!(t, FragTarget::Facility(_)))
        .expect("an enemy facility in reach");
    let FragTarget::Facility(id) = target else { unreachable!() };
    let title = c.frag_title(MissionKind::Interdiction, &target).en();
    assert!(title.starts_with("Strike - "), "{title}");
    c.apply(P0, Command::Frag { kind: MissionKind::Interdiction, target: target.clone() }).unwrap();
    c.tick(1.0, &view, &[]);
    let o = frag_offer(&c, fragged(&c));
    let k = c.facilities.iter().position(|f| f.id == id).unwrap() as u32;
    assert_eq!(o.objective, Objective::Facility { facility: id, aaa: vec![k] });
    // Destroyed: the frag closes.
    let at = c.facilities[k as usize].clone();
    c.facilities[k as usize].destroyed_at = Some(c.clock);
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    assert!(c.frags.is_empty());
    // Rebuilt just now: not yet.
    c.facilities[k as usize] = Facility { restored_at: Some(c.clock), ..at };
    let why = c.frag_refusal(P0, MissionKind::Interdiction, &target).unwrap();
    assert!(why.contains("valid target"), "{why}");
    assert!(
        !c.frag_candidates(MissionKind::Interdiction, &view).iter().any(|(t, ..)| *t == target)
    );
}

/// An interdiction frag on an airfield is a deep strike (the board's): its runway is the
/// objective.
#[test]
fn an_interdiction_frag_on_an_airfield_is_a_deep_strike() {
    let mut c = campaign("central_europe", 3);
    c.tick(1.0, &WorldView::default(), &[]);
    let (target, ..) = c
        .frag_candidates(MissionKind::Interdiction, &WorldView::default())
        .into_iter()
        .find(|(t, ..)| {
            matches!(t, FragTarget::Object(k) if c.site(*k).unwrap().kind == SiteKind::Airfield)
        })
        .expect("an enemy airfield in reach");
    let FragTarget::Object(airfield) = target else { unreachable!() };
    assert!(c.frag_title(MissionKind::Interdiction, &target).en().starts_with("Deep strike"));
    c.apply(P0, Command::Frag { kind: MissionKind::Interdiction, target }).unwrap();
    c.tick(1.0, &WorldView::default(), &[]);
    let o = frag_offer(&c, fragged(&c));
    assert_eq!(o.kind, MissionKind::Interdiction);
    assert!(matches!(o.objective, Objective::Strike { airfield: a, .. } if a == airfield));
}

/// A CAS frag on the enemy's armour column takes the board's offer for it; the column stopped,
/// the frag closes.
#[test]
fn a_cas_frag_goes_for_an_armour_column() {
    let (mut c, k) = launched();
    let red = c.convoys.iter().find(|v| v.side == Side::Red).unwrap().id;
    let mut view = at_target(&c, k, &[ConvoyUnit::Tank], true);
    let mut enemy = GroundView::gun(1000, 1000, Side::Red, true);
    enemy.vehicle = Some(ConvoyUnit::Tank);
    enemy.convoy = red;
    view.units.push(enemy);
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    let board = c
        .board
        .iter()
        .find(|o| matches!(o.objective, Objective::Armour { convoy, .. } if convoy == red))
        .expect("the board's armour offer")
        .clone();
    let target = FragTarget::Convoy(red);
    if c.frag_refusal(P0, MissionKind::Cas, &target).is_some_and(|w| w.contains("out of range")) {
        return;
    }
    c.apply(P0, Command::Frag { kind: MissionKind::Cas, target }).unwrap();
    // It took the board offer's place, with its id.
    assert_eq!(fragged(&c), board.id);
    c.tick(1.0, &view, &[]);
    let o = frag_offer(&c, board.id);
    assert_eq!(o.fragged_by, Some(P0));
    assert_eq!(o.objective, board.objective);
    assert_eq!(c.board.iter().filter(|o| o.objective == board.objective).count(), 1);
    // Its vehicles all down: closed.
    view.units.last_mut().unwrap().alive = false;
    c.board_at = f64::MIN;
    c.tick(1.0, &view, &[]);
    assert!(c.frags.is_empty());
}

/// The players order Tomahawks from a carrier group's escorts at a target of their choice, for
/// materiel: not without it, not in the Vietnam era or without a carrier, not twice in a row;
/// the ships fire once they are programmed, an order still waiting survives a save, and one
/// whose target is gone meanwhile is called off with its materiel back.
#[test]
fn tomahawks_are_ordered_for_materiel() {
    use crate::missile_strikes::{StrikeMissile, StrikeState};
    let view = WorldView::default();
    let mut c = campaign("persian_gulf", 1);
    assert!(c.tomahawks_offered());
    let cands = c.tomahawk_candidates(&view);
    let (target, x, y) = cands
        .iter()
        .find(|t| matches!(&t.0, FragTarget::Object(k) if c.site(*k).unwrap().kind == SiteKind::Airfield))
        .cloned()
        .expect("an enemy airfield to aim at");
    // Every candidate is the enemy's, and none is a city or a point.
    assert!(cands.iter().all(|t| !matches!(t.0, FragTarget::Point { .. } | FragTarget::Place(_))));
    let order = |c: &mut CampaignState, t: &FragTarget, n: u8| {
        c.apply(P0, Command::OrderTomahawks { target: t.clone(), count: n })
    };
    // Not without the materiel, nor more than a salvo, nor at a friendly base or a bare point.
    c.blue.materiel = 3.0 * tuning::TOMAHAWK_COST - 1.0;
    assert!(order(&mut c, &target, 3).is_err());
    c.blue.materiel = 100.0;
    assert!(order(&mut c, &target, tuning::TOMAHAWK_MAX + 1).is_err());
    assert!(order(&mut c, &target, 0).is_err());
    let own = c.bases(Side::Blue)[0];
    assert!(order(&mut c, &FragTarget::Object(own), 2).is_err());
    assert!(order(&mut c, &FragTarget::Point { x, y }, 2).is_err());
    assert_eq!(c.blue.materiel, 100.0);
    // Ordered: paid for, on the log, the ships preparing.
    let ev = order(&mut c, &target, 3).unwrap();
    assert_eq!(c.blue.materiel, 100.0 - 3.0 * tuning::TOMAHAWK_COST);
    assert!(ev.iter().any(|e| matches!(e, CampaignEvent::Message(_))));
    let s = c.missile_strikes.last().unwrap().clone();
    assert_eq!((s.missile, s.count, s.side), (StrikeMissile::Tomahawk, 3, Side::Blue));
    assert!(matches!(s.state, StrikeState::Preparing { .. }));
    // The ships are busy with it for a while.
    assert!(order(&mut c, &target, 1).is_err());
    // It survives a save while it waits.
    let mut loaded: CampaignState =
        serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    loaded.after_load();
    assert!(loaded.missile_strikes.last().unwrap().open());
    // Programmed, the missiles leave: aimed at the airfield's object, the rest round it.
    let ev = c.tick(tuning::TOMAHAWK_PREPARE + 1.0, &view, &[]);
    let fire = ev.iter().find_map(|e| match e {
        CampaignEvent::LauncherFire { missile: StrikeMissile::Tomahawk, aims, tag, .. } => {
            Some((aims.clone(), *tag))
        }
        _ => None,
    });
    let (aims, tag) = fire.expect("the ships never fired");
    assert_eq!(aims.len(), 3);
    assert_eq!(
        aims[0],
        (
            (x, y),
            Some(match target {
                FragTarget::Object(k) => k,
                _ => 0,
            })
        )
    );
    assert!(aims[1..].iter().all(|a| a.1.is_none()));
    // Two hit, one is shot down: the strike is over.
    let reports = [
        Report::MissilesAway { tag },
        Report::MissileImpact { tag: tag + 1, kills: 1 },
        Report::MissileImpact { tag: tag + 2, kills: 0 },
        Report::FlightDestroyed { tag: tag + 3, side: Side::Blue, x, y, by: None },
    ];
    c.tick(1.0, &view, &reports);
    let s = c.missile_strikes.iter().find(|s| s.ordered.is_some()).unwrap();
    assert_eq!((s.hits, s.down, s.state), (2, 1, StrikeState::Ended));
    // The next order only after the ships' rest.
    assert!(order(&mut c, &target, 1).is_err());
    c.tick(tuning::TOMAHAWK_REST, &view, &[]);
    c.blue.materiel = 100.0;
    order(&mut c, &target, 2).unwrap();
    // Its target destroyed before the launch: called off, the materiel back.
    let FragTarget::Object(k) = target else { unreachable!() };
    c.sites.iter_mut().find(|s| s.object == k).unwrap().destroyed_at = Some(c.clock);
    let before = c.blue.materiel;
    let ev = c.tick(tuning::TOMAHAWK_PREPARE + 1.0, &view, &[]);
    assert!(!ev.iter().any(|e| matches!(e, CampaignEvent::LauncherFire { .. })));
    assert!(c.blue.materiel >= before + 2.0 * tuning::TOMAHAWK_COST);

    // None in the Vietnam era, and none where no carrier group sails.
    let t = theater("vietnam");
    let mut setup = campaign("vietnam", 4).setup.clone();
    setup.era = stealth_mission::Era::Vietnam;
    let v = CampaignState::new(setup, &t.world);
    assert!(!v.tomahawks_offered() && v.tomahawk_refusal(None, 2).is_some());
    let ce = campaign("central_europe", 3);
    assert!(!ce.tomahawks_offered() && ce.tomahawk_refusal(None, 2).is_some());
}

/// Ukraine's forward arming and refuelling points are the helicopters' bases: a helicopter
/// with no base chosen flies from the one nearest its target, a jet from none of them; they
/// are no places, and one behind the enemy's line is not flown from.
#[test]
fn helicopters_fly_from_the_forward_points() {
    let mut c = campaign("ukraine", 9);
    c.tick(1.0, &WorldView::default(), &[]);
    let farps = c.farps();
    assert_eq!(farps.len(), 8);
    for &f in &farps {
        let s = c.site(f).unwrap();
        assert!(s.name.starts_with("FARP "), "{s:?}");
        assert!(c.places.iter().all(|p| !p.members.contains(&f)));
    }
    assert!(
        farps.iter().all(|f| !c.player_bases().contains(f) && !c.bases(Side::Blue).contains(f))
    );
    assert!(farps.iter().all(|f| c.player_bases_for(Aircraft::AH64).contains(f)));
    assert_eq!(c.player_bases_for(Aircraft::F117), c.player_bases());
    // An offer a gunship may fly, nearer a forward point than its airfield.
    let near = |c: &CampaignState, k: ObjectId, o: &MissionOffer| {
        let s = c.site(k).unwrap();
        dist(s.x - o.x, s.y - o.y)
    };
    let o = c
        .board
        .iter()
        .find(|o| {
            o.kind.flyable_by(Aircraft::AH64)
                && o.kind.flyable_by(Aircraft::F117)
                && c.offer_flyable(o, Aircraft::AH64).is_ok()
                && farps.iter().any(|&f| near(&c, f, o) < near(&c, o.base, o))
        })
        .cloned()
        .expect("an offer near the front");
    assert!(c.apply(P0, take_offer(o.id, Some(farps[0]), Aircraft::F117)).is_err());
    c.apply(P0, take_offer(o.id, None, Aircraft::AH64)).unwrap();
    let base = c.sortie(P0).unwrap().base;
    assert!(farps.contains(&base), "{base}");
    assert!(farps.iter().all(|&f| near(&c, f, &o) >= near(&c, base, &o)));
    // The front passes one: it is the enemy's.
    let p = c.site(farps[0]).unwrap().place.unwrap();
    c.places[p as usize].owner = Side::Red;
    assert!(!c.farps().contains(&farps[0]));
    assert_eq!(c.owner(farps[0]), Some(Side::Red));
}
