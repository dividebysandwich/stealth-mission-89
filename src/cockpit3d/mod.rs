//! The modelled 3D cockpit (desktop and VR).
//!
//! The cockpit is a Blender model (`model`: `assets-src/blend/cockpit_modern.blend` and
//! `cockpit_classic.blend`, exported to `assets/models/cockpit_*.glb`): the classic panel
//! arrangement or a modern one with high-resolution MFDs and bezel buttons. Lamps,
//! readouts and labels are faces of a live instrument atlas whose contents come from the panel
//! layouts (`layout`); the MFD screens, the attitude ball and the HUD are live canvases.
//! The HUD is shown through the combiner glass collimated to infinity, so it overlays the
//! world correctly from any head position. Around it: glare shield, canopy frame, consoles,
//! seat with ejection handle, side stick (right) and throttle (left).
//!
//! The panel's lit buttons are physical caps showing their lamp face, so their state comes
//! from the panel drawing code (`controls`). Controls are touched by VR fingertips (which
//! highlights them) and pressed with the trigger, clicked with the mouse on the desktop, or by scripts (`press=Gear`).
//! The stick and throttle are grabbed with the VR controllers (`levers`). On the desktop the
//! mouse points at the nearest part under the cursor (`pick`), and resting on one shows its
//! tooltip (`tooltips`).
//!
//! VR input arrives through `Hands` (filled by the XR module, in the cockpit frame).

mod a6_layout;
mod bake;
mod controls;
mod displays;
mod f111_layout;
mod f14_layout;
mod f15e_layout;
mod f15e_wso_layout;
mod f35c_layout;
mod f4e_layout;
pub(crate) mod hud_glass;
mod instruments;
pub mod layout;
pub mod levers;
mod model;
mod occlusion;
pub mod physical;
mod pick;
mod rafale_layout;
pub mod scene;
mod shading;
pub mod tooltips;
mod typhoon_layout;
pub mod vehicle;

pub use instruments::SceneAircraft;

use bevy::app::{HierarchyPropagatePlugin, Propagate, PropagateSet};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

pub use self::shading::{CockpitMaterial, cockpit_material_bright, in_part};
use self::shading::{GlassKind, ScreenKind, cockpit_material, cockpit_part};
use crate::camera::{EyeCamera, HeadAnchor, HeadLook, Orbit, View, ViewState};
use crate::effects::ViewPart;
use crate::flight::Player;
use crate::input::{Action, ActionEvent};
use crate::settings::{AppState, Settings};

pub use controls::{
    ConsoleButton, ConsolePanel, DragPhase, PanelKey, PanelKeys, PanelOut, PressControl,
    ScreenClick, ScreenDrag,
};
pub use displays::{
    BOARD_CANVAS, ConsoleCanvas, ConsoleScreen, EO_CANVAS, FEED_CANVAS, INFO_CANVAS, MAP_CANVAS,
    SCOPE_CANVAS,
};
pub use layout::ConsoleKey;
/// The cockpit and console models (loaded at the start; the browser's loading screen counts
/// them).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub type CockpitModelsPub = model::CockpitModels;
pub use pick::Solid;
pub use tooltips::Tip;

pub struct Cockpit3dPlugin;

impl Plugin for Cockpit3dPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<hud_glass::HudGlassMaterial>::default(),
            MaterialPlugin::<hud_glass::HmdMaterial>::default(),
            MaterialPlugin::<hud_glass::OverlayMaterial>::default(),
            MaterialPlugin::<shading::CockpitMaterial>::default(),
            MaterialPlugin::<tooltips::TipScreenMaterial>::default(),
            HierarchyPropagatePlugin::<RenderLayers>::new(PostUpdate),
        ))
        .configure_sets(
            PostUpdate,
            PropagateSet::<RenderLayers>::default().before(VisibilitySystems::CheckVisibility),
        )
        .init_resource::<Hands>()
        .init_resource::<crate::warthog::Clock>()
        .init_resource::<NightShare>()
        .init_resource::<physical::ExternalScreens>()
        .init_resource::<ConsolePanel>()
        .init_resource::<levers::CockpitAnchors>()
        .init_resource::<levers::HiddenLevers>()
        .init_resource::<pick::Shapes>()
        .init_resource::<tooltips::TipAnchor>()
        .add_message::<PressControl>()
        .add_message::<physical::PanelOsb>()
        .add_message::<ConsoleButton>()
        .add_message::<ScreenClick>()
        .add_message::<ScreenDrag>()
        .add_systems(Startup, (setup_materials, initial_look, model::load_models))
        .add_systems(OnEnter(AppState::Flight), tooltips::spawn_box)
        .add_systems(PostUpdate, (hud_glass::ink_depth, hud_glass::mark))
        .add_systems(Update, occlusion::advance)
        // The instruments' faces are made from their picture once it has loaded: the menu's
        // scene cockpits show them before any flight.
        .add_systems(Update, instruments::prepare_texture)
        // The menu's scene cockpit: its night lighting and its instruments, by its own
        // aircraft (`SceneAircraft`).
        .add_systems(
            Update,
            (sync_shading, instruments::instrument_light)
                .chain()
                .run_if(resource_exists::<SceneAircraft>)
                .run_if(in_state(AppState::Menu)),
        )
        .add_systems(
            PostUpdate,
            instruments::animate_scene
                .before(TransformSystems::Propagate)
                .run_if(in_state(AppState::Menu)),
        )
        .add_systems(
            Update,
            (
                respawn_on_style_change,
                spawn_cockpit,
                follow_eye,
                sync_materials,
                sync_shading,
                panel_light,
                legend_light,
                instruments::instrument_light,
                cockpit_visibility,
                console_stick,
                levers::hide_levers,
                pick::forget_shapes,
                tooltips::hover,
                tooltips::place_screen,
                controls::console_panel,
                hud_glass::switch_colour,
            )
                .chain()
                .run_if(in_state(AppState::Flight)),
        )
        .add_systems(
            PreUpdate,
            (
                // (A right click on a knob turns it back, not the head: `interact` first.)
                (
                    covered_pointer,
                    controls::interact,
                    levers::click_levers,
                    mouse_look,
                    levers::grab_levers,
                )
                    .chain()
                    .after(crate::input::InputSystemsSet)
                    .after(HandsUpdate)
                    .after(crate::radio_panel::PanelInput),
                physical::press.after(crate::input::InputSystemsSet),
            )
                .run_if(in_state(AppState::Flight)),
        )
        .add_systems(
            PostUpdate,
            (
                set_projection,
                displays::restyle_hud,
                displays::hud_intensity.after(displays::restyle_hud),
                hud_glass::recolour,
                displays::update_displays,
                physical::publish.after(displays::update_displays),
                model::hld_see_through.after(displays::update_displays),
                controls::animate,
                instruments::animate,
                levers::animate_levers,
                vehicle::animate,
                vehicle::gunner_head,
                update_hand_proxies,
                damage_flash,
                cockpit_lamps,
            )
                .after(crate::camera::RigSystems)
                .before(TransformSystems::Propagate)
                .run_if(in_state(AppState::Flight)),
        )
        .add_systems(OnExit(AppState::Flight), (release_cursor, physical::clear))
        // The menu's scene cockpits: their lamps, buttons and labels (the scenes draw their
        // screens over it after).
        .add_systems(
            Update,
            displays::update_displays
                .before(crate::menu_scene::ShotSet)
                .run_if(resource_exists::<crate::menu_scene::MenuScene>)
                .run_if(in_state(AppState::Menu)),
        );
    }
}

/// The XR module writes `Hands` in this set (PreUpdate).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct HandsUpdate;

