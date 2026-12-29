//! The HUD combiner glass material (shader: assets/shaders/hud_glass.wgsl): shows the HUD
//! canvas collimated to infinity through the glass, like a real HUD.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPipeline, MaterialPipelineKey,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

const SHADER: &str = "shaders/hud_glass.wgsl";

/// The HUD glass's transparent sort bias (view depth units, larger draws later).
const GLASS_BIAS: f32 = 1.0e5;

/// What the passes over the finished picture leave alone where the HUD draws. The glass then takes
/// the picture's alpha away there (the alpha 0 of what they keep as it is, pixelize.wgsl, vga.wgsl)
/// instead of adding to it.
#[derive(Debug, Clone, Copy, Default, Hash, PartialEq, Eq)]
pub enum Mark {
    /// Nothing: there is no such pass, or it takes the HUD as the rest.
    #[default]
    None,
    /// All of it: Pixelize leaves it sharp (`Effects::sharp_hud`), the VGA colours leave it its
    /// own.
    Kept,
    /// Its colours: the VGA colours always leave the HUD its own (it would not be readable), but
    /// Pixelize, after them, takes it as the rest.
    Colours,
}

impl Mark {
    pub fn of(settings: &crate::settings::Settings) -> Self {
        use crate::palette::{pixel_sharp, pixelized};
        let vga = settings.effects.vga;
        if pixel_sharp(settings, crate::effects::ViewPart::Hud) || vga && !pixelized(settings) {
            Mark::Kept
        } else if vga {
            Mark::Colours
        } else {
            Mark::None
        }
    }
}

/// The parts of the glass's pipeline: a blend state, a depth state.
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct HudGlassKey {
    mark: Mark,
    ink_depth: bool,
}

impl From<&HudGlassMaterial> for HudGlassKey {
    fn from(m: &HudGlassMaterial) -> Self {
        Self { mark: m.mark, ink_depth: m.ink_depth }
    }
}

impl From<&HmdMaterial> for HudGlassKey {
    fn from(m: &HmdMaterial) -> Self {
        Self { mark: m.mark, ink_depth: m.ink_depth }
    }
}

impl From<&LeaveSharp> for HudGlassKey {
    fn from(m: &LeaveSharp) -> Self {
        Self { mark: m.mark, ink_depth: m.ink_depth }
    }
}

/// A `StandardMaterial` of something shown with the HUD (the notices panel next to it): left as it
/// is by the passes over the view like the glass, with the HUD's switch.
pub type OverlayMaterial = ExtendedMaterial<StandardMaterial, LeaveSharp>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
#[bind_group_data(HudGlassKey)]
pub struct LeaveSharp {
    /// What the passes over the picture leave alone of it.
    pub mark: Mark,
    /// As `HudGlassMaterial::ink_depth` (the panel's whole surface: it has a background).
    pub ink_depth: bool,
}

impl MaterialExtension for LeaveSharp {
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        leave_alone(descriptor, key.bind_group_data);
        Ok(())
    }
}

