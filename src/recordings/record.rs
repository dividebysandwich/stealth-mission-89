//! Writes every flight to a recording while it is flown (`Settings::auto_record`): a file per
//! mission or campaign sortie, on the disk as far as it was flown whatever ends the game.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use bevy::prelude::*;

use super::acmi::{Cockpit, cockpit_line, gun_line, sound_line};
use super::{GameType, Named};
use crate::campaign::{ActiveCampaign, Phase};
use crate::combat::{Combat, CombatSystems};
use crate::mfd::MissionClock;
use crate::mission::ActiveMission;
use crate::settings::{AppState, Settings};
use crate::sound::{CiwsReport, CockpitLoops, GunReport, PlaySound};
use crate::tacview::{AcmiWriter, OWN};
use crate::world::TileOverrides;

pub(super) struct RecordPlugin;

impl Plugin for RecordPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Recorder>()
            .add_systems(Update, record.after(CombatSystems).run_if(in_state(AppState::Flight)))
            .add_systems(OnExit(AppState::Flight), stop);
    }
}

/// How often (s) what was written is handed to the system, and the sky's clock noted.
const FLUSH_EVERY: f32 = 5.0;
const CLOCK_EVERY: f32 = 30.0;
/// A flight ended before this long (s) is no recording worth keeping.
const SHORTEST: f32 = 5.0;
/// The mission's text goes in lines of this many characters.
const LINE: usize = 2000;

#[derive(Resource, Default)]
struct Recorder {
    tape: Option<Tape>,
    /// Recording failed (a full disk): no more in this flight.
    failed: bool,
}

/// The recording being written.
struct Tape {
    file: BufWriter<std::fs::File>,
    path: PathBuf,
    writer: AcmiWriter,
    /// The tile objects' states written.
    tiles: HashMap<(usize, i32, i32, u16), i32>,
    /// Flown so far, and since the last flush and clock line (s).
    flown: f32,
    flushed: f32,
    clocked: f32,
    /// The soldiers aboard written.
    aboard: usize,
    /// The cockpit's lasting sounds written, and when (flown) each other sound was.
    cockpit: Option<Cockpit>,
    sounded: HashMap<u8, f32>,
}

impl Tape {
    fn start(named: &Named, writer: AcmiWriter) -> std::io::Result<Self> {
        let dir = crate::tacview::folder()
            .ok_or_else(|| std::io::Error::other("no folder for the recordings"))?;
        std::fs::create_dir_all(&dir)?;
        let name = named.file_name();
        let stem = name.trim_end_matches(".acmi");
        // Two in the same second: numbered.
        let mut n = 1;
        let (file, path) = loop {
            let path = match n {
                1 => dir.join(&name),
                _ => dir.join(format!("{stem}-{n}.acmi")),
            };
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(f) => break (f, path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 100 => n += 1,
                Err(e) => return Err(e),
            }
        };
        info!("recording: {}", path.display());
        Ok(Self {
            file: BufWriter::with_capacity(1 << 16, file),
            path,
            writer,
            tiles: HashMap::new(),
            flown: 0.0,
            flushed: 0.0,
            clocked: f32::INFINITY,
            aboard: 0,
            cockpit: None,
            sounded: HashMap::new(),
        })
    }

