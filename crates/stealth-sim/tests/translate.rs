//! A theater larger than the classic 512 km: the simulation must behave the same wherever in it
//! things happen. A classic theater and its mission are moved into the north-east quarter of a
//! 1024 km theater (map x past 0x8000, map y negative), the scripted flight is flown there, and
//! every number of what the player sees must be the classic run's, or differ from it by exactly
//! the move in one of the simulation's units. Anything that still wraps at 16 bits, or still
//! takes the theater for 512 km, shows up as another difference.
//!
//! The rolling hills are left out of both runs: their noise is a function of the absolute
//! position, so moved hills are different hills.

use std::fmt::Write;
use std::sync::OnceLock;

use stealth_formats::Span;
use stealth_mission::{GameData, Mission, MissionKind, MissionSettings, Seed};
use stealth_sim::relief::Relief;
use stealth_sim::*;

/// The larger theater and the block (east, north) the classic one goes in.
const SPAN: Span = Span(2);
const BLOCK: (i32, i32) = (1, 1);
/// The move in map units (x east, y south), world units and metres.
const MAP: i32 = 0x8000;
const WU: i32 = 0x10_0000;
const METRES: f64 = 512_000.0;

struct Data {
    sim: SimData,
    gdata: GameData,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut sim = SimData::load_json(&assets.join("sim")).expect("assets/sim");
        for t in &mut sim.theaters {
            t.hills = Default::default();
        }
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

/// A row-major square grid (row 0 north) of `per_block` cells a block, moved into the larger
/// theater; `fill` elsewhere.
fn moved_grid<T: Copy>(old: &[T], per_block: usize, fill: T) -> Vec<T> {
    let n = SPAN.cells(per_block);
    let (col0, row0) =
        (BLOCK.0 as usize * per_block, (SPAN.blocks() - 1 - BLOCK.1) as usize * per_block);
    let mut out = vec![fill; n * n];
    for r in 0..per_block {
        for c in 0..per_block {
            out[(row0 + r) * n + col0 + c] = old[r * per_block + c];
        }
    }
    out
}

/// The theater's data moved into the larger theater.
fn moved_tiles(t: &TheaterTiles) -> TheaterTiles {
    let mut t = t.clone();
    // Tile types with nothing on them, one per level, for the rest of the larger theater.
    let empty1 =
        t.objects[0].len().max(t.grid.lod1.iter().map(|&v| v as usize + 1).max().unwrap_or(0));
    let empty2 = t.grid.lod1.len() / 16;
    let empty3 = t.grid.lod2.len() / 16;
    t.grid.lod1.extend([empty1 as u16; 16]);
    t.grid.lod2.extend([empty2 as u16; 16]);
    // The tile grids count their rows from the south.
    let n = 16 * SPAN.blocks() as usize;
    let mut lod3 = vec![empty3 as u16; n * n];
    for r in 0..16 {
        for c in 0..16 {
            lod3[(BLOCK.1 as usize * 16 + r) * n + BLOCK.0 as usize * 16 + c] =
                t.grid.lod3[r * 16 + c];
        }
    }
    t.grid.lod3 = lod3;
    let n4 = (4 * SPAN.blocks() + 4) as usize;
    t.grid.lod4 = vec![0; n4 * n4];
    t.grid.span = SPAN;
    let (dx, dy) = (BLOCK.0 * MAP, -BLOCK.1 * MAP);
    for town in &mut t.towns {
        town.x += dx;
        town.y += dy;
    }
    let (de, dn) = (BLOCK.0 as f64 * METRES, BLOCK.1 as f64 * METRES);
    for node in &mut t.roads.nodes {
        node.x += de;
        node.y += dn;
    }
    for edge in &mut t.roads.edges {
        if let Some(a) = &mut edge.arch {
            a.0 += de;
            a.1 += dn;
        }
        for p in &mut edge.pts {
            p.0 += de;
            p.1 += dn;
        }
    }
    for h in &mut t.helipads {
        h.0 += BLOCK.0 * WU;
        h.1 -= BLOCK.1 * WU;
    }
    for r in &mut t.runways {
        r.c.0 += de;
        r.c.1 += dn;
    }
    for p in &mut t.parking {
        p.at.0 += de;
        p.at.1 += dn;
    }
    if !t.relief.cells().is_empty() {
        // The cells that are not flat keep their order, so the fine surface follows as it is.
        let bytes = t.relief.bytes();
        let cells = relief::DIM * relief::DIM;
        let mut out = moved_grid(&bytes[..cells], relief::DIM, 0);
        out.extend_from_slice(&bytes[cells..]);
        t.relief = Relief::from_bytes_of(out, SPAN).unwrap();
    }
    t
}

/// The mission moved with its theater.
fn moved_mission(m: &Mission) -> Mission {
    let mut m = m.clone();
    let (dx, dy) = (BLOCK.0 * MAP, -BLOCK.1 * MAP);
    let map = |p: &mut stealth_mission::MapPoint| {
        p.x += dx;
        p.y += dy;
    };
    let flight = |f: &mut stealth_mission::FlightUnit| {
        f.x += dx;
        f.y += dy;
        f.xp += BLOCK.0 * WU;
        f.yp -= BLOCK.1 * WU;
    };
    for o in &mut m.world.objects {
        o.x += dx;
        o.y += dy;
    }
    m.world.flights.iter_mut().for_each(flight);
    if let Some(s) = &mut m.special_aircraft {
        flight(&mut s.flight);
    }
    m.waypoints.iter_mut().for_each(map);
    for p in [
        &mut m.primary.position,
        &mut m.secondary.position,
        &mut m.takeoff.position,
        &mut m.landing.position,
    ] {
        map(p);
    }
    m.start_position.x += BLOCK.0 * WU;
    m.start_position.y += BLOCK.1 * WU;
    // The rest of the larger theater is nobody's.
    m.world.grid = moved_grid(&m.world.grid, 16, 3);
    m.world.span = SPAN;
    m
}

/// What the player sees in a frame, positions and all.
fn frame_line(sim: &Sim, events: &[SimEvent]) -> String {
    let mut s = String::new();
    for e in events {
        let _ = write!(s, "{e:?};");
    }
    let _ = write!(
        s,
        "|p {:?} emv {} dmg {:?} l {:?} t {:?} st {:?} gun {} {:?} abs {} ch {:?} ob {:?}",
        sim.player(),
        sim.emv(),
        sim.damage_effects(),
        sim.lights(),
        sim.targeting(),
        sim.stores(),
        sim.gun_ammo(),
        sim.bays(),
        sim.player_absent(),
        sim.chute(),
        sim.objectives(),
    );
    let _ =
        write!(s, "|em {:?} sb {:?} arc {:?}", sim.emitters(), sim.signal_bars(), sim.radar_arc());
    for (k, m, _, _) in sim.active_projectiles() {
        let _ = write!(s, "|m{k} {m:?}");
    }
    let (b, nb) = sim.bullets();
    for (k, r) in b.iter().enumerate().filter(|(_, r)| r.x != 0) {
        let _ = write!(s, "|b{k}/{nb} {r:?}");
    }
    for c in sim.countermeasures() {
        let _ = write!(s, "|c {c:?}");
    }
    for (i, u, _) in sim.active_aircraft() {
        let _ = write!(s, "|a{i} {u:?}");
    }
    for (i, o) in sim.objects().iter().enumerate().skip(1) {
        let _ = write!(s, "|o{i} {o:?}");
    }
    for u in sim.units() {
        let _ = write!(s, "|u {u:?}");
    }
    let _ = write!(
        s,
        "|w {:?} {:?} {:?} td {:?}",
        sim.wreck(),
        sim.alarm_state(),
        sim.identification(),
        sim.tile_damage()
    );
    s
}

/// The scripted flight of the parity test: climb out towards the primary, then the secondary,
/// with random commands.
fn scripted(sim: &mut Sim, m: &Mission, seed: u32, frames: usize) -> Vec<String> {
    let trig = &data().sim.trig;
    let mut p = sim.start_state();
    let mut rng = Rng::new(seed);
    let (mut wx, mut wy) = (p.x as i64, p.y as i64);
    let mut alt = 0i32;
    let mut trace = Vec::new();
    for f in 0..frames {
        let wp = m.waypoints[if f < frames / 2 { 1 } else { 2 }];
        let (tx, ty) = Sim::map_to_world(wp.x, wp.y);
        let h = stealth_sim::math::bearing(
            ((tx as i64 - wx) >> 6) as i32,
            ((ty as i64 - wy) >> 6) as i32,
        );
        p.heading = h as u16;
        alt = (alt + 20).min(if f < frames * 2 / 3 { 3000 } else { 300 });
        p.altitude = alt as u16;
        p.height = alt as u16;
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
            trigger: r % 11 == 0,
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
        let ev = sim.step(&p, 15);
        trace.push(frame_line(sim, &ev));
        if sim.mission_end().is_some() || sim.player_absent() {
            break;
        }
    }
    trace
}

/// A line cut into its numbers and the text between them.
fn tokens(line: &str) -> Vec<&str> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let (mut i, mut start) = (0, 0);
    while i < b.len() {
        let neg = b[i] == b'-' && b.get(i + 1).is_some_and(u8::is_ascii_digit);
        if b[i].is_ascii_digit() || neg {
            // Not part of a word (a field or type name with a digit in it).
            let word = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
            let mut j = i + 1;
            while j < b.len()
                && (b[j].is_ascii_digit()
                    || (b[j] == b'.' && b.get(j + 1).is_some_and(u8::is_ascii_digit)))
            {
                j += 1;
            }
            if !word {
                out.push(&line[start..i]);
                out.push(&line[i..j]);
                start = j;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out.push(&line[start..]);
    out
}

/// Whether a number of the moved run is the classic run's, moved or not.
fn same(classic: &str, moved: &str) -> bool {
    if classic == moved {
        return true;
    }
    let (Ok(a), Ok(b)) = (classic.parse::<f64>(), moved.parse::<f64>()) else { return false };
    let d = (b - a).abs();
    // Map units, world units, gun rounds' fine units, metres, decimetres; the columns and rows
    // of the level 1 and 2 tiles and the debrief log's squares (256 and 64 a block).
    let moves = [MAP as f64, WU as f64, WU as f64 * 256.0, METRES, METRES * 10.0, 256.0, 64.0];
    let float = classic.contains('.') || moved.contains('.');
    // A 32-bit float so far out holds its metres to about 6 cm.
    let slack = if float { 0.2 } else { 0.0 };
    d <= slack || moves.iter().any(|m| (d - m).abs() <= slack)
}

fn compare(name: &str, classic: &[String], moved: &[String]) {
    for (f, (a, b)) in classic.iter().zip(moved).enumerate() {
        let (ta, tb) = (tokens(a), tokens(b));
        let ok = ta.len() == tb.len()
            && ta
                .iter()
                .zip(&tb)
                .enumerate()
                .all(|(k, (x, y))| if k % 2 == 0 { x == y } else { same(x, y) });
        if !ok {
            let k = ta
                .iter()
                .zip(&tb)
                .enumerate()
                .position(|(k, (x, y))| if k % 2 == 0 { x != y } else { !same(x, y) })
                .unwrap_or(ta.len().min(tb.len()));
            let near = |t: &[&str]| t[k.saturating_sub(30)..(k + 6).min(t.len())].concat();
            panic!(
                "{name}: frame {f} differs\n classic: ...{}\n moved:   ...{}",
                near(&ta),
                near(&tb)
            );
        }
    }
    assert_eq!(classic.len(), moved.len(), "{name}: one run ended early");
}

fn run(name: &str, theater: usize, k: u16, opponents: u8, opts: SimOptions, frames: usize) {
    let d = data();
    let m = mission(d, theater, 0x100 + theater as u16 * 7 + k, opponents);
    let seed = theater as u32 * 77 + k as u32;
    let mut sim = Sim::with_options(&d.sim, &m, opts.clone());
    let classic = scripted(&mut sim, &m, seed, frames);

    let mut far = d.sim.clone();
    far.theaters[theater] = moved_tiles(&d.sim.theaters[theater]);
    let m = moved_mission(&m);
    let mut sim = Sim::with_options(&far, &m, opts);
    let moved = scripted(&mut sim, &m, seed, frames);
    compare(name, &classic, &moved);
}

#[test]
fn a_moved_theater_flies_the_same_classic() {
    for th in 0..9 {
        run(&format!("classic-{th}"), th, 0, 0, SimOptions::default(), 15 * 600);
        run(&format!("classic-opp-{th}"), th, 1, 3, SimOptions::default(), 15 * 600);
    }
}

#[test]
fn a_moved_theater_flies_the_same_realistic() {
    for th in 0..9 {
        let opts = SimOptions {
            realistic_damage: true,
            realistic_guidance: true,
            air_defence: true,
            ..Default::default()
        };
        run(&format!("realistic-{th}"), th, 2, 2, opts, 15 * 600);
        let opts = SimOptions {
            realistic_guidance: true,
            realistic_ai_flight: true,
            ..Default::default()
        };
        run(&format!("ai-flight-{th}"), th, 3, 3, opts, 15 * 600);
    }
}

/// The parity test's campaign: sorties from a friendly base towards the front, the war going on.
fn campaign(sim_data: &SimData, m: &Mission) -> Vec<String> {
    let opts = SimOptions {
        campaign: true,
        air_defence: true,
        realistic_guidance: true,
        ..Default::default()
    };
    let mut sim = Sim::with_options(sim_data, m, opts);
    let base = (3..sim.objects().len())
        .find(|&i| sim.objects()[i].flags & 0xF0F == 0x401)
        .expect("friendly base");
    let enemy = (3..sim.objects().len())
        .find(|&i| sim.objects()[i].flags & 0xF0F == 0x001)
        .expect("enemy base");
    let mut trace = Vec::new();
    let idle = PlayerState { on_ground: true, fuel: 10000, ..Default::default() };
    for round in 0..2u32 {
        for n in 0..2 {
            sim.spawn_insertion(base, enemy, 10 + round * 4 + n, n as usize);
        }
        let t = sim.objects()[base];
        sim.spawn_fighter(
            enemy,
            t.x,
            t.y,
            20 + round,
            false,
            stealth_sim::ai_loadout::FighterTask::Patrol,
        );
        for _ in 0..15 * 30 {
            let ev = sim.step(&idle, 15);
            trace.push(frame_line(&sim, &ev));
        }
        let _ = sim.respawn_player(base, Some((2, enemy)));
        sim.set_loadout(&[(6, 1), (1, 2), (6, 1), (-1, 0)]);
        let mut target = m.clone();
        let e = sim.objects()[enemy];
        target.waypoints[1] = stealth_mission::MapPoint { x: e.x, y: e.y };
        target.waypoints[2] = target.waypoints[1];
        trace.extend(scripted(&mut sim, &target, 900 + round, 15 * 400));
        if !sim.player_absent() {
            sim.end_sortie(7);
            let ev = sim.take_events();
            trace.push(frame_line(&sim, &ev));
        }
    }
    for _ in 0..15 * 60 {
        let ev = sim.step(&idle, 15);
        trace.push(frame_line(&sim, &ev));
    }
    trace
}

#[test]
fn a_moved_theater_fights_the_same_campaign() {
    let d = data();
    for theater in [3, 0, 8] {
        let s = MissionSettings {
            theater,
            roe: 2,
            opponents: 2,
            kind: MissionKind::Strike,
            ..Default::default()
        };
        let mut m = stealth_mission::generate(&d.gdata, &s, Seed::Srand(77)).unwrap();
        m.world = d.gdata.theaters[theater].world.clone();
        m.weather = Default::default();
        let classic = campaign(&d.sim, &m);
        let mut far = d.sim.clone();
        far.theaters[theater] = moved_tiles(&d.sim.theaters[theater]);
        let moved = campaign(&far, &moved_mission(&m));
        compare(&format!("campaign-{theater}"), &classic, &moved);
    }
}
