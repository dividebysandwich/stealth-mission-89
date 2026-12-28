//! The player's MFD panels' own screens (a Winwing MFD-1's, any small monitor's): a borderless
//! fullscreen window on each monitor given to MFD1..MFD5 shows the cockpit's display on that
//! panel (`cockpit3d::physical`), the pod's picture under it, turned the way the monitor is
//! mounted. MFD5 shows a large display (the F-35C's panoramic one), a touchscreen: the mouse
//! or a touch on its window presses its controls (`window_touch`).
//!
//! The choices are the machine's (`config/mfd_displays.json`, the MFD PANELS dialog); for tests
//! `--mfd-display 1=HEADLESS-2:270` puts MFD1 on that monitor turned 270° (clockwise).
//! Desktop only, not in VR (another swapchain beside the headset's is untested).

use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::window::{Monitor, MonitorSelection, PresentMode, WindowMode, WindowPosition, WindowRef};
use serde::{Deserialize, Serialize};

use crate::cockpit3d::physical::{ExternalScreens, SLOTS};

const FILE: &str = "mfd_displays.json";

/// One panel's screen.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct SlotDisplay {
    /// The monitor's name (`Monitor::name`: the output's, "DVI-I-1"); None: no screen.
    pub monitor: Option<String>,
    /// The picture turned clockwise by this many degrees (0, 90, 180, 270): a monitor mounted
    /// on its side.
    pub rotation: u16,
    /// Filling the screen (the display's shape lost), else its shape kept, black round it.
    pub stretch: bool,
    /// 0.1..1.
    pub brightness: f32,
    /// The picture moved right and up, as the screen is seen (turned), by these fractions of
    /// its width and height (-0.5..0.5), and sized by `scale` (0.5..1.5): fitted to the part of
    /// the screen a panel's cover leaves visible (a Winwing MFD-1's).
    pub offset: [f32; 2],
    pub scale: f32,
}

impl Default for SlotDisplay {
    fn default() -> Self {
        Self {
            monitor: None,
            rotation: 0,
            stretch: false,
            brightness: 1.0,
            offset: [0.0, 0.0],
            scale: 1.0,
        }
    }
}

/// The ranges of `SlotDisplay::offset` and `scale`.
pub const OFFSET_RANGE: std::ops::RangeInclusive<f32> = -0.5..=0.5;
pub const SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.5..=1.5;

/// The screens of MFD1..MFD5.
#[derive(Resource, Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MfdDisplays {
    /// (A file saved with fewer panels, before MFD5, keeps its screens.)
    #[serde(deserialize_with = "any_slots")]
    pub slots: [SlotDisplay; SLOTS],
}

/// The panels' screens from a list of any length: the missing ones unset, extra ones dropped.
fn any_slots<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[SlotDisplay; SLOTS], D::Error> {
    let v: Vec<SlotDisplay> = Vec::deserialize(d)?;
    Ok(std::array::from_fn(|k| v.get(k).cloned().unwrap_or_default()))
}

impl MfdDisplays {
    /// The saved choices, `--mfd-display` over them.
    pub fn load() -> Self {
        let mut d: Self = crate::prefs::load_json(FILE).unwrap_or_default();
        let args: Vec<String> = std::env::args().collect();
        for w in args.windows(2).filter(|w| w[0] == "--mfd-display") {
            match parse_arg(&w[1]) {
                Some((k, s)) => d.slots[k] = s,
                None => warn!("--mfd-display {}: expected <1..5>=<monitor>[:<degrees>]", w[1]),
            }
        }
        d
    }

    pub fn save(&self) {
        if let Err(e) = crate::prefs::save_json(FILE, self) {
            warn!("{FILE}: {e:#}");
        }
    }
}

/// `1=HEADLESS-2:270`: MFD1 on that monitor, turned 270°.
fn parse_arg(v: &str) -> Option<(usize, SlotDisplay)> {
    let (slot, rest) = v.split_once('=')?;
    let k = slot.parse::<usize>().ok()?.checked_sub(1).filter(|k| *k < SLOTS)?;
    let (name, rotation) = match rest.rsplit_once(':') {
        Some((n, r)) if r.parse::<u16>().is_ok() => (n, r.parse().ok()?),
        _ => (rest, 0),
    };
    (rotation % 90 == 0 && !name.is_empty()).then(|| {
        (k, SlotDisplay { monitor: Some(name.to_string()), rotation: rotation % 360, ..default() })
    })
}

