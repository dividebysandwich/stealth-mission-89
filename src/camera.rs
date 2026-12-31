//! Pilot camera rig and views.
//!
//! aircraft entity -> `HeadAnchor` (pilot eye point, rotated by look-around views) -> eye camera.
//! In VR the eye camera entity is the XR tracking root (the headset cameras are its children),
//! so the same rig carries both. External views move the camera off the aircraft instead.
//! Cockpit views add a free look (`HeadLook`, mouse on the desktop), the tracked head pose
//! (`headtrack`, desktop) and `RigOffset` (VR recentring) to the head. The free view
//! (`FreeView`, desktop) leaves the aircraft: the keys move it, the mouse turns it. The
//! observer view (`ObserveCam`) orbits another entity (`Observable`: an AI aircraft or missile,
//! a ground unit, another pilot's aircraft); its key picks the nearest, then the next.

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::flight::{Aircraft, Player};
use crate::input::{Action, ActionEvent};
use crate::world::{WorldAnchor, WorldPos};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ViewState>()
            .init_resource::<HeadLook>()
            .insert_resource(Orbit::from_args())
            .init_resource::<RigOffset>()
            .init_resource::<XrRoot>()
            .init_resource::<HeadPoses>()
            .init_resource::<MirrorRay>()
            .init_resource::<WeaponCam>()
            .init_resource::<FreeView>()
            .init_resource::<ObserveCam>()
            .init_resource::<PadlockAim>()
            .init_resource::<FlyBy>()
            .init_resource::<KillCam>()
            // The weapon view after the combat step, on the weapon's pose drawn this frame.
            .add_systems(
                Update,
                (
                    track_weapon,
                    place_weapon_camera,
                    place_free_camera,
                    place_tactical_camera,
                    kill_cam,
                    pick_observed,
                    place_observe_camera,
                    place_fly_by_camera,
                )
                    .chain()
                    .after(RigSystems)
                    .after(crate::combat::CombatSystems)
                    .before(crate::sim_render::SimRenderSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            )
            // The free view's streaming point stays behind with the flight.
            .add_systems(
                OnExit(crate::settings::AppState::Flight),
                |mut sites: ResMut<crate::world::StreamSites>| sites.view = None,
            )
            .add_systems(OnExit(crate::settings::AppState::Flight), end_of_flight)
            .add_systems(
                Update,
                (switch_view, aim_padlock, update_rig)
                    .chain()
                    .in_set(RigSystems)
                    .after(crate::flight::FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RigSystems;

/// Desktop forward cockpit view tilts down slightly so the lower panel stays in view (radians).
const COCKPIT_DOWN_PITCH: f32 = -0.1;

/// The desktop forward cockpit view's pitch (radians): tilted down to the panel, or level with
/// the horizon while a head tracker sends and `Settings::tracking_level_view` is on (the
/// player looks down at the panel with their own head).
fn forward_pitch(settings: &crate::settings::Settings, track: &crate::headtrack::HeadTrack) -> f32 {
    if settings.head_tracking && settings.tracking_level_view && track.source.is_some() {
        0.0
    } else {
        COCKPIT_DOWN_PITCH + settings.desk_pitch()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Cockpit,
    LookLeft,
    LookRight,
    LookRear,
    Chase,
    Side,
    /// Behind the aircraft, towards the locked target (`place_tactical_camera`; without a lock
    /// above and behind).
    Tactical,
    /// Behind the locked target, towards the aircraft (without a lock as `Tactical`).
    InverseTactical,
    /// After ejecting: the pilot under the chute and on the ground (set by the combat
    /// simulation; the view keys do nothing until the mission ends).
    Pilot,
    /// Behind one of the player's missiles or bombs in flight, then on its impact point
    /// (`WeaponCam`).
    Weapon,
    /// A camera flown about the world with the keys and turned with the mouse (`FreeView`).
    Free,
    /// A camera orbiting another entity (`ObserveCam`), turned about it with the mouse.
    Observe,
    /// A camera set beside the aircraft's path ahead of it, watching it fly past, then set
    /// ahead again (`FlyBy`).
    FlyBy,
}

/// An entity the observer view can orbit (the simulation's index of what it draws).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observable {
    /// An AI aircraft or strike missile (flight unit).
    Flight(usize),
    /// A ground unit (`Sim::units`).
    Unit(usize),
    /// Another pilot's aircraft.
    Remote(u8),
}

/// The observer view: the entity orbited, where it was last seen (Bevy world: the view stays
/// there once it is gone) and the view to return to.
#[derive(Resource, Default)]
pub struct ObserveCam {
    pub target: Option<Entity>,
    last: Option<DVec3>,
    back_to: View,
    /// `--observe` resolved (or not given).
    from_args: bool,
}

/// The observer view's distance (m, halved per zoom step) and the camera's height over the
/// orbit's plane (rad) before the mouse turns it; the point it looks at over the entity's
/// origin (m).
const OBSERVE_DIST: f32 = 60.0;
const OBSERVE_PITCH: f32 = 0.3;
const OBSERVE_LOOK_UP: f64 = 2.0;

/// The free view: keys (`FREE_KEYS`) move it along where it looks, Shift faster, Ctrl slower;
/// the right mouse button held turns it; the mouse wheel zooms (`ViewState::magnify`). It
/// starts where the view was.
#[derive(Resource, Default)]
pub struct FreeView {
    /// Bevy world position, heading and pitch (radians).
    pos: DVec3,
    yaw: f32,
    pitch: f32,
    /// Just switched to: take the position and direction of the view before it.
    fresh: bool,
    /// The view to return to with the free view key.
    back_to: View,
}

/// The free view's movement keys: forward, back, left, right, down, up (bound to the aircraft,
/// they do nothing there in the free view; with Alt they still do).
pub const FREE_KEYS: [KeyCode; 6] =
    [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyQ, KeyCode::KeyE];
/// Free view speed (m/s), times this with Shift held and with Ctrl held.
const FREE_SPEED: f64 = 100.0;
const FREE_FAST: f64 = 10.0;
const FREE_SLOW: f64 = 0.1;
/// Free view zoom: magnification range (below 1 wider than the normal view).
pub const FREE_MAGNIFY: std::ops::RangeInclusive<f32> = 0.5..=12.0;

/// The weapon followed in `View::Weapon`.
#[derive(Resource, Default)]
pub struct WeaponCam {
    /// Projectile slot and missile table entry of the weapon in flight.
    slot: Option<(usize, i32)>,
    /// Its last position and flight direction (Bevy world).
    last: Option<(DVec3, DVec3)>,
    /// After impact: the impact point, the flight direction and the seconds since.
    impact: Option<(DVec3, DVec3, f32)>,
    /// The explosion's position when it is not where the weapon was last seen (a proximity
    /// fuze, a bomb's last frame above the ground): where the impact point was, and since when
    /// the view glides over (seconds after the impact).
    moved_from: Option<(DVec3, f32)>,
    /// The view to return to afterwards.
    back_to: View,
}

/// The player's projectile slots (the enemy's are below).
const PLAYER_SLOTS: std::ops::Range<usize> = 8..stealth_sim::N_PROJ;
/// Seconds the camera stays on the impact point, pulling back.
const IMPACT_SECONDS: f32 = 10.0;
/// How far back (m) the weapon view follows a CBU-105's submunitions.
const SFW_CAM_BACK: f64 = 220.0;
/// How far to the side of an ALARM hanging under its chute the weapon view looks at it from,
/// and how high over its middle it looks (m).
const CHUTE_CAM: (f64, f64) = (28.0, 3.0);
/// Seconds the view takes to glide from where the weapon was last seen to its explosion.
const GLIDE_SECONDS: f32 = 0.6;
/// Distance behind and above the weapon in flight, and how far back and up the camera pulls
/// after the impact (m).
const WEAPON_CAM: (f32, f32) = (6.0, 1.0);
const PULL_BACK: (f32, f32) = (140.0, 45.0);
/// Where the camera goes first after the impact, out of the fireball (m back and up).
const IMPACT_CAM: (f32, f32) = (30.0, 8.0);

/// The external views zoom out this many steps (each doubles the distance: some 10 km behind
/// the aircraft at the most, to see how it looks from far away).
pub const MAX_UNZOOM: i32 = 8;

#[derive(Resource)]
pub struct ViewState {
    pub view: View,
    /// The cockpit view's head turns after the locked target (`Action::ViewPadlock`,
    /// `PadlockAim`); any other view key ends it.
    pub padlock: bool,
    pub zoom: i32,
    pub wide: bool,
    /// Mouse wheel zoom (right button held): the cockpit's magnification (1 = none) and the
    /// external views' extra zoom steps (each halves the distance like `zoom`).
    pub magnify: f32,
    pub wheel_zoom: f32,
    /// The cockpit view (and its padlock) left for an outside one because the aircraft is
    /// lost: back with the next aircraft.
    before_loss: Option<(View, bool)>,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            view: View::default(),
            padlock: false,
            zoom: 0,
            wide: false,
            magnify: 1.0,
            wheel_zoom: 0.0,
            before_loss: None,
        }
    }
}

impl ViewState {
    /// Out of the cockpit while the aircraft is lost, and back in when there is one again
    /// (the next flight doesn't start in the view the crash was watched in).
    fn follow_loss(&mut self, lost: bool) {
        if lost && self.first_person() {
            self.before_loss.get_or_insert((self.view, self.padlock));
            self.view = View::Chase;
            self.padlock = false;
        } else if !lost && let Some((view, padlock)) = self.before_loss.take() {
            self.view = view;
            self.padlock = padlock;
        }
    }

    /// Zoom steps of the external views (keys and mouse wheel).
    pub fn external_zoom(&self) -> f32 {
        self.zoom as f32 + self.wheel_zoom
    }

    /// The cockpit views (and the pilot's own eyes after ejecting): zoom narrows the view.
    pub fn first_person(&self) -> bool {
        matches!(
            self.view,
            View::Cockpit | View::LookLeft | View::LookRight | View::LookRear | View::Pilot
        )
    }
}

#[derive(Component)]
pub struct HeadAnchor;

/// Free head look in the 3D cockpit (radians, relative to the view's direction).
#[derive(Resource, Default)]
pub struct HeadLook {
    pub yaw: f32,
    pub pitch: f32,
}

/// Mouse orbit in the external views (radians, added to the view's direction to the camera).
#[derive(Resource, Default)]
pub struct Orbit {
    pub yaw: f32,
    pub pitch: f32,
}

impl Orbit {
    /// Test aid (`--orbit yaw,pitch` in degrees): the external views start turned so far.
    pub fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let Some(v) = args.iter().position(|a| a == "--orbit").and_then(|i| args.get(i + 1)) else {
            return Self::default();
        };
        let mut it = v.split(',').map(|x| x.parse::<f32>().unwrap_or(0.0).to_radians());
        Self { yaw: it.next().unwrap_or(0.0), pitch: it.next().unwrap_or(0.0) }
    }
}