/// VR controller state in the cockpit frame (index 0 = left, 1 = right).
#[derive(Resource, Default)]
pub struct Hands {
    pub hands: [Hand; 2],
    /// `Hotas::flown` when the hands last looked (`park_idle_hands`).
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub flown_seen: u32,
}

pub const BUTTON_PRIMARY: u8 = 1; // A / X
pub const BUTTON_SECONDARY: u8 = 2; // B / Y
pub const BUTTON_THUMB: u8 = 4; // thumbstick click
/// The menu button: the left hand's recentres, the right hand's opens the flight menu.
pub const BUTTON_MENU: u8 = 8;
/// The OpenXR extension with the Steam Frame controller's own interaction profile (its right
/// hand's menu button is in no other profile), nul-terminated as `openxr::ExtensionSet::other`
/// holds it, and that profile.
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
pub const FRAME_CONTROLLER_EXT: &[u8] = b"XR_VALVE_frame_controller_interaction\0";
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
pub const FRAME_CONTROLLER_PROFILE: &str = "/interaction_profiles/valve/frame_controller";
/// Thumbstick pushed up / down / left / right.
pub const BUTTON_STICK_UP: u8 = 16;
pub const BUTTON_STICK_DOWN: u8 = 32;
pub const BUTTON_STICK_LEFT: u8 = 64;
pub const BUTTON_STICK_RIGHT: u8 = 128;

#[derive(Default, Clone)]
pub struct Hand {
    /// Tracked this frame (and in a cockpit view).
    pub active: bool,
    /// Grip pose in the cockpit frame.
    pub grip: Transform,
    /// Index fingertip in the cockpit frame.
    pub finger: Vec3,
    /// Thumbstick deflection (x right, y up).
    pub thumb: Vec2,
    /// Aim pose in the headset's tracking space (not the cockpit frame; the VR menu's pointer),
    /// while tracked.
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub aim_raw: Option<Transform>,
    pub squeeze: f32,
    pub trigger: f32,
    pub buttons: u8,
    pub prev_buttons: u8,
    pub prev_trigger: f32,
    pub prev_squeeze: f32,
    /// Grabs: its grab input (`hotas::VrGrab`) is held, or toggled on (`update_grabs`).
    pub grab: bool,
    /// The grab holds something (the stick, the throttle, the ejection handle, the kneeboard,
    /// the campaign's unit window): set each frame by what it holds, so a toggled grab that took
    /// nothing lets go.
    pub holding: bool,
    /// Haptic pulse request 0..1 (consumed by the XR module).
    pub haptic: f32,
    /// The fingertip touches a cockpit control (its trigger presses that control).
    pub touching: bool,
    /// Holds the stick, the throttle or the ejection handle (`levers`).
    pub lever: bool,
    /// Carries the kneeboard (the levers are not grabbed meanwhile).
    pub carrying: bool,
    /// The thumbstick scrolls the kneeboard's key guide: it neither slews nor presses its
    /// mapped stick directions.
    pub scrolling: bool,
    /// The grip pose in the tracking space while the runtime really tracks it (not a pose it
    /// only extrapolates or pins to the head): set by the VR backends for `park_idle_hands`.
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub tracked: Option<Transform>,
    /// Put down while the HOTAS flies: hidden and its inputs ignored until its grip is
    /// pressed or its trigger pulled (`park_idle_hands`).
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub parked: bool,
    /// Seconds without input or movement, and the tracked pose it was last still at.
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub idle: f32,
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    pub rest: Option<Transform>,
}

impl Hand {
    pub fn held(&self, b: u8) -> bool {
        self.buttons & b != 0
    }
    pub fn just_pressed(&self, b: u8) -> bool {
        self.buttons & b != 0 && self.prev_buttons & b == 0
    }
    pub fn trigger_pulled(&self) -> bool {
        self.trigger > 0.7 && self.prev_trigger <= 0.7
    }
    /// Parked: hidden, its inputs dropped (but the menu button: recentring, the flight menu).
    #[cfg_attr(not(feature = "xr"), allow(dead_code))]
    fn put_away(&mut self) {
        self.active = false;
        self.aim_raw = None;
        self.squeeze = 0.0;
        self.trigger = 0.0;
        self.buttons &= BUTTON_MENU;
        self.thumb = Vec2::ZERO;
    }
    /// The grip as a button: (held, just pressed).
    pub fn grip_button(&self) -> (bool, bool) {
        (self.squeeze > GRIP_PRESS, self.squeeze > GRIP_PRESS && self.prev_squeeze <= GRIP_PRESS)
    }
}

/// The grip counts as pressed past this, and a held grab lets go below `GRIP_RELEASE`.
const GRIP_PRESS: f32 = 0.6;
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
const GRIP_RELEASE: f32 = 0.4;

/// A controller untouched this long (s) is put away when the HOTAS stick or throttle moves.
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
const PARK_IDLE: f32 = 2.0;
/// Moving more than this from where it lay (m, rad) is using it.
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
const PARK_STILL_M: f32 = 0.02;
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
const PARK_STILL_RAD: f32 = 0.1;

/// Puts the controllers the player has put down away when he flies with the HOTAS (the VR
/// backends, after reading the controllers and before `update_grabs`): a hand without input
/// or tracked movement for `PARK_IDLE` is parked when the stick or the throttle moves
/// (`flown`, `Hotas::flown`), as a controller that sleeps would otherwise float in front of
/// the face (the runtime pins it to the head). A parked hand is hidden and does nothing
/// until its grip is pressed or its trigger pulled (that press only wakes it). Only in a
/// cockpit view: the menus' pointers stay.
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
pub fn park_idle_hands(hands: &mut Hands, flown: u32, dt: f32, cockpit_view: bool) {
    let flew = std::mem::replace(&mut hands.flown_seen, flown) != flown;
    for hand in &mut hands.hands {
        if !cockpit_view {
            hand.parked = false;
        }
        if hand.parked {
            if hand.grip_button().1 || hand.trigger_pulled() {
                // Awake, without the press acting: only the held grip grabs.
                hand.parked = false;
                hand.prev_squeeze = hand.squeeze;
                hand.prev_trigger = hand.trigger;
                hand.prev_buttons = hand.buttons;
                hand.idle = 0.0;
                hand.rest = hand.tracked;
            } else {
                hand.put_away();
                continue;
            }
        }
        let used = hand.grab
            || hand.squeeze > 0.2
            || hand.trigger > 0.2
            || hand.buttons != 0
            || hand.thumb.length() > 0.3;
        let moved = match (hand.tracked, hand.rest) {
            (Some(t), Some(r)) => {
                t.translation.distance(r.translation) > PARK_STILL_M
                    || t.rotation.angle_between(r.rotation) > PARK_STILL_RAD
            }
            (Some(_), None) => true,
            _ => false,
        };
        if used || moved {
            hand.idle = 0.0;
            if hand.tracked.is_some() {
                hand.rest = hand.tracked;
            }
        } else {
            hand.idle += dt;
        }
        if flew && cockpit_view && hand.idle >= PARK_IDLE {
            hand.parked = true;
            hand.put_away();
        }
    }
}

/// Sets `Hand::grab` from the hands' grab inputs (the VR backends, after reading the
/// controllers): held, or toggled by a press (and let go when the grab took nothing).
#[cfg_attr(not(feature = "xr"), allow(dead_code))]
pub fn update_grabs(hands: &mut Hands, config: &crate::hotas::InputConfig) {
    use crate::hotas::{VrHand, VrInput};
    for (hand, side) in hands.hands.iter_mut().zip([VrHand::Left, VrHand::Right]) {
        let g = config.vr_grab(side);
        let holding = std::mem::take(&mut hand.holding);
        let (held, pressed) = match g.input {
            // Hysteresis: a held grip lets go only when mostly open.
            VrInput::Grip => {
                let edge = if hand.grab && !g.toggle { GRIP_RELEASE } else { GRIP_PRESS };
                (hand.squeeze > edge, hand.grip_button().1)
            }
            input => {
                let bit = levers::vr_bit(input);
                (hand.held(bit), hand.just_pressed(bit))
            }
        };
        hand.grab =
            if g.toggle { if pressed { !hand.grab } else { hand.grab && holding } } else { held };
    }
}

