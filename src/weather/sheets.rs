//! The patterns of the sheet clouds (stratocumulus cells, stratus backs, altocumulus and
//! cirrocumulus grains, cirrus filaments...): `assets/sky/cloud_sheets.png`, made by
//! `tools/gen_cloud_sheets.py`, as an array texture of three layers with all its mip levels
//! (palette.wgsl `cloud_sheets`, which channel is which: the tool).

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

/// The texture's binding in the palette materials.
pub const CLOUD_SHEETS: Handle<Image> = uuid_handle!("c1a5b0f2-73de-4d0b-8f4e-52a96b3d7e41");

/// Width and height of a layer (texels), layers and mip levels.
pub const SIZE: u32 = 1024;
pub const LAYERS: u32 = 3;
pub const MIPS: u32 = SIZE.ilog2() + 1;
/// How far aslant the sheets are still sharp.
pub const ANISOTROPY: u16 = 8;

/// The texels (RGBA8): each layer's mip levels, the largest first, one layer after the other.
pub fn texels() -> Vec<u8> {
    let file = "sky/cloud_sheets.png";
    let bytes = crate::asset_path::read(file).unwrap_or_else(|e| panic!("{e:#}"));
    let picture = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .unwrap_or_else(|e| panic!("assets/{file}: {e}"))
        .into_rgba8();
    assert_eq!(picture.dimensions(), (SIZE, LAYERS * SIZE), "assets/{file}");
    with_mips(picture.as_raw())
}

/// Each layer (one over the other in `picture`) followed by its mip levels.
fn with_mips(picture: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(picture.len() * 4 / 3 + 64);
    for layer in picture.chunks_exact((SIZE * SIZE * 4) as usize) {
        let mut level = layer.to_vec();
        let mut size = SIZE as usize;
        out.extend_from_slice(&level);
        while size > 1 {
            let half = size / 2;
            level = (0..half * half * 4)
                .map(|i| {
                    let (x, y, c) = (i / 4 % half, i / 4 / half, i % 4);
                    let at = |dx, dy| level[((2 * y + dy) * size + 2 * x + dx) * 4 + c] as u32;
                    ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8
                })
                .collect();
            size = half;
            out.extend_from_slice(&level);
        }
    }
    out
}

pub fn add_sheets(mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_fill(
        Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: LAYERS },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(texels());
    image.texture_descriptor.mip_level_count = MIPS;
    image.texture_view_descriptor =
        Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: ANISOTROPY,
        ..default()
    });
    let _ = images.insert(CLOUD_SHEETS.id(), image);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_is_there_and_keeps_the_average() {
        let t = texels();
        let layer = t.len() / LAYERS as usize;
        assert_eq!(layer, (0..MIPS).map(|m| (SIZE >> m).pow(2) as usize * 4).sum::<usize>());
        for l in t.chunks_exact(layer) {
            let top = &l[..(SIZE * SIZE * 4) as usize];
            for c in 0..4 {
                let mean = top.iter().skip(c).step_by(4).map(|&v| v as f64).sum::<f64>()
                    / (SIZE * SIZE) as f64;
                assert!((mean - l[l.len() - 4 + c] as f64).abs() < 6.0, "channel {c}: {mean}");
            }
        }
    }
}