/// Transform of the eye camera / XR tracking root relative to the head anchor in cockpit
/// views (VR recentring puts the headset's rest pose at the design eye point).
#[derive(Resource, Default)]
pub struct RigOffset(pub Transform);

impl RigOffset {
    /// The offset with the headset's tracking space scaled by `1 / cockpit_scale`: a larger
    /// tracking space makes the cockpit look smaller.
    pub fn scaled(&self, cockpit_scale: f32) -> Transform {
        Transform::from_scale(Vec3::splat(1.0 / cockpit_scale)) * self.0
    }

    /// The offset of the hands into the cockpit frame (at a console, the frame of its model,
    /// which sits `VR_CONSOLE_DROP` below the eye).
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub fn hands(&self, settings: &crate::settings::Settings, console: bool) -> Transform {
        use crate::cockpit3d::{CONSOLE_MODEL_SCALE, VR_CONSOLE_DROP};
        let drop = if console { VR_CONSOLE_DROP * CONSOLE_MODEL_SCALE } else { 0.0 };
        Transform::from_translation(Vec3::Y * drop) * self.scaled(settings.vr_hand_scale(console))
    }
}

/// The XR tracking root while a headset session exists (set by the XR module).
#[derive(Resource, Default)]
pub struct XrRoot(pub Option<Entity>);

#[derive(Component)]
pub struct EyeCamera;

/// VR: the ray (world) through the mouse cursor on the desktop window's mirror of the left eye,
/// set after the transforms each frame of a flight (`xr_mirror`); none on the desktop or with the
/// cursor beside the eye's picture.
#[derive(Resource, Default)]
pub struct MirrorRay(pub Option<Ray3d>);

/// The ray (world) through the mouse cursor: through the eye camera's view on the desktop, the
/// mirrored left eye's in VR (where the eye camera is the tracking root, no camera).
pub fn cursor_ray(
    window: Option<&Window>,
    eye: Option<(&Camera, &GlobalTransform)>,
    mirror: &MirrorRay,
) -> Option<Ray3d> {
    match eye {
        Some((camera, tf)) => camera.viewport_to_world(tf, window?.cursor_position()?).ok(),
        None => mirror.0,
    }
}

/// The headset (between the eyes) under the tracking root, where it has no eye cameras of its
/// own to follow it (`--gl-vr`): what the helmet display hangs on.
#[derive(Component)]
pub struct XrHead;

/// Radius of the background sphere carrying the sky and ground gradient (inside the far plane).
const BACKGROUND_RADIUS: f32 = 590_000.0;

/// Render layers of the per-camera background spheres (everything else is on layer 0).
pub const MAIN_BACKGROUND_LAYER: usize = 2;
pub const TRACKCAM_BACKGROUND_LAYER: usize = 1;

/// Mip level bias of the cockpit's textured screens and labels (StandardMaterial samples with
/// the view's bias): negative picks sharper levels. The headset's eye buffers pick coarser
/// levels for the same apparent size, so they get more.
pub const DESKTOP_MIP_BIAS: f32 = -0.5;
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
pub const VR_MIP_BIAS: f32 = -1.25;

/// Render layers of model detail levels picked by only one view (`models::LodShown`); levels
/// picked by both views stay on layer 0.
pub const MAIN_LOD_LAYER: usize = 3;
pub const TRACKCAM_LOD_LAYER: usize = 4;
/// Background spheres of the recon cameras (one layer per target).
pub const RECON_BACKGROUND_LAYER: [usize; 2] = [5, 6];
/// Background sphere of the campaign's unit view camera.
pub const UNIT_BACKGROUND_LAYER: usize = 7;
/// Meshes no camera draws, kept for the mouse to point at (the cockpit parts drawn merged).
pub const UNDRAWN_LAYER: usize = 8;
/// The menu's preview of the chosen aircraft (`aircraft_preview.rs`), seen only by its camera.
pub const PREVIEW_LAYER: usize = 9;
/// The scaled 3D view's picture, shown in the window (`render_scale.rs`).
pub const PRESENT_LAYER: usize = 10;
/// The pictures of the player's MFD panels' own screens, one each (`mfd_windows.rs`).
pub const MFD_PANEL_LAYERS: [usize; 5] = [11, 12, 13, 14, 15];

/// The headset's eye poses in its tracking space, while a session runs (set by the XR module,
/// or glvr's): where the VR panels are placed.
#[derive(Resource, Default)]
pub struct HeadPoses(pub Vec<Transform>);

/// Hides the player's aircraft and cockpit from every view (VR: while the campaign's Ops
/// screen is up the player looks at the world, not at a parked aircraft around him).
#[derive(Resource, Default)]
pub struct HideOwnAircraft(pub bool);

/// A 3D camera rendering into a texture (the tracking camera, the recon cameras): not the
/// main view.
#[derive(Component)]
pub struct OffscreenCamera;

/// The shader globals an `OffscreenCamera` draws with when they aren't the scene's (the
/// aircraft preview's daylight): for the OpenGL VR renderer, which binds one set of globals
/// per view (Bevy's materials carry theirs).
#[derive(Component)]
#[cfg_attr(not(feature = "glvr"), allow(dead_code))]
pub struct OffscreenGlobals(pub Handle<bevy::render::storage::ShaderBuffer>);

/// An image an `OffscreenCamera` renders into: stored `Rgba8Unorm`, drawn through an sRGB view,
/// so it is sampled (egui, the cockpit displays) and read back as its sRGB bytes. WebGL2 has no
/// view formats: stored sRGB.
pub fn offscreen_target(width: u32, height: u32) -> Image {
    use bevy::render::render_resource::TextureFormat;
    if crate::WEBGL2 {
        Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None)
    } else {
        Image::new_target_texture(
            width,
            height,
            TextureFormat::Rgba8Unorm,
            Some(TextureFormat::Rgba8UnormSrgb),
        )
    }
}

