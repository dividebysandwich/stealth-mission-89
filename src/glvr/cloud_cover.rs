//! What the cockpit hides of the clouds: about half the view, where marching them would be for
//! nothing (shader: assets/shaders/gl/cloud_cover.glsl). The cockpit's larger opaque parts are
//! drawn into a mask at the march's resolution, and the march's depth is closed where the mask is
//! full for a few pixels all round, so whatever of a cloud shows past an edge is still marched.
//!
//! `SM89_CLOUD_COVER=0`: off. `=check`: what is left out painted magenta behind the cockpit; none
//! of it may show.

use super::render::{MultisampleMultiviewFn, MultiviewFn, Program, compile};
use glow::HasContext;

pub(super) const SHADER: &str = include_str!("../../assets/shaders/gl/cloud_cover.glsl");
/// Samples a pixel of the mask.
const SAMPLES: i32 = 4;
/// Parts smaller than this (metres, their second longest side) aren't worth drawing twice.
pub const LEAST_SIZE: f32 = 0.06;

pub struct CloudCover {
    mask: Program,
    close: Program,
    on: bool,
    check: bool,
    /// The mask, its framebuffer and size.
    target: Option<(glow::Texture, glow::Framebuffer, (u32, u32))>,
}

impl CloudCover {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        let var = std::env::var("SM89_CLOUD_COVER").unwrap_or_default();
        Ok(Self {
            mask: compile(gl, SHADER, "#define MASK")?,
            close: compile(gl, SHADER, "")?,
            on: var != "0",
            check: var == "check",
            target: None,
        })
    }

    pub fn on(&self) -> bool {
        self.on
    }

    /// The program the cockpit's parts are drawn into the mask with.
    pub fn program(&self) -> &Program {
        &self.mask
    }

    /// Binds and clears the mask, `size` big (made when that changes), for the cockpit's parts.
    pub fn begin(
        &mut self,
        gl: &glow::Context,
        multiview: MultiviewFn,
        multisample: Option<MultisampleMultiviewFn>,
        size: (u32, u32),
    ) -> Result<(), String> {
        // SAFETY: the context is current; the objects are this pass's.
        unsafe {
            if self.target.is_none_or(|t| t.2 != size) {
                if let Some((t, fb, _)) = self.target.take() {
                    gl.delete_texture(t);
                    gl.delete_framebuffer(fb);
                }
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
                let (w, h) = (size.0 as i32, size.1 as i32);
                gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, 1, glow::R8, w, h, 2);
                for (k, v) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, k, v as i32);
                }
                let fb = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                let (at, id) = (glow::COLOR_ATTACHMENT0, t.0.get());
                match multisample {
                    Some(ms) => ms(glow::FRAMEBUFFER, at, id, 0, SAMPLES, 0, 2),
                    None => multiview(glow::FRAMEBUFFER, at, id, 0, 0, 2),
                }
                if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                    return Err("OpenGL can't draw the clouds' cover".into());
                }
                self.target = Some((t, fb, size));
            }
            let (_, fb, _) = self.target.expect("the clouds' cover");
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.viewport(0, 0, size.0 as i32, size.1 as i32);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            gl.clear_buffer_f32_slice(glow::COLOR, 0, &[0.0; 4]);
        }
        Ok(())
    }

    /// Closes the march's depth (its framebuffer bound, the depth written always) where the mask
    /// is full; `vao` an empty vertex array.
    pub fn close(&self, gl: &glow::Context, vao: glow::VertexArray) {
        let Some((mask, _, _)) = self.target else { return };
        let p = self.close.program;
        // SAFETY: the context is current; the objects are this pass's.
        unsafe {
            gl.use_program(Some(p));
            gl.uniform_1_i32(gl.get_uniform_location(p, "u_mask").as_ref(), 0);
            let check = self.check as u32 as f32;
            gl.uniform_1_f32(gl.get_uniform_location(p, "u_check").as_ref(), check);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(mask));
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.enable(glow::CULL_FACE);
        }
    }
}
