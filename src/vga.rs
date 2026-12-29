//! VGA colours (`Effects::vga`, OPTIONS > GRAPHICS > Retro): the 3D view in the 256 colours a
//! VGA card shows at a time, out of the 262,144 (64 steps a channel) it can mix (shader:
//! assets/shaders/vga.wgsl).
//!
//! The 256 are the game's own palette, the live one of the theater and the time of day
//! (`palette::Palette::active`), so the picture stays in the colours the classic shading draws;
//! what modern shading adds between them (the light, the clouds' soft shades, the haze) falls
//! into the nearest one, in flat steps. The colours it holds twice make room for a few it
//! lacks: the clouds' in the light of the moment (at sunset above all) and the cockpits' dark
//! greys, which by day it only has bluish.
//!
//! A fullscreen pass on the cameras drawing the world, so everything in them goes through it, the
//! volumetric clouds and the explosions included, after the water's reflections and the goggles'
//! optics and before Pixelize's blocks. Only what is there to be read keeps its own colours, told
//! by its alpha (vga.wgsl `OWN`): the HUD, the helmet display and the notices next to them
//! (cockpit3d/hud_glass.rs `Mark`), the signs over the units and the other pilots' aircraft
//! (signs.rs). The interface is drawn over it in all its colours. In VR
//! each eye's picture has the pass; the interface is on panels in the view there, so in the 256
//! colours too. The Steam Frame's OpenGL renderer has its own pass (glvr/vga.rs), with the
//! colours chosen here.
//!
//! The aircraft's previews in the menus have no such pass: their surfaces are only rounded to
//! the 64 steps, dithered (aircraft_preview.rs `day_globals`, palette.wgsl `retro`).

use bevy::color::Oklaba;
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::binding_types::{texture_2d, uniform_buffer_sized};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};
use bevy_fast_clouds::CloudShading;

use crate::palette::Palette;
use crate::settings::Settings;

const SHADER: &str = "shaders/vga.wgsl";

/// The table of the nearest colours (vga.wgsl): its side (texels).
const TABLE_SIDE: u32 = 512;
const TABLE_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

/// A VGA palette's colours, the clouds' shades among them, and the goggles' phosphor's while
/// they are on.
const COLOURS: usize = 256;
const CLOUDS: usize = 8;
const PHOSPHOR: usize = 64;
/// The dark greys added to the palette (6-bit).
const GREYS: [u8; 5] = [3, 6, 9, 12, 15];

/// On a camera drawing the world: its picture is in 256 colours (while `Effects::vga` is on).
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
pub struct VgaPicture;

pub struct VgaPlugin;

impl Plugin for VgaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<VgaPicture>::default(),
            ExtractResourcePlugin::<VgaFrame>::default(),
        ))
        .init_resource::<VgaFrame>()
        .add_systems(PostUpdate, frame);
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_gpu_resource::<SpecializedRenderPipelines<VgaPipeline>>()
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Render, prepare_pipelines.in_set(RenderSystems::Prepare))
            .add_systems(
                Core3d,
                vga.in_set(VgaPass)
                    .after(crate::water_ssr::MirrorPass)
                    .after(crate::nvg_optics::OpticsPass)
                    .before(bevy::core_pipeline::tonemapping::tonemapping)
                    .in_set(Core3dSystems::PostProcess),
            );
    }
}

/// The 256 colours' pass (after the goggles' optics; Pixelize comes after it, pixelize.rs).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct VgaPass;

/// The picture's colours now (6-bit; none: the pass is off), whether the pass draws the
/// scanlines too, and whether Pixelize, after it, takes the HUD.
#[derive(Resource, Clone, Default, PartialEq, ExtractResource)]
pub struct VgaFrame {
    pub colours: Vec<[u8; 3]>,
    scanlines: bool,
    hud_blocks: bool,
}

/// What the picture's colours are chosen from.
#[derive(Default, PartialEq)]
struct Light {
    palette: Vec<[u8; 3]>,
    clouds: [[u8; 3]; CLOUDS],
    nvg: bool,
}

fn frame(
    settings: Res<Settings>,
    palette: Option<Res<Palette>>,
    clouds: Res<CloudShading>,
    hud: Option<Res<crate::hud::HudState>>,
    mut f: ResMut<VgaFrame>,
    mut last: Local<Light>,
) {
    let Some(palette) = palette.filter(|_| settings.effects.vga) else {
        f.set_if_neq(VgaFrame::default());
        return;
    };
    let light = Light {
        palette: palette.active.colors.clone(),
        clouds: cloud_shades(&clouds),
        nvg: hud.is_some_and(|h| h.nvg),
    };
    if f.colours.is_empty() || *last != light {
        f.colours = colours(&light);
        *last = light;
    }
    let scanlines = crate::palette::retro(&settings).y > 0.0;
    if f.scanlines != scanlines {
        f.scanlines = scanlines;
    }
    let hud_blocks = crate::cockpit3d::hud_glass::Mark::of(&settings)
        == crate::cockpit3d::hud_glass::Mark::Colours;
    if f.hud_blocks != hud_blocks {
        f.hud_blocks = hud_blocks;
    }
}