/// Spawns the background sphere (sky bands and ground gradient) as a child of a camera, on
/// its own render layer so each camera only sees its own sphere.
pub fn spawn_background(
    commands: &mut Commands,
    camera: Entity,
    meshes: &mut Assets<Mesh>,
    palette: &crate::palette::Palette,
    layer: usize,
) -> Entity {
    // Seen from inside: invert the winding so back-face culling keeps the inner side.
    let mesh = meshes.add(
        Sphere::new(BACKGROUND_RADIUS)
            .mesh()
            .uv(64, 64)
            .with_inverted_winding()
            .expect("sphere mesh has indices"),
    );
    let sphere = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(palette.background.clone()),
            Transform::default(),
            bevy::camera::visibility::NoFrustumCulling,
            bevy::camera::visibility::RenderLayers::layer(layer),
            bevy::light::NotShadowCaster,
        ))
        .id();
    // Its twins in every sky variant, shrunk to a speck behind the eye (clipped, no pixels):
    // drawn so each variant's pipeline is compiled before the sky switches to it.
    for twin in &palette.background_twins {
        let speck = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(twin.clone()),
                Transform::from_xyz(0.0, 0.0, BACKGROUND_RADIUS * 0.01)
                    .with_scale(Vec3::splat(1e-4)),
                bevy::camera::visibility::NoFrustumCulling,
                bevy::camera::visibility::RenderLayers::layer(layer),
                bevy::light::NotShadowCaster,
            ))
            .id();
        commands.entity(sphere).add_child(speck);
    }
    commands.entity(camera).add_child(sphere);
    sphere
}

/// Whether the eye cameras draw without indirect draws (GPU preprocessing still builds the
/// instance data): in VR, where on the Steam Frame's GPU indirect draws took 8 ms more per
/// frame. `SM89_NO_INDIRECT=0|1` overrides.
pub fn no_indirect(vr: bool) -> bool {
    match std::env::var("SM89_NO_INDIRECT").as_deref() {
        Ok("1") => true,
        Ok("0") => false,
        _ => vr,
    }
}

/// Spawns the rig under the given aircraft entity, the head at the pilot's eye point (`eye`,
/// aircraft frame, metres). `xr_root`: the XR tracking root, used as
/// the eye camera (its headset cameras get the render layers from the XR module).
pub fn spawn_rig(
    commands: &mut Commands,
    aircraft: Entity,
    meshes: &mut Assets<Mesh>,
    palette: &crate::palette::Palette,
    xr_root: Option<Entity>,
    eye: Vec3,
) {
    let head =
        commands.spawn((HeadAnchor, Transform::from_translation(eye), Visibility::default())).id();
    if let Some(root) = xr_root {
        commands.entity(root).insert((EyeCamera, Transform::IDENTITY));
        spawn_background(commands, root, meshes, palette, MAIN_BACKGROUND_LAYER);
        commands.entity(head).add_child(root);
        commands.entity(aircraft).add_child(head).insert(WorldAnchor);
        return;
    }
    let cam = commands
        .spawn((
            Camera3d::default(),
            EyeCamera,
            bevy_fast_clouds::CloudCamera,
            Projection::Perspective(PerspectiveProjection {
                near: 0.05,
                far: 600_000.0,
                ..default()
            }),
            Transform::default(),
            // Palette colours must reach the screen unchanged.
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            bevy::render::camera::MipBias(DESKTOP_MIP_BIAS),
            crate::water_ssr::WaterMirror,
            crate::nvg_optics::GogglesOptics,
            crate::vga::VgaPicture,
        ))
        .id();
    spawn_background(commands, cam, meshes, palette, MAIN_BACKGROUND_LAYER);
    commands.entity(cam).insert(bevy::camera::visibility::RenderLayers::from_layers(&[
        0,
        MAIN_BACKGROUND_LAYER,
        MAIN_LOD_LAYER,
    ]));
    if no_indirect(false) {
        commands.entity(cam).insert(bevy::render::view::NoIndirectDrawing);
    }
    commands.entity(head).add_child(cam);
    commands.entity(aircraft).add_child(head).insert(WorldAnchor);
}

fn switch_view(
    mut actions: MessageReader<ActionEvent>,
    mut state: ResMut<ViewState>,
    mut weapon: ResMut<WeaponCam>,
    mut free: ResMut<FreeView>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    crash: Res<crate::own_crash::OwnCrash>,
) {
    if combat.as_ref().is_some_and(|c| c.sim.chute().is_some()) {
        actions.clear();
        state.view = View::Pilot;
        return;
    }
    if state.view == View::Pilot {
        state.view = View::Cockpit;
    }
    for ActionEvent(a) in actions.read() {
        // Any view key ends the padlock (its own toggles it).
        let view_key = matches!(
            a,
            Action::ViewCockpit
                | Action::LookAhead
                | Action::LookLeft
                | Action::LookRight
                | Action::LookRear
                | Action::ViewChase
                | Action::ViewSlot
                | Action::ViewSide
                | Action::ViewTactical
                | Action::ViewInverseTactical
                | Action::ViewMissile
                | Action::ViewFree
                | Action::ViewObserve
                | Action::ViewFlyBy
        );
        if view_key {
            state.padlock = false;
        }
        match a {
            Action::ViewCockpit | Action::LookAhead => state.view = View::Cockpit,
            // The head after the locked target, in the cockpit (in VR the headset turns).
            Action::ViewPadlock if !settings.vr => {
                state.padlock = !(state.padlock && state.view == View::Cockpit);
                state.view = View::Cockpit;
            }
            Action::ViewFlyBy if !settings.vr => {
                state.view = View::FlyBy;
                state.magnify = 1.0;
            }
            Action::LookLeft => state.view = View::LookLeft,
            Action::LookRight => state.view = View::LookRight,
            Action::LookRear => state.view = View::LookRear,
            Action::ViewChase | Action::ViewSlot => state.view = View::Chase,
            Action::ViewSide => state.view = View::Side,
            Action::ViewTactical => state.view = View::Tactical,
            Action::ViewInverseTactical => state.view = View::InverseTactical,
            Action::ViewMissile => follow_next_weapon(&mut state, &mut weapon, combat.as_deref()),
            // The headset is the camera in VR.
            Action::ViewFree if !settings.vr => {
                if state.view == View::Free {
                    state.view = free.back_to;
                } else {
                    free.back_to =
                        if state.view == View::Weapon { weapon.back_to } else { state.view };
                    free.fresh = true;
                    state.view = View::Free;
                }
                state.magnify = 1.0;
            }
            Action::Zoom => state.zoom = (state.zoom + 1).min(3),
            Action::Unzoom => state.zoom = (state.zoom - 1).max(-MAX_UNZOOM),
            Action::WideAngle => state.wide = !state.wide,
            _ => {}
        }
    }
    // Crashed, or watching on after the aircraft is lost: no cockpit to sit in any more.
    let lost = crash.wrecked() || combat.is_some_and(|c| c.observing);
    state.follow_loss(lost);
}

/// The flight is over: the next one starts in the view this one was flown in.
fn end_of_flight(mut state: ResMut<ViewState>) {
    state.follow_loss(false);
}

/// The weapon view key: follows the newest of the player's weapons in flight, or, already
/// following one, the next one (in slot order). Nothing in flight: no change.
fn follow_next_weapon(
    state: &mut ViewState,
    weapon: &mut WeaponCam,
    combat: Option<&crate::combat::Combat>,
) {
    let Some(combat) = combat else { return };
    let projs = combat.sim.projectiles();
    let live: Vec<usize> = PLAYER_SLOTS.filter(|&s| projs[s].ttl != 0).collect();
    let current = weapon.slot.map(|(s, _)| s).filter(|_| state.view == View::Weapon);
    let next = match current {
        Some(c) => live.iter().copied().find(|&s| s > c).or(live.first().copied()),
        // The newest has the most time to live left.
        None => live.iter().copied().max_by_key(|&s| projs[s].ttl),
    };
    let Some(s) = next else { return };
    if state.view != View::Weapon {
        weapon.back_to = state.view;
    }
    *weapon = WeaponCam {
        slot: Some((s, projs[s].spec)),
        last: None,
        impact: None,
        moved_from: None,
        back_to: weapon.back_to,
    };
    state.view = View::Weapon;
}

