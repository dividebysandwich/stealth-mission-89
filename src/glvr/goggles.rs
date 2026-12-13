//! The night vision goggles' tube and optics in the headset (shader:
//! assets/shaders/gl/goggles.glsl; nvg_optics.rs on the desktop). With the tube on
//! (goggles.rs `Tube`), the shaders show the goggles' picture only inside a cone round each
//! eye's axis, fixed to the head (`VR_TUBE_UP`, `VR_TUBE_HALF`; render.rs `TUBE_GLSL`), the
//! eye's own night round it. After the eyes' pass this pass copies the box round the tube out
//! of the eyes' images and draws it back: the near cockpit blurred (the goggles are focused at
//! infinity; lit.glsl leaves each opaque pixel's nearness in its alpha), the saturated lights
//! glaring (a halo found at a quarter of the size), the tube's rim and vignette, every alpha 1
//! again (the compositor would show black through less). The eyes' pass itself still goes
//! straight into the runtime's images (foveated); only the box is read back.

use super::render::{EyeView, MultiviewFn, Program, compile};
use bevy::prelude::*;
use glow::HasContext;
use std::collections::HashMap;

const SHADER: &str = include_str!("../../assets/shaders/gl/goggles.glsl");

/// The halo picture: this many times smaller than the box.
const SMALL: i32 = 4;
/// The box reaches this far past the tube's edge (shares of its half angle: its rim's dark
/// ring), and this many pixels more (the foveated pass shades blocks of pixels).
const BOX_REACH: f32 = 1.08;
const PAD: f32 = 8.0;
/// GL_SRGB8_ALPHA8, GL_RGBA8, GL_RG16F.
const SRGB8_ALPHA8: u32 = 0x8C43;
const RGBA8: u32 = 0x8058;
const RG16F: u32 = 0x822F;

/// The tube's `u_tube` (render.rs `TUBE_GLSL`): its axis (y, z) in the eye's space, the
/// cosine of its half angle, on.
pub fn tube_uniform() -> Vec4 {
    let (s, c) = crate::goggles::VR_TUBE_UP.sin_cos();
    Vec4::new(s, -c, crate::goggles::VR_TUBE_HALF.cos(), 1.0)
}

/// The box round the tube in the eyes' images (`size` big; x, y, width, height in pixels from
/// the lower left), the same for both eyes (one pass draws both).
fn tube_box(eyes: &[EyeView], size: (u32, u32)) -> Option<[i32; 4]> {
    let (s, c) = crate::goggles::VR_TUBE_UP.sin_cos();
    let axis = Vec3::new(0.0, s, -c);
    let across = Vec3::new(0.0, c, s);
    let half = crate::goggles::VR_TUBE_HALF * BOX_REACH;
    let (w, h) = (size.0 as f32, size.1 as f32);
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for e in eyes {
        let t = e.tan;
        for k in 0..64 {
            let a = k as f32 / 64.0 * std::f32::consts::TAU;
            let dir = axis * half.cos() + (Vec3::X * a.cos() + across * a.sin()) * half.sin();
            if dir.z > -1e-3 {
                continue;
            }
            let (tx, ty) = (dir.x / -dir.z, dir.y / -dir.z);
            let p = Vec2::new((tx - t.x) / (t.y - t.x) * w, (ty - t.z) / (t.w - t.z) * h);
            lo = lo.min(p);
            hi = hi.max(p);
        }
    }
    let lo = (lo - PAD).max(Vec2::ZERO).floor();
    let hi = (hi + PAD).min(Vec2::new(w, h)).ceil();
    (hi.x > lo.x && hi.y > lo.y).then_some([
        lo.x as i32,
        lo.y as i32,
        (hi.x - lo.x) as i32,
        (hi.y - lo.y) as i32,
    ])
}

/// The halo pictures (ping-pong), their framebuffers and size.
type HaloTargets = ([glow::Texture; 2], [glow::Framebuffer; 2], (i32, i32));

pub struct GogglesPass {
    /// Bright, across, down, composite.
    programs: [Program; 4],
    vao: glow::VertexArray,
    /// The box's copy (both eyes' layers), its size and format.
    copy: Option<(glow::Texture, (i32, i32), u32)>,
    small: Option<HaloTargets>,
    /// The eyes' images as targets without multisampling, by texture.
    targets: HashMap<u32, glow::Framebuffer>,
    start: std::time::Instant,
}