/// The colour a VGA card shows for this one (6-bit).
fn dac(c: impl Into<Srgba>) -> [u8; 3] {
    c.into().to_f32_array_no_alpha().map(|v| (v.clamp(0.0, 1.0) * 63.0).round() as u8)
}

fn oklab(c: [u8; 3]) -> Vec3 {
    let [r, g, b] = c.map(|v| v as f32 / 63.0);
    let c = Oklaba::from(Color::srgb(r, g, b));
    Vec3::new(c.lightness, c.a, c.b)
}

/// The volumetric clouds' shades in the light of the moment, from their sunlit side to their
/// darkest shadow.
fn cloud_shades(clouds: &CloudShading) -> [[u8; 3]; CLOUDS] {
    let [lit, dark] =
        [clouds.sun_color, clouds.ramp[15]].map(|c| Oklaba::from(LinearRgba::from_vec3(c.xyz())));
    std::array::from_fn(|i| dac(lit.mix(&dark, i as f32 / (CLOUDS - 1) as f32)))
}

/// The goggles' phosphor from dark to bright (palette.wgsl `nvg`).
fn phosphor(i: usize) -> [u8; 3] {
    let v = i as f32 / (PHOSPHOR - 1) as f32;
    let c = Vec3::new(0.0, 0.04, 0.01).lerp(Vec3::new(0.3, 0.85, 0.2), v)
        + Vec3::new(0.5, 0.15, 0.4) * v * v * v;
    dac(Srgba::from_vec3(c))
}

/// The 256 colours of the picture: the live palette, the clouds' shades, the greys. Through the
/// night vision goggles their green shades first, the palette giving up as many colours,
/// those that differ least from the others.
fn colours(light: &Light) -> Vec<[u8; 3]> {
    let mut known = HashSet::new();
    let once = light.palette.iter().copied().filter(|&c| known.insert(c));
    if !light.nvg {
        let mut out: Vec<[u8; 3]> = once.collect();
        out.extend(light.clouds);
        out.extend(GREYS.map(|v| [v; 3]));
        out.truncate(COLOURS);
        return out;
    }
    let mut out: Vec<[u8; 3]> = (0..PHOSPHOR).map(phosphor).collect();
    let greens: Vec<Vec3> = out.iter().map(|&c| oklab(c)).collect();
    // The palette's colour furthest from all those taken, again and again.
    let mut left: Vec<([u8; 3], Vec3, f32)> = once
        .map(|c| {
            let lab = oklab(c);
            let gap = greens.iter().map(|g| g.distance_squared(lab)).fold(f32::MAX, f32::min);
            (c, lab, gap)
        })
        .collect();
    while out.len() < COLOURS
        && let Some(i) = (0..left.len()).max_by(|&a, &b| left[a].2.total_cmp(&left[b].2))
    {
        let (c, lab, _) = left.swap_remove(i);
        out.push(c);
        for (_, l, gap) in &mut left {
            *gap = gap.min(l.distance_squared(lab));
        }
    }
    out
}

/// The shaders' `Colours`: the 256 (the last one again in the places left) in Oklab, then as
/// linear RGB, a `vec4` each.
pub fn uniform(colours: &[[u8; 3]]) -> Vec<u8> {
    let all = || (0..COLOURS).map(|i| colours[i.min(colours.len() - 1)]);
    let lab = all().map(|c| oklab(c).extend(0.0));
    let rgb = all().map(|c| {
        let [r, g, b] = c.map(|v| v as f32 / 63.0);
        Color::srgb(r, g, b).to_linear().to_vec4()
    });
    lab.chain(rgb).flat_map(|v| v.to_array()).flat_map(f32::to_ne_bytes).collect()
}

#[derive(Resource)]
struct VgaPipeline {
    /// The table's pass: the 256 colours.
    colours: BindGroupLayoutDescriptor,
    /// The picture's: the picture, the table (both loaded).
    picture: BindGroupLayoutDescriptor,
    fullscreen: FullscreenShader,
    shader: Handle<Shader>,
}