/// Follows the weapon: its position while it flies, then the impact (where it was last seen) for
/// `IMPACT_SECONDS`, then back to the previous view.
fn track_weapon(
    time: Res<Time>,
    mut state: ResMut<ViewState>,
    mut weapon: ResMut<WeaponCam>,
    combat: Option<Res<crate::combat::Combat>>,
) {
    if state.view != View::Weapon {
        return;
    }
    if let (Some((s, spec)), Some(combat)) = (weapon.slot, combat.as_deref()) {
        let pose = crate::sim_render::projectile_pose(combat, s)
            .filter(|_| combat.sim.projectiles()[s].spec == spec)
            // A new weapon in the same slot (fired in the same frame the last one hit).
            .filter(|(p, _)| weapon.last.is_none_or(|(q, _)| p.distance(q) < 2000.0));
        match pose {
            Some((p, rot)) => {
                // The direction it moves (bombs fall away from where they point); before it
                // has moved, its attitude.
                let dir = match weapon.last {
                    Some((q, d)) => {
                        (p - q).try_normalize().filter(|_| p.distance(q) > 0.05).unwrap_or(d)
                    }
                    None => (rot * Vec3::NEG_Z).as_dvec3(),
                };
                // An ALARM hanging under its chute: seen from the side, level, the canopy over
                // it in the picture (from above the eye would be inside the canopy).
                let hanging = combat.sim.projectiles()[s]
                    .loiter
                    .is_some_and(|g| g.phase == stealth_sim::alarm::Phase::Chute);
                weapon.last = Some(if hanging {
                    let flat = DVec3::new(dir.x, 0.0, dir.z).normalize_or(DVec3::NEG_Z);
                    (p - flat * (CHUTE_CAM.0 - WEAPON_CAM.0 as f64) + DVec3::Y * CHUTE_CAM.1, flat)
                } else {
                    (p, dir)
                });
            }
            // A CBU-105 opened: on with its submunitions while they come down, far enough back
            // to see their whole pattern (a few hundred metres long).
            None if spec == stealth_sim::CBU105_SPEC
                && let Some(p) = crate::sfw::submunitions_centre(combat) =>
            {
                let d = weapon.last.map_or(DVec3::NEG_Y, |(_, d)| d);
                let flat = DVec3::new(d.x, 0.0, d.z).normalize_or(DVec3::NEG_Z);
                let down = (flat * 0.6 + DVec3::NEG_Y).normalize();
                weapon.last = Some((p - down * SFW_CAM_BACK, down));
            }
            None => {
                weapon.slot = None;
                weapon.impact = weapon.last.map(|(p, d)| (p, d, 0.0));
            }
        }
    }
    if let Some((_, _, t)) = &mut weapon.impact {
        *t += time.delta_secs();
    }
    // The explosion of the impact, once it shows up (the first second after the impact).
    if let (Some((point, d, t)), None, Some(combat)) =
        (weapon.impact, weapon.moved_from, combat.as_deref())
        && t < 1.0
        && let Some(blast) = combat
            .explosions
            .iter()
            .map(|&(x, y, alt, _)| {
                crate::sim_render::map_point(x as f64 + 0.5, y as f64 + 0.5, alt.max(0) as f64)
            })
            .filter(|b| b.distance(point) < 1500.0)
            .min_by(|a, b| a.distance(point).total_cmp(&b.distance(point)))
    {
        weapon.moved_from = Some((point, t));
        weapon.impact = Some((blast, d, t));
    }
    let done = weapon.impact.is_some_and(|(_, _, t)| t >= IMPACT_SECONDS);
    if done || (weapon.slot.is_none() && weapon.impact.is_none()) {
        weapon.impact = None;
        state.view = weapon.back_to;
    }
}

/// The weapon view's eye, look-at point and up direction (Bevy world): behind the weapon along
/// its flight path (above a falling bomb), or after the impact on the impact point, pulling
/// back and up behind it (eased out). The mouse orbit and zoom apply.
fn weapon_eye(
    weapon: &WeaponCam,
    state: &ViewState,
    orbit: &Orbit,
) -> Option<(DVec3, DVec3, Vec3)> {
    let zoom = 2f32.powf(-state.external_zoom());
    let (centre, offset, target, along) = match (weapon.impact, weapon.last) {
        (Some((p, d, t)), _) => {
            let e = (t / IMPACT_SECONDS).clamp(0.0, 1.0);
            let k = 1.0 - (1.0 - e) * (1.0 - e);
            // Gliding over to the explosion.
            let p = match weapon.moved_from {
                Some((from, t0)) => {
                    let g = ((t - t0) / GLIDE_SECONDS).clamp(0.0, 1.0);
                    from.lerp(p, (g * g * (3.0 - 2.0 * g)) as f64)
                }
                None => p,
            };
            // Pulling back level behind the flight path (to the south after a vertical drop):
            // first quickly out of the fireball, then slowly.
            let flat =
                Vec3::new(d.x as f32, 0.0, d.z as f32).try_normalize().unwrap_or(Vec3::NEG_Z);
            let q = (t / GLIDE_SECONDS).clamp(0.0, 1.0);
            let q = q * q * (3.0 - 2.0 * q);
            let back = (WEAPON_CAM.0 + (IMPACT_CAM.0 - WEAPON_CAM.0) * q + PULL_BACK.0 * k) * zoom;
            let up = WEAPON_CAM.1 + (IMPACT_CAM.1 - WEAPON_CAM.1) * q + PULL_BACK.1 * k;
            (p, -flat * back + Vec3::Y * up, p, d.as_vec3())
        }
        (None, Some((p, d))) => {
            let d = d.as_vec3();
            (p, -d * WEAPON_CAM.0 * zoom + Vec3::Y * WEAPON_CAM.1, p + (d * 10.0).as_dvec3(), d)
        }
        _ => return None,
    };
    // Orbit about the vertical and about the axis across the flight path.
    let right = along.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let offset =
        Quat::from_rotation_y(orbit.yaw) * Quat::from_axis_angle(right, orbit.pitch) * offset;
    let eye = centre + offset.as_dvec3();
    // Looking (nearly) straight down or up: the flight direction across the screen is up.
    let view = (target - eye).as_vec3().normalize_or_zero();
    let up = if view.y.abs() > 0.98 {
        Vec3::new(along.x, 0.0, along.z).try_normalize().unwrap_or(Vec3::NEG_Z)
    } else {
        Vec3::Y
    };
    Some((eye, target, up))
}

/// The weapon view's camera: placed relative to the aircraft (the rig's parent) at `weapon_eye`.
#[allow(clippy::too_many_arguments)]
fn place_weapon_camera(
    state: Res<ViewState>,
    weapon: Res<WeaponCam>,
    orbit: Res<Orbit>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut head: Query<&mut Transform, (With<HeadAnchor>, Without<EyeCamera>)>,
    mut cam: Query<&mut Transform, With<EyeCamera>>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    theater: Option<Res<crate::world::Theater>>,
    mut sites: ResMut<crate::world::StreamSites>,
) {
    if state.view != View::Weapon {
        return;
    }
    let (Ok(mut head), Ok(mut cam_tf), Ok((a, pos))) =
        (head.single_mut(), cam.single_mut(), aircraft.single())
    else {
        return;
    };
    let Some((mut eye, target, up)) = weapon_eye(&weapon, &state, &orbit) else { return };
    // At least 2 m above the ground (the ground under the aircraft, and the hills under the
    // eye).
    let ground = crate::world::wu_to_bevy(0.0, 0.0, a.ground_altitude as f64).y;
    let hill = theater.map_or(0.0, |t| t.hills.ground_m(eye.x, -eye.z) as f64);
    eye.y = eye.y.max(ground.max(hill) + 2.0);
    viewpoint.altitude_wu = (eye.y / crate::world::WU) as f32;
    // The world streams round the camera far out with the weapon too (the SAM site an ALARM
    // or a HARM flies at, the target a bomb falls on), as round the free view's.
    sites.view = Some(eye);
    let world_rot = Transform::IDENTITY.looking_to((target - eye).as_vec3(), up).rotation;
    let local = a.orientation.inverse();
    *head = Transform::from_translation(local * (eye - pos.0).as_vec3())
        .with_rotation(local * world_rot);
    *cam_tf = Transform::IDENTITY;
}

