//! Scenario tests on the shipped game data (`assets/sim`, `assets/mission`).

use std::sync::OnceLock;

use stealth_mission::{GameData, Mission, MissionKind, MissionSettings, Seed, Weather};
use stealth_sim::*;

/// A HUD message in English.
fn en(t: &stealth_i18n::Text) -> String {
    t.tr_in(stealth_i18n::Language::En)
}

/// Whether `e` is the HUD message `text` (in English).
fn is_msg(e: &SimEvent, text: &str) -> bool {
    matches!(e, SimEvent::Message(t) if en(t) == text)
}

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

fn mission(d: &Data, theater: usize, seed: u16, opponents: u8) -> Mission {
    let s = MissionSettings {
        theater,
        roe: 2,
        opponents,
        kind: MissionKind::Strike,
        ..Default::default()
    };
    stealth_mission::generate(&d.gdata, &s, Seed::Srand(seed)).unwrap()
}

/// A clean sandbox: no radars, no aircraft, no friendly bases; returns a map cell centre with
/// flat / open terrain.
fn sandbox(sim: &mut Sim, m: &Mission) -> (i32, i32) {
    sim.flatten_hills();
    for o in sim.objects_mut().iter_mut() {
        o.unit_type = 0;
        o.flags &= !0x0501;
        o.alert = 0;
    }
    for u in sim.flights_mut().iter_mut() {
        u.flags = 0;
    }
    let g = &m.world.grid;
    let c = (0..256)
        .find(|&i| g[i] & 0x0C >= 8 && (3..13).contains(&(i % 16)) && (3..13).contains(&(i / 16)))
        .expect("flat cell");
    (((c % 16) as i32) * 2048 + 1024, ((c / 16) as i32) * 2048 + 1024)
}

fn player_at(mx: i32, my: i32, alt: u16, heading: u16, knots: u16) -> PlayerState {
    let (x, y) = Sim::map_to_world(mx, my);
    PlayerState {
        x,
        y,
        altitude: alt,
        height: alt,
        heading,
        velocity: knots * 27,
        gear_up: true,
        fuel: 10000,
        hud_visible: true,
        ..Default::default()
    }
}

fn place_site(sim: &mut Sim, i: usize, ty: i32, x: i32, y: i32) {
    let o = &mut sim.objects_mut()[i];
    o.unit_type = ty;
    o.x = x;
    o.y = y;
    o.flags = 0;
    o.alert = 0;
    o.timer = 0;
}

/// The units file builds the tables the simulation indexes: radars, aircraft, missiles and
/// stores where the theaters and the code expect them, game values from the real figures.
#[test]
fn sim_data_tables() {
    let d = data();
    let s = &d.sim;
    assert_eq!(s.threats[1].name, "SA-2");
    // SA-10: a 300 km search radar of 1978 with Doppler.
    assert_eq!((s.threats[4].lethality, s.threats[4].tier, s.threats[4].flags), (270, 5, 1));
    assert_eq!(s.threats[21].lethality, 500, "OTH radar at the cap");
    assert_eq!(s.aircraft[4].name, "Su-27");
    // MiG-29: Mach 2.25, the N019 radar.
    assert_eq!(
        (s.aircraft[2].max_speed, s.aircraft[2].agility, s.aircraft[2].radar, s.aircraft[2].model),
        (730, 5, 19, 16)
    );
    // SA-2: 45 km, Mach 3.5, 6 g, command guidance.
    assert_eq!(
        (
            s.missiles[1].lock_range,
            s.missiles[1].max_speed,
            s.missiles[1].class,
            s.missiles[1].turn
        ),
        (124, 2000, 1, 3)
    );
    assert_eq!(s.missiles[38].name, "Equipment");
    assert_eq!(s.weapons[6].long_name, "Paveway");
    assert_eq!(s.weapons[16].spec, -1);
    assert_eq!(s.compat[8][1], 8, "Durandal against runways");
    assert!(s.compat[0].iter().all(|&v| v == 0), "Sidewinders against nothing on the ground");
    assert_eq!(s.trig.lut[64], 32767);
    assert_eq!(s.maneuver.len(), 192);
    assert_eq!(s.stores_init, [0, 15, 30, 2]);
    assert_eq!(s.theaters.len(), 9);
}

/// A SAM site fires off one of its launchers (the theater's launcher tile objects round its
/// radar, 420 to 450 m out), not off its radar.
#[test]
fn a_site_launches_from_its_launchers() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let tiles = &d.sim.theaters[3];
    // A Central Europe SA-10 battery's launchers (shape 33) round a world object of the mission.
    let launchers_of = |x: i32, y: i32| -> Vec<(f64, f64)> {
        let (e0, n0) = (x as f64 * 32.0, (0x8000 - y) as f64 * 32.0);
        let (c0, r0) = ((e0 / 4096.0).floor() as i32, (n0 / 4096.0).floor() as i32);
        let mut out = Vec::new();
        for r in r0 - 1..=r0 + 1 {
            for c in c0 - 1..=c0 + 1 {
                for &(ox, oy, sh) in tiles.objects_of(1, tiles.cell(1, c, r)) {
                    let e = c as f64 * 4096.0 + 2048.0 + ox as f64;
                    let n = r as f64 * 4096.0 + 2048.0 + oy as f64;
                    if sh == 33 && (e - e0).hypot(n - n0) < 1200.0 {
                        out.push((e / 32.0, 0x8000 as f64 - n / 32.0));
                    }
                }
            }
        }
        out
    };
    let (sx, sy, launchers) = m
        .world
        .objects
        .iter()
        .map(|o| (o.x, o.y, launchers_of(o.x, o.y)))
        .find(|s| s.2.len() >= 3)
        .expect("a SAM battery with its launchers");
    let mut sim = Sim::new(&d.sim, &m);
    sandbox(&mut sim, &m);
    place_site(&mut sim, 3, 1, sx, sy);
    let mut p = player_at(sx, sy - 640, 6000, 0x4000, 200);
    p.cmd.toggle_bay = true;
    let mut from = None;
    for _ in 0..15 * 120 {
        let ev = sim.step(&p, 15);
        p.cmd = Commands::default();
        for e in &ev {
            if let SimEvent::MissileLaunched { slot, launcher: Launcher::Site(3), .. } = e {
                let m = sim.projectiles()[*slot];
                from = Some((m.x as f64, m.y as f64));
            }
        }
        if from.is_some() {
            break;
        }
    }
    let (x, y) = from.expect("a launch");
    let off_radar = (x - sx as f64).hypot(y - sy as f64) * 32.0 * 0.488;
    assert!(off_radar > 300.0, "{off_radar:.0} m from the radar");
    let near = launchers.iter().map(|&(lx, ly)| (lx - x).hypot(ly - y)).fold(f64::MAX, f64::min);
    assert!(near < 2.0, "{near} map units from the nearest launcher");
}

#[test]
fn site_detects_and_launches() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    // SA-2 site 10 km north of the player; slow, high, bays open: high EMV.
    place_site(&mut sim, 3, 1, mx, my - 640);
    let mut p = player_at(mx, my, 6000, 0x4000, 200);
    p.cmd.toggle_bay = true;
    let mut launched = None;
    let mut detected_msg = false;
    for f in 0..15 * 120 {
        let ev = sim.step(&p, 15);
        p.cmd = Commands::default();
        for e in &ev {
            match e {
                SimEvent::MissileLaunched { slot, spec, launcher: Launcher::Site(3) } => {
                    launched = Some((f, *slot, *spec))
                }
                SimEvent::Message(s) if en(s).ends_with(" detected") => detected_msg = true,
                _ => {}
            }
        }
        if launched.is_some() {
            break;
        }
    }
    assert!(sim.emv() > 40, "emv {}", sim.emv());
    assert!(detected_msg);
    let (_, slot, spec) = launched.expect("SA-2 launch");
    assert_eq!(spec, 1);
    assert_eq!(slot, 3);
    assert!(sim.site_alert(3) > 0xC0);
    assert!(sim.objects()[3].flags & 0x1000 != 0, "Radar ID before the launch");
    // The missile flies and eventually hits the (stationary) player.
    let mut hit = false;
    for _ in 0..15 * 120 {
        for e in sim.step(&p, 15) {
            if matches!(e, SimEvent::PlayerHit { .. }) {
                hit = true;
            }
        }
        if hit {
            break;
        }
    }
    assert!(hit, "missile {:?}", sim.projectiles()[3]);
    assert!(sim.damage_effects().hits > 2);
}

/// The radar warning receiver's list: sites in their detection range, hostile and alive,
/// ranked with a launching site first.
#[test]
fn emitters_ranked() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    // SA-2 10 km north, SA-6 20 km east, a destroyed and a friendly one near, one out of range.
    place_site(&mut sim, 3, 1, mx, my - 640);
    place_site(&mut sim, 4, 6, mx + 1280, my);
    place_site(&mut sim, 5, 1, mx - 640, my);
    sim.objects_mut()[5].flags |= 0x0080;
    place_site(&mut sim, 6, 1, mx, my + 640);
    sim.objects_mut()[6].flags |= 0x0400;
    place_site(&mut sim, 7, 1, mx, my + 64 * 250);
    let mut p = player_at(mx, my, 6000, 0x4000, 200);
    sim.step(&p, 15);
    let e = sim.emitters();
    let sites: Vec<EmitterSource> = e.iter().map(|e| e.source).collect();
    assert_eq!(sites.len(), 2, "{e:?}");
    assert!(sites.contains(&EmitterSource::Site(3)) && sites.contains(&EmitterSource::Site(4)));
    let sa2 = e.iter().find(|e| e.source == EmitterSource::Site(3)).unwrap();
    assert_eq!((sa2.range, sa2.radar_type), (10, 1));
    assert!(sa2.bearing < 0x100 || sa2.bearing > 0xFF00, "north: {:#x}", sa2.bearing);
    assert_eq!(sim.threat_name(1), "SA-2");
    // Detected, tracked and fired at: the SA-2 comes first.
    p.cmd.toggle_bay = true;
    for _ in 0..15 * 120 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
        if sim.projectiles()[3].ttl > 0 {
            break;
        }
    }
    let e = sim.emitters();
    assert_eq!(e[0].source, EmitterSource::Site(3));
    assert!(e[0].launch && e[0].tracking, "{:?}", e[0]);
}

/// A display's cursor lock (HSD, HARM) holds without the camera page, and survives the HUD
/// mode change that comes with it.
#[test]
fn display_lock_holds() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    place_site(&mut sim, 3, 1, mx, my - 640);
    let mut p = player_at(mx, my, 6000, 0, 300);
    p.camera_mfd = false;
    p.hud_mode = HudMode::Gnd;
    p.cmd.lock_object = Some(3);
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..60 {
        sim.step(&p, 15);
    }
    assert_eq!(sim.targeting().ground, Some(3));
    // A target key releases it to the normal cycling.
    p.cmd.clear_target = true;
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, None);
}

/// External stores (F-16): the bay is open from the start and stays open, which the EMV shows.
#[test]
fn external_stores_always_open() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { external_stores: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    let mut p = player_at(mx, my, 3000, 0, 300);
    sim.step(&p, 15);
    assert!(sim.bay_doors_open());
    let open_emv = sim.emv();
    p.cmd.toggle_bay = true;
    for _ in 0..30 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert!(sim.bay_doors_open());
    let mut closed = Sim::new(&d.sim, &m);
    sandbox(&mut closed, &m);
    closed.step(&player_at(mx, my, 3000, 0, 300), 15);
    assert!(!closed.bay_doors_open());
    assert_eq!(open_emv, closed.emv() + 24);
}

/// The F-35C with its wing pylons loaded (`external_stores`) still works its bay doors: shut at
/// the start, opened and shut by the key; a pylon's store goes with them shut, a bay's only
/// with them open.
#[test]
fn f35_bay_doors_work_with_its_pylons_loaded() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { external_stores: true, lightning: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    // A store on the left wing pylon (station 3) and one in the left outer bay (station 4).
    let mut stations = vec![(-1, 0); 8];
    (stations[1], stations[2]) = ((9, 1), (9, 1));
    sim.set_loadout(&stations);
    let idle = player_at(0x4000, 0x4000, 3000, 0, 300);
    let press = |sim: &mut Sim, cmd: Commands| {
        let ev = sim.step(&PlayerState { cmd, ..idle.clone() }, 15);
        for _ in 0..30 {
            sim.step(&idle, 15);
        }
        ev
    };
    sim.step(&idle, 15);
    assert!(!sim.bay_doors_open(), "shut at the start");
    sim.select_bay(2);
    let ev = press(&mut sim, Commands { fire: true, ..Default::default() });
    assert!(ev.iter().any(|e| is_msg(e, "Bay closed")));
    assert_eq!(sim.bays().0[2].1, 1, "the bay's store stays with the doors shut");
    sim.select_bay(1);
    press(&mut sim, Commands { fire: true, ..Default::default() });
    assert_eq!(sim.bays().0[1].1, 0, "the pylon's store goes with the doors shut");
    press(&mut sim, Commands { toggle_bay: true, ..Default::default() });
    assert!(sim.bay_doors_open());
    sim.select_bay(2);
    press(&mut sim, Commands { fire: true, ..Default::default() });
    assert_eq!(sim.bays().0[2].1, 0, "the bay's store goes with the doors open");
    press(&mut sim, Commands { toggle_bay: true, ..Default::default() });
    assert!(!sim.bay_doors_open() && sim.bay_door_anim() == 0, "shut again");
}

/// A classic AI aircraft pitched up steeply (out of a climb over the mountains) and sent down
/// comes down. The classic clamp of its pitch change took it over the vertical, where it stayed
/// and climbed for ever (`fix_classic_bugs` off keeps that).
#[test]
fn a_steep_climb_sent_down_comes_down() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let highest = |fix: bool| {
        let mut sim = Sim::with_options(
            &d.sim,
            &m,
            SimOptions { fix_classic_bugs: fix, ..Default::default() },
        );
        let (mx, my) = sandbox(&mut sim, &m);
        // On its way home from 20,000 high, a few km out.
        let base = m.takeoff.object_index as usize;
        let b = sim.objects()[base];
        let u = &mut sim.flights_mut()[2];
        u.flags = fflags::EXISTS | fflags::AIRBORNE | fflags::RTB;
        u.wp = base as i32;
        (u.x, u.y) = (b.x + 0x400, b.y);
        (u.wx, u.wy) = (u.x << 5, u.y << 5);
        (u.alt, u.pitch, u.bank, u.heading, u.speed, u.timer) = (20000, 0x3800, 0, 0, 300, 0x7FFF);
        let p = player_at(mx, my, 3000, 0, 300);
        let mut highest = 0;
        for _ in 0..60 * 15 {
            sim.step(&p, 15);
            highest = highest.max(sim.flights()[2].alt);
        }
        (highest, sim.flights()[2].alt)
    };
    let (top, end) = highest(true);
    assert!(top < 22000 && end < 15000, "down from 20,000: up to {top}, then {end}");
    let (classic, _) = highest(false);
    assert!(classic > 24000, "the classic quirk climbs on: {classic}");
}

/// A transmitting air-to-ground radar shows in the EMV while airborne, and stops with it.
#[test]
fn radar_raises_the_emv() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    let mut p = player_at(mx, my, 3000, 0, 300);
    sim.step(&p, 15);
    let quiet = sim.emv();
    p.radar = true;
    sim.step(&p, 15);
    assert_eq!(sim.emv(), quiet + stealth_sim::RADAR_EMV);
    p.radar = false;
    sim.step(&p, 15);
    assert_eq!(sim.emv(), quiet);
}

/// The EMV's altitude term counts the height above the ground: 500 ft over 2500 ft hills
/// shows as much as 500 ft over the plain.
#[test]
fn emv_counts_height_above_ground() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let emv = |alt: u16, height: u16| {
        let mut sim = Sim::new(&d.sim, &m);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.step(&PlayerState { height, ..player_at(mx, my, alt, 0, 300) }, 15);
        sim.emv()
    };
    assert_eq!(emv(3000, 500), emv(500, 500));
    assert!(emv(3000, 3000) > emv(3000, 500));
}

/// Low, fast-ish, bays closed over flat ground: the same SA-2 never detects.
#[test]
fn stealthy_player_not_detected() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    place_site(&mut sim, 3, 1, mx, my - 64 * 60);
    let p = player_at(mx, my, 200, 0, 300);
    for _ in 0..15 * 60 {
        for e in sim.step(&p, 15) {
            assert!(!matches!(e, SimEvent::MissileLaunched { .. }));
        }
    }
    assert_eq!(sim.site_alert(3), 0);
}

/// Whether a site of type `ty` `km` north of a pilot crossing in front of it at `alt` ft and
/// `knots` (its doors opened or not) raises its alert within 20 s.
fn site_sees(opts: &SimOptions, ty: i32, km: f32, alt: u16, knots: u16, doors: bool) -> bool {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::with_options(&d.sim, &m, opts.clone());
    let (mx, my) = sandbox(&mut sim, &m);
    place_site(&mut sim, 3, ty, mx, my - (64.0 * km) as i32);
    let mut p = player_at(mx, my, alt, 0x4000, knots);
    p.cmd.toggle_bay = doors;
    for _ in 0..15 * 20 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    sim.site_alert(3) > 0
}

/// The RAH-66 is all but invisible to radars slow or hovering, and seen about as an F-117A is
/// near its top speed: an SA-2 sees neither hovering at 6000 ft 12 km away, both at 180 kt;
/// with the doors open an SA-13 sees the F-117A low down at any speed, the RAH-66 only fast.
#[test]
fn comanche_hides_when_slow() {
    let comanche =
        SimOptions { helicopter: true, gunship: true, comanche: true, ..Default::default() };
    let f117 = SimOptions::default();
    assert!(site_sees(&f117, 1, 12.0, 6000, 0, false));
    assert!(!site_sees(&comanche, 1, 12.0, 6000, 0, false));
    assert!(!site_sees(&comanche, 1, 12.0, 6000, 100, false));
    assert!(site_sees(&comanche, 1, 12.0, 6000, 180, false));
    for knots in [0, 60] {
        assert!(site_sees(&f117, 7, 5.0, 300, knots, true));
        assert!(!site_sees(&comanche, 7, 5.0, 300, knots, true), "{knots} kt");
        assert!(!site_sees(&comanche, 7, 1.0, 300, knots, true), "{knots} kt, 1 km");
    }
    assert!(site_sees(&comanche, 7, 5.0, 300, 180, true));
}

/// Run until a site missile is in the air and locked.
fn engaged(d: &Data, ty: i32) -> (Sim, PlayerState) {
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    // Within the site missile's reach (12 km, nearer for the short-range ones).
    let km = (d.sim.missiles[ty as usize].lock_range as i32 * 2 / 3).clamp(3, 12);
    place_site(&mut sim, 3, ty, mx, my - 64 * km);
    let mut p = player_at(mx, my, 6000, 0x4000, 200);
    p.cmd.toggle_bay = true;
    for _ in 0..15 * 300 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let m = sim.projectiles()[3];
        if m.ttl > 0 && m.locked {
            return (sim, p);
        }
    }
    panic!("no locked missile of type {ty}");
}

#[test]
fn decoy_soaks_the_missile() {
    let d = data();
    let (mut sim, mut p) = engaged(d, 1);
    sim.set_training(false);
    p.cmd.decoy = true;
    let mut hit_msg = false;
    for _ in 0..15 * 50 {
        for e in sim.step(&p, 15) {
            assert!(!matches!(e, SimEvent::PlayerHit { .. }), "decoy must soak the hit");
            if matches!(&e, SimEvent::Message(s) if en(s).starts_with("Hit by")) {
                hit_msg = true;
            }
        }
        p.cmd = Commands::default();
        assert!(!sim.lights().rad, "RAD light stays dark while the decoy runs");
    }
    assert!(!hit_msg);
    assert_eq!(sim.stores().2, d.sim.stores_init[3] as i32 - 1, "one decoy used");
}

#[test]
fn ecm_jams_beam_rider() {
    let d = data();
    // SA-2 is class 1 (beam rider): ECM jams it at any range.
    let (mut sim, mut p) = engaged(d, 1);
    p.cmd.toggle_ecm = true;
    sim.step(&p, 15);
    assert!(sim.ecm());
    assert!(!sim.projectiles()[3].locked || sim.projectiles()[3].ttl == 0);
}

#[test]
fn chaff_breaks_semi_active_lock() {
    let d = data();
    // SA-8B: class 2 semi-active, fooled by chaff in its seeker cone.
    let (mut sim, mut p) = engaged(d, 3);
    p.cmd.chaff = true;
    let ev = sim.step(&p, 15);
    assert!(ev.iter().any(|e| is_msg(e, "Chaff released")));
    assert!(!sim.projectiles()[3].locked);
    assert!(sim.lights().chaff);
}

#[test]
fn ir_jammer_vs_first_generation_ir() {
    let d = data();
    // SA-N-5 is class -1 (IR 1st generation): the IR jammer defeats it at any range.
    let (mut sim, mut p) = engaged(d, 9);
    p.cmd.toggle_irj = true;
    sim.step(&p, 15);
    assert!(sim.ir_jammer());
    assert!(!sim.projectiles()[3].locked || sim.projectiles()[3].ttl == 0);
    // Auto-off after 20 s.
    p.cmd = Commands::default();
    for _ in 0..15 * 21 {
        sim.step(&p, 15);
    }
    assert!(!sim.ir_jammer());
}

#[test]
fn aim9_kills_fighter() {
    let d = data();
    assert!(aim9_shot(d, Weather::default()));
}

/// An overcast deck.
fn deck(base_ft: i32, top_ft: i32) -> Weather {
    Weather::stratus_layer(base_ft, top_ft, 100, 1)
}

#[test]
fn clouds_blind_the_sidewinder() {
    let d = data();
    // Shooter and target inside the deck: no IR lock. A deck below both does not matter.
    assert!(!aim9_shot(d, deck(4000, 6000)));
    assert!(aim9_shot(d, deck(1000, 3000)));
}

/// Whether a radar site's missile locks on the player (6000 ft) within five minutes.
fn site_missile_locks(d: &Data, ty: i32, weather: Weather) -> bool {
    let mut m = mission(d, 3, 0x1234, 1);
    m.weather = weather;
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    // Within the site missile's reach (12 km, nearer for the short-range ones).
    let km = (d.sim.missiles[ty as usize].lock_range as i32 * 2 / 3).clamp(3, 12);
    place_site(&mut sim, 3, ty, mx, my - 64 * km);
    let mut p = player_at(mx, my, 6000, 0x4000, 200);
    p.cmd.toggle_bay = true;
    for _ in 0..15 * 300 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
        if sim.projectiles().iter().any(|m| m.ttl > 0 && m.locked) {
            return true;
        }
    }
    false
}

#[test]
fn clouds_block_ir_but_not_radar_seekers() {
    let d = data();
    // SA-N-5 (IR) from the ground at a player above a 2000-4000 ft deck; SA-8B (radar) does lock.
    assert!(site_missile_locks(d, 9, Weather::default()));
    assert!(!site_missile_locks(d, 9, deck(2000, 4000)));
    assert!(site_missile_locks(d, 3, deck(2000, 4000)));
}

/// Fires an AIM-9 at a slow transport 3 km ahead (both at 5000 ft); true if it is shot down.
fn aim9_shot(d: &Data, weather: Weather) -> bool {
    let mut m = mission(d, 3, 0x1234, 1);
    m.weather = weather;
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    // A slow An-72 (no radar) 3 km ahead, flying north like the player.
    {
        let u = &mut sim.flights_mut()[1];
        *u = FlightUnit {
            x: mx,
            y: my - 64 * 3,
            alt: 5000,
            spec: 9,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: 3,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(mx, my, 5000, 0, 300);
    p.cmd.toggle_bay = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..5 {
        sim.step(&p, 15);
    }
    assert!(sim.bay_doors_open());
    p.cmd.fire = true;
    let ev = sim.step(&p, 15);
    assert!(ev.iter().any(|e| is_msg(e, "Sidewinder fired")), "{ev:?}");
    p.cmd = Commands::default();
    let mut killed = false;
    for _ in 0..15 * 20 {
        for e in sim.step(&p, 15) {
            if matches!(e, SimEvent::AircraftDestroyed { unit: 1, .. }) {
                killed = true;
            }
        }
    }
    if killed {
        assert!(sim.flights()[1].flags & 0x20 != 0);
        assert!(sim.event_log().iter().any(|e| e.kind == 3 && e.arg == 9));
        // The An-72 has no radar and never saw the player.
        let r = sim.mission_report();
        assert_eq!((r.air_kills, r.unseen_kills, r.weapons_fired), (1, 1, 1));
        assert!(
            r.timeline
                .iter()
                .any(|t| t.text.tr_in(stealth_i18n::Language::En) == "Shot down An-72"),
            "{:?}",
            r.timeline
        );
    }
    killed
}

/// The Crimean bridge's arches (Ukraine models 114 road, 115 rail) are strike targets: the
/// generator picks them as bridges, and a bomb on one wrecks that arch alone, drawn in its own
/// wrecked state.
#[test]
fn kerch_bridge_arches_are_strike_targets() {
    let d = data();
    let arches = [114usize, 115];
    let mut found = Vec::new();
    for s in 1..3000u16 {
        let m = mission(d, 9, s, 0);
        let t = m.primary.object_index as usize;
        let shape = m.world.objects[t].shape();
        if m.primary.mission_type == 2
            && arches.contains(&shape)
            && !found.iter().any(|(f, _): &(Mission, u16)| {
                f.world.objects[f.primary.object_index as usize].shape() == shape
            })
        {
            found.push((m, s));
            if found.len() == arches.len() {
                break;
            }
        }
    }
    assert_eq!(found.len(), arches.len(), "no strikes on both of the Kerch bridge's arches");
    // The remake theaters' tiles are not in the sim tables (the host adds them).
    let ron = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/theaters/ukraine.ron"),
    );
    let tiles = TheaterTiles::read_ron(&ron.expect("ukraine.ron")).expect("ukraine tiles");
    let sd = d.sim.with_theater(9, || tiles);
    for (m, seed) in found {
        let t = m.primary.object_index as usize;
        let shape = m.world.objects[t].shape() as i32;
        let cat = (m.world.shape_class[shape as usize] & 0xF) as i32;
        let w = [7, 8, 10, 14, 15]
            .into_iter()
            .find(|&w| d.sim.compat_cat(w, cat) > 0)
            .expect("a weapon for bridges");
        let mut sim = Sim::new(&sd, &m);
        sim.set_training(true);
        let o = sim.objects()[t];
        sim.set_bay(0, w, 2);
        sim.select_bay(0);
        let mut p = player_at(o.x, o.y, 500, 0, 0);
        p.cmd.toggle_bay = true;
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        p.cmd.fire = true;
        let mut killed = false;
        let mut wrecks = Vec::new();
        for _ in 0..15 * 10 {
            for e in sim.step(&p, 15) {
                match e {
                    SimEvent::GroundDestroyed { object, .. } if object == t => killed = true,
                    SimEvent::TileDestroyed(rec) => wrecks.push(rec.shape),
                    _ => {}
                }
            }
            p.cmd = Commands::default();
        }
        assert!(killed && sim.objectives().primary_done, "seed {seed}: arch {shape} not destroyed");
        assert_eq!(wrecks, [shape | 0x100], "seed {seed}: only the arch, in its own wreck state");
    }
}

/// Retarded bomb dropped straight onto the primary: kill iff compat << 6 / (diff + 2) > distance.
#[test]
fn bomb_vs_target_uses_effectiveness_table() {
    let d = data();
    let (m, seed) = (1..400u16)
        .map(|s| (mission(d, 3, s, 0), s))
        .find(|(m, _)| m.primary.mission_type == 2)
        .unwrap();
    let t = m.primary.object_index as usize;
    let cat = (m.world.shape_class[m.world.objects[t].shape()] & 0xF) as i32;
    // Retarded weapons (spec 29): Rockeye 7, Durandal 8, Snakeye 10, Mk 35 incendiary 14, mines 15.
    let good = [7, 8, 10, 14, 15].into_iter().find(|&w| d.sim.compat_cat(w, cat) > 0);
    let bad = [7, 8, 10, 14, 15].into_iter().find(|&w| d.sim.compat_cat(w, cat) == 0);
    for (w, expect_kill) in [(good, true), (bad, false)] {
        let Some(w) = w else { continue };
        let mut sim = Sim::new(&d.sim, &m);
        sim.set_training(true);
        let o = sim.objects()[t];
        sim.set_bay(0, w, 2);
        sim.select_bay(0);
        let mut p = player_at(o.x, o.y, 500, 0, 0);
        p.cmd.toggle_bay = true;
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        p.cmd.fire = true;
        let mut killed = false;
        let mut msgs = Vec::new();
        for _ in 0..15 * 10 {
            for e in sim.step(&p, 15) {
                match e {
                    SimEvent::GroundDestroyed { object, .. } if object == t => killed = true,
                    SimEvent::Message(s) => msgs.push(en(&s)),
                    _ => {}
                }
            }
            p.cmd = Commands::default();
        }
        assert_eq!(killed, expect_kill, "seed {seed} weapon {w} cat {cat}: {msgs:?}");
        if expect_kill {
            assert!(sim.objectives().primary_done);
            assert_eq!(sim.objectives().waypoint, 2);
            assert!(
                sim.event_log()
                    .iter()
                    .any(|e| e.kind & 0x80 != 0 && matches!(e.kind & 0x3F, 1 | 12))
            );
            let r = sim.mission_report();
            assert!(r.primary_done && r.training && r.ground_kills >= 1);
            assert!(
                r.timeline
                    .iter()
                    .any(|t| t.text.tr_in(stealth_i18n::Language::En).ends_with("(primary)")),
                "{:?}",
                r.timeline
            );
            // Campaign damage: the next mission starts with the target destroyed.
            let damage = sim.world_damage();
            assert!(damage.objects.contains(&(t as u16)) || t < 3);
            assert!(damage.near(o.x, o.y, 0x10) && !damage.tiles.is_empty());
            let json = serde_json::to_string(&damage).unwrap();
            let back: WorldDamage = serde_json::from_str(&json).unwrap();
            assert_eq!(back, damage);
            let next = Sim::with_options(
                &d.sim,
                &m,
                SimOptions { prior_damage: Some(back), ..Default::default() },
            );
            if t >= 3 {
                assert!(next.objects()[t].flags & oflags::DESTROYED != 0);
            }
            assert_eq!(next.world_damage(), damage);
        } else {
            assert!(msgs.iter().any(|s| s.ends_with(" misses ")), "{msgs:?}");
        }
    }
}

#[test]
fn bay_closed_and_altitude_gates() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_bay(0, 9, 3);
    sim.select_bay(0);
    let mut p = player_at(0x4000, 0x4000, 3000, 0, 300);
    p.cmd.fire = true;
    let ev = sim.step(&p, 15);
    assert!(ev.iter().any(|e| is_msg(e, "Bay closed")));
    assert_eq!(sim.bays().0[0].1, 3);
}

#[test]
fn countermeasure_stores_run_out() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let mut p = player_at(0x4000, 0x4000, 3000, 0, 300);
    let mut exhausted = false;
    for _ in 0..20 {
        p.cmd.flare = true;
        for e in sim.step(&p, 15) {
            if is_msg(&e, "Stores exhausted") {
                exhausted = true;
            }
        }
    }
    assert!(exhausted);
    assert_eq!(sim.stores().0, 0);
}

/// Ten simulated minutes of one theater with a scripted flight and random commands.
fn ten_minute_mission(d: &Data, th: usize, k: u16, opp: u8, opts: SimOptions) -> Sim {
    ten_minute_mission_seen(d, th, k, opp, opts, &mut |_| {})
}

/// [`ten_minute_mission`], showing `seen` the events.
fn ten_minute_mission_seen(
    d: &Data,
    th: usize,
    k: u16,
    opp: u8,
    opts: SimOptions,
    seen: &mut dyn FnMut(&SimEvent),
) -> Sim {
    let trig = &d.sim.trig;
    let m = mission(d, th, 0x100 + th as u16 * 7 + k, opp);
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let mut p = sim.start_state();
    let mut rng = Rng::new(th as u32 * 77 + k as u32);
    let (mut wx, mut wy) = (p.x as i64, p.y as i64);
    let mut alt = 0i32;
    let mut ended = false;
    for f in 0..15 * 600 {
        // Climb out and fly towards the primary, then the secondary.
        let wp = m.waypoints[if f < 15 * 300 { 1 } else { 2 }];
        let (tx, ty) = Sim::map_to_world(wp.x, wp.y);
        let h = stealth_sim::math::bearing(
            ((tx as i64 - wx) >> 6) as i32,
            ((ty as i64 - wy) >> 6) as i32,
        );
        p.heading = h as u16;
        alt = (alt + 20).min(if f < 15 * 400 { 3000 } else { 300 });
        p.altitude = alt as u16;
        p.height = p.altitude;
        p.velocity = 450 * 27;
        p.on_ground = false;
        p.gear_up = true;
        p.roll = ((f % 300) as i16 - 150) * 40;
        let v = (p.velocity as i32 * 4) / 15 / 64;
        wx += trig.sin_mul(h as i32, v) as i64 * 4;
        wy += trig.cos_mul(h as i32, v) as i64 * 4;
        p.x = wx as i32;
        p.y = wy as i32;
        p.hud_mode = [HudMode::Nav, HudMode::Air, HudMode::Gnd][(f / 900) % 3];
        p.camera_mfd = f % 1000 < 600;
        let r = rng.random(1000);
        p.cmd = Commands {
            fire: r < 20,
            gun: r % 7 == 0,
            flare: r == 100,
            chaff: r == 101,
            decoy: r == 102,
            toggle_ecm: r == 103,
            toggle_irj: r == 104,
            toggle_bay: r == 105,
            next_bay: r == 106,
            designate: r == 107,
            next_target: r == 108,
            camera_dir: (r == 109).then_some(0x4000),
            nearest_target: r == 110,
            ..Default::default()
        };
        for e in sim.step(&p, 15) {
            seen(&e);
            if matches!(e, SimEvent::MissionEnd(_)) {
                ended = true;
            }
        }
        let _ = sim.targeting();
        let _ = sim.active_aircraft();
        if ended {
            break;
        }
    }
    sim
}

/// Ten simulated minutes of every theater with a scripted flight and random commands.
#[test]
fn ten_minute_missions_all_theaters() {
    let d = data();
    for th in 0..9 {
        for (k, opp) in [(0u16, 0u8), (1, 3)] {
            let sim = ten_minute_mission(d, th, k, opp, SimOptions::default());
            eprintln!(
                "theater {th}: {} s, end {:?}, launches {}, log {}",
                sim.mission_tick(),
                sim.mission_end(),
                sim.launches(),
                sim.event_log().len()
            );
            assert!(sim.mission_tick() > 0);
        }
    }
}

/// FNV-1a over the serialized state.
fn state_hash(sim: &Sim) -> u64 {
    serde_json::to_vec(sim)
        .unwrap()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// Classic behaviour is pinned: the end state of the ten-minute missions with default options
/// must not change when optional features are added.
#[test]
fn classic_state_golden() {
    const GOLDEN: &[u64] = &[
        0x31c309928d082cbc,
        0x51f8d862231c1297,
        0xd3e80306d8bc5793,
        0x20b72d4faeb97acd,
        0x4dd33bd37f2a5d6d,
        0x17cf275f00e99d59,
        0x98828af6994b9b25,
        0xc7295c1239db2076,
        0x8cf01494cb5d2cc2,
        0x12ed9f36ce25361b,
        0x33f4aa66e79d12d9,
        0x2dec0122e5c418ae,
        0x14531de04458f9d2,
        0x87e1819cb5907db2,
        0xbf3778bd1bfa6168,
        0x4a9cb8559b5a47c8,
        0x004d26a26a3b015f,
        0xc6cbf23879764204,
    ];
    let d = data();
    let mut got = Vec::new();
    for th in 0..9 {
        for (k, opp) in [(0u16, 0u8), (1, 3)] {
            got.push(state_hash(&ten_minute_mission(d, th, k, opp, SimOptions::default())));
        }
    }
    let hex: Vec<String> = got.iter().map(|h| format!("0x{h:016x}")).collect();
    assert_eq!(got, GOLDEN, "new hashes: [{}]", hex.join(", "));
}

/// A saved game (the game's single mission saves): the simulation read back from its JSON goes
/// on exactly as the one that was saved, with the realistic options on.
#[test]
fn saved_state_goes_on_the_same() {
    let d = data();
    let opts = SimOptions {
        realistic_damage: true,
        realistic_guidance: true,
        air_defence: true,
        ..Default::default()
    };
    let ai_flight = SimOptions { realistic_ai_flight: true, ..opts.clone() };
    for (th, opts) in [(3, &opts), (8, &opts), (3, &ai_flight), (8, &ai_flight)] {
        let m = mission(d, th, 0x2345 + th as u16, 3);
        let mut sim = Sim::with_options(&d.sim, &m, opts.clone());
        let mut p = sim.start_state();
        let (tx, ty) = Sim::map_to_world(m.waypoints[1].x, m.waypoints[1].y);
        let input = |f: i32, p: &mut PlayerState| {
            let h = stealth_sim::math::bearing((tx - p.x) >> 6, (ty - p.y) >> 6);
            p.heading = h as u16;
            p.altitude = (f * 20).min(2000) as u16;
            p.height = p.altitude;
            p.velocity = 450 * 27;
            p.on_ground = false;
            p.gear_up = true;
            let v = (p.velocity as i32 * 4) / 15 / 64;
            p.x += d.sim.trig.sin_mul(h as i32, v) * 4;
            p.y += d.sim.trig.cos_mul(h as i32, v) * 4;
            p.cmd = Commands { fire: f % 200 == 0, flare: f % 333 == 0, ..Default::default() };
        };
        for f in 0..15 * 240 {
            input(f, &mut p);
            sim.step(&p, 15);
        }
        let json = serde_json::to_string(&sim).unwrap();
        eprintln!("theater {th}: saved state {} kB", json.len() / 1024);
        let mut loaded: Sim = serde_json::from_str(&json).unwrap();
        loaded.keep_relief_of(&sim);
        assert_eq!(state_hash(&loaded), state_hash(&sim));
        for f in 15 * 240..15 * 360 {
            input(f, &mut p);
            sim.step(&p, 15);
            loaded.step(&p, 15);
        }
        assert_eq!(state_hash(&loaded), state_hash(&sim), "theater {th}");
    }
}

/// Supply drop: unreachable in classic mode (spec vs class test), fixed behind `fix_classic_bugs`.
#[test]
fn supply_drop_fixed_and_classic() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    for fix in [true, false] {
        let mut sim = Sim::with_options(
            &d.sim,
            &m,
            SimOptions { fix_classic_bugs: fix, ..Default::default() },
        );
        sim.set_training(true);
        let o = sim.objects()[5];
        sim.set_deadline(1000);
        sim.target_slots_mut()[1] = TargetSlot { mission_type: 3, object: 5, base: 0, code: 0x12 };
        sim.set_bay(0, 18, 1);
        sim.select_bay(0);
        let mut p = player_at(o.x, o.y + 10, 1000, 0, 150);
        p.cmd.toggle_bay = true;
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        p.cmd.fire = true;
        let mut delivered = false;
        for _ in 0..15 * 30 {
            for e in sim.step(&p, 15) {
                if is_msg(&e, "Equipment Delivered") {
                    delivered = true;
                }
            }
            p.cmd = Commands::default();
        }
        assert_eq!(delivered, fix, "fix {fix}");
        assert_eq!(sim.objectives().secondary_done, delivered);
    }
}