fn init_pipeline(
    mut commands: Commands,
    fullscreen: Res<FullscreenShader>,
    server: Res<AssetServer>,
) {
    let loaded = texture_2d(TextureSampleType::Float { filterable: false });
    commands.insert_resource(VgaPipeline {
        colours: BindGroupLayoutDescriptor::new(
            "vga_colours",
            &BindGroupLayoutEntries::single(
                ShaderStages::FRAGMENT,
                uniform_buffer_sized(false, None),
            ),
        ),
        picture: BindGroupLayoutDescriptor::new(
            "vga_picture",
            &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (loaded, loaded)),
        ),
        fullscreen: fullscreen.clone(),
        shader: server.load(SHADER),
    });
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum VgaKey {
    Table,
    Picture { format: TextureFormat, scanlines: bool, hud_blocks: bool },
}

impl SpecializedRenderPipeline for VgaPipeline {
    type Key = VgaKey;

    fn specialize(&self, key: VgaKey) -> RenderPipelineDescriptor {
        let (layout, format, defs) = match key {
            VgaKey::Table => (&self.colours, TABLE_FORMAT, [Some("NEAREST"), None]),
            VgaKey::Picture { format, scanlines, hud_blocks } => {
                let defs = [scanlines.then_some("SCANLINES"), hud_blocks.then_some("HUD_BLOCKS")];
                (&self.picture, format, defs)
            }
        };
        RenderPipelineDescriptor {
            label: Some("vga".into()),
            layout: vec![layout.clone()],
            vertex: self.fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: defs.into_iter().flatten().map(Into::into).collect(),
                entry_point: None,
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            ..default()
        }
    }
}

/// A view's passes: the table, the picture.
#[derive(Component)]
struct ViewVga([CachedRenderPipelineId; 2]);

fn prepare_pipelines(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<VgaPipeline>>,
    pipeline: Res<VgaPipeline>,
    frame: Res<VgaFrame>,
    views: Query<(Entity, &ExtractedView), With<VgaPicture>>,
) {
    if frame.colours.is_empty() {
        return;
    }
    for (e, view) in &views {
        let picture = VgaKey::Picture {
            format: view.target_format,
            scanlines: frame.scanlines,
            hud_blocks: frame.hud_blocks,
        };
        let ids = [VgaKey::Table, picture].map(|key| pipelines.specialize(&cache, &pipeline, key));
        commands.entity(e).insert(ViewVga(ids));
    }
}

/// The table and the colours it was drawn for.
struct Table {
    view: TextureView,
    colours: Vec<[u8; 3]>,
}