/// The free view's camera: moved by the keys, turned by the mouse with the right button held
/// and the view pan keys, zoomed by the wheel and the view zoom keys; placed relative to the
/// aircraft (the rig's parent) like the weapon view.
#[allow(clippy::too_many_arguments)]
fn place_free_camera(
    mut state: ResMut<ViewState>,
    mut free: ResMut<FreeView>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    controls: Res<crate::input::FlightControls>,
    time: Res<Time<Real>>,
    block: Res<crate::input::InputBlock>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut head: Query<&mut Transform, (With<HeadAnchor>, Without<EyeCamera>)>,
    mut cam: Query<&mut Transform, With<EyeCamera>>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    mut sites: ResMut<crate::world::StreamSites>,
) {
    if state.view != View::Free {
        // (The weapon and observer views set their own streaming point.)
        if sites.view.is_some() && !matches!(state.view, View::Weapon | View::Observe) {
            sites.view = None;
        }
        return;
    }
    let (Ok(mut head), Ok(mut cam_tf), Ok((a, pos))) =
        (head.single_mut(), cam.single_mut(), aircraft.single())
    else {
        return;
    };
    if std::mem::take(&mut free.fresh) {
        // Where the last view's camera is (the rig still has its pose).
        let local = head.mul_transform(*cam_tf);
        free.pos = pos.0 + (a.orientation * local.translation).as_dvec3();
        let forward = a.orientation * local.rotation * Vec3::NEG_Z;
        free.yaw = (-forward.x).atan2(-forward.z);
        free.pitch = forward.y.clamp(-1.0, 1.0).asin();
    }
    if !block.0 {
        // Slower when zoomed in, so the view moves as far on the screen per mouse move.
        // The view pan keys and look axes turn it as the mouse does.
        let mut delta = Vec2::new(controls.look.x, -controls.look.y)
            * crate::cockpit3d::LOOK_RATE
            * time.delta_secs();
        if controls.mouse_look {
            delta += motion.delta * 0.004;
        }
        free.yaw -= delta.x / state.magnify;
        free.pitch = (free.pitch - delta.y / state.magnify).clamp(-1.55, 1.55);
        let notches = crate::key_guide::wheel_notches(&scroll)
            + controls.view_zoom * crate::cockpit3d::ZOOM_KEY_NOTCHES * time.delta_secs();
        if notches != 0.0 {
            state.magnify = (state.magnify * 1.2f32.powf(notches))
                .clamp(*FREE_MAGNIFY.start(), *FREE_MAGNIFY.end());
        }
    }
    let rot = Quat::from_euler(EulerRot::YXZ, free.yaw, free.pitch, 0.0);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if !block.0 && !alt {
        let mut dir = Vec3::ZERO;
        for (k, d) in FREE_KEYS.iter().zip([
            rot * Vec3::NEG_Z,
            rot * Vec3::Z,
            rot * Vec3::NEG_X,
            rot * Vec3::X,
            Vec3::NEG_Y,
            Vec3::Y,
        ]) {
            if keys.pressed(*k) {
                dir += d;
            }
        }
        let mut speed = FREE_SPEED;
        if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            speed *= FREE_FAST;
        }
        if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
            speed *= FREE_SLOW;
        }
        free.pos += dir.normalize_or_zero().as_dvec3() * speed * time.delta_secs_f64();
    }
    // At least 1 m above sea level.
    let floor = crate::world::wu_to_bevy(0.0, 0.0, 0.0).y + 1.0;
    free.pos.y = free.pos.y.max(floor);
    viewpoint.altitude_wu = (free.pos.y / crate::world::WU) as f32;
    // The world streams round the camera (`StreamSites::eye`).
    sites.view = Some(free.pos);
    let local = a.orientation.inverse();
    *head = Transform::from_translation(local * (free.pos - pos.0).as_vec3())
        .with_rotation(local * rot);
    *cam_tf = Transform::IDENTITY;
}

/// The observer view key: orbits the nearest observable entity to the view, or, already
/// observing, the next nearest after the one observed (to the player's aircraft). Test aid:
/// `--observe launcher|missile|wingman|unit:N|flight:N` observes that one as soon as it is drawn.
#[allow(clippy::too_many_arguments)]
fn pick_observed(
    mut actions: MessageReader<ActionEvent>,
    mut state: ResMut<ViewState>,
    mut cam: ResMut<ObserveCam>,
    weapon: Res<WeaponCam>,
    free: Res<FreeView>,
    settings: Res<crate::settings::Settings>,
    observables: Query<(Entity, &Observable, &WorldPos, &Visibility)>,
    aircraft: Query<&WorldPos, With<Player>>,
    combat: Option<Res<crate::combat::Combat>>,
) {
    let Ok(me) = aircraft.single() else { return };
    let pick = |state: &mut ViewState, cam: &mut ObserveCam, target: Entity| {
        if state.view != View::Observe {
            cam.back_to = match state.view {
                View::Weapon => weapon.back_to,
                View::Free => free.back_to,
                v => v,
            };
        }
        cam.target = Some(target);
        cam.last = None;
        state.view = View::Observe;
        state.magnify = 1.0;
    };
    if !cam.from_args {
        let args: Vec<String> = std::env::args().collect();
        let Some(want) = args.iter().position(|a| a == "--observe").and_then(|i| args.get(i + 1))
        else {
            cam.from_args = true;
            return;
        };
        let sim = combat.as_ref().map(|c| &c.sim);
        let found = observables
            .iter()
            .filter(|(_, o, _, vis)| {
                **vis != Visibility::Hidden
                    && sim.is_some_and(|sim| match (want.as_str(), **o) {
                        ("launcher", Observable::Unit(i)) => {
                            sim.units().get(i).is_some_and(|u| u.kind.missile_launcher())
                        }
                        ("missile", Observable::Flight(i)) => {
                            sim.ballistic_missile(i) || sim.cruise_missile(i)
                        }
                        ("wingman", Observable::Flight(i)) => {
                            sim.wingman_of(sim.active_pilot()) == Some(i)
                        }
                        (w, Observable::Unit(i)) => w.strip_prefix("unit:") == Some(&i.to_string()),
                        (w, Observable::Flight(i)) => {
                            w.strip_prefix("flight:") == Some(&i.to_string())
                        }
                        _ => false,
                    })
            })
            .max_by_key(|(_, o, ..)| match o {
                Observable::Flight(i) | Observable::Unit(i) => *i,
                Observable::Remote(i) => *i as usize,
            });
        if let Some((e, ..)) = found {
            cam.from_args = true;
            pick(&mut state, &mut cam, e);
        }
    }
    for ActionEvent(a) in actions.read() {
        if *a != Action::ViewObserve || settings.vr {
            continue;
        }
        let mut near: Vec<(Entity, f64)> = observables
            .iter()
            .filter(|(.., vis)| **vis != Visibility::Hidden)
            .map(|(e, _, p, _)| (e, p.0.distance(me.0)))
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let current = cam.target.filter(|_| state.view == View::Observe);
        let next = match current.and_then(|c| near.iter().position(|n| n.0 == c)) {
            Some(k) => near.get(k + 1).or(near.first()),
            None => near.first(),
        };
        if let Some(&(e, _)) = next {
            pick(&mut state, &mut cam, e);
        }
    }
}