/// The HUD combiner glass (things are placed next to it).
#[derive(Component)]
pub struct HudGlass;

/// Root of the cockpit model (child of the aircraft at the design eye point, scaled to life
/// size: `AircraftSpec::cockpit_model_scale`), with the panel
/// layout it was built with, whether it has its lamps (local lights option), whether its MFDs
/// are the high-resolution ones, its model (another aircraft's may share the layout) and
/// whether its sky occlusion is baked (`Effects::cockpit_occlusion`).
#[derive(Component)]
pub struct CockpitRoot(pub layout::PanelStyle, pub bool, pub bool, pub &'static str, pub bool);

/// The air defence console's model (`tools/models/build_console.py`), the drone command center's
/// (`tools/models/build_console_drone.py`).
pub const CONSOLE_MODEL: &str = "cockpit_console";
pub const DRONE_CONSOLE_MODEL: &str = "cockpit_drone";
/// The AC-130's gunner's console (`tools/models/build_console_gunner.py`).
pub const GUNNER_CONSOLE_MODEL: &str = "cockpit_gunner";
/// How much larger than shown the console's model is built (it looked too large life size).
pub const CONSOLE_MODEL_SCALE: f32 = 1.0 / 0.95;
/// How far below the eye the console sits in VR (m): the operator's head higher in the room.
pub const VR_CONSOLE_DROP: f32 = 0.05;

/// The cockpit shown: the aircraft's, or at an air defence console its model (its origin at
/// the operator's eye, where the camera rig's head is, in VR `VR_CONSOLE_DROP` below). Panel style, model, eye point
/// in the aircraft frame, and the model's scale.
fn choice(
    settings: &Settings,
    manning: Option<&crate::station::Manning>,
) -> (layout::PanelStyle, &'static str, Vec3, f32) {
    if let Some(m) = manning.filter(|m| m.console()) {
        let drop = if settings.vr { VR_CONSOLE_DROP } else { 0.0 };
        let eye = settings.cockpit_origin() - Vec3::Y * drop;
        // The MH-60R's sensor operator: its cabin console at his own eye.
        if m.asw()
            && let Some(c) = settings.aircraft.spec().console.as_ref()
        {
            return (layout::PanelStyle::Modern, c.model, eye, CONSOLE_MODEL_SCALE);
        }
        let model = if m.drones() {
            DRONE_CONSOLE_MODEL
        } else if m.gunner() {
            GUNNER_CONSOLE_MODEL
        } else {
            CONSOLE_MODEL
        };
        return (layout::PanelStyle::Modern, model, eye, CONSOLE_MODEL_SCALE);
    }
    let (style, stem) = settings.cockpit();
    (style, stem, settings.cockpit_origin(), settings.aircraft.spec().cockpit_model_scale())
}

/// Keeps the cockpit at the eye point (in VR it follows the cockpit size).
fn follow_eye(
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    mut roots: Query<&mut Transform, With<CockpitRoot>>,
) {
    let eye = choice(&settings, manning.as_deref()).2;
    for mut tf in &mut roots {
        if tf.translation != eye {
            tf.translation = eye;
        }
    }
}

/// Rebuilds the cockpit when the panel layout, the local lights setting or the MFD resolution
/// changes.
fn respawn_on_style_change(
    mut commands: Commands,
    settings: Res<Settings>,
    manning: Option<Res<crate::station::Manning>>,
    roots: Query<(Entity, &CockpitRoot)>,
) {
    let (want, stem, _, _) = choice(&settings, manning.as_deref());
    for (e, root) in &roots {
        if root.0 != want
            || root.1 != settings.local_lights
            || root.2 != settings.hires_displays()
            || root.3 != stem
            || root.4 != settings.effects.cockpit_occlusion
        {
            commands.entity(e).despawn();
        }
    }
}

/// Shared cockpit materials.
#[derive(Resource)]
pub struct CockpitMaterials {
    pub panel_grey: Handle<CockpitMaterial>,
    /// A lighter panel face (the F-117A's), as light as that only by day: it darkens to the
    /// panel grey as the daylight goes (`panel_light`).
    pub panel_light: Handle<CockpitMaterial>,
    pub dark: Handle<CockpitMaterial>,
    pub black: Handle<CockpitMaterial>,
    pub frame: Handle<CockpitMaterial>,
    pub seat: Handle<CockpitMaterial>,
    pub cushion: Handle<CockpitMaterial>,
    pub yellow: Handle<CockpitMaterial>,
    pub rubber: Handle<CockpitMaterial>,
    pub metal: Handle<CockpitMaterial>,
    pub hand: Handle<CockpitMaterial>,
    pub flash: Handle<CockpitMaterial>,
    /// Frame around the control a VR fingertip touches.
    pub highlight: Handle<CockpitMaterial>,
    /// The analog instruments' faces, needles, drums and flags (`instruments`), and their
    /// cover glass.
    pub inst_face: Handle<CockpitMaterial>,
    pub inst_glass: Handle<CockpitMaterial>,
}

fn setup_materials(
    mut commands: Commands,
    mut materials: ResMut<Assets<CockpitMaterial>>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    // Structure materials are always lit; the panel picture and labels follow the options.
    let mut m = |c: Color, rough: f32, metal: f32| {
        materials.add(cockpit_part(
            StandardMaterial {
                base_color: c,
                perceptual_roughness: rough,
                metallic: metal,
                fog_enabled: false,
                ..default()
            },
            ViewPart::Cockpit,
        ))
    };
    let panel_grey = m(Color::srgb(0.20, 0.22, 0.24), 0.8, 0.0);
    let panel_light = m(PANEL_LIGHT_DAY.into(), 0.8, 0.0);
    let dark = m(Color::srgb(0.09, 0.10, 0.11), 0.85, 0.0);
    let black = m(Color::srgb(0.02, 0.02, 0.02), 0.9, 0.0);
    let frame = m(Color::srgb(0.13, 0.14, 0.15), 0.7, 0.2);
    let seat = m(Color::srgb(0.16, 0.17, 0.15), 0.9, 0.0);
    let cushion = m(Color::srgb(0.22, 0.21, 0.17), 1.0, 0.0);
    let yellow = m(Color::srgb(0.85, 0.7, 0.05), 0.6, 0.0);
    let rubber = m(Color::srgb(0.05, 0.05, 0.05), 0.95, 0.0);
    let metal = m(Color::srgb(0.45, 0.46, 0.48), 0.4, 0.8);
    let hand = m(Color::srgb(0.25, 0.27, 0.3), 0.8, 0.0);
    let flash = materials.add(cockpit_material_bright(StandardMaterial {
        base_color: Color::srgba(0.9, 0.0, 0.0, 0.45),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    }));
    let highlight = materials.add(cockpit_material(StandardMaterial {
        base_color: Color::srgb(1.0, 0.9, 0.4),
        emissive: LinearRgba::rgb(2.0, 1.6, 0.6),
        unlit: true,
        fog_enabled: false,
        ..default()
    }));
    // The instruments are made of paint and metal: always lit, glowing only at night.
    let blank = instruments::blank_face(&mut images);
    let inst_face = materials.add(cockpit_part(
        StandardMaterial {
            base_color_texture: Some(blank.clone()),
            emissive_texture: Some(blank),
            emissive: LinearRgba::BLACK,
            perceptual_roughness: 0.7,
            fog_enabled: false,
            ..default()
        },
        ViewPart::Gauges,
    ));
    // Black and all but clear, unlit: lit, Bevy's even ambient light on a smooth surface
    // veiled the dial grey. With `Effects::dial_glass` it catches the sun and the sky
    // (`GlassKind::Dial`, in the glare shield's shade where that falls on it).
    let mut glass = cockpit_part(
        StandardMaterial {
            base_color: Color::srgba(0.0, 0.0, 0.0, 0.04),
            alpha_mode: AlphaMode::Premultiplied,
            unlit: true,
            fog_enabled: false,
            ..default()
        },
        ViewPart::Gauges,
    );
    glass.extension.cover_glass = true;
    let inst_glass = materials.add(glass);
    commands.insert_resource(instruments::InstrumentTexture::load(&server));
    commands.insert_resource(CockpitMaterials {
        panel_grey,
        panel_light,
        dark,
        black,
        frame,
        seat,
        cushion,
        yellow,
        rubber,
        metal,
        hand,
        flash,
        highlight,
        inst_face,
        inst_glass,
    });
}

/// How dark an air defence console's shelter is (the night darkness, 0..1).
const SHELTER_DARK: f32 = 0.5;

/// Whether the cockpit is drawn lit (otherwise flat, like the classic panel pictures).
pub fn lighting_on(s: &Settings) -> bool {
    s.shadows || s.local_lights
}

fn sync_materials(
    settings: Res<Settings>,
    extra: Query<&displays::LitMaterial>,
    added: Query<(), Added<displays::LitMaterial>>,
    mut materials: ResMut<Assets<CockpitMaterial>>,
    mut last: Local<Option<bool>>,
) {
    let lit = lighting_on(&settings);
    if *last == Some(lit) && added.is_empty() {
        return;
    }
    *last = Some(lit);
    for h in extra.iter().map(|l| &l.0) {
        if let Some(mut m) = materials.get_mut(h)
            && m.base.unlit == lit
        {
            m.base.unlit = !lit;
        }
    }
}

/// Every cockpit material's shader variant follows its `unlit` and the lighting options, and
/// its darkness the night's (also materials created later).
#[allow(clippy::too_many_arguments)]
fn sync_shading(
    settings: Res<Settings>,
    sky: Res<crate::sky::Sky>,
    hud: Option<Res<crate::hud::HudState>>,
    lighting: Res<crate::lighting::LightingState>,
    manning: Option<Res<crate::station::Manning>>,
    mut materials: ResMut<Assets<CockpitMaterial>>,
    bursts: Res<crate::flashes::Bursts>,
    warnings: Option<Res<crate::panel::Warnings>>,
    mfd: Option<Res<crate::mfd::MfdState>>,
    mut share: ResMut<NightShare>,
    (scene, tube): (Option<Res<SceneAircraft>>, Option<Res<crate::goggles::Tube>>),
) {
    // The F-14's FLIR picture black hot: its grey picture inverted.
    let invert = mfd.is_some_and(|m| m.black_hot && m.flir_on());
    // Bevy's full lighting (the clustered point light loop) only for local lights: on the
    // Steam Frame it costs about 10 ms of GPU time.
    let full = settings.local_lights;
    let shadows = settings.shadows;
    // Night vision goggles: the cockpit in green too, and as well seen on a moonless night.
    // With their tube (goggles.rs) only inside it (cockpit.wgsl `nvg_seen`): lit for the eye
    // round it, the shader lifting the night inside.
    let goggles = hud.is_some_and(|h| h.nvg);
    let tube = goggles && tube.is_some_and(|t| t.0);
    let nvg = goggles && !tube;
    // In 1/64 steps: a change re-uploads every cockpit material.
    let q = |v: f32| (v * 64.0).round() / 64.0;
    // A combat flash nearby lifts the darkness for a moment (in quarter steps: few re-uploads).
    let lift = (bursts.cockpit.min(1.0) * 4.0).round() / 4.0;
    let dark = if sky.on && !nvg { q(sky.cockpit_dark * (1.0 - lift)) } else { 0.0 };
    // An air defence console's shelter has no windows: dark but for its screens and buttons.
    let console = manning.as_ref().is_some_and(|m| m.console())
        || scene.as_ref().is_some_and(|s| s.kind().is_none());
    let dark = if console && !nvg { SHELTER_DARK } else { dark };
    let daylight = if goggles { q(lighting.daylight.clamp(0.0, 1.0)) } else { 0.0 };
    let night = |m: &CockpitMaterial| {
        Vec4::new(
            if m.extension.bright { 0.0 } else { dark },
            // 2: with the goggles effect (stronger grain); 3: only inside their tube.
            if tube {
                3.0
            } else if nvg {
                1.0 + settings.effects.nvg as u32 as f32
            } else {
                0.0
            },
            // Pictures (the tracking camera) are lit by themselves: the goggles' daylight gain,
            // the night's would wash them out.
            if m.extension.bright { 1.0 } else { daylight },
            !settings.modern_shading as u32 as f32,
        )
    };
    // Night lighting: a red flood light (blue-green under the goggles) as the daylight goes,
    // in 1/16 steps; the master caution's pulse while a warning is on.
    let flood = if settings.effects.cockpit_night && !console {
        let k = q16(((FLOOD_DUSK - lighting.daylight) / FLOOD_DUSK).clamp(0.0, 1.0));
        let colour = match shown_light(&settings, manning.as_deref(), scene.as_deref()) {
            _ if nvg => FLOOD_NVG,
            Some(l) => l.flood(),
            None => FLOOD_RED,
        };
        let caution = warnings.as_ref().is_some_and(|w| w.caution()) && k > 0.0;
        (colour * k).extend(caution as u32 as f32)
    } else {
        Vec4::ZERO
    };
    let retro = crate::palette::view_retro(&settings);
    // Pixelize: the parts it leaves sharp.
    let sharp_of = |m: &CockpitMaterial| {
        let sharp = m.extension.part.is_some_and(|p| crate::palette::pixel_sharp(&settings, p));
        let mono = if m.extension.mono { 1.0 + invert as u32 as f32 } else { 0.0 };
        Vec4::new(sharp as u32 as f32, mono, 0.0, 0.0)
    };
    let flood_of = |m: &CockpitMaterial| if m.extension.bright { Vec4::ZERO } else { flood };
    // How far the night lighting is in (the instruments' backlit ink).
    let night_share = if settings.effects.cockpit_night && !console {
        q16(((FLOOD_DUSK - lighting.daylight) / FLOOD_DUSK).clamp(0.0, 1.0))
    } else {
        0.0
    };
    share.set_if_neq(NightShare { night: night_share });
    // The sky's light from above, the ground's from below.
    let (sky, ground) = if settings.effects.cockpit_sky {
        (lighting.cockpit_sky.extend(1.0), lighting.cockpit_ground.extend(0.0))
    } else {
        (Vec4::ZERO, Vec4::ZERO)
    };
    // The screens' and the instruments' glass catches the sun (with its shadows: the glare
    // shield's shade).
    let glass_of = |m: &CockpitMaterial| {
        if !shadows {
            return None;
        }
        match m.extension.screen {
            Some(ScreenKind::Lcd) if settings.effects.screen_glare => Some(GlassKind::Lcd),
            Some(ScreenKind::Tube) if settings.effects.screen_glare => Some(GlassKind::Tube),
            // The 3D instruments' cover glass (`instruments`).
            _ if m.extension.cover_glass && settings.effects.dial_glass => Some(GlassKind::Dial),
            _ => None,
        }
    };
    // The screens stay at full brightness at night: dimmed, they were hard to read in VR.
    let glow_of = |m: &CockpitMaterial| {
        let glass = glass_of(m).map_or(0.0, |g| g as u32 as f32);
        Vec4::new(1.0, glass, m.extension.glow_twin as u32 as f32, 0.0)
    };
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, m)| {
            m.extension.unlit != m.base.unlit
                || m.extension.full != full
                || m.extension.shadows != shadows
                || m.extension.glass != glass_of(m).is_some()
                || m.extension.one_sample != settings.vr
                || m.extension.night != night(m)
                || m.extension.flood != flood_of(m)
                || m.extension.retro != retro
                || m.extension.sharp != sharp_of(m)
                || m.extension.glow != glow_of(m)
                || m.extension.sky != sky
                || m.extension.ground != ground
        })
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut m) = materials.get_mut(id) {
            m.extension.unlit = m.base.unlit;
            m.extension.full = full;
            m.extension.shadows = shadows;
            m.extension.glass = glass_of(&m).is_some();
            m.extension.one_sample = settings.vr;
            m.extension.night = night(&m);
            m.extension.flood = flood_of(&m);
            m.extension.retro = retro;
            m.extension.sharp = sharp_of(&m);
            m.extension.glow = glow_of(&m);
            m.extension.sky = sky;
            m.extension.ground = ground;
        }
    }
}

