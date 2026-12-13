//! Cockpits and consoles for the menu's scenes (`menu_scene`): the model spawned under any
//! root (not the player's aircraft), its screens found so the scene can draw them with its own
//! made-up pictures (the flight's display systems don't run in the menu).

use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::displays::{self, CanvasRole, TrackCamScreen};
use super::hud_glass::HudGlassMaterial;
use super::{CockpitMaterial, CockpitMaterials, layout, model};
use crate::aircraft::AircraftKind;
use crate::canvas::CanvasTexture;
use crate::mfd::MfdSide;
use crate::settings::Settings;

/// A screen of a scene's cockpit or console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Left,
    Right,
    /// The F-117A's and the Tornado's third MFD, the F-22A's fourth.
    Third,
    Fourth,
    /// The other displays named after MFDs: the left and right ones of the F-22A, the C-5, the
    /// C-130, the CH-47, the RAH-66 and the Rafale, the Rafale's auxiliary one.
    Lmpd,
    Rmpd,
    Aux,
    Hud,
    /// The instruments drawn on screens: the attitude display, the approach indexer, the RWR
    /// scope, the terrain following radar's, the data entry display.
    Adi,
    Approach,
    Rwr,
    Tfr,
    Ded,
    /// The F-14 pilot's vertical and horizontal displays, the F-35C's panoramic display.
    F14Vdi,
    F14Hsd,
    Pcd,
    /// The A-6's: the pilot's vertical and horizontal displays, the bombardier/navigator's
    /// radar indicator and sensor scope.
    Vdi,
    Phd,
    Dvri,
    Sensor,
    /// The F-14 radar intercept officer's detail data, tactical information and ECM displays.
    Ddd,
    Tid,
    Ecmd,
    Console(displays::ConsoleScreen),
}

impl Screen {
    fn role(self) -> CanvasRole {
        match self {
            Screen::Left => CanvasRole::Left,
            Screen::Right => CanvasRole::Right,
            Screen::Third => CanvasRole::Third,
            Screen::Fourth => CanvasRole::Fourth,
            Screen::Lmpd => CanvasRole::Lmpd,
            Screen::Rmpd => CanvasRole::Rmpd,
            Screen::Aux => CanvasRole::Aux,
            Screen::Hud => CanvasRole::Hud,
            Screen::Adi => CanvasRole::Adi,
            Screen::Approach => CanvasRole::Approach,
            Screen::Rwr => CanvasRole::Rwr,
            Screen::Tfr => CanvasRole::Tfr,
            Screen::Ded => CanvasRole::Ded,
            Screen::F14Vdi => CanvasRole::F14Vdi,
            Screen::F14Hsd => CanvasRole::F14Hsd,
            Screen::Pcd => CanvasRole::Pcd,
            Screen::Vdi => CanvasRole::Vdi,
            Screen::Phd => CanvasRole::Phd,
            Screen::Dvri => CanvasRole::Dvri,
            Screen::Sensor => CanvasRole::Sensor,
            Screen::Ddd => CanvasRole::Ddd,
            Screen::Tid => CanvasRole::Tid,
            Screen::Ecmd => CanvasRole::Ecmd,
            Screen::Console(s) => CanvasRole::Console(s),
        }
    }
}

/// Which model: an aircraft's front cockpit, its other crew member's (the back seat, the
/// A-6's right one), or a console (`CONSOLE_MODEL`, `DRONE_CONSOLE_MODEL`, the MH-60R's cabin
/// console).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Cockpit(AircraftKind),
    Crew(AircraftKind),
    Console(&'static str),
}

/// What spawning a scene's cockpit takes.
#[derive(SystemParam)]
pub struct SceneCockpits<'w> {
    settings: Res<'w, Settings>,
    mats: Res<'w, CockpitMaterials>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<CockpitMaterial>>,
    hud_materials: ResMut<'w, Assets<HudGlassMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    fonts: Res<'w, crate::font::Fonts>,
    models: Res<'w, model::CockpitModels>,
    server: Res<'w, AssetServer>,
    assets: model::ModelAssets<'w>,
}