/// The glass's blend state, with the alpha channel drawn as its `Mark` says, and its symbology's
/// depth written while the water mirrors the picture (`ink_depth`).
fn leave_alone(descriptor: &mut RenderPipelineDescriptor, key: HudGlassKey) {
    if key.ink_depth
        && let Some(depth) = descriptor.depth_stencil.as_mut()
    {
        depth.depth_write_enabled = Some(true);
    }
    if key.mark == Mark::None {
        return;
    }
    if let Some(fragment) = descriptor.fragment.as_mut() {
        if key.mark == Mark::Colours {
            fragment.shader_defs.push("MARK_COLOURS".into());
        }
        for blend in fragment.targets.iter_mut().flatten().filter_map(|t| t.blend.as_mut()) {
            blend.alpha = BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            };
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(HudGlassKey)]
pub struct HudGlassMaterial {
    /// Glass tint where the HUD is blank (linear rgb, alpha).
    #[uniform(0)]
    pub tint: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
    /// Canvas pixel of the boresight (xy) and canvas pixels per unit of the tangent plane
    /// (zw, horizontal and vertical).
    #[uniform(3)]
    pub proj: Vec4,
    /// x: 1 = modern HUD (every set texel drawn in the HUD colour), y: brightness, z: the
    /// colour (`HudColour`), w: 1 = `video` shows under the blank texels.
    #[uniform(4)]
    pub style: Vec4,
    /// A picture under the canvas (the Rafale's pod picture on its head-level display) and its
    /// projection (as `proj`, in its pixels).
    #[texture(5)]
    #[sampler(6)]
    pub video: Option<Handle<Image>>,
    #[uniform(7)]
    pub video_proj: Vec4,
    /// What the passes over the picture leave alone of it.
    pub mark: Mark,
    /// The symbology writes its depth (the blank glass discards: its tint is clear), so the
    /// water's screen space reflections (water_ssr.rs) see something near the eye there, not
    /// the sky behind, and leave it out of the water.
    pub ink_depth: bool,
}

/// The modern HUD's and the helmet display's symbology colour (the shaders' `HUD_COLOURS`;
/// the classic HUD keeps its palette).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum HudColour {
    #[default]
    Green,
    Amber,
    Cyan,
    White,
    Red,
    Purple,
}

impl HudColour {
    pub fn next(self) -> Self {
        match self {
            HudColour::Green => HudColour::Amber,
            HudColour::Amber => HudColour::Cyan,
            HudColour::Cyan => HudColour::White,
            HudColour::White => HudColour::Red,
            HudColour::Red => HudColour::Purple,
            HudColour::Purple => HudColour::Green,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            HudColour::Green => "GREEN",
            HudColour::Amber => "AMBER",
            HudColour::Cyan => "CYAN",
            HudColour::White => "WHITE",
            HudColour::Red => "RED",
            HudColour::Purple => "PURPLE",
        }
    }
}

/// Steps the HUD colour (remembered between runs when the game started into the menu).
pub(super) fn switch_colour(
    mut actions: MessageReader<crate::input::ActionEvent>,
    mut settings: ResMut<crate::settings::Settings>,
    mut msg: ResMut<crate::hud::HudMessages>,
) {
    let mut changed = false;
    for crate::input::ActionEvent(a) in actions.read() {
        if *a == crate::input::Action::HudColour {
            settings.hud_colour = settings.hud_colour.next();
            msg.show(format!("HUD {}", settings.hud_colour.name()));
            changed = true;
        }
    }
    if changed && settings.initial_state == crate::settings::AppState::Menu {
        crate::prefs::Prefs::save_options(&settings);
    }
}

/// Has the HUD glasses' and the helmet displays' symbology and the notices write their depth
/// while the water mirrors the picture (`ink_depth`; in the menu's scenes too).
pub(crate) fn ink_depth(
    settings: Res<crate::settings::Settings>,
    mut huds: ResMut<Assets<HudGlassMaterial>>,
    mut hmds: ResMut<Assets<HmdMaterial>>,
    mut overlays: ResMut<Assets<OverlayMaterial>>,
) {
    let on = crate::water_ssr::active(&settings);
    let stale: Vec<_> =
        overlays.iter().filter(|(_, m)| m.extension.ink_depth != on).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = overlays.get_mut(id) {
            m.extension.ink_depth = on;
        }
    }
    let stale: Vec<_> = huds.iter().filter(|(_, m)| m.ink_depth != on).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = huds.get_mut(id) {
            m.ink_depth = on;
        }
    }
    let stale: Vec<_> = hmds.iter().filter(|(_, m)| m.ink_depth != on).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = hmds.get_mut(id) {
            m.ink_depth = on;
        }
    }
}

