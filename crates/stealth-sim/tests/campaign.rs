//! Campaign mode (`SimOptions::campaign`) on the shipped game data.

use std::sync::OnceLock;

use stealth_mission::{GameData, Mission, MissionKind, MissionSettings, Seed};
use stealth_sim::*;

struct Data {
    sim: SimData,
    gdata: GameData,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let sim = SimData::load_json(&assets.join("sim")).expect("assets/sim");
        let gdata = GameData::load_json(&assets.join("mission")).expect("assets/mission");
        Data { sim, gdata }
    })
}

/// A Central Europe campaign simulation on the theater's own world. The seed sets the campaign's
/// dice too: with some, a strike's single weapon misses (`GROUND_PK`) and the strike tests fail.
fn campaign() -> (Mission, Sim) {
    let d = data();
    let s = MissionSettings {
        theater: 3,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[3].world.clone();
    m.weather = Default::default();
    let sim = Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() });
    (m, sim)
}

fn idle() -> PlayerState {
    PlayerState { on_ground: true, fuel: 10000, ..Default::default() }
}

fn find(sim: &Sim, flags: i32, name_like: Option<&str>) -> usize {
    (3..sim.objects().len())
        .find(|&i| {
            sim.objects()[i].flags & 0xF0F == flags
                && name_like.is_none_or(|n| sim.place_name(i).eq_ignore_ascii_case(n))
        })
        .expect("object")
}

/// No radars, no guns.
fn quiet(sim: &mut Sim) {
    for o in sim.objects_mut().iter_mut() {
        o.unit_type = 0;
    }
    sim.units_mut().clear();
}

fn run(sim: &mut Sim, ps: &PlayerState, secs: i32) -> Vec<SimEvent> {
    let mut ev = Vec::new();
    for _ in 0..secs * 15 {
        ev.extend(sim.step(ps, 15));
    }
    ev
}

#[test]
fn the_absent_player_is_left_alone() {
    let (_, mut sim) = campaign();
    assert!(sim.player_absent());
    // Hovering over an enemy SAM site's position would get him shot at, were he there.
    let o = sim.objects()[3];
    let (x, y) = Sim::map_to_world(o.x, o.y);
    let ps = PlayerState {
        x,
        y,
        altitude: 3000,
        height: 3000,
        velocity: 400 * 27,
        gear_up: true,
        fuel: 10000,
        ..Default::default()
    };
    let ev = run(&mut sim, &ps, 120);
    assert!(
        !ev.iter().any(|e| matches!(
            e,
            SimEvent::MissileLaunched { .. } | SimEvent::Rwr(_) | SimEvent::PlayerHit { .. }
        )),
        "{ev:?}"
    );
    assert!(sim.mission_end().is_none());
    assert!(sim.emitters().is_empty() || sim.player_absent());
}

#[test]
fn a_crash_ends_the_sortie_not_the_simulation() {
    let (_, mut sim) = campaign();
    let base = find(&sim, 0x401, None);
    let st = sim.respawn_player(base, None);
    assert!(!sim.player_absent());
    run(&mut sim, &st, 2);
    // Fast on the ground, off the runway: a crash.
    let o = sim.objects()[base];
    let (x, y) = Sim::map_to_world(o.x + 0x200, o.y);
    let ps = PlayerState { x, y, velocity: 200 * 27, fuel: 10000, ..Default::default() };
    let airborne = PlayerState { altitude: 500, height: 500, on_ground: false, ..ps.clone() };
    run(&mut sim, &airborne, 2);
    let ps = PlayerState { on_ground: true, ..ps };
    let ev = run(&mut sim, &ps, 2);
    let end = ev.iter().find_map(|e| match e {
        SimEvent::SortieEnded(e) => Some(*e),
        _ => None,
    });
    assert_eq!(end.map(|e| e.outcome), Some(1), "{ev:?}");
    assert!(sim.player_absent());
    assert!(sim.mission_end().is_none());
    // The world goes on, and the next sortie starts clean.
    run(&mut sim, &idle(), 5);
    let st = sim.respawn_player(base, None);
    assert_eq!(sim.damage_effects().bits, 0);
    assert!(st.on_ground);
}

#[test]
fn a_safe_landing_keeps_the_sortie_going() {
    let (_, mut sim) = campaign();
    let base = find(&sim, 0x401, None);
    let st = sim.respawn_player(base, None);
    let air = PlayerState {
        x: st.x + 0x8000,
        altitude: 800,
        height: 800,
        on_ground: false,
        velocity: 250 * 27,
        gear_up: true,
        ..st.clone()
    };
    run(&mut sim, &air, 3);
    let ev = run(&mut sim, &st, 5);
    assert!(
        ev.iter().any(|e| matches!(e, SimEvent::LandedAtBase { object } if *object == base)),
        "{ev:?}"
    );
    assert!(!ev.iter().any(|e| matches!(e, SimEvent::SortieEnded(_))));
    assert!(!sim.player_absent());
}

#[test]
fn an_insertion_helicopter_lands_at_its_goal() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let i = sim.spawn_insertion(from, to, 42, 0);
    assert_eq!(sim.campaign_flight(i).map(|f| f.tag), Some(42));
    let mut landed = None;
    for _ in 0..40 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            if let SimEvent::CampaignFlightLanded { tag, x, y, .. } = e {
                landed = Some((tag, x, y));
            }
        }
        if landed.is_some() {
            break;
        }
    }
    let (tag, x, y) = landed.expect("landed within 40 minutes");
    let t = sim.objects()[to];
    assert_eq!(tag, 42);
    assert!((x - t.x).abs() < 0x40 && (y - t.y).abs() < 0x40, "{x},{y} vs {},{}", t.x, t.y);
    // Its slot is free for the next one.
    assert!(sim.campaign_flight(i).is_none());
}

#[test]
fn enemy_defences_shoot_down_helicopters() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    // A SAM site on the way.
    let (a, b) = (sim.objects()[from], sim.objects()[to]);
    let site = &mut sim.objects_mut()[3];
    site.unit_type = 7;
    site.x = (a.x + b.x) / 2;
    site.y = (a.y + b.y) / 2;
    site.flags = 0;
    for n in 0..4 {
        sim.spawn_insertion(from, to, 100 + n, n as usize);
    }
    let mut lost = Vec::new();
    for _ in 0..30 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            if let SimEvent::CampaignFlightDestroyed { tag, by_player, .. } = e {
                assert!(!by_player);
                lost.push(tag);
            }
        }
        if !lost.is_empty() {
            break;
        }
    }
    assert!(!lost.is_empty(), "the SA-13 let them all through");
}

#[test]
fn fighters_go_for_the_helicopters() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    sim.spawn_insertion(from, to, 7, 0);
    // Scrambled (as the campaign does) when the helicopter is 80 km out.
    run(&mut sim, &idle(), 10 * 60);
    let t = sim.objects()[to];
    sim.spawn_fighter(enemy, t.x, t.y, 8, false, stealth_sim::ai_loadout::FighterTask::Patrol);
    let mut lost = false;
    for _ in 0..15 * 60 {
        if run(&mut sim, &idle(), 1)
            .iter()
            .any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: 7, .. }))
        {
            lost = true;
            break;
        }
    }
    assert!(lost, "the fighter never got the helicopter");
}

#[test]
fn a_far_sam_site_leaves_helicopters_alone() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    // An SA-11 20 km off the route: well in its reach, but too far to see a helicopter.
    let (a, b) = (sim.objects()[from], sim.objects()[to]);
    let site = &mut sim.objects_mut()[3];
    site.unit_type = 5;
    site.x = (a.x + b.x) / 2;
    site.y = (a.y + b.y) / 2 + 20 * 64;
    site.flags = 0;
    for n in 0..4 {
        sim.spawn_insertion(from, to, 100 + n, n as usize);
    }
    let mut landed = 0;
    for _ in 0..45 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::CampaignFlightDestroyed { tag, .. } => panic!("the SA-11 got {tag}"),
                SimEvent::CampaignFlightLanded { .. } => landed += 1,
                _ => {}
            }
        }
        if landed == 4 {
            break;
        }
    }
    assert_eq!(landed, 4);
}

#[test]
fn fighters_use_their_guns() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    sim.spawn_insertion(from, to, 7, 0);
    run(&mut sim, &idle(), 10 * 60);
    let t = sim.objects()[to];
    let f =
        sim.spawn_fighter(enemy, t.x, t.y, 8, false, stealth_sim::ai_loadout::FighterTask::Patrol);
    // No missiles: only its gun.
    sim.set_fighter_loadout(f, Default::default());
    let mut lost = false;
    for _ in 0..15 * 60 {
        if run(&mut sim, &idle(), 1)
            .iter()
            .any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: 7, .. }))
        {
            lost = true;
            break;
        }
    }
    assert!(lost, "the fighter never gunned down the helicopter");
}

#[test]
fn places_change_hands_and_get_repaired() {
    let (_, mut sim) = campaign();
    let tabor = find(&sim, 0x001, Some("Tabor"));
    let shape = sim.object_shapes()[tabor];
    sim.remove_object(tabor);
    assert!(sim.objects()[tabor].flags & oflags::DESTROYED != 0);
    assert_eq!(sim.world_damage().tiles.len(), 1);
    sim.restore_object(tabor);
    assert!(sim.world_damage().tiles.is_empty());
    sim.set_side(tabor, true, false);
    let o = sim.objects()[tabor];
    assert!(o.flags & oflags::DESTROYED == 0 && o.flags & oflags::FRIENDLY != 0);
    assert_eq!(sim.object_shapes()[tabor], shape);
    // Friendly guns there now, the enemy's gone.
    // (In the enemy's wrecks' slots.)
    sim.place_defences(o.x, o.y, true, false);
    sim.place_defences(o.x, o.y, true, true);
    let near = |u: &GroundUnit| (u.x - o.x).abs() + (u.y - o.y).abs() <= 0x200;
    let units = sim.units();
    assert!((0..units.len()).all(|k| !near(&units[k]) || units[k].destroyed || sim.aaa_blue(k)));
    assert!((0..units.len()).any(|k| {
        near(&units[k]) && !units[k].destroyed && units[k].kind == GroundKind::Gepard
    }));
    // A sortie can start there.
    let st = sim.respawn_player(tabor, None);
    assert!(st.on_ground);
}

/// A SAM site the campaign repairs is drawn again: its radar's rubble (no target, so the
/// nearest-tile search passed it by for a launcher) comes off the tile too, in every theater.
#[test]
fn repaired_sam_sites_lose_their_rubble() {
    let d = data();
    let mut checked = 0;
    for t in 0..d.gdata.theaters.len() {
        let s =
            MissionSettings { theater: t as _, kind: MissionKind::Strike, ..Default::default() };
        let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
        m.world = d.gdata.theaters[t].world.clone();
        let base =
            Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() });
        for i in 3..base.objects().len() {
            let o = base.objects()[i];
            if o.unit_type == 0 || base.threat_name(o.unit_type).is_empty() {
                continue;
            }
            let mut sim = base.clone();
            sim.remove_object(i);
            // (A site without a tile object of its own: a ship's.)
            if sim.world_damage().tiles.is_empty() {
                continue;
            }
            sim.restore_object(i);
            assert!(sim.world_damage().tiles.is_empty(), "theater {t} site {i} stays rubble");
            checked += 1;
        }
    }
    assert!(checked > 200, "{checked} sites");
}

#[test]
fn intelligence_shortens_detection() {
    let (_, mut sim) = campaign();
    let i = 3;
    let o = sim.objects()[i];
    // An SA-13's detection range.
    let leth = data().sim.threats[7].lethality as i32;
    sim.objects_mut()[i].unit_type = 7;
    let base = find(&sim, 0x401, None);
    sim.respawn_player(base, None);
    // 90% of the detection range out: seen without intel, not with it.
    let d = leth * 64 * 9 / 10;
    let (x, y) = Sim::map_to_world(o.x, o.y + d);
    let ps = PlayerState {
        x,
        y,
        altitude: 5000,
        height: 5000,
        velocity: 400 * 27,
        gear_up: true,
        fuel: 10000,
        ..Default::default()
    };
    run(&mut sim, &ps, 1);
    let seen = |sim: &Sim| sim.emitters().iter().any(|e| e.source == EmitterSource::Site(i));
    assert!(seen(&sim));
    sim.set_intel(i, true);
    run(&mut sim, &ps, 1);
    assert!(!seen(&sim));
}

