#![doc = include_str!("../docs/crate.md")]

pub mod blast;
pub mod layered;
pub mod library;
pub mod lod;
pub mod render;
pub mod volume;

use bevy::{prelude::*, render::render_resource::TextureUsages};

pub use blast::{BlastCamera, BlastLevel, Blasts, PackedBlasts};
pub use layered::{CloudDeck, ConvectiveCloud, LayeredClouds};
pub use lod::{CloudMode, CloudRenderSettings};
pub use render::{CloudCamera, CloudShading};
pub use volume::CloudVolume;

pub struct FastCloudsPlugin;

/// Gathers the volumes and [`CloudShading`] for drawing (`PostUpdate`, after transform
/// propagation).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CloudSystems;

/// The clouds' passes in the render world (the blasts are drawn after them).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CloudPass;

impl Plugin for FastCloudsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CloudRenderSettings>().add_systems(PostUpdate, enable_depth_sampling);
        render::build_render(app);
        blast::build(app);
    }
}

/// The march reads the scene's depth.
fn enable_depth_sampling(mut cameras: Query<&mut Camera3d, With<CloudCamera>>) {
    for mut camera in &mut cameras {
        let usages = TextureUsages::from(camera.depth_texture_usages);
        if !usages.contains(TextureUsages::TEXTURE_BINDING) {
            camera.depth_texture_usages =
                (usages | TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT).into();
        }
    }
}