    /// Closes the file; one of next to nothing goes.
    fn finish(mut self) {
        let _ = self.file.flush();
        drop(self.file);
        if self.flown < SHORTEST {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The mission in the game's own lines.
fn mission_lines(m: &stealth_mission::Mission, out: &mut String) {
    let Ok(json) = serde_json::to_string(m) else { return };
    let mut rest = json.as_str();
    while !rest.is_empty() {
        let mut n = rest.len().min(LINE);
        while !rest.is_char_boundary(n) {
            n -= 1;
        }
        let _ = writeln!(out, "{OWN}mission {}", &rest[..n]);
        rest = &rest[n..];
    }
    let _ = writeln!(out, "{OWN}flown");
}

/// A sound asked for again and again (the alarms) is written this often (s).
const SOUND_AGAIN: f32 = 0.25;

/// What the player hears: read every frame, written or not.
#[derive(bevy::ecs::system::SystemParam)]
struct Heard<'w, 's> {
    sounds: MessageReader<'w, 's, PlaySound>,
    guns: MessageReader<'w, 's, GunReport>,
    ciws: MessageReader<'w, 's, CiwsReport>,
    loops: CockpitLoops<'w, 's>,
    player: Query<'w, 's, &'static crate::flight::Aircraft, With<crate::flight::Player>>,
    engines: Option<Res<'w, crate::flight::FlightConstants>>,
}

impl Heard<'_, '_> {
    fn sounds(&mut self) -> Vec<PlaySound> {
        // (The explosions are heard from the blasts, wherever the camera is.)
        self.sounds.read().copied().filter(|s| s.id != crate::sound::EXPLOSION).collect()
    }

    fn gun_lines(&mut self) -> String {
        let guns = self.guns.read().map(|g| gun_line(Some(g.calibre), g.at));
        let ciws = self.ciws.read().map(|c| gun_line(None, c.at));
        guns.chain(ciws).collect()
    }

    fn cockpit(&self, helicopter: bool) -> Cockpit {
        let (gun, fire, seeker) = self.loops.now();
        let start = self.engines.as_ref().and_then(|k| k.start.as_ref());
        let engine = self.player.single().is_ok_and(|a| match helicopter {
            true => a.rotor_speed() > 0.05,
            false => a.any_engine_running(start),
        });
        Cockpit { gun, fire, seeker, engine }
    }
}

#[allow(clippy::too_many_arguments)]
fn record(
    mut recorder: ResMut<Recorder>,
    settings: Res<Settings>,
    combat: Option<Res<Combat>>,
    mission: Option<Res<ActiveMission>>,
    campaign: Option<Res<ActiveCampaign>>,
    career: Option<Res<crate::career::CareerFlight>>,
    link: Option<Res<crate::net::NetLink>>,
    clock: Res<MissionClock>,
    tiles: Res<TileOverrides>,
    time: Res<Time>,
    mut heard: Heard,
) {
    let recorder = &mut *recorder;
    let (sounds, guns) = (heard.sounds(), heard.gun_lines());
    // On a campaign's board nothing is flown.
    let flying = campaign.as_ref().is_none_or(|c| !matches!(c.phase, Phase::Ops));
    let (Some(combat), Some(mission)) = (combat, mission) else { return };
    if !settings.auto_record || !flying {
        if let Some(t) = recorder.tape.take() {
            t.finish();
        }
        return;
    }
    // A new sortie, the mission flown again.
    if recorder.tape.as_ref().is_some_and(|t| t.writer.restarted(&combat.record))
        && let Some(t) = recorder.tape.take()
    {
        t.finish();
    }
    if recorder.failed || time.delta_secs() <= 0.0 {
        return;
    }
    let mut text = String::new();
    if recorder.tape.is_none() {
        let game = if link.is_some() {
            GameType::Online
        } else if career.is_some() {
            GameType::Career
        } else if campaign.is_some_and(|c| c.quick.is_none()) {
            GameType::Campaign
        } else {
            GameType::Single
        };
        let named = Named {
            theater: mission.0.theater_code.to_ascii_lowercase(),
            game: Some(game),
            started: local_time(),
        };
        let writer = AcmiWriter::from_now(&mission.0, &combat.record).with_own_lines();
        match Tape::start(&named, writer) {
            Ok(t) => {
                recorder.tape = Some(t);
                crate::tacview_terrain::install(&mission.0.theater_code);
            }
            Err(e) => {
                warn!("recording {}: {e}", named.file_name());
                recorder.failed = true;
                return;
            }
        }
    }
    let Some(tape) = recorder.tape.as_mut() else { return };
    let first = tape.clocked == f32::INFINITY;
    let name = settings.aircraft.name();
    tape.writer.advance(&combat.record, &mission.0, &combat.data, name, &mut text);
    if first {
        // (The text starts with the first sample; what is below comes after its header.)
        if text.is_empty() {
            return;
        }
        mission_lines(&mission.0, &mut text);
    }
    let dt = time.delta_secs();
    if let Some(run) = combat.sim.custom_run() {
        for id in run.boarded.iter().skip(tape.aboard) {
            let _ = writeln!(text, "{OWN}pickup {id}");
        }
        tape.aboard = run.boarded.len();
    }
    tape.flown += dt;
    tape.flushed += dt;
    tape.clocked += dt;
    if tape.clocked >= CLOCK_EVERY {
        tape.clocked = 0.0;
        let seconds = clock.start_seconds as f64 + clock.elapsed.unwrap_or(0.0) as f64;
        let _ = writeln!(text, "{OWN}clock {seconds:.1} {:.4}", clock.rate);
    }
    if first || tiles.is_changed() {
        tile_lines(&mut tape.tiles, &tiles.shapes, &mut text);
    }
    for &(x, y, alt, kind) in &combat.explosions {
        let _ = writeln!(text, "{OWN}blast {x} {y} {alt} {kind}");
    }
    for s in sounds {
        let last = tape.sounded.get(&s.id).copied();
        let again = last.is_none_or(|t| tape.flown - t >= SOUND_AGAIN);
        if again || crate::sound::OVERLAPPING.contains(&s.id) {
            tape.sounded.insert(s.id, tape.flown);
            text.push_str(&sound_line(s.id, s.priority));
        }
    }
    text.push_str(&guns);
    let cockpit = heard.cockpit(settings.aircraft.spec().helicopter);
    if tape.cockpit.replace(cockpit) != Some(cockpit) {
        text.push_str(&cockpit_line(cockpit));
    }
    let mut done = tape.file.write_all(text.as_bytes());
    if done.is_ok() && tape.flushed >= FLUSH_EVERY {
        tape.flushed = 0.0;
        done = tape.file.flush();
    }
    if let Err(e) = done {
        warn!("recording {}: {e}", tape.path.display());
        recorder.failed = true;
        recorder.tape = None;
    }
}

/// What changed of the tile objects drawn otherwise than built (destroyed, repaired).
fn tile_lines(
    old: &mut HashMap<(usize, i32, i32, u16), i32>,
    new: &HashMap<(usize, i32, i32, u16), i32>,
    out: &mut String,
) {
    let mut lines: Vec<((usize, i32, i32, u16), Option<i32>)> = new
        .iter()
        .filter(|(k, v)| old.get(k) != Some(v))
        .map(|(&k, &v)| (k, Some(v)))
        .chain(old.keys().filter(|k| !new.contains_key(k)).map(|&k| (k, None)))
        .collect();
    lines.sort_unstable();
    for (k, shape) in lines {
        let (lod, col, row, index) = k;
        match shape {
            Some(s) => {
                old.insert(k, s);
                let _ = writeln!(out, "{OWN}tile {lod} {col} {row} {index} {s}");
            }
            None => {
                old.remove(&k);
                let _ = writeln!(out, "{OWN}tile {lod} {col} {row} {index}");
            }
        }
    }
}

fn stop(mut recorder: ResMut<Recorder>) {
    if let Some(t) = recorder.tape.take() {
        t.finish();
    }
    recorder.failed = false;
}

/// The computer's local date and time.
#[cfg(unix)]
fn local_time() -> super::DateTime {
    // SAFETY: both calls only write to the values given.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return [1970, 1, 1, 0, 0, 0];
        }
        [tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec]
            .map(i64::from)
    }
}

#[cfg(windows)]
fn local_time() -> super::DateTime {
    // SAFETY: a plain structure of numbers, only written by the call.
    let t = unsafe {
        let mut t = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
        t
    };
    [t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond].map(i64::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_lines_say_what_changed() {
        let mut old = HashMap::new();
        let mut new = HashMap::from([((1, 2, 3, 4), 0x105), ((0, -1, 7, 0), 9)]);
        let mut out = String::new();
        tile_lines(&mut old, &new, &mut out);
        assert_eq!(out, "//SM89 tile 0 -1 7 0 9\n//SM89 tile 1 2 3 4 261\n");
        out.clear();
        tile_lines(&mut old, &new, &mut out);
        assert!(out.is_empty());
        new.remove(&(1, 2, 3, 4));
        tile_lines(&mut old, &new, &mut out);
        assert_eq!(out, "//SM89 tile 1 2 3 4\n");
        assert_eq!(old, new);
    }

    #[test]
    fn local_time_is_a_date() {
        let [y, m, d, h, ..] = local_time();
        assert!(y >= 2026 && (1..=12).contains(&m) && (1..=31).contains(&d) && h < 24);
    }
}