/// How far the cockpit is in its night lighting (`sync_shading`): `night` 0 by day .. 1 at
/// night (0 with the night lighting off and at an air defence console).
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub(super) struct NightShare {
    pub night: f32,
}

/// The lighter panel face's colour by day (linear: about sRGB 0.30 / 0.32 / 0.34, the F-117A's
/// panel deep in the shade of its glare shield), and at night (the panel grey's).
const PANEL_LIGHT_DAY: LinearRgba = LinearRgba::rgb(0.073, 0.084, 0.095);
const PANEL_LIGHT_NIGHT: LinearRgba = LinearRgba::rgb(0.0331, 0.0397, 0.0470);
/// The daylight from which the face is fully light, and below which it is the panel grey.
const PANEL_LIGHT_DAYLIGHT: (f32, f32) = (0.15, 0.6);

/// The lighter panel face darkens with the daylight (in 1/16 steps: a change re-uploads the
/// material): lit only by the ambient light and the flood light at night, it stood out much
/// lighter than the rest of the cockpit.
fn panel_light(
    lighting: Res<crate::lighting::LightingState>,
    mats: Res<CockpitMaterials>,
    mut materials: ResMut<Assets<CockpitMaterial>>,
) {
    let (lo, hi) = PANEL_LIGHT_DAYLIGHT;
    let t = q16(((lighting.daylight - lo) / (hi - lo)).clamp(0.0, 1.0));
    let colour: Color = PANEL_LIGHT_NIGHT.mix(&PANEL_LIGHT_DAY, t).into();
    if materials.get(&mats.panel_light).is_some_and(|m| m.base.base_color != colour)
        && let Some(mut m) = materials.get_mut(&mats.panel_light)
    {
        m.base.base_color = colour;
    }
}