#[test]
fn a_long_campaign_stays_bounded() {
    let (_, mut sim) = campaign();
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    let t = sim.objects()[to];
    let mut tag = 1;
    for minute in 0..30 {
        if minute % 3 == 0 {
            sim.spawn_insertion(from, to, tag, 0);
            sim.spawn_fighter(
                enemy,
                t.x,
                t.y,
                tag + 1,
                false,
                stealth_sim::ai_loadout::FighterTask::Patrol,
            );
            tag += 2;
        }
        run(&mut sim, &idle(), 60);
    }
    assert!(sim.flights().len() < 40, "{} flight units", sim.flights().len());
    assert!(sim.ai_missiles().len() < 50);
    assert!(sim.event_log().len() < 500);
}

use stealth_sim::aaa::{GroundKind, GroundUnit, MIM72, NASAMS, PATRIOT, STINGER};
use stealth_sim::ai_loadout::{AIM9, AIM120, FighterTask};
use stealth_sim::campaign::{CAP_BUBBLE, CAP_LEASH};

/// Runs until `tag` is shot down (true) or `secs` are up; every AI missile seen goes to `seen`.
fn until_down(sim: &mut Sim, tag: u32, secs: i32, seen: &mut Vec<i32>) -> bool {
    for _ in 0..secs {
        let ev = run(sim, &idle(), 1);
        seen.extend(sim.ai_missiles().iter().map(|m| m.spec));
        if ev
            .iter()
            .any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: t, .. } if *t == tag))
        {
            return true;
        }
    }
    false
}

/// Runs until flight `f` is this close to (x, y).
fn until_near(sim: &mut Sim, f: usize, (x, y): (i32, i32), d: i32) {
    for _ in 0..40 * 60 {
        let u = sim.flights()[f];
        if (u.x - x).abs().max((u.y - y).abs()) < d {
            return;
        }
        run(sim, &idle(), 1);
    }
    panic!("never got near");
}

/// An enemy patrol out of Komarno over Neuburg (tag 8), and Neuberg.
fn raid(sim: &mut Sim) -> (usize, usize) {
    let home = find(sim, 0x401, Some("Neuburg"));
    let enemy = find(sim, 0x001, Some("Komarno"));
    let t = sim.objects()[home];
    let f = sim.spawn_fighter(enemy, t.x, t.y, 8, false, FighterTask::Patrol);
    // Unarmed: what is tested is what shoots it down.
    sim.set_fighter_loadout(f, Default::default());
    (home, f)
}

#[test]
fn a_patriot_battery_shoots_down_raiders() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, _) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_patriot(o.x + 0x100, o.y);
    let kinds: Vec<GroundKind> = sim.units().iter().map(|u| u.kind).collect();
    assert_eq!(kinds.iter().filter(|&&k| k == GroundKind::PatriotLauncher).count(), 3);
    assert_eq!(kinds.iter().filter(|&&k| k == GroundKind::PatriotRadar).count(), 1);
    assert!((0..kinds.len()).all(|k| sim.aaa_blue(k)));
    let mut seen = Vec::new();
    assert!(until_down(&mut sim, 8, 40 * 60, &mut seen), "the Patriots never got it");
    assert!(seen.contains(&PATRIOT));
}

#[test]
fn a_restored_patriot_battery_stands_again_and_reloaded() {
    let (_, mut sim) = campaign();
    let home = find(&sim, 0x401, Some("Neuburg"));
    let o = sim.objects()[home];
    let (x, y) = (o.x + 0x100, o.y);
    sim.place_patriot(x, y);
    sim.place_patriot(x + 0x400, y);
    let n = sim.units().len();
    // The first battery's radar and a launcher destroyed, the other launchers fired out.
    for (k, u) in sim.units_mut().iter_mut().enumerate().take(4) {
        if k < 2 {
            u.destroyed = true;
        }
        u.rounds = 0;
    }
    sim.units_mut()[4].destroyed = true;
    sim.restore_battery(x, y);
    assert_eq!(sim.units().len(), n, "no new units");
    assert!(sim.units()[..4].iter().all(|u| !u.destroyed));
    assert!(sim.units()[1].rounds > 0, "the restored launcher is full");
    assert_eq!(sim.units()[2].rounds, 0, "a launcher that stood keeps what it has");
    assert!(sim.units()[4].destroyed, "the other battery stays as it is");
}

#[test]
fn a_nasams_battery_shoots_down_raiders() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, _) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_nasams(o.x + 0x100, o.y);
    let kinds: Vec<GroundKind> = sim.units().iter().map(|u| u.kind).collect();
    assert_eq!(kinds.iter().filter(|&&k| k == GroundKind::NasamsLauncher).count(), 3);
    assert_eq!(kinds.iter().filter(|&&k| k == GroundKind::NasamsRadar).count(), 1);
    assert!((0..kinds.len()).all(|k| sim.aaa_blue(k)));
    let mut seen = Vec::new();
    assert!(until_down(&mut sim, 8, 40 * 60, &mut seen), "the NASAMS never got it");
    assert!(seen.contains(&NASAMS));
    assert!(!seen.contains(&PATRIOT));
}

#[test]
fn a_patriot_kill_is_credited_to_its_radar() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, _) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_patriot(o.x + 0x100, o.y);
    let radar = sim.units().iter().position(|u| u.kind == GroundKind::PatriotRadar);
    for _ in 0..40 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            if let SimEvent::CampaignFlightDestroyed { tag: 8, radar: by, .. } = e {
                assert_eq!(by, radar);
                return;
            }
        }
    }
    panic!("the Patriots never got it");
}

#[test]
fn a_gepard_kill_is_credited_to_the_gun() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    // A strike aircraft, flying in low (a fighter on patrol flies above the gun).
    let home = find(&sim, 0x401, Some("Neuburg"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    sim.spawn_striker(enemy, home, 8, false);
    // On its way in (it flies at about 300 m).
    sim.place_gepard(13900, 28700);
    let gepard = sim.units().iter().position(|u| u.kind == GroundKind::Gepard);
    for _ in 0..40 * 60 {
        let ev = run(&mut sim, &idle(), 1);
        for e in ev {
            if let SimEvent::CampaignFlightDestroyed { tag: 8, radar: by, .. } = e {
                assert_eq!(by, gepard);
                return;
            }
        }
    }
    panic!("the Gepard never got it");
}

#[test]
fn an_enemy_sead_strike_takes_out_a_patriot_radar() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let o = sim.objects()[find(&sim, 0x401, Some("Neuburg"))];
    sim.place_patriot(o.x + 0x100, o.y);
    let radar = sim.units().iter().position(|u| u.kind == GroundKind::PatriotRadar).unwrap();
    let i = sim.spawn_sead(from, radar, 57, false);
    let (mut hit, mut lost, mut arm) = (false, false, false);
    for _ in 0..60 * 60 {
        arm |= sim.ai_missiles().iter().any(|m| m.ground == Some(radar) && m.ground_aaa);
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::AaaDestroyed { unit, .. } if unit == radar => hit = true,
                SimEvent::CampaignFlightDestroyed { tag: 57, .. } => lost = true,
                _ => {}
            }
        }
        if hit {
            break;
        }
    }
    assert!(arm, "no anti-radiation missile at the radar");
    assert!(hit, "the Patriot radar was not hit");
    assert!(sim.units()[radar].destroyed);
    assert!(!lost, "the Patriots shot the SEAD aircraft down before it fired");
    assert!(sim.campaign_flight(i).is_some_and(|f| f.strike.is_none()), "it fired");
}

#[test]
fn patriot_launchers_need_their_radar() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, _) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_patriot(o.x + 0x100, o.y);
    for u in sim.units_mut().iter_mut() {
        if u.kind == GroundKind::PatriotRadar {
            u.destroyed = true;
        }
    }
    let mut seen = Vec::new();
    assert!(!until_down(&mut sim, 8, 30 * 60, &mut seen));
    assert!(seen.is_empty(), "{seen:?}");
}

#[test]
fn friendly_guns_and_stingers_defend_an_airfield() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, f) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_defences(o.x, o.y, true, true);
    let kinds: Vec<GroundKind> = sim.units().iter().map(|u| u.kind).collect();
    assert!(kinds.contains(&GroundKind::Gepard) && kinds.contains(&GroundKind::Manpads));
    assert!(!kinds.contains(&GroundKind::Zsu));
    // Low over the field, in the guns' reach (its patrol would circle it out of their reach).
    run(&mut sim, &idle(), 60);
    let mut seen = Vec::new();
    let mut down = false;
    for _ in 0..10 * 60 {
        let u = &mut sim.flights_mut()[f];
        if u.flags & fflags::DESTROYED == 0 {
            (u.x, u.y, u.alt) = (o.x + 0x30, o.y, 1500);
            (u.wx, u.wy) = (u.x << 5, u.y << 5);
        }
        let ev = run(&mut sim, &idle(), 1);
        seen.extend(sim.ai_missiles().iter().map(|m| m.spec));
        if ev.iter().any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: 8, .. })) {
            down = true;
            break;
        }
    }
    assert!(down, "the airfield's guns never got it");
    // The airfield's Stinger teams and, in the theater's Cold War, its Chaparral.
    assert!(kinds.contains(&GroundKind::Chaparral));
    assert!(seen.iter().all(|&s| s == STINGER || s == MIM72), "{seen:?}");
}

/// A campaign simulation of theater `theater` in `era` (as [`campaign`], which is Central
/// Europe in its own era).
fn campaign_in(theater: usize, era: stealth_mission::Era) -> Sim {
    let d = data();
    let s = MissionSettings {
        theater,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        era,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.weather = Default::default();
    Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() })
}

/// Holds flight `f` at (x, y) map units and `alt`, all but still (one that stands still
/// counts as parked), for the frame to come.
fn hold(sim: &mut Sim, f: usize, (x, y): (i32, i32), alt: i32) {
    let u = &mut sim.flights_mut()[f];
    if u.flags & fflags::DESTROYED == 0 {
        (u.x, u.y, u.alt, u.speed) = (x, y, alt, 1);
        (u.wx, u.wy) = (x << 5, y << 5);
    }
}

/// The smallest angle between two bearings (rad).
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(std::f32::consts::TAU);
    d.min(std::f32::consts::TAU - d)
}

/// A Chaparral's launch station rests along its hull; with a target it turns and elevates its
/// rails onto it, and only then, the seeker locked, a missile leaves.
#[test]
fn a_chaparral_turns_its_rails_onto_the_target_before_it_fires() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, f) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_chaparral(o.x, o.y);
    let k = sim.units().len() - 1;
    let rest = sim.units()[k];
    assert_eq!((rest.kind, rest.rounds, rest.aim_el), (GroundKind::Chaparral, 4, 0.0));
    assert!(sim.aaa_blue(k));
    // The raider held 2 km to the north-east, 1000 m up: bearing 45 degrees, 25 degrees up.
    let at = (o.x + 0x60, o.y - 0x60);
    let (az, el) = (std::f32::consts::FRAC_PI_4, (976.0f32).atan2(2121.0));
    let turn = apart(rest.aim_az, az);
    assert!(turn > 0.2, "its hull points at the target already: pick another spot");
    // The raider up from its base first (far off still: the rails stay at rest).
    run(&mut sim, &idle(), 60);
    assert_eq!(sim.units()[k], rest);
    let mut launch = None;
    let mut turning = 0;
    for frame in 0..40 * 15 {
        hold(&mut sim, f, at, 2000);
        sim.step(&idle(), 15);
        let u = sim.units()[k];
        if u.rounds < 4 {
            launch = Some((frame, u));
            break;
        }
        // Nothing in the air while the rails are still on their way.
        assert!(sim.ai_missiles().iter().all(|m| m.spec != MIM72), "frame {frame}");
        turning += !u.tracking as i32;
    }
    let (frame, u) = launch.expect("it never fired");
    // On the target: the rails point at it, having turned and risen at their rates.
    assert!(u.tracking);
    assert!(apart(u.aim_az, az) < 0.06, "azimuth {} for {az}", u.aim_az);
    assert!((u.aim_el - el).abs() < 0.06, "elevation {} for {el}", u.aim_el);
    let slew = (turn / 0.9).max(el / 0.6);
    assert!(turning as f32 >= slew * 15.0 - 2.0, "{turning} frames for {slew} s");
    // And the seeker's 1.5 s lock after that.
    assert!(frame as f32 >= (slew + 1.5) * 15.0 - 2.0, "frame {frame} for {slew} s");
    // The missile leaves from the launch station: within a few metres of the vehicle.
    let m = sim.ai_missiles().iter().find(|m| m.spec == MIM72).expect("a MIM-72");
    let [e, n, _] = sim.units()[k].metres();
    assert!((m.pos[0] - e).hypot(m.pos[1] - n) < 15.0, "{:?}", m.pos);
    assert!(m.vel[2] > 0.0 && m.vel[0] > 0.0 && m.vel[1] > 0.0, "{:?}", m.vel);
}