#[test]
fn nearest_target_skips_friendlies() {
    let d = data();
    let m = mission(d, 3, 0x1234, 0);
    let mut sim = Sim::new(&d.sim, &m);
    let (cx, cy) = sandbox(&mut sim, &m);
    for o in sim.objects_mut().iter_mut() {
        o.flags |= 0x80;
    }
    // Ahead (north): a friendly object at 300, a hostile one at 600 map units.
    place_site(&mut sim, 1, 0, cx, cy - 300);
    sim.objects_mut()[1].flags = 0x0400;
    place_site(&mut sim, 2, 0, cx, cy - 600);
    sim.set_bay(0, 9, 2);
    sim.select_bay(0);
    let mut p = player_at(cx, cy, 2000, 0, 300);
    p.camera_mfd = true;
    p.hud_mode = HudMode::Gnd;
    p.cmd.nearest_target = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(2));
}

#[test]
fn nearest_target_skips_friendlies_and_waits_for_hud_mode() {
    let d = data();
    let m = mission(d, 3, 0x1234, 0);
    let mut sim = Sim::new(&d.sim, &m);
    let (cx, cy) = sandbox(&mut sim, &m);
    for o in sim.objects_mut().iter_mut() {
        o.flags |= 0x80;
    }
    // Ahead (north): a friendly object at 300, a hostile one at 600 map units.
    place_site(&mut sim, 1, 0, cx, cy - 300);
    sim.objects_mut()[1].flags = 0x0400;
    place_site(&mut sim, 2, 0, cx, cy - 600);
    sim.set_bay(0, 9, 2);
    sim.select_bay(0);
    let mut p = player_at(cx, cy, 2000, 0, 300);
    p.camera_mfd = true;
    // The modern avionics: the key waits for the HUD to switch to the weapon's mode.
    p.mode_weapons = true;
    p.cmd.nearest_target = true;
    // Still in NAV: the request waits for the HUD to switch.
    sim.step(&p, 15);
    p.cmd = Commands::default();
    sim.step(&p, 15);
    p.hud_mode = HudMode::Gnd;
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(2));
}

/// A sim with an enemy aircraft and a ground site ahead at the given distances (map units), no
/// mission objective among them, and the player in the given HUD mode with a missile selected.
fn air_and_ground(mode: HudMode, air_at: i32, ground_at: i32) -> (Sim, PlayerState) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (cx, cy) = sandbox(&mut sim, &m);
    for o in sim.objects_mut().iter_mut() {
        o.flags |= 0x80;
    }
    place_site(&mut sim, 2, 0, cx, cy - ground_at);
    for slot in sim.target_slots_mut() {
        slot.object = -1;
    }
    {
        let u = &mut sim.flights_mut()[1];
        *u = FlightUnit {
            x: cx,
            y: cy - air_at,
            alt: 2000,
            spec: 9,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: 3,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    sim.set_bay(0, 9, 2);
    sim.select_bay(0);
    let mut p = player_at(cx, cy, 2000, 0, 300);
    p.camera_mfd = true;
    p.hud_mode = mode;
    (sim, p)
}

/// What the nearest-target key locks in each HUD mode with an enemy aircraft and a ground site
/// ahead: (air lock, ground lock).
fn nearest_in(mode: HudMode, air_at: i32, ground_at: i32) -> (Option<usize>, Option<usize>) {
    let (mut sim, mut p) = air_and_ground(mode, air_at, ground_at);
    p.cmd.nearest_target = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    sim.step(&p, 15);
    (sim.targeting().air, sim.targeting().ground)
}

/// NAV takes the nearer of an aircraft and a ground target, AIR only aircraft, GND only ground
/// and sea targets: whatever the selected weapon is.
#[test]
fn nearest_target_follows_the_hud_mode() {
    assert_eq!(nearest_in(HudMode::Nav, 300, 600), (Some(1), None));
    assert_eq!(nearest_in(HudMode::Nav, 600, 300), (None, Some(2)));
    // In AIR and GND the other kind is not asked for: the nearer one of the wrong kind is passed.
    assert_eq!(nearest_in(HudMode::Air, 600, 300).0, Some(1));
    assert_eq!(nearest_in(HudMode::Gnd, 300, 600).1, Some(2));
}

/// The nearest-target key picks a mission objective in view over nearer hostile targets, and
/// the nearest once the objective is done.
#[test]
fn nearest_target_prefers_the_objective() {
    let d = data();
    let m = mission(d, 3, 0x1234, 0);
    let mut sim = Sim::new(&d.sim, &m);
    let (cx, cy) = sandbox(&mut sim, &m);
    for o in sim.objects_mut().iter_mut() {
        o.flags |= 0x80;
    }
    // Ahead (north): hostile objects at 300 and 600 map units, the far one the primary.
    place_site(&mut sim, 1, 0, cx, cy - 300);
    place_site(&mut sim, 2, 0, cx, cy - 600);
    sim.target_slots_mut()[0] = TargetSlot { mission_type: 0, object: 2, base: 0, code: 0 };
    sim.target_slots_mut()[1] = TargetSlot { mission_type: 0, object: -1, base: 0, code: 0 };
    sim.set_bay(0, 9, 2);
    sim.select_bay(0);
    let mut p = player_at(cx, cy, 2000, 0, 300);
    p.camera_mfd = true;
    p.hud_mode = HudMode::Gnd;
    p.cmd.nearest_target = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(2));
    // Done: the nearest again.
    sim.target_slots_mut()[0].object = -1;
    p.cmd.nearest_target = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(1));
}

/// The next-target key in GND passes an aircraft by with the classic avionics (in AIR it would
/// pick it, in NAV too); the modern avionics keep picking it.
#[test]
fn next_target_in_gnd_ignores_aircraft() {
    let next = |mode, modern| {
        let (mut sim, mut p) = air_and_ground(mode, 300, 600);
        p.mode_weapons = modern;
        p.cmd.next_target = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        sim.step(&p, 15);
        sim.targeting().air
    };
    assert_eq!(next(HudMode::Gnd, false), None);
    assert_eq!(next(HudMode::Air, false), Some(1));
    assert_eq!(next(HudMode::Nav, false), Some(1));
    assert_eq!(next(HudMode::Gnd, true), Some(1));
}

fn drone_mission(d: &Data, seed: u16, opponents: u8) -> Mission {
    let theater = stealth_formats::ALL_THEATERS.iter().position(|t| *t == "ukraine").unwrap();
    let s = MissionSettings {
        theater,
        roe: 1,
        opponents,
        kind: MissionKind::DroneDefense,
        ..Default::default()
    };
    stealth_mission::generate(&d.gdata, &s, Seed::Srand(seed)).unwrap()
}

/// Nobody stops the wave: every drone reaches the target and the defense fails.
#[test]
fn unopposed_drone_wave_gets_through() {
    let d = data();
    let m = drone_mission(d, 42, 1);
    let w = m.drones.clone().unwrap();
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_training(true);
    // Out of the way, high over the base.
    let p = player_at(m.takeoff.position.x, m.takeoff.position.y, 30000, 0, 300);
    let mut impacts = 0;
    for _ in 0..15 * 60 * 40 {
        impacts +=
            sim.step(&p, 15).iter().filter(|e| matches!(e, SimEvent::DroneImpact { .. })).count();
        if sim.drones().unwrap().resolved {
            break;
        }
    }
    let s = sim.drones().unwrap();
    assert!(s.resolved, "after {} s: {s:?}", sim.mission_tick());
    assert_eq!((s.leaked, s.killed, impacts), (w.count as i32, 0, w.count));
    assert!(!sim.objectives().primary_done);
    let r = sim.mission_report();
    assert_eq!(r.drones_leaked, w.count as i32);
    // They arrive spread out, 9 minutes and more after the start.
    assert!(sim.mission_tick() > 9 * 60, "{}", sim.mission_tick());
}

/// A Sidewinder from behind kills a drone; it counts toward the defense.
#[test]
fn sidewinder_kills_a_drone() {
    let d = data();
    let m = drone_mission(d, 7, 0);
    let w = m.drones.clone().unwrap();
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_training(true);
    let u = sim.flights()[w.first_unit];
    // 2 km behind the first drone, at its altitude, on its heading.
    let (hs, hc) = (
        (u.heading as u16 as f64 / 65536.0 * std::f64::consts::TAU).sin(),
        (u.heading as u16 as f64 / 65536.0 * std::f64::consts::TAU).cos(),
    );
    let (px, py) = (u.x - (hs * 128.0) as i32, u.y + (hc * 128.0) as i32);
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(px, py, u.alt as u16, u.heading as u16, 200);
    p.cmd.toggle_bay = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..5 {
        sim.step(&p, 15);
    }
    p.cmd.fire = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..15 * 20 {
        sim.step(&p, 15);
        if sim.drones().unwrap().killed > 0 {
            break;
        }
    }
    assert_eq!(sim.drones().unwrap().killed, 1, "{:?}", sim.flights()[w.first_unit]);
    assert_eq!(sim.mission_report().drones_killed, 1);
}

/// The Rafale's MICA IR and MICA EM each kill a drone 2 km ahead, as the Sidewinder does.
#[test]
fn micas_kill_a_drone() {
    for w in [MICA_IR_WEAPON, MICA_EM_WEAPON] {
        let d = data();
        let m = drone_mission(d, 7, 0);
        let drones = m.drones.clone().unwrap();
        let mut sim = Sim::new(&d.sim, &m);
        sim.set_training(true);
        let u = sim.flights()[drones.first_unit];
        let a = u.heading as u16 as f64 / 65536.0 * std::f64::consts::TAU;
        let (px, py) = (u.x - (a.sin() * 128.0) as i32, u.y + (a.cos() * 128.0) as i32);
        sim.set_bay(0, w, 2);
        sim.select_bay(0);
        let mut p = player_at(px, py, u.alt as u16, u.heading as u16, 200);
        p.cmd.toggle_bay = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        for _ in 0..5 {
            sim.step(&p, 15);
        }
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        for _ in 0..15 * 20 {
            sim.step(&p, 15);
            if sim.drones().unwrap().killed > 0 {
                break;
            }
        }
        assert_eq!(sim.drones().unwrap().killed, 1, "weapon {w}");
    }
}

/// The Typhoon's Meteor and ASRAAM each kill a drone 2 km ahead, as the Sidewinder does.
#[test]
fn meteor_and_asraam_kill_a_drone() {
    for w in [METEOR_WEAPON, ASRAAM_WEAPON] {
        let d = data();
        let m = drone_mission(d, 7, 0);
        let drones = m.drones.clone().unwrap();
        let mut sim = Sim::new(&d.sim, &m);
        sim.set_training(true);
        let u = sim.flights()[drones.first_unit];
        let a = u.heading as u16 as f64 / 65536.0 * std::f64::consts::TAU;
        let (px, py) = (u.x - (a.sin() * 128.0) as i32, u.y + (a.cos() * 128.0) as i32);
        sim.set_bay(0, w, 2);
        sim.select_bay(0);
        let mut p = player_at(px, py, u.alt as u16, u.heading as u16, 200);
        p.cmd.toggle_bay = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        for _ in 0..5 {
            sim.step(&p, 15);
        }
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        for _ in 0..15 * 20 {
            sim.step(&p, 15);
            if sim.drones().unwrap().killed > 0 {
                break;
            }
        }
        assert_eq!(sim.drones().unwrap().killed, 1, "weapon {w}");
    }
}

/// Ejects at 2000 ft over map point (x, y) and steps until the chute is down.
fn eject_at(sim: &mut Sim, x: i32, y: i32) -> PlayerState {
    let mut p = player_at(x, y, 2000, 0, 250);
    p.cmd.eject = true;
    let ev = sim.step(&p, 15);
    assert!(ev.contains(&SimEvent::Ejected { success: true }), "{ev:?}");
    p.cmd = Commands::default();
    for _ in 0..15 * 60 {
        sim.step(&p, 15);
        if sim.csar().is_some() || sim.mission_end().is_some() {
            break;
        }
    }
    p
}

fn enemy_cell(m: &Mission) -> (i32, i32) {
    let g = &m.world.grid;
    let c = (0..256)
        .find(|&i| {
            g[i] & 3 == 0
                && g[i] & 0x0C >= 8
                && (3..13).contains(&(i % 16))
                && (3..13).contains(&(i / 16))
        })
        .expect("enemy land");
    (((c % 16) as i32) * 2048 + 1024, ((c / 16) as i32) * 2048 + 1024)
}

fn disable_airfields(sim: &mut Sim, friendly: bool) {
    for o in sim.objects_mut().iter_mut() {
        if o.flags & oflags::AIRFIELD != 0 && (o.flags & oflags::FRIENDLY != 0) == friendly {
            o.flags |= oflags::DISABLED;
        }
    }
}

/// Down over enemy territory with no Hinds about: the UH-60 comes, the flare brings it in.
#[test]
fn csar_rescues_the_pilot() {
    let d = data();
    let m = mission(d, 3, 0x2345, 0);
    let mut sim = Sim::new(&d.sim, &m);
    disable_airfields(&mut sim, false);
    let (x, y) = enemy_cell(&m);
    let mut p = eject_at(&mut sim, x, y);
    let c = sim.csar().expect("rescue started").clone();
    assert!(c.hunters.is_empty());
    let mut flared = false;
    for _ in 0..15 * 60 * 15 {
        let r = sim.flights()[c.rescue];
        p.cmd.flare = !flared && (r.x - x).abs() + (r.y - y).abs() < 0x100;
        flared |= p.cmd.flare;
        sim.step(&p, 15);
        if sim.mission_end().is_some() {
            break;
        }
    }
    let e = sim.mission_end().expect("mission over");
    assert_eq!((e.outcome, e.landing_type), (0, 4), "{:?}", sim.csar());
    assert!(flared);
    assert_eq!(sim.mission_report().outcome, score::Outcome::Rescued);
}

/// Down next to an enemy airfield after showing a flare: the Hinds get there first.
#[test]
fn csar_hinds_capture_the_pilot() {
    let d = data();
    let m = mission(d, 3, 0x2345, 3);
    let mut sim = Sim::new(&d.sim, &m);
    let objects = sim.objects().to_vec();
    let (bx, by) = objects
        .iter()
        .filter(|o| {
            o.flags & (oflags::AIRFIELD | oflags::FRIENDLY | oflags::NEUTRAL | oflags::CARRIER)
                == oflags::AIRFIELD
        })
        .map(|o| (o.x, o.y))
        .find(|&(x, y)| m.world.grid[((y >> 11) * 16 + (x >> 11)) as usize] & 3 == 0)
        .expect("enemy airfield in enemy territory");
    let mut p = eject_at(&mut sim, bx + 0x60, by);
    assert!(!sim.csar().expect("rescue started").hunters.is_empty());
    p.cmd.flare = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..15 * 60 * 15 {
        sim.step(&p, 15);
        if sim.mission_end().is_some() {
            break;
        }
    }
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(8), "{:?}", sim.csar());
    assert_eq!(sim.mission_report().outcome, score::Outcome::Captured);
}

/// Down over enemy territory, the pilot aborts the mission: captured.
#[test]
fn csar_abort_is_a_capture() {
    let d = data();
    let m = mission(d, 3, 0x2345, 0);
    let mut sim = Sim::new(&d.sim, &m);
    disable_airfields(&mut sim, false);
    let (x, y) = enemy_cell(&m);
    eject_at(&mut sim, x, y);
    assert!(sim.csar().is_some(), "rescue started");
    assert!(sim.surrender());
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(8));
    assert_eq!(sim.mission_report().outcome, score::Outcome::Captured);
    assert!(!sim.surrender(), "captured once");
}

#[test]
fn space_steps_through_the_weapons_then_the_gun() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_loadout(&[(0, 1), (-1, 0), (6, 1), (0, 1)]);
    let p = player_at(0x4000, 0x4000, 3000, 0, 300);
    let mut seen = Vec::new();
    for _ in 0..4 {
        let (groups, sel) = sim.weapon_groups();
        seen.push(if sim.gun_selected() { -1 } else { groups[sel.unwrap()].0 });
        let mut q = p.clone();
        q.cmd.next_bay = true;
        sim.step(&q, 15);
    }
    assert_eq!(seen, [0, 6, -1, 0]);
    assert_eq!(sim.weapon_groups().0, [(0, 2), (6, 1)]);
}

/// Realistic avionics: Space steps through the HUD mode's own weapons, a mode change picks one
/// of the new mode's, and in NAV nothing (not even the gun) fires.
#[test]
fn realistic_avionics_keep_weapons_to_their_mode() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let types = sim.weapon_types().to_vec();
    let of = |air: bool| {
        (0..types.len() as i32)
            .find(|&w| {
                let spec = types[w as usize].spec as i32;
                spec > 0 && (d.sim.missile(spec).class == 7) == air
            })
            .expect("weapon type")
    };
    let (aa, ag) = (of(true), of(false));
    sim.set_loadout(&[(ag, 2), (aa, 2), (-1, 0), (-1, 0)]);
    let selected = |sim: &Sim| {
        let (groups, sel) = sim.weapon_groups();
        if sim.gun_selected() { -1 } else { groups[sel.unwrap()].0 }
    };
    let mut p = player_at(0x4000, 0x4000, 3000, 0, 300);
    p.mode_weapons = true;
    p.hud_mode = HudMode::Air;
    sim.step(&p, 15);
    assert_eq!(selected(&sim), aa, "AIR picks the air-to-air missile");
    let mut seen = Vec::new();
    for _ in 0..3 {
        let mut q = p.clone();
        q.cmd.next_bay = true;
        sim.step(&q, 15);
        seen.push(selected(&sim));
    }
    assert_eq!(seen, [-1, aa, -1], "the gun and the air-to-air missile only");
    p.hud_mode = HudMode::Gnd;
    sim.step(&p, 15);
    assert_eq!(selected(&sim), -1, "the gun is kept in GND");
    let mut q = p.clone();
    q.cmd.next_bay = true;
    sim.step(&q, 15);
    assert_eq!(selected(&sim), ag);
    // NAV: the trigger and the gun trigger do nothing.
    p.hud_mode = HudMode::Nav;
    sim.step(&p, 15);
    let (before, ammo) = (sim.weapon_groups().0, sim.gun_ammo());
    let mut said = false;
    for cmd in [
        Commands { fire: true, ..Default::default() },
        Commands { gun: true, ..Default::default() },
    ] {
        let q = PlayerState { cmd, ..p.clone() };
        for _ in 0..10 {
            for e in sim.step(&q, 15) {
                said |= matches!(&e, SimEvent::Message(s) if en(s).starts_with("Select A-"));
            }
        }
    }
    assert_eq!((sim.weapon_groups().0, sim.gun_ammo()), (before, ammo));
    assert!(said);
}

/// A burst at an An-72 600 m ahead: the fire button fires the gun only when it is selected.
#[test]
fn trigger_fires_the_selected_gun() {
    let d = data();
    for selected in [false, true] {
        let m = mission(d, 3, 0x1234, 1);
        let mut sim = Sim::new(&d.sim, &m);
        let (mx, my) = sandbox(&mut sim, &m);
        {
            let u = &mut sim.flights_mut()[1];
            *u = FlightUnit {
                x: mx,
                y: my - 38,
                alt: 3000,
                spec: 9,
                flags: 0x43,
                speed: 200,
                timer: 30000,
                wp: 3,
                ..Default::default()
            };
            u.wx = u.x << 5;
            u.wy = u.y << 5;
        }
        sim.set_loadout(&[(0, 4)]);
        let mut p = player_at(mx, my, 3000, 0, 300);
        if selected {
            p.cmd.next_bay = true;
            sim.step(&p, 15);
            assert!(sim.gun_selected());
        }
        let ammo = sim.gun_ammo();
        p.cmd = Commands { trigger: true, ..Default::default() };
        let mut killed = false;
        for _ in 0..30 {
            for e in sim.step(&p, 15) {
                killed |= matches!(e, SimEvent::AircraftDestroyed { unit: 1, .. });
            }
        }
        assert_eq!(killed, selected, "selected {selected}");
        assert_eq!(sim.gun_ammo() < ammo, selected);
    }
}

/// Rounds keep the aircraft's speed and fall: 2 s after leaving a level aircraft a round is
/// about 20 m lower and (1050 m/s + the aircraft's speed) x 2 s ahead.
#[test]
fn gun_rounds_fly_ballistic() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    let mut p = player_at(mx, my, 5000, 0, 400);
    // One round (the gun fires every frame).
    p.cmd.gun = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    let (b0, _) = sim.bullets();
    assert_eq!(b0.iter().filter(|b| b.x != 0).count(), 1);
    let i = b0.iter().position(|b| b.x != 0).expect("a round");
    let start = b0[i].map_pos();
    for _ in 0..30 {
        sim.step(&p, 15);
    }
    let end = sim.bullets().0[i].map_pos();
    let wu = WU_METRES;
    let ahead = (start.1 - end.1) * 32.0 * wu;
    let drop = (start.2 - end.2) * wu;
    let want = (GUN_MUZZLE_SPEED + 400.0 * 0.514_444) * 2.0;
    assert!((ahead - want).abs() < want * 0.01, "{ahead} m ahead, want {want}");
    assert!((drop - 0.5 * GUN_GRAVITY * 4.0).abs() < 2.0, "{drop} m drop");
}

/// Bombs released in level flight at 500 ft and 450 knots land on the CCIP point predicted at
/// release: a slick bomb far ahead, a retarded one on a shorter arc (not straight down).
#[test]
fn bombs_land_on_the_ccip_point() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut ahead = Vec::new();
    for w in [9, 10] {
        let mut sim = Sim::new(&d.sim, &m);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(w, 2)]);
        let mut p = player_at(mx, my, 500, 0, 450);
        p.hud_mode = HudMode::Gnd;
        p.cmd.toggle_bay = true;
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        let ccip = sim.targeting().ccip.expect("CCIP point");
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let slot = (8..12).find(|&s| sim.projectiles()[s].ttl != 0).expect("bomb released");
        let mut frames = 0;
        while sim.projectiles()[slot].ttl != 0 && frames < 15 * 30 {
            sim.step(&p, 15);
            frames += 1;
        }
        let (x, y, alt) = sim.projectiles()[slot].map_pos();
        assert!(alt.abs() < 1e-6, "weapon {w}: landed at {alt}");
        let (x, y) = (x as i32, y as i32);
        assert!(
            (x - ccip.0).abs() <= 1 && (y - ccip.1).abs() <= 1,
            "weapon {w}: impact {x},{y} ccip {ccip:?}"
        );
        assert!((x - mx).abs() <= 1);
        ahead.push(my - y);
    }
    // 1 map unit is 32 ft: the slick bomb flies about 4,000 ft, the retarded one under 3,000.
    assert!(ahead[0] > 100 && ahead[1] > 40 && ahead[1] < ahead[0] * 3 / 4, "{ahead:?}");
}

/// Both bomb flight models need the current lock illuminated. An explicit DLIR report
/// must not illuminate a different lock, and remains subject to the existing weather check.
#[test]
fn lgb_requires_illumination_of_its_current_designation() {
    use LaserDesignation as Laser;
    for guided in [false, true] {
        let d = data();
        let mut m = mission(d, 3, 0x1234, 1);
        m.weather = Weather::default();
        let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
        let mut sim = Sim::with_options(&d.sim, &m, opts);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(6, 2)]);
        place_site(&mut sim, 5, 0, mx + 50, my - 400);
        place_site(&mut sim, 6, 0, mx - 50, my - 400);
        let mut p = player_at(mx, my, 6000, 0, 450);
        p.hud_mode = HudMode::Gnd;
        p.mode_weapons = true;
        p.lgb_laser = Some(Laser::Off);
        p.cmd = Commands { toggle_bay: true, lock_object: Some(5), ..Default::default() };
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        assert_eq!(sim.ground_designation(), Laser::Object(5));
        assert!(sim.lgb_illuminated(Some(Laser::Object(5))));
        assert!(!sim.lgb_lasing(Some(Laser::Object(5))), "a lock alone does not lase");
        let mut unguided = sim.clone();
        unguided.set_loadout(&[(9, 1)]);
        p.cmd.fire = true;
        unguided.step(&p, 15);
        assert!(unguided.active_projectiles().iter().any(|(_, m, _, _)| m.spec == 30));
        assert!(!unguided.lgb_lasing(Some(Laser::Object(5))), "an unguided bomb needs no laser");
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let slot =
            (ENEMY_SLOTS..N_PROJ).find(|&s| sim.projectiles()[s].ttl > 0).expect("GBU-12 released");
        assert_eq!(sim.projectiles()[slot].spec, 28);
        assert!(sim.lgb_lasing(Some(Laser::Object(5))));
        assert!(!sim.lgb_lasing(Some(Laser::Off)));
        assert!(!sim.lgb_lasing(Some(Laser::Object(6))));
        let mut cloudy = sim.clone();
        cloudy.set_weather(deck(2000, 4000));
        assert!(!cloudy.lgb_lasing(Some(Laser::Object(5))));
        let fly = |sim: &mut Sim, laser, weather, cmd| {
            let mut input = p.clone();
            input.lgb_laser = laser;
            input.cmd = cmd;
            sim.set_weather(weather);
            for _ in 0..45 {
                sim.step(&input, 15);
                input.cmd = Commands::default();
            }
            assert!(sim.projectiles()[slot].ttl > 0);
            sim.projectiles()[slot]
        };
        // Classic motion rounds lateral position to map cells: check the steering angle
        // there, and lateral velocity for the ballistic flight model.
        let right =
            |m: Projectile| m.fall.map_or(m.heading as f64, |f| f.vx as f64 / ROUND_FINE as f64);
        let clear = Weather::default;
        let none = Commands::default;
        let off = fly(&mut sim.clone(), Some(Laser::Off), clear(), none());
        let on = fly(&mut sim.clone(), Some(Laser::Object(5)), clear(), none());
        assert!(right(on) > right(off) + 0.1, "guided {guided}: beam must steer toward target");
        assert_eq!(fly(&mut sim.clone(), None, clear(), none()), on, "implicit laser unchanged");
        assert_eq!(fly(&mut sim.clone(), Some(Laser::Object(6)), clear(), none()), off);
        assert_eq!(fly(&mut sim.clone(), Some(Laser::Object(5)), deck(2000, 4000), none()), off);
        assert_eq!(
            fly(
                &mut sim.clone(),
                Some(Laser::Object(5)),
                clear(),
                Commands { clear_target: true, ..none() }
            ),
            off,
        );
        let retarget = || Commands { lock_object: Some(6), ..none() };
        assert_eq!(fly(&mut sim.clone(), Some(Laser::Object(5)), clear(), retarget()), off);
        let other = fly(&mut sim.clone(), Some(Laser::Object(6)), clear(), retarget());
        assert!(
            right(other) < right(off) - 0.1,
            "guided {guided}: new illuminated lock steers left"
        );
        // Illumination can return after masking, MEM/reacquisition or clearing weather.
        let mut blocked = sim.clone();
        fly(&mut blocked, Some(Laser::Object(5)), deck(2000, 4000), none());
        let resumed = fly(&mut blocked.clone(), Some(Laser::Object(5)), clear(), none());
        let blind = fly(&mut blocked, Some(Laser::Off), clear(), none());
        assert!(right(resumed) > right(blind) + 0.1, "guided {guided}: guidance must resume");
        let mut finished = sim.clone();
        for _ in 0..15 * 120 {
            if finished.projectiles()[slot].ttl == 0 {
                break;
            }
            finished.step(&p, 15);
        }
        assert_eq!(finished.projectiles()[slot].ttl, 0);
        assert!(finished.lgb_illuminated(Some(Laser::Object(5))), "the lock remains usable");
        assert!(!finished.lgb_lasing(Some(Laser::Object(5))), "stop lasing after the last bomb");
    }
}

#[test]
fn lgb_designation_distinguishes_moving_units_and_scratch_points() {
    use LaserDesignation as Laser;
    let d = data();
    let mut m = mission(d, 3, 0x1234, 1);
    m.weather = Weather::default();
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    // Keep world objects away from the plain-ground designations below.
    for o in sim.objects_mut() {
        (o.x, o.y) = (0, 0);
    }
    sim.units_mut().push(aaa::GroundUnit {
        kind: aaa::GroundKind::Bmp2,
        x: mx,
        y: my - 50,
        ..Default::default()
    });
    let unit = sim.units().len() - 1;
    let mut p = player_at(mx, my, 6000, 0, 450);
    p.hud_mode = HudMode::Gnd;
    p.mode_weapons = true;
    p.cmd.designate_unit = Some(unit as u16);
    sim.step(&p, 15);
    let beam = Some(Laser::Unit(unit as u16));
    assert_eq!(sim.ground_designation(), beam.unwrap());
    assert!(sim.lgb_illuminated(beam));
    assert!(!sim.lgb_illuminated(Some(Laser::Object(0))));
    p.cmd = Commands::default();
    sim.units_mut()[unit].x += 5;
    sim.step(&p, 15);
    assert_eq!(sim.ground_designation(), beam.unwrap(), "vehicle identity survives motion");
    assert!(sim.lgb_illuminated(beam));
    p.cmd = Commands {
        designate_at: Some((mx, my - 150)),
        designate_exact: true,
        ..Default::default()
    };
    sim.step(&p, 15);
    let first = sim.ground_designation();
    assert_eq!(first, Laser::Point(mx, my - 150));
    assert!(!sim.lgb_illuminated(beam), "the old vehicle cannot illuminate this new lock");
    assert!(sim.lgb_illuminated(Some(first)));
    p.cmd.designate_at = Some((mx + 10, my - 150));
    sim.step(&p, 15);
    assert_eq!(sim.ground_designation(), Laser::Point(mx + 10, my - 150));
    assert!(!sim.lgb_illuminated(Some(first)), "scratch object zero is a different target now");
    assert!(sim.lgb_illuminated(Some(sim.ground_designation())));
}

/// CCRP: flying level at a locked target with the fire button held, the bomb is not released
/// on the press but when the target passes the release point, and lands on the target.
#[test]
fn ccrp_releases_at_the_release_point() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    for w in [9, 10] {
        let mut sim = Sim::new(&d.sim, &m);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(w, 2)]);
        // The target 400 map units (12,800 ft) north of the start.
        let t = 5;
        {
            let o = &mut sim.objects_mut()[t];
            o.x = mx;
            o.y = my - 400;
            o.flags = 0;
        }
        let knots = 450u16;
        let mut p = player_at(mx, my, 500, 0, knots);
        p.hud_mode = HudMode::Gnd;
        p.ccrp = true;
        p.cmd.toggle_bay = true;
        p.cmd.lock_object = Some(t as u16);
        let step = knots as f64 * 27.0 / 16.0 / 15.0;
        let mut y = p.y as f64;
        let mut released_at = None;
        for f in 0..15 * 40 {
            if f == 5 {
                p.cmd.fire = true;
            }
            p.cmd.trigger = f >= 5;
            sim.step(&p, 15);
            p.cmd = Commands { trigger: p.cmd.trigger, ..Default::default() };
            if released_at.is_none() && sim.weapon_groups().0[0].1 < 2 {
                released_at = Some(f);
                assert!(f > 5, "weapon {w}: released on the press");
            }
            if released_at.is_some() && (8..12).all(|s| sim.projectiles()[s].ttl == 0) {
                break;
            }
            y += step;
            p.y = y as i32;
        }
        assert!(released_at.is_some(), "weapon {w}: not released");
        let slot = (8..12).find(|&s| sim.projectiles()[s].fall.is_some()).unwrap();
        let (x, y, _) = sim.projectiles()[slot].map_pos();
        let o = sim.objects()[t];
        assert!(
            (x - (o.x as f64 + 0.5)).abs() < 2.0 && (y - (o.y as f64 + 0.5)).abs() < 3.0,
            "weapon {w}: impact {x},{y} target {},{}",
            o.x,
            o.y
        );
        assert_eq!(sim.weapon_groups().0[0].1, 1, "weapon {w}: one bomb");
    }
}

/// Flies level north at 450 knots and 500 ft with `w` x4 loaded and the bay open, the fire
/// button pressed on frame 5 and held until `hold` frames; `setup` adjusts the report (bombing
/// mode, ripple, pod). Returns the bombs' impact points (map units) and the release frames.
fn bomb_run(
    w: i32,
    hold: i32,
    target: (i32, i32),
    setup: impl Fn(&mut PlayerState),
) -> (Vec<(f64, f64)>, Vec<i32>) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 4)]);
    let knots = 450u16;
    let mut p = player_at(mx, my, 500, 0, knots);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    let (tx, ty) = (mx + target.0, my + target.1);
    setup(&mut p);
    if let Some(pod) = p.pod.as_mut() {
        pod.ground = Some((tx, ty));
    }
    let t = 5;
    {
        let o = &mut sim.objects_mut()[t];
        o.x = tx;
        o.y = ty;
        o.flags = 0;
    }
    if p.pod.is_none() {
        p.cmd.lock_object = Some(t as u16);
    }
    let step = knots as f64 * 27.0 / 16.0 / 15.0;
    let mut y = p.y as f64;
    let mut released = Vec::new();
    let mut left = 4;
    for f in 0..15 * 40 {
        p.cmd.fire = f == 5;
        p.cmd.trigger = (5..hold).contains(&f);
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let now = sim.weapon_groups().0[0].1;
        for _ in now..left {
            released.push(f);
        }
        left = now;
        if f > hold && (8..12).all(|s| sim.projectiles()[s].ttl == 0) {
            break;
        }
        y += step;
        p.y = y as i32;
    }
    let hits = (8..12)
        .filter(|&s| sim.projectiles()[s].fall.is_some())
        .map(|s| {
            let (x, y, _) = sim.projectiles()[s].map_pos();
            (x - tx as f64 - 0.5, y - ty as f64 - 0.5)
        })
        .collect();
    (hits, released)
}

/// CCRP ripple: four bombs 200 ft apart go one after the other with the button held, the
/// stick centred on the target.
#[test]
fn ccrp_ripple_straddles_the_target() {
    for w in [9, 10] {
        let (mut hits, released) = bomb_run(w, 15 * 40, (0, -400), |p| {
            p.ccrp = true;
            p.ripple = 4;
            p.ripple_ft = 200;
        });
        assert_eq!(released.len(), 4, "weapon {w}: {released:?}");
        assert!(released[0] > 5, "weapon {w}: released on the press");
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mid = hits.iter().map(|h| h.1).sum::<f64>() / 4.0;
        assert!(mid.abs() < 2.0, "weapon {w}: stick centre {mid} ({hits:?})");
        for k in 1..4 {
            let gap = (hits[k].1 - hits[k - 1].1) * 32.0;
            assert!((gap - 200.0).abs() < 40.0, "weapon {w}: spacing {gap} ({hits:?})");
            assert!(hits[k].0.abs() < 2.0, "weapon {w}: {hits:?}");
        }
    }
}

/// CCRP aims at the targeting pod's ground point with nothing locked, and still releases when
/// the aircraft passes it to one side: the bomb lands level with it, off to the side.
#[test]
fn ccrp_aims_at_the_pod_point() {
    for east in [0, 30] {
        let (hits, released) = bomb_run(9, 15 * 40, (east, -400), |p| {
            p.ccrp = true;
            p.pod = Some(PodAim::default());
        });
        assert_eq!(released.len(), 1, "{east}: {released:?}");
        let (dx, dy) = hits[0];
        assert!(dy.abs() < 3.0 && (dx + east as f64).abs() < 2.0, "{east}: {hits:?}");
    }
}

/// CCRP: let go of the button before the release point and nothing goes.
#[test]
fn ccrp_needs_the_button_held() {
    let (hits, released) = bomb_run(9, 30, (0, -400), |p| p.ccrp = true);
    assert!(released.is_empty() && hits.is_empty(), "{released:?}");
}

/// CCIP ripple: the press releases the first bomb, the rest follow at the spacing while the
/// button is held; let go, the ripple stops.
#[test]
fn ccip_ripple_while_held() {
    let ripple = |p: &mut PlayerState| {
        p.ripple = 4;
        p.ripple_ft = 300;
    };
    let (_, released) = bomb_run(9, 15 * 40, (0, -400), ripple);
    assert_eq!(released.len(), 4, "{released:?}");
    assert_eq!(released[0], 5);
    // 300 ft at 450 knots (760 ft/s): about 6 frames apart.
    for k in 1..4 {
        assert!((5..=7).contains(&(released[k] - released[k - 1])), "{released:?}");
    }
    let (_, released) = bomb_run(9, 13, (0, -400), ripple);
    assert_eq!(released.len(), 2, "{released:?}");
}

/// An SA-2 site 10 km north of a slow, high player with open bays fires until a hit; returns
/// the simulation after the first hit (None: no hit in 4 minutes).
fn sa2_hit(opts: SimOptions) -> Option<(Sim, PlayerState)> {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    place_site(&mut sim, 3, 1, mx, my - 640);
    let mut p = player_at(mx, my, 6000, 0x4000, 200);
    p.cmd.toggle_bay = true;
    for _ in 0..15 * 240 {
        let ev = sim.step(&p, 15);
        p.cmd = Commands::default();
        if ev.iter().any(|e| matches!(e, SimEvent::PlayerHit { .. })) {
            return Some((sim, p));
        }
    }
    None
}