/// What the MFD PANELS page of the bindings dialog shows and changes (`input_dialog::panels`):
/// the screens' choices and the monitors to pick from (None and empty where there are no
/// panel screens: VR, the browser).
#[derive(bevy::ecs::system::SystemParam)]
pub struct PanelScreens<'w, 's> {
    pub displays: Option<ResMut<'w, MfdDisplays>>,
    pub numbers: Option<ResMut<'w, ShowNumbers>>,
    pub monitors: Query<'w, 's, &'static Monitor>,
}

/// The MFD PANELS page is open (set by it each frame it is drawn): each panel's screen shows
/// its number big, turned with the picture, so the player sees which is which.
#[derive(Resource, Default)]
pub struct ShowNumbers(pub bool);

/// A monitor's name as the choices keep it (winit's; an unnamed one by its place).
pub fn monitor_name(m: &Monitor) -> String {
    m.name.clone().unwrap_or_else(|| format!("{},{}", m.physical_position.x, m.physical_position.y))
}

pub struct MfdWindowsPlugin;

impl Plugin for MfdWindowsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MfdDisplays::load())
            .init_resource::<ShowNumbers>()
            .add_systems(Update, (manage, show, window_touch).chain());
    }
}

/// A panel's window (MFD1's is 0), on that monitor.
#[derive(Component)]
pub struct PanelWindow(pub usize, Entity);

/// The camera, pictures and label drawn in a panel's window (gone with it).
#[derive(Component)]
struct PanelPart(usize);

#[derive(Component)]
struct Picture;

#[derive(Component)]
struct Pod;

#[derive(Component)]
struct Label;

/// The outline of a panel's picture (shown with its number), and its four edges.
#[derive(Component)]
struct Outline;

#[derive(Component)]
struct Edge(u8);

/// The outline's width (window pixels) and colour.
const EDGE: f32 = 4.0;
const EDGE_COLOUR: Color = Color::srgb(1.0, 0.75, 0.1);

/// A window filling a monitor: fullscreen, or with `--window-hidden` only of its size (see
/// `fullscreen::mode`).
fn filling(entity: Entity, monitor: &Monitor) -> Window {
    if crate::fullscreen::hidden() {
        let size = monitor.physical_size().as_dvec2() / monitor.scale_factor;
        Window {
            position: WindowPosition::At(monitor.physical_position),
            resolution: size.round().as_uvec2().into(),
            visible: false,
            ..default()
        }
    } else {
        Window {
            mode: WindowMode::BorderlessFullscreen(MonitorSelection::Entity(entity)),
            ..default()
        }
    }
}