/// The observer view's camera: round the observed entity at the view's distance, turned about
/// it by the mouse (`Orbit`), placed relative to the aircraft (the rig's parent) like the
/// weapon view; at least 2 m over the ground.
#[allow(clippy::too_many_arguments)]
fn place_observe_camera(
    state: Res<ViewState>,
    mut cam: ResMut<ObserveCam>,
    orbit: Res<Orbit>,
    targets: Query<&WorldPos, With<Observable>>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut head: Query<&mut Transform, (With<HeadAnchor>, Without<EyeCamera>)>,
    mut eye_cam: Query<&mut Transform, With<EyeCamera>>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    theater: Option<Res<crate::world::Theater>>,
    mut sites: ResMut<crate::world::StreamSites>,
) {
    if state.view != View::Observe {
        return;
    }
    let (Ok(mut head), Ok(mut cam_tf), Ok((a, pos))) =
        (head.single_mut(), eye_cam.single_mut(), aircraft.single())
    else {
        return;
    };
    if let Some(p) = cam.target.and_then(|e| targets.get(e).ok()) {
        cam.last = Some(p.0);
    }
    let Some(at) = cam.last else { return };
    let target = at + DVec3::Y * OBSERVE_LOOK_UP;
    let d = (OBSERVE_DIST * 2f32.powf(-state.external_zoom())) as f64;
    let (yaw, pitch) = (orbit.yaw as f64, (OBSERVE_PITCH + orbit.pitch).clamp(-1.5, 1.5) as f64);
    let mut eye =
        target + DVec3::new(-yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()) * d;
    let hill = theater.map_or(0.0, |t| t.hills.ground_m(eye.x, -eye.z) as f64);
    let floor = crate::world::wu_to_bevy(0.0, 0.0, 0.0).y.max(hill) + 2.0;
    eye.y = eye.y.max(floor);
    viewpoint.altitude_wu = (eye.y / crate::world::WU) as f32;
    // The world streams round the camera (an AI aircraft or a unit far off).
    sites.view = Some(eye);
    let world_rot = Transform::IDENTITY.looking_to((target - eye).as_vec3(), Vec3::Y).rotation;
    let local = a.orientation.inverse();
    *head = Transform::from_translation(local * (eye - pos.0).as_vec3())
        .with_rotation(local * world_rot);
    *cam_tf = Transform::IDENTITY;
}

#[allow(clippy::too_many_arguments)]
fn update_rig(
    state: Res<ViewState>,
    padlock: Res<PadlockAim>,
    settings: Res<crate::settings::Settings>,
    look: Res<HeadLook>,
    orbit: Res<Orbit>,
    offset: Res<RigOffset>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut head: Query<&mut Transform, (With<HeadAnchor>, Without<EyeCamera>)>,
    mut cam: Query<&mut Transform, With<EyeCamera>>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    combat: Option<Res<crate::combat::Combat>>,
    track: Res<crate::headtrack::HeadTrack>,
    manning: Option<Res<crate::station::Manning>>,
    theater: Option<Res<crate::world::Theater>>,
    time: Res<Time>,
    mut chase: Local<Option<f32>>,
) {
    if state.view != View::Chase {
        *chase = None;
    }
    let (Ok(mut head), Ok(mut cam_tf)) = (head.single_mut(), cam.single_mut()) else { return };
    // The tracked head on top of the views' own direction (none in VR).
    let tracked = track.pose().unwrap_or_default();
    let Ok((a, pos)) = aircraft.single() else { return };
    // The external views orbit the aircraft's pivot, what it turns about (aircraft frame, and
    // its offset in the world from the position under it).
    let pivot = Vec3::Y * settings.aircraft.spec().pivot_height();
    let lifted = a.orientation * pivot;
    // Lowest camera height relative to the pivot in external views (1 m above the ground under
    // the aircraft, or under the camera on the rolling hills).
    let under = 1.0 - (a.altitude - a.ground_altitude) * crate::world::WU as f32 - lifted.y;
    let hills = theater.as_ref().map(|t| &t.hills).filter(|h| !h.is_flat());
    let centre = pos.0 + lifted.as_dvec3();
    let floor = |offset: Vec3| {
        hills.map_or(under, |h| {
            let p = centre + offset.as_dvec3();
            under.max(1.0 + h.ground_m(p.x, -p.z) - centre.y as f32)
        })
    };
    let eye = settings.cockpit_eye();
    viewpoint.altitude_wu = a.altitude + eye.y / crate::world::WU as f32;
    let yaw = match state.view {
        View::LookLeft => 90f32.to_radians(),
        View::LookRight => -90f32.to_radians(),
        View::LookRear => 180f32.to_radians(),
        _ => 0.0,
    };
    match state.view {
        View::Cockpit | View::LookLeft | View::LookRight | View::LookRear => {
            // Looks are head turns in the cockpit (in VR the headset turns).
            let base_pitch =
                if state.view == View::Cockpit { forward_pitch(&settings, &track) } else { 0.0 };
            let (y, p) = if settings.vr {
                (0.0, 0.0)
            } else if state.padlock && state.view == View::Cockpit {
                (padlock.yaw, padlock.pitch)
            } else {
                (yaw + look.yaw, base_pitch + look.pitch)
            };
            // Angles added, not rotations chained: the horizon stays level looking sideways.
            // Leaning in and out zooms instead with the tracker zoom
            // (`cockpit3d::set_projection`).
            let lean = if settings.tracking_zoom { Vec3::new(1.0, 1.0, 0.0) } else { Vec3::ONE };
            *head = Transform::from_translation(eye + tracked.pos * lean).with_rotation(
                Quat::from_rotation_y(y + tracked.yaw)
                    * Quat::from_rotation_x(p + tracked.pitch)
                    * Quat::from_rotation_z(tracked.roll),
            );
            *cam_tf = if settings.vr {
                offset
                    .scaled(settings.vr_rig_scale(manning.as_deref().is_some_and(|m| m.console())))
            } else {
                offset.0
            };
        }
        View::Chase => {
            // Behind and above, level with the world, looking at the aircraft (centred however
            // the camera is orbited); the orbit turns about the world's vertical.
            let d = 40.0 * 2f32.powf(-state.external_zoom());
            let world_rot = Quat::from_rotation_y(-chase_heading(&mut chase, a, time.delta_secs()));
            *head = Transform::from_translation(pivot)
                .with_rotation(a.orientation.inverse() * world_rot);
            *cam_tf = orbited(Vec3::new(0.0, d * 0.25, d), Vec3::ZERO, &orbit, world_rot, &floor);
        }
        View::Side => {
            let d = 40.0 * 2f32.powf(-state.external_zoom());
            *head = Transform::from_translation(pivot);
            *cam_tf = orbited(Vec3::new(d, 2.0, 0.0), Vec3::ZERO, &orbit, a.orientation, &floor);
        }
        View::Pilot => {
            let Some(sim) = combat.as_ref().map(|c| &c.sim) else { return };
            let Some((x, y, alt)) = sim.chute() else { return };
            // Eye height on the ground, just under the canopy in the air.
            let eye = crate::sim_render::map_point(x as f64 + 0.5, y as f64 + 0.5, alt as f64)
                + DVec3::Y * 1.7;
            viewpoint.altitude_wu = (eye.y / crate::world::WU) as f32;
            // Facing the rescue helicopter once there is one, else north; the mouse looks around.
            let mut yaw = 0.0;
            if let Some(c) = sim.csar()
                && let Some(u) = sim.flights().get(c.rescue)
            {
                yaw = -((u.x - x) as f32).atan2((y - u.y) as f32);
            }
            // The mouse (and the tracked head) looks up as far as the canopy overhead.
            let world_rot = Quat::from_rotation_y(yaw + orbit.yaw + tracked.yaw)
                * Quat::from_rotation_x((0.05 - orbit.pitch + tracked.pitch).clamp(-1.4, 1.5))
                * Quat::from_rotation_z(tracked.roll);
            let local = a.orientation.inverse();
            *head = Transform::from_translation(local * (eye - pos.0).as_vec3())
                .with_rotation(local * world_rot);
            *cam_tf = offset.0;
        }
        // Placed by `place_weapon_camera`, `place_free_camera`, `place_observe_camera` and
        // `place_fly_by_camera`.
        View::Weapon | View::Free | View::Observe | View::FlyBy => {}
        // With a lock placed again by `place_tactical_camera`.
        View::Tactical | View::InverseTactical => {
            // Above and behind in world-up terms: undo the aircraft's roll and pitch.
            let d = 120.0 * 2f32.powf(-state.external_zoom());
            let (h, _, _) = a.euler();
            let world_rot = Quat::from_rotation_y(-h);
            let local = a.orientation.inverse() * world_rot;
            *head = Transform::from_translation(pivot).with_rotation(local);
            *cam_tf = orbited(Vec3::new(0.0, d * 0.5, d), Vec3::ZERO, &orbit, world_rot, &floor);
        }
    }
    // Projection (FOV, off-centre frustum) is set by the cockpit module from the classic
    // focal length.
}