/// Realistic damage: some missile hits destroy the aircraft (it explodes seconds later, ending
/// the mission), some start fires, control hits bend the controls; classic damage never ends
/// the mission.
#[test]
fn realistic_missile_damage() {
    let (mut destroyed, mut exploded, mut bent, mut survived) = (0, 0, 0, 0);
    for seed in 0..24u32 {
        let opts = SimOptions {
            seed: Some(seed * 7919 + 1),
            realistic_damage: true,
            ..Default::default()
        };
        let Some((mut sim, p)) = sa2_hit(opts) else { continue };
        let fx = sim.damage_effects();
        destroyed += fx.destroyed as i32;
        if fx.destroyed {
            assert_eq!(fx.throttle_cap, Some(0), "the engine dies with the airframe");
            assert!(fx.controls != ControlFault::default());
        }
        bent += (fx.controls != ControlFault::default()) as i32;
        // The site is gone: only the damage runs its course.
        sim.objects_mut()[3].unit_type = 0;
        for _ in 0..15 * 90 {
            sim.step(&p, 15);
        }
        match sim.mission_end() {
            Some(e) => {
                assert_eq!(e.outcome, 1);
                exploded += 1;
            }
            None => {
                assert!(!sim.damage_effects().destroyed);
                survived += 1;
            }
        }
    }
    assert!(
        destroyed > 0 && exploded >= destroyed && survived > 0,
        "{destroyed} {exploded} {survived}"
    );
    assert!(bent > 0);

    for seed in 0..8u32 {
        let opts = SimOptions { seed: Some(seed * 7919 + 1), ..Default::default() };
        let Some((mut sim, p)) = sa2_hit(opts) else { continue };
        assert!(!sim.damage_effects().destroyed);
        assert_eq!(sim.damage_effects().controls, ControlFault::default());
        sim.objects_mut()[3].unit_type = 0;
        for _ in 0..15 * 90 {
            sim.step(&p, 15);
        }
        assert!(sim.mission_end().is_none(), "classic damage is never fatal in the air");
    }
}

/// Realistic guidance: an SA-2 site launches at a player cruising past at 400 kt; the missile
/// flies on its own flight (no map-unit steps), trails smoke only while its motor burns, and
/// hits the moving aircraft.
#[test]
fn guided_sam_hits_a_cruising_player() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    place_site(&mut sim, 3, 1, mx, my - 640);
    let mut p = player_at(mx - 300, my, 6000, 0x4000, 400);
    p.cmd.toggle_bay = true;
    let (mut x, mut y) = (p.x as f64, p.y as f64);
    let (mut launched, mut hit, mut smoke_out) = (false, false, false);
    for _ in 0..15 * 240 {
        let ev = sim.step(&p, 15);
        p.cmd = Commands::default();
        // The player flies on east.
        let v = ballistics::release_velocity(p.heading as i32, p.velocity as i32, 0);
        x += v[0] / 15.0;
        y -= v[1] / 15.0;
        (p.x, p.y) = (x as i32, y as i32);
        let m = sim.projectiles()[3];
        if m.ttl > 0 && m.spec == 1 {
            assert!(m.flight.is_some(), "guided flight");
            launched = true;
            smoke_out |= !m.motor_visible();
        }
        if ev.iter().any(|e| matches!(e, SimEvent::PlayerHit { .. })) {
            hit = true;
            break;
        }
    }
    assert!(launched && hit, "launched {launched} hit {hit}");
    // An SA-2 at 10 km gets there with its sustainer still burning.
    assert!(!smoke_out);
}

/// Visual identification range: the mission's day or night, or the light level.
#[test]
fn visual_range_follows_the_light() {
    let d = data();
    for seed in [0x1234u16, 0x2345, 0x3456] {
        let m = mission(d, 3, seed, 1);
        let mut sim = Sim::new(&d.sim, &m);
        sim.set_visual_light(Some(255));
        let day = sim.visual_range();
        // A storm halves every range.
        let shift = (day == 4) as i32;
        assert_eq!(day, 8 >> shift);
        sim.set_visual_light(Some(0));
        assert_eq!(sim.visual_range(), 2 >> shift);
        sim.set_visual_light(Some(85));
        assert_eq!(sim.visual_range(), 4 >> shift);
        sim.set_visual_light(None);
        assert_eq!(sim.visual_range(), (8 >> m.night as i32) >> shift);
    }
}

fn aaa_mission(d: &Data) -> (Mission, Sim) {
    aaa_mission_with(d, SimOptions::default())
}

fn aaa_mission_with(d: &Data, opts: SimOptions) -> (Mission, Sim) {
    let s = MissionSettings {
        theater: 3,
        roe: 2,
        opponents: 2,
        kind: MissionKind::Strike,
        weather: Some(stealth_mission::Sky::Clear),
        ..Default::default()
    };
    let m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(0x4321)).unwrap();
    let sim = Sim::with_options(&d.sim, &m, SimOptions { air_defence: true, ..opts });
    (m, sim)
}

/// One unit of `kind` in a sandbox, the player hovering `north` map units north of it.
fn aaa_duel(kind: aaa::GroundKind, north: i32, alt: u16, light: u8) -> Vec<SimEvent> {
    aaa_duel_with(SimOptions::default(), kind, north, alt, light)
}

fn aaa_duel_with(
    opts: SimOptions,
    kind: aaa::GroundKind,
    north: i32,
    alt: u16,
    light: u8,
) -> Vec<SimEvent> {
    let d = data();
    let (m, mut sim) = aaa_mission_with(d, opts);
    let (x, y) = sandbox(&mut sim, &m);
    sim.set_visual_light(Some(light));
    let unit = aaa::GroundUnit {
        kind,
        x,
        y,
        destroyed: false,
        tracking: false,
        aim_az: 0.0,
        aim_el: 0.0,
        burst: 0,
        cooldown: 0,
        rounds: 0,
        fine: None,
        gone: false,
        cut: 0,
    };
    *sim.units_mut() = vec![unit];
    let p = player_at(x, y - north, alt, 0x4000, 0);
    let mut events = Vec::new();
    for _ in 0..15 * 30 {
        events.extend(sim.step(&p, 15));
    }
    events
}

#[test]
fn air_defence_only_with_the_option() {
    let d = data();
    let (m, sim) = aaa_mission(d);
    let units = sim.units();
    assert!(units.iter().any(|u| u.kind == aaa::GroundKind::Zsu), "{units:?}");
    assert!(units.iter().any(|u| u.kind == aaa::GroundKind::Manpads));
    let plain = Sim::new(&d.sim, &m);
    assert!(plain.units().is_empty());
    // The same mission places the same units.
    assert_eq!(aaa_mission(d).1.units(), units);
}

/// The MANPADS teams of a town stand round its edge, none in its middle.
#[test]
fn town_defenders_round_the_edge() {
    let d = data();
    let (_, sim) = aaa_mission(d);
    let towns = &d.sim.theaters[3].towns;
    assert!(!towns.is_empty());
    let dist = |u: &aaa::GroundUnit, t: &Town| ((u.x - t.x) as f64).hypot((u.y - t.y) as f64);
    let manpads: Vec<_> =
        sim.units().iter().filter(|u| u.kind == aaa::GroundKind::Manpads).collect();
    let on_edge = manpads
        .iter()
        .filter(|u| towns.iter().any(|t| (0.75..1.1).contains(&(dist(u, t) / t.r as f64))))
        .count();
    assert!(on_edge > 0, "{manpads:?}");
    for u in &manpads {
        assert!(towns.iter().all(|t| dist(u, t) > 0.75 * t.r as f64), "in a town's middle: {u:?}");
    }
}

/// SA-9s and SA-13s stand by some towns' edges, by the enemy's airfields and by some of its SAM
/// sites, and never away from the places and targets of the mission.
#[test]
fn infrared_missile_vehicles_by_towns_airfields_and_sam_sites() {
    use stealth_sim::types::oflags;
    let d = data();
    let (m, sim) = aaa_mission(d);
    let towns = &d.sim.theaters[3].towns;
    let vehicles: Vec<_> = sim.units().iter().filter(|u| u.kind.ir_vehicle()).collect();
    let near = |u: &aaa::GroundUnit, x: i32, y: i32, r: f64| {
        ((u.x - x) as f64).hypot((u.y - y) as f64) < r
    };
    let gu = m.world.ground_unit_count as usize;
    let red = |f: i32| f & (oflags::FRIENDLY | oflags::NEUTRAL) == 0;
    let objects = sim.objects();
    let sites: Vec<_> = objects[3..gu].iter().filter(|o| o.unit_type > 0).collect();
    let airfields: Vec<_> =
        objects[gu..].iter().filter(|o| o.flags & oflags::AIRFIELD != 0 && red(o.flags)).collect();
    let by_town =
        |u: &aaa::GroundUnit| towns.iter().any(|t| near(u, t.x, t.y, 1.2 * t.r as f64));
    let by_site = |u: &aaa::GroundUnit| sites.iter().any(|o| near(u, o.x, o.y, 75.0));
    let by_airfield = |u: &aaa::GroundUnit| airfields.iter().any(|o| near(u, o.x, o.y, 75.0));
    let by_target = |u: &aaa::GroundUnit| objects[1..].iter().any(|o| near(u, o.x, o.y, 75.0));
    assert!(vehicles.iter().any(|u| by_town(u)), "none by a town: {vehicles:?}");
    assert!(vehicles.iter().any(|u| by_airfield(u)), "none by an airfield: {vehicles:?}");
    assert!(vehicles.iter().any(|u| by_site(u)), "none by a SAM site: {vehicles:?}");
    for u in vehicles {
        assert!(by_town(u) || by_site(u) || by_target(u), "in the open: {u:?}");
    }
}

/// An SA-13 fires its own Strela-10s at a pilot it sees, a few seconds apart.
#[test]
fn an_sa13_fires_its_strela_10s() {
    let ev = aaa_duel(aaa::GroundKind::Sa13, 192, 2000, 255);
    let launched: Vec<i32> = ev
        .iter()
        .filter_map(|e| match e {
            SimEvent::MissileLaunched { spec, launcher: Launcher::Manpads(0), .. } => Some(*spec),
            _ => None,
        })
        .collect();
    assert!(!launched.is_empty(), "never fired");
    assert!(launched.iter().all(|&s| s == aaa::SA13_MISSILE), "{launched:?}");
    assert_eq!(data().sim.missiles[aaa::SA13_MISSILE as usize].name, "SA-13");
    assert_eq!(data().sim.missiles[aaa::SA9_MISSILE as usize].name, "SA-9");
}

#[test]
fn shilka_hits_low_and_slow_but_not_high() {
    // 1.5 km away at 600 ft: hit within 30 s.
    let low = aaa_duel(aaa::GroundKind::Zsu, 96, 600, 255);
    assert!(low.iter().any(|e| is_msg(e, "Hit by AAA")), "never hit");
    // 20000 ft: above its reach, it does not even fire.
    let high = aaa_duel(aaa::GroundKind::Zsu, 96, 20000, 255);
    assert!(!high.iter().any(|e| matches!(e, SimEvent::Message(m) if en(m).starts_with("Hit"))));
}

#[test]
fn s60_bursts_flak() {
    let ev = aaa_duel(aaa::GroundKind::S60, 160, 8000, 255);
    assert!(ev.iter().any(|e| matches!(e, SimEvent::Flak { .. })));
}

/// The ZSU-57-2 fires the S-60's shells, two at a time.
#[test]
fn zsu572_bursts_flak_in_pairs() {
    let flak = |k| {
        aaa_duel(k, 160, 8000, 255).iter().filter(|e| matches!(e, SimEvent::Flak { .. })).count()
    };
    let (zsu572, s60) = (flak(aaa::GroundKind::Zsu572), flak(aaa::GroundKind::S60));
    assert!(zsu572 > s60 * 3 / 2, "ZSU-57-2 {zsu572}, S-60 {s60}");
}

#[test]
fn manpads_need_to_see_the_player() {
    let fired = |ev: &[SimEvent]| {
        ev.iter()
            .any(|e| matches!(e, SimEvent::MissileLaunched { launcher: Launcher::Manpads(0), .. }))
    };
    // 3 km away at 2000 ft: by day the team sees and fires, on a moonless night it does not.
    assert!(fired(&aaa_duel(aaa::GroundKind::Manpads, 192, 2000, 255)));
    assert!(!fired(&aaa_duel(aaa::GroundKind::Manpads, 192, 2000, 0)));
}

/// A MANPADS shot (realistic guidance) at a jet crossing 1.5 km off at 1500 ft and 350 kt:
/// the missile leaves aimed near the jet's path ahead (not lofted high above it), and its
/// seeker keeps it on the jet to a hit or a near miss. The first pitch (degrees), the closest
/// approach (m) and whether it hit.
fn manpads_crossing_shot(north: i32) -> (f64, f64, bool) {
    let d = data();
    let opts = SimOptions { realistic_guidance: true, ..Default::default() };
    let (m, mut sim) = aaa_mission_with(d, opts);
    let (x, y) = sandbox(&mut sim, &m);
    sim.set_visual_light(Some(255));
    let unit = aaa::GroundUnit {
        kind: aaa::GroundKind::Manpads,
        x,
        y,
        destroyed: false,
        tracking: false,
        aim_az: 0.0,
        aim_el: 0.0,
        burst: 0,
        cooldown: 0,
        rounds: 0,
        fine: None,
        gone: false,
        cut: 0,
    };
    *sim.units_mut() = vec![unit];
    // From 5 km west, flying east.
    let mut p = player_at(x - 320, y - north, 1500, 0x4000, 350);
    let step = 350.0 * 1852.0 / 3600.0 / 0.488 / 15.0;
    let mut east = p.x as f64;
    let (mut first, mut closest, mut hit, mut slot) = (None, f64::MAX, false, None);
    for _ in 0..15 * 60 {
        east += step;
        p.x = east.round() as i32;
        for e in sim.step(&p, 15) {
            match e {
                SimEvent::MissileLaunched { slot: k, launcher: Launcher::Manpads(0), .. }
                    if slot.is_none() =>
                {
                    slot = Some(k);
                }
                SimEvent::PlayerHit { .. } => hit = true,
                _ => {}
            }
        }
        if let Some(k) = slot {
            let m = sim.projectiles()[k];
            if m.ttl == 0 {
                break;
            }
            let f = m.flight.expect("a realistic flight");
            let fine = ROUND_FINE as f64;
            let (mx, my, malt) = (f.x as f64 / fine, f.y as f64 / fine, f.alt as f64 / fine);
            first.get_or_insert(math::s16(m.pitch) as f64 * 360.0 / 65536.0);
            let (px, py) = (p.x as f64, (0x100000 - p.y) as f64);
            let d = (mx - px).hypot(my - py).hypot(malt - p.altitude as f64) * 0.488;
            closest = closest.min(d);
        }
        if hit {
            break;
        }
    }
    (first.expect("a launch"), closest, hit)
}

#[test]
fn manpads_aim_at_a_crossing_jet_and_track_it() {
    for north in [64, 96] {
        let (pitch, closest, hit) = manpads_crossing_shot(north);
        assert!(pitch < 25.0, "launched {pitch:.1} degrees up");
        assert!(hit || closest < 30.0, "missed by {closest:.0} m");
    }
}

/// The crews spot a helicopter by eye much closer in than a jet, the lower the closer, the
/// RAH-66 closer still, and closer by night.
#[test]
fn low_helicopters_get_close_unseen() {
    let heli = SimOptions { helicopter: true, ..Default::default() };
    let comanche = SimOptions { gunship: true, comanche: true, ..heli.clone() };
    let flak = |ev: &[SimEvent]| ev.iter().any(|e| matches!(e, SimEvent::Flak { .. }));
    let fired = |ev: &[SimEvent]| {
        ev.iter()
            .any(|e| matches!(e, SimEvent::MissileLaunched { launcher: Launcher::Manpads(0), .. }))
    };
    let s60 = aaa::GroundKind::S60;
    // 3 km from an S-60 at 100 ft by day: a jet draws flak, a helicopter not until it climbs.
    assert!(flak(&aaa_duel(s60, 192, 100, 255)));
    assert!(!flak(&aaa_duel_with(heli.clone(), s60, 192, 100, 255)));
    assert!(flak(&aaa_duel_with(heli.clone(), s60, 192, 1000, 255)));
    // 1.5 km at 50 ft: the helicopter is seen, the RAH-66 not; by night neither.
    assert!(flak(&aaa_duel_with(heli.clone(), s60, 96, 50, 255)));
    assert!(!flak(&aaa_duel_with(comanche.clone(), s60, 96, 50, 255)));
    assert!(!flak(&aaa_duel_with(heli.clone(), s60, 96, 50, 85)));
    // A MANPADS team 3 km away fires at one up at 2000 ft, not at one down at 100.
    let manpads = aaa::GroundKind::Manpads;
    assert!(fired(&aaa_duel_with(heli.clone(), manpads, 192, 2000, 255)));
    assert!(!fired(&aaa_duel_with(heli, manpads, 192, 100, 255)));
}

/// The scripted ten-minute flights with the air defences, in every theater.
#[test]
fn ten_minute_missions_with_air_defence() {
    let d = data();
    let opts = SimOptions { air_defence: true, ..Default::default() };
    let mut fired = 0;
    for th in 0..9 {
        let sim = ten_minute_mission(d, th, 1, 3, opts.clone());
        assert!(!sim.units().is_empty(), "theater {th}");
        fired += sim.units().iter().filter(|u| u.tracking).count();
    }
    eprintln!("units tracking at the end: {fired}");
}

/// The S-60s lead a crossing target: their shells burst around it, not where it was.
#[test]
fn flak_leads_a_moving_target() {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (x, y) = sandbox(&mut sim, &m);
    sim.set_visual_light(Some(255));
    let unit = aaa::GroundUnit {
        kind: aaa::GroundKind::S60,
        x,
        y,
        destroyed: false,
        tracking: false,
        aim_az: 0.0,
        aim_el: 0.0,
        burst: 0,
        cooldown: 0,
        rounds: 0,
        fine: None,
        gone: false,
        cut: 0,
    };
    *sim.units_mut() = vec![unit];
    let mut misses = Vec::new();
    // Flying east at 15 map units a second (234 m/s), 1500 ft, 2.5 km north of the gun, eight
    // times (a pass alone is a dozen bursts, and their scatter is wide).
    for f in 0..8 * 15 * 20 {
        let px = x - 200 + f % (15 * 20);
        let p = player_at(px, y - 160, 1500, 0x4000, 450);
        for e in sim.step(&p, 15) {
            if let SimEvent::Flak { x: bx, y: by, alt, .. } = e {
                let dx = (bx - px) as f64 * 15.625;
                let dy = (by - (y - 160)) as f64 * 15.625;
                let dz = (alt - 1500) as f64 * 0.3048;
                misses.push((dx * dx + dy * dy + dz * dz).sqrt());
            }
        }
    }
    misses.sort_by(f64::total_cmp);
    assert!(misses.len() > 40);
    let median = misses[misses.len() / 2];
    assert!(median < 80.0, "median miss {median:.0} m of {misses:?}");
}

/// A KS-19 battery fires on its Fire Can's track: by night as by day, its bursts close round a
/// crossing target. With the radar destroyed the guns lay by eye: only by day, far wider.
#[test]
fn fire_can_lays_the_ks19s() {
    // Median burst miss (m) and the bursts, the Fire Can's RWR emitter while it tracks.
    let duel = |radar_up: bool, light: u8| {
        let d = data();
        let (m, mut sim) = aaa_mission(d);
        let (x, y) = sandbox(&mut sim, &m);
        sim.set_visual_light(Some(light));
        let unit = |kind, dx: i32, dy: i32| aaa::GroundUnit {
            kind,
            x: x + dx,
            y: y + dy,
            destroyed: kind == aaa::GroundKind::FireCan && !radar_up,
            tracking: false,
            aim_az: 0.0,
            aim_el: 0.0,
            burst: 0,
            cooldown: 0,
            rounds: 0,
            fine: None,
            gone: false,
            cut: 0,
        };
        let ks19 = aaa::GroundKind::Ks19;
        *sim.units_mut() = vec![
            unit(ks19, -4, 0),
            unit(ks19, 4, 0),
            unit(ks19, 0, -4),
            unit(ks19, 0, 4),
            unit(aaa::GroundKind::FireCan, 12, 3),
        ];
        let mut misses = Vec::new();
        let mut emitting = false;
        // Flying east at 15 map units a second (234 m/s), 8000 ft, 5 km north of the guns.
        for f in 0..15 * 40 {
            let px = x - 300 + f;
            let p = player_at(px, y - 320, 8000, 0x4000, 450);
            for e in sim.step(&p, 15) {
                if let SimEvent::Flak { x: bx, y: by, alt, heavy: true } = e {
                    let dx = (bx - px) as f64 * 15.625;
                    let dy = (by - (y - 320)) as f64 * 15.625;
                    let dz = (alt - 8000) as f64 * 0.3048;
                    misses.push((dx * dx + dy * dy + dz * dz).sqrt());
                }
            }
            emitting |= sim
                .emitters()
                .iter()
                .any(|e| e.source == stealth_sim::EmitterSource::Gun(4) && e.tracking);
        }
        misses.sort_by(f64::total_cmp);
        let median = misses.get(misses.len() / 2).copied().unwrap_or(f64::MAX);
        (median, misses.len(), emitting)
    };
    let (laid, n, emitting) = duel(true, 255);
    let (by_eye, n_eye, _) = duel(false, 255);
    eprintln!("laid {laid:.0} m ({n}), by eye {by_eye:.0} m ({n_eye})");
    assert!(n > 10 && n_eye > 10, "{n}, {n_eye} bursts");
    assert!(emitting, "the Fire Can never showed tracking on the RWR");
    assert!(laid < 100.0, "laid on the radar's track, median miss {laid:.0} m");
    assert!(by_eye > laid * 3.0, "by eye {by_eye:.0} m, laid {laid:.0} m");
    // A moonless night: the radar still lays them; without it the crews see nothing.
    let (night, n_night, _) = duel(true, 0);
    assert!(n_night > 10 && night < 100.0, "night: {n_night} bursts, median {night:.0} m");
    assert_eq!(duel(false, 0).1, 0, "laid by eye in the dark");
}

/// The recon cue: range and aim against the limit for the locked photo target, the step the
/// camera still needs, and gone once the target is photographed.
#[test]
fn photo_cue_guides_to_the_recon_target() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_training(true);
    let (cx, cy) = sandbox(&mut sim, &m);
    place_site(&mut sim, 5, 0, cx, cy - 200);
    sim.target_slots_mut()[0] = TargetSlot { mission_type: 1, object: 5, base: 0, code: 0x12 };
    let camera = sim.weapon_types().iter().position(|w| w.spec == -1).unwrap();
    sim.set_bay(0, camera as i32, 1);
    sim.select_bay(0);
    let mut p = player_at(cx, cy, 1000, 0, 300);
    sim.step(&p, 15);
    assert_eq!(sim.targeting().photo, None);
    sim.set_ground_lock(Some(5));
    sim.step(&p, 15);
    let cue = sim.targeting().photo.unwrap();
    assert_eq!(cue.needs, PhotoNeeds::BayOpen);
    assert!((195..=205).contains(&cue.range) && cue.range + cue.aim < cue.limit, "{cue:?}");
    p.cmd.toggle_bay = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..30 {
        sim.step(&p, 15);
    }
    assert_eq!(sim.targeting().photo.unwrap().needs, PhotoNeeds::CameraPage);
    p.camera_mfd = true;
    sim.step(&p, 15);
    assert_eq!(sim.targeting().photo.unwrap().needs, PhotoNeeds::Nothing);
    p.cmd.fire = true;
    for _ in 0..6 {
        sim.step(&p, 15);
    }
    assert!(sim.objectives().primary_done);
    assert_eq!(sim.targeting().photo, None);
}

/// The F-14's TARPS camera (and the A-6's) has no camera page and needs no lock: every press
/// takes a frame, and the recon target in the camera's view is photographed.
#[test]
fn a_fixed_camera_photographs_without_page_or_lock() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { tomcat: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    sim.set_training(true);
    let (cx, cy) = sandbox(&mut sim, &m);
    place_site(&mut sim, 5, 0, cx, cy - 200);
    sim.target_slots_mut()[0] = TargetSlot { mission_type: 1, object: 5, base: 0, code: 0x12 };
    let camera = sim.weapon_types().iter().position(|w| w.spec == -1).unwrap();
    sim.set_bay(0, camera as i32, 1);
    sim.select_bay(0);
    let mut p = player_at(cx, cy, 1000, 0, 300);
    p.cmd.toggle_bay = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..30 {
        sim.step(&p, 15);
    }
    let mut frames = 0;
    for _ in 0..3 {
        p.cmd.fire = true;
        for e in sim.step(&p, 15) {
            frames += matches!(e, SimEvent::PhotoTaken { .. }) as i32;
        }
        p.cmd.fire = false;
        for _ in 0..6 {
            sim.step(&p, 15);
        }
    }
    assert_eq!(frames, 3, "a frame each press, no camera page, no lock");
    assert!(sim.objectives().primary_done, "the target in view photographed");
    // The back seat's camera button: a frame whatever is selected (here a Sidewinder), none
    // without a camera aboard.
    sim.set_bay(1, 0, 2);
    sim.select_bay(1);
    let mut photo = |sim: &mut Sim| {
        p.cmd = Commands { photo: true, ..Default::default() };
        let taken = sim.step(&p, 15).iter().any(|e| matches!(e, SimEvent::PhotoTaken { .. }));
        p.cmd = Commands::default();
        for _ in 0..6 {
            sim.step(&p, 15);
        }
        taken
    };
    assert!(photo(&mut sim), "the camera button with a Sidewinder selected");
    sim.set_bay(0, 0, 2);
    assert!(!photo(&mut sim), "no camera aboard");
}

/// A clear recon pass with the pod off, doors open and two assigned targets. Aircraft
/// heading is deliberately away from the targets: collection follows DLIR, not the nose.
fn sigint_pass(opponents: u8) -> (Sim, PlayerState) {
    let d = data();
    let mut m = mission(d, 3, 0x1234, opponents);
    m.settings.plane = stealth_mission::Plane::Lockheed;
    m.weather = Weather::default();
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_training(true);
    let (x, y) = sandbox(&mut sim, &m);
    sim.set_loadout(&[(16, 1), (6, 1)]);
    sim.select_bay(0);
    for (k, object) in [5, 6].into_iter().enumerate() {
        place_site(&mut sim, object, 0, x + k as i32 * 50, y - 400);
        sim.target_slots_mut()[k] =
            TargetSlot { mission_type: 1, object: object as i32, base: 0, code: 0x12 };
    }
    let mut p = player_at(x, y, 1000, 0x8000, 300);
    p.hud_mode = HudMode::Gnd;
    p.mode_weapons = true;
    p.sigint = Some(sigint::Track::Object(5));
    p.lgb_laser = Some(LaserDesignation::Off);
    p.cmd = Commands { toggle_bay: true, lock_object: Some(5), ..Default::default() };
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert_eq!(sim.targeting().sigint.unwrap().status, sigint::Status::Off);
    (sim, p)
}

#[test]
fn sigint_difficulty_sets_slant_range_and_collection_time() {
    use sigint::Status;
    for (diff, km, seconds) in [(0, 15.0, 20), (1, 12.5, 30), (2, 10.0, 40), (3, 8.0, 60)] {
        for fs in [10, 15, 30] {
            let (mut sim, mut p) = sigint_pass(diff);
            let (x, y) = (sim.objects()[5].x, sim.objects()[5].y);
            // Inside the ground-distance limit, but outside it in slant range.
            let (px, py) = Sim::map_to_world(x, y + (km * 64.0 * 0.99) as i32);
            p.x = px;
            p.y = py;
            p.altitude = 12_000;
            p.cmd.fire = true;
            sim.step(&p, fs);
            p.cmd = Commands::default();
            assert_eq!(sim.targeting().sigint.unwrap().status, Status::OutOfRange, "{diff}/{fs}");
            assert_eq!(sim.targeting().sigint.unwrap().percent, 0);
            assert!(sim.sigint_display().unwrap().1.unwrap() < 1.0, "signal below threshold");
            // Lowering the aircraft makes exactly the same ground range usable.
            p.altitude = 1000;
            let mut completions = 0;
            for n in 1..=seconds * fs as usize {
                for e in sim.step(&p, fs) {
                    completions += matches!(e, SimEvent::ObjectiveDone { primary: true }) as usize;
                    assert!(!matches!(e, SimEvent::PhotoTaken { .. }), "no camera frames");
                }
                assert_eq!(
                    sim.objectives().primary_done,
                    n == seconds * fs as usize,
                    "{diff}/{fs}/{n}"
                );
                assert!(sim.targeting().photo.is_none());
            }
            assert_eq!(completions, 1);
            assert!(sim.sigint_display().unwrap().1.unwrap() > 1.0, "signal above threshold");
            assert_eq!(
                sim.targeting().sigint.unwrap(),
                sigint::Cue { status: Status::Complete, percent: 100 }
            );
            assert!(!sim.lgb_lasing(p.lgb_laser), "collection does not lase");
            assert!(!sim.objectives().secondary_done);
            assert!(!sim.step(&p, fs).iter().any(|e| matches!(e, SimEvent::ObjectiveDone { .. })));
        }
    }
}

#[test]
fn sigint_interruptions_pause_without_erasing_collected_data() {
    use sigint::{Status, Track};
    let (mut sim, mut p) = sigint_pass(0);
    p.cmd.fire = true;
    for _ in 0..75 {
        sim.step(&p, 15);
        // Intentionally keep fire held: it must toggle only once.
    }
    p.cmd = Commands::default();
    assert_eq!(sim.targeting().sigint.unwrap().percent, 25);
    let saved = sim.clone();
    for (track, status) in [
        (Track::None, Status::TrackRequired),
        (Track::Masked, Status::Masked),
        (Track::Memory, Status::Memory),
        (Track::Object(6), Status::TrackRequired),
    ] {
        let mut interrupted = saved.clone();
        p.sigint = Some(track);
        for _ in 0..60 {
            interrupted.step(&p, 15);
        }
        assert_eq!(interrupted.targeting().sigint.unwrap(), sigint::Cue { status, percent: 25 });
        assert_eq!(interrupted.sigint_display().unwrap().1, None, "no usable signal");
        assert!(!interrupted.objectives().primary_done);
    }
    p.sigint = Some(Track::Object(5));
    let mut obscured = saved.clone();
    obscured.set_weather(deck(2000, 4000));
    p.altitude = 6000;
    for _ in 0..60 {
        obscured.step(&p, 15);
    }
    assert_eq!(
        obscured.targeting().sigint.unwrap(),
        sigint::Cue { status: Status::Obscured, percent: 25 }
    );
    assert_eq!(obscured.sigint_display().unwrap().1, None);
    p.altitude = 1000;
    p.cmd.toggle_bay = true;
    for _ in 0..60 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert_eq!(
        sim.targeting().sigint.unwrap(),
        sigint::Cue { status: Status::BayClosed, percent: 25 }
    );
    assert_eq!(sim.sigint_display().unwrap().1, None);
    // Drop lock, then reopen and reacquire. The previous five seconds still count.
    p.cmd = Commands { clear_target: true, toggle_bay: true, ..Default::default() };
    p.sigint = Some(Track::None);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert_eq!(sim.targeting().sigint.unwrap().percent, 25);
    p.cmd.lock_object = Some(5);
    p.sigint = Some(Track::Object(5));
    // Changing tick rate must not change the remaining fifteen seconds.
    for n in 1..=450 {
        sim.step(&p, 30);
        p.cmd = Commands::default();
        assert_eq!(sim.objectives().primary_done, n == 450);
    }
}

#[test]
fn sigint_progress_is_per_target_and_survives_saves_and_pilot_snapshots() {
    use sigint::{Status, Track};
    let (mut sim, mut p) = sigint_pass(0);
    p.cmd.fire = true;
    for _ in 0..75 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    // The pod may keep collecting while another store is selected.
    sim.select_bay(1);
    assert!(sim.sigint_display().is_none(), "deselecting the pod hides all its symbology");
    p.cmd.lock_object = Some(6);
    p.sigint = Some(Track::Object(6));
    for _ in 0..150 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert_eq!(sim.targeting().sigint.unwrap().percent, 50);
    assert!(sim.sigint_display().is_none(), "collection continues with no SIGINT overlay");
    // Save/load and the host's pilot snapshot retain the pod state and both objectives.
    let saved = serde_json::to_string(&sim).unwrap();
    let loaded: Sim = serde_json::from_str(&saved).unwrap();
    let mut client = sigint_pass(0).0;
    client.apply_pilot_snap(&loaded.pilot_snap(0));
    for mut restored in [loaded, client] {
        p.cmd.lock_object = Some(5);
        p.sigint = Some(Track::Object(5));
        restored.step(&p, 15);
        p.cmd = Commands::default();
        assert_eq!(restored.targeting().sigint.unwrap().percent, 25);
        restored.select_bay(0);
        assert!(restored.sigint_display().is_some(), "reselecting restores the overlay");
        p.cmd.fire = true;
        for _ in 0..60 {
            restored.step(&p, 15);
            p.cmd = Commands::default();
        }
        assert_eq!(
            restored.targeting().sigint.unwrap(),
            sigint::Cue { status: Status::Off, percent: 25 }
        );
        assert_eq!(restored.sigint_display().unwrap().1, None, "pod off has no signal");
        p.sigint = Some(Track::Object(6));
        p.cmd.lock_object = Some(6);
        restored.step(&p, 15);
        p.cmd = Commands::default();
        assert_eq!(restored.targeting().sigint.unwrap().percent, 50);
        p.cmd.fire = true;
        for n in 1..=150 {
            restored.step(&p, 15);
            p.cmd = Commands::default();
            assert_eq!(restored.objectives().secondary_done, n == 150);
            assert!(!restored.objectives().primary_done, "the first target keeps its own progress");
        }
    }
}

#[test]
fn sigint_requires_the_pod_and_an_intact_assigned_target() {
    use sigint::{Status, Track};
    let (mut sim, mut p) = sigint_pass(0);
    p.cmd.fire = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    let mut absent = sim.clone();
    absent.set_loadout(&[(6, 1)]);
    absent.step(&p, 15);
    assert!(absent.targeting().sigint.is_none());
    assert!(absent.targeting().photo.is_none());
    let mut destroyed = sim.clone();
    destroyed.objects_mut()[5].flags |= oflags::DESTROYED;
    destroyed.step(&p, 15);
    assert_ne!(destroyed.targeting().sigint.unwrap().status, Status::Collecting);
    // A valid object lock that isn't a recon objective cannot advance either objective.
    p.cmd.lock_object = Some(7);
    p.sigint = Some(Track::Object(7));
    for _ in 0..400 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert_eq!(sim.targeting().sigint.unwrap().status, Status::TargetRequired);
    assert!(!sim.objectives().primary_done && !sim.objectives().secondary_done);
}

/// A Maverick fired from 3000 ft at a target `range` map units northeast (classic guidance
/// does not steer for a bearing of exactly north), the nose on it: the
/// launch zone at the shot and whether it hit (None: no lock from there).
fn maverick_shot(guided: bool, range: i32) -> Option<(dlz::LaunchZone, bool)> {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(5, 2)]);
    let t = 5;
    {
        let o = &mut sim.objects_mut()[t];
        let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
        o.x = mx + diag;
        o.y = my - diag;
        o.flags = 0;
    }
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    p.cmd.lock_object = Some(t as u16);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    // Nose down onto the target until the oval locks, diving along it.
    (0..96).map(|k| -k * 64).find(|&pitch| {
        p.pitch = pitch as i16;
        let angle = pitch as f64 * std::f64::consts::TAU / 65536.0;
        p.climb_rate = (450.0 * 27.0 / 16.0 * angle.sin()).round() as i32;
        sim.step(&p, 15);
        sim.targeting().lock_valid
    })?;
    let zone = sim.launch_zone().expect("launch zone");
    p.cmd.fire = true;
    let mut hit = false;
    for _ in 0..15 * 90 {
        for e in sim.step(&p, 15) {
            if let SimEvent::Message(s) = e {
                hit |= en(&s).contains("hit by AGM-65");
            }
        }
        p.cmd = Commands::default();
    }
    Some((zone, hit))
}

#[test]
fn launch_zone_predicts_maverick_hits() {
    for guided in [false, true] {
        let shots: Vec<_> =
            (1..=40).filter_map(|k| maverick_shot(guided, k * 20).map(|s| (k * 20, s))).collect();
        assert!(shots.len() > 20, "guided {guided}: {} locks", shots.len());
        let mut hits = 0;
        for &(range, (z, hit)) in &shots {
            let (lo, hi) = z.zone.expect("a zone");
            assert!(hi <= z.lock_max, "guided {guided}: {z:?}");
            assert!((z.range - range).abs() <= range / 10 + 2, "{z:?}");
            // Right but for the edges.
            let near_edge = (z.range - lo).abs() < 30 || (z.range - hi).abs() < 30;
            assert!(
                z.in_zone() == hit || near_edge,
                "guided {guided} range {range}: {z:?} hit {hit}"
            );
            hits += hit as i32;
        }
        assert!(hits > 5, "guided {guided}: {hits} hits");
    }
}

/// Anti-ship store `w` (3 Penguin, 4 Harpoon) fired level from 1000 ft at a ship `range` map
/// units northeast, locked on the display: the launch zone at the shot, whether it hit and
/// whether the lock was valid as it was fired.
fn ship_shot(guided: bool, w: i32, range: i32) -> (dlz::LaunchZone, bool, bool) {
    let d = data();
    let (m, mut sim, ship) = (0..8)
        .flat_map(|th| (0..8u16).map(move |k| (th, k)))
        .find_map(|(th, k)| {
            let m = mission(d, th, 0x1234 + k, 1);
            let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
            let sim = Sim::with_options(&d.sim, &m, opts);
            let ship = (3..sim.objects().len()).find(|&i| sim.object_is_ship(i))?;
            Some((m, sim, ship))
        })
        .expect("a mission with a ship");
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 2)]);
    {
        let o = &mut sim.objects_mut()[ship];
        let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
        o.x = mx + diag;
        o.y = my - diag;
        o.flags = 0;
    }
    let mut p = player_at(mx, my, 1000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    p.cmd.lock_object = Some(ship as u16);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    let zone = sim.launch_zone().expect("launch zone");
    let locked = sim.targeting().lock_valid;
    p.cmd.fire = true;
    let mut hit = false;
    for _ in 0..15 * 240 {
        for e in sim.step(&p, 15) {
            if let SimEvent::Message(s) = e {
                hit |= en(&s).contains("hit by");
            }
        }
        p.cmd = Commands::default();
    }
    (zone, hit, locked)
}

