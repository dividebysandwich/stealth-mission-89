//! The display: fullscreen (Alt Enter, F11 or OPTIONS > GRAPHICS): the window goes borderless
//! fullscreen and back, in any screen. The choice is remembered (`window.json`); new players
//! start in fullscreen. The browser build keeps its canvas, and `--window-size` (screenshots)
//! keeps a window of that size; `--window-hidden` (tests in the background) shows none. Also the
//! vertical sync, the frame rate limit and the menus' size of OPTIONS > GRAPHICS
//! (`Settings::vsync`, `fps_cap`, `ui_scale`), and the window's size out of fullscreen
//! (`WindowSize`, remembered in `window.json` too).

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::{
    Monitor, MonitorSelection, OnMonitor, PrimaryWindow, WindowMode, WindowResized,
};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

pub struct FullscreenPlugin;

impl Plugin for FullscreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ui_scale)
            .insert_resource(WindowSize { wanted: saved_size(), ..default() });
        // (Before `apply`: the window has left fullscreen when it gets its size.)
        if DISPLAY_OPTIONS {
            app.add_systems(PreUpdate, resize);
        }
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Update, (toggle, apply).chain()).add_systems(Last, cap_frame_rate);
    }
}

/// The window's own settings are shown and changed on the desktop only (not in the browser nor
/// on Android).
pub const DISPLAY_OPTIONS: bool = !cfg!(any(target_arch = "wasm32", target_os = "android"));

const FILE: &str = "window.json";

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
struct WindowPrefs {
    fullscreen: bool,
    /// The size chosen in OPTIONS > GRAPHICS (None: the game's own).
    size: Option<(u32, u32)>,
    /// `Size::Maximum` was chosen, not `size`.
    maximized: bool,
}

impl Default for WindowPrefs {
    fn default() -> Self {
        Self { fullscreen: true, size: None, maximized: false }
    }
}

impl WindowPrefs {
    fn chosen(&self) -> Option<Size> {
        if self.maximized {
            return Some(Size::Maximum);
        }
        self.size.map(|(w, h)| Size::Pixels(w, h))
    }

    fn choose(&mut self, size: Size) {
        self.maximized = size == Size::Maximum;
        if let Size::Pixels(w, h) = size {
            self.size = Some((w, h));
        }
    }
}

/// Changes the window's file, keeping the rest of it.
fn save(change: impl FnOnce(&mut WindowPrefs)) {
    let mut prefs = crate::prefs::load_json::<WindowPrefs>(FILE).unwrap_or_default();
    change(&mut prefs);
    if let Err(e) = crate::prefs::save_json(FILE, &prefs) {
        warn!("{FILE}: {e:#}");
    }
}

/// The window sizes OPTIONS > GRAPHICS offers (physical pixels), by width, before
/// `Size::Maximum`.
const WINDOW_SIZES: [(u32, u32); 7] =
    [(1024, 768), (1280, 720), (1366, 768), (1440, 900), (1600, 900), (1920, 1080), (2560, 1440)];

/// A size for the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Size {
    /// Width and height in physical pixels, without the frame.
    Pixels(u32, u32),
    /// Maximized: the system gives the window all the room its taskbar, dock or panels leave,
    /// its frame included.
    Maximum,
}

/// The window's size, shown and chosen in OPTIONS > GRAPHICS.
#[derive(Resource, Default)]
pub struct WindowSize {
    /// The window's now (physical pixels, without the frame).
    now: (u32, u32),
    /// The window is maximized (by the player too), kept up to date while OPTIONS is open.
    maximized: bool,
    /// The size just chosen (`resize` remembers it and gives it to the window).
    pub chosen: Option<Size>,
    /// The size the window gets once it is out of fullscreen.
    wanted: Option<Size>,
    /// The size of the monitor the window is on (0 until it is known).
    monitor: (u32, u32),
    /// The window's size in fullscreen, until it is out of it.
    full: Option<(u32, u32)>,
    /// How long the system has been changing the window (seconds, at most `PATIENCE`).
    waited: f32,
}

/// How long the system may take to bring the window out of fullscreen, or a maximized one back to
/// its size from before (seconds): macOS animates the first, Linux does both some frames later.
const PATIENCE: f32 = 3.0;