/// How quickly the chase camera swings round behind a new heading (1/s, flying level).
const CHASE_FOLLOW: f32 = 6.0;

/// The chase camera's heading (radians, as `Aircraft::euler`): the nose's, followed the more
/// slowly the steeper the nose points, so that it holds through a vertical climb or dive and
/// swings round after the top of a loop instead of flipping. Snaps to the nose on entry (`last`
/// none); straight up or down there, the belly's side decides.
fn chase_heading(last: &mut Option<f32>, a: &Aircraft, dt: f32) -> f32 {
    let f = a.orientation * Vec3::NEG_Z;
    let w = Vec2::new(f.x, f.z).length();
    let to = f.x.atan2(-f.z);
    let h = match *last {
        Some(h) => {
            let diff = (to - h + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            h + diff * (1.0 - (-CHASE_FOLLOW * w * w * dt).exp())
        }
        None if w < 0.05 => {
            let u = a.orientation * Vec3::Y;
            (-u.x).atan2(u.z)
        }
        None => to,
    };
    *last = Some(h);
    h
}

/// An external camera at `pos` looking at `target` (rig frame), orbited around the aircraft:
/// the orbit yaw turns both about the vertical axis, the pitch raises or lowers the camera.
/// `to_world` rotates the rig frame to the world; the camera stays at least `floor` (of its
/// offset from the aircraft's pivot in the world) metres above the pivot (world up).
fn orbited(
    pos: Vec3,
    target: Vec3,
    orbit: &Orbit,
    to_world: Quat,
    floor: &dyn Fn(Vec3) -> f32,
) -> Transform {
    let r = pos.length();
    let yaw = pos.x.atan2(pos.z) + orbit.yaw;
    let pitch = ((pos.y / r).asin() + orbit.pitch).clamp(-1.5, 1.5);
    let mut p = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()) * r;
    let world = to_world * p;
    let (height, floor) = (world.y, floor(world));
    if height < floor {
        p += to_world.inverse() * Vec3::Y * (floor - height);
    }
    Transform::from_translation(p).looking_at(Quat::from_rotation_y(orbit.yaw) * target, Vec3::Y)
}

/// World position of the eye (for systems that need it without the transform hierarchy).
#[allow(dead_code)]
pub fn eye_world(a: &Aircraft, pos: &WorldPos, eye: Vec3) -> DVec3 {
    pos.0 + (a.orientation * eye).as_dvec3()
}

/// Where the padlocked head looks (radians, as `HeadLook`), turned towards the locked target at
/// `PADLOCK_RATE`, within the neck's reach.
#[derive(Resource, Default)]
pub struct PadlockAim {
    pub yaw: f32,
    pub pitch: f32,
}

/// How quickly the padlocked head follows (1/s) and how far it turns (radians): round to
/// either side to just short of the tail, up over the canopy, down to the panel's edge.
const PADLOCK_RATE: f32 = 6.0;
const PADLOCK_YAW: f32 = 2.8;
const PADLOCK_PITCH: (f32, f32) = (-0.6, 1.5);

/// The padlocked head turns towards the locked target: an aircraft (or another pilot's), a
/// world object or air defence unit locked on the ground; ahead without a lock.
#[allow(clippy::too_many_arguments)]
fn aim_padlock(
    state: Res<ViewState>,
    mut aim: ResMut<PadlockAim>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    observables: Query<(&Observable, &WorldPos)>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    theater: Option<Res<crate::world::Theater>>,
    time: Res<Time<Real>>,
    track: Res<crate::headtrack::HeadTrack>,
) {
    let ahead = forward_pitch(&settings, &track);
    if !state.padlock || state.view != View::Cockpit {
        *aim = PadlockAim { yaw: 0.0, pitch: ahead };
        return;
    }
    let Ok((a, pos)) = aircraft.single() else { return };
    let target =
        combat.as_deref().and_then(|c| locked_target(c, observables.iter(), theater.as_deref()));
    let (yaw, pitch) = match target {
        Some(t) => {
            let eye = eye_world(a, pos, settings.cockpit_eye());
            let local = a.orientation.inverse() * (t - eye).as_vec3();
            let yaw = (-local.x).atan2(-local.z).clamp(-PADLOCK_YAW, PADLOCK_YAW);
            let pitch =
                local.y.atan2(local.x.hypot(local.z)).clamp(PADLOCK_PITCH.0, PADLOCK_PITCH.1);
            (yaw, pitch)
        }
        None => (0.0, ahead),
    };
    let k = 1.0 - (-PADLOCK_RATE * time.delta_secs()).exp();
    aim.yaw += (yaw - aim.yaw) * k;
    aim.pitch += (pitch - aim.pitch) * k;
}

/// Where the locked target is drawn (Bevy world): an aircraft (or another pilot's), or a world
/// object locked on the ground (a little above its foot); none without a lock.
fn locked_target<'a>(
    combat: &crate::combat::Combat,
    mut observables: impl Iterator<Item = (&'a Observable, &'a WorldPos)>,
    theater: Option<&crate::world::Theater>,
) -> Option<DVec3> {
    let t = combat.sim.targeting();
    let mut drawn = |want: Observable| observables.find(|(o, _)| **o == want).map(|(_, p)| p.0);
    if let Some(i) = t.air {
        return drawn(Observable::Flight(i));
    }
    if let Some(k) = t.pilot {
        return drawn(Observable::Remote(k));
    }
    let o = combat.sim.objects().get(t.ground?)?;
    let mut p = crate::sim_render::map_point(o.x as f64 + 0.5, o.y as f64 + 0.5, 0.0);
    let hill = theater.map_or(0.0, |t| t.hills.ground_m(p.x, -p.z) as f64);
    p.y = p.y.max(hill) + 3.0;
    Some(p)
}

/// How far (m, before zooming) the tactical camera sits behind the aircraft, and the inverse
/// tactical camera behind the target; how high above the line between them, per metre back.
const TACTICAL_BACK: f64 = 60.0;
const TACTICAL_RISE: f64 = 0.3;

/// The tactical views with a locked target: from behind the aircraft towards the target (the
/// target beyond it), or the inverse, from behind the target towards the aircraft (the
/// aircraft beyond it); both framed, the mouse orbiting the camera about the nearer one. Without
/// a lock `update_rig`'s camera above and behind the aircraft stays.
#[allow(clippy::too_many_arguments)]
fn place_tactical_camera(
    state: Res<ViewState>,
    orbit: Res<Orbit>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    observables: Query<(&Observable, &WorldPos)>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut head: Query<&mut Transform, (With<HeadAnchor>, Without<EyeCamera>)>,
    mut cam: Query<&mut Transform, With<EyeCamera>>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    theater: Option<Res<crate::world::Theater>>,
    mut sites: ResMut<crate::world::StreamSites>,
) {
    let inverse = match state.view {
        View::Tactical => false,
        View::InverseTactical => true,
        _ => return,
    };
    let (Ok(mut head), Ok(mut cam_tf), Ok((a, pos)), Some(combat)) =
        (head.single_mut(), cam.single_mut(), aircraft.single(), combat.as_deref())
    else {
        return;
    };
    let Some(target) = locked_target(combat, observables.iter(), theater.as_deref()) else {
        return;
    };
    let own =
        pos.0 + (a.orientation * Vec3::Y * settings.aircraft.spec().pivot_height()).as_dvec3();
    // The camera looks along the line from the nearer one (`near`) to the farther (`far`).
    let (near, far) = if inverse { (target, own) } else { (own, target) };
    let Some(along) = (far - near).try_normalize() else { return };
    let back = TACTICAL_BACK * 2f64.powf(-state.external_zoom() as f64);
    let offset = -along * back + DVec3::Y * back * TACTICAL_RISE;
    // Orbit about the vertical and about the axis across the line.
    let right = along.as_vec3().cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
    let offset = Quat::from_rotation_y(orbit.yaw)
        * Quat::from_axis_angle(right, orbit.pitch)
        * offset.as_vec3();
    let mut eye = near + offset.as_dvec3();
    // At least 2 m above the ground (the ground under the aircraft, and the hills under the eye).
    let ground = crate::world::wu_to_bevy(0.0, 0.0, a.ground_altitude as f64).y;
    let hill = theater.as_ref().map_or(0.0, |t| t.hills.ground_m(eye.x, -eye.z) as f64);
    eye.y = eye.y.max(ground.max(hill) + 2.0);
    // Halfway between the directions to the two: both in the picture, on either side of the
    // middle.
    let to = |p: DVec3| (p - eye).normalize_or_zero();
    let look = (to(near) + to(far)).try_normalize().unwrap_or(to(far)).as_vec3();
    // The world streams round the camera (behind a far target).
    sites.view = Some(eye);
    viewpoint.altitude_wu = (eye.y / crate::world::WU) as f32;
    let world_rot = Transform::IDENTITY.looking_to(look, Vec3::Y).rotation;
    let local = a.orientation.inverse();
    *head = Transform::from_translation(local * (eye - pos.0).as_vec3())
        .with_rotation(local * world_rot);
    *cam_tf = Transform::IDENTITY;
}