#[test]
fn launch_zone_predicts_anti_ship_hits() {
    for guided in [false, true] {
        for w in [3, 4] {
            let mut hits = 0;
            for range in (1..=12).map(|k| k * 100) {
                let (z, hit, locked) = ship_shot(guided, w, range);
                assert!(z.at_lock && z.zone.is_some(), "guided {guided} w {w}: {z:?}");
                assert!((z.range - range).abs() <= range / 10 + 2, "{z:?}");
                // Classic missiles fired from close in may dive into the water by the ship and
                // hit it with the blast, which the zone does not count on; at the far edge
                // (the zone takes the ship as standing still) they may dive in short of it.
                // Close in, the ship is below the HUD's lock oval of a jet flying level: the
                // classic lock is not valid and the missile flies on unguided (the zone goes by
                // the missile's flight alone).
                let far_edge = z.zone.is_some_and(|(_, hi)| (hi - range).abs() < 40);
                let unguided = !guided && !locked && !hit;
                assert!(
                    z.in_zone() == hit
                        || unguided
                        || (!guided && (hit && z.too_close() || far_edge)),
                    "guided {guided} w {w} range {range}: {z:?} hit {hit}"
                );
                hits += hit as i32;
            }
            // Classic missiles dropped clear of the F-117A's bays hit less often by luck from
            // close in.
            let least = if guided { 4 } else { 2 };
            assert!(hits >= least, "guided {guided} w {w}: {hits} hits");
        }
    }
}

/// Air-to-air store `w` fired from 5000 ft at a slow An-72 `range` map units northeast, flying
/// straight on `heading` (classic guidance does not steer for a bearing of exactly north): the
/// launch zone at the shot and whether it shot the An-72 down.
fn air_shot(guided: bool, w: i32, range: i32, heading: i32) -> (dlz::LaunchZone, bool) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 2)]);
    let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
    let (x, y) = (mx + diag, my - diag);
    // It flies for its waypoint far ahead, at 1000 ft above the player.
    let wp = 6;
    {
        let ahead = if heading == 0x2000 { 1 } else { -1 } * 1000;
        let o = &mut sim.objects_mut()[wp];
        (o.x, o.y) = (x + ahead, y - ahead);
    }
    {
        let u = &mut sim.flights_mut()[1];
        *u = FlightUnit {
            x,
            y,
            alt: 6000,
            heading,
            spec: 9,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: wp as i32,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    let mut p = player_at(mx, my, 5000, 0x2000, 300);
    p.hud_mode = HudMode::Air;
    p.cmd.toggle_bay = true;
    p.cmd.lock_unit = Some(1);
    for _ in 0..6 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    let zone = sim.launch_zone().expect("launch zone");
    p.cmd.fire = true;
    let mut killed = false;
    for _ in 0..15 * 120 {
        for e in sim.step(&p, 15) {
            killed |= matches!(e, SimEvent::AircraftDestroyed { unit: 1, .. });
        }
        p.cmd = Commands::default();
        if killed {
            break;
        }
    }
    (zone, killed)
}

#[test]
fn launch_zone_predicts_air_to_air_hits() {
    for guided in [false, true] {
        for w in [0, 1] {
            // Tail chase and head-on.
            for heading in [0x2000, 0xA000u16 as i16 as i32] {
                let shots: Vec<_> =
                    (1..=30).map(|k| air_shot(guided, w, k * 100, heading)).collect();
                let mut hits = 0;
                for (k, (z, hit)) in shots.iter().enumerate() {
                    let range = (k as i32 + 1) * 100;
                    let (lo, hi) = z.zone.unwrap_or((i32::MAX, i32::MAX));
                    let edge = |e: i32| (z.range - e).abs() < 40 + e / 20;
                    // A missile passing just outside its fuse radius misses here and there in
                    // the zone: a miss between hits counts as a hit, as in the zone.
                    let hit_at = |k: usize| shots.get(k).is_some_and(|s| s.1);
                    let near_miss = k > 0 && hit_at(k - 1) && hit_at(k + 1);
                    assert!(
                        z.in_zone() == (*hit || near_miss) || edge(lo) || edge(hi),
                        "guided {guided} weapon {w} heading {heading:#x} range {range}: {z:?} \
                         hit {hit}"
                    );
                    if let Some(ne) = z.no_escape {
                        assert!(ne <= hi, "{z:?}");
                    }
                    hits += *hit as i32;
                }
                assert!(hits > 3, "guided {guided} weapon {w} heading {heading:#x}: {hits}");
            }
        }
    }
}
/// The air-to-air launch zone against an An-72 circling while the player closes, every 3
/// frames: its edges move smoothly (a near miss here and there in the zone does not cut it).
#[test]
fn launch_zone_holds_steady_on_a_turning_target() {
    let d = data();
    for guided in [false, true] {
        for w in [0, 1] {
            let m = mission(d, 3, 0x1234, 1);
            let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
            let mut sim = Sim::with_options(&d.sim, &m, opts);
            let (mx, my) = sandbox(&mut sim, &m);
            sim.set_training(true);
            sim.set_loadout(&[(w, 2)]);
            {
                let u = &mut sim.flights_mut()[1];
                *u = FlightUnit {
                    x: mx + 1400,
                    y: my - 1400,
                    alt: 5000,
                    heading: 0x2000,
                    spec: 9,
                    flags: 0x43,
                    speed: 200,
                    timer: 30000,
                    wp: 3,
                    ..Default::default()
                };
                u.wx = u.x << 5;
                u.wy = u.y << 5;
            }
            let mut p = player_at(mx, my, 5000, 0x2000, 300);
            p.hud_mode = HudMode::Air;
            p.cmd.toggle_bay = true;
            p.cmd.lock_unit = Some(1);
            let mut y = p.y as f64;
            let mut last: Option<dlz::LaunchZone> = None;
            for f in 0..15 * 40 {
                sim.step(&p, 15);
                p.cmd = Commands::default();
                y += 300.0 * 27.0 / 16.0 / 15.0 * 0.7;
                p.y = y as i32;
                if f % 3 != 0 || f < 10 {
                    continue;
                }
                let z = sim.launch_zone().unwrap();
                let (lo, hi) = z.zone.expect("a zone");
                if let Some((l, h)) = last.and_then(|l| l.zone) {
                    let ne = |z: &dlz::LaunchZone| z.no_escape.unwrap_or(0);
                    let jump =
                        (lo - l).abs().max((hi - h).abs()).max((ne(&z) - ne(&last.unwrap())).abs());
                    assert!(jump < 400, "guided {guided} weapon {w} frame {f}: {last:?} -> {z:?}");
                }
                last = Some(z);
            }
        }
    }
}

/// A helicopter lands anywhere flat: stopped near an insertion target (mission type 9) the
/// troops get out after `INSERT_SECONDS`; far from it nothing happens, and the flight goes on.
#[test]
fn helicopter_inserts_troops_off_base() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim =
        Sim::with_options(&d.sim, &m, SimOptions { helicopter: true, ..Default::default() });
    let (x, y) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.objects_mut()[5].x = x;
    sim.objects_mut()[5].y = y;
    sim.target_slots_mut()[0] = TargetSlot { mission_type: 9, object: 5, base: 0, code: 0 };
    let landed = |mx: i32, my: i32| PlayerState {
        on_ground: true,
        gear_up: false,
        velocity: 0,
        ..player_at(mx, my, 0, 0, 0)
    };
    // Fly in, then land 1.5 km away: nothing.
    for _ in 0..15 * 2 {
        sim.step(&player_at(x + 0x60, y, 300, 0, 60), 15);
    }
    for _ in 0..15 * 15 {
        sim.step(&landed(x + 0x60, y), 15);
    }
    assert!(sim.mission_end().is_none(), "{:?}", sim.mission_end());
    assert!(!sim.objectives().primary_done);
    // 300 m from the target: the troops are out after 10 s, not before.
    let mut inserted = None;
    for f in 0..15 * 15 {
        for e in sim.step(&landed(x + 0x14, y), 15) {
            if is_msg(&e, "Troops inserted") {
                inserted = Some(f);
            }
        }
    }
    let f = inserted.expect("troops inserted");
    assert!((15 * 9..15 * 12).contains(&f), "after {f} frames");
    assert!(sim.objectives().primary_done && sim.mission_end().is_none());
}

/// The AH-1Z (else the UH-60) in a sandbox, hovering 1000 ft up heading northeast with
/// Hellfires on a pylon.
fn helicopter(gunship: bool, guided: bool) -> (Sim, i32, i32, PlayerState) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions {
        external_stores: true,
        helicopter: true,
        gunship,
        realistic_guidance: guided,
        ..Default::default()
    };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(20, 4)]);
    let p = player_at(mx, my, 1000, 0x2000, 0);
    (sim, mx, my, p)
}

/// A Hellfire flies to wherever the targeting pod looks: fired at one target with the pod on
/// it, it hits the other one the pod is moved to during its flight.
#[test]
fn hellfire_follows_the_pod() {
    for guided in [false, true] {
        let (mut sim, mx, my, mut p) = helicopter(true, guided);
        let (first, second) = (5, 6);
        let place = |sim: &mut Sim, t: usize, x: i32, y: i32| {
            let o = &mut sim.objects_mut()[t];
            o.x = x;
            o.y = y;
            o.flags = 0;
        };
        place(&mut sim, first, mx + 100, my - 100);
        place(&mut sim, second, mx + 110, my - 88);
        p.altitude = 500;
        p.height = p.altitude;
        let pod =
            |x: i32, y: i32| Some(PodAim { heading: 0x2000, pitch: -0x400, ground: Some((x, y)) });
        p.pod = pod(mx + 100, my - 100);
        sim.step(&p, 15);
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let slot = (8..12).find(|&s| sim.projectiles()[s].ttl != 0).expect("Hellfire fired");
        assert_eq!(sim.projectiles()[slot].target, first as i32);
        let mut at = None;
        for frame in 0..15 * 30 {
            if frame == 15 {
                p.pod = pod(mx + 110, my - 88);
            }
            for e in sim.step(&p, 15) {
                if let SimEvent::Explosion { x, y, .. } = e {
                    at.get_or_insert((x, y));
                }
            }
            if at.is_some() {
                break;
            }
        }
        assert_eq!(at, Some((mx + 110, my - 88)), "guided {guided}");
    }
}

/// A jet's Hellfires (three on an F-16's rack) fly to the pod's spot too: fired 3,000 ft up at
/// 400 kt, some 4.5 km out, one hits the target the pod looks at.
#[test]
fn a_jets_hellfire_follows_the_pod() {
    for guided in [false, true] {
        let d = data();
        let m = mission(d, 3, 0x1234, 1);
        let opts =
            SimOptions { external_stores: true, realistic_guidance: guided, ..Default::default() };
        let mut sim = Sim::with_options(&d.sim, &m, opts);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(20, 3)]);
        let t = 5;
        let o = &mut sim.objects_mut()[t];
        (o.x, o.y, o.flags) = (mx + 200, my - 200, 0);
        let mut p = player_at(mx, my, 3000, 0x2000, 400);
        p.pod = Some(PodAim { heading: 0x2000, pitch: -0x800, ground: Some((mx + 200, my - 200)) });
        sim.step(&p, 15);
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let slot = (8..12).find(|&s| sim.projectiles()[s].ttl != 0).expect("Hellfire fired");
        assert_eq!(sim.projectiles()[slot].target, t as i32, "guided {guided}");
        let mut at = None;
        for _ in 0..15 * 30 {
            for e in sim.step(&p, 15) {
                if let SimEvent::Explosion { x, y, .. } = e {
                    at.get_or_insert((x, y));
                }
            }
            if at.is_some() {
                break;
            }
        }
        assert_eq!(at, Some((mx + 200, my - 200)), "guided {guided}");
    }
}

/// The RAH-66 carries its Hellfires in bays: fired with the doors shut, the missile waits for them
/// to open, then they shut again a few seconds after the last launch.
#[test]
fn comanche_doors_open_to_fire() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { helicopter: true, gunship: true, comanche: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(20, 3), (20, 3)]);
    let o = &mut sim.objects_mut()[5];
    (o.x, o.y, o.flags) = (mx + 100, my - 100, 0);
    let mut p = player_at(mx, my, 500, 0x2000, 0);
    p.pod = Some(PodAim { heading: 0x2000, pitch: -0x400, ground: Some((mx + 100, my - 100)) });
    sim.step(&p, 15);
    assert!(!sim.bay_doors_open());
    let flying = |sim: &Sim| (8..12).filter(|&s| sim.projectiles()[s].ttl != 0).count();
    p.cmd.fire = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    assert_eq!(flying(&sim), 0, "waits for the doors");
    let mut frames = 0;
    while flying(&sim) == 0 && frames < 15 {
        sim.step(&p, 15);
        frames += 1;
    }
    assert!(flying(&sim) == 1 && sim.bay_doors_open(), "fired after {frames} frames");
    // Open while it fires, shut some 4 s after the launch.
    for _ in 0..15 * 3 {
        sim.step(&p, 15);
    }
    assert!(sim.bay_doors_open());
    for _ in 0..15 * 2 {
        sim.step(&p, 15);
    }
    assert_eq!(sim.bay_door_anim(), 0, "shut again");
}

/// A Hellfire fired from the AH-1Z 500 ft up at a target `range` map units northeast, the pod's
/// spot on it: the launch zone at the shot and whether it hit.
fn hellfire_shot(guided: bool, range: i32) -> (Option<dlz::LaunchZone>, bool) {
    let (mut sim, mx, my, mut p) = helicopter(true, guided);
    let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
    let (tx, ty) = (mx + diag, my - diag);
    {
        let o = &mut sim.objects_mut()[5];
        o.x = tx;
        o.y = ty;
        o.flags = 0;
    }
    p.altitude = 500;
    p.height = p.altitude;
    p.hud_mode = HudMode::Gnd;
    p.pod = Some(PodAim { heading: 0x2000, pitch: -0x100, ground: Some((tx, ty)) });
    sim.step(&p, 15);
    let zone = sim.launch_zone();
    p.cmd.fire = true;
    let mut hit = false;
    for _ in 0..15 * 150 {
        for e in sim.step(&p, 15) {
            if let SimEvent::Explosion { x, y, .. } = e {
                hit |= (x - tx).abs() <= 2 && (y - ty).abs() <= 2;
            }
        }
        p.cmd = Commands::default();
    }
    (zone, hit)
}

/// The Hellfire's launch zone is at the pod's spot, without a lock; with realistic guidance it
/// glides only so far: it slows once burnt out, stalls and falls short.
#[test]
fn hellfire_launch_zone_at_the_spot() {
    for guided in [false, true] {
        let (z, hit) = hellfire_shot(guided, 300);
        let z = z.expect("a launch zone");
        let (lo, hi) = z.zone.expect("in reach");
        assert!(z.in_zone() && hit, "guided {guided}: {z:?} hit {hit}");
        assert!(lo < 100 && (400..=512).contains(&hi), "guided {guided}: {z:?}");
        if guided {
            let (z, hit) = hellfire_shot(guided, hi + 100);
            assert!(!z.unwrap().in_zone() && !hit, "past the zone: {z:?} hit {hit}");
            let (z, hit) = hellfire_shot(guided, hi - 60);
            assert!(z.unwrap().in_zone() && hit, "inside the zone: {z:?} hit {hit}");
        }
    }
}

/// A Hellfire hits a target standing on the rolling hills: it flies at the target where it
/// stands, not at the flat world under the hill (it used to fly into the hillside short of it).
/// The launch zone reaches it there too.
#[test]
fn hellfire_hits_a_target_on_the_hills() {
    use stealth_sim::hills::{DIM, Hills};
    for guided in [false, true] {
        let (mut sim, mx, my, mut p) = helicopter(true, guided);
        let hills = Hills::from_bytes(vec![255; DIM * DIM]).unwrap();
        sim.set_hills(hills.clone());
        // A target 2-3 km out on a hill at least 50 m up, the hovering helicopter 150 m over
        // it with the missile's way there clear of the hills.
        let up = (150.0 / (512_000.0 / 1_048_576.0)) as i32;
        let clear = |(tx, ty): (i32, i32), hover: i32, g: i32| {
            (0..=90).all(|k| {
                let t = k as f64 / 100.0;
                let x = mx + ((tx - mx) as f64 * t).round() as i32;
                let y = my + ((ty - my) as f64 * t).round() as i32;
                let z = (hover - 20) as f64 + (g - hover + 20) as f64 * t;
                hills.ground_alt(x, y) as f64 + 20.0 <= z
            })
        };
        let (tx, ty, hover) = (0..64)
            .flat_map(|k| (0..8).map(move |d| (k, d)))
            .find_map(|(k, d)| {
                let a = std::f64::consts::TAU * d as f64 / 8.0;
                let r = 128.0 + k as f64;
                let (tx, ty) = (mx + (r * a.sin()) as i32, my - (r * a.cos()) as i32);
                let g = hills.ground_alt(tx, ty);
                let hover = g.max(hills.ground_alt(mx, my)) + up;
                (g >= 100 && clear((tx, ty), hover, g)).then_some((tx, ty, hover))
            })
            .expect("a target on a hill in the clear");
        {
            let o = &mut sim.objects_mut()[5];
            o.x = tx;
            o.y = ty;
            o.flags = 0;
        }
        let heading = ((tx - mx) as f64).atan2((my - ty) as f64) / std::f64::consts::TAU * 65536.0;
        p.heading = (heading.round() as i32 & 0xFFFF) as u16;
        p.altitude = hover as u16;
        p.height = (hover - hills.ground_alt(mx, my)) as u16;
        p.hud_mode = HudMode::Gnd;
        p.pod = Some(PodAim { heading: p.heading, pitch: -0x100, ground: Some((tx, ty)) });
        sim.step(&p, 15);
        let z = sim.launch_zone().expect("a launch zone");
        assert!(z.in_zone(), "guided {guided}: {z:?}");
        p.cmd.fire = true;
        // The hit's burst (kind 0x10) at the target, not a ground impact's (-6) on the way.
        let mut bursts = Vec::new();
        for _ in 0..15 * 60 {
            for e in sim.step(&p, 15) {
                if let SimEvent::Explosion { x, y, kind, .. } = e {
                    bursts.push((x - tx, y - ty, kind));
                }
            }
            p.cmd = Commands::default();
        }
        assert_eq!(bursts.first(), Some(&(0, 0, 0x10)), "guided {guided}: {bursts:?}");
    }
}

/// A classic-guidance Hellfire fired from a low hover hits at short and long range alike, its
/// launch zone saying so: it used to aim up to a map unit under the target (the height
/// difference rounded down) and fly into the ground short of it.
#[test]
fn classic_hellfire_hits_from_a_low_hover() {
    for alt in [20u16, 122, 250] {
        for r in [30, 100, 200, 300] {
            let (mut sim, mx, my, mut p) = helicopter(true, false);
            let (tx, ty) = (mx + r, my - r);
            {
                let o = &mut sim.objects_mut()[5];
                o.x = tx;
                o.y = ty;
                o.flags = 0;
            }
            p.altitude = alt;
            p.height = alt;
            p.hud_mode = HudMode::Gnd;
            p.pod = Some(PodAim { heading: 0x2000, pitch: -0x100, ground: Some((tx, ty)) });
            sim.step(&p, 15);
            let z = sim.launch_zone().expect("a launch zone");
            assert!(z.in_zone(), "{alt} up, {r} out: {z:?}");
            p.cmd.fire = true;
            let mut bursts = Vec::new();
            for _ in 0..15 * 60 {
                for e in sim.step(&p, 15) {
                    if let SimEvent::Explosion { x, y, kind, .. } = e {
                        bursts.push((x - tx, y - ty, kind));
                    }
                }
                p.cmd = Commands::default();
            }
            assert_eq!(bursts.first(), Some(&(0, 0, 0x10)), "{alt} up, {r} out: {bursts:?}");
        }
    }
}

/// With realistic guidance a Hellfire leaves the rail along the aircraft's nose and flies on
/// straight for 1 s before turning onto the spot (it can be lobbed); here 30 degrees off the
/// nose, in its seeker's view.
#[test]
fn guided_hellfire_flies_straight_off_the_rail() {
    let (mut sim, mx, my, mut p) = helicopter(true, true);
    let (tx, ty) = (mx + 260, my - 150);
    {
        let o = &mut sim.objects_mut()[5];
        o.x = tx;
        o.y = ty;
        o.flags = 0;
    }
    p.altitude = 500;
    p.height = p.altitude;
    p.hud_mode = HudMode::Gnd;
    p.pod = Some(PodAim { heading: 0x4000, pitch: -0x100, ground: Some((tx, ty)) });
    sim.step(&p, 15);
    p.cmd.fire = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    let slot = (8..12).find(|&s| sim.projectiles()[s].ttl != 0).expect("Hellfire fired");
    let mut hit = false;
    for frame in 0..15 * 30 {
        if frame < 13 {
            let m = sim.projectiles()[slot];
            assert!((m.heading - 0x2000).abs() < 0x80, "frame {frame}: heading {:#x}", m.heading);
            assert!(m.pitch.abs() < 0x100, "frame {frame}: pitch {:#x}", m.pitch);
        }
        for e in sim.step(&p, 15) {
            if let SimEvent::Explosion { x, y, .. } = e {
                hit |= (x - tx).abs() <= 2 && (y - ty).abs() <= 2;
            }
        }
    }
    assert!(hit, "it turns onto the spot after the straight flight");
}

/// A point designated with the targeting pod away from any object is the ground lock itself
/// (not the nearest object, which may be kilometres away): it holds while rounds hit the ground
/// elsewhere, and the Hellfire's launch zone ranges to it. Next to an object, the object.
#[test]
fn pod_designates_a_ground_point() {
    let (mut sim, mx, my, mut p) = helicopter(true, true);
    let o = 5;
    {
        let ob = &mut sim.objects_mut()[o];
        ob.x = mx + 300;
        ob.y = my - 300;
        ob.flags = 0;
    }
    p.altitude = 500;
    p.height = p.altitude;
    p.hud_mode = HudMode::Gnd;
    let (x, y) = (mx + 150, my - 150);
    p.pod = Some(PodAim { heading: 0x2000, pitch: -0x100, ground: Some((x, y)) });
    p.cmd.designate_at = Some((x, y));
    sim.step(&p, 15);
    p.cmd = Commands::default();
    for _ in 0..30 {
        let mut q = p.clone();
        q.cmd.gun = true;
        sim.step(&q, 15);
    }
    let t = sim.targeting();
    assert_eq!(t.ground, Some(0), "{t:?}");
    let g = sim.objects()[0];
    assert_eq!((g.x, g.y, g.shape), (x, y, 0));
    let z = sim.launch_zone().expect("a launch zone");
    assert!((z.range - 212).abs() <= 3 && z.in_zone(), "{z:?}");
    // Close to the object: the object.
    p.cmd.designate_at = Some((mx + 303, my - 297));
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(o));
    // The same point meant exactly (a SAR picture's cursor): the ground there, the object
    // only when the point is right on it.
    p.cmd.designate_exact = true;
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(0));
    let g = sim.objects()[0];
    assert_eq!((g.x, g.y), (mx + 303, my - 297));
    p.cmd.designate_at = Some((mx + 300, my - 299));
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(o));
}

/// Over a cloud deck the pod sees no ground to designate; the ground map radar's designation
/// sees through it (and takes the new point when one is locked already).
#[test]
fn radar_designates_through_an_overcast() {
    let d = data();
    let mut m = mission(d, 3, 0x1234, 1);
    m.weather = deck(1000, 3000);
    let mut sim = Sim::new(&d.sim, &m);
    let (mx, my) = sandbox(&mut sim, &m);
    let mut p = player_at(mx, my, 6000, 0x2000, 300);
    p.hud_mode = HudMode::Gnd;
    let at = |x, y, radar| Commands {
        designate_at: Some((x, y)),
        designate_exact: true,
        designate_radar: radar,
        ..Default::default()
    };
    let mut lock = |sim: &mut Sim, cmd: Commands| {
        p.cmd = cmd;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        sim.step(&p, 15);
        sim.targeting().ground.map(|g| (sim.objects()[g].x, sim.objects()[g].y))
    };
    assert_eq!(lock(&mut sim, at(mx + 200, my - 200, false)), None);
    assert_eq!(lock(&mut sim, at(mx + 200, my - 200, true)), Some((mx + 200, my - 200)));
    assert_eq!(lock(&mut sim, at(mx + 150, my - 260, false)), Some((mx + 200, my - 200)));
    assert_eq!(lock(&mut sim, at(mx + 150, my - 260, true)), Some((mx + 150, my - 260)));
}

/// The mission's own placed target (object 1 or 2, say a column of T-72s) is locked when the
/// pod designates it, as any other object is, not the plain ground under it.
#[test]
fn pod_designates_the_missions_placed_target() {
    let (mut sim, mx, my, mut p) = helicopter(true, true);
    {
        let ob = &mut sim.objects_mut()[1];
        ob.x = mx + 300;
        ob.y = my - 300;
        ob.flags = 0;
    }
    p.altitude = 500;
    p.height = p.altitude;
    p.hud_mode = HudMode::Gnd;
    p.pod = Some(PodAim { heading: 0x2000, pitch: -0x100, ground: Some((mx + 302, my - 298)) });
    p.cmd.designate_at = Some((mx + 302, my - 298));
    sim.step(&p, 15);
    assert_eq!(sim.targeting().ground, Some(1));
}

/// Slewing the pod moves the launch zone's target with it (the SPI): the Hellfire's, and a
/// Maverick's without a lock; the zone is against the lock again once the pod rests on it.
#[test]
fn launch_zone_follows_the_slewed_pod() {
    let (mut sim, mx, my, mut p) = helicopter(true, true);
    p.altitude = 500;
    p.height = p.altitude;
    p.hud_mode = HudMode::Gnd;
    let pod =
        |x: i32, y: i32| Some(PodAim { heading: 0x2000, pitch: -0x100, ground: Some((x, y)) });
    p.pod = pod(mx + 150, my - 150);
    p.cmd.designate_at = Some((mx + 150, my - 150));
    sim.step(&p, 15);
    p.cmd = Commands::default();
    let z = sim.launch_zone().unwrap();
    assert!(z.at_lock && (z.range - 212).abs() <= 3, "{z:?}");
    p.pod = pod(mx + 300, my - 300);
    sim.step(&p, 15);
    let z = sim.launch_zone().unwrap();
    assert!(!z.at_lock && (z.range - 424).abs() <= 3, "{z:?}");

    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(5, 2)]);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.pod = pod(mx + 200, my - 200);
    sim.step(&p, 15);
    let z = sim.launch_zone().expect("a zone against the pod's point");
    assert!(!z.at_lock && (z.range - 283).abs() <= 3, "{z:?}");
}

/// The AH-1Z's cannon fires where the pod looks, as far as its turret turns; the UH-60 has none.
#[test]
fn turret_gun_follows_the_pod() {
    let round = |pod_heading: u16, gunship: bool| {
        let (mut sim, _, _, mut p) = helicopter(gunship, false);
        p.heading = 0;
        p.pod = Some(PodAim { heading: pod_heading, pitch: -0x800, ground: None });
        p.cmd.gun = true;
        sim.step(&p, 15);
        sim.bullets().0.iter().find(|b| b.x != 0).copied()
    };
    // East and down: the round flies east (x grows), falling.
    let b = round(0x4000, true).expect("a round");
    assert!(b.vx > 0 && b.vy.abs() < b.vx / 50 && b.vz < 0, "{b:?}");
    // Straight behind: the turret stops 110 degrees left (west and a little aft, south).
    let b = round(0x8000, true).expect("a round");
    assert!(b.vx < 0 && b.vy > 0 && b.vy < -b.vx, "{b:?}");
    assert!(round(0x4000, false).is_none(), "the UH-60 has no cannon");
}

/// The AH-1Z's cannon is two weapon entries: slaved to the helmet sight, then to the pod; its
/// turret follows the one it is slaved to.
#[test]
fn gunship_gun_slaved_to_helmet_then_pod() {
    let (mut sim, _, _, mut p) = helicopter(true, false);
    p.heading = 0;
    let space = |sim: &mut Sim, p: &PlayerState| {
        let mut q = p.clone();
        q.cmd.next_bay = true;
        sim.step(&q, 15);
    };
    // Hellfires, then the gun on the helmet, then on the pod, then the Hellfires again.
    assert!(!sim.gun_selected());
    space(&mut sim, &p);
    assert!(sim.gun_selected() && !sim.gun_on_pod());
    space(&mut sim, &p);
    assert!(sim.gun_selected() && sim.gun_on_pod());
    space(&mut sim, &p);
    assert!(!sim.gun_selected() && sim.gun_on_pod(), "the turret stays on the pod");
    space(&mut sim, &p);
    assert!(sim.gun_selected() && !sim.gun_on_pod(), "selected again: on the helmet");
    // The helmet looks east, the pod west.
    p.helmet = Some(PodAim { heading: 0x4000, pitch: -0x400, ground: None });
    p.pod = Some(PodAim { heading: 0xC000, pitch: -0x400, ground: None });
    let fire = |sim: &mut Sim, p: &PlayerState| {
        let mut q = p.clone();
        q.cmd.gun = true;
        sim.step(&q, 15);
        let b = sim.bullets().0.iter().find(|b| b.x != 0).copied().expect("a round");
        q.cmd.gun = false;
        for _ in 0..30 {
            sim.step(&q, 15);
        }
        b
    };
    assert!(fire(&mut sim, &p).vx > 0, "along the helmet");
    space(&mut sim, &p);
    assert!(fire(&mut sim, &p).vx < 0, "along the pod");
    // No helmet sight (an outside view): along the pod.
    space(&mut sim, &p);
    space(&mut sim, &p);
    assert!(!sim.gun_on_pod());
    p.helmet = None;
    assert!(fire(&mut sim, &p).vx < 0);
}

/// The gunship's, and a fixed-wing aircraft's with the HMCS (the F-16's).
#[test]
fn helmet_seeker_locks_in_its_circle() {
    let gunship = SimOptions { helicopter: true, gunship: true, ..Default::default() };
    helmet_seeker_circle(gunship);
    helmet_seeker_circle(SimOptions::default());
}