/// It fires its four missiles one after the other, its rails empty are reloaded from its
/// stockpile, and with nothing left to shoot at the launch station turns back to rest.
#[test]
fn a_chaparral_empties_its_rails_reloads_and_rests() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, mut f) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_chaparral(o.x, o.y);
    let k = sim.units().len() - 1;
    let rest = sim.units()[k];
    let enemy = find(&sim, 0x001, Some("Komarno"));
    let at = (o.x + 0x60, o.y - 0x60);
    run(&mut sim, &idle(), 60);
    let mut launches = Vec::new();
    let mut rounds = 4;
    for frame in 0..10 * 60 * 15 {
        // The next raider once the last is down.
        if sim.flights()[f].flags & fflags::DESTROYED != 0 {
            f = sim.spawn_fighter(enemy, o.x, o.y, 8, false, FighterTask::Patrol);
            sim.set_fighter_loadout(f, Default::default());
        }
        hold(&mut sim, f, at, 2000);
        sim.step(&idle(), 15);
        let u = sim.units()[k];
        if u.rounds < rounds {
            rounds = u.rounds;
            launches.push(frame);
        }
        if rounds == 0 {
            break;
        }
    }
    assert_eq!(launches.len(), 4, "{launches:?}");
    assert!(launches.windows(2).all(|w| w[1] - w[0] >= 6 * 15 - 1), "{launches:?}");
    // Empty, its crew reloads it from its stockpile (four minutes of the host's clock).
    assert_eq!(sim.stockpile(k), 8);
    sim.tick_refills(1.0);
    assert!(sim.refill_left(k) > 0.0);
    sim.tick_refills(240.0);
    assert_eq!((sim.units()[k].rounds, sim.stockpile(k)), (4, 4));
    // Nothing to shoot at: the rails come down and round to where they rest.
    for u in sim.flights_mut().iter_mut() {
        u.flags |= fflags::DESTROYED;
    }
    run(&mut sim, &idle(), 20);
    let u = sim.units()[k];
    assert!(!u.tracking);
    assert!(apart(u.aim_az, rest.aim_az) < 1e-3 && u.aim_el.abs() < 1e-3, "{u:?}");
}

/// The Chaparral serves from 1969 to 1998: a theater's Cold War airfields have one, today's
/// have none, and a site asked for today gets the era's gun.
#[test]
fn the_chaparral_serves_only_in_its_years() {
    use stealth_mission::Era;
    let count = |sim: &Sim| sim.units().iter().filter(|u| u.kind == GroundKind::Chaparral).count();
    for (theater, era, fielded) in
        [(3, Era::Native, true), (3, Era::Modern, false), (9, Era::Native, false)]
    {
        let mut sim = campaign_in(theater, era);
        quiet(&mut sim);
        let home = find(&sim, 0x401, None);
        let o = sim.objects()[home];
        sim.place_defences(o.x, o.y, true, true);
        assert_eq!(count(&sim), fielded as usize, "theater {theater} {era:?}: airfield");
        sim.place_chaparral(o.x + 0x40, o.y);
        assert_eq!(count(&sim), 2 * fielded as usize, "theater {theater} {era:?}: site");
        let last = sim.units().last().unwrap().kind;
        assert_eq!(last == GroundKind::Gepard, !fielded, "theater {theater} {era:?}: {last:?}");
    }
}

#[test]
fn a_cap_defends_its_airfield_with_missiles() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, raider) = raid(&mut sim);
    let o = sim.objects()[home];
    // Scrambled as the campaign does, with the raider 30 km out.
    until_near(&mut sim, raider, (o.x, o.y), 0x780);
    let cap = sim.spawn_fighter(home, o.x, o.y, 9, true, FighterTask::Cap);
    let f = sim.campaign_flight(cap).unwrap();
    assert_eq!(f.task, FighterTask::Cap);
    assert_eq!(f.anchor, (o.x, o.y));
    assert!(f.loadout.stores.iter().all(|s| s.count == 0 || [AIM120, AIM9].contains(&s.missile)));
    let mut seen = Vec::new();
    assert!(until_down(&mut sim, 8, 15 * 60, &mut seen), "the CAP never got the raider");
    assert!(seen.iter().any(|s| [AIM120, AIM9].contains(s)), "{seen:?}");
}

#[test]
fn a_cap_stays_home_and_lands() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x401, Some("Neuburg"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    let (o, e) = (sim.objects()[home], sim.objects()[enemy]);
    assert!((e.x - o.x).abs().max((e.y - o.y).abs()) > CAP_LEASH, "Komarno too close");
    // An enemy patrol over its own base, out of the bubble.
    sim.spawn_fighter(enemy, e.x, e.y, 8, false, FighterTask::Patrol);
    let cap = sim.spawn_fighter(home, o.x, o.y, 9, true, FighterTask::Cap);
    let mut landed = false;
    for _ in 0..30 * 60 {
        for ev in run(&mut sim, &idle(), 1) {
            match ev {
                SimEvent::CampaignFlightDestroyed { tag, .. } => panic!("{tag} shot down"),
                SimEvent::CampaignFlightLanded { tag: 9, .. } => landed = true,
                _ => {}
            }
        }
        if landed {
            break;
        }
        if let Some(f) = sim.campaign_flight(cap) {
            assert!(f.target.is_none(), "went for an aircraft out of its bubble");
            let u = sim.flights()[cap];
            assert!(
                (u.x - o.x).abs().max((u.y - o.y).abs()) < CAP_BUBBLE,
                "strayed {},{} from home",
                u.x - o.x,
                u.y - o.y
            );
        }
    }
    assert!(landed, "the CAP never landed");
}

#[test]
fn a_cap_does_not_follow_into_enemy_territory() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, raider) = raid(&mut sim);
    let o = sim.objects()[home];
    until_near(&mut sim, raider, (o.x, o.y), 0x780);
    let cap = sim.spawn_fighter(home, o.x, o.y, 9, true, FighterTask::Cap);
    sim.set_fighter_loadout(cap, Default::default());
    // Wait until the CAP has the raider.
    let mut engaged = false;
    for _ in 0..30 * 60 {
        run(&mut sim, &idle(), 1);
        if sim.campaign_flight(cap).and_then(|f| f.target) == Some(raider) {
            engaged = true;
            break;
        }
    }
    assert!(engaged, "the CAP never went for the raider");
    // Dragged out past the leash: it lets go.
    let u = &mut sim.flights_mut()[cap];
    u.x = o.x + CAP_LEASH + 0x100;
    u.wx = u.x << 5;
    run(&mut sim, &idle(), 2);
    assert_eq!(sim.campaign_flight(cap).and_then(|f| f.target), None);
}

#[test]
fn a_friendly_fighter_leaves_the_player_alone() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x401, Some("Neuburg"));
    let o = sim.objects()[home];
    let cap = sim.spawn_fighter(home, o.x, o.y, 9, true, FighterTask::Cap);
    let st = sim.respawn_player(home, None);
    let (x, y) = Sim::map_to_world(o.x + 0x100, o.y);
    let ps = PlayerState {
        x,
        y,
        altitude: 3000,
        height: 3000,
        velocity: 400 * 27,
        gear_up: true,
        on_ground: false,
        fuel: 10000,
        ..st
    };
    for _ in 0..120 {
        sim.raise_alarm();
        run(&mut sim, &ps, 1);
        assert_ne!(sim.flights()[cap].mode, 1, "the CAP went for the player");
    }
}

#[test]
fn an_enemy_strike_bombs_the_airfield_and_flies_home() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let to = find(&sim, 0x401, Some("Neuburg"));
    let i = sim.spawn_striker(from, to, 55, false);
    assert!(!sim.campaign_flight(i).unwrap().blue);
    let (mut bombed, mut landed) = (false, false);
    for _ in 0..60 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::GroundDestroyed { object, by: None, .. } if object == to => bombed = true,
                SimEvent::CampaignFlightLanded { tag: 55, .. } => landed = true,
                _ => {}
            }
        }
        if landed {
            break;
        }
    }
    assert!(bombed, "the airfield was not bombed");
    assert!(sim.objects()[to].flags & oflags::DESTROYED != 0);
    assert!(landed, "the strike aircraft did not get home");
}

#[test]
fn a_sead_strike_gets_its_missile_off_at_a_live_sam_site() {
    let (_, mut sim) = campaign();
    sim.units_mut().clear();
    let from = find(&sim, 0x401, None);
    let b = sim.objects()[from];
    // The enemy SAM site nearest the base keeps its radar; every other one is off.
    let sam = (3..sim.objects().len())
        .filter(|&i| {
            let o = sim.objects()[i];
            o.flags & 0xF0F == 0 && o.unit_type != 0 && sim.site_lock_range(o.unit_type) > 0
        })
        .min_by_key(|&i| {
            let o = sim.objects()[i];
            (o.x - b.x).abs().max((o.y - b.y).abs())
        })
        .expect("a SAM site");
    for (i, o) in sim.objects_mut().iter_mut().enumerate() {
        if i != sam {
            o.unit_type = 0;
        }
    }
    let i = sim.spawn_striker(from, sam, 56, true);
    let (mut hit, mut lost) = (false, false);
    for _ in 0..60 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::GroundDestroyed { object, by: None, .. } if object == sam => hit = true,
                SimEvent::CampaignFlightDestroyed { tag: 56, .. } => lost = true,
                _ => {}
            }
        }
        if hit {
            break;
        }
    }
    assert!(hit, "the SAM site was not hit");
    assert!(!lost, "the SAM site shot the strike aircraft down");
    assert!(sim.campaign_flight(i).is_some_and(|f| f.strike.is_none()), "it fired");
}

#[test]
fn an_enemy_helicopter_lands_at_a_friendly_place() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let to = find(&sim, 0x401, Some("Neuburg"));
    let i = sim.spawn_insertion_for(from, to, 9, 0, false);
    let f = sim.campaign_flight(i).unwrap();
    assert!(!f.blue && !sim.friendly_unit(i, sim.flights()[i].spec));
    let mut landed = false;
    for _ in 0..40 * 60 {
        landed |= run(&mut sim, &idle(), 1)
            .iter()
            .any(|e| matches!(e, SimEvent::CampaignFlightLanded { tag: 9, .. }));
        if landed {
            break;
        }
    }
    assert!(landed, "the Hind did not land within 40 minutes");
}

#[test]
fn lost_guns_are_wrecks_until_replaced() {
    let (_, mut sim) = campaign();
    sim.units_mut().clear();
    let o = sim.objects()[find(&sim, 0x001, Some("Tabor"))];
    sim.place_defences(o.x, o.y, true, false);
    let alive = |sim: &Sim| sim.units().iter().filter(|u| !u.destroyed).count();
    let n = alive(&sim);
    assert!(n >= 2);
    sim.wreck_defences(o.x, o.y, false, 2);
    assert_eq!(alive(&sim), n - 2);
    sim.restore_defence(o.x, o.y, false);
    assert_eq!(alive(&sim), n - 1);
}

#[test]
fn an_attack_drone_dives_into_its_target() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let to = find(&sim, 0x401, Some("Neuburg"));
    sim.spawn_drone(from, to, 77, false);
    let t = sim.objects()[to];
    let (mut hit, mut gone) = (false, false);
    for _ in 0..4 * 60 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::GroundDestroyed { object, by: None, .. } if object == to => hit = true,
                // It blows up on the target, on the ground (not short of it in the air).
                SimEvent::Explosion { x, y, alt, kind: -6 } => {
                    assert_eq!(alt, 0);
                    assert!((x - t.x).abs() < 0x20 && (y - t.y).abs() < 0x20, "{x},{y}");
                }
                SimEvent::CampaignFlightDestroyed { tag: 77, by_player, by, .. } => {
                    assert!(!by_player && by.is_none(), "nobody's kill");
                    gone = true;
                }
                SimEvent::CampaignFlightLanded { tag: 77, .. } => panic!("a drone does not land"),
                _ => {}
            }
        }
        if hit && gone {
            return;
        }
    }
    panic!("hit {hit}, gone {gone}");
}