/// The legends printed on the panels glow in the night lighting's colour as it gets dark (in
/// 1/16 steps: a change re-uploads the material).
fn legend_light(
    settings: Res<Settings>,
    manning: Option<Res<crate::station::Manning>>,
    lighting: Res<crate::lighting::LightingState>,
    legends: Query<&displays::Legend>,
    mut materials: ResMut<Assets<CockpitMaterial>>,
) {
    let day = LinearRgba::gray(displays::LEGEND_GLOW);
    let glow = match night_light(&settings, manning.as_deref()) {
        Some(l) if settings.effects.cockpit_night => {
            let k = q16(((FLOOD_DUSK - lighting.daylight) / FLOOD_DUSK).clamp(0.0, 1.0));
            day.mix(&(l.ink() * displays::LEGEND_GLOW), k)
        }
        _ => day,
    };
    for l in &legends {
        if materials.get(&l.0).is_some_and(|m| m.base.emissive != glow)
            && let Some(mut m) = materials.get_mut(&l.0)
        {
            m.base.emissive = glow;
        }
    }
}

/// The cockpit's night flood light: full below this daylight's share of it, red (linear,
/// added to what the surfaces reflect), and the blue-green the goggles tolerate (cockpit.wgsl
/// `NVG_FLOOD`: its brightness to them against the red's).
const FLOOD_DUSK: f32 = 0.3;
const FLOOD_RED: Vec3 = Vec3::new(0.15, 0.02, 0.01);
const FLOOD_NVG: Vec3 = Vec3::new(0.004, 0.025, 0.018);
/// NVIS green's flood (as bright to the eye as the red).
const FLOOD_GREEN: Vec3 = Vec3::new(0.02, 0.058, 0.008);

impl layout::NightLight {
    /// The flood light's colour (linear, added to what the surfaces reflect).
    pub fn flood(self) -> Vec3 {
        match self {
            Self::Red => FLOOD_RED,
            Self::NvisGreen => FLOOD_GREEN,
        }
    }

    /// The flood lamps' colour (linear).
    pub fn lamp(self) -> Color {
        match self {
            Self::Red => Color::linear_rgb(1.0, 0.1, 0.05),
            Self::NvisGreen => Color::linear_rgb(0.26, 1.0, 0.1),
        }
    }

    /// The backlit instruments' ink at full brightness (linear).
    pub fn ink(self) -> LinearRgba {
        match self {
            Self::Red => LinearRgba::rgb(1.0, 0.03, 0.015),
            Self::NvisGreen => LinearRgba::rgb(0.26, 1.0, 0.1),
        }
    }
}

/// The night lighting's colour of the cockpit shown: a menu scene's own aircraft's
/// (`SceneAircraft`), else the flight's (`night_light`).
pub(super) fn shown_light(
    settings: &Settings,
    manning: Option<&crate::station::Manning>,
    scene: Option<&SceneAircraft>,
) -> Option<layout::NightLight> {
    let Some(s) = scene else { return night_light(settings, manning) };
    let kind = s.kind()?;
    let crew = matches!(s.seat, scene::Seat::Crew(_));
    let seat = Settings { aircraft: kind, gunner_cockpit: crew, ..settings.clone() };
    Some(seat.cockpit().0.night_light())
}

/// The colour the cockpit is lit in at night; None at an air defence console (its room's own
/// lamp).
pub fn night_light(
    settings: &Settings,
    manning: Option<&crate::station::Manning>,
) -> Option<layout::NightLight> {
    if manning.is_some_and(|m| m.console()) {
        return None;
    }
    Some(settings.cockpit().0.night_light())
}

/// In 1/16 steps: a change re-uploads every cockpit material.
fn q16(v: f32) -> f32 {
    (v * 16.0).round() / 16.0
}

#[derive(Component)]
struct HandProxy(usize);

#[derive(Component)]
struct FingerProxy(usize);

#[derive(Component)]
struct FlashQuad;

#[derive(Component)]
struct CockpitLamp;

/// The air defence shelter's red dome light (lumens: the desk about 1.5 m off, see
/// `crate::lighting::LUX_PER_UNIT`).
const CONSOLE_LAMP_LUMENS: f32 = 30_000.0;

/// Flood lamps: on with the local lighting option, brighter as it gets dark (the air defence
/// shelter's dome light always as bright).
fn cockpit_lamps(
    settings: Res<Settings>,
    manning: Option<Res<crate::station::Manning>>,
    lighting: Res<crate::lighting::LightingState>,
    mut q: Query<&mut PointLight, With<CockpitLamp>>,
) {
    // The aircraft's night lighting colour (a console's lamp keeps the model's).
    let colour = night_light(&settings, manning.as_deref()).map(|l| l.lamp());
    // As bright as in the cockpit model's size, which brings them nearer.
    let k = choice(&settings, manning.as_deref()).3;
    // The air defence shelter's dome light: the closed shelter's only light, day or night.
    let lumens = match (settings.local_lights, manning.is_some_and(|m| m.console())) {
        (false, _) => 0.0,
        (true, true) => CONSOLE_LAMP_LUMENS / (k * k),
        (true, false) => (300.0 + 1500.0 * (1.0 - lighting.daylight)) / (k * k),
    };
    for mut l in &mut q {
        if l.intensity != lumens {
            l.intensity = lumens;
        }
        if let Some(c) = colour
            && l.color != c
        {
            l.color = c;
        }
    }
}