fn helmet_seeker_circle(opts: SimOptions) {
    let d = data();
    let m = mission(d, 3, 0x1234, 2);
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    // Two An-72s: 3 km north, and 2 km away 30 degrees right of north.
    for (k, (dx, dy)) in [(0, -192), (64, -111)].into_iter().enumerate() {
        let u = &mut sim.flights_mut()[k + 1];
        *u = FlightUnit {
            x: mx + dx,
            y: my + dy,
            alt: 5000,
            spec: 9,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: 3,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(mx, my, 5000, 0, 0);
    p.hud_mode = HudMode::Air;
    let mut look = |sim: &mut Sim, heading: u16| {
        p.helmet = Some(PodAim { heading, pitch: 0, ground: None });
        sim.step(&p, 15);
        sim.targeting()
    };
    // Looking north: the one ahead, the nearer one outside the circle.
    let t = look(&mut sim, 0);
    assert!(sim.helmet_seeker().is_some());
    assert_eq!(t.air, Some(1));
    // Towards the other: the first leaves the circle, the seeker takes the second.
    assert_eq!(look(&mut sim, 0x1555).air, Some(2));
    // Nothing in the circle: no lock.
    let t = look(&mut sim, 0x4000);
    assert_eq!(t.air, None);
    assert!(!t.lock_valid);
    // AIM-120s selected: no helmet seeker.
    sim.set_bay(0, 1, 4);
    look(&mut sim, 0);
    assert!(sim.helmet_seeker().is_none());
}

#[test]
fn helmet_seeker_stops_at_its_gimbals() {
    let d = data();
    let m = mission(d, 3, 0x1234, 2);
    let opts = SimOptions { helicopter: true, gunship: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    // An An-72 3 km off, 70 degrees right of the nose.
    {
        let u = &mut sim.flights_mut()[1];
        *u = FlightUnit {
            x: mx + 180,
            y: my - 66,
            alt: 5000,
            spec: 9,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: 3,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(mx, my, 5000, 0, 0);
    p.hud_mode = HudMode::Air;
    // Looking at it: the seeker stops at its gimbal limit off the nose and sees nothing.
    let heading = (70.0f64 / 360.0 * 65536.0) as u16;
    p.helmet = Some(PodAim { heading, pitch: 0, ground: None });
    sim.step(&p, 15);
    let los = sim.helmet_seeker().expect("seeker");
    assert!((los[1].acos() - SEEKER_GIMBAL).abs() < 1e-3, "{los:?}");
    assert_eq!(sim.targeting().air, None);
}

#[test]
fn helmet_seeker_locks_the_one_it_looks_at() {
    let d = data();
    let m = mission(d, 3, 0x1234, 2);
    let opts = SimOptions { helicopter: true, gunship: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    // An An-72 2.3 km ahead, 4 degrees right, and another 4.7 km straight ahead behind it: both
    // in the circle.
    for (k, (dx, dy)) in [(10, -150), (0, -300)].into_iter().enumerate() {
        let u = &mut sim.flights_mut()[k + 1];
        *u = FlightUnit {
            x: mx + dx,
            y: my + dy,
            alt: 5000,
            spec: 9,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: 3,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(mx, my, 5000, 0, 0);
    p.hud_mode = HudMode::Air;
    p.helmet = Some(PodAim { heading: 0, pitch: 0, ground: None });
    for _ in 0..3 {
        sim.step(&p, 15);
        assert_eq!(sim.targeting().air, Some(2));
    }
}

#[test]
fn helmet_seeker_locks_any_aircraft() {
    let d = data();
    let m = mission(d, 3, 0x1234, 2);
    let opts = SimOptions { helicopter: true, gunship: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    // An aircraft of a type the nearest-target key passes over, 3 km ahead.
    let spec = (0..sim.aircraft_types.len() as i32)
        .find(|&s| sim.friendly_aircraft(s))
        .expect("a friendly type");
    {
        let u = &mut sim.flights_mut()[1];
        *u = FlightUnit {
            x: mx,
            y: my - 192,
            alt: 5000,
            spec,
            flags: 0x43,
            speed: 200,
            timer: 30000,
            wp: 3,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(mx, my, 5000, 0, 0);
    p.hud_mode = HudMode::Air;
    p.helmet = Some(PodAim { heading: 0, pitch: 0, ground: None });
    sim.step(&p, 15);
    assert_eq!(sim.targeting().air, Some(1));
}

/// An HSD lock holds with the AIM-9 selected and the head turned away: the seeker looks at it
/// instead of the helmet sight.
#[test]
fn helmet_seeker_slaved_to_hsd_lock() {
    let d = data();
    let m = mission(d, 3, 0x1234, 2);
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    let (mx, my) = sandbox(&mut sim, &m);
    // An An-72 3 km north.
    let u = &mut sim.flights_mut()[1];
    *u = FlightUnit {
        x: mx,
        y: my - 192,
        alt: 5000,
        spec: 9,
        flags: 0x43,
        speed: 200,
        timer: 30000,
        wp: 3,
        ..Default::default()
    };
    u.wx = u.x << 5;
    u.wy = u.y << 5;
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(mx, my, 5000, 0, 0);
    p.hud_mode = HudMode::Air;
    p.helmet = Some(PodAim { heading: 0x4000, pitch: 0, ground: None });
    p.cmd.lock_unit = Some(1);
    for _ in 0..6 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    let t = sim.targeting();
    assert_eq!(t.air, Some(1));
    assert!(t.lock_valid);
    let los = sim.helmet_seeker().expect("seeker");
    assert!(los[1] > 0.99, "{los:?}");
}

/// The aircraft parked on a carrier's deck (base traffic) stand clear of the player's start.
#[test]
fn carrier_traffic_clear_of_the_player() {
    let d = data();
    let mut checked = 0;
    for theater in 0..d.gdata.theaters.len() {
        let m = mission(d, theater, 0x2468, 1);
        let mut sim = Sim::new(&d.sim, &m);
        let carriers: Vec<usize> = (0..sim.objects().len())
            .filter(|&i| sim.objects()[i].flags & oflags::CARRIER != 0)
            .collect();
        for b in carriers {
            let p = sim.start_state_at(b);
            for _ in 0..4 {
                sim.step(&p, 15);
            }
            let (px, py) = (p.x >> 5, 0x8000 - (p.y >> 5));
            for u in
                sim.flights().iter().filter(|u| u.wp == b as i32 && u.speed == 0 && u.flags != 0)
            {
                let d = (u.x - px).abs().max((u.y - py).abs());
                assert!(
                    d >= 4,
                    "theater {theater} carrier {b}: a parked aircraft {d} map units from the player"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "no carrier traffic checked");
}

/// The HUD picks a Geran ahead for the Sidewinders by itself in AIR mode, also after a ground
/// lock held in GND mode (entering AIR lets go of it).
#[test]
fn sidewinders_pick_a_drone_after_a_ground_lock() {
    let d = data();
    let m = drone_mission(d, 7, 0);
    let w = m.drones.clone().unwrap();
    let mut sim = Sim::new(&d.sim, &m);
    sim.set_training(true);
    let u = sim.flights()[w.first_unit];
    let a = u.heading as u16 as f64 / 65536.0 * std::f64::consts::TAU;
    let (px, py) = (u.x - (a.sin() * 192.0) as i32, u.y + (a.cos() * 192.0) as i32);
    sim.set_bay(0, 0, 4);
    sim.select_bay(0);
    let mut p = player_at(px, py, u.alt as u16 + 500, u.heading as u16, 200);
    // A ground point locked first (the pod, the HSD).
    p.hud_mode = HudMode::Gnd;
    p.cmd.designate_at = Some((px, py - 300));
    sim.step(&p, 15);
    p.cmd = Commands::default();
    sim.step(&p, 15);
    assert!(sim.targeting().ground.is_some());
    p.hud_mode = HudMode::Air;
    for _ in 0..5 {
        sim.step(&p, 15);
    }
    let t = sim.targeting();
    assert_eq!(t.air, Some(w.first_unit));
    assert!(t.lock_valid && t.in_range);
}

/// Patrolling fighters know nothing of a player no radar has seen: over 20 minutes they do
/// not close on a RAH-66 hovering low in enemy territory (they used to steer for its bearing).
#[test]
fn patrols_ignore_an_unseen_player() {
    let d = data();
    let opts = SimOptions { helicopter: true, gunship: true, comanche: true, ..Default::default() };
    let (mut closing, mut n) = (0i64, 0i64);
    for (th, seed) in [(0usize, 0x4321u16), (1, 0x55), (3, 0x1234), (7, 0x22), (9, 0x99)] {
        let m = mission(d, th, seed, 3);
        let mut sim = Sim::with_options(&d.sim, &m, opts.clone());
        let (mx, my) = enemy_cell(&m);
        let p = player_at(mx, my, 60, 0, 0);
        let mut last = vec![None; sim.flights().len()];
        for f in 0..15 * 1200 {
            sim.step(&p, 15);
            assert_eq!(sim.alarm_state().0, 0, "theater {th}: the player was seen");
            if f % 150 != 0 {
                continue;
            }
            for (k, u) in sim.flights().iter().enumerate() {
                let patrol = u.flags & (fflags::EXISTS | fflags::AIRBORNE | fflags::DESTROYED)
                    == fflags::EXISTS | fflags::AIRBORNE
                    && u.mode == 3
                    && u.alt > 1000
                    && !sim.friendly_aircraft(u.spec);
                let r = ((mx - u.x) as f64).hypot((my - u.y) as f64) as i64;
                if let (true, Some(l)) = (patrol, last[k]) {
                    closing += l - r;
                    n += 1;
                }
                last[k] = patrol.then_some(r);
            }
        }
    }
    let mean = closing / n.max(1);
    assert!(n > 500 && mean < 25, "{n} samples, closing {mean} units per 10 s");
}

/// The OH-58D's gun is its machine gun pods: the pod stations are not selectable, the gun is
/// the entry after the missiles with 500 rounds a pod, it fires along the nose, and the model's
/// pylons show what is left on them.
#[test]
fn kiowa_gun_pods_are_its_gun() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts =
        SimOptions { helicopter: true, external_stores: true, kiowa: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    sim.set_loadout(&[(-1, 0), (-1, 0)]);
    assert!(!sim.has_gun(), "no gun without a pod");
    sim.set_loadout(&[(20, 2), (22, 1)]);
    assert!(sim.has_gun());
    assert_eq!(sim.gun_ammo(), GUN_POD_ROUNDS);
    assert_eq!(sim.bays(), (&[(20, 2), (22, 1)][..], 0));
    assert!(!sim.gun_selected());
    assert_eq!(sim.pylon_looks(sim.bays().0), [1, 3]);
    assert_eq!(sim.pylon_looks(&[(20, 1), (21, 0)]), [5, 10]);
    // Space: Hellfires, the gun, the Hellfires again.
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    let mut p = player_at(mx, my, 500, 0, 100);
    for want in [true, false] {
        p.cmd.next_bay = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        assert_eq!(sim.gun_selected(), want);
        assert_eq!(sim.bays().1, 0, "never the pod's station");
    }
    // A pod-only loadout starts on the gun, with both pods' rounds; firing uses them.
    sim.set_loadout(&[(22, 1), (22, 1)]);
    sim.select_bay(0);
    assert!(sim.gun_selected());
    assert_eq!(sim.gun_ammo(), 2 * GUN_POD_ROUNDS);
    p.cmd.trigger = true;
    for _ in 0..15 {
        sim.step(&p, 15);
    }
    assert!(sim.gun_ammo() < 2 * GUN_POD_ROUNDS);
}

/// Store `w` fired level from 5000 ft heading northeast (`external`: off a pylon, else out of
/// the F-117A's bays; from station 0 of `hardpoints`): the frames until its motor lit, how far
/// (wu) it sank below the launch altitude by then, and where it started (wu: east, south, up).
fn motor_lights(
    guided: bool,
    external: bool,
    w: i32,
    hardpoints: &[[f32; 3]],
) -> (u32, f64, [f64; 3]) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts =
        SimOptions { realistic_guidance: guided, external_stores: external, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 2)]);
    sim.set_hardpoints(hardpoints);
    let mut p = player_at(mx, my, 5000, 0x2000, 450);
    p.hud_mode = if w <= 1 { HudMode::Air } else { HudMode::Gnd };
    p.cmd.toggle_bay = !external;
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    sim.step(&p, 15);
    let start = sim.active_projectiles().into_iter().find(|m| m.0 >= 8).expect("fired").1;
    let fine = stealth_sim::ROUND_FINE as f64;
    let at = |m: &Projectile| match m.flight {
        Some(f) => [f.x as f64 / fine, f.y as f64 / fine, f.alt as f64 / fine],
        None => [m.x as f64 * 32.0, m.y as f64 * 32.0, m.alt as f64],
    };
    let launch = at(&start);
    let mut frames = 0;
    p.cmd = Commands::default();
    loop {
        let m = sim.active_projectiles().into_iter().find(|m| m.0 >= 8).expect("flying").1;
        if m.motor_visible() {
            let a = at(&m);
            return (frames, launch[2] - a[2], launch);
        }
        assert!(frames < 60, "no motor");
        sim.step(&p, 15);
        frames += 1;
    }
}

#[test]
fn dropped_missiles_light_their_motors_clear() {
    for guided in [false, true] {
        // The Maverick drops off its pylon for half a second (8 frames, the first the one it
        // was fired in); the AMRAAM and the Sidewinder light theirs on the rail.
        assert_eq!(motor_lights(guided, true, 5, &[]).0, 7, "guided {guided}");
        assert_eq!(motor_lights(guided, true, 1, &[]).0, 0, "guided {guided}");
        assert_eq!(motor_lights(guided, true, 0, &[]).0, 0, "guided {guided}");
        // Everything drops out of the F-117A's bays first, sinking well clear.
        let (frames, sank, _) = motor_lights(guided, false, 1, &[]);
        assert_eq!(frames, 8, "guided {guided}");
        assert!(sank >= 8.0, "guided {guided}: {sank}");
    }
    // Off a station 2 m right of the origin and 1 m under it, not 20 wu under the middle.
    let wu = stealth_sim::WU_METRES;
    let (_, _, a) = motor_lights(true, true, 1, &[]);
    let (_, _, b) = motor_lights(true, true, 1, &[[2.0, 0.0, -1.0]]);
    let side = 2.0 / wu * std::f64::consts::FRAC_1_SQRT_2;
    let want = [side, side, 20.0 - 1.0 / wu];
    for k in 0..3 {
        assert!((b[k] - a[k] - want[k]).abs() < 0.6, "{a:?} -> {b:?}, want {want:?}");
    }
}

/// A Maverick dropped while climbing nose high stays below the flight path (the nose is above
/// it by the angle of attack) until its motor lights, rather than rising over the wing.
#[test]
fn dropped_missiles_fall_below_a_climb() {
    for guided in [false, true] {
        let d = data();
        let m = mission(d, 3, 0x1234, 1);
        let opts =
            SimOptions { realistic_guidance: guided, external_stores: true, ..Default::default() };
        let mut sim = Sim::with_options(&d.sim, &m, opts);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(5, 2)]);
        // 400 kt (675 ft/s) climbing at 5 degrees, the nose 12.7 degrees up.
        let mut p = player_at(mx, my, 5000, 0x2000, 400);
        p.hud_mode = HudMode::Gnd;
        p.pitch = 0x0900;
        p.climb_rate = 59;
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        p.cmd.fire = true;
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let fine = stealth_sim::ROUND_FINE as f64;
        let alt = |m: &Projectile| match m.flight {
            Some(f) => f.alt as f64 / fine,
            None => m.alt as f64,
        };
        let first = sim.active_projectiles().into_iter().find(|m| m.0 >= 8).expect("fired").1;
        let start = alt(&first);
        for frame in 1..=8 {
            sim.step(&p, 15);
            let m = sim.active_projectiles().into_iter().find(|m| m.0 >= 8).expect("flying").1;
            // The flight path's height after this long (frame 0 was the launch frame); classic
            // altitudes are whole feet. Along the nose it would rise 6 ft a frame above it.
            let path = start + 59.0 * frame as f64 / 15.0 + if guided { 0.0 } else { 1.5 };
            assert!(alt(&m) < path, "guided {guided} frame {frame}: {} above {path}", alt(&m));
        }
    }
}

/// A CBU-105 run: an aircraft `alt` ft up at 450 kt heading north in a sandbox, the targeting
/// pod on a point 4 km ahead and 300 m to the right with `units` around it (map offsets from
/// the point), the burst altitude `burst` ft. Returns the simulation and the point after the
/// release press.
fn cbu105_run(
    alt: u16,
    burst: u16,
    units: &[(aaa::GroundKind, i32, i32)],
) -> (Sim, PlayerState, (i32, i32), Vec<SimEvent>) {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(CBU105_WEAPON, 2)]);
    let aim = (mx + 20, my - 256);
    *sim.units_mut() = units
        .iter()
        .map(|&(kind, dx, dy)| aaa::GroundUnit {
            kind,
            x: aim.0 + dx,
            y: aim.1 + dy,
            ..Default::default()
        })
        .collect();
    let mut p = player_at(mx, my, alt, 0, 450);
    p.hud_mode = HudMode::Gnd;
    p.burst_ft = burst;
    p.pod = Some(PodAim { heading: 0, pitch: -0x400, ground: Some(aim) });
    p.cmd.toggle_bay = true;
    let mut events = Vec::new();
    for _ in 0..4 {
        events.extend(sim.step(&p, 15));
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    events.extend(sim.step(&p, 15));
    p.cmd = Commands::default();
    (sim, p, aim, events)
}

/// The CBU-105 is not released below its burst altitude, nor without a marked point.
#[test]
fn cbu105_refuses_release_below_burst_altitude() {
    let (sim, _, _, events) = cbu105_run(1000, 1500, &[]);
    assert!((8..12).all(|s| sim.projectiles()[s].ttl == 0), "released below the burst altitude");
    assert!(events.iter().any(|e| is_msg(e, "Below burst altitude (1,500 ft)")
        || is_msg(e, "Below burst altitude (1500 ft)")));
    let (sim, _, _, _) = cbu105_run(3000, 1500, &[]);
    assert!((8..12).any(|s| sim.projectiles()[s].ttl != 0), "released above it");
    let (sim, _, _, _) = cbu105_run(3000, 500, &[]);
    assert!((8..12).any(|s| sim.projectiles()[s].ttl != 0), "released above a lower one");
}

/// Without a point marked with the pod (or a ground lock) there is nothing to fly to.
#[test]
fn cbu105_needs_a_marked_point() {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(CBU105_WEAPON, 2)]);
    let mut p = player_at(mx, my, 10000, 0, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    let mut events = Vec::new();
    for _ in 0..4 {
        events.extend(sim.step(&p, 15));
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    events.extend(sim.step(&p, 15));
    assert!((8..12).all(|s| sim.projectiles()[s].ttl == 0));
    assert!(events.iter().any(|e| is_msg(e, "No target designated")));
}

/// Released 15,000 ft up, the CBU-105 flies to the point marked at release (the pod looking
/// elsewhere after), opens at its burst altitude and its submunitions settle over the point.
#[test]
fn cbu105_guides_to_the_marked_point() {
    for burst in [500, 1500, 3000] {
        let (mut sim, mut p, aim, _) = cbu105_run(15000, burst, &[]);
        p.pod = Some(PodAim { heading: 0x4000, pitch: -0x400, ground: Some((aim.0 + 300, aim.1)) });
        let mut opened = None;
        let mut settled = None;
        for _ in 0..15 * 120 {
            for e in sim.step(&p, 15) {
                if let SimEvent::SfwDispense { alt, .. } = e {
                    opened = Some(alt as f64 / 256.0);
                }
            }
            let b = &sim.sfw().blus;
            if opened.is_some()
                && b.len() == 10
                && b.iter().all(|b| b.phase != sfw::Phase::Eject && b.phase != sfw::Phase::Chute)
            {
                let n = b.len() as f64;
                let c = b.iter().fold((0.0, 0.0), |a, b| (a.0 + b.p[0] / n, a.1 + b.p[1] / n));
                settled = Some(c);
                break;
            }
        }
        let opened = opened.expect("dispenser opened");
        assert!((opened - burst as f64).abs() < 60.0, "burst {burst}: opened at {opened} ft");
        let (cx, cy) = settled.expect("submunitions came down");
        let (ax, ay) = (aim.0 as f64 * 32.0 + 16.0, aim.1 as f64 * 32.0 + 16.0);
        let off = ((cx - ax).hypot(cy - ay)) / 3.28;
        eprintln!(
            "burst {burst}: pattern centre {off:.0} m off ({:.0}, {:.0} ft)",
            cx - ax,
            cy - ay
        );
        assert!(off < 60.0, "burst {burst}: pattern centre {off:.0} m from the point");
    }
}

/// The skeets fire down at the vehicles under the pattern and destroy most of them; those that
/// find nothing destroy themselves in the air; a vehicle far off is left alone.
#[test]
fn skeets_strike_vehicles_under_the_pattern() {
    use aaa::GroundKind::*;
    let units = [(T90, 0, 0), (Bmp2, 3, 0), (T90, -3, 2), (Bmp2, 0, -3), (T90, 0, 52)];
    let (mut sim, p, _, _) = cbu105_run(15000, 1500, &units);
    let (mut fired, mut bursts, mut killed) = (0, 0, Vec::new());
    for _ in 0..15 * 120 {
        for e in sim.step(&p, 15) {
            match e {
                SimEvent::SkeetFire { .. } => fired += 1,
                SimEvent::SkeetBurst { .. } => bursts += 1,
                SimEvent::AaaDestroyed { unit, by } => {
                    assert_eq!(by, Some(0), "the kill is the pilot's");
                    killed.push(unit);
                }
                _ => {}
            }
        }
        if fired + bursts == 40 {
            break;
        }
    }
    eprintln!("fired {fired}, self-destructed {bursts}, killed {killed:?}");
    assert_eq!(fired + bursts, 40, "every skeet fired or burst");
    assert!(killed.iter().filter(|&&k| k < 4).count() >= 3, "most of the column: {killed:?}");
    assert!(!killed.contains(&4), "the vehicle 800 m off is left alone");
    assert!(sim.sfw().is_empty() || sim.sfw().skeets.is_empty());
}

/// What became of an AI fighter shot at under realistic AI flight.
#[derive(Debug, Default)]
struct Evasion {
    killed: bool,
    /// Height lost (alt units) within the first 6 s after the shot.
    dive: i32,
    /// The fighter's heading off its bearing to the player (BAM), each second.
    off: Vec<i32>,
    /// The most flares and chaff it had in the air at once.
    cartridges: usize,
}

/// Fires air-to-air store `w` (0 AIM-9, 1 AIM-120, 39 AIM-7M) from 5000 ft at a MiG-29 at 6000 ft
/// `range` map units north, coming at the player (or, `tail`, flying away north): what the MiG
/// did, defending itself (`evade`, with flares and chaff: `cms`) or not.
fn evasion_shot(w: i32, range: i32, tail: bool, evade: bool, cms: bool, seed: u32) -> Evasion {
    let d = data();
    let mut m = mission(d, 3, 0x1234, 3);
    m.weather = Weather::default();
    let opts = SimOptions {
        realistic_guidance: true,
        realistic_ai_flight: true,
        seed: Some(seed),
        ..Default::default()
    };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_ai_evasion(evade);
    sim.set_ai_countermeasures(cms);
    sim.set_loadout(&[(w, 2)]);
    // A little different each time.
    let k = seed as i32 % 8;
    let (x, y) = (mx + 8 + range / 12 * k / 8, my - range - range / 24 * k / 8);
    let wp = 6;
    {
        let o = &mut sim.objects_mut()[wp];
        (o.x, o.y) = (x, if tail { y - 0x3000 } else { y + 0x3000 });
    }
    {
        let u = &mut sim.flights_mut()[1];
        *u = FlightUnit {
            x,
            y,
            alt: 6000,
            heading: if tail { 0 } else { 0x8000u16 as i16 as i32 },
            spec: 2,
            flags: 0x43,
            speed: 600,
            timer: 30000,
            wp: wp as i32,
            ..Default::default()
        };
        u.wx = u.x << 5;
        u.wy = u.y << 5;
    }
    let mut p = player_at(mx, my, 5000, 0, 300);
    p.hud_mode = HudMode::Air;
    p.cmd.toggle_bay = true;
    p.cmd.lock_unit = Some(1);
    for _ in 0..6 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    let mut r = Evasion::default();
    let alt0 = sim.flights()[1].alt;
    for f in 0..15 * 90 {
        for e in sim.step(&p, 15) {
            r.killed |= matches!(e, SimEvent::AircraftDestroyed { unit: 1, .. });
        }
        p.cmd = Commands::default();
        let u = sim.flights()[1];
        if f < 15 * 6 {
            r.dive = r.dive.max(alt0 - u.alt);
        }
        r.cartridges = r.cartridges.max(sim.ai_countermeasures().count());
        if f % 15 == 0 {
            let brg = math::bearing(mx - u.x, -(my - u.y));
            r.off.push(math::s16(u.heading - brg));
        }
        if r.killed {
            break;
        }
    }
    r
}

/// Kills of eight shots.
fn evasion_kills(w: i32, range: i32, tail: bool, evade: bool, cms: bool) -> usize {
    (1..9).filter(|&k| evasion_shot(w, range, tail, evade, cms, k).killed).count()
}

/// A Sidewinder fired head-on from 4 km: the MiG breaks into a dive with flares, and gets away
/// more often than one that flies on.
#[test]
fn ai_dives_and_flares_against_a_close_shot() {
    let shots: Vec<_> = (1..9).map(|k| evasion_shot(0, 64 * 4, false, true, true, k)).collect();
    assert!(shots.iter().any(|r| r.dive > 300), "{shots:?}");
    assert!(shots.iter().filter(|r| r.cartridges > 0).count() >= 6, "{shots:?}");
    let evading = shots.iter().filter(|r| r.killed).count();
    let flying_on = evasion_kills(0, 64 * 4, false, false, false);
    assert!(evading < flying_on, "{evading} of 8 evading shot down, {flying_on} flying on");
}

/// An AMRAAM fired head-on from 34 km flies on its launcher's guidance at first: the MiG,
/// warned of it, flies on at the player. Once its seeker comes on (pitbull, ~18 km) the MiG
/// beams it at once, and the missile kills less often than one at a MiG flying on. Fired from
/// inside that range, from behind, it defends at once.
#[test]
fn ai_holds_on_until_an_amraam_goes_pitbull() {
    for seed in 1..4 {
        let r = evasion_shot(1, 64 * 34, false, true, true, seed);
        assert!(r.off.iter().take(8).all(|o| o.abs() < 0x400), "turned early: {:?}", r.off);
        assert!(r.off.iter().skip(8).any(|o| o.abs() > 0x3000), "never beamed: {:?}", r.off);
    }
    let evading = evasion_kills(1, 64 * 34, false, true, true);
    let flying_on = evasion_kills(1, 64 * 34, false, false, false);
    assert!(evading < flying_on, "{evading} of 8 evading shot down, {flying_on} flying on");
    let r = evasion_shot(1, 64 * 14, true, true, true, 1);
    assert!(r.dive > 300, "no defensive dive inside pitbull range: {r:?}");
    let evading = evasion_kills(1, 64 * 14, true, true, true);
    let flying_on = evasion_kills(1, 64 * 14, true, false, false);
    assert!(evading < flying_on, "tail: {evading} of 8 evading shot down, {flying_on} flying on");
}

/// A Sparrow (semi-active: the player's radar guides it all the way) from 20 km: the MiG does
/// not notch it at once, only once it is close, then dives away with chaff, and lives more
/// often than one flying on.
#[test]
fn ai_defends_late_against_a_sparrow() {
    const SPARROW: i32 = 39;
    for seed in 1..4 {
        let r = evasion_shot(SPARROW, 64 * 20, false, true, true, seed);
        assert!(r.off.iter().take(3).all(|o| o.abs() < 0x400), "notched early: {:?}", r.off);
        assert!(r.dive > 300 && r.cartridges > 0, "no defence: {r:?}");
    }
    let evading = evasion_kills(SPARROW, 64 * 20, false, true, true);
    let flying_on = evasion_kills(SPARROW, 64 * 20, false, false, false);
    assert!(evading < flying_on, "{evading} of 8 evading shot down, {flying_on} flying on");
}

/// Realistic AI flight over ten minutes of every theater: the jets fly (and land) as before,
/// none flies into the ground.
#[test]
fn ai_flight_missions_all_theaters() {
    let d = data();
    let mut counts = Vec::new();
    for physics in [false, true] {
        let (mut crashed, mut landed, mut takeoffs, mut flying) = (0, 0, 0, 0);
        for th in 0..9 {
            for (k, opp) in [(0u16, 0u8), (1, 3)] {
                let opts = SimOptions {
                    realistic_guidance: true,
                    realistic_ai_flight: physics,
                    ..Default::default()
                };
                let sim = ten_minute_mission_seen(d, th, k, opp, opts, &mut |e| match e {
                    SimEvent::AircraftCrashed { .. } => crashed += 1,
                    SimEvent::AircraftTakeoff { .. } => takeoffs += 1,
                    SimEvent::Message(t) if en(t).contains("landing") => landed += 1,
                    _ => {}
                });
                flying += sim.flights().iter().filter(|u| u.flags & 3 == 3).count();
            }
        }
        eprintln!(
            "physics {physics}: crashed {crashed} landed {landed} takeoffs {takeoffs} flying {flying}"
        );
        counts.push((crashed, landed, takeoffs));
    }
    let (classic, physics) = (counts[0], counts[1]);
    assert!(physics.0 <= classic.0 + 2, "{physics:?} vs classic {classic:?}");
    assert!(physics.1 * 4 >= classic.1 * 3, "{physics:?} vs classic {classic:?}");
}

/// An An-72 3 km ahead in AIR: classic avionics lock it by themselves, realistic ones only on
/// a 'B' press.
#[test]
fn realistic_avionics_lock_only_on_request() {
    let d = data();
    for modern in [false, true] {
        let m = mission(d, 3, 0x1234, 2);
        let mut sim = Sim::new(&d.sim, &m);
        let (mx, my) = sandbox(&mut sim, &m);
        {
            let u = &mut sim.flights_mut()[1];
            *u = FlightUnit {
                x: mx,
                y: my - 192,
                alt: 5000,
                spec: 9,
                flags: 0x43,
                speed: 200,
                timer: 30000,
                wp: 3,
                ..Default::default()
            };
            u.wx = u.x << 5;
            u.wy = u.y << 5;
        }
        let mut p = player_at(mx, my, 5000, 0, 0);
        p.hud_mode = HudMode::Air;
        p.mode_weapons = modern;
        for _ in 0..3 {
            sim.step(&p, 15);
        }
        assert_eq!(sim.targeting().air, (!modern).then_some(1), "modern {modern}");
        let mut q = p.clone();
        q.cmd.next_target = true;
        sim.step(&q, 15);
        sim.step(&p, 15);
        assert_eq!(sim.targeting().air, Some(1), "'B' locks it (modern {modern})");
    }
}

/// The cargo jet's mission (`stealth_mission::airlift`): the pallets released over the drop
/// zone are delivered (the primary), the stop on the delivery airfield's runway unloads the
/// cargo (the secondary) and ends the flight safely; no cannon.
#[test]
fn cargo_jet_drops_and_delivers() {
    let d = data();
    let s = MissionSettings {
        theater: 3,
        roe: 2,
        kind: MissionKind::Strike,
        land_bases: true,
        ..Default::default()
    };
    let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(0x2345)).unwrap();
    stealth_mission::airlift::for_transport(&mut m, &d.gdata);
    let opts = SimOptions { galaxy: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    assert!(!sim.has_gun());
    sim.set_training(true);
    let zone = sim.objects()[m.primary.object_index as usize];
    sim.set_bay(0, 18, 4);
    sim.select_bay(0);
    let mut p = player_at(zone.x, zone.y + 10, 1000, 0, 150);
    // Realistic avionics with the HUD in NAV: the pallets go in any mode.
    p.mode_weapons = true;
    // With the ramp up nothing goes.
    p.cmd.fire = true;
    let ev = sim.step(&p, 15);
    assert!(ev.iter().any(|e| is_msg(e, "Ramp closed")), "{ev:?}");
    p.cmd = Commands::default();
    // The ramp goes down in its own time.
    p.cmd.toggle_bay = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    assert!(sim.ramp().1, "on its way down");
    for _ in 0..15 * 4 {
        sim.step(&p, 15);
    }
    let (half, _) = sim.ramp();
    assert!(half > 0.3 && half < 0.7 && !sim.bay_doors_open(), "ramp {half}");
    for _ in 0..15 * 5 {
        sim.step(&p, 15);
    }
    assert_eq!(sim.ramp(), (1.0, false));
    assert!(sim.bay_doors_open());
    p.cmd.fire = true;
    let mut dropped = false;
    for _ in 0..15 * 30 {
        for e in sim.step(&p, 15) {
            dropped |= is_msg(&e, "Equipment Delivered");
        }
        p.cmd = Commands::default();
    }
    assert!(dropped, "the pallets missed the drop zone");
    assert!(sim.objectives().primary_done);
    // Stopped on the delivery airfield's runway.
    let dest = sim.objects()[m.secondary.object_index as usize];
    let mut p = player_at(dest.x, dest.y, 0, 0, 0);
    (p.on_ground, p.gear_up, p.altitude, p.height) = (true, false, 0, 0);
    let mut delivered = false;
    for _ in 0..15 * 10 {
        for e in sim.step(&p, 15) {
            delivered |= is_msg(&e, "Cargo delivered");
        }
    }
    assert!(delivered, "no delivery at {}", m.secondary.place_name);
    assert!(sim.objectives().secondary_done);
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(0));
}

/// Cargo jet airlifts (`stealth_mission::airlift`) in every theater, flown straight to the
/// drop zone at 8000 ft: a routine one behind the lines meets no enemy aircraft and takes no
/// hits; a front-line one takes two friendly fighters along, which take off after the player
/// and stay with him, and getting hit on the way is the exception.
#[test]
fn cargo_jet_airlifts_are_quiet_or_escorted() {
    use stealth_sim::fflags;
    let d = data();
    let (mut quiet, mut front, mut hit, mut escorted, mut checks) = (0, 0, 0, 0, 0);
    for theater in 0..10 {
        for seed in 0..4u16 {
            let s = MissionSettings {
                theater,
                roe: 2,
                kind: MissionKind::Strike,
                land_bases: true,
                ..Default::default()
            };
            let Ok(mut m) = stealth_mission::generate(&d.gdata, &s, Seed::Srand(seed * 977 + 5))
            else {
                continue;
            };
            stealth_mission::airlift::for_transport(&mut m, &d.gdata);
            let name = format!("{} {seed}", m.theater_name);
            let opts = SimOptions { galaxy: true, ..Default::default() };
            let mut sim = Sim::with_options(&d.sim, &m, opts);
            let (tx, ty) = (m.takeoff.position.x, m.takeoff.position.y);
            let (zx, zy) = (m.primary.position.x, m.primary.position.y);
            // On the runway for half a minute, then along the route at 300 kt (10 map units a
            // second).
            let mut p = player_at(tx, ty, 0, 0, 0);
            (p.on_ground, p.gear_up, p.altitude, p.height) = (true, false, 0, 0);
            for _ in 0..15 * 30 {
                sim.step(&p, 15);
            }
            let leg = (((zx - tx) as f64).powi(2) + ((zy - ty) as f64).powi(2)).sqrt();
            let secs = (leg / 10.0) as usize;
            let (mut hostile, mut hits) = (0, 0);
            for k in 0..secs * 15 {
                let f = k as f64 / (secs * 15) as f64;
                let x = tx + ((zx - tx) as f64 * f) as i32;
                let y = ty + ((zy - ty) as f64 * f) as i32;
                for e in sim.step(&player_at(x, y, 8000, 0, 300), 15) {
                    hits += matches!(e, SimEvent::PlayerHit { .. }) as usize;
                }
                if k % 15 != 0 {
                    continue;
                }
                let up = |u: &FlightUnit| {
                    u.flags & fflags::AIRBORNE != 0 && u.flags & fflags::DESTROYED == 0
                };
                let near = |u: &FlightUnit, km: i32| {
                    up(u) && (u.x - x).pow(2) + (u.y - y).pow(2) < (km * 64).pow(2)
                };
                let fl = sim.flights();
                // Not counting the Ukraine drone war's attack drones (type 29), which leave
                // aircraft alone.
                hostile += (0..fl.len())
                    .filter(|&i| near(&fl[i], 30) && !sim.friendly_unit(i, fl[i].spec))
                    .filter(|&i| fl[i].spec != 29)
                    .count();
                if !m.quiet && k > 15 * 120 {
                    let escort = |i: usize| sim.campaign_flight(i).is_some_and(|f| f.blue);
                    checks += 1;
                    escorted += (0..fl.len()).any(|i| escort(i) && near(&fl[i], 16)) as usize;
                }
            }
            println!(
                "{name}: quiet {} leg {:.0} km, enemy aircraft sighted {hostile}, hits {hits}",
                m.quiet,
                leg / 64.0
            );
            if m.quiet {
                assert_eq!(hostile, 0, "{name}: enemy aircraft on a quiet airlift");
                assert_eq!(hits, 0, "{name}: hit on a quiet airlift");
                quiet += 1;
            } else {
                front += 1;
                hit += (hits > 0) as usize;
            }
        }
    }
    println!("{quiet} quiet, {front} front-line ({hit} hit), escorted {escorted}/{checks}");
    assert!(quiet >= 15 && front >= 15, "quiet {quiet} front {front}");
    assert!(escorted * 10 >= checks * 9, "escorted {escorted}/{checks}");
    assert!(hit * 4 <= front, "{hit} of {front} front-line airlifts hit");
}

/// A SLAM-ER run: an F/A-18E-like jet 20,000 ft up heading north in a sandbox, the mission's
/// primary target moved `north` map units ahead of it, `rounds` SLAM-ERs on a pylon, channel 0
/// programmed `prog`. Returns the simulation, the input and the target's map point after the
/// launch press.
fn slam_run(
    north: i32,
    rounds: i32,
    prog: slam::SlamProgram,
) -> (Sim, PlayerState, (i32, i32), Vec<SimEvent>) {
    let d = data();
    let (m, mut sim) =
        aaa_mission_with(d, SimOptions { external_stores: true, ..Default::default() });
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(SLAMER_WEAPON, rounds)]);
    sim.units_mut().clear();
    let target = (mx + 10, my - north);
    let k = sim.target_slots()[0].object as usize;
    {
        let o = &mut sim.objects_mut()[k];
        o.x = target.0;
        o.y = target.1;
    }
    let mut p = player_at(mx, my, 20000, 0, 450);
    p.hud_mode = HudMode::Gnd;
    p.slam = Some(slam::SlamInput { sel: 0, prog: [prog; 4], steer: (0, 0) });
    let mut events = Vec::new();
    for _ in 0..4 {
        events.extend(sim.step(&p, 15));
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    events.extend(sim.step(&p, 15));
    p.cmd = Commands::default();
    (sim, p, target, events)
}

/// Fired at the primary target, the SLAM-ER descends to its cruise altitude, stays level, turns
/// its seeker on at the programmed range and, left alone, snaps onto the target and hits it.
#[test]
fn slam_er_cruises_to_its_target_and_snaps_onto_it() {
    let prog = slam::SlamProgram { flt: 0, seeker_nm: 3, target: 0 };
    let (mut sim, p, target, _) = slam_run(4000, 1, prog);
    let fine = ROUND_FINE as f64;
    let (tx, ty) = (target.0 as f64 * 32.0 + 16.0, target.1 as f64 * 32.0 + 16.0);
    let mut low = f64::MAX;
    let mut active_at = None;
    let mut hit = None;
    for _ in 0..15 * 400 {
        let ev = sim.step(&p, 15);
        let Some((_, m)) = sim.slam_rounds().into_iter().next() else {
            hit = ev.iter().find_map(|e| match *e {
                SimEvent::Explosion { x, y, kind: 0x10, .. } => Some((x, y)),
                _ => None,
            });
            break;
        };
        assert_eq!(m.roll, 0, "always level");
        let f = m.flight.unwrap();
        let (x, y, alt) = (f.x as f64 / fine, f.y as f64 / fine, f.alt as f64 / fine);
        let g = m.slam.unwrap();
        if g.active && active_at.is_none() {
            active_at = Some((x - tx).hypot(y - ty));
        }
        if !g.active {
            low = low.min(alt);
        }
    }
    assert!((450.0..800.0).contains(&low), "cruised down to {low}");
    let seeker = 3.0 * 1852.0 / WU_METRES;
    let at = active_at.expect("seeker came on");
    assert!((at - seeker).abs() < 1000.0, "seeker on {at} wu out, want {seeker}");
    let (x, y) = hit.expect("hit the ground with a blast");
    assert!((x - target.0).abs() <= 2 && (y - target.1).abs() <= 2, "{x},{y} vs {target:?}");
}

/// The pilot's slew turns the missile once its seeker is on: right turns it east.
#[test]
fn slam_er_follows_the_slew() {
    let prog = slam::SlamProgram { flt: 1, seeker_nm: 10, target: 0 };
    let (mut sim, mut p, _, _) = slam_run(1500, 1, prog);
    let heading = |sim: &Sim| sim.slam_rounds()[0].1.heading as u16;
    for _ in 0..15 * 400 {
        sim.step(&p, 15);
        if sim.slam_rounds()[0].1.slam.unwrap().active {
            break;
        }
    }
    let before = heading(&sim);
    p.slam.as_mut().unwrap().steer = (127, 0);
    for _ in 0..30 {
        sim.step(&p, 15);
    }
    let turned = heading(&sim).wrapping_sub(before) as i16;
    // 10 degrees/s for 2 s: about 20 degrees (3640 BAM).
    assert!((3000..4300).contains(&turned), "turned {turned} BAM");
    assert_eq!(sim.slam_rounds()[0].1.roll, 0);
}

/// Four in flight take all the channels: a fifth stays on its pylon.
#[test]
fn slam_er_four_channels_at_most() {
    let prog = slam::SlamProgram::default();
    let (mut sim, mut p, _, _) = slam_run(1500, 5, prog);
    let mut events = Vec::new();
    for _ in 0..4 {
        for _ in 0..6 {
            events.extend(sim.step(&p, 15));
        }
        p.cmd.fire = true;
        events.extend(sim.step(&p, 15));
        p.cmd = Commands::default();
    }
    let rounds = sim.slam_rounds();
    assert_eq!(rounds.len(), 4);
    let mut chans: Vec<u8> = rounds.iter().map(|r| r.1.slam.unwrap().ch).collect();
    chans.sort();
    assert_eq!(chans, [0, 1, 2, 3]);
    assert!(events.iter().any(|e| is_msg(e, "All SLAM-ER channels in use")));
}

/// A stand-off weapon run: the jet `alt` ft up heading north at 450 kt in a sandbox, the
/// mission's primary target moved `north` map units ahead, `rounds` of `weapon` on a pylon and
/// an SA-2 site at index 3 `site` map units north of the jet (None: no site). Returns the
/// simulation, the input, the target's map point and the events of the launch press.
fn standoff_run(
    weapon: i32,
    north: i32,
    alt: u16,
    site: Option<i32>,
) -> (Sim, PlayerState, (i32, i32), Vec<SimEvent>) {
    standoff_run_after(weapon, north, alt, site, 4)
}

/// `standoff_run`, released after `warm` frames (a different roll of the dice).
fn standoff_run_after(
    weapon: i32,
    north: i32,
    alt: u16,
    site: Option<i32>,
    warm: usize,
) -> (Sim, PlayerState, (i32, i32), Vec<SimEvent>) {
    let d = data();
    let (m, mut sim) =
        aaa_mission_with(d, SimOptions { external_stores: true, ..Default::default() });
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(weapon, 2)]);
    sim.units_mut().clear();
    if let Some(n) = site {
        place_site(&mut sim, 3, 1, mx + 4, my - n);
    }
    let target = (mx + 10, my - north);
    let k = sim.target_slots()[0].object as usize;
    {
        let o = &mut sim.objects_mut()[k];
        o.x = target.0;
        o.y = target.1;
    }
    let mut p = player_at(mx, my, alt, 0, 450);
    p.hud_mode = HudMode::Gnd;
    let mut events = Vec::new();
    for _ in 0..warm {
        events.extend(sim.step(&p, 15));
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    events.extend(sim.step(&p, 15));
    p.cmd = Commands::default();
    (sim, p, target, events)
}

/// Released high within its reach, the JSOW glides (no motor: it only slows and sinks), dives
/// onto the primary target and hits it.
#[test]
fn jsow_glides_onto_its_target() {
    let (mut sim, p, target, _) = standoff_run(JSOW_WEAPON, 2500, 25000, None);
    assert_eq!(sim.standoff_rounds().len(), 1, "released");
    let (lo, hi) = sim.launch_zone().map(|z| z.zone.unwrap()).unwrap_or((0, 0));
    assert!(hi == 0 || hi > 2400, "zone {lo}..{hi}");
    let fine = ROUND_FINE as f64;
    let mut hit = None;
    let mut top = f64::MAX;
    for _ in 0..15 * 600 {
        let ev = sim.step(&p, 15);
        let Some((_, m)) = sim.standoff_rounds().into_iter().next() else {
            hit = ev.iter().find_map(|e| match *e {
                SimEvent::Explosion { x, y, kind: 0x10, .. } => Some((x, y)),
                _ => None,
            });
            break;
        };
        // Never gains energy (height and speed): it has no motor.
        let f = m.flight.unwrap();
        let v = [f.vx, f.vy, f.vz].map(|c| c as f64 / fine);
        let speed2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        let energy = f.alt as f64 / fine + speed2 / (2.0 * 32.174);
        assert!(energy <= top + 5.0, "energy {energy} up from {top}");
        top = energy;
    }
    let (x, y) = hit.expect("hit the ground with a blast");
    assert!((x - target.0).abs() <= 3 && (y - target.1).abs() <= 3, "{x},{y} vs {target:?}");
}

/// Released low within its motor's reach (some 9 km at 1,500 ft), the Hammer speeds up on its
/// motor first, then glides and dives onto the primary target and hits it.
#[test]
fn hammer_flies_onto_its_target() {
    let (mut sim, p, target, _) = standoff_run(HAMMER_WEAPON, 600, 1500, None);
    assert_eq!(sim.standoff_rounds().len(), 1, "released");
    let fine = ROUND_FINE as f64;
    let (mut hit, mut first, mut fastest) = (None, None, 0.0f64);
    for _ in 0..15 * 200 {
        let ev = sim.step(&p, 15);
        let Some((_, m)) = sim.standoff_rounds().into_iter().next() else {
            hit = ev.iter().find_map(|e| match *e {
                SimEvent::Explosion { x, y, kind: 0x10, .. } => Some((x, y)),
                _ => None,
            });
            break;
        };
        let f = m.flight.unwrap();
        let speed =
            [f.vx, f.vy, f.vz].map(|c| c as f64 / fine).iter().map(|c| c * c).sum::<f64>().sqrt();
        first.get_or_insert(speed);
        fastest = fastest.max(speed);
    }
    assert!(fastest > first.unwrap() + 200.0, "its motor speeds it up: {first:?} -> {fastest}");
    let (x, y) = hit.expect("hit the ground with a blast");
    assert!((x - target.0).abs() <= 3 && (y - target.1).abs() <= 3, "{x},{y} vs {target:?}");
}

/// Beyond its reach from low down (some 23 km at 1,500 ft) the Hammer stays on its pylon.
#[test]
fn hammer_out_of_reach_stays_on_its_pylon() {
    let (sim, _, _, ev) = standoff_run(HAMMER_WEAPON, 1500, 1500, None);
    assert!(sim.standoff_rounds().is_empty());
    assert!(ev.iter().any(|e| is_msg(e, "AASM: target out of range")), "{ev:?}");
}

/// Too far for its glide from low down, the JSOW stays on its pylon.
#[test]
fn jsow_out_of_reach_stays_on_its_pylon() {
    let (sim, _, _, ev) = standoff_run(JSOW_WEAPON, 3000, 1500, None);
    assert!(sim.standoff_rounds().is_empty());
    assert!(ev.iter().any(|e| is_msg(e, "JSOW: target out of range")), "{ev:?}");
}

/// A MALD flown over an SA-2 site draws its missiles: the site fires at it (not at the jet far
/// behind) and in time knocks it down.
#[test]
fn sites_fire_at_a_mald_and_shoot_it_down() {
    let (mut sim, mut p, _, _) = standoff_run(MALD_WEAPON, 6000, 20000, Some(1600));
    assert_eq!(sim.standoff_rounds().len(), 1, "released");
    // The jet turns back south, away from the site.
    p.heading = 0x8000;
    let mut at_mald = 0;
    let mut down = false;
    for _ in 0..15 * 400 {
        for e in sim.step(&p, 15) {
            match e {
                SimEvent::MissileLaunched { slot, launcher: Launcher::Site(3), .. } => {
                    assert!(sim.projectiles()[slot].intercept.is_some(), "fired at the jet");
                    at_mald += 1;
                }
                SimEvent::WeaponShotDown { spec, .. } => {
                    assert_eq!(spec, MALD_SPEC);
                    down = true;
                }
                _ => {}
            }
        }
        if down {
            break;
        }
    }
    assert!(at_mald > 0, "the site never fired at the MALD");
    assert!(down, "{at_mald} missiles, MALD still flying");
}

/// A JSOW gliding past an SA-2 site close in is fired at and can be shot down.
#[test]
fn sites_shoot_down_some_jsows() {
    let mut downed = 0;
    let mut fired = 0;
    for k in 0..8 {
        let (mut sim, mut p, _, _) =
            standoff_run_after(JSOW_WEAPON, 2400, 25000, Some(1700 + k as i32 * 60), 4 + k * 7);
        p.heading = 0x8000;
        for _ in 0..15 * 300 {
            for e in sim.step(&p, 15) {
                match e {
                    SimEvent::MissileLaunched { launcher: Launcher::Site(3), .. } => fired += 1,
                    SimEvent::WeaponShotDown { .. } => downed += 1,
                    _ => {}
                }
            }
            if sim.standoff_rounds().is_empty() {
                break;
            }
        }
    }
    println!("{fired} missiles at JSOWs, {downed} of 8 shot down");
    assert!(fired > 0 && downed > 0, "{fired} fired, {downed} down");
}

/// A Maverick fired from 3000 ft at a target `range` map units northeast with a Tor (SA-15)
/// site at index 3 beside it: the Tor's missiles fired at the Maverick and whether it was shot
/// down.
fn maverick_at_a_tor(range: i32) -> (usize, bool) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(5, 2)]);
    let t = 5;
    let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
    {
        let o = &mut sim.objects_mut()[t];
        o.x = mx + diag;
        o.y = my - diag;
        o.flags = 0;
    }
    place_site(&mut sim, 3, 26, mx + diag + 12, my - diag + 6);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    p.cmd.lock_object = Some(t as u16);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    let locked = (0..96).map(|k| -k * 64).any(|pitch| {
        p.pitch = pitch as i16;
        let angle = pitch as f64 * std::f64::consts::TAU / 65536.0;
        p.climb_rate = (450.0 * 27.0 / 16.0 * angle.sin()).round() as i32;
        sim.step(&p, 15);
        sim.targeting().lock_valid
    });
    assert!(locked, "no lock from {range}");
    p.cmd.fire = true;
    let (mut fired, mut down) = (0, false);
    for _ in 0..15 * 60 {
        for e in sim.step(&p, 15) {
            match e {
                SimEvent::MissileLaunched { slot, launcher: Launcher::Site(3), .. }
                    if sim.projectiles()[slot].intercept.is_some() =>
                {
                    fired += 1
                }
                SimEvent::WeaponShotDown { spec, .. } => {
                    assert_eq!(spec, 27, "the Maverick");
                    down = true;
                }
                _ => {}
            }
        }
        p.cmd = Commands::default();
    }
    (fired, down)
}

/// The Tor defends against missiles: it fires at Mavericks coming its way and shoots some down.
#[test]
fn tor_shoots_down_some_mavericks() {
    let shots: Vec<_> = (0..6).map(|k| maverick_at_a_tor(180 + k * 25)).collect();
    println!("{shots:?}");
    let fired = shots.iter().filter(|s| s.0 > 0).count();
    let down = shots.iter().filter(|s| s.1).count();
    assert!(fired >= 4 && down > 0, "{shots:?}");
}

/// An SA-2 site does not shoot at missiles: only the Tor does.
#[test]
fn other_sites_let_mavericks_through() {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(5, 2)]);
    let t = 5;
    {
        let o = &mut sim.objects_mut()[t];
        o.x = mx + 150;
        o.y = my - 150;
        o.flags = 0;
    }
    place_site(&mut sim, 3, 1, mx + 162, my - 144);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    p.cmd.lock_object = Some(t as u16);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    assert!((0..96).map(|k| -k * 64).any(|pitch| {
        p.pitch = pitch as i16;
        let angle = pitch as f64 * std::f64::consts::TAU / 65536.0;
        p.climb_rate = (450.0 * 27.0 / 16.0 * angle.sin()).round() as i32;
        sim.step(&p, 15);
        sim.targeting().lock_valid
    }));
    p.cmd.fire = true;
    for _ in 0..15 * 60 {
        for e in sim.step(&p, 15) {
            if let SimEvent::MissileLaunched { slot, .. } = e {
                assert!(
                    sim.projectiles()[slot].intercept.is_none(),
                    "an SA-2 fired at the Maverick"
                );
            }
        }
        p.cmd = Commands::default();
    }
}