impl GogglesPass {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        let programs = [
            compile(gl, SHADER, "#define BRIGHT")?,
            compile(gl, SHADER, "#define BLUR\n#define BLUR_X")?,
            compile(gl, SHADER, "#define BLUR")?,
            compile(gl, SHADER, "#define COMPOSITE")?,
        ];
        // SAFETY: the context is current; the programs are this pass's.
        unsafe {
            for p in &programs {
                gl.use_program(Some(p.program));
                gl.uniform_1_i32(gl.get_uniform_location(p.program, "u_src").as_ref(), 0);
                gl.uniform_1_i32(gl.get_uniform_location(p.program, "u_small").as_ref(), 1);
            }
            gl.use_program(None);
            Ok(Self {
                programs,
                vao: gl.create_vertex_array()?,
                copy: None,
                small: None,
                targets: HashMap::new(),
                start: std::time::Instant::now(),
            })
        }
    }

    /// The box's copy, `size` big, in `format` (the eyes' images').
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

    /// The halo pictures and their framebuffers, `size` big.
    fn small_targets(
        &mut self,
        gl: &glow::Context,
        multiview: MultiviewFn,
        size: (i32, i32),
    ) -> Result<([glow::Texture; 2], [glow::Framebuffer; 2]), String> {
        if let Some((t, f, s)) = self.small
            && s == size
        {
            return Ok((t, f));
        }
        // SAFETY: the context is current; the objects are this pass's.
        unsafe {
            if let Some((t, f, _)) = self.small.take() {
                for i in 0..2 {
                    gl.delete_framebuffer(f[i]);
                    gl.delete_texture(t[i]);
                }
            }
            let mut textures = Vec::new();
            let mut framebuffers = Vec::new();
            for _ in 0..2 {
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
                gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, 1, RG16F, size.0, size.1, 2);
                for (p, v) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, p, v as i32);
                }
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
                let f = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                multiview(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, t.0.get(), 0, 0, 2);
                let complete =
                    gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                if !complete {
                    return Err("the goggles' halo target is incomplete".into());
                }
                textures.push(t);
                framebuffers.push(f);
            }
            let t = [textures[0], textures[1]];
            let f = [framebuffers[0], framebuffers[1]];
            self.small = Some((t, f, size));
            Ok((t, f))
        }
    }

    /// The eyes' image `texture` as a target without multisampling.
    fn target(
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
                return Err("the goggles can't draw into the headset's images".into());
            }
            self.targets.insert(key, f);
            Ok(f)
        }
    }

    /// The optics over the eyes' image `texture` (`size` big, both eyes' layers, drawn for
    /// `eyes`; sRGB with `srgb`).
    pub fn run(
        &mut self,
        gl: &glow::Context,
        multiview: MultiviewFn,
        texture: glow::Texture,
        size: (u32, u32),
        eyes: &[EyeView],
        srgb: bool,
    ) -> Result<(), String> {
        let Some([x, y, w, h]) = tube_box(eyes, size) else { return Ok(()) };
        let Some(eye) = eyes.first() else { return Ok(()) };
        let format = if srgb { SRGB8_ALPHA8 } else { RGBA8 };
        let copy = self.copy_texture(gl, (w, h), format)?;
        let small_size = ((w + SMALL - 1) / SMALL, (h + SMALL - 1) / SMALL);
        let (small, small_fb) = self.small_targets(gl, multiview, small_size)?;
        let target = self.target(gl, multiview, texture)?;
        let px_per_tan = size.0 as f32 / (eye.tan.y - eye.tan.x);
        let time = (self.start.elapsed().as_secs_f64() % 3600.0) as f32;
        let tan: Vec<f32> = eyes.iter().flat_map(|e| e.tan.to_array()).collect();
        let tube = tube_uniform();
        use crate::nvg_optics::{GLARE_FROM, GLARE_FULL, HALO_GAIN, HALO_SIGMA, MAX_BLUR};
        // In tangent units the desktop's shares of the view's height are twice as much (its
        // height is 2 tangent units at the standard zoom, nvg_optics.rs).
        let focus = Vec4::new(
            px_per_tan,
            2.0 * MAX_BLUR * px_per_tan,
            2.0 * HALO_SIGMA * px_per_tan / SMALL as f32,
            SMALL as f32,
        );
        // SAFETY: the context is current; the objects are this pass's and the renderer's.
        unsafe {
            gl.copy_image_sub_data(
                texture,
                glow::TEXTURE_2D_ARRAY,
                0,
                x,
                y,
                0,
                copy,
                glow::TEXTURE_2D_ARRAY,
                0,
                0,
                0,
                0,
                w,
                h,
                2,
            );
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            gl.disable(glow::CULL_FACE);
            gl.depth_mask(false);
            gl.bind_vertex_array(Some(self.vao));
            let passes = [
                (small_fb[0], copy, None, (0, 0, small_size.0, small_size.1)),
                (small_fb[1], copy, Some(small[0]), (0, 0, small_size.0, small_size.1)),
                (small_fb[0], copy, Some(small[1]), (0, 0, small_size.0, small_size.1)),
                (target, copy, Some(small[0]), (x, y, w, h)),
            ];
            for (p, (fb, src, halo, vp)) in self.programs.iter().zip(passes) {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
                gl.viewport(vp.0, vp.1, vp.2, vp.3);
                gl.use_program(Some(p.program));
                let at = |name: &str| gl.get_uniform_location(p.program, name);
                gl.uniform_4_f32(at("u_box").as_ref(), x as f32, y as f32, w as f32, h as f32);
                gl.uniform_4_f32(at("u_glare").as_ref(), GLARE_FROM, GLARE_FULL, HALO_GAIN, time);
                gl.uniform_4_f32_slice(at("u_focus").as_ref(), &focus.to_array());
                gl.uniform_4_f32_slice(at("u_tube_fov").as_ref(), &tan);
                gl.uniform_4_f32_slice(at("u_tube").as_ref(), &tube.to_array());
                let (sw, sh) = (size.0 as f32, size.1 as f32);
                gl.uniform_4_f32(at("u_tube_px").as_ref(), sw, sh, eye.scale, 0.0);
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(src));
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, halo);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
            gl.bind_vertex_array(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, size.0 as i32, size.1 as i32);
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.depth_mask(true);
        }
        Ok(())
    }
}
