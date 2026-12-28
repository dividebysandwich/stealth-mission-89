//! `--menu-video <file> [--menu-video-seconds <s>] [--menu-video-fps <n>]`: records the main
//! menu's scenes (menu_scene/) without the menu over them, 16:9 (1920x1080, or
//! `--window-size`), for the web page's video background, then exits.
//!
//! The scenes are drawn at the ULTRA preset with the pipelines built before a frame is drawn
//! (no object is missing while its shader compiles), and the warm-up's scenes play first. The
//! clock steps exactly one video frame a frame while recording, so however slowly frames are
//! drawn and encoded the video plays at its own pace. Frames of a scene still waiting for its
//! things (an empty world) are left out: the video cuts from one scene to the next.
//!
//! The frames go to `ffmpeg` (on the PATH): `.mp4`/`.mov`/`.mkv` get H.264 at a high quality
//! (for later processing), `.webm` VP9, a name with `%05d` an image sequence.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, SyncSender};
use std::thread::JoinHandle;
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;

/// The size of the video, and of a hidden window, unless `--window-size` gives another.
pub const SIZE: (u32, u32) = (1920, 1080);
const SECONDS: f32 = 30.0;
const FPS: u32 = 30;

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

/// The file asked for (`--menu-video`).
pub fn path() -> Option<String> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    static PATH: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| arg("--menu-video")).clone()
}

/// A menu video is being recorded.
pub fn asked() -> bool {
    path().is_some()
}

/// `--window-size WxH`, else `SIZE` for a video or a hidden window.
pub fn window_size() -> Option<(u32, u32)> {
    arg("--window-size")
        .and_then(|v| {
            let (a, b) = v.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .or((asked() || crate::fullscreen::hidden()).then_some(SIZE))
}

pub struct MenuVideoPlugin;

impl Plugin for MenuVideoPlugin {
    fn build(&self, app: &mut App) {
        let Some(path) = path() else { return };
        let fps = arg("--menu-video-fps").and_then(|v| v.parse().ok()).unwrap_or(FPS).max(1);
        let seconds =
            arg("--menu-video-seconds").and_then(|v| v.parse().ok()).unwrap_or(SECONDS).max(0.1);
        let (w, h) = window_size().unwrap_or(SIZE);
        app.insert_resource(Recorder {
            path,
            fps,
            size: UVec2::new(w, h),
            frames: (seconds * fps as f32).round() as u64,
            requested: 0,
            settled: 0,
            writer: None,
            received: 0,
            failed: false,
        })
        .add_systems(Update, (hide_menu, record).chain())
        .add_observer(captured);
    }
}

#[derive(Resource)]
struct Recorder {
    path: String,
    fps: u32,
    /// The video's size (frames of another size are scaled and cropped to it).
    size: UVec2,
    /// Frames wanted, frames asked of the renderer, frames back from it.
    frames: u64,
    requested: u64,
    received: u64,
    /// Frames the scene has been there with the clock stepping a video frame each.
    settled: u32,
    writer: Option<Writer>,
    failed: bool,
}

struct Writer {
    tx: SyncSender<Frame>,
    thread: JoinHandle<Result<(), String>>,
}

struct Frame {
    index: u64,
    size: UVec2,
    bgra: bool,
    data: Vec<u8>,
}

/// A frame asked for, its number in the video.
#[derive(Component)]
struct VideoFrame(u64);

/// The menu (its egui camera) is not drawn over the scene.
fn hide_menu(mut cams: Query<&mut Camera, With<crate::menu::MenuCamera>>) {
    for mut c in &mut cams {
        if c.is_active {
            c.is_active = false;
        }
    }
}

fn record(
    mut commands: Commands,
    mut rec: ResMut<Recorder>,
    director: Option<Res<crate::menu_scene::director::Director>>,
    mut strategy: ResMut<TimeUpdateStrategy>,
    mut exit: MessageWriter<AppExit>,
    mut waited: Local<f32>,
    time: Res<Time<Real>>,
) {
    if rec.failed {
        exit.write(AppExit::error());
        return;
    }
    if rec.requested >= rec.frames {
        // All asked for: once they are back, the file is finished.
        if rec.received >= rec.frames {
            *strategy = TimeUpdateStrategy::Automatic;
            let ok = rec.writer.take().is_none_or(|w| {
                drop(w.tx);
                match w.thread.join() {
                    Ok(Ok(())) => true,
                    Ok(Err(e)) => {
                        error!("menu video: {e}");
                        false
                    }
                    Err(_) => false,
                }
            });
            if ok {
                info!("menu video: {} frames saved to {}", rec.frames, rec.path);
                exit.write(AppExit::Success);
            } else {
                exit.write(AppExit::error());
            }
        } else {
            *waited += time.delta_secs();
            if *waited > 60.0 {
                error!("menu video: frames never came back from the renderer");
                exit.write(AppExit::error());
            }
        }
        return;
    }
    // The scenes once warmed up, while one's things are there; while one waits for them the
    // clock runs on its own (they may never come: the scene gives up after a while).
    let on = director.is_some_and(|d| d.warming().is_none() && d.spawned);
    if !on {
        rec.settled = 0;
        *strategy = TimeUpdateStrategy::Automatic;
        return;
    }
    *strategy = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / rec.fps as f64));
    // (Two frames for the scene's things to be placed and the clock to step evenly.)
    rec.settled += 1;
    if rec.settled < 3 {
        return;
    }
    if rec.requested == 0 {
        info!("menu video: recording {} frames at {} fps to {}", rec.frames, rec.fps, rec.path);
    }
    let index = rec.requested;
    rec.requested += 1;
    commands.spawn((Screenshot::primary_window(), VideoFrame(index)));
}