/// The fly-by camera's place (Bevy world) and the aircraft's last position (its path).
#[derive(Resource, Default)]
pub struct FlyBy {
    eye: Option<DVec3>,
    last: Option<DVec3>,
    /// How far ahead the camera was set (m).
    lead: f64,
}

/// The fly-by camera is set this many seconds of flight ahead (within `FLY_BY_LEAD`), this far
/// to the side and above the path (m).
const FLY_BY_SECONDS: f64 = 3.0;
const FLY_BY_LEAD: (f64, f64) = (60.0, 500.0);
const FLY_BY_SIDE: f64 = 30.0;
const FLY_BY_UP: f64 = 6.0;

/// The fly-by view: a camera fixed in the world beside the path ahead, turned after the aircraft;
/// once the aircraft is well past, set ahead again.
#[allow(clippy::too_many_arguments)]
fn place_fly_by_camera(
    state: Res<ViewState>,
    mut fly: ResMut<FlyBy>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut head: Query<&mut Transform, (With<HeadAnchor>, Without<EyeCamera>)>,
    mut eye_cam: Query<&mut Transform, With<EyeCamera>>,
    mut viewpoint: ResMut<crate::palette::Viewpoint>,
    theater: Option<Res<crate::world::Theater>>,
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
) {
    let Ok((a, pos)) = aircraft.single() else { return };
    let last = fly.last.replace(pos.0);
    if state.view != View::FlyBy {
        fly.eye = None;
        return;
    }
    let (Ok(mut head), Ok(mut cam_tf)) = (head.single_mut(), eye_cam.single_mut()) else {
        return;
    };
    // The path: the last frame's movement, else the nose.
    let dt = time.delta_secs_f64();
    let moved = last.map(|l| pos.0 - l).filter(|d| dt > 0.0 && d.length() > 0.05 * dt);
    let (dir, speed) = match moved {
        Some(d) => (d.normalize(), d.length() / dt),
        None => ((a.orientation * Vec3::NEG_Z).as_dvec3(), 0.0),
    };
    let past = fly.eye.is_some_and(|e| {
        let to = pos.0 - e;
        to.dot(dir) > 0.0 && to.length() > fly.lead * 1.2 + 40.0
    });
    if fly.eye.is_none() || past {
        let lead = (speed * FLY_BY_SECONDS).clamp(FLY_BY_LEAD.0, FLY_BY_LEAD.1);
        let side = dir.cross(DVec3::Y).normalize_or(DVec3::X);
        let mut eye = pos.0 + dir * lead + side * FLY_BY_SIDE + DVec3::Y * FLY_BY_UP;
        let hill = theater.as_ref().map_or(0.0, |t| t.hills.ground_m(eye.x, -eye.z) as f64);
        let floor = crate::world::wu_to_bevy(0.0, 0.0, 0.0).y.max(hill) + 2.0;
        eye.y = eye.y.max(floor);
        fly.eye = Some(eye);
        fly.lead = lead;
    }
    let Some(eye) = fly.eye else { return };
    viewpoint.altitude_wu = (eye.y / crate::world::WU) as f32;
    // Looking at the pivot, what the aircraft turns about.
    let pivot = a.orientation * Vec3::Y * settings.aircraft.spec().pivot_height();
    let at = pos.0 + pivot.as_dvec3();
    let world_rot = Transform::IDENTITY.looking_to((at - eye).as_vec3(), Vec3::Y).rotation;
    let local = a.orientation.inverse();
    *head = Transform::from_translation(local * (eye - pos.0).as_vec3())
        .with_rotation(local * world_rot);
    *cam_tf = Transform::IDENTITY;
}

/// The kill camera (OPTIONS > GAME): for `KILL_CAM_SECONDS` after this player's weapon destroys
/// something, the observer camera on it, then the view before. Not in VR, nor below
/// `KILL_CAM_LOWEST` over the ground, nor with a missile in the air at the player, nor from the
/// weapon, free, observer or fly-by views.
#[derive(Resource, Default)]
pub struct KillCam {
    /// Seconds left, and the view to return to.
    left: Option<(f32, View)>,
}

const KILL_CAM_SECONDS: f32 = 3.0;
const KILL_CAM_LOWEST: f32 = 150.0;

#[allow(clippy::too_many_arguments)]
fn kill_cam(
    mut kill: ResMut<KillCam>,
    mut state: ResMut<ViewState>,
    mut cam: ResMut<ObserveCam>,
    combat: Option<ResMut<crate::combat::Combat>>,
    settings: Res<crate::settings::Settings>,
    observables: Query<(Entity, &Observable)>,
    aircraft: Query<&Aircraft, With<Player>>,
    time: Res<Time>,
    theater: Option<Res<crate::world::Theater>>,
) {
    if let Some((left, back)) = kill.left {
        // A view key took over.
        if state.view != View::Observe {
            kill.left = None;
        } else if left - time.delta_secs() <= 0.0 {
            kill.left = None;
            state.view = back;
        } else {
            kill.left = Some((left - time.delta_secs(), back));
        }
    }
    let Some(mut combat) = combat else { return };
    let Some(victim) = combat.own_kills.drain(..).last() else { return };
    let Ok(a) = aircraft.single() else { return };
    let agl = (a.altitude - a.ground_altitude) * crate::world::WU as f32;
    let threatened = combat.sim.projectiles()[..PLAYER_SLOTS.start].iter().any(|p| p.ttl != 0);
    let from = matches!(
        state.view,
        View::Cockpit
            | View::LookLeft
            | View::LookRight
            | View::LookRear
            | View::Chase
            | View::Side
            | View::Tactical
            | View::InverseTactical
    );
    if !settings.kill_cam || settings.vr || agl < KILL_CAM_LOWEST || threatened || !from {
        return;
    }
    use crate::combat::Victim;
    let want = match victim {
        Victim::Flight(i) => Some(Observable::Flight(i)),
        Victim::Unit(i) => Some(Observable::Unit(i)),
        Victim::Object(_) => None,
    };
    let entity = want.and_then(|w| observables.iter().find(|(_, o)| **o == w).map(|(e, _)| e));
    let at = match victim {
        Victim::Object(i) => combat
            .sim
            .objects()
            .get(i)
            .map(|o| crate::sim_render::map_point(o.x as f64 + 0.5, o.y as f64 + 0.5, 0.0))
            // On the rolling hills there.
            .map(|p| theater.as_ref().map_or(p, |t| crate::sim_render::on_ground(&t.hills, p))),
        _ => None,
    };
    if entity.is_none() && at.is_none() {
        return;
    }
    let back = if kill.left.is_some() { kill.left.map_or(state.view, |k| k.1) } else { state.view };
    info!("kill camera: {victim:?}");
    cam.target = entity;
    cam.last = at;
    kill.left = Some((KILL_CAM_SECONDS, back));
    state.view = View::Observe;
    state.padlock = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_of_a_crash_is_not_kept() {
        let mut v = ViewState { padlock: true, ..default() };
        v.follow_loss(true);
        assert_eq!((v.view, v.padlock), (View::Chase, false));
        // Another outside view while watching: the next flight is in the cockpit all the same.
        v.view = View::Side;
        v.follow_loss(true);
        v.follow_loss(false);
        assert_eq!((v.view, v.padlock), (View::Cockpit, true));
        // Flown from outside: it stays so.
        v = ViewState { view: View::Chase, ..default() };
        v.follow_loss(true);
        v.follow_loss(false);
        assert_eq!(v.view, View::Chase);
    }
}
