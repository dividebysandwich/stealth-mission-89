//! What the passes over the eyes' finished images share (goggles.rs, vga.rs): such a pass copies
//! the part it changes out of the headset's image (it can't read the image it draws into) and
//! draws it back, both eyes at once.

use super::render::MultiviewFn;
use glow::HasContext;
use std::collections::HashMap;

/// GL_SRGB8_ALPHA8, GL_RGBA8.
const SRGB8_ALPHA8: u32 = 0x8C43;
const RGBA8: u32 = 0x8058;

/// A pass's copy of the eyes' images, and these as its targets.
#[derive(Default)]
pub struct EyesImages {
    /// The copy (both eyes' layers), its size and format.
    copy: Option<(glow::Texture, (i32, i32), u32)>,
    /// The eyes' images as targets without multisampling, by texture.
    targets: HashMap<u32, glow::Framebuffer>,
}

impl EyesImages {
    /// The box (x, y, width, height in pixels from the lower left) of the eyes' image `texture`
    /// (both layers; sRGB with `srgb`), copied.
    pub fn copy(
        &mut self,
        gl: &glow::Context,
        texture: glow::Texture,
        [x, y, w, h]: [i32; 4],
        srgb: bool,
    ) -> Result<glow::Texture, String> {
        let copy = self.copy_texture(gl, (w, h), if srgb { SRGB8_ALPHA8 } else { RGBA8 })?;
        let array = glow::TEXTURE_2D_ARRAY;
        // SAFETY: the context is current; the box is in the image, the copy as big as it.
        unsafe {
            gl.copy_image_sub_data(texture, array, 0, x, y, 0, copy, array, 0, 0, 0, 0, w, h, 2);
        }
        Ok(copy)
    }

    /// The copy's texture, `size` big, in `format` (the eyes' images').
    fn copy_texture(
        &mut self,
        gl: &glow::Context,
        size: (i32, i32),
        format: u32,
    ) -> Result<glow::Texture, String> {
        if let Some((t, s, f)) = self.copy
            && s == size
            && f == format
        {
            return Ok(t);
        }
        // SAFETY: the context is current; the textures are this pass's.
        unsafe {
            if let Some((t, _, _)) = self.copy.take() {
                gl.delete_texture(t);
            }
            let t = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
            gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, 1, format, size.0, size.1, 2);
            for (p, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
                (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, p, v as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
            self.copy = Some((t, size, format));
            Ok(t)
        }
    }

    /// The eyes' image `texture` as a target without multisampling.
    pub fn target(
        &mut self,
        gl: &glow::Context,
        multiview: MultiviewFn,
        texture: glow::Texture,
    ) -> Result<glow::Framebuffer, String> {
        let key = texture.0.get();
        if let Some(&f) = self.targets.get(&key) {
            return Ok(f);
        }
        // SAFETY: the context is current; the image has two layers.
        unsafe {
            let f = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
            multiview(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, key, 0, 0, 2);
            let complete =
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if !complete {
                gl.delete_framebuffer(f);
                return Err("OpenGL can't draw back into the headset's images".into());
            }
            self.targets.insert(key, f);
            Ok(f)
        }
    }
}