#[test]
fn an_awacs_orbits_until_called_home() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let o = sim.objects()[from];
    let (gx, gy) = (o.x + 0x600, o.y);
    let i = sim.spawn_awacs(from, gx, gy, 88, false);
    run(&mut sim, &idle(), 20 * 60);
    let u = sim.flights()[i];
    assert!(sim.campaign_flight(i).is_some_and(|f| f.tag == 88), "still up");
    assert!((u.x - gx).abs() < 0x300 && (u.y - gy).abs() < 0x300, "{},{}", u.x, u.y);
    sim.recall_flight(88);
    let mut landed = false;
    for _ in 0..60 * 60 {
        landed |= run(&mut sim, &idle(), 1)
            .iter()
            .any(|e| matches!(e, SimEvent::CampaignFlightLanded { tag: 88, .. }));
        if landed {
            break;
        }
    }
    assert!(landed, "the AWACS did not land");
}

#[test]
fn a_drone_that_crashes_short_destroys_nothing() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let to = find(&sim, 0x401, Some("Neuburg"));
    let i = sim.spawn_drone(from, to, 78, false);
    // On the ground far from its target: it crashes there.
    sim.flights_mut()[i].alt = 0;
    let mut gone = false;
    for _ in 0..60 {
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::GroundDestroyed { object, .. } if object == to => panic!("destroyed"),
                SimEvent::CampaignFlightDestroyed { tag: 78, .. } => gone = true,
                _ => {}
            }
        }
    }
    assert!(gone);
    assert_eq!(sim.objects()[to].flags & oflags::DESTROYED, 0);
}

/// An SA-9 or SA-13 covers an enemy airfield, a forward battery and a column on the road, one
/// each; in the Vietnam era, which has no SA-13 yet, all are SA-9s.
#[test]
fn infrared_missile_vehicles_cover_airfields_batteries_and_columns() {
    use stealth_mission::Era;
    for era in [Era::Native, Era::Vietnam] {
        let mut sim = campaign_in(3, era);
        quiet(&mut sim);
        let ir = |sim: &Sim| sim.units().iter().filter(|u| u.kind.ir_vehicle()).count();
        let o = sim.objects()[find(&sim, 0x001, Some("Tabor"))];
        sim.place_defences(o.x, o.y, true, false);
        assert_eq!(ir(&sim), 1, "{era:?}: airfield");
        sim.place_battery(0x4000, 0x4000);
        assert_eq!(ir(&sim), 2, "{era:?}: battery");
        sim.spawn_convoy(2, false, &[GroundKind::Sa13], &[(0x1140, 0x1400), (0x1b40, 0x1400)]);
        assert_eq!(ir(&sim), 3, "{era:?}: column");
        if era == Era::Vietnam {
            assert!(sim.units().iter().all(|u| u.kind != GroundKind::Sa13));
        }
    }
}

#[test]
fn a_forward_battery_is_enemy_guns_around_its_point() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (x, y) = (0x4000, 0x4000);
    sim.place_battery(x, y);
    let units = sim.units();
    assert!((6..=8).contains(&units.len()), "{} units", units.len());
    for (k, u) in units.iter().enumerate() {
        assert!(!sim.aaa_blue(k) && !u.destroyed);
        let d = stealth_sim::math::approx(u.x - x, u.y - y);
        assert!(d <= 0x60, "unit {k} {d} away");
    }
}

/// No gun is placed inside another: a battery's stand within a few map cells of each other, each
/// in a cell of its own.
#[test]
fn placed_defences_never_share_a_map_cell() {
    use stealth_mission::Era;
    for era in [Era::Native, Era::Vietnam] {
        for k in 0..40 {
            let mut sim = campaign_in(3, era);
            quiet(&mut sim);
            let (x, y) = (0x3000 + k * 97, 0x4000 + k * 61);
            sim.place_battery(x, y);
            sim.place_defences(x + 0x200, y, true, false);
            let mut cells: Vec<_> = sim.units().iter().map(|u| (u.x, u.y)).collect();
            let n = cells.len();
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), n, "{era:?} at ({x}, {y})");
        }
    }
}

#[test]
fn a_pilot_down_behind_the_lines_waits_for_the_rescue_helicopter() {
    let (_, mut sim) = campaign();
    let base = find(&sim, 0x401, None);
    sim.respawn_player(base, None);
    // Nearest to an enemy airfield, far from the friendly ones.
    let o = (3..sim.objects().len())
        .map(|i| sim.objects()[i])
        .find(|o| o.flags & 0xF0F == oflags::AIRFIELD)
        .expect("enemy airfield");
    let (x, y) = Sim::map_to_world(o.x + 0x80, o.y);
    let mut ps = PlayerState {
        x,
        y,
        altitude: 2000,
        height: 2000,
        velocity: 250 * 27,
        gear_up: true,
        fuel: 10000,
        on_ground: false,
        ..Default::default()
    };
    ps.cmd.eject = true;
    let mut ev = sim.step(&ps, 15);
    ps.cmd = Commands::default();
    ev.extend(run(&mut sim, &ps, 120));
    assert!(ev.iter().any(|e| matches!(e, SimEvent::PilotDown { .. })), "{ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, SimEvent::SortieEnded(_))));
    let c = sim.csar().expect("rescue on its way").clone();
    assert!(!sim.player_absent());
    // The friendly air defence leaves the Black Hawk alone, the enemy's goes for it.
    let side = |i: usize| sim.friendly_unit(i, sim.flights()[i].spec);
    assert!(side(c.rescue));
    assert!(c.hunters.iter().all(|&i| !side(i)));
    // Skip the extraction: the sortie ends as an ejection, the helicopters go home.
    sim.end_sortie(0);
    let ev = sim.take_pilot_events();
    let end = ev.iter().find_map(|e| match e.event {
        SimEvent::SortieEnded(e) => Some(e),
        _ => None,
    });
    assert_eq!(end.map(|e| (e.outcome, e.landing_type)), Some((0, 2)));
    assert!(sim.csar().is_none());
    for i in std::iter::once(c.rescue).chain(c.hunters) {
        let u = sim.flights()[i];
        assert!(u.flags & fflags::DESTROYED != 0 || u.flags & fflags::RTB != 0, "{u:?}");
    }
}

use stealth_sim::ai_missions::{A10, AH1Z, AiTask, F16, F117};

#[test]
fn an_ai_recon_flight_photographs_its_object_and_flies_home() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let i = sim.spawn_ai_mission(from, F117, AiTask::Recon(to), 61, true);
    assert_eq!(sim.flights()[i].spec, F117);
    let (mut photo, mut landed) = (false, false);
    for _ in 0..60 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            match e {
                SimEvent::CampaignPhotographed { tag: 61, .. } => photo = true,
                SimEvent::CampaignFlightLanded { tag: 61, .. } => landed = true,
                _ => {}
            }
        }
        if landed {
            break;
        }
    }
    assert!(photo, "no photo");
    assert!(landed, "it did not get home");
}

#[test]
fn ai_gunships_fire_at_the_enemys_guns() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let b = sim.objects()[from];
    let (x, y) = (b.x + 0x300, b.y);
    sim.place_defences(x, y, false, false);
    assert!(!sim.units().is_empty());
    for tag in [71, 72] {
        sim.spawn_ai_mission(from, AH1Z, AiTask::Ground(x, y), tag, true);
    }
    let mut seen = Vec::new();
    until_down(&mut sim, 0, 20 * 60, &mut seen);
    assert!(seen.contains(&27), "no rockets at the guns: {seen:?}");
}

/// A CAS flight of two Tornados fires its rockets at the units of its objective (not at the
/// enemy unit nearest its point), one unit each, in several passes, flying out and back in
/// between, and goes home once the objective is gone or its passes are flown.
#[test]
fn ai_cas_flies_several_passes_at_its_objectives_units() {
    use stealth_sim::aaa::GroundKind;
    use stealth_sim::ai_missions::TORNADO;
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let b = sim.objects()[from];
    let (x, y) = (b.x + 0x600, b.y);
    sim.place_defences(x, y, false, false);
    let n = sim.units().len();
    assert!(n >= 4, "{n} units");
    // Tanks (they do not shoot at aircraft); the first right on the point, not the objective's.
    for (k, u) in sim.units_mut().iter_mut().enumerate() {
        u.kind = GroundKind::T90;
        (u.x, u.y) = if k == 0 { (x, y) } else { (x + 0x40, y + 0x10 * k as i32) };
    }
    let objective: Vec<u32> = (1..n as u32).collect();
    for tag in [71, 72] {
        sim.spawn_ai_mission(from, TORNADO, AiTask::Ground(x, y), tag, true);
        sim.set_cas_units(tag, &objective);
    }
    let (mut aimed, mut fired, mut home) = (Vec::new(), 0, 0);
    let mut seen: Vec<(usize, usize)> = Vec::new();
    for _ in 0..30 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            if matches!(e, SimEvent::CampaignFlightLanded { tag: 71 | 72, .. }) {
                home += 1;
            }
        }
        for m in sim.ai_missiles() {
            if let Some(g) = m.ground
                && !seen.contains(&(m.target, g))
            {
                seen.push((m.target, g));
                aimed.push(g);
                fired += 1;
            }
        }
        if home == 2 {
            break;
        }
    }
    eprintln!("rockets at {aimed:?}");
    assert_eq!(home, 2, "not both home");
    assert!(fired > 2, "only {fired} salvos: one pass each");
    assert!(!aimed.contains(&0), "rockets at the unit outside the objective: {aimed:?}");
}

#[test]
fn a_pilot_takes_over_an_ai_aircraft_where_it_flies_and_hands_it_back() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = sim.objects()[find(&sim, 0x001, Some("Tabor"))];
    let i = sim.spawn_ai_mission(from, F16, AiTask::Patrol(to.x, to.y), 81, true);
    run(&mut sim, &idle(), 4 * 60);
    let u = sim.flights()[i];
    assert!(u.flags & fflags::AIRBORNE != 0 && u.alt > 1000, "{u:?}");
    let airframe = Airframe { external_stores: true, ..Default::default() };
    let st = sim.take_control(0, 81, from, None, airframe).expect("taken over");
    assert_eq!((st.x, 0x10_0000 - st.y), (u.wx, u.wy));
    assert_eq!(st.heading, u.heading as u16);
    assert!(!st.on_ground && st.gear_up);
    assert!((st.velocity as f64 / 27.0) > 200.0, "{} kt", st.velocity / 27);
    assert!(sim.flight_of_tag(81).is_none(), "the AI does not fly it any more");
    assert!(!sim.pilot_absent(0) && sim.pilot_in_the_air(0));
    // No landing, no loss: the campaign hears nothing.
    let ev = run(&mut sim, &st, 1);
    assert!(!ev.iter().any(|e| matches!(
        e,
        SimEvent::CampaignFlightLanded { tag: 81, .. }
            | SimEvent::CampaignFlightDestroyed { tag: 81, .. }
    )));
    // Back to the AI where he is.
    let p = sim.pilot_input(0);
    assert!(sim.hand_over(0, 82, F16, AiTask::Patrol(to.x, to.y), from, false, true));
    let k = sim.flight_of_tag(82).expect("the AI flies it");
    let a = sim.flights()[k];
    assert_eq!((a.wx, a.wy), (p.x, 0x10_0000 - p.y));
    assert_eq!(a.heading, p.heading as i32 as i16 as i32);
    assert!(sim.pilot_absent(0));
    let ended: Vec<MissionEnd> = sim
        .take_pilot_events()
        .into_iter()
        .filter_map(|e| match e.event {
            SimEvent::SortieEnded(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0].outcome, OUTCOME_HANDED_OVER);
    // It flies on.
    run(&mut sim, &idle(), 30);
    assert!(sim.flight_of_tag(82).is_some());
}