/// A paratroop drop: the C-5 at `ft` over a sandbox at 130 kt heading north, its ramp down, two
/// sticks aboard, the mission's primary target moved `north` map units ahead as the drop zone.
/// Returns the simulation, the input, the drop zone and the events of the green light.
fn para_run(ft: u16, north: i32) -> (Sim, PlayerState, (i32, i32), Vec<SimEvent>) {
    let d = data();
    let (m, mut sim) = aaa_mission_with(d, SimOptions { galaxy: true, ..Default::default() });
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(paradrop::PARA_WEAPON, 2)]);
    sim.units_mut().clear();
    let dz = (mx, my - north);
    let k = sim.target_slots()[0].object as usize;
    {
        let o = &mut sim.objects_mut()[k];
        o.x = dz.0;
        o.y = dz.1;
    }
    let id = sim.active_pilot();
    sim.set_pilot_target(id, Some((paradrop::PARA_MISSION, k)));
    let mut p = player_at(mx, my, ft, 0, 130);
    p.cmd.toggle_bay = true;
    for _ in 0..15 * 12 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    let ev = sim.step(&p, 15);
    p.cmd = Commands::default();
    (sim, p, dz, ev)
}

/// Over the drop zone, inside the limits: the stick jumps, the chutes open, they come down in
/// the zone and take it.
#[test]
fn paratroopers_dropped_on_the_zone_take_it() {
    let (mut sim, p, _, ev) = para_run(1000, 0);
    assert!(ev.iter().any(|e| is_msg(e, "Green light: go, go, go!")), "{ev:?}");
    let mut done = false;
    let mut opened = false;
    for _ in 0..15 * 240 {
        for e in sim.step(&p, 15) {
            done |= matches!(e, SimEvent::ObjectiveDone { primary: true });
        }
        opened |= sim.paradrop().jumpers.iter().any(|j| j.open() && j.landed.is_none());
        if done {
            break;
        }
    }
    assert!(opened, "no chute opened");
    assert_eq!(sim.paradrop().jumpers.len(), paradrop::STICK_C5 as usize);
    assert!(
        done,
        "zone not taken: {:?}",
        sim.paradrop().jumpers.iter().filter(|j| j.landed.is_some()).count()
    );
}

/// Too high: the stick stays aboard.
#[test]
fn paratroopers_stay_aboard_outside_the_limits() {
    let (sim, _, _, ev) = para_run(3000, 0);
    assert!(
        ev.iter().any(|e| is_msg(e, "Jump limits: 500 to 1500 ft over the ground, below 150 kt")),
        "{ev:?}"
    );
    assert!(sim.paradrop().jumpers.is_empty());
}

/// The CH-47's stick: its paratroopers are selected (not a gun), and jump in NAV mode too.
#[test]
fn the_chinook_drops_its_stick() {
    let d = data();
    let opts = SimOptions { helicopter: true, chinook: true, ..Default::default() };
    let (m, mut sim) = aaa_mission_with(d, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_loadout(&[(paradrop::PARA_WEAPON, 1)]);
    sim.select_bay(0);
    assert!(!sim.gun_selected());
    let mut p = player_at(mx, my, 1000, 0, 110);
    p.mode_weapons = true;
    sim.step(&p, 15);
    p.cmd.fire = true;
    let ev = sim.step(&p, 15);
    assert!(ev.iter().any(|e| is_msg(e, "Green light: go, go, go!")), "{ev:?}");
    p.cmd = Commands::default();
    for _ in 0..15 * 30 {
        sim.step(&p, 15);
    }
    assert_eq!(sim.paradrop().jumpers.len(), paradrop::STICK_CH47 as usize);
}

/// A Growler with its three pods 19 km from an SA-2: with its transmitters off the site finds
/// it and fires; jamming the site, it does not (it sees the Growler only inside its
/// burn-through range), though the Growler's noise raises its EMV.
#[test]
fn a_growler_jamming_a_site_keeps_it_blind() {
    let run = |jam: bool| {
        let d = data();
        let m = mission(d, 3, 0x1234, 1);
        let opts =
            SimOptions { external_stores: true, hornet: true, growler: true, ..Default::default() };
        let mut sim = Sim::with_options(&d.sim, &m, opts);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_loadout(&[
            (jamming::ALQ99_WEAPON, 1),
            (jamming::ALQ99_WEAPON, 1),
            (jamming::ALQ99_WEAPON, 1),
        ]);
        place_site(&mut sim, 3, 1, mx, my - 1200);
        let mut p = player_at(mx, my, 6000, 0x4000, 200);
        p.jam = Some(jamming::JamInput {
            on: jam,
            pods: [Some(jamming::JamTarget::Site(3)), None, None],
        });
        let mut launched = false;
        for _ in 0..15 * 120 {
            for e in sim.step(&p, 15) {
                launched |=
                    matches!(e, SimEvent::MissileLaunched { launcher: Launcher::Site(3), .. });
            }
        }
        (launched, sim.emv(), sim.site_jammed(3))
    };
    let (open, quiet_emv, _) = run(false);
    let (jammed, loud_emv, on) = run(true);
    assert!(open, "the site never fired at the Growler with its pods off");
    assert!(on && !jammed, "the jammed site fired");
    assert!(loud_emv > quiet_emv, "emv {quiet_emv} -> {loud_emv}");
}

/// One step of a JP233 run: the aircraft flies on north at its speed (the test's input does
/// not move it by itself).
fn jp233_step(sim: &mut Sim, p: &mut PlayerState) -> Vec<SimEvent> {
    let ev = sim.step(p, 15);
    p.y += (p.velocity as i32 / 16) / 15;
    ev
}

/// A JP233 run: the Tornado `alt` ft up at 450 kt heading north over a sandbox, both
/// dispensers loaded, `units` placed ahead (map offsets from the aircraft), the fire button
/// pressed `presses` times. Returns the simulation, the input and the events of the presses.
fn jp233_run(
    alt: u16,
    units: &[(aaa::GroundKind, i32, i32)],
    presses: usize,
) -> (Sim, PlayerState, (i32, i32), Vec<SimEvent>) {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(jp233::JP233_WEAPON, 1), (jp233::JP233_WEAPON, 1)]);
    *sim.units_mut() = units
        .iter()
        .map(|&(kind, dx, dy)| aaa::GroundUnit {
            kind,
            x: mx + dx,
            y: my + dy,
            ..Default::default()
        })
        .collect();
    let mut p = player_at(mx, my, alt, 0, 450);
    p.hud_mode = HudMode::Gnd;
    jp233_step(&mut sim, &mut p);
    let mut events = Vec::new();
    for _ in 0..presses {
        p.cmd.fire = true;
        events.extend(jp233_step(&mut sim, &mut p));
        p.cmd = Commands::default();
        for _ in 0..5 {
            events.extend(jp233_step(&mut sim, &mut p));
        }
    }
    (sim, p, (mx, my), events)
}

/// Low over a column of vehicles: both dispensers lay their bomblets and mines along the
/// strip behind the aircraft, the vehicles under it are destroyed, mines are left lying, and
/// the empty dispensers are let go.
#[test]
fn jp233_lays_its_strip_over_a_column() {
    use aaa::GroundKind;
    // A column along the track some 200 to 700 m ahead (a map unit is 15.6 m).
    let column: Vec<_> = (0..8)
        .map(|k| (if k % 2 == 0 { GroundKind::Bmp2 } else { GroundKind::T90 }, 0, -13 - 4 * k))
        .collect();
    let (mut sim, mut p, _, ev) = jp233_run(200, &column, 2);
    assert!(ev.iter().any(|e| is_msg(e, "JP233 dispensing")), "{ev:?}");
    assert_eq!(sim.jp233().runs.len(), 2, "both dispensers at work");
    let mut most = 0;
    let mut craters = 0;
    let mut mine_bursts = 0;
    for _ in 0..15 * 20 {
        for e in jp233_step(&mut sim, &mut p) {
            if let SimEvent::Jp233Burst { crater, .. } = e {
                if crater { craters += 1 } else { mine_bursts += 1 }
            }
        }
        most = most.max(sim.jp233().bomblets.len());
    }
    assert!(sim.jp233().runs.is_empty());
    assert!(sim.jp233().bomblets.is_empty(), "all down");
    assert!(most > 100, "{most} in the air at once");
    assert_eq!(craters, 2 * jp233::CRATERING as usize);
    assert!(
        sim.jp233().mines.len() + mine_bursts >= 2 * jp233::MINES as usize - 2,
        "{} lying, {mine_bursts} gone off",
        sim.jp233().mines.len()
    );
    assert!(sim.bays().0.iter().all(|b| b.1 == 0), "dispensers let go: {:?}", sim.bays().0);
    let dead = sim.units().iter().filter(|u| u.destroyed).count();
    assert!(dead >= 4, "{dead} of 8 destroyed");
}

/// The mines wait: a vehicle driving into the minefield later sets one off.
#[test]
fn jp233_mines_wait_for_vehicles() {
    use aaa::GroundKind;
    let (mut sim, p, (mx, my), _) = jp233_run(200, &[], 1);
    for _ in 0..15 * 10 {
        sim.step(&p, 15);
    }
    let lying = sim.jp233().mines.len();
    assert!(lying > 20, "{lying} mines lying");
    // A truck parked on a mine.
    let m = sim.jp233().mines[lying / 2];
    let (e, n) = (m.p[0] as f64, m.p[1] as f64);
    let at = ((e / aaa::M_PER_MAP).round() as i32, 0x8000 - (n / aaa::M_PER_MAP).round() as i32);
    assert!((at.0 - mx).abs() < 20 && (my - at.1) > 0, "mine at {at:?} from {:?}", (mx, my));
    sim.units_mut().push(aaa::GroundUnit {
        kind: GroundKind::Bmp2,
        x: at.0,
        y: at.1,
        fine: Some(aaa::Fine { e: m.p[0] as f64 + 3.0, n: m.p[1] as f64, heading: 0.0 }),
        ..Default::default()
    });
    let mut went_off = false;
    for _ in 0..15 {
        for e in sim.step(&p, 15) {
            went_off |= matches!(e, SimEvent::Jp233Burst { crater: false, .. });
        }
    }
    assert!(went_off, "no mine went off under the vehicle");
    assert!(sim.jp233().mines.len() < lying);
}

/// Too high over the ground: it refuses.
#[test]
fn jp233_refuses_from_too_high() {
    let (sim, _, _, ev) = jp233_run(3000, &[], 1);
    assert!(
        ev.iter().any(|e| is_msg(e, "JP233: too high (above 1000 ft over the ground)")
            || is_msg(e, "JP233: too high (above 1,000 ft over the ground)")),
        "{ev:?}"
    );
    assert!(sim.jp233().runs.is_empty() && sim.jp233().bomblets.is_empty());
    assert!(sim.bays().0.iter().all(|b| b.1 == 1));
}

/// A pass over a runway 200 ft up with both JP233s, from 600 m short of its middle, `off`
/// degrees off its line: the runway object, the simulation, the events.
fn jp233_over_runway(off: f64) -> (usize, Sim, Vec<SimEvent>) {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(jp233::JP233_WEAPON, 1), (jp233::JP233_WEAPON, 1)]);
    sim.units_mut().clear();
    let (r, k) = runway_with_object(&sim);
    let wu = |m: f64| (m / (aaa::M_PER_MAP / 32.0)).round() as i32;
    let h = r.axis.0.atan2(r.axis.1) + off.to_radians();
    // The strip begins a little ahead of where the fire button is pressed.
    let start = [r.c.0 - h.sin() * 400.0, r.c.1 - h.cos() * 400.0];
    let mut p = player_at(0, 0, 200, (h / std::f64::consts::TAU * 65536.0) as i32 as u16, 450);
    (p.x, p.y) = (wu(start[0]), wu(start[1]));
    p.hud_mode = HudMode::Gnd;
    let step = |sim: &mut Sim, p: &mut PlayerState| {
        let ev = sim.step(p, 15);
        let d = (p.velocity as f64 / 16.0) / 15.0;
        p.x += (h.sin() * d).round() as i32;
        p.y += (h.cos() * d).round() as i32;
        ev
    };
    let mut events = step(&mut sim, &mut p);
    for _ in 0..2 {
        p.cmd.fire = true;
        events.extend(step(&mut sim, &mut p));
        p.cmd = Commands::default();
        for _ in 0..5 {
            events.extend(step(&mut sim, &mut p));
        }
    }
    for _ in 0..15 * 12 {
        events.extend(step(&mut sim, &mut p));
    }
    (k, sim, events)
}

/// A runway of the theater and its runway object.
fn runway_with_object(sim: &Sim) -> (Runway, usize) {
    sim.runways()
        .iter()
        .find_map(|r| {
            let k = (1..sim.objects().len()).find(|&k| {
                let at = asw::object_metres(&sim.objects()[k]);
                sim.object_category(k) == 1 && (at[0] - r.c.0).hypot(at[1] - r.c.1) < r.half_len
            })?;
            Some((*r, k))
        })
        .expect("a runway with its object")
}

/// The craters and mines reported on closed runway `k`.
fn laid_on(k: usize, ev: &[SimEvent]) -> (u16, u16) {
    let all: Vec<_> = ev
        .iter()
        .filter_map(|e| match *e {
            SimEvent::RunwayHit { object, weapon, closing, craters, mines, by } => {
                assert_eq!((object, weapon, closing, by), (k, 30, false, Some(0)));
                Some((craters, mines))
            }
            _ => None,
        })
        .collect();
    assert!(all.len() <= 1, "reported once: {all:?}");
    all.first().copied().unwrap_or_default()
}

/// Along a runway: its craters put it out of action, and all else they laid on it is
/// reported, once; across it only a little of the load lands on it.
#[test]
fn jp233_craters_close_a_runway() {
    let (k, sim, ev) = jp233_over_runway(0.0);
    assert!(
        ev.iter().any(|e| matches!(e, SimEvent::GroundDestroyed { object, .. } if *object == k)),
        "runway {k} not cratered"
    );
    assert!(sim.jp233().bomblets.is_empty() && sim.jp233().laid.is_empty());
    let (craters, mines) = laid_on(k, &ev);
    println!("along: {craters} craters, {mines} mines");
    assert!((45..=57).contains(&craters), "{craters} craters");
    assert!((300..=430).contains(&mines), "{mines} mines");
    let (k, _, ev) = jp233_over_runway(90.0);
    let across = laid_on(k, &ev);
    println!("across: {across:?}");
    assert!(across.0 < craters / 2 && across.1 < mines / 2, "{across:?}");
}

/// The submunitions come down scattered: no rows a frame's flight (25 m) apart, the mines wider
/// than the bomblets.
#[test]
fn jp233_scatters_its_load() {
    let (mut sim, mut p, _, _) = jp233_run(200, &[], 1);
    let mut craters: Vec<(f64, f64)> = Vec::new();
    for _ in 0..15 * 10 {
        for e in jp233_step(&mut sim, &mut p) {
            if let SimEvent::Jp233Burst { at, crater: true, .. } = e {
                let m = |c: i32| c as f64 / ROUND_FINE as f64 * aaa::M_PER_MAP / 32.0;
                craters.push((m(at.0), m(at.1)));
            }
        }
    }
    let mines: Vec<(f64, f64)> =
        sim.jp233().mines.iter().map(|m| (m.p[0] as f64, m.p[1] as f64)).collect();
    assert!(mines.len() > 190, "{} mines", mines.len());
    let wide = |v: &[(f64, f64)]| {
        let middle = v.iter().map(|c| c.0).sum::<f64>() / v.len() as f64;
        (v.iter().map(|c| (c.0 - middle).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let (c, m) = (wide(&craters), wide(&mines));
    println!("across, rms: craters {c:.1} m, mines {m:.1} m");
    assert!((3.0..15.0).contains(&c) && (12.0..40.0).contains(&m) && m > 2.0 * c, "{c} {m}");
    // Along the strip: no gap as long as what it flies in a frame between the mines.
    let mut along: Vec<f64> = mines.iter().map(|m| m.1).collect();
    along.sort_by(f64::total_cmp);
    let n = along.len();
    println!("strip {:.0} m", along[n - 1] - along[0]);
    let gaps = along[n / 5..n * 4 / 5].windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
    assert!(gaps < 20.0, "a gap of {gaps} m");
}

/// Bombs on a runway: the one that closes it is reported so, those after it as more hits, one
/// beside it not at all.
#[test]
fn bombs_on_a_closed_runway_are_reported() {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_bay(0, 8, 4);
    sim.select_bay(0);
    sim.units_mut().clear();
    let (r, k) = runway_with_object(&sim);
    let wu = |m: f64| (m / (aaa::M_PER_MAP / 32.0)).round() as i32;
    let h = r.axis.0.atan2(r.axis.1);
    // Durandals from 500 ft at a standstill, straight down, `aside` m off the runway's line.
    let mut open = false;
    let mut drop = |aside: f64| {
        let mut p = player_at(0, 0, 500, 0, 0);
        p.x = wu(r.c.0 + h.cos() * aside);
        p.y = wu(r.c.1 - h.sin() * aside);
        p.cmd.toggle_bay = !std::mem::replace(&mut open, true);
        for _ in 0..4 {
            sim.step(&p, 15);
            p.cmd = Commands::default();
        }
        p.cmd.fire = true;
        let mut ev = sim.step(&p, 15);
        p.cmd = Commands::default();
        for _ in 0..15 * 10 {
            ev.extend(sim.step(&p, 15));
        }
        ev.into_iter()
            .filter_map(|e| match e {
                SimEvent::RunwayHit { object, weapon, closing, .. } => {
                    Some((object, weapon, closing))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(drop(0.0), [(k, 8, true)]);
    assert_eq!(drop(0.0), [(k, 8, false)]);
    assert_eq!(drop(600.0), []);
}

/// A rocket test: hovering `alt` ft up heading north over a sandbox with two pods of weapon
/// `w`, `units` placed (map offsets from the aircraft). Returns the simulation, the input and
/// the aircraft's map position.
fn rocket_range(
    w: i32,
    alt: u16,
    units: &[(aaa::GroundKind, i32, i32)],
) -> (Sim, PlayerState, (i32, i32)) {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 7), (w, 7)]);
    *sim.units_mut() = units
        .iter()
        .map(|&(kind, dx, dy)| aaa::GroundUnit {
            kind,
            x: mx + dx,
            y: my + dy,
            ..Default::default()
        })
        .collect();
    let mut p = player_at(mx, my, alt, 0, 0);
    p.hud_mode = HudMode::Gnd;
    sim.step(&p, 15);
    (sim, p, (mx, my))
}

/// Steps until the rockets in flight are down: the bursts (m east, north) and the events.
fn rockets_down(sim: &mut Sim, p: &mut PlayerState) -> (Vec<[f64; 2]>, Vec<SimEvent>) {
    let mut bursts = Vec::new();
    let mut events = Vec::new();
    for _ in 0..15 * 30 {
        for e in sim.step(p, 15) {
            if let SimEvent::RocketBurst { at, .. } = e {
                let f = stealth_sim::ROUND_FINE as f64 * 32.0;
                let m = aaa::M_PER_MAP;
                bursts.push([at.0 as f64 / f * m, (0x8000 as f64 - at.1 as f64 / f) * m]);
            }
            events.push(e);
        }
        if sim.rockets().is_empty() && !bursts.is_empty() {
            break;
        }
    }
    (bursts, events)
}

/// A press fires a pair of unguided rockets, one off each pod, and they come down by the CCIP
/// reticle's point (in a 10 degree dive: at a grazing angle their scatter spreads far along).
#[test]
fn hydra_pair_lands_at_the_ccip_point() {
    use stealth_sim::rockets;
    let (mut sim, mut p, _) = rocket_range(rockets::HYDRA_WEAPON, 1000, &[]);
    p.pitch = -0x0700;
    sim.step(&p, 15);
    let (ccip, tof) = sim.rocket_ccip().expect("a CCIP point");
    assert!(tof > 1.0, "time of flight {tof}");
    p.cmd.fire = true;
    p.cmd.trigger = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    assert_eq!(sim.bays().0.iter().map(|b| b.1).collect::<Vec<_>>(), vec![6, 6], "a pair");
    let (bursts, _) = rockets_down(&mut sim, &mut p);
    assert_eq!(bursts.len(), 2);
    for b in bursts {
        let miss = (b[0] - ccip[0]).hypot(b[1] - ccip[1]);
        assert!(miss < 60.0, "{miss:.0} m from the CCIP point {ccip:?}: {b:?}");
    }
}

/// A salvo of Zunis from two four-tube pods, aimed with the reticle in a 10 degree dive: all
/// eight come down round the CCIP point and destroy the truck standing there.
#[test]
fn zuni_salvo_hits_a_ground_target() {
    use stealth_sim::rockets;
    let (mut sim, mut p, _) = rocket_range(rockets::ZUNI_WEAPON, 1000, &[]);
    sim.set_loadout(&[(rockets::ZUNI_WEAPON, 4), (rockets::ZUNI_WEAPON, 4)]);
    p.pitch = -0x0700;
    sim.step(&p, 15);
    let ccip = sim.rocket_ccip().expect("a CCIP point").0;
    let m = aaa::M_PER_MAP;
    // A truck standing on the CCIP point.
    *sim.units_mut() = vec![aaa::GroundUnit {
        kind: aaa::GroundKind::ArmyTruck,
        x: (ccip[0] / m).round() as i32,
        y: (0x8000 as f64 - ccip[1] / m).round() as i32,
        fine: Some(aaa::Fine { e: ccip[0], n: ccip[1], heading: 0.0 }),
        ..Default::default()
    }];
    // The trigger held: a pair every quarter second until the pods are empty.
    p.cmd.fire = true;
    p.cmd.trigger = true;
    sim.step(&p, 15);
    p.cmd.fire = false;
    for _ in 0..15 {
        sim.step(&p, 15);
    }
    p.cmd = Commands::default();
    assert_eq!(sim.bays().0.iter().map(|b| b.1).collect::<Vec<_>>(), vec![0, 0]);
    let (bursts, events) = rockets_down(&mut sim, &mut p);
    assert_eq!(bursts.len(), 8);
    for b in &bursts {
        let miss = (b[0] - ccip[0]).hypot(b[1] - ccip[1]);
        assert!(miss < 60.0, "{miss:.0} m from the CCIP point {ccip:?}: {b:?}");
    }
    assert!(sim.units()[0].destroyed, "{events:?}");
    let killing = |e: &SimEvent| matches!(e, SimEvent::RocketBurst { zuni: true, kill: true, .. });
    assert!(events.iter().any(killing));
}

/// Holding the trigger ripples a pair every quarter second until it is let go.
#[test]
fn hydra_ripples_while_the_trigger_is_held() {
    use stealth_sim::rockets;
    let (mut sim, mut p, _) = rocket_range(rockets::HYDRA_WEAPON, 300, &[]);
    p.cmd.fire = true;
    p.cmd.trigger = true;
    sim.step(&p, 15);
    p.cmd.fire = false;
    // Held for a second: three more pairs.
    for _ in 0..15 {
        sim.step(&p, 15);
    }
    p.cmd = Commands::default();
    for _ in 0..15 {
        sim.step(&p, 15);
    }
    let left: i32 = sim.bays().0.iter().map(|b| b.1).sum();
    assert_eq!(left, 14 - 8, "{:?}", sim.bays().0);
}

/// An APKWS fired along the nose turns onto the targeting pod's laser spot on a vehicle off
/// to the side and destroys it.
#[test]
fn apkws_homes_on_the_laser_spot() {
    use aaa::GroundKind;
    use stealth_sim::rockets;
    // A vehicle 1 km ahead, 150 m to the right.
    let (mut sim, mut p, (mx, my)) =
        rocket_range(rockets::APKWS_WEAPON, 300, &[(GroundKind::Bmp2, 10, -64)]);
    p.pod = Some(PodAim { heading: 0, pitch: 0, ground: Some((mx + 10, my - 64)) });
    p.cmd.fire = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    let (bursts, events) = rockets_down(&mut sim, &mut p);
    assert_eq!(bursts.len(), 2);
    // The spot: the middle of the map unit the pod's ground point is in, where the vehicle is
    // drawn.
    let [e, n] = stealth_sim::asw::map_metres((mx + 10, my - 64));
    let half = aaa::M_PER_MAP / 2.0;
    let (e, n) = (e + half, n - half);
    for b in &bursts {
        let miss = (b[0] - e).hypot(b[1] - n);
        assert!(miss < 6.0, "{miss:.1} m off the spot");
    }
    assert!(sim.units()[0].destroyed, "{events:?}");
}

/// One step of a wingman test: the lead flies on at its speed along its heading (the test's
/// input does not move it by itself).
fn wing_step(sim: &mut Sim, p: &mut PlayerState) -> Vec<SimEvent> {
    let ev = sim.step(p, 15);
    let h = p.heading as f64 * std::f64::consts::TAU / 65536.0;
    let d = (p.velocity as f64 / 16.0) / 15.0;
    p.x += (h.sin() * d).round() as i32;
    p.y += (h.cos() * d).round() as i32;
    ev
}

/// The wingman's distance from its lead (m) along his track (+ ahead) and to his right.
fn wing_offset(sim: &Sim, p: &PlayerState) -> (f64, f64) {
    let i = sim.wingman_of(sim.active_pilot()).expect("a wingman");
    let u = sim.flights()[i];
    let (e, s) = (u.wx as f64 - p.x as f64, u.wy as f64 - (0x10_0000 - p.y) as f64);
    let h = p.heading as f64 * std::f64::consts::TAU / 65536.0;
    let m = aaa::M_PER_MAP / 32.0;
    ((e * h.sin() - s * h.cos()) * m, (e * h.cos() + s * h.sin()) * m)
}

/// A wingman (an F-16) joins its lead once he is up and flies on his right in the V; told
/// to go trail it drops back behind him; told home it leaves him.
#[test]
fn a_wingman_joins_and_flies_formation() {
    use stealth_sim::wingman::{WingCmd, WingReply};
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 5000, 0x4000, 400);
    assert!(sim.wingman_pending(me));
    wing_step(&mut sim, &mut p);
    assert!(sim.wingman_of(me).is_some(), "joined");
    for _ in 0..15 * 40 {
        wing_step(&mut sim, &mut p);
    }
    let (along, right) = wing_offset(&sim, &p);
    assert!(
        (-400.0..-100.0).contains(&along) && (300.0..500.0).contains(&right),
        "spread {along:.0} {right:.0}"
    );
    assert_eq!(sim.wing_command(me, WingCmd::Trail), WingReply::Copy);
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    let (along, right) = wing_offset(&sim, &p);
    assert!(
        (-1400.0..-1000.0).contains(&along) && right.abs() < 200.0,
        "trail {along:.0} {right:.0}"
    );
    // Nothing locked: nothing to engage; no HARM: no SAMs.
    assert_eq!(sim.wing_command(me, WingCmd::Engage), WingReply::NoTarget);
    assert_eq!(sim.wing_command(me, WingCmd::Sams), WingReply::NoHarm);
    assert_eq!(sim.wing_command(me, WingCmd::Rtb), WingReply::Copy);
    for _ in 0..15 * 30 {
        wing_step(&mut sim, &mut p);
    }
    let (along, right) = wing_offset(&sim, &p);
    assert!(along.hypot(right) > 3000.0, "still with him: {along:.0} {right:.0}");
}

/// Flight unit `i`'s distance from the lead (m) along his track (+ ahead) and to his right.
fn unit_offset(sim: &Sim, p: &PlayerState, i: usize) -> (f64, f64) {
    let u = sim.flights()[i];
    let (e, s) = (u.wx as f64 - p.x as f64, u.wy as f64 - (0x10_0000 - p.y) as f64);
    let h = p.heading as f64 * std::f64::consts::TAU / 65536.0;
    let m = aaa::M_PER_MAP / 32.0;
    ((e * h.sin() - s * h.cos()) * m, (e * h.cos() + s * h.sin()) * m)
}

/// Three wingmen join their lead and fly a V on him: Two on the right, Three on the left, Four
/// further out on the right; told to go trail they fall in one behind the other, and all of
/// them answer the call.
#[test]
fn three_wingmen_fly_a_v_on_their_lead() {
    use stealth_sim::wingman::{WingCmd, WingReply};
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    sim.request_wingmen(me, stealth_sim::ai_missions::F16, 3);
    let mut p = player_at(mx, my, 5000, 0x4000, 400);
    wing_step(&mut sim, &mut p);
    let wings = sim.wingmen_of(me);
    assert_eq!(wings.len(), 3, "all joined");
    for _ in 0..15 * 40 {
        wing_step(&mut sim, &mut p);
    }
    let want = [(-250.0, 400.0), (-250.0, -400.0), (-500.0, 800.0)];
    for (&i, (a, r)) in wings.iter().zip(want) {
        let (along, right) = unit_offset(&sim, &p, i);
        assert!(
            (along - a).abs() < 100.0 && (right - r).abs() < 100.0,
            "{i}: {along:.0} {right:.0}"
        );
    }
    assert_eq!(sim.wing_command(me, WingCmd::Trail), WingReply::Copy);
    for _ in 0..15 * 120 {
        wing_step(&mut sim, &mut p);
    }
    for (k, &i) in wings.iter().enumerate() {
        let (along, right) = unit_offset(&sim, &p, i);
        let a = -1200.0 * (k + 1) as f64;
        assert!(
            (along - a).abs() < 200.0 && right.abs() < 200.0,
            "trail {k}: {along:.0} {right:.0}"
        );
    }
    assert!(wings.iter().all(|&i| sim.flights()[i].flags & fflags::RTB == 0));
    assert_eq!(sim.wing_command(me, WingCmd::Rtb), WingReply::Copy);
    assert!(wings.iter().all(|&i| sim.flights()[i].flags & fflags::RTB != 0));
}

/// A wingman that sees a missile coming leaves the V to defend against it; the others keep
/// their stations.
#[test]
fn a_wingman_leaves_the_formation_to_defend() {
    let d = data();
    let opts = SimOptions { realistic_ai_flight: true, ..Default::default() };
    let (m, mut sim) = aaa_mission_with(d, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    sim.request_wingmen(me, stealth_sim::ai_missions::F16, 2);
    let mut p = player_at(mx, my, 5000, 0x4000, 400);
    for _ in 0..15 * 40 {
        wing_step(&mut sim, &mut p);
    }
    let wings = sim.wingmen_of(me);
    assert_eq!(wings.len(), 2);
    let station = unit_offset(&sim, &p, wings[0]);
    assert!((station.1 - 400.0).abs() < 100.0, "not on station: {station:?}");
    sim.test_missile_at_flight(wings[0], 12_000.0);
    let (mut defended, mut off) = (false, 0.0f64);
    for _ in 0..15 * 20 {
        wing_step(&mut sim, &mut p);
        defended |= sim.wing_defending(wings[0]);
        let (a, r) = unit_offset(&sim, &p, wings[0]);
        off = off.max((a - station.0).hypot(r - station.1));
        let (a, r) = unit_offset(&sim, &p, wings[1]);
        assert!(
            (a + 250.0).abs() < 150.0 && (r + 400.0).abs() < 150.0,
            "Three left: {a:.0} {r:.0}"
        );
    }
    assert!(defended, "never saw the missile");
    assert!(off > 500.0, "stayed on its station ({off:.0} m off)");
}

/// A lead lined up near the runway's end: his three wingmen line up on the runway still, the
/// stagger closed up, Four further out than Two.
#[test]
fn wingmen_line_up_on_the_runway_behind_a_lead_near_its_end() {
    let d = data();
    let mut sim = runway_sandbox(d);
    let len = r_len(&sim);
    let (r, mut p) = lead_on_runway(&sim, -len + 120.0);
    let me = sim.active_pilot();
    sim.request_wingmen(me, stealth_sim::ai_missions::F16, 3);
    wing_step(&mut sim, &mut p);
    let wings = sim.wingmen_of(me);
    assert_eq!(wings.len(), 3);
    let m = aaa::M_PER_MAP / 32.0;
    for (k, &i) in wings.iter().enumerate() {
        let (a, x) = on_runway(&sim, i, &r);
        assert!(
            a > -r.half_len + 8.0 && x.abs() < r.half_width,
            "{k} off the runway {a:.0} {x:.0}"
        );
        for &j in &wings[k + 1..] {
            let (u, v) = (sim.flights()[i], sim.flights()[j]);
            let d = ((u.wx - v.wx) as f64).hypot((u.wy - v.wy) as f64) * m;
            assert!(d > 25.0, "{i} and {j} {d:.0} m apart");
        }
    }
}

/// Three wingmen line up on the runway in a stagger behind their lead, on alternate sides,
/// roll one after the other about 8 s apart, never close to each other, and all get up.
#[test]
fn three_wingmen_take_off_in_a_stagger() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let mut sim = runway_sandbox(d);
    let (r, mut p) = lead_on_runway(&sim, -800.0);
    let me = sim.active_pilot();
    sim.request_wingmen(me, stealth_sim::ai_missions::F16, 3);
    wing_step(&mut sim, &mut p);
    let wings = sim.wingmen_of(me);
    assert_eq!(wings.len(), 3);
    let places: Vec<(f64, f64)> = wings.iter().map(|&i| unit_offset(&sim, &p, i)).collect();
    // Alternate sides where the runway has room, each further back.
    assert!(places[0].1 > 10.0, "{places:?}");
    assert!(places.windows(2).all(|w| w[1].0 < w[0].0 - 40.0), "{places:?}");
    let sides: Vec<bool> = places.iter().map(|q| q.1 > 0.0).collect();
    assert!(sides[0] != sides[1] || places[1].1.abs() < 1.0, "{places:?}");
    for &i in &wings {
        let (a, x) = on_runway(&sim, i, &r);
        assert!(a.abs() < r.half_len && x.abs() < r.half_width, "off the runway {a:.0} {x:.0}");
    }
    let start: Vec<(i32, i32)> =
        wings.iter().map(|&i| (sim.flights()[i].wx, sim.flights()[i].wy)).collect();
    let mut rolled = [None; 3];
    let m = aaa::M_PER_MAP / 32.0;
    for f in 0..15 * 150 {
        if p.on_ground {
            p.velocity += 8 * 27 / 15;
            p.on_ground = p.velocity < 150 * 27;
        } else {
            p.altitude += 2;
            p.height = p.altitude;
            p.gear_up = p.height > 100;
        }
        wing_step(&mut sim, &mut p);
        for (k, &i) in wings.iter().enumerate() {
            let u = sim.flights()[i];
            if rolled[k].is_none() && (u.wx, u.wy) != start[k] {
                rolled[k] = Some(f);
            }
            for &j in &wings[k + 1..] {
                let v = sim.flights()[j];
                let d = ((u.wx - v.wx) as f64).hypot((u.wy - v.wy) as f64) * m;
                assert!(d > 25.0, "{f}: {i} and {j} {d:.0} m apart");
            }
        }
    }
    let gaps: Vec<i32> = rolled.windows(2).map(|w| w[1].unwrap() - w[0].unwrap()).collect();
    assert!(rolled[0].is_some_and(|f| (15 * 7..15 * 9).contains(&f)), "{rolled:?}");
    assert!(gaps.iter().all(|g| (15 * 7..15 * 9).contains(g)), "{rolled:?}");
    for &i in &wings {
        let w = sim.campaign_flight(i).and_then(|f| f.wing);
        assert_eq!(w.map(|w| w.phase), Some(WingPhase::Air), "{i} still on the track");
    }
}

/// A wingman with HARMs fires one at the SAM site its lead calls it on, then rejoins.
#[test]
fn a_wingman_fires_a_harm_at_a_sam_site() {
    use stealth_sim::wingman::{WingCmd, WingReply};
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    // A SAM site 25 km ahead (east).
    place_site(&mut sim, 5, 4, mx + 1600, my);
    sim.set_loadout(&[(2, 1), (2, 1), (0, 1), (0, 1)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 8000, 0x4000, 400);
    for _ in 0..15 * 10 {
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing(me).map(|w| w.harms), Some(2));
    assert_eq!(sim.wing_command(me, WingCmd::Sams), WingReply::Engaging);
    let mut fired = false;
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
        fired |= sim.wing(me).is_some_and(|w| w.harms == 1);
        if fired {
            break;
        }
    }
    assert!(fired, "no HARM fired: {:?}", sim.wing(me));
    assert_eq!(sim.wing(me).map(|w| w.order), Some(stealth_sim::wingman::WingOrder::Formation));
}

/// A wingman with Shrikes (another anti-radiation missile) fires one of them at the SAM site
/// ahead it is called on: the most valuable radar ahead (an SA-10 farther off), not a closer
/// SA-8 behind its lead nor a closer, lesser SA-8 ahead.
#[test]
fn a_wingman_fires_a_shrike_at_the_best_sam_ahead() {
    use stealth_sim::wingman::{WingCmd, WingReply};
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    // An SA-8 6 km behind (west), another 9 km ahead off the nose, an SA-10 25 km ahead (east).
    place_site(&mut sim, 5, 3, mx - 400, my);
    place_site(&mut sim, 6, 3, mx + 600, my + 100);
    place_site(&mut sim, 7, 4, mx + 1600, my);
    sim.set_loadout(&[(SHRIKE_WEAPON, 1), (SHRIKE_WEAPON, 1), (0, 1), (0, 1)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 8000, 0x4000, 400);
    for _ in 0..15 * 10 {
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing(me).map(|w| w.harms), Some(2));
    assert_eq!(sim.wing_command(me, WingCmd::Sams), WingReply::Engaging);
    let mut shot = None;
    for _ in 0..15 * 90 {
        wing_step(&mut sim, &mut p);
        shot = shot.or_else(|| sim.ai_missiles().iter().find(|m| m.ground.is_some()).copied());
        if shot.is_some() {
            break;
        }
    }
    let shot = shot.expect("no missile fired");
    assert_eq!((shot.spec, shot.ground), (SHRIKE_SPEC, Some(7)));
    assert_eq!(sim.wing(me).map(|w| w.harms), Some(1));
}

/// A wingman without anti-radiation missiles can't take SAMs; with Sidearms only (a
/// helicopter's) it can.
#[test]
fn a_wingman_counts_sidearms_as_anti_radiation_missiles() {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_loadout(&[(SIDEARM_WEAPON, 2), (0, 1)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 8000, 0x4000, 400);
    wing_step(&mut sim, &mut p);
    let w = sim.wing(me).expect("joined");
    assert_eq!((w.harms, w.arm), (2, SIDEARM_SPEC));
}

/// A helicopter's wingman (an AH-64) keeps its closer station on its lead.
#[test]
fn a_helicopter_wingman_flies_close_formation() {
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::AH64);
    let mut p = player_at(mx, my, 300, 0x4000, 80);
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    let (along, right) = wing_offset(&sim, &p);
    assert!(
        (-100.0..10.0).contains(&along) && (90.0..150.0).contains(&right),
        "spread {along:.0} {right:.0}"
    );
}

/// A sandbox that keeps its airfields (none friendly: stopping on one ends no mission), its
/// lead taking off and landing judged by no one.
fn runway_sandbox(d: &Data) -> Sim {
    let opts = SimOptions { landing: LandingMode::NoCrashes, ..Default::default() };
    let (m, mut sim) = aaa_mission_with(d, opts);
    let flags: Vec<i32> = sim.objects().iter().map(|o| o.flags).collect();
    sandbox(&mut sim, &m);
    sim.units_mut().clear();
    for (o, f) in sim.objects_mut().iter_mut().zip(flags) {
        o.flags |= f & oflags::AIRFIELD;
    }
    sim
}

/// A runway of the sandbox's theater, and a lead on its centreline `along` m from its middle
/// (negative: towards the end it is taken off from), heading along it, at rest with the gear
/// down.
fn lead_on_runway(sim: &Sim, along: f64) -> (Runway, PlayerState) {
    let r = sim.runways()[0];
    let wu = |m: f64| (m / (aaa::M_PER_MAP / 32.0)).round() as i32;
    let h = r.axis.0.atan2(r.axis.1);
    let mut p = player_at(0, 0, 0, (h / std::f64::consts::TAU * 65536.0) as i32 as u16, 0);
    (p.x, p.y) = (wu(r.c.0 + r.axis.0 * along), wu(r.c.1 + r.axis.1 * along));
    p.on_ground = true;
    p.gear_up = false;
    (r, p)
}

/// Flight unit `i`'s place on runway `r` (m along from its middle, across).
fn on_runway(sim: &Sim, i: usize, r: &Runway) -> (f64, f64) {
    let u = sim.flights()[i];
    let m = aaa::M_PER_MAP / 32.0;
    let (e, n) = (u.wx as f64 * m, (0x10_0000 - u.wy) as f64 * m);
    let (dx, dy) = (e - r.c.0, n - r.c.1);
    (dx * r.axis.0 + dy * r.axis.1, -dx * r.axis.1 + dy * r.axis.0)
}

/// The lead flies a 3° approach to `touchdown` m along runway `r` from its middle, lands and
/// brakes at `brake` kt/s to a stop, then waits 30 s. Checks the wingman on the way: never
/// below the runway, on it once down.
fn land_on(sim: &mut Sim, p: &mut PlayerState, r: &Runway, touchdown: f64, brake: u16) {
    let me = sim.active_pilot();
    let m = aaa::M_PER_MAP / 32.0;
    let mut stopped = 0;
    for _ in 0..15 * 300 {
        wing_step(sim, p);
        let (e, n) = (p.x as f64 * m, p.y as f64 * m);
        let along = (e - r.c.0) * r.axis.0 + (n - r.c.1) * r.axis.1;
        let to_go = touchdown - along;
        if !p.on_ground {
            let ft = (to_go.max(0.0) * 0.0524 * 3.28) as u16;
            (p.altitude, p.height) = (ft, ft);
            p.on_ground = ft == 0;
            p.climb_rate = if p.on_ground { 0 } else { -12 };
        } else {
            p.velocity = p.velocity.saturating_sub(brake * 27 / 15);
        }
        if let Some(i) = sim.wingman_of(me) {
            let u = sim.flights()[i];
            assert_eq!(u.flags & fflags::DESTROYED, 0, "crashed");
            assert!(u.alt >= 12, "under the ground: {}", u.alt);
            if u.alt < 20 {
                let (a, x) = on_runway(sim, i, r);
                assert!(
                    a.abs() < r.half_len && x.abs() < r.half_width,
                    "off the runway {a:.0} {x:.0}"
                );
            }
        }
        if p.velocity == 0 {
            stopped += 1;
            if stopped > 15 * 30 {
                return;
            }
        }
    }
    panic!("never stopped");
}

/// A wingman lines up on the runway on its lead's right a little behind him, rolls some
/// seconds after him on his track, lifts off where he did, and flies out to its station once
/// they are up.
#[test]
fn a_wingman_takes_off_staggered_behind_its_lead() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let mut sim = runway_sandbox(d);
    let (r, mut p) = lead_on_runway(&sim, -800.0);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Takeoff));
    let (along, right) = wing_offset(&sim, &p);
    assert!(
        (-65.0..-55.0).contains(&along) && (15.0..25.0).contains(&right),
        "{along:.0} {right:.0}"
    );
    let i = sim.wingman_of(me).unwrap();
    assert_eq!(sim.flights()[i].alt, 12);
    let start = (sim.flights()[i].wx, sim.flights()[i].wy);
    // Waiting a minute on the runway: it waits with him.
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Takeoff));
    // The roll: 8 kt/s to 150 kt, then up at 20 ft/s.
    let mut up = None;
    let mut rolled = None;
    for f in 0..15 * 90 {
        if p.on_ground {
            p.velocity += 8 * 27 / 15;
            p.on_ground = p.velocity < 150 * 27;
        } else {
            p.altitude += 2;
            p.height = p.altitude;
            p.gear_up = p.height > 100;
        }
        wing_step(&mut sim, &mut p);
        let Some(i) = sim.wingman_of(me) else { panic!("gone") };
        let u = sim.flights()[i];
        if rolled.is_none() && (u.wx, u.wy) != start {
            rolled = Some(f);
        }
        if sim.wing(me).map(|w| w.phase) == Some(WingPhase::Takeoff) {
            let (along, right) = wing_offset(&sim, &p);
            assert!(along < -55.0 && (15.0..25.0).contains(&right), "{f}: {along:.0} {right:.0}");
            if sim.flights()[i].alt < 20 {
                let (a, x) = on_runway(&sim, i, &r);
                assert!(
                    a.abs() < r.half_len && x.abs() < r.half_width,
                    "off the runway {a:.0} {x:.0}"
                );
            }
        } else if up.is_none() {
            up = Some(p.height);
        }
    }
    // Rolling 8 s after him.
    assert!(rolled.is_some_and(|f| (15 * 7..15 * 9).contains(&f)), "rolled at frame {rolled:?}");
    assert!(up.is_some_and(|h| (300..700).contains(&h)), "up at {up:?} ft");
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Air));
    p.altitude = 3000;
    p.height = 3000;
    p.velocity = 400 * 27;
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    let (along, right) = wing_offset(&sim, &p);
    assert!(
        (-400.0..-100.0).contains(&along) && (300.0..500.0).contains(&right),
        "spread {along:.0} {right:.0}"
    );
}