/// Tells the HUD glasses, the helmet displays and the notices what the passes over the picture
/// leave alone of them (in the menu's scenes too).
pub(super) fn mark(
    settings: Res<crate::settings::Settings>,
    mut huds: ResMut<Assets<HudGlassMaterial>>,
    mut hmds: ResMut<Assets<HmdMaterial>>,
    mut overlays: ResMut<Assets<OverlayMaterial>>,
) {
    let mark = Mark::of(&settings);
    let stale: Vec<_> =
        overlays.iter().filter(|(_, m)| m.extension.mark != mark).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = overlays.get_mut(id) {
            m.extension.mark = mark;
        }
    }
    let stale: Vec<_> = huds.iter().filter(|(_, m)| m.mark != mark).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = huds.get_mut(id) {
            m.mark = mark;
        }
    }
    let stale: Vec<_> = hmds.iter().filter(|(_, m)| m.mark != mark).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = hmds.get_mut(id) {
            m.mark = mark;
        }
    }
}

/// Gives the HUD glass and the helmet display the chosen colour (`style.z`), new ones too.
pub(super) fn recolour(
    settings: Res<crate::settings::Settings>,
    mut huds: ResMut<Assets<HudGlassMaterial>>,
    mut hmds: ResMut<Assets<HmdMaterial>>,
) {
    let z = settings.hud_colour as u8 as f32;
    let stale: Vec<_> = huds.iter().filter(|(_, m)| m.style.z != z).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = huds.get_mut(id) {
            m.style.z = z;
        }
    }
    let stale: Vec<_> = hmds.iter().filter(|(_, m)| m.style.z != z).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = hmds.get_mut(id) {
            m.style.z = z;
        }
    }
}

impl HudGlassMaterial {
    /// Canvas size, projection and style of the classic or the modern HUD (`scale`: the modern
    /// HUD's canvas pixels per unit; the classic HUD is shrunk alike, `hud::classic_zoom`).
    pub fn layout(classic: bool, scale: f32) -> ((usize, usize), Vec4, Vec4) {
        use crate::hud::modern;
        if classic {
            let f = crate::cockpit::FOCAL * crate::hud::classic_zoom(scale);
            (
                (320, 200),
                Vec4::new(159.5, 52.0, f, f * crate::cockpit::VSCALE),
                Vec4::new(0.0, 1.0, 0.0, 0.0),
            )
        } else {
            (
                (modern::WIDTH, modern::HEIGHT),
                Vec4::new(modern::CX, modern::CY, scale, scale),
                Vec4::new(1.0, 1.0, 0.0, 0.0),
            )
        }
    }
}

impl Material for HudGlassMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Sorted after every blended thing of the world: the billboard clouds' batch sits at the
    /// eye and drew over the glass (which writes no depth). Below the helmet display and the
    /// night vision tube (`goggles.rs`, 1e6).
    fn depth_bias(&self) -> f32 {
        GLASS_BIAS
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout =
            layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        descriptor.primitive.cull_mode = None;
        leave_alone(descriptor, key.bind_group_data);
        Ok(())
    }
}

/// The helmet-mounted display's visor (`hmd.rs`): the HUD glass's collimated canvas on a quad
/// carried by the head, drawn over everything (no depth test: the cockpit never hides it).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(HudGlassKey)]
pub struct HmdMaterial {
    #[uniform(0)]
    pub tint: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
    #[uniform(3)]
    pub proj: Vec4,
    #[uniform(4)]
    pub style: Vec4,
    /// The glass's picture under the canvas: never shown on the visor (`style.w` 0), bound
    /// because the shared shader declares it.
    #[texture(5)]
    #[sampler(6)]
    pub video: Option<Handle<Image>>,
    #[uniform(7)]
    pub video_proj: Vec4,
    /// What the passes over the picture leave alone of it.
    pub mark: Mark,
    /// The symbology writes its depth (the blank glass discards: its tint is clear), so the
    /// water's screen space reflections (water_ssr.rs) see something near the eye there, not
    /// the sky behind, and leave it out of the water.
    pub ink_depth: bool,
}

impl Material for HmdMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Over the HUD glass, under the night vision tube (`goggles.rs`, 1e6).
    fn depth_bias(&self) -> f32 {
        2.0 * GLASS_BIAS
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout =
            layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        descriptor.primitive.cull_mode = None;
        leave_alone(descriptor, key.bind_group_data);
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always);
            depth.depth_write_enabled = Some(key.bind_group_data.ink_depth);
        }
        Ok(())
    }
}