fn new_table(device: &RenderDevice) -> TextureView {
    device
        .create_texture(&TextureDescriptor {
            label: Some("vga_table"),
            size: Extent3d { width: TABLE_SIDE, height: TABLE_SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TABLE_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&TextureViewDescriptor::default())
}

fn vga(
    view: ViewQuery<(&'static ViewTarget, Option<&'static ViewVga>)>,
    pipeline: Res<VgaPipeline>,
    cache: Res<PipelineCache>,
    frame: Res<VgaFrame>,
    mut table: Local<Option<Table>>,
    mut ctx: RenderContext,
) {
    let (target, ids) = view.into_inner();
    let (false, Some(ViewVga(ids))) = (frame.colours.is_empty(), ids) else { return };
    let [Some(nearest), Some(picture)] = ids.map(|id| cache.get_render_pipeline(id)) else {
        return;
    };
    let device = ctx.render_device().clone();
    let table = table.get_or_insert_with(|| Table { view: new_table(&device), colours: vec![] });
    let mut draw = |label, pipeline: &RenderPipeline, group: &BindGroup, into: &TextureView| {
        let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: into,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    };
    if table.colours != frame.colours {
        let buffer = device.create_buffer_with_data(&BufferInitDescriptor {
            label: Some("vga_colours"),
            contents: &uniform(&frame.colours),
            usage: BufferUsages::UNIFORM,
        });
        let group = device.create_bind_group(
            Some("vga_colours"),
            &cache.get_bind_group_layout(&pipeline.colours),
            &BindGroupEntries::single(buffer.as_entire_binding()),
        );
        draw("vga_table", nearest, &group, &table.view);
        table.colours.clone_from(&frame.colours);
    }
    let post = target.post_process_write();
    let group = device.create_bind_group(
        Some("vga_picture"),
        &cache.get_bind_group_layout(&pipeline.picture),
        &BindGroupEntries::sequential((post.source, &table.view)),
    );
    draw("vga", picture, &group, post.destination);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(palette: &crate::palette::VgaPalette, nvg: bool) -> Light {
        Light {
            palette: palette.colors.clone(),
            clouds: cloud_shades(&CloudShading::default()),
            nvg,
        }
    }

    /// In every theater, by day, dusk and night: the palette whole, the clouds' shades and the
    /// greys in the room its duplicates leave.
    #[test]
    fn the_palette_and_its_additions_in_256_colours() {
        for (theater, _) in crate::menu::THEATERS {
            let p = crate::palette::load_theater_palettes(theater);
            for palette in [&p.day, &p.dusk, &p.night] {
                let light = light(palette, false);
                let c = colours(&light);
                assert!(c.len() <= COLOURS);
                let greys = GREYS.map(|v| [v; 3]);
                let all = palette.colors.iter().chain(&light.clouds).chain(&greys);
                assert!(all.into_iter().all(|x| c.contains(x)), "{theater}");
            }
        }
    }

    /// The HUD keeps its colours whatever Pixelize does, which still takes it unless told not to;
    /// without the VGA colours only its switch counts.
    #[test]
    fn the_hud_keeps_its_colours() {
        use crate::cockpit3d::hud_glass::Mark;
        let mut s = Settings::from_args();
        s.vr = false;
        for (vga, pixelize, sharp_hud, mark) in [
            (false, false, false, Mark::None),
            (false, true, false, Mark::None),
            (false, true, true, Mark::Kept),
            (true, false, false, Mark::Kept),
            (true, true, false, Mark::Colours),
            (true, true, true, Mark::Kept),
        ] {
            (s.effects.vga, s.effects.pixelize, s.effects.sharp_hud) = (vga, pixelize, sharp_hud);
            assert_eq!(Mark::of(&s), mark, "{vga} {pixelize} {sharp_hud}");
        }
        // Pixelize is the desktop's.
        s.vr = true;
        s.effects.sharp_hud = false;
        assert_eq!(Mark::of(&s), Mark::Kept);
    }

    /// The alphas the passes tell the parts of the picture by stay apart, in 8 bits too: a sign's,
    /// the HUD's, the cockpit's under Pixelize, a landing light's beam's (two of them crossing).
    #[test]
    fn the_alphas_tell_the_parts_apart() {
        fn value(shader: &str, name: &str) -> f32 {
            let line = shader.lines().find(|l| l.starts_with(&format!("const {name}"))).unwrap();
            line.rsplit("= ").next().unwrap().trim_end_matches(';').parse().unwrap()
        }
        let vga = include_str!("../assets/shaders/vga.wgsl");
        let (own, sign) = (value(vga, "OWN: f32"), value(vga, "SIGN: f32"));
        let kept = value(include_str!("../assets/shaders/pixelize.wgsl"), "KEPT: f32");
        let cockpit = value(include_str!("../assets/shaders/cockpit.wgsl"), "SHARP_ALPHA: f32");
        assert_eq!((value(vga, "COCKPIT: f32"), value(vga, "KEPT: f32")), (cockpit, kept));
        let beam = 1.0 - value(include_str!("../assets/shaders/beam.wgsl"), "MARK: f32");
        let step = 1.0 / 255.0;
        assert!(own + step < cockpit && cockpit + step < kept);
        assert!(own + step < beam * beam && beam + step < kept);
        // The HUD's thickest ink (hud_glass.wgsl `ink`), over the cockpit too.
        let ink = include_str!("../assets/shaders/hud_glass.wgsl");
        assert!(ink.contains("min(a, 0.985)"));
        assert!(sign > step && (1.0 - 0.985) * cockpit - step > sign);
        assert_eq!(value(include_str!("../assets/shaders/gl/vga.glsl"), "float OWN"), own);
    }

    /// Whatever has the pass isn't rounded or dimmed before it: the view, and in a headset the
    /// interface's pictures too (it has no scanlines either).
    #[test]
    fn nothing_retro_under_the_pass() {
        use crate::palette::{retro, view_retro};
        let mut s = Settings::from_args();
        s.effects.vga = true;
        s.effects.scanlines = true;
        s.vr = false;
        assert_eq!((view_retro(&s), retro(&s)), (Vec4::ZERO, Vec4::new(1.0, 1.0, 0.0, 0.0)));
        s.vr = true;
        assert_eq!((view_retro(&s), retro(&s)), (Vec4::ZERO, Vec4::ZERO));
        s.effects.vga = false;
        assert_eq!(view_retro(&s), Vec4::ZERO);
        s.vr = false;
        assert_eq!(view_retro(&s), Vec4::new(0.0, 1.0, 0.0, 0.0));
    }

    /// The goggles' greens take the place of the palette's closest colours; the displays'
    /// bright ones stay.
    #[test]
    fn the_goggles_greens_in_256_colours() {
        let p = crate::palette::load_theater_palettes("central_europe");
        for palette in [&p.day, &p.dusk, &p.night] {
            let c = colours(&light(palette, true));
            assert_eq!(c.len(), COLOURS);
            assert!((0..PHOSPHOR).all(|i| c[i] == phosphor(i)));
            for i in [0, 9, 10, 11, 13, 15] {
                assert!(c.contains(&palette.colors[i]), "{i}");
            }
        }
    }
}