impl WindowSize {
    #[cfg(test)]
    pub fn on_monitor(now: (u32, u32), monitor: (u32, u32)) -> Self {
        Self { now, monitor, ..default() }
    }

    /// The window's size now.
    pub fn current(&self) -> Size {
        if self.maximized { Size::Maximum } else { Size::Pixels(self.now.0, self.now.1) }
    }

    /// The sizes for the window's monitor: a window as high as the monitor would have its title
    /// bar or its bottom out of it.
    pub fn choices(&self) -> impl Iterator<Item = Size> + use<> {
        let (width, height) = self.monitor;
        WINDOW_SIZES
            .into_iter()
            .filter(move |&(w, h)| w <= width && h < height)
            .map(|(w, h)| Size::Pixels(w, h))
            .chain((width > 0).then_some(Size::Maximum))
    }

    /// Follows the window into fullscreen and out of it: it is out once it has another size, not
    /// as soon as it was asked to (a size given in between would be lost).
    fn follow(&mut self, mode: WindowMode, seconds: f32) {
        if !matches!(mode, WindowMode::Windowed) {
            (self.full, self.waited) = (Some(self.now), 0.0);
        } else if self.full.is_some() {
            self.waited += seconds;
            if self.full != Some(self.now) || self.waited > PATIENCE {
                (self.full, self.waited) = (None, 0.0);
            }
        }
    }

    /// The size to give the window, once. In fullscreen it waits until the window is out of it.
    fn take(&mut self) -> Option<Size> {
        if self.full.is_some() {
            return None;
        }
        // (The monitor may be a smaller one than when the size was chosen.)
        self.wanted.take().filter(|&s| s != self.current() && self.choices().any(|c| c == s))
    }
}

/// Where a window (`size` with its frame) is in the middle of its monitor, its title bar on it.
fn middle(monitor: &Monitor, size: UVec2) -> IVec2 {
    let free = monitor.physical_size().as_ivec2() - size.as_ivec2();
    monitor.physical_position + (free / 2).max(IVec2::ZERO)
}

/// The size chosen in an earlier session (not for a window whose size is given, see
/// `menu_video::window_size`).
fn saved_size() -> Option<Size> {
    if !DISPLAY_OPTIONS || crate::menu_video::window_size().is_some() {
        return None;
    }
    crate::prefs::load_json::<WindowPrefs>(FILE)?.chosen()
}

/// Remembers the size chosen and gives it to the window, in the middle of its monitor.
fn resize(
    mut size: ResMut<WindowSize>,
    options: Res<crate::options::OptionsWindow>,
    time: Res<Time<Real>>,
    monitors: Query<&Monitor>,
    mut window: Query<(Entity, &mut Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    mut resized: MessageWriter<WindowResized>,
    _main_thread: NonSendMarker,
) {
    let Ok((entity, mut window, on)) = window.single_mut() else { return };
    size.now = window.resolution.physical_size().into();
    size.follow(window.mode, time.delta_secs());
    // (Known from the second frame on. Bevy looks for it only when the window changes, and
    // Wayland tells it after the first frame: asked again until it is known.)
    let Some(monitor) = on.and_then(|on| monitors.get(on.0).ok()) else {
        window.set_changed();
        return;
    };
    size.monitor = monitor.physical_size().into();
    // (Only for the list: X11 has to ask its server each time.)
    if options.open {
        size.maximized = size.full.is_none()
            && bevy::winit::WINIT_WINDOWS
                .with_borrow(|w| w.get_window(entity).is_some_and(|w| w.is_maximized()));
    }
    if let Some(chosen) = size.chosen.take() {
        (size.wanted, size.waited) = (Some(chosen), 0.0);
        save(|p| p.choose(chosen));
    }
    let Some(wanted) = size.take() else { return };
    let Size::Pixels(width, height) = wanted else {
        // (Windows would show a hidden window to maximize it.)
        if !hidden() {
            window.set_maximized(true);
        }
        return;
    };
    // A maximized window is restored first: Linux gives it no other size until then.
    let maximized = bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        windows.get_window(entity).is_some_and(|window| {
            if size.waited == 0.0 && window.is_maximized() {
                window.set_maximized(false);
            }
            window.is_maximized()
        })
    });
    if maximized && size.waited < PATIENCE {
        size.waited += time.delta_secs();
        size.wanted = Some(wanted);
        return;
    }
    size.waited = 0.0;
    // Asked of the system, as when the player drags the window's edges: written into
    // `window.resolution`, only some of the cameras would take it in this frame, and wgpu stops
    // the game at a colour and a depth texture of different sizes.
    let given = bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let window = windows.get_window(entity)?;
        let (mut inner, outer) = (window.inner_size(), window.outer_size());
        let frame = UVec2::new(outer.width, outer.height)
            .saturating_sub(UVec2::new(inner.width, inner.height));
        // The place first: a window growing past the monitor's edge would be scaled for the
        // next monitor. (Wayland has no places.)
        if let Ok(mut place) = window.outer_position() {
            (place.x, place.y) = middle(monitor, UVec2::new(width, height) + frame).into();
            window.set_outer_position(place);
        }
        (inner.width, inner.height) = (width, height);
        window.request_inner_size(inner)
    });
    // Wayland answers at once, without the event the other systems send.
    let Some(given) = given.map(|s| (s.width, s.height)) else { return };
    window.resolution.set_physical_resolution(given.0, given.1);
    let (width, height) = (window.width(), window.height());
    resized.write(WindowResized { window: entity, width, height });
}