#[test]
fn air_defences_find_a_stealthy_ai_aircraft_closer() {
    let mut fired = Vec::new();
    for spec in [F16, stealth_sim::ai_missions::F22] {
        let (_, mut sim) = campaign();
        quiet(&mut sim);
        let from = find(&sim, 0x401, Some("Neuburg"));
        let b = sim.objects()[from];
        let (px, py) = (b.x, b.y - 0x1000);
        // A SAM site the F-16 over the point is in reach of, the F-22 not.
        let site = &mut sim.objects_mut()[3];
        site.unit_type = 5;
        site.x = px + 0xA00;
        site.y = py;
        site.flags = 0;
        let i = sim.spawn_ai_mission(from, spec, AiTask::Patrol(px, py), 91, true);
        sim.set_fighter_loadout(i, Default::default());
        let mut seen = Vec::new();
        until_down(&mut sim, 91, 15 * 60, &mut seen);
        fired.push(!seen.is_empty());
    }
    assert_eq!(fired, [true, false], "SAMs fired at the F-16, the F-22");
}

/// The AI's F-117A, F-22A and Tornado fly their strikes nap of the earth (both flight models):
/// at about 100 ft over highland hills (300 m high), never into them, all the way to the target
/// and most of the way home.
#[test]
fn low_flyers_follow_the_terrain_to_the_target_and_home() {
    use stealth_sim::ai_missions::{F22, TORNADO};
    for realistic in [true, false] {
        for spec in [F117, F22, TORNADO] {
            let d = data();
            let s = MissionSettings {
                theater: 3,
                roe: 2,
                opponents: 1,
                kind: MissionKind::Strike,
                ..Default::default()
            };
            let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
            m.world = d.gdata.theaters[3].world.clone();
            m.weather = Default::default();
            let opts =
                SimOptions { campaign: true, realistic_ai_flight: realistic, ..Default::default() };
            let mut sim = Sim::with_options(&d.sim, &m, opts);
            quiet(&mut sim);
            let from = find(&sim, 0x401, Some("Neuburg"));
            let to = find(&sim, 0x001, Some("Tabor"));
            // Highland hills everywhere but round the base.
            let b = sim.objects()[from];
            let cell = hills::CELL_M / 15.625;
            let mask = (0..hills::DIM * hills::DIM)
                .map(|k| {
                    let (col, row) = ((k % hills::DIM) as f64, (k / hills::DIM) as f64);
                    let d = (col * cell - b.x as f64).hypot(row * cell - b.y as f64);
                    if d < 0x180 as f64 { 0 } else { 255 }
                })
                .collect();
            let hills = hills::Hills::from_bytes(mask).unwrap();
            sim.set_hills(hills.clone());
            let relief = sim.relief();
            let i = sim.spawn_ai_mission(from, spec, AiTask::Strike(to), 61, true);
            let (mut agl, mut fired) = (Vec::new(), false);
            for _ in 0..30 * 60 {
                let ev = run(&mut sim, &idle(), 1);
                let name = format!("{spec} (realistic {realistic})");
                assert!(
                    !ev.iter()
                        .any(|e| matches!(e, SimEvent::AircraftCrashed { unit } if *unit == i)),
                    "{name} flew into the ground"
                );
                let u = sim.flights()[i];
                let Some(f) = sim.campaign_flight(i) else { break };
                fired |= f.strike.is_none();
                // Away from the base (climbing out, the approach).
                let out = (u.x - b.x).abs().max((u.y - b.y).abs());
                if u.flags & (fflags::TAKEOFF | fflags::FINAL | fflags::ROLLOUT) == 0 && out > 0x500
                {
                    agl.push(u.alt - relief.height(u.x, u.y).max(hills.ground_alt(u.x, u.y)));
                }
            }
            agl.sort();
            let median = agl.get(agl.len() / 2).copied().unwrap_or(0);
            eprintln!("{spec} realistic {realistic}: lowest {} ft, median {median} ft", agl[0]);
            assert!(fired, "{spec} (realistic {realistic}) never fired");
            assert!(agl.len() > 300 && median < 200, "{spec} (realistic {realistic}): {median} ft");
            assert!(agl[0] > 20, "{spec} (realistic {realistic}): {} ft", agl[0]);
        }
    }
}

/// A blue strike aircraft of type `strike` 128 km short of Tabor flying east for it, and a red
/// fighter of type `fighter` (its patrol load) `dx`, `dy` map units off it heading `heading`,
/// both flying the realistic model.
fn intercept(strike: i32, fighter: i32, (dx, dy, heading): (i32, i32, i32)) -> (Sim, usize, usize) {
    use stealth_sim::ai_loadout::{AiLoadout, FighterTask};
    let d = data();
    let s = MissionSettings {
        theater: 3,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[3].world.clone();
    m.weather = Default::default();
    let opts = SimOptions { campaign: true, realistic_ai_flight: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    let t = sim.objects()[to];
    let i = sim.spawn_ai_mission(from, strike, AiTask::Strike(to), 61, true);
    let (sx, sy) = (t.x - 0x2000, t.y);
    place(&mut sim, i, sx, sy, 1200, 0x4000, 400);
    let f = sim.spawn_fighter(enemy, sx, sy, 8, false, FighterTask::Patrol);
    place(&mut sim, f, sx + dx, sy + dy, 4000, heading, 600);
    sim.flights_mut()[f].spec = fighter;
    let missile = if matches!(fighter, 0 | 25) { 19 } else { 21 };
    sim.set_fighter_loadout(f, AiLoadout::for_task(fighter, missile, FighterTask::Patrol));
    (sim, i, f)
}

/// Flight unit `i` in the air at map (x, y), `alt`, heading `heading`, `speed`.
fn place(sim: &mut Sim, i: usize, x: i32, y: i32, alt: i32, heading: i32, speed: i32) {
    let u = &mut sim.flights_mut()[i];
    (u.wx, u.wy, u.x, u.y, u.alt) = (x << 5, y << 5, x, y, alt);
    (u.heading, u.pitch, u.bank, u.speed) = (heading, 0, 0, speed);
    u.flags = fflags::EXISTS | fflags::AIRBORNE;
}

/// A Tornado on its way to the target, a MiG-23 coming at it head on: it keeps its Sidewinders
/// for the fight the MiG presses it into, shoots it down, and flies on to fire at its target.
#[test]
fn a_pressed_strike_aircraft_fights_off_its_attacker_and_flies_on() {
    use stealth_sim::ai_missions::TORNADO;
    // (From 0x900 map units an AA-7, which the Tornado only defends against once it is close,
    // got it.)
    let (mut sim, i, _) = intercept(TORNADO, 0, (0x800, 0, -0x4000));
    let (mut fought, mut shot_first, mut fighter_lost, mut fired_at_target) =
        (0, None, false, false);
    for _ in 0..15 * 60 {
        let ev = run(&mut sim, &idle(), 1);
        for e in &ev {
            match e {
                SimEvent::CampaignFlightDestroyed { tag: 61, .. } => panic!("the Tornado was lost"),
                SimEvent::CampaignFlightDestroyed { tag: 8, .. } => fighter_lost = true,
                _ => {}
            }
        }
        let Some(c) = sim.campaign_flight(i) else { break };
        if c.defending {
            fought += 1;
        }
        if c.loadout.missiles() < 2 && shot_first.is_none() {
            shot_first = Some(c.defending);
        }
        if c.strike.is_none() {
            fired_at_target = true;
            break;
        }
    }
    assert_eq!(shot_first, Some(true), "its Sidewinders went before it was pressed, or never");
    assert!(fighter_lost, "the MiG-23 got away");
    assert!(fought > 3 && fought < 60, "fought {fought} s");
    assert!(fired_at_target, "it never got on to its target");
}

/// An F-16 strike flight fires its AMRAAMs at a fighter coming on, without turning off its
/// course for it.
#[test]
fn a_strike_aircraft_shoots_at_an_enemy_coming_on() {
    let (mut sim, i, _) = intercept(F16, 0, (0x900, 0, -0x4000));
    for _ in 0..90 {
        run(&mut sim, &idle(), 1);
        let Some(c) = sim.campaign_flight(i) else { panic!("the F-16 was lost") };
        if c.loadout.missiles() < 4 {
            assert!(!c.defending, "it fired only once pressed");
            assert!(sim.ai_missiles().iter().any(|m| m.spec == stealth_sim::ai_loadout::AIM120));
            return;
        }
    }
    panic!("the F-16 never fired");
}

/// A MiG-29 coming at an A-10 from the side engages it, closes in and shoots it down (it does
/// not fly past it, nor round it): in the merge its AA-11s, its gun.
#[test]
fn a_fighter_engages_the_strike_aircraft_it_meets() {
    let (mut sim, i, f) = intercept(A10, 2, (0, 0x900, 0));
    let mut close = 0;
    for s in 0..5 * 60 {
        let ev = run(&mut sim, &idle(), 1);
        if ev.iter().any(|e| matches!(e, SimEvent::CampaignFlightDestroyed { tag: 61, .. })) {
            assert!(close < 60, "{close} s round the A-10 before getting it");
            return;
        }
        let (a, b) = (sim.flights()[i], sim.flights()[f]);
        if (a.x - b.x).abs().max((a.y - b.y).abs()) < 0xC0 {
            close += 1;
        }
        assert!(sim.campaign_flight(f).is_some(), "the MiG-29 was lost at {s} s");
    }
    panic!("the MiG-29 never got the A-10");
}

/// A player flying a cargo run (its tag on his aircraft): the fighters hunting or escorting
/// that tag follow him once he is in the air, not before.
#[test]
fn the_cargo_runs_hunters_follow_the_player_flying_it() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let base = find(&sim, 0x401, None);
    let st = sim.respawn_player(base, None);
    sim.set_cargo_tag(0, Some(77));
    let o = sim.objects()[base];
    let i = sim.spawn_ai_mission(
        base,
        stealth_sim::ai_missions::F16,
        stealth_sim::ai_missions::AiTask::Hunt(77, o.x + 0x400, o.y),
        900,
        true,
    );
    run(&mut sim, &st, 2);
    let goal = |sim: &Sim| sim.campaign_flight(i).expect("the escort").goal;
    assert_eq!(goal(&sim), (o.x + 0x400, o.y), "waits while he is on the ground");
    let (mx, my) = (o.x - 0x600, o.y + 0x300);
    let (x, y) = Sim::map_to_world(mx, my);
    let air = PlayerState {
        x,
        y,
        altitude: 3000,
        height: 3000,
        on_ground: false,
        velocity: 250 * 27,
        gear_up: true,
        ..st.clone()
    };
    run(&mut sim, &air, 2);
    // An escort keeps station 2 km to one side of him.
    let (gx, gy) = goal(&sim);
    let side = ((gx - mx).abs() - 0x80).abs();
    assert!(side <= 4 && (gy - my).abs() <= 4, "goal {:?} vs {:?}", (gx, gy), (mx, my));
}

/// An AI jet off a runway climbs out steeply enough to clear the trees past its end: well up
/// within a few hundred metres of lifting off.
#[test]
fn ai_jets_climb_clear_after_takeoff() {
    use stealth_sim::ai_missions::{AiTask, F16, F111};
    let d = data();
    for spec in [F16, F111] {
        let s = MissionSettings {
            theater: 0,
            roe: 2,
            opponents: 1,
            kind: MissionKind::Strike,
            ..Default::default()
        };
        let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
        m.world = d.gdata.theaters[0].world.clone();
        m.weather = Default::default();
        let mut sim =
            Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() });
        quiet(&mut sim);
        let b = (0..sim.objects().len())
            .find(|&i| {
                let o = sim.objects()[i];
                o.flags & oflags::AIRFIELD != 0 && o.flags & oflags::CARRIER == 0
            })
            .expect("an airfield");
        let (bx, by) = (sim.objects()[b].x, sim.objects()[b].y);
        let i =
            sim.spawn_ai_mission(b, spec, AiTask::Patrol(bx, by.wrapping_add(0x4000)), 300, true);
        let ground = sim.flights()[i].alt;
        let mut lift: Option<(i32, i32)> = None;
        let mut height = None;
        for _ in 0..15 * 60 {
            sim.step(&idle(), 15);
            let u = sim.flights()[i];
            match lift {
                None if u.alt > ground => lift = Some((u.wx, u.wy)),
                Some((x, y)) => {
                    let gone = ((u.wx - x) as f64).hypot((u.wy - y) as f64) * 0.488;
                    if gone >= 600.0 {
                        height = Some((u.alt - ground) as f64 * 0.488);
                        break;
                    }
                }
                None => {}
            }
        }
        let height = height.expect("the jet got airborne and 600 m on");
        assert!(height > 60.0, "spec {spec} only {height:.0} m up 600 m past lift-off");
    }
}