/// Opens and closes the panels' windows as their monitors are chosen and plugged in. A window
/// the player closes stays closed until the choices change.
fn manage(
    mut commands: Commands,
    displays: Res<MfdDisplays>,
    monitors: Query<(Entity, &Monitor)>,
    windows: Query<(Entity, &PanelWindow)>,
    parts: Query<(Entity, &PanelPart)>,
    mut ext: ResMut<ExternalScreens>,
    mut opened: Local<[Option<Entity>; SLOTS]>,
    mut closed: Local<[bool; SLOTS]>,
) {
    if displays.is_changed() {
        *closed = [false; SLOTS];
    }
    for k in 0..SLOTS {
        let window = windows.iter().find(|(_, w)| w.0 == k);
        // Closed by the player (Bevy despawned it): its camera and pictures go too.
        if let Some(e) = opened[k]
            && window.is_none_or(|(w, _)| w != e)
        {
            closed[k] = true;
            opened[k] = None;
        }
        let want = displays.slots[k]
            .monitor
            .as_deref()
            .and_then(|name| monitors.iter().find(|(_, m)| monitor_name(m) == name))
            .map(|(e, _)| e)
            .filter(|_| !closed[k]);
        let on = window.map(|(e, w)| (e, w.1));
        if on.map(|o| o.1) == want && (on.is_some() || parts.iter().all(|(_, p)| p.0 != k)) {
            continue;
        }
        if let Some((e, _)) = on {
            commands.entity(e).despawn();
        }
        for (e, p) in &parts {
            if p.0 == k {
                commands.entity(e).despawn();
            }
        }
        opened[k] = None;
        let Some((entity, monitor)) = want.and_then(|e| monitors.get(e).ok()) else { continue };
        let win = commands
            .spawn((
                Window {
                    title: format!("Stealth Mission 89 - MFD{}", k + 1),
                    name: Some("stealth-mission-89-mfd".into()),
                    // Never waits for the panel's refresh (the main window keeps its pace).
                    present_mode: PresentMode::AutoNoVsync,
                    decorations: false,
                    focused: false,
                    ..filling(entity, monitor)
                },
                PanelWindow(k, entity),
            ))
            .id();
        opened[k] = Some(win);
        let layer = RenderLayers::layer(crate::camera::MFD_PANEL_LAYERS[k]);
        commands.spawn((
            Camera2d,
            Camera { clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
            RenderTarget::Window(WindowRef::Entity(win)),
            Msaa::Off,
            // The palette's colours reach the screen unchanged.
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            layer.clone(),
            PanelPart(k),
        ));
        commands.spawn((Sprite::default(), Visibility::Hidden, layer.clone(), Pod, PanelPart(k)));
        commands.spawn((
            Sprite::default(),
            Transform::from_xyz(0.0, 0.0, 1.0),
            Visibility::Hidden,
            layer.clone(),
            Picture,
            PanelPart(k),
        ));
        // The outline of the picture's place, over it.
        commands
            .spawn((
                Transform::from_xyz(0.0, 0.0, 3.0),
                Visibility::Hidden,
                layer.clone(),
                Outline,
                PanelPart(k),
            ))
            .with_children(|p| {
                for i in 0..4 {
                    p.spawn((
                        Sprite::from_color(EDGE_COLOUR, Vec2::ONE),
                        Transform::default(),
                        layer.clone(),
                        Edge(i),
                    ));
                }
            });
        // The number over a dark plate (over the picture too).
        commands
            .spawn((
                Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.8), Vec2::new(620.0, 240.0)),
                Transform::from_xyz(0.0, 0.0, 2.0),
                Visibility::Hidden,
                layer.clone(),
                Label,
                PanelPart(k),
            ))
            .with_child((
                Text2d::new(format!("MFD{}", k + 1)),
                TextFont::from_font_size(160.0),
                TextColor(Color::srgb(0.2, 1.0, 0.3)),
                Transform::from_xyz(0.0, 0.0, 0.1),
                layer,
            ));
    }
    let open: [bool; SLOTS] = std::array::from_fn(|k| opened[k].is_some());
    if ext.open != open {
        ext.open = open;
    }
}

/// The window as the picture sees it, turned with it.
fn room(win: Vec2, rotation: u16) -> Vec2 {
    if rotation % 180 == 90 { Vec2::new(win.y, win.x) } else { win }
}

/// How a panel's picture (and its number) is turned and where its centre is in the window:
/// the offset is along the turned screen's own right and up.
fn placement(d: &SlotDisplay, win: Vec2) -> (Quat, Vec2) {
    let turn = Quat::from_rotation_z(-(d.rotation as f32).to_radians());
    let offset = Vec2::from(d.offset).clamp(Vec2::splat(-0.5), Vec2::splat(0.5));
    let at = turn * (offset * room(win, d.rotation)).extend(0.0);
    (turn, at.truncate())
}

/// The size and turn of a picture `size` (texels) in a window `win` (logical pixels): the
/// sprite's size before it is turned.
fn fit(size: Vec2, win: Vec2, rotation: u16, stretch: bool) -> Vec2 {
    let room = room(win, rotation);
    if stretch || size.x <= 0.0 || size.y <= 0.0 {
        return room;
    }
    size * (room.x / size.x).min(room.y / size.y)
}

/// Turns and moves a picture's transform (its depth kept).
fn place(tf: &mut Transform, (turn, at): (Quat, Vec2)) {
    if tf.rotation != turn {
        tf.rotation = turn;
    }
    let at = at.extend(tf.translation.z);
    if tf.translation != at {
        tf.translation = at;
    }
}