fn mode(fullscreen: bool) -> WindowMode {
    // (Never with `--window-hidden`: on Windows winit gives a fullscreen window the keyboard,
    // shown or not.)
    if fullscreen && !hidden() {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}

/// `--window-hidden`: the game runs and draws as usual, but none of its windows is shown (Wayland
/// can't hide one) and its sounds are muted.
pub fn hidden() -> bool {
    std::env::args().any(|a| a == "--window-hidden")
}

/// The primary window's mode at startup.
pub fn start_mode() -> WindowMode {
    mode(starts_fullscreen())
}

/// Whether the window starts fullscreen (`Settings::fullscreen`).
pub fn starts_fullscreen() -> bool {
    if cfg!(target_arch = "wasm32")
        || std::env::args().any(|a| a == "--window-size")
        || hidden()
        || crate::menu_video::asked()
    {
        return false;
    }
    crate::prefs::load_json::<WindowPrefs>(FILE).unwrap_or_default().fullscreen
}

/// Alt Enter is held: the fullscreen key, not Enter (fire, confirm).
pub fn alt_enter(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
        && keys.any_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
}

#[cfg(any(not(target_arch = "wasm32"), test))]
fn pressed(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::F11)
        || (keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
            && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]))
}

/// Alt Enter, F11: the other window mode (applied by `apply`).
#[cfg(not(target_arch = "wasm32"))]
fn toggle(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<Settings>) {
    if pressed(&keys) {
        settings.fullscreen = !settings.fullscreen;
    }
}

/// The settings' window mode and vertical sync on the window; a window mode the player chose is
/// remembered.
#[cfg(not(target_arch = "wasm32"))]
fn apply(
    settings: Res<Settings>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
    mut saved: Local<Option<bool>>,
) {
    if !settings.is_changed() {
        return;
    }
    let Ok(mut window) = window.single_mut() else { return };
    let fullscreen = settings.fullscreen;
    let windowed = matches!(window.mode, WindowMode::Windowed);
    if windowed == fullscreen {
        window.mode = mode(fullscreen);
    }
    // The mode the window started in is not saved again (`--window-size` keeps a window).
    let started = *saved.get_or_insert(fullscreen);
    if started != fullscreen {
        *saved = Some(fullscreen);
        save(|p| p.fullscreen = fullscreen);
    }
    use bevy::window::PresentMode;
    let present = if settings.vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
    if window.present_mode != present {
        window.present_mode = present;
    }
}

/// The frame rate limit: the frame waits out the rest of its time (on the desktop, outside VR,
/// where the headset's runtime paces the frames).
#[cfg(not(target_arch = "wasm32"))]
fn cap_frame_rate(settings: Res<Settings>, mut last: Local<Option<std::time::Instant>>) {
    let now = std::time::Instant::now();
    if settings.fps_cap == 0 || settings.vr {
        *last = None;
        return;
    }
    let frame = std::time::Duration::from_secs_f64(1.0 / f64::from(settings.fps_cap));
    if let Some(prev) = *last {
        let spent = now.duration_since(prev);
        if spent < frame {
            std::thread::sleep(frame - spent);
        }
    }
    *last = Some(std::time::Instant::now());
}