impl SceneCockpits<'_> {
    /// The eye point of a seat (the aircraft's frame, m), the cockpit's root sits there.
    pub fn eye(&self, seat: Seat) -> Vec3 {
        match seat {
            Seat::Cockpit(kind) | Seat::Crew(kind) => {
                let s = Settings {
                    aircraft: kind,
                    gunner_cockpit: matches!(seat, Seat::Crew(_)),
                    asw_console: false,
                    vr: false,
                    ..self.settings.clone()
                };
                s.cockpit_origin()
            }
            Seat::Console(_) => Vec3::ZERO,
        }
    }

    /// The model is loaded, and the analog instruments' library.
    pub fn ready(&self, seat: Seat) -> bool {
        let (_, stem, _) = self.choice(seat);
        let loaded = |f: &Handle<Gltf>| self.server.is_loaded_with_dependencies(f);
        self.models.0.get(stem).is_some_and(loaded)
            && self.models.0.get(super::instruments::LIBRARY).is_none_or(loaded)
    }

    fn choice(&self, seat: Seat) -> (layout::PanelStyle, &'static str, f32) {
        match seat {
            Seat::Cockpit(kind) | Seat::Crew(kind) => {
                let gunner_cockpit = matches!(seat, Seat::Crew(_));
                let s = Settings { aircraft: kind, gunner_cockpit, ..self.settings.clone() };
                let (style, stem) = s.cockpit();
                (style, stem, kind.spec().cockpit_model_scale())
            }
            Seat::Console(stem) => (layout::PanelStyle::Modern, stem, super::CONSOLE_MODEL_SCALE),
        }
    }

    /// Spawns the seat's model under `parent` at the eye point (`eye`); with `pod` its screens'
    /// camera pictures show that image. The cockpit's root, or None if the model isn't loaded.
    pub fn spawn(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        seat: Seat,
        pod: Option<Handle<Image>>,
    ) -> Option<Entity> {
        self.spawn_on_layer(commands, parent, seat, pod, super::eye_only())
    }

    pub fn spawn_on_layer(
        &mut self,
        commands: &mut Commands,
        parent: Entity,
        seat: Seat,
        pod: Option<Handle<Image>>,
        layers: RenderLayers,
    ) -> Option<Entity> {
        if !self.ready(seat) {
            return None;
        }
        let (style, stem, scale) = self.choice(seat);
        let file = self.models.0.get(stem)?.clone();
        let eye = self.eye(seat);
        let layout = layout::PanelLayout::for_style(style);
        let root = commands
            .spawn((
                Transform::from_translation(eye).with_scale(Vec3::splat(1.0 / scale)),
                Visibility::default(),
                Propagate(layers),
            ))
            .id();
        commands.entity(parent).add_child(root);
        let panel = displays::panel_materials(
            commands,
            root,
            &layout,
            &mut self.materials,
            &mut self.images,
        );
        let tc = pod.map(crate::trackcam::TrackCamImage);
        let mut spawner = model::Spawner::new(
            &self.mats,
            &panel,
            &layout,
            &self.fonts,
            tc.as_ref(),
            false,
            false,
            self.settings.hires_displays(),
            self.settings.hud_scale(),
            &mut self.meshes,
            &mut self.materials,
            &mut self.hud_materials,
            &mut self.images,
        );
        spawner.tc_wide = tc.clone();
        spawner.occlusion = self.settings.effects.cockpit_occlusion;
        spawner.library = self.models.0.get(super::instruments::LIBRARY).cloned();
        // In the browser it would hold the page for most of a second at the scene's cut (one
        // thread): it comes over the scene's first frames (`SM89_DEFER_OCCLUSION` elsewhere).
        spawner.defer_occlusion =
            cfg!(target_arch = "wasm32") || std::env::var_os("SM89_DEFER_OCCLUSION").is_some();
        spawner.spawn(commands, &self.assets, &file, root);
        Some(root)
    }
}

/// The scene cockpits' screens: their canvases to draw, where they are, and the camera
/// pictures behind them.
#[derive(SystemParam)]
pub struct SceneScreens<'w, 's> {
    roles: Query<
        'w,
        's,
        (Entity, &'static CanvasRole, &'static GlobalTransform, Option<&'static RenderLayers>),
    >,
    canvases: Query<'w, 's, &'static mut CanvasTexture>,
    pictures: Query<'w, 's, (&'static TrackCamScreen, &'static mut Visibility)>,
    /// The REFERENCE window's preview cockpit's screens (`of_preview`), not the scene's.
    preview: Local<'s, bool>,
}

impl SceneScreens<'_, '_> {
    /// From now on this system's screens are the REFERENCE window's preview cockpit's (on the
    /// preview's layer), not the scene's.
    pub fn of_preview(&mut self) {
        *self.preview = true;
    }

    /// A screen's entity and where it is (its mesh's middle).
    pub fn find(&self, s: Screen) -> Option<(Entity, &GlobalTransform)> {
        let role = s.role();
        let preview = RenderLayers::layer(crate::camera::PREVIEW_LAYER);
        let wanted = *self.preview;
        self.roles
            .iter()
            .find(|(_, r, _, layers)| {
                **r == role && layers.is_some_and(|l| l.intersects(&preview)) == wanted
            })
            .map(|(e, _, g, _)| (e, g))
    }

    /// A screen's canvas, to draw.
    pub fn canvas(&mut self, s: Screen) -> Option<Mut<'_, CanvasTexture>> {
        let (e, _) = self.find(s)?;
        self.canvases.get_mut(e).ok()
    }

    /// Another canvas of the scene's (a visor's), to draw.
    pub fn canvas_of(&mut self, e: Entity) -> Option<Mut<'_, CanvasTexture>> {
        self.canvases.get_mut(e).ok()
    }

    /// Shows every camera picture (a console's).
    pub fn all_pictures(&mut self) {
        for (_, mut v) in &mut self.pictures {
            v.set_if_neq(Visibility::Inherited);
        }
    }

    /// Shows or hides the camera picture behind an MFD.
    pub fn picture(&mut self, side: MfdSide, shown: bool) {
        for (screen, mut v) in &mut self.pictures {
            if screen.0 == side {
                v.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
    }
}