/// Shows each panel's display (and the pod's picture under it) in its window.
#[allow(clippy::type_complexity)]
fn show(
    displays: Res<MfdDisplays>,
    ext: Res<ExternalScreens>,
    pod_image: Option<Res<crate::trackcam::TrackCamImage>>,
    mut numbers: ResMut<ShowNumbers>,
    windows: Query<(&Window, &PanelWindow)>,
    mut pictures: Query<
        (&PanelPart, &mut Sprite, &mut Transform, &mut Visibility, Has<Pod>),
        (Or<(With<Picture>, With<Pod>)>, Without<Label>, Without<Outline>, Without<Edge>),
    >,
    mut labels: Query<
        (&PanelPart, &mut Transform, &mut Visibility),
        (With<Label>, Without<Outline>, Without<Edge>),
    >,
    mut outlines: Query<
        (&PanelPart, &Children, &mut Transform, &mut Visibility),
        (With<Outline>, Without<Edge>),
    >,
    mut edges: Query<(&Edge, &mut Sprite, &mut Transform), Without<Picture>>,
    images: Res<Assets<Image>>,
) {
    // Until the page draws again.
    let shown = std::mem::take(&mut numbers.0);
    for (part, mut sprite, mut tf, mut vis, pod) in &mut pictures {
        let k = part.0;
        let Some((window, _)) = windows.iter().find(|(_, w)| w.0 == k) else { continue };
        let d = &displays.slots[k];
        let image = if pod {
            pod_image.as_ref().map(|p| p.0.clone()).filter(|_| ext.pod[k] && ext.image[k].is_some())
        } else {
            ext.image[k].clone()
        };
        let Some(image) = image else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        if sprite.image != image {
            sprite.image = image;
        }
        let mut size = picture_size(ext.size[k], window.size(), d);
        let (turn, mut at) = placement(d, window.size());
        // The pod's picture in the part of a panoramic display showing it, its shape kept.
        let mut rect = None;
        if pod
            && let Some(area) = ext.pod_area[k]
            && let Some(img) = images.get(&sprite.image)
        {
            let (s, centre, r) = pod_part(size, area, img.size_f32());
            size = s;
            at += (turn * centre.extend(0.0)).truncate();
            rect = Some(r);
        }
        if sprite.rect != rect {
            sprite.rect = rect;
        }
        if sprite.custom_size != Some(size) {
            sprite.custom_size = Some(size);
        }
        let b = d.brightness.clamp(0.1, 1.0);
        let colour = Color::srgb(b, b, b);
        if sprite.color != colour {
            sprite.color = colour;
        }
        place(&mut tf, (turn, at));
    }
    for (part, mut tf, mut vis) in &mut labels {
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        let Some((window, _)) = windows.iter().find(|(_, w)| w.0 == part.0) else { continue };
        place(&mut tf, placement(&displays.slots[part.0], window.size()));
    }
    // The outline where the picture is (or would be), to fit it under a panel's cover.
    for (part, children, mut tf, mut vis) in &mut outlines {
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        let Some((window, _)) = windows.iter().find(|(_, w)| w.0 == part.0) else { continue };
        let d = &displays.slots[part.0];
        place(&mut tf, placement(d, window.size()));
        let half = picture_size(ext.size[part.0], window.size(), d) / 2.0;
        for &child in children {
            let Ok((edge, mut sprite, mut etf)) = edges.get_mut(child) else { continue };
            let (at, size) = match edge.0 {
                0 => (Vec2::new(0.0, half.y - EDGE / 2.0), Vec2::new(2.0 * half.x, EDGE)),
                1 => (Vec2::new(0.0, EDGE / 2.0 - half.y), Vec2::new(2.0 * half.x, EDGE)),
                2 => (Vec2::new(EDGE / 2.0 - half.x, 0.0), Vec2::new(EDGE, 2.0 * half.y)),
                _ => (Vec2::new(half.x - EDGE / 2.0, 0.0), Vec2::new(EDGE, 2.0 * half.y)),
            };
            if sprite.custom_size != Some(size) {
                sprite.custom_size = Some(size);
            }
            let at = at.extend(0.0);
            if etf.translation != at {
                etf.translation = at;
            }
        }
    }
}

/// Where on a panel's picture a point of its window is (logical pixels from the window's top
/// left): the picture's uv (0..1 across, 0..1 down, as the display is drawn), None off it.
fn picture_uv(cursor: Vec2, win: Vec2, d: &SlotDisplay, size: UVec2) -> Option<Vec2> {
    let world = Vec2::new(cursor.x - win.x / 2.0, win.y / 2.0 - cursor.y);
    let (turn, at) = placement(d, win);
    let local = (turn.inverse() * (world - at).extend(0.0)).truncate();
    let s = picture_size(size, win, d);
    let uv = Vec2::new(local.x / s.x + 0.5, 0.5 - local.y / s.y);
    (uv.cmpge(Vec2::ZERO).all() && uv.cmple(Vec2::ONE).all()).then_some(uv)
}

