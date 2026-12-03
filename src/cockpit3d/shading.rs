//! Cockpit materials: `StandardMaterial` with our fragment shader (assets/shaders/cockpit.wgsl)
//! in three variants: unlit materials (the panel picture, screens and labels without the
//! lighting options) without the PBR lighting, lit ones without local lights with only the sun,
//! the moon (shadowed with the shadows option) and the ambient light, and Bevy's full lighting
//! with local lights (point lights, shadows). Bevy's own shader compiles every lighting path in (`unlit` is only a flag): on the
//! Steam Frame's GPU it is about 2700 instructions and needs so many registers that half as many
//! fragments run at once.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::effects::ViewPart;

const SHADER: &str = "shaders/cockpit.wgsl";

pub type CockpitMaterial = ExtendedMaterial<StandardMaterial, CockpitShading>;

/// A cockpit material (the shader variant follows `base.unlit` and the lighting options, see
/// `super::sync_materials`).
pub fn cockpit_material(base: StandardMaterial) -> CockpitMaterial {
    let unlit = base.unlit;
    ExtendedMaterial { base, extension: CockpitShading { unlit, ..default() } }
}

/// A cockpit material of this part of the view: the pixelize look can leave it sharp.
pub fn cockpit_part(base: StandardMaterial, part: ViewPart) -> CockpitMaterial {
    in_part(cockpit_material(base), part)
}

/// The material as a part of the view.
pub fn in_part(mut m: CockpitMaterial, part: ViewPart) -> CockpitMaterial {
    m.extension.part = Some(part);
    m
}

/// A cockpit material the night never darkens (a picture or an overlay, not a surface).
pub fn cockpit_material_bright(base: StandardMaterial) -> CockpitMaterial {
    let mut m = cockpit_material(base);
    m.extension.bright = true;
    m
}

/// Picks the shader variant.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
#[bind_group_data(CockpitShadingKey)]
pub struct CockpitShading {
    /// `base.unlit`: no PBR lighting compiled in.
    pub unlit: bool,
    /// Local lights are on: Bevy's full lighting (point lights, shadows); otherwise only the
    /// sun, the moon and the ambient light.
    pub full: bool,
    /// Shadows are on (without local lights: the directional lights' shadow maps only).
    pub shadows: bool,
    /// The glass over a screen or the instruments catches the sun and the sky (`glow.y`'s
    /// kind; needs the shadows, `Effects::screen_glare` / `Effects::dial_glass`).
    pub glass: bool,
    /// VR: the modern shaders' shadow is one sample with the hardware's 2x2 comparison filter,
    /// as the world's (palette.wgsl `sun_shadow`), not Bevy's filtered and blended lookup, which
    /// costs the Steam Frame too much over the cockpit's share of the view.
    pub one_sample: bool,
    /// x: darkness of a night without moonlight 0..1 (`crate::sky::Sky::dark`): everything
    /// but the emissive parts and the cockpit lamps' light goes dark; y: night vision goggles,
    /// z: daylight 0..1 (their gain), w: classic shaders (hard edged shadows).
    #[uniform(100)]
    pub night: Vec4,
    /// Night lighting (`Effects::cockpit_night`): the flood light's colour (rgb, linear, added
    /// to what the surface reflects) and the master caution (w = 1: its amber pulse; the shader
    /// times it).
    #[uniform(101)]
    pub flood: Vec4,
    /// Retro output: VGA colours (x), scanlines (y) (`crate::palette::retro`).
    #[uniform(102)]
    pub retro: Vec4,
    /// Never darkened.
    pub bright: bool,
    /// Shown in grey (the F-14 LANTIRN's black and white picture).
    pub mono: bool,
    /// The part of the view it belongs to (None: left as it is, e.g. the flash and the VR hands).
    pub part: Option<ViewPart>,
    /// Pixelize: x = 1 where the pass leaves this material's part sharp. Such a surface draws
    /// an alpha of 0, which the pass reads as "keep this pixel" (pixelize.wgsl). y = 1: `mono`,
    /// 2: `mono` inverted (black hot).
    #[uniform(103)]
    pub sharp: Vec4,
    /// A self-lit screen: dimmed as the daylight goes (`super::screen_gain`).
    pub screen: Option<ScreenKind>,
    /// The instrument atlas: its emissive texture is the glow twin, the lamps as bright as
    /// they glow (dimmed at night), shown over the base colour where it glows when unlit.
    pub glow_twin: bool,
    /// An instrument's cover glass (`instruments`): catches the sun and the sky
    /// (`Effects::dial_glass`).
    pub cover_glass: bool,
    /// x: the self-lit screen's brightness (`screen`; 0 is read as 1), y: its glass
    /// (`GlassKind`, 0: none), z: `glow_twin`, w spare.
    #[uniform(104)]
    pub glow: Vec4,
    /// The ambient light from the sky above and the ground below (`Effects::cockpit_sky`), as
    /// factors of Bevy's ambient light: sky (rgb, w = 1: on) and ground (rgb)
    /// (`crate::lighting::LightingState::cockpit_sky`).
    #[uniform(105)]
    pub sky: Vec4,
    #[uniform(106)]
    pub ground: Vec4,
}

/// What kind of self-lit screen a material is: how far it dims at night.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    /// A flat panel display (an MFD, the DED): dimmed well down at night.
    Lcd,
    /// A cathode ray tube (the A-6's, the F-14's and the F-4's scopes, the RWR): its phosphor
    /// glow kept a little brighter.
    Tube,
    /// Lamps (the approach indexer, the annunciators): their DIM setting at night.
    Lamp,
}

/// The glass over a self-lit face (`CockpitShading::glow`'s y): how much of the light falling
/// on it it scatters back over the picture (a screen's contrast washed out by the sun).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassKind {
    Lcd = 1,
    Tube = 2,
    /// An instrument's cover glass (the dials' paint is lit by itself).
    Dial = 3,
}

/// A self-lit screen's material.
pub fn as_screen(mut m: CockpitMaterial, kind: Option<ScreenKind>) -> CockpitMaterial {
    m.extension.screen = kind;
    m
}

#[repr(C)]
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct CockpitShadingKey {
    unlit: bool,
    full: bool,
    shadows: bool,
    one_sample: bool,
    glass: bool,
}

impl From<&CockpitShading> for CockpitShadingKey {
    fn from(s: &CockpitShading) -> Self {
        Self {
            unlit: s.unlit,
            full: s.full,
            shadows: s.shadows,
            one_sample: s.one_sample,
            glass: s.glass,
        }
    }
}

impl MaterialExtension for CockpitShading {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            let k = key.bind_group_data;
            // The glass samples the sun's shadow map in every variant.
            if k.glass {
                fragment.shader_defs.push("COCKPIT_GLASS".into());
                if k.unlit || k.full {
                    fragment.shader_defs.push("COCKPIT_SHADOWS".into());
                    if k.one_sample {
                        fragment.shader_defs.push("COCKPIT_ONE_SAMPLE".into());
                    }
                }
            }
            if k.unlit {
                fragment.shader_defs.push("COCKPIT_UNLIT".into());
            } else if k.full {
                fragment.shader_defs.push("COCKPIT_FULL".into());
            } else {
                fragment.shader_defs.push("COCKPIT_SIMPLE_LIT".into());
                if k.shadows {
                    fragment.shader_defs.push("COCKPIT_SHADOWS".into());
                    if k.one_sample {
                        fragment.shader_defs.push("COCKPIT_ONE_SAMPLE".into());
                    }
                }
            }
        }
        Ok(())
    }
}