fn captured(
    mut shot: On<ScreenshotCaptured>,
    frames: Query<&VideoFrame>,
    mut rec: ResMut<Recorder>,
) {
    let Ok(&VideoFrame(index)) = frames.get(shot.entity) else { return };
    rec.received += 1;
    if rec.failed {
        return;
    }
    let image = &mut shot.event_mut().image;
    let bgra = match image.texture_descriptor.format {
        TextureFormat::Bgra8UnormSrgb | TextureFormat::Bgra8Unorm => true,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm => false,
        f => {
            error!("menu video: the window's format {f:?} is not supported");
            rec.failed = true;
            return;
        }
    };
    let size = image.size();
    let Some(data) = image.data.take() else { return };
    if rec.writer.is_none() {
        if size != rec.size {
            warn!(
                "menu video: the window is {}x{}, not {}x{}: scaled and cropped to it",
                size.x, size.y, rec.size.x, rec.size.y
            );
        }
        let (tx, rx) = std::sync::mpsc::sync_channel(4);
        let (path, fps, out) = (rec.path.clone(), rec.fps, rec.size);
        let thread = std::thread::Builder::new()
            .name("menu video".into())
            .spawn(move || write(rx, &path, fps, out))
            .expect("menu video thread");
        rec.writer = Some(Writer { tx, thread });
    }
    let frame = Frame { index, size, bgra, data };
    // Waits while the encoder is behind: the clock waits with the game.
    if rec.writer.as_ref().is_some_and(|w| w.tx.send(frame).is_err()) {
        // The writer gave up: its error comes when it is joined.
        rec.requested = rec.frames;
        rec.received = rec.frames;
    }
}

/// ffmpeg's output options for the file's kind.
fn codec(path: &str) -> Vec<&'static str> {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "webm" => vec![
            "-c:v",
            "libvpx-vp9",
            "-crf",
            "24",
            "-b:v",
            "0",
            "-row-mt",
            "1",
            "-pix_fmt",
            "yuv420p",
        ],
        "png" | "jpg" | "tif" | "tiff" => vec![],
        "mp4" | "mov" | "m4v" => vec![
            "-c:v",
            "libx264",
            "-preset",
            "slow",
            "-crf",
            "12",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ],
        _ => vec!["-c:v", "libx264", "-preset", "slow", "-crf", "12", "-pix_fmt", "yuv420p"],
    }
}

/// Writes the frames, in order, to ffmpeg's input.
fn write(rx: Receiver<Frame>, path: &str, fps: u32, out: UVec2) -> Result<(), String> {
    let mut ffmpeg: Option<(Child, UVec2, bool)> = None;
    let mut early = std::collections::BTreeMap::new();
    let mut next = 0;
    for frame in rx {
        if ffmpeg.is_none() {
            let (w, h) = (out.x, out.y);
            let child = Command::new("ffmpeg")
                .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt"])
                .arg(if frame.bgra { "bgra" } else { "rgba" })
                .args(["-s", &format!("{}x{}", frame.size.x, frame.size.y)])
                .args(["-framerate", &fps.to_string(), "-i", "-", "-vf"])
                .arg(format!(
                    "scale={w}:{h}:force_original_aspect_ratio=increase:flags=lanczos,crop={w}:{h},setsar=1"
                ))
                .args(codec(path))
                .arg(path)
                .stdin(Stdio::piped())
                .spawn()
                .map_err(|e| format!("starting ffmpeg (is it installed?): {e}"))?;
            ffmpeg = Some((child, frame.size, frame.bgra));
        }
        let Some((child, size, bgra)) = ffmpeg.as_mut() else { unreachable!() };
        if frame.size != *size || frame.bgra != *bgra {
            return Err("the window changed size while recording".into());
        }
        early.insert(frame.index, frame.data);
        let stdin = child.stdin.as_mut().ok_or("ffmpeg has no input")?;
        while let Some(data) = early.remove(&next) {
            stdin.write_all(&data).map_err(|e| format!("writing to ffmpeg: {e}"))?;
            next += 1;
        }
    }
    let Some((mut child, ..)) = ffmpeg else { return Err("no frames".into()) };
    drop(child.stdin.take());
    let status = child.wait().map_err(|e| format!("ffmpeg: {e}"))?;
    if !status.success() {
        return Err(format!("ffmpeg failed ({status})"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_follows_the_extension() {
        assert!(codec("bg.webm").contains(&"libvpx-vp9"));
        assert!(codec("bg.MP4").contains(&"+faststart"));
        assert!(codec("frames_%05d.png").is_empty());
        assert!(codec("bg.mkv").contains(&"libx264"));
    }
}