/// The cockpit is only drawn from the pilot's seat, not in the external views.
fn cockpit_visibility(
    state: Res<ViewState>,
    hide: Option<Res<crate::camera::HideOwnAircraft>>,
    mut roots: Query<&mut Visibility, With<CockpitRoot>>,
) {
    let inside =
        matches!(state.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear)
            && !hide.is_some_and(|h| h.0);
    for mut v in &mut roots {
        v.set_if_neq(if inside { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// At an air defence console the hand controller slews a Gepard's gun (a Patriot's has none), at
/// a drone command center it flies the drone or slews its camera; in a gunner's cockpit the
/// stick slews the pod.
fn console_stick(
    manning: Option<Res<crate::station::Manning>>,
    mut q: Query<(Ref<levers::Stick>, &mut Visibility, &mut tooltips::Tip)>,
) {
    let Some(m) = manning else { return };
    // A gunner's cockpit's stick slews the pod (the A-6's slew stick).
    if m.cockpit() {
        for (stick, _, mut tip) in &mut q {
            if stick.is_added() {
                *tip = tooltips::slew_stick_tip();
            }
        }
        return;
    }
    for (stick, mut v, mut tip) in &mut q {
        v.set_if_neq(if m.gepard() || m.drones() || m.gunner() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if stick.is_added() {
            *tip = tooltips::console_stick_tip();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_cockpit(
    mut commands: Commands,
    existing: Query<(), With<CockpitRoot>>,
    player: Query<Entity, With<Player>>,
    head: Query<Entity, With<HeadAnchor>>,
    mats: Res<CockpitMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CockpitMaterial>>,
    mut hud_materials: ResMut<Assets<hud_glass::HudGlassMaterial>>,
    mut images: ResMut<Assets<Image>>,
    fonts: Res<crate::font::Fonts>,
    (tc_image, tc_wide): (
        Option<Res<crate::trackcam::TrackCamImage>>,
        Option<Res<crate::trackcam::TrackCamWide>>,
    ),
    (settings, manning): (Res<Settings>, Option<Res<crate::station::Manning>>),
    models: Res<model::CockpitModels>,
    server: Res<AssetServer>,
    assets: model::ModelAssets,
    mut anchors: ResMut<levers::CockpitAnchors>,
) {
    if !existing.is_empty() {
        return;
    }
    let (Ok(aircraft), Ok(head)) = (player.single(), head.single()) else { return };
    let (style, stem, eye, scale) = choice(&settings, manning.as_deref());
    let Some(file) = models.0.get(stem) else { return };
    let library = models.0.get(instruments::LIBRARY);
    if !server.is_loaded_with_dependencies(file)
        || library.is_some_and(|l| !server.is_loaded_with_dependencies(l))
    {
        return;
    }
    let layout = layout::PanelLayout::for_style(style);
    let root = commands
        .spawn((
            CockpitRoot(
                layout.style,
                settings.local_lights,
                settings.hires_displays(),
                stem,
                settings.effects.cockpit_occlusion,
            ),
            Transform::from_translation(eye).with_scale(Vec3::splat(1.0 / scale)),
            Visibility::default(),
            // Only the eye cameras: the targeting pod's (an air defence console's EO camera on
            // its mast), the recon and the unit view cameras never see the cockpit, the
            // console room or the hands, nor are lit by its lamps.
            Propagate(eye_only()),
        ))
        .id();
    commands.entity(aircraft).add_child(root);

    let panel =
        displays::panel_materials(&mut commands, root, &layout, &mut materials, &mut images);
    let mut spawner = model::Spawner::new(
        &mats,
        &panel,
        &layout,
        &fonts,
        tc_image.as_deref(),
        settings.classic_hud,
        settings.local_lights,
        settings.hires_displays(),
        settings.hud_glass_scale(),
        &mut meshes,
        &mut materials,
        &mut hud_materials,
        &mut images,
    );
    spawner.tc_wide = tc_wide.map(|w| crate::trackcam::TrackCamImage(w.0.clone()));
    spawner.occlusion = settings.effects.cockpit_occlusion;
    spawner.library = library.cloned();
    spawner.spawn(&mut commands, &assets, file, root);
    *anchors = spawner.anchors;
    anchors.hud_glass_bottom = anchors.hud_glass_bottom.map(|p| p / scale);
    anchors.hud_glass_top = anchors.hud_glass_top.map(|p| p / scale);

    for i in 0..2 {
        let palm = commands
            .spawn((
                HandProxy(i),
                Mesh3d(meshes.add(Cuboid::new(0.05, 0.03, 0.09))),
                MeshMaterial3d(mats.hand.clone()),
                Transform::default(),
                Visibility::Hidden,
                NoFrustumCulling,
                bevy::light::NotShadowCaster,
            ))
            .id();
        let finger = commands
            .spawn((
                FingerProxy(i),
                Mesh3d(meshes.add(Sphere::new(0.007))),
                MeshMaterial3d(mats.metal.clone()),
                Transform::default(),
                Visibility::Hidden,
                NoFrustumCulling,
                bevy::light::NotShadowCaster,
            ))
            .id();
        commands.entity(root).add_children(&[palm, finger]);
    }
    let flash = commands
        .spawn((
            FlashQuad,
            Mesh3d(meshes.add(Rectangle::new(2.0, 2.0))),
            MeshMaterial3d(mats.flash.clone()),
            Transform::from_xyz(0.0, 0.0, -0.25),
            Visibility::Hidden,
            NoFrustumCulling,
            bevy::light::NotShadowCaster,
            eye_only(),
        ))
        .id();
    commands.entity(head).add_child(flash);
}

/// The render layers of the cockpit: the eye cameras' only.
fn eye_only() -> RenderLayers {
    RenderLayers::layer(crate::camera::MAIN_LOD_LAYER)
}

/// Palm boxes following the VR controllers (the fingertip is the palm's front).
fn update_hand_proxies(
    hands: Res<Hands>,
    mut palms: Query<(&HandProxy, &mut Transform, &mut Visibility), Without<FingerProxy>>,
    mut fingers: Query<(&FingerProxy, &mut Transform, &mut Visibility), Without<HandProxy>>,
) {
    let vis_of = |active: bool| if active { Visibility::Inherited } else { Visibility::Hidden };
    for (p, mut tf, mut vis) in &mut palms {
        let h = &hands.hands[p.0];
        vis.set_if_neq(vis_of(h.active));
        if h.active {
            *tf = h.grip;
        }
    }
    for (p, mut tf, mut vis) in &mut fingers {
        let h = &hands.hands[p.0];
        vis.set_if_neq(vis_of(h.active));
        if h.active {
            tf.translation = h.finger;
        }
    }
}

/// Red flash over the view when hit.
fn damage_flash(
    mut flash: ResMut<crate::hud::DamageFlash>,
    mut q: Query<&mut Visibility, With<FlashQuad>>,
) {
    let on = flash.0 > 0;
    if on {
        flash.0 -= 1;
    }
    for mut v in &mut q {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Leaning this far in (or back, metres) with the tracker zoom reaches the narrowest (widest)
/// field of view.
const LEAN_FULL: f32 = 0.15;
/// How fast the tracker zoom follows the lean (1/s).
const LEAN_RATE: f32 = 12.0;

/// The cockpit view's vertical field of view with the tracker zoom (`Settings::tracking_zoom`)
/// for a lean `z` (metres, back positive): the centred one, narrowing leaning in, widening
/// leaning back (even in the tangent, as a zoom).
fn lean_fov(settings: &Settings, z: f32) -> f32 {
    let tan = |deg: f32| (deg.to_radians() / 2.0).tan();
    let t = (z / LEAN_FULL).clamp(-1.0, 1.0);
    let (centre, end) = if t < 0.0 {
        (tan(settings.tracking_fov_default), tan(settings.tracking_fov_min))
    } else {
        (tan(settings.tracking_fov_default), tan(settings.tracking_fov_max))
    };
    2.0 * (centre + (end - centre) * t.abs()).atan()
}

/// Desktop: a normal perspective projection (with the tracker zoom, the lean's field of view in
/// the cockpit views).
fn set_projection(
    settings: Res<Settings>,
    state: Res<ViewState>,
    mut cams: Query<(&mut Camera, &mut Projection), With<EyeCamera>>,
    track: Res<crate::headtrack::HeadTrack>,
    time: Res<Time<Real>>,
    mut leaned: Local<Option<f32>>,
) {
    if settings.vr {
        return;
    }
    let cockpit =
        matches!(state.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);
    let lean = track
        .pose()
        .filter(|_| settings.head_tracking && settings.tracking_zoom && cockpit)
        .map(|p| lean_fov(&settings, p.pos.z));
    *leaned = lean.map(|want| {
        let k = 1.0 - (-LEAN_RATE * time.delta_secs()).exp();
        leaned.map_or(want, |was| was + (want - was) * k)
    });
    for (mut camera, mut projection) in &mut cams {
        if camera.sub_camera_view.is_some() {
            camera.sub_camera_view = None;
        }
        if let Projection::Perspective(p) = projection.as_mut() {
            let base = leaned.unwrap_or(if state.wide { 85f32 } else { 65f32 }.to_radians());
            let zooms = state.first_person() || state.view == View::Free;
            let magnify = if zooms { state.magnify } else { 1.0 };
            let fov = 2.0 * ((base / 2.0).tan() / magnify).atan();
            if p.fov != fov {
                p.fov = fov;
            }
        }
    }
}

/// Strongest mouse wheel magnification in the cockpit.
const MAX_MAGNIFY: f32 = 6.0;

/// Wheel notches a second the view zoom keys turn while held.
pub(crate) const ZOOM_KEY_NOTCHES: f32 = 4.0;

/// How fast the view pan keys (a look axis fully over) turn the head or orbit the camera
/// (radians a second; in the cockpit slower when zoomed in).
pub(crate) const LOOK_RATE: f32 = 1.8;

/// On the desktop the campaign's Ops screen and the livery editor cover the view: the mouse is
/// theirs, it neither turns the head behind them (which takes the cursor away from them) nor
/// clicks in the cockpit. (The in-flight menu over the Ops screen is drawn in the view.)
fn covered_pointer(
    settings: Res<Settings>,
    menu: Res<crate::flight_menu::FlightMenu>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    editor: Res<crate::livery::LiveryEditor>,
    mut controls: ResMut<crate::input::FlightControls>,
) {
    let ops = campaign.is_some_and(|c| c.screen_open()) && !menu.open;
    if !settings.vr && (ops || editor.open()) {
        controls.mouse_flies = false;
        controls.mouse_look = false;
        controls.mouse_look_pressed = false;
        controls.click = false;
        controls.click_pressed = false;
    }
}

/// Desktop mouse look: hold the right button (`Action::MouseLook`) and move the mouse. The look-view keys turn the
/// head to that side (and reset the free look). In the external views the mouse orbits the
/// camera around the aircraft (reset when an external view is selected). The wheel with the
/// button held zooms, as the view zoom keys and axis do. The view pan keys and look axes turn the head
/// or orbit the camera as the mouse does. With mouse look while tracking off, the button
/// does nothing in the cockpit while a head tracker sends. In mouse flight the cursor is locked
/// without the button.
#[allow(clippy::too_many_arguments)]
fn mouse_look(
    settings: Res<Settings>,
    motion: Res<AccumulatedMouseMotion>,
    mut look: ResMut<HeadLook>,
    mut orbit: ResMut<Orbit>,
    mut actions: MessageReader<ActionEvent>,
    mut state: ResMut<ViewState>,
    mut cursor: Query<&mut CursorOptions, With<bevy::window::PrimaryWindow>>,
    scroll: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    controls: Res<crate::input::FlightControls>,
    time: Res<Time<Real>>,
    tracker: Option<Res<crate::headtrack::HeadTrack>>,
) {
    for ActionEvent(a) in actions.read() {
        if matches!(
            a,
            Action::ViewCockpit
                | Action::LookAhead
                | Action::LookLeft
                | Action::LookRight
                | Action::LookRear
        ) {
            *look = HeadLook::default();
            state.magnify = 1.0;
        }
        if matches!(
            a,
            Action::ViewChase
                | Action::ViewSlot
                | Action::ViewSide
                | Action::ViewTactical
                | Action::ViewInverseTactical
                | Action::ViewMissile
        ) {
            *orbit = Orbit::from_args();
            state.wheel_zoom = 0.0;
        }
    }
    if settings.vr {
        return;
    }
    let cockpit =
        matches!(state.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);
    let tracked = settings.head_tracking
        && !settings.tracking_mouse_look
        && tracker.is_some_and(|t| t.source.is_some());
    let held = controls.mouse_look && !(cockpit && tracked);
    if let Ok(mut c) = cursor.single_mut() {
        let (grab, visible) = if held || controls.mouse_flies {
            (CursorGrabMode::Locked, false)
        } else {
            (CursorGrabMode::None, true)
        };
        if c.grab_mode != grab {
            c.grab_mode = grab;
            c.visible = visible;
        }
    }
    // The free view turns and zooms itself (`camera::place_free_camera`).
    if state.view == View::Free {
        return;
    }
    // The wheel zooms while the button is held, and the view zoom keys: in the cockpit (and
    // under the parachute) it narrows the view, outside it moves the camera in and out.
    let wheel = if held { crate::key_guide::wheel_notches(&scroll) } else { 0.0 };
    let notches = wheel + controls.view_zoom * ZOOM_KEY_NOTCHES * time.delta_secs();
    if notches != 0.0 {
        if state.first_person() {
            state.magnify = (state.magnify * 1.2f32.powf(notches)).clamp(1.0, MAX_MAGNIFY);
        } else {
            state.wheel_zoom = (state.wheel_zoom + notches * 0.25)
                .clamp(-(crate::camera::MAX_UNZOOM + state.zoom) as f32, 4.0 - state.zoom as f32);
        }
    }
    // The pan keys and look axes as a mouse move (screen pixels, y down).
    let mut delta = Vec2::new(controls.look.x, -controls.look.y) * LOOK_RATE * time.delta_secs();
    if held {
        delta += motion.delta * if cockpit { 0.004 } else { 0.006 };
    }
    if delta == Vec2::ZERO {
        return;
    }
    if cockpit {
        // Slower when zoomed in, so the view moves as far on the screen per mouse move.
        let d = delta / state.magnify;
        look.yaw = (look.yaw - d.x).clamp(-2.6, 2.6);
        look.pitch = (look.pitch - d.y).clamp(-1.2, 1.3);
    } else {
        // External views: orbit the camera around the aircraft (under the parachute: look
        // around, slower when zoomed in).
        let d = if state.first_person() { delta / state.magnify } else { delta };
        orbit.yaw -= d.x;
        orbit.pitch = (orbit.pitch + d.y).clamp(-1.5, 1.5);
    }
}

/// `--head-look yaw,pitch` (degrees): initial free look, `--magnify x` the view narrowed as
/// with the mouse wheel (screenshots of the cockpit).
fn initial_look(mut look: ResMut<HeadLook>, mut state: ResMut<ViewState>) {
    let args: Vec<String> = std::env::args().collect();
    if let Some(m) = args
        .iter()
        .position(|a| a == "--magnify")
        .and_then(|i| args.get(i + 1)?.parse::<f32>().ok())
    {
        state.magnify = m.clamp(1.0, MAX_MAGNIFY);
    }
    if let Some(v) = args.iter().position(|a| a == "--head-look").and_then(|i| args.get(i + 1)) {
        let mut it = v.split(',').map(|x| x.parse::<f32>().unwrap_or(0.0).to_radians());
        look.yaw = it.next().unwrap_or(0.0);
        look.pitch = it.next().unwrap_or(0.0);
    }
}

fn release_cursor(mut cursor: Query<&mut CursorOptions, With<bevy::window::PrimaryWindow>>) {
    // Only when held: setting it again asks winit, which can't on Android and logs that.
    if let Ok(mut c) = cursor.single_mut()
        && (c.grab_mode != CursorGrabMode::None || !c.visible)
    {
        c.grab_mode = CursorGrabMode::None;
        c.visible = true;
    }
}

#[cfg(test)]
mod grab_tests {
    use super::*;
    use crate::hotas::{InputConfig, VrGrab, VrInput};

    /// One frame: the left hand's grip and buttons as given, then what holds it.
    fn frame(
        hands: &mut Hands,
        config: &InputConfig,
        squeeze: f32,
        buttons: u8,
        holds: bool,
    ) -> bool {
        let h = &mut hands.hands[0];
        h.prev_squeeze = h.squeeze;
        h.prev_buttons = h.buttons;
        h.squeeze = squeeze;
        h.buttons = buttons;
        update_grabs(hands, config);
        let grab = hands.hands[0].grab;
        hands.hands[0].holding = grab && holds;
        grab
    }

    #[test]
    fn grip_holds_with_hysteresis() {
        let (mut hands, config) = (Hands::default(), InputConfig::default());
        assert!(!frame(&mut hands, &config, 0.5, 0, false));
        assert!(frame(&mut hands, &config, 0.7, 0, false));
        assert!(frame(&mut hands, &config, 0.5, 0, false));
        assert!(!frame(&mut hands, &config, 0.3, 0, false));
    }

    #[test]
    fn toggled_button_takes_and_lets_go() {
        let mut config = InputConfig::default();
        config.vr_grab[0] = VrGrab { input: VrInput::Primary, toggle: true };
        let mut hands = Hands::default();
        // The grip does nothing now; a press of X takes the lever and it stays held.
        assert!(!frame(&mut hands, &config, 1.0, 0, true));
        assert!(frame(&mut hands, &config, 0.0, BUTTON_PRIMARY, true));
        assert!(frame(&mut hands, &config, 0.0, 0, true));
        assert!(frame(&mut hands, &config, 0.0, 0, true));
        // The next press lets go.
        assert!(!frame(&mut hands, &config, 0.0, BUTTON_PRIMARY, true));
        assert!(!frame(&mut hands, &config, 0.0, 0, true));
        // A press that takes nothing does not stay on.
        assert!(frame(&mut hands, &config, 0.0, BUTTON_PRIMARY, false));
        assert!(!frame(&mut hands, &config, 0.0, BUTTON_PRIMARY, false));
        assert!(!frame(&mut hands, &config, 0.0, 0, false));
    }

    #[test]
    fn held_button_grabs_while_held() {
        let mut config = InputConfig::default();
        config.vr_grab[0] = VrGrab { input: VrInput::ThumbClick, toggle: false };
        let mut hands = Hands::default();
        assert!(frame(&mut hands, &config, 0.0, BUTTON_THUMB, false));
        assert!(frame(&mut hands, &config, 0.0, BUTTON_THUMB, true));
        assert!(!frame(&mut hands, &config, 0.0, 0, true));
    }
}

#[cfg(test)]
mod park_tests {
    use super::*;

    /// One frame of the left hand lying still (or squeezed / pulled), the HOTAS moved `flown`
    /// times in all, 0.5 s later.
    fn frame(hands: &mut Hands, flown: u32, squeeze: f32, trigger: f32, at: Vec3) -> bool {
        let h = &mut hands.hands[0];
        h.prev_squeeze = h.squeeze;
        h.prev_trigger = h.trigger;
        h.prev_buttons = h.buttons;
        h.squeeze = squeeze;
        h.trigger = trigger;
        h.active = true;
        h.tracked = Some(Transform::from_translation(at));
        park_idle_hands(hands, flown, 0.5, true);
        hands.hands[0].parked
    }

    #[test]
    fn idle_hand_parks_when_flying_and_grip_wakes_it() {
        let mut hands = Hands::default();
        // Flying at once: the hand was just in use (first seen).
        assert!(!frame(&mut hands, 1, 0.0, 0.0, Vec3::ZERO));
        for _ in 0..4 {
            assert!(!frame(&mut hands, 1, 0.0, 0.0, Vec3::ZERO), "no HOTAS move");
        }
        assert!(frame(&mut hands, 2, 0.0, 0.0, Vec3::ZERO), "still for 2 s, stick moved");
        assert!(!hands.hands[0].active);
        // Moving the parked controller does not wake it; its grip does, without acting.
        assert!(frame(&mut hands, 3, 0.0, 0.0, Vec3::X));
        assert!(!frame(&mut hands, 3, 0.8, 0.0, Vec3::X));
        assert!(hands.hands[0].active);
        assert!(!hands.hands[0].grip_button().1, "the waking press is consumed");
    }

    #[test]
    fn hand_in_use_stays() {
        let mut hands = Hands::default();
        for i in 0..10 {
            // Held: it drifts a few centimetres.
            let at = Vec3::new(0.03 * (i % 2) as f32, 0.0, 0.0);
            assert!(!frame(&mut hands, i, 0.0, 0.0, at));
        }
        // Lying still but the trigger held.
        for i in 10..20 {
            assert!(!frame(&mut hands, i, 0.0, 0.5, Vec3::ZERO));
        }
    }

    #[test]
    fn trigger_wakes_and_menus_unpark() {
        let mut hands = Hands::default();
        for i in 0..6 {
            frame(&mut hands, i, 0.0, 0.0, Vec3::ZERO);
        }
        assert!(hands.hands[0].parked);
        assert!(!frame(&mut hands, 6, 0.0, 0.9, Vec3::ZERO));
        assert!(!hands.hands[0].trigger_pulled());
        for i in 7..13 {
            frame(&mut hands, i, 0.0, 0.0, Vec3::ZERO);
        }
        assert!(hands.hands[0].parked);
        park_idle_hands(&mut hands, 13, 0.5, false);
        assert!(!hands.hands[0].parked, "out of the cockpit the pointers come back");
    }
}

#[cfg(test)]
mod lean_tests {
    use super::*;

    /// Centred the default field of view; leaned fully in the narrowest, fully back the widest,
    /// and no further; half way between in the tangent.
    #[test]
    fn leaning_zooms_between_the_limits() {
        let s = Settings::from_args();
        let deg = |z: f32| lean_fov(&s, z).to_degrees();
        let (centre, min, max) = crate::settings::TRACKING_FOV;
        assert!((deg(0.0) - centre).abs() < 0.01);
        assert!((deg(-LEAN_FULL) - min).abs() < 0.01);
        assert!((deg(-2.0 * LEAN_FULL) - min).abs() < 0.01);
        assert!((deg(LEAN_FULL) - max).abs() < 0.01);
        assert!(deg(-LEAN_FULL / 2.0) < centre && deg(-LEAN_FULL / 2.0) > min);
    }
}
