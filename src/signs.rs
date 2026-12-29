//! The signs over the units in sight and the other pilots' aircraft (unit_icons.rs,
//! player_labels.rs): small pictures of text and icons facing the eye. They stand in the 3D view,
//! hidden by what is in front of them, but are there to be read like the interface, so Pixelize
//! (pixelize.rs) leaves them as they are, whatever parts of the view it is set to exclude: its
//! blocks are as big as their letters' strokes. The VGA colours (vga.rs) leave them theirs.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::settings::Settings;

pub type SignMaterial = ExtendedMaterial<StandardMaterial, Sign>;

pub struct SignsPlugin;

impl Plugin for SignsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<SignMaterial>::default()).add_systems(PostUpdate, sync);
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, PartialEq)]
#[bind_group_data(SignKey)]
pub struct Sign {
    /// The passes over the finished picture leave it as it is: it draws the alpha 0 they know
    /// such pixels by (pixelize.wgsl, vga.wgsl `SIGN`).
    kept: bool,
    /// It writes its depth: over the sea its alpha would be taken for the water's
    /// (water_ssr.wgsl) but for its height.
    depth: bool,
}

/// The parts of a sign's pipeline: a blend state, a depth state.
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct SignKey {
    kept: bool,
    depth: bool,
}

impl From<&Sign> for SignKey {
    fn from(s: &Sign) -> Self {
        Self { kept: s.kept, depth: s.depth }
    }
}

impl Sign {
    fn new(settings: &Settings) -> Self {
        let kept = crate::palette::pixelized(settings) || settings.effects.vga;
        Self { kept, depth: kept && crate::water_ssr::active(settings) }
    }
}

impl MaterialExtension for Sign {
    fn fragment_shader() -> ShaderRef {
        "shaders/sign.wgsl".into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let SignKey { kept, depth } = key.bind_group_data;
        if depth && let Some(d) = descriptor.depth_stencil.as_mut() {
            d.depth_write_enabled = Some(true);
        }
        if kept && let Some(fragment) = descriptor.fragment.as_mut() {
            for blend in fragment.targets.iter_mut().flatten().filter_map(|t| t.blend.as_mut()) {
                blend.alpha = BlendComponent {
                    src_factor: BlendFactor::Zero,
                    dst_factor: BlendFactor::Zero,
                    operation: BlendOperation::Add,
                };
            }
        }
        Ok(())
    }
}

/// A sign showing `image`.
pub fn material(image: Handle<Image>, settings: &Settings) -> SignMaterial {
    SignMaterial {
        base: StandardMaterial {
            base_color_texture: Some(image),
            unlit: true,
            fog_enabled: false,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        },
        extension: Sign::new(settings),
    }
}

/// The signs up when the options change.
fn sync(settings: Res<Settings>, mut signs: ResMut<Assets<SignMaterial>>) {
    if !settings.is_changed() {
        return;
    }
    let want = Sign::new(&settings);
    let stale: Vec<_> =
        signs.iter().filter(|(_, m)| m.extension != want).map(|(id, _)| id).collect();
    for id in stale {
        if let Some(mut m) = signs.get_mut(id) {
            m.extension = want.clone();
        }
    }
}