/// A wingman lands beside its lead on a runway wide enough for two and stops beside him.
#[test]
fn a_wingman_lands_beside_its_lead() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let mut sim = runway_sandbox(d);
    let (r, mut p) = lead_on_runway(&sim, -r_len(&sim) - 6000.0);
    (p.on_ground, p.velocity, p.altitude, p.height) = (false, 150 * 27, 1000, 1000);
    p.climb_rate = -12;
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Landing));
    land_on(&mut sim, &mut p, &r, -r.half_len + 250.0, 8);
    assert_eq!(sim.mission_end(), None);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Parked));
    let i = sim.wingman_of(me).expect("still there");
    assert_eq!(sim.flights()[i].speed, 0);
    let (along, right) = wing_offset(&sim, &p);
    assert!(along.abs() < 80.0 && (15.0..25.0).contains(&right), "{along:.0} {right:.0}");
}

fn r_len(sim: &Sim) -> f64 {
    sim.runways()[0].half_len
}

/// A C-5's wingman (no room for two on the runway) lands behind its lead and stops short of
/// him.
#[test]
fn a_big_wingman_lands_behind_its_lead() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let mut sim = runway_sandbox(d);
    let (r, mut p) = lead_on_runway(&sim, -r_len(&sim) - 6000.0);
    (p.on_ground, p.velocity, p.altitude, p.height) = (false, 140 * 27, 1000, 1000);
    p.climb_rate = -12;
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::munitions::C5);
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Landing));
    land_on(&mut sim, &mut p, &r, -r.half_len + 200.0, 8);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Parked));
    let (along, right) = wing_offset(&sim, &p);
    assert!((-600.0..-85.0).contains(&along) && right.abs() < 10.0, "{along:.0} {right:.0}");
}

/// A C-5's wingman takes off behind its lead on his track.
#[test]
fn a_big_wingman_takes_off_behind_its_lead() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let mut sim = runway_sandbox(d);
    let (_, mut p) = lead_on_runway(&sim, -700.0);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::munitions::C5);
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Takeoff));
    let (along, right) = wing_offset(&sim, &p);
    assert!((-160.0..-140.0).contains(&along) && right.abs() < 1.0, "{along:.0} {right:.0}");
}

/// A helicopter's wingman starts beside its lead, lifts off with him, and sets down beside
/// him when he lands.
#[test]
fn a_helicopter_wingman_lifts_off_and_lands_with_its_lead() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    let mut p = player_at(mx, my, 0, 0x4000, 0);
    p.on_ground = true;
    sim.request_wingman(me, stealth_sim::ai_missions::AH64);
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Takeoff));
    let (along, right) = wing_offset(&sim, &p);
    assert!(
        (-10.0..-4.0).contains(&along) && (15.0..30.0).contains(&right),
        "{along:.0} {right:.0}"
    );
    p.on_ground = false;
    for _ in 0..15 * 10 {
        p.altitude += 1;
        p.height = p.altitude;
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Air));
    p.velocity = 80 * 27;
    for _ in 0..15 * 30 {
        wing_step(&mut sim, &mut p);
    }
    // Down again: slowing, then setting down.
    for _ in 0..15 * 20 {
        p.velocity = p.velocity.saturating_sub(27 * 6 / 15);
        p.altitude = p.altitude.saturating_sub(1).max(if p.velocity > 0 { 60 } else { 0 });
        p.height = p.altitude;
        p.on_ground = p.altitude == 0;
        p.climb_rate = if p.on_ground { 0 } else { -15 };
        wing_step(&mut sim, &mut p);
    }
    assert!(p.on_ground);
    assert_eq!(sim.wing(me).map(|w| w.phase), Some(WingPhase::Landing));
    let i = sim.wingman_of(me).unwrap();
    assert!(sim.flights()[i].alt <= 14, "in the air at {}", sim.flights()[i].alt);
    let (along, right) = wing_offset(&sim, &p);
    assert!(along.abs() < 10.0 && (15.0..30.0).contains(&right), "{along:.0} {right:.0}");
}

/// A helicopter's wingman (an AH-64) joining from behind catches up with its lead hovering and
/// with him flying faster than the AI's helicopters fly, and holds his height.
#[test]
fn a_helicopter_wingman_catches_up_with_a_hovering_or_fast_lead() {
    let d = data();
    for knots in [0, 120] {
        let (m, mut sim) = aaa_mission(d);
        let (mx, my) = sandbox(&mut sim, &m);
        let me = sim.active_pilot();
        sim.request_wingman(me, stealth_sim::ai_missions::AH64);
        let mut p = player_at(mx, my, 60, 0x4000, knots);
        wing_step(&mut sim, &mut p);
        let (along, _) = wing_offset(&sim, &p);
        assert!(along < -1000.0, "joined at {along:.0}");
        for _ in 0..15 * 90 {
            wing_step(&mut sim, &mut p);
        }
        let (along, right) = wing_offset(&sim, &p);
        assert!(
            (-100.0..10.0).contains(&along) && (90.0..150.0).contains(&right),
            "{knots} kt: {along:.0} {right:.0}"
        );
        let u = sim.flights()[sim.wingman_of(me).unwrap()];
        assert!((50..70).contains(&u.alt), "{knots} kt: at {}", u.alt);
    }
}

/// A helicopter wingman over the rolling hills holds its lead's height over the ground and
/// never flies into them.
#[test]
fn a_helicopter_wingman_keeps_clear_of_the_hills() {
    use stealth_sim::hills::{DIM, Hills};
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let hills = Hills::from_bytes(vec![255; DIM * DIM]).unwrap();
    sim.set_hills(hills.clone());
    let relief = sim.relief();
    let ground = |x, y| relief.height(x, y).max(hills.ground_alt(x, y));
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::AH64);
    // Low over the highest hills (300 m, 615 altitude units).
    let mut p = player_at(mx, my, 700, 0x4000, 80);
    let mut lowest = i32::MAX;
    for f in 0..15 * 180 {
        let ev = wing_step(&mut sim, &mut p);
        assert!(!ev.iter().any(|e| matches!(e, SimEvent::AircraftCrashed { .. })), "{ev:?}");
        let u = sim.flights()[sim.wingman_of(me).expect("still there")];
        if f > 15 * 20 {
            lowest = lowest.min(u.alt - ground(u.x, u.y));
        }
    }
    assert!(lowest >= 30, "{lowest} over the ground");
    let (along, right) = wing_offset(&sim, &p);
    assert!(along.hypot(right - 120.0) < 150.0, "{along:.0} {right:.0}");
}

/// Told to engage the point its lead's targeting pod designates, a helicopter wingman fires
/// on the vehicle there and comes back to its station.
#[test]
fn a_helicopter_wingman_engages_the_designated_vehicle() {
    use stealth_sim::wingman::{WingCmd, WingOrder, WingReply};
    let (mut sim, mut p, (mx, my)) = rocket_range(20, 60, &[(aaa::GroundKind::Bmp2, 0, -320)]);
    sim.set_loadout(&[(20, 4), (21, 2), (20, 4), (21, 2)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::AH64);
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing(me).map(|w| w.ground), Some(8));
    p.pod = Some(PodAim { heading: 0, pitch: 0, ground: Some((mx, my - 320)) });
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing_command(me, WingCmd::Engage), WingReply::Engaging);
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    assert!(sim.units()[0].destroyed);
    let w = sim.wing(me).unwrap();
    assert_eq!((w.order, w.ground), (WingOrder::Formation, 7));
    let (along, right) = wing_offset(&sim, &p);
    assert!(along.hypot(right - 120.0) < 100.0, "{along:.0} {right:.0}");
}

/// Three tanks and three trucks a few km ahead of a helicopter with a wingman.
fn wing_range(units: &[(aaa::GroundKind, i32, i32)]) -> (Sim, PlayerState, (i32, i32), u8) {
    let (mut sim, mut p, at) = rocket_range(20, 60, units);
    sim.set_loadout(&[(20, 4), (21, 2), (20, 4), (21, 2)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::AH64);
    for _ in 0..15 * 60 {
        wing_step(&mut sim, &mut p);
    }
    (sim, p, at, me)
}

/// "Engage target type" with a tank designated: the wingman goes for the tanks near it, one
/// after the other, and leaves the trucks among them alone; then he is back on his station.
#[test]
fn a_wingman_engages_the_type_of_its_leads_target() {
    use aaa::GroundKind::{ArmyTruck, T72};
    use stealth_sim::wingman::{WingCmd, WingOrder, WingReply};
    let (mut sim, mut p, (mx, my), me) = wing_range(&[
        (T72, 0, -320),
        (ArmyTruck, 20, -320),
        (T72, 60, -340),
        (ArmyTruck, -20, -330),
    ]);
    assert_eq!(sim.wing_command(me, WingCmd::Type), WingReply::NoTarget);
    p.pod = Some(PodAim { heading: 0, pitch: 0, ground: Some((mx, my - 320)) });
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing_command(me, WingCmd::Type), WingReply::Engaging);
    for _ in 0..15 * 240 {
        wing_step(&mut sim, &mut p);
    }
    let down: Vec<bool> = sim.units().iter().map(|u| u.destroyed).collect();
    assert_eq!(down, [true, false, true, false], "{:?}", sim.wing(me));
    let w = sim.wing(me).unwrap();
    assert_eq!((w.order, w.sweep), (WingOrder::Formation, None));
}

/// "Engage ground": the wingman attacks whatever of the enemy's is about until his weapons are
/// gone, says so when called again, and "rejoin" calls him off.
#[test]
fn a_wingman_engages_ground_until_winchester() {
    use aaa::GroundKind::{ArmyTruck, Bmp2, T72};
    use stealth_sim::wingman::{WingCmd, WingReply};
    let field: Vec<_> =
        (0..12).map(|k| ([T72, ArmyTruck, Bmp2][k % 3], k as i32 * 20, -320)).collect();
    let (mut sim, mut p, _, me) = wing_range(&field);
    let rounds = sim.wing(me).unwrap().ground;
    assert_eq!(sim.wing_command(me, WingCmd::Ground), WingReply::Engaging);
    for _ in 0..15 * 3 {
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing_command(me, WingCmd::Rejoin), WingReply::Copy);
    assert_eq!(sim.wing(me).unwrap().sweep, None);
    assert_eq!(sim.wing_command(me, WingCmd::Ground), WingReply::Engaging);
    for _ in 0..15 * 600 {
        wing_step(&mut sim, &mut p);
        if sim.wing(me).is_some_and(|w| w.ground == 0 && w.sweep.is_none()) {
            break;
        }
    }
    // The last missiles come down.
    for _ in 0..15 * 40 {
        wing_step(&mut sim, &mut p);
    }
    let down = sim.units().iter().filter(|u| u.destroyed).count();
    assert!(down >= rounds as usize - 2 && down < 12, "{down} of {rounds}: {:?}", sim.wing(me));
    assert_eq!(sim.wing_command(me, WingCmd::Ground), WingReply::Winchester);
    // No enemy aircraft anywhere near.
    assert_eq!(sim.wing_command(me, WingCmd::Air), WingReply::NoTarget);
}

/// A jet's wingman told to engage ground with his lead's four Mavericks and two Paveways: one
/// weapon a run at one target, half a minute apart, the missiles from a few km and the bombs
/// from over the target, and the target his lead designates left to him.
#[test]
fn a_jet_wingman_attacks_one_target_a_run() {
    use stealth_sim::wingman::{WingCmd, WingReply};
    let d = data();
    let opts = SimOptions { realistic_ai_flight: true, ..Default::default() };
    let (m, mut sim) = aaa_mission_with(d, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    let unit = |k: i32| aaa::GroundUnit {
        kind: aaa::GroundKind::ArmyTruck,
        x: mx + 500 + (k % 4) * 25,
        y: my + (k / 4) * 25,
        destroyed: false,
        tracking: false,
        aim_az: 0.0,
        aim_el: 0.0,
        burst: 0,
        cooldown: 0,
        rounds: 0,
        fine: None,
        gone: false,
        cut: 0,
    };
    *sim.units_mut() = (0..12).map(unit).collect();
    sim.set_loadout(&[(5, 2), (6, 1), (0, 4), (6, 1), (5, 2)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 4000, 0x4000, 300);
    // He designates the first, circling well short of it.
    p.pod = Some(PodAim { heading: 0, pitch: 0, ground: Some((mx + 500, my)) });
    for _ in 0..15 * 5 {
        wing_step(&mut sim, &mut p);
    }
    let w = sim.wing(me).unwrap();
    assert_eq!((w.ground, w.guided, w.bombs), (6, 2, 0));
    assert_eq!(sim.wing_command(me, WingCmd::Ground), WingReply::Engaging);
    let i = sim.wingman_of(me).unwrap();
    let mut shots: Vec<(f64, i32, f64)> = Vec::new();
    for t in 0..15 * 900 {
        p.heading = p.heading.wrapping_add(120);
        let before = sim.wing(me).unwrap().ground;
        wing_step(&mut sim, &mut p);
        if sim.wing(me).unwrap().ground < before {
            let m = sim.ai_missiles().iter().rev().find(|m| m.ground.is_some()).expect("a shot");
            let u = sim.units()[m.ground.unwrap()];
            let f = sim.flights()[i];
            let km = ((u.x - f.x) as f64).hypot((u.y - f.y) as f64) * aaa::M_PER_MAP / 1000.0;
            shots.push((t as f64 / 15.0, m.spec, km));
        }
        if sim.wing(me).unwrap().ground == 0 {
            break;
        }
    }
    println!("{shots:?}");
    assert_eq!(shots.iter().filter(|s| s.1 == 27).count(), 4, "{shots:?}");
    assert_eq!(shots.iter().filter(|s| s.1 == 28).count(), 2, "{shots:?}");
    assert!(shots.windows(2).all(|w| w[1].0 - w[0].0 > 25.0), "{shots:?}");
    assert!(shots.iter().all(|s| if s.1 == 27 { s.2 > 2.5 } else { s.2 < 1.3 }), "{shots:?}");
    assert!(!sim.units()[0].destroyed, "his lead's target");
}

/// Under the realistic flight model a wingman flies to its station and out of it as an aircraft
/// does: along its nose, never jumping in heading or bank, and is back on it soon.
#[test]
fn a_jet_wingman_flies_onto_its_station() {
    use stealth_sim::wingman::WingCmd;
    let d = data();
    let opts = SimOptions { realistic_ai_flight: true, ..Default::default() };
    let (m, mut sim) = aaa_mission_with(d, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 5000, 0x4000, 400);
    wing_step(&mut sim, &mut p);
    let i = sim.wingman_of(me).unwrap();
    let ang = |a: i32| (a as i16) as f64 * 180.0 / 32768.0;
    let (mut turn, mut roll, mut slip) = (0.0f64, 0.0f64, 0.0f64);
    let mut last = sim.flights()[i];
    let mut fly = |sim: &mut Sim, p: &mut PlayerState, secs: i32, turning: i32| {
        for _ in 0..15 * secs {
            p.heading = p.heading.wrapping_add(turning as u16);
            p.roll = if turning == 0 { 0 } else { 0x2000 };
            wing_step(sim, p);
            let u = sim.flights()[i];
            turn = turn.max(ang(u.heading - last.heading).abs());
            roll = roll.max(ang(u.bank - last.bank).abs());
            let track = ((u.wx - last.wx) as f64).atan2((last.wy - u.wy) as f64).to_degrees();
            slip = slip.max(ang(((track - ang(u.heading)) * 32768.0 / 180.0) as i32).abs());
            last = u;
        }
    };
    fly(&mut sim, &mut p, 40, 0);
    let on = unit_offset(&sim, &p, i);
    assert!((on.0 + 250.0).hypot(on.1 - 400.0) < 60.0, "spread {on:?}");
    // A turn through 90 degrees (6 degrees a second), then straight.
    fly(&mut sim, &mut p, 15, 73);
    let far = unit_offset(&sim, &p, i);
    assert!(far.0.hypot(far.1) < 1500.0, "lost in the turn: {far:?}");
    fly(&mut sim, &mut p, 40, 0);
    let on = unit_offset(&sim, &p, i);
    assert!((on.0 + 250.0).hypot(on.1 - 400.0) < 60.0, "after the turn {on:?}");
    sim.wing_command(me, WingCmd::Trail);
    fly(&mut sim, &mut p, 60, 0);
    let on = unit_offset(&sim, &p, i);
    assert!((on.0 + 1200.0).hypot(on.1) < 120.0, "trail {on:?}");
    println!("turn {turn:.1} roll {roll:.1} slip {slip:.1} degrees a frame");
    assert!(turn < 2.5 && roll < 13.0 && slip < 4.0, "{turn:.1} {roll:.1} {slip:.1}");
}

/// "Engage air": enemy fighters far outside the bubble a wingman defends are attacked, and he
/// rejoins once they are down.
#[test]
fn a_wingman_engages_the_enemy_aircraft_round_its_lead() {
    use stealth_sim::wingman::{WingCmd, WingReply};
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_loadout(&[(1, 2), (1, 2), (0, 2), (0, 2)]);
    let me = sim.active_pilot();
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let mut p = player_at(mx, my, 8000, 0x4000, 400);
    for _ in 0..15 * 10 {
        wing_step(&mut sim, &mut p);
    }
    assert_eq!(sim.wing_command(me, WingCmd::Air), WingReply::NoTarget);
    let i = sim.wingman_of(me).unwrap();
    let w = sim.flights()[i];
    let k = sim.flights_mut().iter().position(|u| u.flags & fflags::EXISTS == 0).expect("a slot");
    let spec = (0..60).find(|&s| sim.aircraft_name(s).contains("MiG-29")).expect("a MiG-29");
    sim.flights_mut()[k] = FlightUnit {
        spec,
        wx: w.wx + (1700 << 5),
        wy: w.wy,
        x: w.x + 1700,
        y: w.y,
        alt: w.alt,
        heading: 0x4000,
        speed: 300,
        timer: 0x7FFF,
        flags: fflags::EXISTS | fflags::AIRBORNE,
        ..Default::default()
    };
    wing_step(&mut sim, &mut p);
    assert_eq!(sim.wing_command(me, WingCmd::Air), WingReply::Engaging);
    let mut fired = false;
    for _ in 0..15 * 200 {
        wing_step(&mut sim, &mut p);
        fired |= sim.ai_missiles().iter().any(|m| m.blue && m.target == k);
        if sim.flights()[k].flags & fflags::DESTROYED != 0 {
            break;
        }
    }
    assert!(fired, "no missile fired: {:?} {:?}", sim.wing(me), sim.campaign_flight(i));
    for _ in 0..15 * 5 {
        wing_step(&mut sim, &mut p);
    }
    let gone = sim.flights()[k].flags & fflags::DESTROYED != 0;
    assert_eq!(sim.wing(me).unwrap().sweep.is_none(), gone);
}

/// Ploughs into the ground away from a runway at 200 kt: the mission ends crashed.
fn crash_on_the_ground(sim: &mut Sim, x: i32, y: i32) -> PlayerState {
    let mut p = player_at(x, y, 0, 0, 200);
    p.on_ground = true;
    for _ in 0..30 {
        sim.step(&p, 15);
        if sim.mission_end().is_some() {
            break;
        }
    }
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(1));
    p
}

/// Carried on after the crash the world goes on with the player absent; the crash stays the
/// result, and quitting then keeps it.
#[test]
fn carrying_on_after_a_crash_observes() {
    let d = data();
    let m = mission(d, 3, 0x2345, 0);
    let mut sim = Sim::new(&d.sim, &m);
    let (x, y) = sandbox(&mut sim, &m);
    let p = crash_on_the_ground(&mut sim, x, y);
    assert!(sim.halted());
    let tick = sim.mission_tick();
    for _ in 0..30 {
        sim.step(&p, 15);
    }
    assert_eq!(sim.mission_tick(), tick, "the world stands still at the end");
    sim.carry_on(true);
    assert!(sim.carried_on() && !sim.halted());
    for _ in 0..30 {
        assert!(sim.step(&p, 15).iter().all(|e| !matches!(e, SimEvent::MissionEnd(_))));
    }
    assert!(sim.mission_tick() > tick, "the world goes on");
    sim.quit();
    assert!(sim.halted());
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(1));
}

/// Carried on in the aircraft, a new end replaces the first; quitting after flying again is an
/// abort, quitting before keeps the end.
#[test]
fn carrying_on_flying_ends_again() {
    let d = data();
    let m = mission(d, 3, 0x2345, 0);
    let mut sim = Sim::new(&d.sim, &m);
    let (x, y) = sandbox(&mut sim, &m);
    crash_on_the_ground(&mut sim, x, y);
    sim.carry_on(false);
    sim.quit();
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(1), "not flown since: the end stands");
    sim.carry_on(false);
    let air = player_at(x, y, 2000, 0, 300);
    for _ in 0..15 {
        sim.step(&air, 15);
    }
    assert!(!sim.halted());
    sim.quit();
    assert_eq!(sim.mission_end().map(|e| e.outcome), Some(7), "flown since: an abort");
    // Flying on again and crashing: a new end.
    let mut sim = Sim::new(&d.sim, &m);
    let (x, y) = sandbox(&mut sim, &m);
    crash_on_the_ground(&mut sim, x, y);
    sim.carry_on(false);
    for _ in 0..15 {
        sim.step(&air, 15);
    }
    let mut ground = player_at(x, y, 0, 0, 200);
    ground.on_ground = true;
    let mut ended = false;
    for _ in 0..30 {
        ended |= sim.step(&ground, 15).iter().any(|e| matches!(e, SimEvent::MissionEnd(_)));
    }
    assert!(ended && sim.halted());
}

/// An anti-radiation missile `w` (2 HARM, 35 Shrike) fired from 3000 ft at an emitting SA-2
/// site `range` map units northeast, the nose on it: whether it locked, and whether it
/// destroyed the site's radar.
fn arm_shot(guided: bool, w: i32, range: i32) -> (bool, bool) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 1)]);
    let t = 5;
    let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
    place_site(&mut sim, t, 1, mx + diag, my - diag);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    p.cmd.lock_object = Some(t as u16);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    // Nose down onto the site until the oval locks (if it does from here).
    let locked = (0..96).map(|k| -k * 64).any(|pitch| {
        p.pitch = pitch as i16;
        let angle = pitch as f64 * std::f64::consts::TAU / 65536.0;
        p.climb_rate = (450.0 * 27.0 / 16.0 * angle.sin()).round() as i32;
        sim.step(&p, 15);
        sim.targeting().lock_valid
    });
    p.cmd.fire = true;
    let mut destroyed = false;
    for _ in 0..15 * 120 {
        for e in sim.step(&p, 15) {
            destroyed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == t);
        }
        p.cmd = Commands::default();
    }
    (locked, destroyed)
}

/// The Shrike kills an emitting radar inside its range with either guidance; from beyond it,
/// where a HARM still locks and kills, it finds no lock and misses.
#[test]
fn shrike_kills_a_radar_inside_its_range_only() {
    for guided in [false, true] {
        assert_eq!(arm_shot(guided, 35, 800), (true, true), "guided {guided}: Shrike inside");
        assert_eq!(arm_shot(guided, 35, 1800), (false, false), "guided {guided}: Shrike beyond");
        assert_eq!(arm_shot(guided, 2, 1800), (true, true), "guided {guided}: HARM from there");
    }
}

/// What became of a Sidearm fired from `alt` ft at `knots` at an emitting SA-2 site `range` map
/// units northeast, the nose on it.
#[derive(Debug)]
struct SidearmShot {
    locked: bool,
    /// The launch zone said it would reach the radar.
    in_zone: bool,
    destroyed: bool,
    /// The highest it flew (ft) and the steepest it came down (degrees below the horizon).
    top: f64,
    dive: f64,
}

