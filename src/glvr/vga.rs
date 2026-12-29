//! VGA colours in the headset (shader: assets/shaders/gl/vga.glsl; the desktop's pass and the
//! choice of the 256 colours: vga.rs): the eyes' finished images copied and drawn back, each
//! pixel in the nearest of the 256, looked up in a table drawn when these change. After the
//! goggles' optics, over everything the eyes see.

use super::post::EyesImages;
use super::render::{MultiviewFn, Program, compile};
use glow::HasContext;

const SHADER: &str = include_str!("../../assets/shaders/gl/vga.glsl");

/// The table's side (texels), as vga.rs `TABLE_SIDE`.
const TABLE_SIDE: i32 = 512;
/// GL_RGBA16F: linear colours, whether or not OpenGL encodes what is drawn (GL_FRAMEBUFFER_SRGB
/// is set for the eyes' images).
const RGBA16F: u32 = 0x881A;
/// The uniform buffer binding of the 256 colours (0 and 1: render.rs).
const COLOURS_BINDING: u32 = 2;

pub struct VgaPass {
    /// The table's and the picture's.
    programs: [Program; 2],
    vao: glow::VertexArray,
    table: (glow::Texture, glow::Framebuffer),
    buffer: glow::Buffer,
    /// The colours the table was drawn for (none yet).
    colours: Vec<[u8; 3]>,
    images: EyesImages,
}

impl VgaPass {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        let programs = [
            compile(gl, SHADER, "#define SINGLE\n#define NEAREST")?,
            compile(gl, SHADER, "#define PICTURE")?,
        ];
        // SAFETY: the context is current; the objects are this pass's.
        unsafe {
            let picture = programs[1].program;
            gl.use_program(Some(picture));
            gl.uniform_1_i32(gl.get_uniform_location(picture, "u_picture").as_ref(), 0);
            gl.uniform_1_i32(gl.get_uniform_location(picture, "u_table").as_ref(), 1);
            gl.use_program(None);
            let table = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(table));
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, RGBA16F, TABLE_SIDE, TABLE_SIDE);
            for p in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, p, glow::NEAREST as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            let fb = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(table),
                0,
            );
            let complete =
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if !complete {
                return Err("the VGA colours' table is incomplete".into());
            }
            Ok(Self {
                programs,
                vao: gl.create_vertex_array()?,
                table: (table, fb),
                buffer: gl.create_buffer()?,
                colours: Vec::new(),
                images: EyesImages::default(),
            })
        }
    }

    /// The eyes' image `texture` (`size` big, both eyes' layers; sRGB with `srgb`) in `colours`
    /// (6-bit, not empty).
    pub fn run(
        &mut self,
        gl: &glow::Context,
        multiview: MultiviewFn,
        texture: glow::Texture,
        size: (u32, u32),
        colours: &[[u8; 3]],
        srgb: bool,
    ) -> Result<(), String> {
        let (w, h) = (size.0 as i32, size.1 as i32);
        let copy = self.images.copy(gl, texture, [0, 0, w, h], srgb)?;
        let target = self.images.target(gl, multiview, texture)?;
        let [nearest, picture] = &self.programs;
        // SAFETY: the context is current; the objects are this pass's and the renderer's.
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            gl.disable(glow::CULL_FACE);
            gl.depth_mask(false);
            gl.bind_vertex_array(Some(self.vao));
            if self.colours != colours {
                gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.buffer));
                gl.buffer_data_u8_slice(
                    glow::UNIFORM_BUFFER,
                    &crate::vga::uniform(colours),
                    glow::STATIC_DRAW,
                );
                gl.bind_buffer_base(glow::UNIFORM_BUFFER, COLOURS_BINDING, Some(self.buffer));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.table.1));
                gl.viewport(0, 0, TABLE_SIDE, TABLE_SIDE);
                gl.use_program(Some(nearest.program));
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                self.colours = colours.to_vec();
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target));
            gl.viewport(0, 0, w, h);
            gl.use_program(Some(picture.program));
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.table.0));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(copy));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.depth_mask(true);
        }
        Ok(())
    }
}