/// The mouse's left button or a touch on a panel's window showing the panoramic display (a
/// touchscreen): a tap there.
fn window_touch(
    displays: Res<MfdDisplays>,
    ext: Res<ExternalScreens>,
    windows: Query<(&Window, &PanelWindow)>,
    mut buttons: MessageReader<bevy::input::mouse::MouseButtonInput>,
    mut touches: MessageReader<bevy::input::touch::TouchInput>,
    mut taps: MessageWriter<crate::f35::pcd::PcdTouch>,
    (mut rafale_taps, settings): (
        MessageWriter<crate::rafale::RafaleTouch>,
        Res<crate::settings::Settings>,
    ),
) {
    use crate::cockpit3d::physical::Screen;
    let presses = buttons
        .read()
        .filter(|b| b.button == MouseButton::Left && b.state.is_pressed())
        .filter_map(|b| {
            windows.get(b.window).ok().and_then(|(w, p)| Some((w, p, w.cursor_position()?)))
        })
        .map(|(w, p, at)| (w.size(), p.0, at))
        .collect::<Vec<_>>();
    let touched = touches
        .read()
        .filter(|t| t.phase == bevy::input::touch::TouchPhase::Started)
        .filter_map(|t| windows.get(t.window).ok().map(|(w, p)| (w.size(), p.0, t.position)))
        .collect::<Vec<_>>();
    // The Rafale's lateral displays on a panel's screen: touchscreens too.
    let rafale = settings.aircraft == crate::aircraft::AircraftKind::Rafale;
    for (win, k, at) in presses.into_iter().chain(touched) {
        let screen = match ext.screen[k] {
            Some(Screen::Pcd) => None,
            Some(Screen::Mfd(crate::mfd::MfdSide::Left)) if rafale => {
                Some(crate::rafale::Screen::Left)
            }
            Some(Screen::Mfd(crate::mfd::MfdSide::Right)) if rafale => {
                Some(crate::rafale::Screen::Right)
            }
            _ => continue,
        };
        if let Some(uv) = picture_uv(at, win, &displays.slots[k], ext.size[k]) {
            match screen {
                Some(screen) => {
                    rafale_taps.write(crate::rafale::RafaleTouch { screen, uv });
                }
                None => {
                    taps.write(crate::f35::pcd::PcdTouch { uv });
                }
            }
        }
    }
}

/// The pod's picture under a panel showing it in part of its display (the panoramic display's
/// portal: `area`, fractions of it), cropped to that part's shape: the sprite's size, its
/// centre's offset from the picture's (before it is turned) and the image's rectangle.
fn pod_part(picture: Vec2, area: Rect, image: Vec2) -> (Vec2, Vec2, Rect) {
    let size = picture * area.size();
    let centre = picture * (area.center() - Vec2::splat(0.5)) * Vec2::new(1.0, -1.0);
    let (want, have) = (size.x / size.y.max(1.0), image.x / image.y.max(1.0));
    let crop = if want < have {
        Vec2::new(image.y * want, image.y)
    } else {
        Vec2::new(image.x, image.x / want.max(1e-3))
    };
    let min = (image - crop) / 2.0;
    (size, centre, Rect::from_corners(min, min + crop))
}