fn sidearm_shot(guided: bool, alt: u16, knots: u16, range: i32) -> SidearmShot {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(SIDEARM_WEAPON, 1)]);
    let t = 5;
    let diag = (range as f64 / std::f64::consts::SQRT_2).round() as i32;
    place_site(&mut sim, t, 1, mx + diag, my - diag);
    let mut p = player_at(mx, my, alt, 0x2000, knots);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    p.cmd.lock_object = Some(t as u16);
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    let locked = (0..96).map(|k| -k * 64).any(|pitch| {
        p.pitch = pitch as i16;
        let angle = pitch as f64 * std::f64::consts::TAU / 65536.0;
        p.climb_rate = (knots as f64 * 27.0 / 16.0 * angle.sin()).round() as i32;
        sim.step(&p, 15);
        sim.targeting().lock_valid
    });
    let in_zone = sim.launch_zone().is_some_and(|z| z.in_zone());
    p.cmd.fire = true;
    let (mut destroyed, mut top, mut dive) = (false, 0.0f64, 0.0f64);
    for _ in 0..15 * 60 {
        for e in sim.step(&p, 15) {
            destroyed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == t);
        }
        p.cmd = Commands::default();
        for m in &sim.projectiles()[8..] {
            if m.ttl > 0 && m.weapon == SIDEARM_WEAPON && m.alt >= 0 {
                top = top.max(m.map_pos().2);
                dive = dive.max(-(m.pitch as i16) as f64 * 360.0 / 65536.0);
            }
        }
    }
    SidearmShot { locked, in_zone, destroyed, top, dive }
}

/// Fired low, as from a helicopter, the Sidearm pops up and comes down on the radar from
/// above, the more steeply the farther the radar; close in it still hits. Fired from higher up
/// it flies at the radar as the Shrike does. It reaches about half as far as the Shrike.
#[test]
fn sidearm_pops_up_when_fired_low() {
    for guided in [false, true] {
        let low = sidearm_shot(guided, 100, 120, 500);
        assert!(low.locked && low.in_zone && low.destroyed, "guided {guided}: {low:?}");
        assert!(low.top > 2500.0 && low.dive > 35.0, "guided {guided}: no pop-up {low:?}");
        let close = sidearm_shot(guided, 100, 120, 200);
        assert!(close.locked && close.in_zone && close.destroyed, "guided {guided}: {close:?}");
        assert!(close.top > 300.0, "guided {guided}: no pop-up {close:?}");
        let high = sidearm_shot(guided, 3000, 450, 500);
        assert!(high.locked && high.in_zone && high.destroyed, "guided {guided}: {high:?}");
        assert!(high.top < 3100.0, "guided {guided}: popped up from high {high:?}");
        // Beyond its reach the seeker still hears the radar, but the launch zone says no.
        let far = sidearm_shot(guided, 3000, 450, 800);
        assert!(far.locked && !far.in_zone, "guided {guided}: {far:?}");
    }
}

/// The Sidearm's visual mode at an emitting SA-2 site 300 map units northeast of a helicopter
/// at 100 ft heading for it, with the helmet sight looking `helmet` (BAM heading; None: no
/// helmet, the seeker along the HUD's boresight): whether its seeker locked the site's radar by
/// itself (no lock asked for) and gave the tone within 10 s, and whether a Sidearm fired then
/// destroyed it.
fn sidearm_visual(guided: bool, helmet: Option<u16>) -> (bool, bool) {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(SIDEARM_WEAPON, 1)]);
    let t = 5;
    place_site(&mut sim, t, 1, mx + 212, my - 212);
    let mut p = player_at(mx, my, 100, 0x2000, 60);
    p.hud_mode = HudMode::Gnd;
    p.helmet = helmet.map(|heading| PodAim { heading, pitch: 0, ground: None });
    p.cmd.toggle_bay = true;
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    let mut locked = false;
    for _ in 0..15 * 10 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
        let tg = sim.targeting();
        if tg.ground == Some(t) && tg.lock_valid && tg.in_range {
            locked = true;
            break;
        }
    }
    if !locked {
        return (false, false);
    }
    assert!(sim.sidearm_seeker().is_some());
    assert_eq!(sim.helmet_seeker().is_some(), helmet.is_some());
    p.cmd.fire = true;
    let mut destroyed = false;
    for _ in 0..15 * 60 {
        for e in sim.step(&p, 15) {
            destroyed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == t);
        }
        p.cmd = Commands::default();
    }
    (locked, destroyed)
}

/// The Sidearm's visual mode locks the radar it is pointed at by itself, along the HUD's
/// boresight or the helmet sight, and not one the helmet looks away from.
#[test]
fn sidearm_locks_the_radar_it_looks_at() {
    for guided in [false, true] {
        assert_eq!(sidearm_visual(guided, None), (true, true), "guided {guided}: boresight");
        assert_eq!(sidearm_visual(guided, Some(0x2000)), (true, true), "guided {guided}: helmet");
        assert!(!sidearm_visual(guided, Some(0x0800)).0, "guided {guided}: looking away");
    }
}

/// The Shrike selected, its seeker takes the nearest emitting radar ahead by itself (no target
/// key pressed), and a Shrike fired then destroys it.
#[test]
fn shrike_takes_the_nearest_radar_by_itself() {
    use stealth_sim::SHRIKE_WEAPON;
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(SHRIKE_WEAPON, 2)]);
    let (near, far) = (5, 6);
    place_site(&mut sim, far, 1, mx + 700, my - 700);
    place_site(&mut sim, near, 1, mx + 566, my - 566);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    // Nose down onto the sites until the oval locks: no target key pressed.
    let locked = (0..96).map(|k| -k * 64).any(|pitch| {
        p.pitch = pitch as i16;
        let angle = pitch as f64 * std::f64::consts::TAU / 65536.0;
        p.climb_rate = (450.0 * 27.0 / 16.0 * angle.sin()).round() as i32;
        sim.step(&p, 15);
        let tg = sim.targeting();
        tg.ground == Some(near) && tg.lock_valid
    });
    assert!(locked, "locked: {:?}", sim.targeting().ground);
    p.cmd.fire = true;
    let mut destroyed = false;
    for _ in 0..15 * 120 {
        for e in sim.step(&p, 15) {
            destroyed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == near);
        }
        p.cmd = Commands::default();
    }
    assert!(destroyed);
}

/// Emitting SA-2 sites 5 and 6 at (east, south) map-unit offsets `a` and `b` from an A-6 at
/// 3000 ft heading northeast with Shrikes selected, after command `cmd` (a targeting pod's
/// lock): the object its seeker picked.
fn shrike_pick(a: (i32, i32), b: (i32, i32), cmd: impl Fn(i32, i32) -> Commands) -> Option<usize> {
    use stealth_sim::SHRIKE_WEAPON;
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(SHRIKE_WEAPON, 2)]);
    place_site(&mut sim, 5, 1, mx + a.0, my + a.1);
    place_site(&mut sim, 6, 1, mx + b.0, my + b.1);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    sim.step(&p, 15);
    p.cmd = cmd(mx, my);
    for _ in 0..15 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    sim.targeting().ground
}

/// The Shrike's own pick: the nearest emitting radar within 45 degrees of the nose (a nearer
/// one off to the side is not it); a radar the pod locks within its reach; the radar nearest
/// a ground point the pod locks; and a pod's radar out of its reach gives way to one ahead.
#[test]
fn shrike_picks_the_radar_the_pod_points_at() {
    let none = |_, _| Commands::default();
    // Ahead 800 units, and 400 units off to the east-south-east (90 degrees off the nose).
    assert_eq!(shrike_pick((566, -566), (283, 283), none), Some(5), "cone");
    // Two ahead: the pod's lock on the farther one stays.
    let lock6 = |_, _| Commands { lock_object: Some(6), ..Default::default() };
    assert_eq!(shrike_pick((400, -400), (600, -600), lock6), Some(6), "pod radar");
    // The pod's point 30 units past the farther one: that radar.
    let point = |mx: i32, my: i32| Commands {
        designate_at: Some((mx + 630, my - 630)),
        ..Default::default()
    };
    assert_eq!(shrike_pick((400, -400), (600, -600), point), Some(6), "pod point");
    // The pod's radar far beyond the Shrike's reach: the one ahead within it.
    assert_eq!(shrike_pick((400, -400), (2500, -2500), lock6), Some(5), "pod radar too far");
}

/// With the Shrike selected the target keys choose among the radars on the air ahead: the
/// next-target key steps outwards (round to the nearest again), the nearest-target key goes
/// back to the nearest. The choice stays; the HUD's mode changed and back, the seeker looks by
/// itself again. The same with the realistic avionics and without a camera page (the F-4E's
/// radar scope).
#[test]
fn the_target_keys_step_through_the_shrikes_radars() {
    use stealth_sim::SHRIKE_WEAPON;
    let d = data();
    for modern in [false, true] {
        let m = mission(d, 3, 0x1234, 1);
        let mut sim = Sim::with_options(&d.sim, &m, SimOptions::default());
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(SHRIKE_WEAPON, 2)]);
        place_site(&mut sim, 5, 1, mx + 400, my - 400);
        place_site(&mut sim, 6, 1, mx + 600, my - 600);
        // Off to the side: no choice of the keys'.
        place_site(&mut sim, 7, 1, mx + 283, my + 283);
        let mut p = player_at(mx, my, 3000, 0x2000, 450);
        p.hud_mode = HudMode::Gnd;
        p.mode_weapons = modern;
        p.camera_mfd = false;
        let mut press = |hud_mode, cmd| {
            p.hud_mode = hud_mode;
            p.cmd = cmd;
            for _ in 0..8 {
                sim.step(&p, 15);
                p.cmd = Commands::default();
            }
            sim.targeting().ground
        };
        let next = || Commands { next_target: true, ..Default::default() };
        let nearest = || Commands { nearest_target: true, ..Default::default() };
        assert_eq!(press(HudMode::Gnd, Commands::default()), Some(5), "by itself, {modern}");
        assert_eq!(press(HudMode::Gnd, next()), Some(6), "next, {modern}");
        assert_eq!(press(HudMode::Gnd, Commands::default()), Some(6), "it stays, {modern}");
        assert_eq!(press(HudMode::Gnd, next()), Some(5), "round again, {modern}");
        assert_eq!(press(HudMode::Gnd, next()), Some(6), "next again, {modern}");
        assert_eq!(press(HudMode::Gnd, nearest()), Some(5), "nearest, {modern}");
        press(HudMode::Nav, Commands::default());
        assert_eq!(press(HudMode::Gnd, Commands::default()), Some(5), "back in GND, {modern}");
    }
}

/// In the A-6, which has no display of the radars on the air, the HARM's seeker chooses as the
/// Shrike's does: the nearest radar on the air ahead by itself, the next-target key the next
/// one. In another aircraft the HARM waits for a lock.
#[test]
fn the_intruders_harm_chooses_its_radar_like_the_shrike() {
    let d = data();
    for intruder in [true, false] {
        let m = mission(d, 3, 0x1234, 1);
        let opts = SimOptions { intruder, ..Default::default() };
        let mut sim = Sim::with_options(&d.sim, &m, opts);
        let (mx, my) = sandbox(&mut sim, &m);
        sim.set_training(true);
        sim.set_loadout(&[(2, 2)]);
        place_site(&mut sim, 5, 1, mx + 400, my - 400);
        place_site(&mut sim, 6, 1, mx + 900, my - 900);
        let mut p = player_at(mx, my, 3000, 0x2000, 450);
        p.hud_mode = HudMode::Gnd;
        p.mode_weapons = true;
        p.camera_mfd = false;
        let mut press = |cmd| {
            p.cmd = cmd;
            for _ in 0..8 {
                sim.step(&p, 15);
                p.cmd = Commands::default();
            }
            (sim.targeting().ground, sim.seeker_radar())
        };
        let next = Commands { next_target: true, ..Default::default() };
        if intruder {
            assert_eq!(press(Commands::default()), (Some(5), Some(5)));
            assert_eq!(press(next), (Some(6), Some(6)));
        } else {
            assert_eq!(press(Commands::default()), (None, None));
        }
    }
}

/// An anti-radiation missile `w` fired blind from 3000 ft heading northeast, nothing locked,
/// at an emitting SA-2 site `range` map units away, `off` map units to the right of the nose's
/// line: whether it took the radar by itself and destroyed it.
fn blind_shot(guided: bool, w: i32, range: i32, off: i32) -> bool {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(w, 1)]);
    let t = 5;
    let k = std::f64::consts::FRAC_1_SQRT_2;
    let (along, across) = (range as f64 * k, off as f64 * k);
    place_site(&mut sim, t, 1, mx + (along + across) as i32, my - (along - across) as i32);
    let mut p = player_at(mx, my, 3000, 0x2000, 450);
    p.hud_mode = HudMode::Gnd;
    p.mode_weapons = true;
    p.cmd.toggle_bay = true;
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    // The lock cleared and kept clear: fired at nothing.
    p.cmd.clear_target = true;
    sim.step(&p, 15);
    p.cmd = Commands::default();
    assert_eq!(sim.targeting().ground, None);
    p.cmd.fire = true;
    let mut destroyed = false;
    for _ in 0..15 * 120 {
        for e in sim.step(&p, 15) {
            destroyed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == t);
        }
        p.cmd = Commands::default();
    }
    destroyed
}

/// A HARM or a Shrike fired with nothing locked finds a radar on the air ahead of it by
/// itself; not one far off to the side of where it was fired. With the classic guidance it
/// flies on straight, as in the classic game.
#[test]
fn anti_radiation_missiles_fired_blind_find_a_radar_ahead() {
    assert!(blind_shot(true, 2, 800, 0), "HARM ahead");
    assert!(blind_shot(true, 2, 800, 150), "HARM a little off");
    assert!(blind_shot(true, 35, 600, 0), "Shrike ahead");
    assert!(!blind_shot(true, 2, 800, 800), "HARM far off the nose");
    assert!(!blind_shot(false, 2, 800, 150), "classic guidance");
}

/// What became of an ALARM fired from 2,000 ft at 450 kt heading north, with an SA-2 site
/// (`radar`: map units east and north of the point straight ahead it loiters over without a
/// lock) and how it was aimed: at the locked radar itself, at a targeting pod's ground point
/// (`pod`, map units from the player), or at nothing.
#[derive(Debug, Default)]
struct AlarmShot {
    destroyed: bool,
    /// Its loiter program ran, and the phases it went through.
    loitered: bool,
    chute: bool,
    fell: bool,
    /// The highest it flew (altitude units) and when it was gone (s after launch).
    top: f64,
    gone: Option<f64>,
}

fn alarm_shot(
    guided: bool,
    radar: Option<(i32, i32)>,
    lock_radar: bool,
    pod: Option<(i32, i32)>,
) -> AlarmShot {
    let d = data();
    let m = mission(d, 3, 0x1234, 1);
    let opts = SimOptions { realistic_guidance: guided, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, &m, opts);
    let (mx, my) = sandbox(&mut sim, &m);
    sim.set_training(true);
    sim.set_loadout(&[(ALARM_WEAPON, 1)]);
    // Straight ahead (north) the 30,000 wu a loiter shot climbs over without a lock.
    let ahead = (mx, my - 937);
    let t = 5;
    if let Some((e, n)) = radar {
        place_site(&mut sim, t, 1, ahead.0 + e, ahead.1 - n);
        // On the air the whole time.
        sim.objects_mut()[t].alert = 0x7F;
    }
    let mut p = player_at(mx, my, 2000, 0, 450);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    if lock_radar {
        p.cmd.lock_object = Some(t as u16);
    }
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    if lock_radar {
        // The nose on the radar.
        let o = sim.objects()[t];
        let run = (((o.x - mx) as f64).hypot((o.y - my) as f64) * 32.0).max(1.0);
        p.pitch = (-(2000.0f64).atan2(run) * 65536.0 / std::f64::consts::TAU) as i16;
        sim.step(&p, 15);
    }
    p.pod = pod.map(|(e, n)| PodAim { heading: 0, pitch: 0, ground: Some((mx + e, my - n)) });
    p.cmd.fire = true;
    let mut shot = AlarmShot::default();
    let mut seen = false;
    for k in 0..15 * 240 {
        for e in sim.step(&p, 15) {
            shot.destroyed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == t);
        }
        p.cmd = Commands::default();
        let live: Vec<_> = sim.projectiles()[8..]
            .iter()
            .filter(|m| m.ttl > 0 && m.weapon == ALARM_WEAPON)
            .collect();
        for m in &live {
            seen = true;
            shot.top = shot.top.max(m.map_pos().2);
            if let Some(g) = m.loiter {
                shot.loitered = true;
                shot.chute |= g.phase == alarm::Phase::Chute;
                shot.fell |= g.phase == alarm::Phase::Fall;
            }
        }
        if seen && live.is_empty() && shot.gone.is_none() {
            shot.gone = Some(k as f64 / 15.0);
        }
    }
    shot
}

/// The ALARM at a locked radar flies straight at it as the HARM does; at a targeting pod's
/// point, or with nothing locked at the point straight ahead, it climbs high over that point,
/// hangs under its chute and falls on a radar on the air below (within its reach of the
/// vertical); with none there it destroys itself once its half minute under the chute is over.
#[test]
fn alarm_flies_direct_or_loiters_over_its_point() {
    for guided in [false, true] {
        // (A little off the nose: the classic seeker misses a radar dead ahead.)
        let direct = alarm_shot(guided, Some((40, 600)), true, None);
        assert!(direct.destroyed && !direct.loitered, "guided {guided}: {direct:?}");
        // A pod's point 300 map units short of the radar: it comes down on the radar.
        let pod = alarm_shot(guided, Some((0, 0)), false, Some((0, 637)));
        assert!(pod.loitered && pod.chute && pod.fell && pod.destroyed, "guided {guided}: {pod:?}");
        assert!(pod.top > alarm::LOITER_HEIGHT * 0.9, "guided {guided}: {pod:?}");
        // Nothing locked: over the point ahead, the radar a little off to the side.
        let ahead = alarm_shot(guided, Some((150, 0)), false, None);
        assert!(ahead.fell && ahead.destroyed, "guided {guided}: {ahead:?}");
        // No radar anywhere near: it hangs its half minute, then is gone without a kill.
        let none = alarm_shot(guided, None, false, None);
        assert!(none.chute && !none.fell && !none.destroyed, "guided {guided}: {none:?}");
        assert!(none.gone.is_some_and(|t| t < 150.0), "guided {guided}: {none:?}");
        // A radar too far out to the side to reach falling from its height: left alone.
        let wide = alarm_shot(guided, Some((1200, 0)), false, None);
        assert!(wide.chute && !wide.fell && !wide.destroyed, "guided {guided}: {wide:?}");
    }
}

/// Bomb `w` dropped from a hover over the primary target of strike mission `m`, a truck
/// `north` map units north of it: whether the target and the truck were destroyed.
fn heavy_bomb(m: &Mission, w: i32, north: i32) -> (bool, bool) {
    let d = data();
    let t = m.primary.object_index as usize;
    let opts = SimOptions { air_defence: true, ..Default::default() };
    let mut sim = Sim::with_options(&d.sim, m, opts);
    sim.set_training(true);
    let o = sim.objects()[t];
    *sim.units_mut() = vec![aaa::GroundUnit {
        kind: aaa::GroundKind::ArmyTruck,
        x: o.x,
        y: o.y - north,
        ..Default::default()
    }];
    sim.set_loadout(&[(w, 1)]);
    let mut p = player_at(o.x, o.y, 500, 0, 0);
    p.hud_mode = HudMode::Gnd;
    p.cmd.toggle_bay = true;
    for _ in 0..4 {
        sim.step(&p, 15);
        p.cmd = Commands::default();
    }
    p.cmd.fire = true;
    let mut killed = false;
    for _ in 0..15 * 10 {
        for e in sim.step(&p, 15) {
            killed |= matches!(e, SimEvent::GroundDestroyed { object, .. } if object == t);
        }
        p.cmd = Commands::default();
    }
    (killed, sim.units()[0].destroyed)
}

/// The Mk 83 and the Mk 84 fall like the Mk 82 and do more: their blast destroys vehicles
/// farther off, and the Mk 84 wrecks a hardened target a Mk 82 leaves standing.
#[test]
fn heavier_bombs_have_a_wider_blast() {
    use stealth_sim::{MK83_WEAPON, MK84_WEAPON};
    let d = data();
    let strike = |cats: &[i32]| {
        (0..9).flat_map(|th| (1..200u16).map(move |s| mission(d, th, s, 0))).find(|m| {
            let t = m.primary.object_index as usize;
            let cat = (m.world.shape_class[m.world.objects[t].shape()] & 0xF) as i32;
            m.primary.mission_type == 2 && cats.contains(&cat)
        })
    };
    // A truck 3, 5 and 6 map units from the impact (some 50, 80 and 100 m).
    let m = strike(&[2, 3, 6]).expect("a soft target");
    let reach = |w: i32| (1..12).take_while(|&n| heavy_bomb(&m, w, n).1).count();
    let (mk82, mk83, mk84) = (reach(9), reach(MK83_WEAPON), reach(MK84_WEAPON));
    assert!(mk82 >= 3 && mk82 < mk83 && mk83 < mk84, "{mk82} {mk83} {mk84}");
    for w in [9, MK83_WEAPON, MK84_WEAPON] {
        assert!(heavy_bomb(&m, w, 20).0, "weapon {w} on the target");
    }
    // A target class only the heavier bombs harm (a large ship, a submarine pen).
    let cats: Vec<i32> = (0..16)
        .filter(|&c| d.sim.compat_cat(9, c) == 0 && d.sim.compat_cat(MK84_WEAPON, c) > 0)
        .collect();
    assert!(!cats.is_empty());
    let hard = strike(&cats).expect("a hardened target");
    assert!(!heavy_bomb(&hard, 9, 20).0, "a Mk 82 leaves it standing");
    assert!(heavy_bomb(&hard, MK84_WEAPON, 20).0, "a Mk 84 wrecks it");
}

/// Asked for help, the AWACS scrambles a pair of fighters from the friendly field nearest the
/// pilot; they come to him and stay with him. Asked again meanwhile, help is on its way.
#[test]
fn the_awacs_sends_fighters_to_a_pilot_who_asks() {
    use stealth_sim::awacs::{ReinforceReply, SCRAMBLE_TAG};
    use stealth_sim::types::oflags;
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    for o in sim.objects_mut().iter_mut() {
        o.flags &= !(oflags::AIRFIELD | oflags::CARRIER);
    }
    // A friendly field 20 km south of him.
    let south = (20_000.0 / aaa::M_PER_MAP) as i32;
    let field = 5;
    {
        let o = &mut sim.objects_mut()[field];
        o.flags = oflags::AIRFIELD | oflags::FRIENDLY;
        o.x = mx;
        o.y = my + south;
    }
    let mut p = player_at(mx, my, 8000, 0x4000, 300);
    sim.step(&p, 15);
    let reply = sim.request_reinforcements(me);
    let ReinforceReply::Scrambling { n: 2, from, .. } = reply else { panic!("{reply:?}") };
    assert_eq!(from, field as i32);
    let ev = sim.step(&p, 15);
    assert!(ev.iter().any(|e| matches!(e, SimEvent::AwacsReply { reply: r } if *r == reply)));
    let sent: Vec<usize> = (0..sim.flights().len())
        .filter(|&i| sim.campaign_flight(i).is_some_and(|f| f.tag & 0xFFFF_0000 == SCRAMBLE_TAG))
        .collect();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(sim.request_reinforcements(me), ReinforceReply::EnRoute);
    // He flies a wide circle while they come; over the last three minutes they orbit him as
    // an escort does.
    let mut sum = 0.0;
    let mut n = 0.0;
    for f in 0..15 * 60 * 6 {
        if f % 15 == 0 {
            p.heading = p.heading.wrapping_add(110);
        }
        wing_step(&mut sim, &mut p);
        if f >= 15 * 60 * 3 {
            for &i in &sent {
                let (along, right) = unit_offset(&sim, &p, i);
                sum += along.hypot(right);
                n += 1.0;
            }
        }
    }
    assert!(sum / n < 12_000.0, "{:.0} m away", sum / n);
}

/// A friendly fighter already up near the pilot is turned toward him rather than a pair
/// scrambled.
#[test]
fn the_awacs_commits_a_fighter_already_up() {
    use stealth_sim::ai_loadout::FighterTask;
    use stealth_sim::awacs::{PILOT_QUARRY, ReinforceReply};
    use stealth_sim::types::oflags;
    let d = data();
    let (m, mut sim) = aaa_mission(d);
    let (mx, my) = sandbox(&mut sim, &m);
    let me = sim.active_pilot();
    let south = (30_000.0 / aaa::M_PER_MAP) as i32;
    let field = 5;
    {
        let o = &mut sim.objects_mut()[field];
        o.flags = oflags::AIRFIELD | oflags::FRIENDLY;
        o.x = mx;
        o.y = my + south;
    }
    // The bookkeeping that hosts it (a wingman's request sets it up).
    sim.request_wingman(me, stealth_sim::ai_missions::F16);
    let cap = sim.spawn_fighter(field, mx, my + south, 0x1234, true, FighterTask::Cap);
    let mut p = player_at(mx, my, 8000, 0x4000, 300);
    for _ in 0..15 * 60 {
        sim.step(&p, 15);
        p.y = player_at(mx, my, 0, 0, 0).y;
    }
    assert!(sim.flights()[cap].flags & stealth_sim::types::fflags::AIRBORNE != 0, "up");
    let reply = sim.request_reinforcements(me);
    let ReinforceReply::Committing { n: 1, km, .. } = reply else { panic!("{reply:?}") };
    assert!(km < 60, "{km} km");
    let f = sim.campaign_flight(cap).unwrap();
    assert_eq!(f.hunt, Some(PILOT_QUARRY + me as u32));
    assert_eq!(f.task, FighterTask::Patrol);
}

/// One frame of a slow lead: moved on his heading at his speed from `at` (wu east, north;
/// finer than his state's whole units, which a taxiing lead would not leave sideways).
fn taxi_step(sim: &mut Sim, p: &mut PlayerState, at: &mut (f64, f64)) {
    sim.step(p, 15);
    let h = p.heading as f64 * std::f64::consts::TAU / 65536.0;
    let d = (p.velocity as f64 / 16.0) / 15.0;
    at.0 += h.sin() * d;
    at.1 += h.cos() * d;
    (p.x, p.y) = (at.0.round() as i32, at.1.round() as i32);
}

/// The lead (a scripted taxi) heads for (`e`, `n`) m at `ms` m/s, turning only as he rolls (at
/// most a 12 m radius): true once within 6 m of it.
fn taxi_lead_to(p: &mut PlayerState, e: f64, n: f64, ms: f64) -> bool {
    let m = aaa::M_PER_MAP / 32.0;
    let (de, dn) = (e - p.x as f64 * m, n - p.y as f64 * m);
    if de.hypot(dn) < 6.0 {
        return true;
    }
    let tau = std::f64::consts::TAU;
    let h = p.heading as f64 * tau / 65536.0;
    let off = (de.atan2(dn) - h + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
    let v = p.velocity as f64 / 16.0 * m;
    let step = v / 12.0 / 15.0;
    let h = h + off.clamp(-step, step);
    p.heading = ((h.rem_euclid(tau)) / tau * 65536.0).round() as i32 as u16;
    p.velocity = (ms / m * 16.0).round() as u16;
    false
}

/// Started on the apron (`SimOptions::apron_start`): the lead parks on a free spot facing the
/// runway, his three wingmen on the spots next to his; they wait while he waits, taxi out behind
/// him one after the other (never close to each other, turning only as they roll), line up
/// behind him on the runway, and roll one after the other after him and get up.
#[test]
fn wingmen_taxi_out_from_the_apron_behind_their_lead() {
    use stealth_sim::wingman::WingPhase;
    let d = data();
    let mut sim = runway_sandbox(d);
    let r = sim.runways()[0];
    let m = aaa::M_PER_MAP / 32.0;
    // The base whose apron is nearest the runway's middle.
    let near = |e: f64, n: f64| (e - r.c.0).hypot(n - r.c.1);
    let base = (1..sim.objects().len())
        .filter(|&b| sim.objects()[b].flags & oflags::AIRFIELD != 0)
        .min_by_key(|&b| {
            let o = sim.objects()[b];
            near(o.x as f64 * aaa::M_PER_MAP, (0x8000 - o.y) as f64 * aaa::M_PER_MAP) as i64
        })
        .expect("an airfield");
    let me = sim.active_pilot();
    let mut p = sim.apron_start_at(base, me).expect("a free apron spot");
    let all = sim.parking_spots().to_vec();
    let spot = |x: f64, y: f64| all.iter().copied().find(|s| (s.at.0 - x).hypot(s.at.1 - y) < 1.0);
    let lead_spot = spot(p.x as f64 * m, p.y as f64 * m).expect("on a spot");
    assert_eq!(p.heading as i32, stealth_sim::apron::heading_of(lead_spot.dir));
    p.on_ground = true;
    p.gear_up = false;
    p.velocity = 0;
    sim.request_wingmen(me, stealth_sim::ai_missions::F16, 3);
    wing_step(&mut sim, &mut p);
    let wings = sim.wingmen_of(me);
    assert_eq!(wings.len(), 3);
    let at = |sim: &Sim, i: usize| {
        let u = sim.flights()[i];
        (u.wx as f64 * m, (0x10_0000 - u.wy) as f64 * m)
    };
    let mut spots = vec![lead_spot.at];
    for &i in &wings {
        let (e, n) = at(&sim, i);
        let s = spot(e, n).unwrap_or_else(|| panic!("{i} not on a spot: {e:.0} {n:.0}"));
        assert!(!spots.contains(&s.at), "{i} on a taken spot");
        assert!(near(e, n) < 2000.0);
        spots.push(s.at);
        let w = sim.campaign_flight(i).and_then(|f| f.wing);
        assert_eq!(w.map(|w| w.phase), Some(WingPhase::Taxi));
    }
    let start: Vec<(i32, i32, i32)> = wings
        .iter()
        .map(|&i| (sim.flights()[i].wx, sim.flights()[i].wy, sim.flights()[i].heading))
        .collect();
    // He waits: so do they.
    for _ in 0..15 * 10 {
        wing_step(&mut sim, &mut p);
    }
    for (k, &i) in wings.iter().enumerate() {
        let u = sim.flights()[i];
        assert_eq!((u.wx, u.wy, u.heading), start[k], "{k} moved while he waited");
    }
    // His taxi: onto the runway's centreline, down it to near its end, a U-turn, lined up.
    let (ax, perp) = (r.axis, (-r.axis.1, r.axis.0));
    let pt = |along: f64, across: f64| {
        (r.c.0 + ax.0 * along + perp.0 * across, r.c.1 + ax.1 * along + perp.1 * across)
    };
    let rel = (lead_spot.at.0 - r.c.0, lead_spot.at.1 - r.c.1);
    let s_along = rel.0 * ax.0 + rel.1 * ax.1;
    let taxiway = (rel.0 * perp.0 + rel.1 * perp.1) * 0.5;
    let end = -r.half_len;
    let route = [
        (pt(s_along, taxiway), 8.0),
        (pt(end + 60.0, taxiway), 8.0),
        (pt(end + 40.0, 0.0), 4.0),
        (pt(end + 120.0, 0.0), 4.0),
    ];
    let mut leg = 0;
    let mut moved = [false; 3];
    let mut last = start.clone();
    let check = |sim: &Sim, p: &PlayerState, f: usize, last: &mut Vec<(i32, i32, i32)>| {
        for (k, &i) in wings.iter().enumerate() {
            let u = sim.flights()[i];
            assert_eq!(u.flags & fflags::DESTROYED, 0, "{k} crashed");
            if sim.campaign_flight(i).and_then(|f| f.wing).map(|w| w.phase) == Some(WingPhase::Taxi)
            {
                assert!(u.speed > 0 || u.heading == last[k].2, "{f}: {k} turned on the spot");
                let v = u.speed as f64 * m;
                assert!(v < 11.0, "{f}: {k} taxies at {v:.1} m/s");
            }
            last[k] = (u.wx, u.wy, u.heading);
            let (e, n) = at(sim, i);
            let lead = (p.x as f64 * m, p.y as f64 * m);
            let others = wings.iter().filter(|&&j| j != i).map(|&j| at(sim, j));
            for (o, (oe, on)) in others.chain([lead]).enumerate() {
                let d = (e - oe).hypot(n - on);
                let phases: Vec<_> = wings
                    .iter()
                    .map(|&j| {
                        let w = sim.campaign_flight(j).and_then(|f| f.wing).map(|w| w.phase);
                        (w, sim.flights()[j].speed, unit_offset(sim, p, j))
                    })
                    .collect();
                assert!(d > 12.0, "{f}: {k} {d:.0} m from {o} {phases:?} lead v {}", p.velocity);
            }
        }
    };
    let mut fine = (p.x as f64, p.y as f64);
    for f in 0..15 * 400 {
        if leg < route.len() {
            let ((e, n), v) = route[leg];
            if taxi_lead_to(&mut p, e, n, v) {
                leg += 1;
            }
        } else {
            p.velocity = 0;
        }
        taxi_step(&mut sim, &mut p, &mut fine);
        for (k, &i) in wings.iter().enumerate() {
            moved[k] |= (sim.flights()[i].wx, sim.flights()[i].wy) != (start[k].0, start[k].1);
        }
        check(&sim, &p, f, &mut last);
        if leg == route.len() && f > 15 * 200 {
            break;
        }
    }
    assert_eq!(leg, route.len(), "the lead never got to the runway");
    assert!(moved.iter().all(|&m| m), "{moved:?}");
    // Waiting lined up: behind him on the runway or its way there, one after the other.
    for _ in 0..15 * 40 {
        p.velocity = 0;
        wing_step(&mut sim, &mut p);
        check(&sim, &p, 0, &mut last);
    }
    // Behind him (on the runway, or round the corner onto it), each farther from him than the
    // one before and well clear of it.
    let behind: Vec<(f64, f64)> = wings.iter().map(|&i| unit_offset(&sim, &p, i)).collect();
    let far: Vec<f64> = behind.iter().map(|o| o.0.hypot(o.1)).collect();
    assert!(behind.iter().all(|o| o.0 < -20.0), "{behind:?}");
    assert!(far.windows(2).all(|w| w[1] > w[0]) && far[2] < 300.0, "{behind:?}");
    for w in behind.windows(2) {
        assert!((w[1].0 - w[0].0).hypot(w[1].1 - w[0].1) > 25.0, "{behind:?}");
    }
    // The roll: 8 kt/s to 150 kt, then up at 20 ft/s. Each rolls for the take-off (past a
    // taxi's pace) some seconds after the one before.
    let mut rolled = [None; 3];
    p.heading = ((ax.0.atan2(ax.1) / std::f64::consts::TAU * 65536.0).round() as i32) as u16;
    for f in 0..15 * 150 {
        if p.on_ground {
            p.velocity += 8 * 27 / 15;
            p.on_ground = p.velocity < 150 * 27;
        } else {
            p.altitude += 2;
            p.height = p.altitude;
            p.gear_up = p.height > 100;
        }
        wing_step(&mut sim, &mut p);
        for (k, &i) in wings.iter().enumerate() {
            let u = sim.flights()[i];
            if rolled[k].is_none() && u.speed as f64 * m > 20.0 {
                rolled[k] = Some(f);
            }
            assert_eq!(u.flags & fflags::DESTROYED, 0, "{k} crashed");
        }
    }
    let r = rolled.map(|r| r.expect("rolled"));
    assert!(r[0] > 15 * 7 && r[1] > r[0] + 15 * 4 && r[2] > r[1] + 15 * 4, "{rolled:?}");
    for &i in &wings {
        let w = sim.campaign_flight(i).and_then(|f| f.wing);
        assert_eq!(w.map(|w| w.phase), Some(WingPhase::Air), "{i} still on the track");
    }
}

/// `SimOptions::apron_start`: the player starts on an apron spot of his base facing the runway,
/// not lined up on it; without it, on the runway as ever.
#[test]
fn the_player_starts_on_the_apron_with_apron_start() {
    let d = data();
    let (_, lined) = aaa_mission_with(d, SimOptions::default());
    let (_, apron) = aaa_mission_with(d, SimOptions { apron_start: true, ..Default::default() });
    let (a, b) = (lined.start_state(), apron.start_state());
    let m = aaa::M_PER_MAP / 32.0;
    let s = apron
        .parking_spots()
        .iter()
        .find(|s| (s.at.0 - b.x as f64 * m).hypot(s.at.1 - b.y as f64 * m) < 1.0)
        .expect("on a spot");
    assert_eq!(b.heading as i32, stealth_sim::apron::heading_of(s.dir));
    let d = ((a.x - b.x) as f64).hypot((a.y - b.y) as f64) * m;
    assert!((100.0..4000.0).contains(&d), "{d:.0} m from the runway start");
    assert!(b.on_ground && b.altitude == 0);
}

/// The guns' radars reach the RWR and the HARM display (which shows the radars whose signal
/// passes a threshold) with the aircraft high above them: a Shilka's Gun Dish and a KS-19
/// battery's Fire Can track it there, no blind cone overhead as the search radars'.
#[test]
fn gun_radars_are_heard_overhead() {
    for kind in [aaa::GroundKind::Zsu, aaa::GroundKind::FireCan] {
        for (alt, north_km) in [(2000u16, 3), (8000, 2), (15000, 1)] {
            let d = data();
            let (m, mut sim) = aaa_mission(d);
            let (x, y) = sandbox(&mut sim, &m);
            sim.set_visual_light(Some(255));
            let unit = |kind, dx: i32, dy: i32| aaa::GroundUnit {
                kind,
                x: x + dx,
                y: y + dy,
                destroyed: false,
                tracking: false,
                aim_az: 0.0,
                aim_el: 0.0,
                burst: 0,
                cooldown: 0,
                rounds: 0,
                fine: None,
                gone: false,
                cut: 0,
            };
            let ks19 = aaa::GroundKind::Ks19;
            *sim.units_mut() = vec![
                unit(ks19, -4, 0),
                unit(ks19, 4, 0),
                unit(ks19, 0, -4),
                unit(ks19, 0, 4),
                unit(kind, 0, 0),
            ];
            let mut signal = -1;
            for _ in 0..15 * 4 {
                let p = player_at(x, y - north_km * 64, alt, 0x4000, 450);
                sim.step(&p, 15);
                let e = sim.emitters().into_iter().find(|e| e.source == EmitterSource::Gun(4));
                signal = signal.max(e.filter(|e| e.tracking).map_or(-1, |e| e.signal));
            }
            assert!(signal >= 20, "{kind:?} at {alt} ft, {north_km} km: signal {signal}");
        }
    }
}