/// An AI jet landing sinks onto the runway over its last few hundred metres: its rollout starts
/// short of the runway's point, still up on the glide, where it used to drop to the runway in
/// one frame.
#[test]
fn ai_jets_sink_onto_the_runway() {
    use stealth_sim::ai_missions::{AiTask, F16};
    let d = data();
    let s = MissionSettings {
        theater: 0,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[0].world.clone();
    m.weather = Default::default();
    let mut sim =
        Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() });
    quiet(&mut sim);
    let b = (0..sim.objects().len())
        .find(|&i| {
            let o = sim.objects()[i];
            o.flags & oflags::AIRFIELD != 0 && o.flags & oflags::CARRIER == 0
        })
        .expect("an airfield");
    let (bx, by) = (sim.objects()[b].x, sim.objects()[b].y);
    let i = sim.spawn_ai_mission(b, F16, AiTask::Patrol(bx, by.wrapping_add(0x4000)), 300, true);
    // Out on a long final 8 km south of the runway, heading for it, 300 m up.
    {
        let u = &mut sim.flights_mut()[i];
        u.flags = fflags::EXISTS | fflags::AIRBORNE | fflags::RTB | fflags::FINAL;
        u.wp = b as i32;
        u.x = bx;
        u.y = by + 0x200;
        u.wx = u.x << 5;
        u.wy = u.y << 5;
        u.alt = 600;
        u.heading = 0;
        u.pitch = 0;
        u.bank = 0;
        u.speed = 400;
    }
    let (mut drop, mut rolled, mut last) = (0, false, sim.flights()[i].alt);
    for _ in 0..15 * 180 {
        sim.step(&idle(), 15);
        let u = sim.flights()[i];
        drop = drop.max(last - u.alt);
        last = u.alt;
        rolled |= u.flags & fflags::ROLLOUT != 0;
        if rolled && u.speed <= 0 {
            break;
        }
    }
    assert!(rolled, "the jet rolled out");
    assert!(last <= 12, "down on the runway at {last}");
    assert!(drop < 16, "it dropped {drop} altitude units in one frame");
}

/// AI jets taking off from a carrier take its four catapults, a fifth queued behind one: each
/// held there with no speed through the run-up and the shooter's signal, then shot off along
/// the track at take-off speed, never two on one catapult.
#[test]
fn ai_jets_launch_from_the_catapults() {
    use stealth_sim::catapult::{AiLaunch, Phase};
    let d = data();
    let s = MissionSettings {
        theater: 1,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[1].world.clone();
    m.weather = Default::default();
    let mut sim =
        Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() });
    quiet(&mut sim);
    let b = (0..sim.objects().len())
        .find(|&i| sim.objects()[i].flags & oflags::CARRIER != 0)
        .expect("a carrier");
    let to = sim.objects()[find(&sim, 0x001, None)];
    let units: Vec<usize> = (0..5)
        .map(|k| sim.spawn_ai_mission(b, F16, AiTask::Patrol(to.x, to.y), 300 + k, true))
        .collect();
    let launch = |sim: &Sim, i: usize| AiLaunch::decode(sim.flights()[i].cat);
    // The bow's catapults first (the landing deck stays free), the waist's for a third and a
    // fourth.
    let cats: Vec<usize> = units[..4].iter().map(|&i| launch(&sim, i).unwrap().cat).collect();
    assert_eq!(cats, [0, 1, 2, 3]);
    let o = sim.objects()[b];
    let (_, pn) = stealth_sim::catapult::pivot(o.x, o.y);
    let ahead = |c: usize| {
        (sim.catapult(b, c).north - pn)
            * if sim.catapult(b, c).heading_rad().cos() > 0.0 { 1.0 } else { -1.0 }
    };
    assert!(ahead(0) > 0.0 && ahead(1) > 0.0, "the first two on the bow");
    assert!(ahead(2) < ahead(0) && ahead(3) < ahead(1), "the waist's behind them");
    assert!(units[..4].iter().all(|&i| launch(&sim, i).unwrap().phase == Phase::Tension));
    assert_eq!(launch(&sim, units[4]).unwrap().phase, Phase::Wait);
    let mut phases: Vec<Vec<Phase>> = vec![Vec::new(); 5];
    let mut left = [false; 5];
    for _ in 0..15 * 90 {
        sim.step(&idle(), 15);
        let mut on = Vec::new();
        for (k, &i) in units.iter().enumerate() {
            let u = sim.flights()[i];
            match launch(&sim, i) {
                Some(l) => {
                    if phases[k].last() != Some(&l.phase) {
                        phases[k].push(l.phase);
                    }
                    if matches!(l.phase, Phase::Tension | Phase::Shoot) {
                        assert_eq!(u.speed, 0, "unit {k} moves on the catapult");
                        let c = sim.catapult(b, l.cat);
                        let n = 0x8000 as f64 * 32.0 - u.wy as f64;
                        assert!(
                            (u.wx as f64 - c.east).abs() < 2.0 && (n - c.north).abs() < 2.0,
                            "unit {k} off its catapult"
                        );
                        on.push(l.cat);
                    }
                }
                None if !left[k] && !phases[k].is_empty() => {
                    left[k] = true;
                    assert!(u.speed >= 150, "unit {k} off the catapult at {}", u.speed);
                }
                None => {}
            }
        }
        on.sort();
        assert!(on.windows(2).all(|w| w[0] != w[1]), "two on a catapult: {on:?}");
    }
    for (k, p) in phases.iter().enumerate() {
        let t = p.iter().position(|p| *p == Phase::Tension).expect("on a catapult");
        assert_eq!(&p[t..], &[Phase::Tension, Phase::Shoot, Phase::Stroke], "unit {k}: {p:?}");
        assert!(left[k], "unit {k} never launched");
        let u = sim.flights()[units[k]];
        assert!(u.alt > 300, "unit {k} not climbing: {u:?}");
    }
    assert_eq!(phases[4][0], Phase::Wait);
}

/// A campaign simulation of a theater with a friendly carrier (the Persian Gulf).
fn carrier_campaign() -> Sim {
    let d = data();
    let s = MissionSettings {
        theater: 1,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[1].world.clone();
    m.weather = Default::default();
    Sim::with_options(&d.sim, &m, SimOptions { campaign: true, ..Default::default() })
}

#[test]
fn an_ai_asw_flight_finds_its_submarine_and_torpedoes_it() {
    use stealth_sim::ai_missions::UH60;
    let mut sim = carrier_campaign();
    quiet(&mut sim);
    let carrier = (3..sim.objects().len())
        .find(|&i| sim.objects()[i].flags & 0x0200 != 0)
        .expect("a carrier");
    let o = sim.objects()[carrier];
    sim.spawn_ai_mission(carrier, UH60, AiTask::Patrol(o.x, o.y), 71, true);
    sim.start_ai_hunt(5, 71, stealth_sim::asw::HuntTarget::Carrier(carrier), 9);
    sim.spawn_ai_mission(carrier, UH60, AiTask::Patrol(o.x, o.y), 72, true);
    sim.start_ai_hunt(5, 72, stealth_sim::asw::HuntTarget::Carrier(carrier), 9);
    assert_eq!(sim.asw().subs.len(), 1, "one submarine for the mission");
    assert_eq!(sim.asw().ai_hunts[0].tags, vec![71, 72]);
    let mut sunk = None;
    for t in 0..45 * 60 {
        if run(&mut sim, &idle(), 1)
            .iter()
            .any(|e| matches!(e, SimEvent::CampaignSubSunk { tag: 71 }))
        {
            sunk = Some(t);
            break;
        }
    }
    assert!(
        sunk.is_some_and(|t| t > 180),
        "not sunk: {:?} {:?}",
        sim.asw().ai_hunts,
        sim.asw().subs
    );
    assert!(sim.asw().torpedoes.iter().all(|t| t.owner == stealth_sim::asw::AI_OWNER));
    // The hunt is over: its helicopters fly home.
    run(&mut sim, &idle(), 2);
    assert!(sim.asw().ai_hunts.is_empty());
    for tag in [71, 72] {
        if let Some(i) = sim.flight_of_tag(tag) {
            assert!(sim.flights()[i].flags & fflags::RTB != 0);
        }
    }
}

/// An Iskander from 150 km east of Neuburg comes down on it within its flight time and
/// destroys it.
#[test]
fn an_iskander_hits_its_target() {
    use stealth_sim::strike_missiles::MissileKind;
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x401, Some("Neuburg"));
    let o = sim.objects()[home];
    let from = (o.x + 9600, o.y);
    sim.launch_strike_missile(MissileKind::Iskander, from, None, (o.x, o.y), Some(home), 900);
    let mut hit = None;
    for s in 0..200 {
        for e in run(&mut sim, &idle(), 1) {
            if let SimEvent::StrikeMissileImpact { tag: 900, kills, .. } = e {
                hit = Some((s, kills));
            }
        }
        if hit.is_some() {
            break;
        }
    }
    let (secs, kills) = hit.expect("it never came down");
    assert!((80..130).contains(&secs), "{secs} s for 150 km");
    assert!(kills >= 1);
    assert!(sim.objects()[home].flags & oflags::DESTROYED != 0);
}

/// Over a NASAMS battery an Iskander is not engaged (it is too high and fast for it); a
/// Patriot battery fires at it.
#[test]
fn only_the_patriot_engages_a_ballistic_missile() {
    use stealth_sim::strike_missiles::MissileKind;
    for (patriot, want) in [(false, false), (true, true)] {
        let (_, mut sim) = campaign();
        quiet(&mut sim);
        let home = find(&sim, 0x401, Some("Neuburg"));
        let o = sim.objects()[home];
        if patriot {
            sim.place_patriot(o.x + 0x100, o.y);
        } else {
            sim.place_nasams(o.x + 0x100, o.y);
        }
        let i = sim.launch_strike_missile(
            MissileKind::Iskander,
            (o.x + 9600, o.y),
            None,
            (o.x, o.y),
            Some(home),
            900,
        );
        let mut engaged = false;
        for _ in 0..200 {
            let ev = run(&mut sim, &idle(), 1);
            engaged |= sim.ai_missiles().iter().any(|m| m.target == i && m.ground.is_none());
            if ev.iter().any(|e| {
                matches!(
                    e,
                    SimEvent::StrikeMissileImpact { tag: 900, .. }
                        | SimEvent::CampaignFlightDestroyed { tag: 900, .. }
                )
            }) {
                break;
            }
        }
        assert_eq!(engaged, want, "patriot {patriot}");
    }
}

/// A Kh-101 cruise missile is engaged by a NASAMS battery at its target.
#[test]
fn a_nasams_battery_engages_a_cruise_missile() {
    use stealth_sim::strike_missiles::MissileKind;
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x401, Some("Neuburg"));
    let o = sim.objects()[home];
    sim.place_nasams(o.x + 0x80, o.y);
    let i = sim.launch_strike_missile(
        MissileKind::Kh101,
        (o.x + 2500, o.y),
        Some(300),
        (o.x, o.y),
        Some(home),
        901,
    );
    let mut engaged = false;
    for _ in 0..400 {
        let ev = run(&mut sim, &idle(), 1);
        engaged |= sim.ai_missiles().iter().any(|m| m.target == i && m.ground.is_none());
        if ev.iter().any(|e| {
            matches!(
                e,
                SimEvent::StrikeMissileImpact { tag: 901, .. }
                    | SimEvent::CampaignFlightDestroyed { tag: 901, .. }
            )
        }) {
            break;
        }
    }
    assert!(engaged, "the NASAMS never fired at it");
}

