//! `--screenshot <file.png> [--shot-frames N | --shot-time S]`: save a screenshot after N frames
//! (or once the aircraft's flight time reaches S seconds) and exit. Used for automated visual
//! checks. A `Screenshot` step in a `--script` takes it at that moment instead. The MFD panels'
//! windows (`mfd_windows`) are saved beside it, `<file>_mfd1.png`.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::flight::{Aircraft, Player};
use crate::mfd_windows::PanelWindow;

pub struct AutoShotPlugin {
    pub path: String,
    pub frames: u32,
    pub time: Option<f32>,
    /// `--shots t1,t2,..`: several screenshots at these flight times, with `--freecam` seconds
    /// after the first `--blast` (`<path>_NN.png`).
    pub times: Vec<f32>,
}

/// Set by the test script (`Screenshot` step) to take the screenshot now.
#[derive(Resource, Default)]
pub struct ShotRequest(pub bool);

#[derive(Resource)]
struct AutoShot {
    path: String,
    frames: u32,
    time: Option<f32>,
    taken: Option<u32>,
    debrief: bool,
}

impl Plugin for AutoShotPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AutoShot {
            path: self.path.clone(),
            frames: self.frames,
            time: self.time,
            taken: None,
            debrief: std::env::args().any(|a| a == "--shot-debrief"),
        })
        .init_resource::<ShotRequest>();
        if self.times.is_empty() {
            app.add_systems(Update, shoot);
        } else {
            app.insert_resource(Series {
                path: self.path.clone(),
                times: self.times.clone(),
                next: 0,
                done_frame: None,
            })
            .add_systems(Update, shoot_series);
        }
    }
}

/// Saves the pictures of the game's window (at `path`) and the MFD panels'.
fn save(commands: &mut Commands, path: &str, panels: &Query<(Entity, &PanelWindow)>) {
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.to_owned()));
    let stem = path.trim_end_matches(".png");
    for (window, panel) in panels {
        commands
            .spawn(Screenshot::window(window))
            .observe(save_to_disk(format!("{stem}_mfd{}.png", panel.0 + 1)));
    }
}

fn shoot(
    mut commands: Commands,
    mut shot: ResMut<AutoShot>,
    mut frame: Local<u32>,
    aircraft: Query<&Aircraft, With<Player>>,
    panels: Query<(Entity, &PanelWindow)>,
    request: Res<ShotRequest>,
    mut exit: MessageWriter<AppExit>,
    state: Res<State<crate::settings::AppState>>,
) {
    // `--shot-debrief`: the frames count from the debrief on.
    if shot.debrief && *state.get() != crate::settings::AppState::Debrief {
        return;
    }
    *frame += 1;
    let due = request.0
        || match shot.time {
            Some(t) => aircraft.single().is_ok_and(|a| a.time >= t),
            None => *frame >= shot.frames,
        };
    match shot.taken {
        None if due => {
            save(&mut commands, &shot.path, &panels);
            shot.taken = Some(*frame);
        }
        Some(t) if *frame > t + 10 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

/// Parses `--screenshot` / `--shot-frames` / `--shot-time` from the command line.
#[derive(Resource)]
struct Series {
    path: String,
    times: Vec<f32>,
    next: usize,
    done_frame: Option<u32>,
}

fn shoot_series(
    mut commands: Commands,
    mut s: ResMut<Series>,
    mut frame: Local<u32>,
    aircraft: Query<&Aircraft, With<Player>>,
    (blast, time): (Res<crate::explosions::TestBlast>, Res<Time>),
    panels: Query<(Entity, &PanelWindow)>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    if let Some(f) = s.done_frame {
        if *frame > f + 10 {
            exit.write(AppExit::Success);
        }
        return;
    }
    // (`--freecam`: seconds after the test blast.)
    let t = aircraft.single().map(|a| a.time).ok().or(blast.0.map(|at| time.elapsed_secs() - at));
    if t.is_some_and(|t| t >= s.times[s.next]) {
        let stem = s.path.trim_end_matches(".png");
        save(&mut commands, &format!("{stem}_{:02}.png", s.next + 1), &panels);
        s.next += 1;
        if s.next == s.times.len() {
            s.done_frame = Some(*frame);
        }
    }
}

pub fn from_args() -> Option<AutoShotPlugin> {
    let args: Vec<String> = std::env::args().collect();
    let get = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let path = get("--screenshot")?;
    let frames = get("--shot-frames").and_then(|s| s.parse().ok()).unwrap_or(90);
    let time = get("--shot-time").and_then(|s| s.parse().ok());
    let times = get("--shots")
        .map(|v| v.split(',').filter_map(|t| t.parse().ok()).collect())
        .unwrap_or_default();
    Some(AutoShotPlugin { path, frames, time, times })
}