/// The menus' size.
fn ui_scale(settings: Res<Settings>) {
    if settings.is_changed() {
        crate::menu::set_ui_scale(settings.ui_scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_players_start_fullscreen() {
        assert!(WindowPrefs::default().fullscreen);
        let p: WindowPrefs = serde_json::from_str("{}").unwrap();
        assert!(p.fullscreen);
        // A file from before the window's size was in it.
        let p: WindowPrefs = serde_json::from_str(r#"{"fullscreen": false}"#).unwrap();
        assert_eq!(p, WindowPrefs { fullscreen: false, ..default() });
        assert_eq!(p.chosen(), None);
    }

    #[test]
    fn the_last_size_chosen_is_remembered() {
        let mut p = WindowPrefs::default();
        for size in [Size::Pixels(1600, 900), Size::Maximum, Size::Pixels(1280, 720)] {
            p.choose(size);
            let file = serde_json::to_string(&p).unwrap();
            assert_eq!(serde_json::from_str::<WindowPrefs>(&file).unwrap().chosen(), Some(size));
        }
    }

    /// A window of 1280 x 768 on a Full HD monitor, with a size to take.
    fn waiting(wanted: Size) -> WindowSize {
        let size = WindowSize::on_monitor((1280, 768), (1920, 1080));
        WindowSize { wanted: Some(wanted), ..size }
    }

    #[test]
    fn a_size_is_given_once_out_of_fullscreen() {
        for wanted in [Size::Pixels(1600, 900), Size::Maximum] {
            let mut size = waiting(wanted);
            let windowed = size.now;
            size.now = size.monitor;
            size.follow(mode(true), 0.1);
            assert_eq!(size.take(), None);
            // Asked out of it, the window still fills the monitor (macOS animates it).
            size.follow(mode(false), 0.1);
            assert_eq!(size.take(), None);
            size.now = windowed;
            size.follow(mode(false), 0.1);
            assert_eq!(size.take(), Some(wanted));
            // The player may drag the window's edges after it.
            assert_eq!(size.take(), None);
        }
    }

    /// A window as large as the monitor out of fullscreen too gets its size after a while.
    #[test]
    fn a_window_that_keeps_its_size_out_of_fullscreen_is_not_waited_for_forever() {
        let mut size = waiting(Size::Maximum);
        size.follow(mode(true), 0.1);
        size.follow(mode(false), PATIENCE);
        assert_eq!(size.take(), None);
        size.follow(mode(false), 0.1);
        assert_eq!(size.take(), Some(Size::Maximum));
    }

    #[test]
    fn only_sizes_the_monitor_has_room_for() {
        let mut size = waiting(Size::Pixels(2560, 1440));
        assert_eq!(size.take(), None);
        // (And the maximum, whatever the monitor.)
        let choices: Vec<_> = size.choices().collect();
        assert!(choices.ends_with(&[Size::Pixels(1600, 900), Size::Maximum]));
        assert_eq!(WindowSize::default().choices().count(), 0);
    }

    #[test]
    fn a_window_goes_to_the_middle_of_its_monitor() {
        // (Beside the first one.)
        let monitor = Monitor {
            name: None,
            physical_width: 1920,
            physical_height: 1080,
            physical_position: IVec2::new(2560, 0),
            refresh_rate_millihertz: None,
            scale_factor: 1.25,
            video_modes: vec![],
        };
        assert_eq!(middle(&monitor, UVec2::new(1620, 940)), IVec2::new(2560 + 150, 70));
        // Its frame may be higher than the room left: the title bar stays in sight.
        assert_eq!(middle(&monitor, UVec2::new(1620, 1100)), IVec2::new(2560 + 150, 0));
    }

    #[test]
    fn alt_enter_and_f11_toggle() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Enter);
        assert!(!pressed(&keys), "Enter alone fires");
        keys.release_all();
        keys.clear();
        keys.press(KeyCode::AltLeft);
        keys.press(KeyCode::Enter);
        assert!(pressed(&keys) && alt_enter(&keys));
        keys.release_all();
        keys.clear();
        keys.press(KeyCode::F11);
        assert!(pressed(&keys));
    }
}