/// A Tomahawk passes over an enemy SAM site: one of the old systems (an SA-2) lets it go, one
/// made for such targets (an SA-15) fires at it.
#[test]
fn only_the_sams_made_for_it_engage_a_tomahawk() {
    use stealth_sim::strike_missiles::MissileKind;
    // Radar types (assets/sim/units.ron): the SA-2, the SA-15.
    for (radar, fires) in [(1, false), (26, true)] {
        let (_, mut sim) = campaign();
        quiet(&mut sim);
        let site = (3..sim.objects().len())
            .find(|&i| sim.objects()[i].flags & 0xF0F == 0 && i < 40)
            .expect("an enemy site");
        sim.objects_mut()[site].unit_type = radar;
        let o = sim.objects()[site];
        let i = sim.launch_strike_missile(
            MissileKind::Tomahawk,
            (o.x + 1500, o.y),
            Some(300),
            (o.x - 1500, o.y + 20),
            None,
            902,
        );
        let mut engaged = false;
        let mut over = false;
        for _ in 0..400 {
            let ev = run(&mut sim, &idle(), 1);
            engaged |= sim.ai_missiles().iter().any(|m| m.target == i && !m.blue);
            let u = sim.flights()[i];
            over |= (u.x - o.x).abs() < 0x40 && (u.y - o.y).abs() < 0x40;
            if ev.iter().any(|e| {
                matches!(
                    e,
                    SimEvent::StrikeMissileImpact { tag: 902, .. }
                        | SimEvent::CampaignFlightDestroyed { tag: 902, .. }
                )
            }) {
                break;
            }
        }
        assert!(over || engaged, "radar {radar}: the missile never came by the site");
        assert_eq!(engaged, fires, "radar {radar}");
    }
}

/// A Tu-95 flies to its launch point and lets its Kh-101s go, then turns home; an Iskander
/// TEL drives to its firing point and fires.
#[test]
fn a_bomber_and_a_tel_launch_their_missiles() {
    use stealth_sim::aaa::GroundKind;
    use stealth_sim::strike_missiles::{MissileKind, Salvo};
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x401, Some("Neuburg"));
    let enemy = find(&sim, 0x001, Some("Komarno"));
    let (t, e) = (sim.objects()[home], sim.objects()[enemy]);
    let launch = (e.x + (t.x - e.x) / 8, e.y + (t.y - e.y) / 8);
    let mut aims = [(0, 0); 6];
    aims[0] = (t.x, t.y);
    aims[1] = (t.x + 4, t.y);
    let salvo =
        Salvo { kind: MissileKind::Kh101, count: 2, aims, objects: [None; 6], tag: 0x7000_0000 };
    sim.spawn_missile_carrier(enemy, launch, salvo, false);
    let mut away = false;
    for _ in 0..30 * 60 {
        if run(&mut sim, &idle(), 1)
            .iter()
            .any(|e| matches!(e, SimEvent::StrikeMissilesAway { tag: 0x7000_0000, count: 2, .. }))
        {
            away = true;
            break;
        }
    }
    assert!(away, "the bomber never fired");
    // A TEL 2 km from its firing point.
    let to = (e.x, e.y - 64);
    let unit = sim.spawn_launcher(GroundKind::IskanderTel, (e.x, e.y), to, false, false);
    let mut arrived = false;
    for _ in 0..400 {
        if run(&mut sim, &idle(), 1)
            .iter()
            .any(|ev| matches!(ev, SimEvent::LauncherArrived { unit: u } if *u == unit))
        {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "the TEL never got there");
    assert_eq!(sim.launcher_at(unit), Some(to));
    // It sets up with its erector down; told to fire, it raises its missiles first.
    assert_eq!(sim.units()[unit].aim_el, 0.0);
    assert_eq!(sim.units()[unit].rounds, 2);
    let aims = [((t.x, t.y), Some(home)), ((t.x + 4, t.y), None)];
    let n = sim.fire_launcher(unit, MissileKind::Iskander, &aims, 0x7100_0000);
    assert_eq!(n, 2);
    let ev = run(&mut sim, &idle(), 10);
    assert!(!ev.iter().any(|e| matches!(e, SimEvent::StrikeMissilesAway { .. })), "erecting");
    assert!(sim.units()[unit].aim_el > 0.5 && sim.units()[unit].aim_el < 1.0);
    let ev = run(&mut sim, &idle(), 15);
    assert!(
        ev.iter()
            .any(|e| matches!(e, SimEvent::StrikeMissilesAway { tag: 0x7100_0000, count: 2, .. }))
    );
    assert_eq!(sim.units()[unit].rounds, 1, "one left, the other on its way");
    // The first lifted off the erector: just over the TEL, climbing straight up.
    let [ue, un, _] = sim.units()[unit].metres();
    let m = (0..sim.flights().len())
        .find(|&i| sim.ballistic_missile(i))
        .map(|i| sim.flights()[i])
        .expect("a missile up");
    let (me, mn) = (m.wx as f64 * M_PER_WU, (0x10_0000 - m.wy) as f64 * M_PER_WU);
    assert!((me - ue).hypot(mn - un) < 40.0, "{} m off the TEL", (me - ue).hypot(mn - un));
    assert!(m.pitch > 0x3000, "pitch {:#x}", m.pitch);
    run(&mut sim, &idle(), 10);
    assert_eq!(sim.units()[unit].rounds, 0);
    // Empty, it lowers its erector and leaves three minutes on.
    run(&mut sim, &idle(), 60);
    assert_eq!(sim.units()[unit].aim_el, 0.0);
    assert!(!sim.units()[unit].gone);
    run(&mut sim, &idle(), 130);
    assert!(sim.units()[unit].gone);
    assert_eq!(sim.launcher_at(unit), None);
}

/// Metres per world unit.
const M_PER_WU: f64 = 15.625 / 32.0;

/// A Flamingo launcher raises its rail to the launch angle; the missile leaves along it on its
/// booster, slowly at first.
#[test]
fn a_flamingo_leaves_its_rail() {
    use stealth_sim::strike_missiles::MissileKind;
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x001, Some("Komarno"));
    let o = sim.objects()[home];
    let at = (o.x - 3000, o.y);
    let unit = sim.spawn_launcher(GroundKind::FlamingoLauncher, at, at, true, true);
    assert!(sim.launcher_loaded(unit));
    assert_eq!(
        sim.fire_launcher(unit, MissileKind::Flamingo, &[((o.x, o.y), Some(home))], 0x7200_0000),
        1
    );
    assert!(!sim.launcher_loaded(unit));
    let mut up = None;
    for f in 0..20 * 15 {
        sim.step(&idle(), 15);
        if let Some(i) = (0..sim.flights().len()).find(|&i| sim.cruise_missile(i)) {
            up = Some((i, f));
            break;
        }
    }
    let (i, _) = up.expect("it left");
    assert!((sim.units()[unit].aim_el - 0.5).abs() < 0.01);
    let m = sim.flights()[i];
    let [ue, un, _] = sim.units()[unit].metres();
    let (me, mn) = (m.wx as f64 * M_PER_WU, (0x10_0000 - m.wy) as f64 * M_PER_WU);
    assert!((me - ue).hypot(mn - un) < 15.0, "{} m off the launcher", (me - ue).hypot(mn - un));
    run(&mut sim, &idle(), 1);
    let m2 = sim.flights()[i];
    let moved = ((m2.wx - m.wx) as f64).hypot((m2.wy - m.wy) as f64) * M_PER_WU;
    assert!(moved > 15.0 && moved < 80.0, "{moved} m in its first second");
    assert!(m2.alt > m.alt);
    assert_eq!(sim.units()[unit].rounds, 0);
}

/// A Flamingo leaves on its rocket booster, which burns out and drops away after ten seconds;
/// it cruises on its turbofan.
#[test]
fn a_flamingo_drops_its_booster() {
    use stealth_sim::strike_missiles::MissileKind;
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let home = find(&sim, 0x001, Some("Komarno"));
    let o = sim.objects()[home];
    let i = sim.launch_strike_missile(
        MissileKind::Flamingo,
        (o.x - 3000, o.y),
        None,
        (o.x, o.y),
        Some(home),
        950,
    );
    run(&mut sim, &idle(), 5);
    assert_eq!(sim.strike_missile_motor(i), Some((true, true)));
    run(&mut sim, &idle(), 7);
    assert_eq!(sim.strike_missile_motor(i), Some((false, false)));
}

/// A jet's wingman on a carrier takes a catapult and holds there until its lead is launched,
/// then follows him off the deck.
#[test]
fn a_wingman_launches_after_its_lead() {
    use stealth_sim::catapult::{AiLaunch, Phase, from_report, report};
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let s = MissionSettings {
        theater: 1,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[1].world.clone();
    m.weather = Default::default();
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    quiet(&mut sim);
    let b = (0..sim.objects().len())
        .find(|&i| sim.objects()[i].flags & oflags::CARRIER != 0)
        .expect("a carrier");
    let mut p = sim.start_state_at(b);
    let me = sim.active_pilot();
    sim.request_wingman(me, F16);
    run(&mut sim, &p, 20);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Catapult));
    let i = sim.wingman_of(me).expect("on deck");
    let l = AiLaunch::decode(sim.flights()[i].cat).expect("on a catapult");
    assert_eq!(l.phase, Phase::Tension);
    let (mine, _) = from_report(p.catapult).unwrap();
    assert_ne!(l.cat, mine, "on his catapult");
    // He is launched: it runs up and goes.
    p.catapult = report(mine, Phase::Stroke);
    run(&mut sim, &p, 10);
    let u = sim.flights()[i];
    assert_eq!(u.cat, 0, "still on the catapult");
    assert!(u.speed >= 150 && u.flags & fflags::DESTROYED == 0);
}

/// Two wingmen on a carrier take two other catapults; Three holds until Two is launched.
#[test]
fn wingmen_launch_one_after_the_other() {
    use stealth_sim::catapult::{AiLaunch, Phase, from_report, report};
    let d = data();
    let s = MissionSettings {
        theater: 1,
        roe: 2,
        opponents: 1,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(78)).unwrap();
    m.world = d.gdata.theaters[1].world.clone();
    m.weather = Default::default();
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    quiet(&mut sim);
    let b = (0..sim.objects().len())
        .find(|&i| sim.objects()[i].flags & oflags::CARRIER != 0)
        .expect("a carrier");
    let mut p = sim.start_state_at(b);
    let me = sim.active_pilot();
    sim.request_wingmen(me, F16, 2);
    run(&mut sim, &p, 20);
    let wings = sim.wingmen_of(me);
    assert_eq!(wings.len(), 2);
    let cats: Vec<AiLaunch> = wings
        .iter()
        .map(|&i| AiLaunch::decode(sim.flights()[i].cat).expect("on a catapult"))
        .collect();
    let (mine, _) = from_report(p.catapult).unwrap();
    assert!(cats.iter().all(|l| l.cat != mine) && cats[0].cat != cats[1].cat, "{cats:?}");
    // He is launched: Two goes, Three still waits for it.
    p.catapult = report(mine, Phase::Stroke);
    let mut first = None;
    for f in 0..15 * 30 {
        run(&mut sim, &p, 1);
        let gone = |i: usize| sim.flights()[i].cat == 0;
        if gone(wings[1]) {
            assert!(gone(wings[0]), "Three before Two");
            assert!(first.is_some_and(|g| f > g), "together");
            return;
        }
        if first.is_none() && gone(wings[0]) {
            first = Some(f);
        }
    }
    panic!("not both launched: {first:?}");
}

#[test]
fn a_bay_jet_starts_its_sortie_with_the_bays_shut() {
    let (_, mut sim) = campaign();
    let base = find(&sim, 0x401, Some("Neuburg"));
    // A sortie with stores on pylons: seen as an open bay.
    sim.respawn_pilot(0, base, None, Airframe { external_stores: true, ..Default::default() });
    assert!(sim.bay_doors_open());
    // The next in an F-22A: shut, and staying so.
    sim.respawn_pilot(0, base, None, Airframe { raptor: true, ..Default::default() });
    assert!(!sim.bay_doors_open());
    assert_eq!(sim.bay_door_anim(), 0);
    run(&mut sim, &idle(), 2);
    assert!(!sim.bay_doors_open() && sim.bay_door_anim() == 0);
}