/// A panel's picture's size in its window (before it is turned): the display's canvas (`size`
/// texels; none up: an MFD's) fitted, then sized by the panel's `scale`.
fn picture_size(size: UVec2, win: Vec2, d: &SlotDisplay) -> Vec2 {
    let size = if size.x == 0 || size.y == 0 {
        Vec2::new(crate::mfd::HIRES.0 as f32, crate::mfd::HIRES.1 as f32)
    } else {
        size.as_vec2()
    };
    fit(size, win, d.rotation, d.stretch) * d.scale.clamp(*SCALE_RANGE.start(), *SCALE_RANGE.end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_test_argument() {
        let (k, s) = parse_arg("1=HEADLESS-2:270").unwrap();
        assert_eq!((k, s.monitor.as_deref(), s.rotation), (0, Some("HEADLESS-2"), 270));
        let (k, s) = parse_arg("4=DVI-I-1").unwrap();
        assert_eq!((k, s.monitor.as_deref(), s.rotation), (3, Some("DVI-I-1"), 0));
        assert!(parse_arg("0=DP-1").is_none());
        assert!(parse_arg("5=DP-1").is_some());
        assert!(parse_arg("6=DP-1").is_none());
        assert!(parse_arg("1=DP-1:45").is_none());
    }

    /// A file saved before MFD5 (four panels) keeps its screens.
    #[test]
    fn reads_four_panels() {
        let json = r#"{"slots":[{"monitor":"DP-1"},{},{"monitor":"DVI-I-1","rotation":90},{}]}"#;
        let d: MfdDisplays = serde_json::from_str(json).unwrap();
        assert_eq!(d.slots[0].monitor.as_deref(), Some("DP-1"));
        assert_eq!(d.slots[2].rotation, 90);
        assert_eq!(d.slots[4], SlotDisplay::default());
        let back: MfdDisplays = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        assert_eq!(back, d);
    }

    /// A point of the window back to the picture: the middle, the corners, turned screens.
    #[test]
    fn window_points_find_the_picture() {
        let win = Vec2::new(1024.0, 768.0);
        let size = UVec2::new(1848, 784);
        for rotation in [0u16, 90, 180, 270] {
            let d = SlotDisplay { rotation, offset: [0.1, -0.05], scale: 0.9, ..default() };
            let (turn, at) = placement(&d, win);
            let s = picture_size(size, win, &d);
            for uv in [Vec2::new(0.5, 0.5), Vec2::new(0.1, 0.2), Vec2::new(0.9, 0.95)] {
                let local = Vec2::new((uv.x - 0.5) * s.x, (0.5 - uv.y) * s.y);
                let world = at + (turn * local.extend(0.0)).truncate();
                let cursor = Vec2::new(world.x + win.x / 2.0, win.y / 2.0 - world.y);
                let back = picture_uv(cursor, win, &d, size).unwrap();
                assert!(back.abs_diff_eq(uv, 1e-3), "{rotation} {uv} {back}");
            }
        }
        assert!(picture_uv(Vec2::new(1.0, 1.0), win, &SlotDisplay::default(), size).is_none());
    }

    /// The pod's picture fills its portal's part of the picture, the image cropped to its shape.
    #[test]
    fn pod_fills_its_portal() {
        let picture = Vec2::new(1000.0, 400.0);
        let area = Rect::new(0.25, 0.1, 0.5, 1.0);
        let (size, centre, r) = pod_part(picture, area, Vec2::new(640.0, 480.0));
        assert_eq!(size, Vec2::new(250.0, 360.0));
        assert!(centre.abs_diff_eq(Vec2::new(-125.0, -20.0), 1e-3));
        // A portrait part: the image's middle, its full height.
        assert!(
            (r.height() - 480.0).abs() < 1e-3
                && (r.width() / r.height() - 250.0 / 360.0).abs() < 1e-3
        );
    }

    /// The picture keeps its shape inside the window, turned with the monitor.
    #[test]
    fn fits_the_window() {
        let mfd = Vec2::new(462.0, 360.0);
        let win = Vec2::new(1024.0, 768.0);
        assert_eq!(fit(mfd, win, 0, false), mfd * (768.0 / 360.0));
        // On its side: the picture's width along the window's height.
        assert_eq!(fit(mfd, win, 90, false), mfd * (768.0 / 462.0));
        assert_eq!(fit(mfd, win, 270, true), Vec2::new(768.0, 1024.0));
        assert_eq!(fit(mfd, win, 180, true), win);
    }

    /// The offset moves the picture along the screen as it is seen: right on a screen turned
    /// 90° clockwise is down in the window.
    #[test]
    fn offsets_follow_the_turn() {
        let win = Vec2::new(1024.0, 768.0);
        let d = |rotation, offset| SlotDisplay { rotation, offset, ..default() };
        let at = |s: &SlotDisplay| placement(s, win).1;
        assert!(at(&d(0, [0.1, 0.0])).abs_diff_eq(Vec2::new(102.4, 0.0), 1e-3));
        assert!(at(&d(0, [0.0, -0.1])).abs_diff_eq(Vec2::new(0.0, -76.8), 1e-3));
        // Turned 90°: the seen width is the window's height.
        assert!(at(&d(90, [0.1, 0.0])).abs_diff_eq(Vec2::new(0.0, -76.8), 1e-3));
        assert!(at(&d(270, [0.1, 0.0])).abs_diff_eq(Vec2::new(0.0, 76.8), 1e-3));
        assert!(at(&d(180, [0.0, 0.1])).abs_diff_eq(Vec2::new(0.0, -102.4 * 0.75), 1e-3));
    }
}