/// A MANPADS team spots a helicopter hugging the ground much closer than one up against the
/// sky: low, 2.4 km off, it is left alone; high, it draws a missile (day or night).
#[test]
fn a_low_helicopter_slips_past_the_manpads() {
    use stealth_sim::aaa::SA14;
    let fired_at = |height: i32| {
        let (_, mut sim) = campaign();
        quiet(&mut sim);
        let from = find(&sim, 0x401, Some("Neuburg"));
        let to = find(&sim, 0x001, Some("Tabor"));
        let t = sim.objects()[to];
        sim.place_defences(t.x, t.y, false, false);
        let team = *sim.units().iter().find(|u| u.kind == GroundKind::Manpads).expect("MANPADS");
        let f = sim.spawn_insertion(from, to, 7, 0);
        run(&mut sim, &idle(), 30);
        let (relief, hills) = (sim.relief(), sim.hills());
        let (x, y) = (team.x + 154, team.y);
        let alt = relief.ground(x, y).max(hills.ground_alt(x, y)) + height;
        let mut seen = Vec::new();
        for _ in 0..90 {
            let u = &mut sim.flights_mut()[f];
            (u.x, u.y, u.alt) = (x, y, alt);
            (u.wx, u.wy) = (x << 5, y << 5);
            run(&mut sim, &idle(), 1);
            seen.extend(sim.ai_missiles().iter().map(|m| m.spec));
        }
        seen.contains(&SA14)
    };
    assert!(!fired_at(40), "a missile at the low helicopter");
    assert!(fired_at(1200), "none at the high one");
}

/// An outnumbered friendly side's places hold more tanks and MANPADS teams; the enemy's do not.
#[test]
fn an_outnumbered_side_garrisons_its_places_stronger() {
    let count = |extra: u8, blue: bool| {
        let (_, mut sim) = campaign();
        quiet(&mut sim);
        sim.set_blue_garrison(extra);
        let to = find(&sim, 0x001, Some("Tabor"));
        let t = sim.objects()[to];
        sim.place_defences(t.x, t.y, false, blue);
        let n = |k: GroundKind| sim.units().iter().filter(|u| u.kind == k && !u.destroyed).count();
        (n(GroundKind::Leopard2) + n(GroundKind::T90), n(GroundKind::Manpads))
    };
    let (tanks, manpads) = count(0, true);
    assert_eq!(count(2, true), (tanks + 2, manpads + 2));
    assert_eq!(count(2, false), count(0, false));
}

/// An enemy raid bombs a friendly facility's building (a unit, not a world object).
#[test]
fn an_enemy_strike_bombs_a_facility() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x001, Some("Tabor"));
    let o = sim.objects()[find(&sim, 0x401, Some("Neuburg"))];
    let k = sim.place_structure(GroundKind::AmmoDepot, o.x + 0x60, o.y, true, 0.0).unwrap();
    assert!(sim.aaa_blue(k));
    // A raid of several (an AI's bomb hits now and then: `BOMB_PK`).
    for tag in 58..64 {
        sim.spawn_unit_strike(from, k, tag, false);
    }
    let mut bombs = false;
    let mut hit = false;
    for _ in 0..60 * 60 {
        // (Spec 30: the AI's iron bombs.)
        bombs |= sim.ai_missiles().iter().any(|m| m.ground == Some(k) && m.spec == 30);
        let ev = run(&mut sim, &idle(), 1);
        if ev.iter().any(|e| matches!(e, SimEvent::AaaDestroyed { unit, .. } if *unit == k)) {
            hit = true;
            break;
        }
    }
    assert!(bombs, "no bombs at the building");
    assert!(hit && sim.units()[k].destroyed, "the building stands");
    sim.set_structure_destroyed(k, false);
    assert!(!sim.units()[k].destroyed);
}

/// A facility's grounds are level on the rolling hills (its building stands on them, what hits
/// it comes down there), and level again where it is moved to; the hills further off are as
/// they were.
#[test]
fn a_facility_stands_on_level_ground() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    sim.set_hills(hills::Hills::from_bytes(vec![255; hills::DIM * hills::DIM]).unwrap());
    let bare = sim.hills();
    let m = stealth_sim::aaa::M_PER_MAP;
    let at = |x: i32, y: i32| (x as f64 * m, (0x8000 - y) as f64 * m);
    let spread = |h: &hills::Hills, (e, n): (f64, f64), r: f64| {
        let pts = (0..16).map(|k| {
            let t = k as f64 * std::f64::consts::TAU / 16.0;
            h.ground_m(e + t.cos() * r, n + t.sin() * r)
        });
        let (lo, hi) = pts.fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
        hi - lo
    };
    // The steepest of a few spots.
    let (x, y) = (0..64)
        .map(|i| (0x2000 + i * 0x97, 0x3000))
        .max_by(|a, b| {
            spread(&bare, at(a.0, a.1), 70.0).total_cmp(&spread(&bare, at(b.0, b.1), 70.0))
        })
        .unwrap();
    assert!(spread(&bare, at(x, y), 70.0) > 3.0, "no slope to stand on");
    let k = sim.place_structure(GroundKind::FuelDepot, x, y, true, 0.0).unwrap();
    let r = GroundKind::FuelDepot.grounds_m().unwrap();
    assert!(spread(&sim.hills(), at(x, y), r) < 0.01, "the depot's grounds slope");
    let far = at(x + 0x400, y + 0x400);
    assert_eq!(sim.hills().height_m(far.0, far.1), bare.height_m(far.0, far.1));
    // Moved: level there, the old grounds as they were.
    let (x2, y2) = (x + 0x200, y);
    sim.move_structure(k, x2, y2);
    assert!(spread(&sim.hills(), at(x2, y2), r) < 0.01, "the new grounds slope");
    let old = at(x, y);
    assert_eq!(sim.hills().height_m(old.0 + 30.0, old.1), bare.height_m(old.0 + 30.0, old.1));
}

/// A Patriot battery without power and fuel is offline: it lets the raider through. With just
/// its power cut it still fights.
#[test]
fn an_offline_battery_holds_its_fire() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let (home, _) = raid(&mut sim);
    let o = sim.objects()[home];
    sim.place_patriot(o.x + 0x100, o.y);
    for k in 0..sim.units().len() {
        sim.set_unit_cut(k, stealth_sim::aaa::CUT_POWER | stealth_sim::aaa::CUT_FUEL);
    }
    let mut seen = Vec::new();
    assert!(!until_down(&mut sim, 8, 20 * 60, &mut seen));
    assert!(seen.is_empty(), "{seen:?}");
    for k in 0..sim.units().len() {
        sim.set_unit_cut(k, stealth_sim::aaa::CUT_POWER);
    }
    assert!(until_down(&mut sim, 8, 40 * 60, &mut seen), "the Patriots never got it");
}

/// An enemy SAM site without power and fuel lets the helicopters by.
#[test]
fn an_offline_sam_site_lets_helicopters_by() {
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let from = find(&sim, 0x401, Some("Neuburg"));
    let to = find(&sim, 0x001, Some("Tabor"));
    let (a, b) = (sim.objects()[from], sim.objects()[to]);
    let site = &mut sim.objects_mut()[3];
    site.unit_type = 7;
    site.x = (a.x + b.x) / 2;
    site.y = (a.y + b.y) / 2;
    site.flags = 0;
    sim.set_site_offline(3, true);
    for n in 0..4 {
        sim.spawn_insertion(from, to, 100 + n, n as usize);
    }
    for _ in 0..20 * 60 {
        for e in run(&mut sim, &idle(), 1) {
            assert!(!matches!(e, SimEvent::CampaignFlightDestroyed { .. }), "{e:?}");
        }
    }
    sim.set_site_offline(3, false);
    assert_eq!(sim.objects()[3].flags & oflags::OFFLINE, 0);
}

/// A player's Sidewinder shoots down a campaign fighter: the report says whose kill it was and
/// with which weapon (for his debrief).
#[test]
fn a_players_kill_names_his_weapon() {
    use stealth_sim::ai_loadout::FighterTask;
    let (_, mut sim) = campaign();
    quiet(&mut sim);
    let base = find(&sim, 0x401, Some("Neuburg"));
    let enemy = find(&sim, 0x001, Some("Tabor"));
    sim.respawn_player(base, None);
    let b = sim.objects()[base];
    let (mx, my) = (b.x, b.y - 0x400);
    let (x, y) = Sim::map_to_world(mx, my);
    let p = PlayerState {
        x,
        y,
        altitude: 5000,
        height: 5000,
        velocity: 300 * 27,
        gear_up: true,
        fuel: 10000,
        hud_visible: true,
        ..Default::default()
    };
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let f = sim.spawn_fighter(enemy, mx, my, 77, false, FighterTask::Patrol);
    // Held 3 km ahead, flying north like the player, too slow to turn on him.
    let hold = |sim: &mut Sim| {
        let u = &mut sim.flights_mut()[f];
        if u.flags & fflags::DESTROYED == 0 {
            (u.x, u.y, u.alt, u.speed, u.heading) = (mx, my - 64 * 3, 5000, 200, 0);
            (u.wx, u.wy) = (u.x << 5, u.y << 5);
            u.flags |= fflags::AIRBORNE;
        }
    };
    let mut p = p;
    p.cmd.toggle_bay = true;
    hold(&mut sim);
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..5 {
        hold(&mut sim);
        sim.step(&p, 15);
    }
    p.cmd.fire = true;
    let mut killed = None;
    for _ in 0..15 * 20 {
        hold(&mut sim);
        for e in sim.step(&p, 15) {
            if let SimEvent::CampaignFlightDestroyed { tag: 77, by, weapon, .. } = e {
                killed = Some((by, weapon));
            }
        }
        p.cmd = Commands::default();
        if killed.is_some() {
            break;
        }
    }
    assert_eq!(killed, Some((Some(0), Some(0))), "his Sidewinder (weapon 0)");
}

/// Missiles at aircraft that fight back: each goes for its target once. None comes round again
/// after it has flown past, and none flies on for long with nothing to steer for.
#[test]
fn missiles_do_not_circle_their_targets() {
    use std::collections::BTreeMap;
    use stealth_sim::ai_missions::TORNADO;
    // Turned in all (rad), the last velocity, the frames since its target was gone.
    let mut shots: BTreeMap<(usize, u32), (f64, [f64; 3], i32)> = BTreeMap::new();
    let len = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
    for (n, at) in [(0x800, 0, -0x4000), (0x500, 0x300, 0x4000), (-0x400, 0x200, 0x4000)]
        .into_iter()
        .enumerate()
    {
        let (mut sim, i, f) = intercept(TORNADO, 12, at);
        for k in 0..15 * 180 {
            // Now and then one more at each of them, from ahead.
            if k % 300 == 0 {
                sim.test_missile_at_flight(i, 9000.0);
                sim.test_missile_at_flight(f, 6000.0);
            }
            sim.step(&idle(), 15);
            for m in sim.ai_missiles().iter().filter(|m| m.ground.is_none()) {
                let s = shots.entry((n, m.id)).or_insert((0.0, m.vel, 0));
                let dot: f64 = (0..3).map(|a| s.1[a] * m.vel[a]).sum();
                s.0 += (dot / len(s.1) / len(m.vel)).clamp(-1.0, 1.0).acos();
                s.1 = m.vel;
                let t = sim.flights()[m.target];
                let gone = t.flags & fflags::DESTROYED != 0 || t.flags & fflags::AIRBORNE == 0;
                s.2 += (gone || m.lost || m.decoyed) as i32;
            }
        }
    }
    assert!(shots.len() > 20, "{} missiles", shots.len());
    for (id, (turned, _, adrift)) in &shots {
        assert!(*turned < 5.0, "missile {id:?} turned {:.0} degrees", turned.to_degrees());
        assert!(*adrift <= 5 * 15, "missile {id:?} flew on {adrift} frames");
    }
}

/// What an object is, not the place it is named after: a SAM site by its system, also once it
/// is destroyed; an airfield by its kind.
#[test]
fn a_destroyed_sam_site_keeps_its_name() {
    let (_, mut sim) = campaign();
    let sam = (3..sim.ground_unit_count())
        .find(|&i| sim.objects()[i].unit_type == 1 && sim.sam_name(i).is_some())
        .expect("an SA-2");
    assert_eq!(sim.sam_name(sam), Some("SA-2"));
    sim.remove_object(sam);
    assert_eq!(sim.sam_name(sam), Some("SA-2"));
    let base = find(&sim, 0x401, Some("Neuburg"));
    assert_eq!((sim.sam_name(base), sim.object_kind_name(base).as_str()), (None, "Airbase"));
    assert_eq!(sim.place_name(base), "Neuburg");
}
