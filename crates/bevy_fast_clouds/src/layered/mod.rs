//! Layered clouds (`CloudMode::Layered`): one ray march through the whole sky, in the manner of
//! the volumetric cloud renderers of HDRP / Nubis (and the ports in
//! jiaozi158/UnityVolumetricCloudsURP and clayjohn's godot-volumetric-cloud-demo-v2), drawing a
//! stratus deck as a volume one can fly through. The cumulus and the storms are left to the hull
//! march ([`crate::CloudVolume`]), drawn after it.
//!
//! - Where the deck is comes from the application ([`LayeredClouds`]): its heights and its
//!   coverage field (a value noise field over a threshold), drawn into a map around the eye.
//!   Noise only erodes the edges; the bodies stay where the application put them.
//! - Shapes: the coverage and a height profile (a lens towards the edges, heaped up inside), cut
//!   by the noise of the clouds drawn one by one: billows, and wisps where the edge frays. A sheet
//!   is of one piece or of thin flakes ([`CloudDeck::flakes`]).
//! - Light: Beer-powder, a two-lobe Henyey-Greenstein phase, three multiple scattering octaves,
//!   a short march towards the sun, ambient light from above and below, and the colours of the
//!   application's 16-entry cloud ramp ([`crate::CloudShading`]): sunlit (entry 0) to darkest.
//! - Drawn at a reduced resolution with a jittered start, accumulated over frames (reprojected
//!   through the floating origin's moves), and upsampled over the view, kept off nearer
//!   geometry by the depth at which the clouds start.

pub mod noise;
mod render;

use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
    render::{extract_resource::ExtractResource, render_resource::ShaderType},
};

use crate::{CloudRenderSettings, CloudShading};

pub(crate) use render::{ViewLayered, build_render};

/// The layered clouds' passes; the hull march (the cumulus and the storms) comes after them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LayeredPass;

/// The deck's map size (texels per side) and half its span (metres).
pub const MAP_SIZE: u32 = 1024;
pub const MAP_HALF: f32 = 56_000.0;
/// The map is centred again when the eye is this far from its centre (metres).
const MAP_RECENTRE: f64 = 12_000.0;
/// The noise repeats a whole number of times over this (metres): the floating origin is handed over modulo it.
pub const NOISE_PERIOD: f64 = 24_000.0;

/// The deck (a stratus layer): world heights and its coverage field, which is the
/// application's (value noise over a threshold).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct CloudDeck {
    /// World heights (metres) of the base and the top.
    pub base: f32,
    pub top: f32,
    /// Covered where the field reaches this, 0..1.
    pub threshold: f32,
    /// The field's seed.
    pub seed: u32,
    /// Metres per unit of the field's coordinates; the field is evaluated at (world x / unit,
    /// 32768 + world z / unit).
    pub unit: f32,
    /// The field's octaves: (cell size in units, weight), three of them.
    pub octaves: [(f32, f32); 3],
    /// Direction (x, z) the field is drawn out along, and how many times.
    pub along: Vec2,
    pub stretch: f32,
    /// The share of the sky it covers on average, 0..1 (drawn far away).
    pub mean_cover: f32,
    /// Its billows: how many times the noise that cuts them repeats over [`NOISE_PERIOD`] (three
    /// broad ones each time), and how deep it cuts (1: right through the sheet's edges).
    pub billows: (u32, f32),
    /// Of thin flakes that let the light through, apart from each other, 0..1.
    pub flakes: f32,
    /// Parted into heaps with thin creases between them, as a stratocumulus, 0..1.
    pub cells: f32,
}

/// What the layered clouds draw (set by the application each frame).
#[derive(Resource, Clone, Debug, Default)]
pub struct LayeredClouds {
    /// The world position of the render origin (a floating origin).
    pub origin: DVec3,
    pub deck: Option<CloudDeck>,
    /// How much darker the deck is drawn (a storm sky).
    pub darken: f32,
    /// The noise's drift (metres, world x / z): the clouds' texture moving with the wind.
    pub drift: Vec2,
}

/// The uniform of the march and its passes.
#[derive(Clone, Copy, ShaderType, Default, Debug)]
pub struct LayeredGlobals {
    /// Direction to the sun, haze distance.
    pub sun: Vec4,
    /// `CloudShading::flash`, `CloudShading::blocks`.
    pub flash: Vec4,
    pub line_a: Vec4,
    pub line_b: Vec4,
    pub line_color: Vec4,
    pub fog: Vec4,
    pub ramp: [Vec4; 16],
    /// Deck: base and top (render y), threshold, how much it is of flakes.
    pub deck: Vec4,
    /// Deck: mean coverage, darkening, the noise's tile (m), how deep it cuts.
    pub deck_field: Vec4,
    /// Map: centre x and z (render), half span (m); w: `CloudDeck::cells`.
    pub map: Vec4,
    /// Noise offset: render position plus this, modulo `NOISE_PERIOD`, is the noise position.
    pub noise: Vec4,
    /// Frame counter, resolution scale, primary steps, the render y of the world's zero.
    pub params: Vec4,
    /// `CloudShading::haze_top`.
    pub layer: Vec4,
    /// The sunlit side's colour (`CloudShading::sun_color`).
    pub sun_color: Vec4,
    /// `CloudShading::goggles`.
    pub goggles: Vec4,
}

/// Everything the render world needs.
#[derive(Resource, Clone, Default, ExtractResource)]
pub struct LayeredFrame {
    pub on: bool,
    pub globals: LayeredGlobals,
    /// The map's centre (world x, z).
    pub anchor: DVec2,
    /// Bumped when the deck's field must be drawn again.
    pub deck_gen: u64,
    /// What the deck's map depends on.
    pub deck_key: DeckKey,
    pub origin: DVec3,
    pub steps: u32,
    pub resolution_scale: u32,
    /// `CloudShading::alpha`.
    pub alpha: f32,
}

/// The deck's seed and its field's uniform (layered_maps.wgsl `MapUniform`): unit, direction (zw);
/// octaves' cells, stretch; octaves' weights.
pub(crate) type DeckKey = (u32, [Vec4; 3]);

/// The deck's map as last built.
#[derive(Default)]
pub(crate) struct MapState {
    anchor: Option<DVec2>,
    deck_key: Option<DeckKey>,
}

type LodCameras<'w, 's> = Query<'w, 's, &'static GlobalTransform, With<crate::render::CloudCamera>>;

/// Gathers the layered clouds' frame (`PostUpdate`, in `CloudSystems`).
pub(crate) fn upload_layered_frame(
    cameras: LodCameras,
    settings: Res<CloudRenderSettings>,
    shading: Res<CloudShading>,
    clouds: Res<LayeredClouds>,
    mut frame: ResMut<LayeredFrame>,
    mut state: Local<MapState>,
    mut counter: Local<u32>,
) {
    let frame = frame.as_mut();
    // Without a deck there is nothing to march.
    frame.on = settings.mode == crate::CloudMode::Layered && noise::ready();
    if settings.mode == crate::CloudMode::Layered {
        noise::start();
    }
    let (Some(cam), Some(deck), true) = (cameras.iter().next(), clouds.deck, frame.on) else {
        frame.on = false;
        return;
    };
    *counter = counter.wrapping_add(1);
    let origin = clouds.origin;
    let eye = cam.translation().as_dvec3() + origin;
    let eye_xz = DVec2::new(eye.x, eye.z);
    // The map follows the eye in steps, on a grid of its texels (stable under origin moves).
    let texel = 2.0 * MAP_HALF as f64 / MAP_SIZE as f64;
    let anchor = match state.anchor {
        Some(a) if a.distance(eye_xz) < MAP_RECENTRE => a,
        _ => (eye_xz / texel).round() * texel,
    };
    let [a, b, c] = deck.octaves;
    let seed = deck.seed & 0xFFFF;
    let key = (
        seed,
        [
            Vec4::new(seed as f32, deck.unit, deck.along.x, deck.along.y),
            Vec4::new(a.0, b.0, c.0, deck.stretch),
            Vec4::new(a.1, b.1, c.1, 0.0),
        ],
    );
    if state.anchor != Some(anchor) || state.deck_key != Some(key) {
        frame.deck_gen += 1;
        state.deck_key = Some(key);
        frame.deck_key = key;
    }
    state.anchor = Some(anchor);
    frame.anchor = anchor;
    frame.origin = origin;
    frame.alpha = shading.alpha;
    frame.steps = settings.step_count.max(8);
    frame.resolution_scale = settings.resolution_scale.max(1);

    let s = &shading;
    let render_y = |y: f32| (y as f64 - origin.y) as f32;
    let centre = (anchor - DVec2::new(origin.x, origin.z)).as_vec2();
    let noise_off = |v: f64| v.rem_euclid(NOISE_PERIOD) as f32;
    frame.globals = LayeredGlobals {
        sun: s.sun_dir.normalize_or(Vec3::Y).extend(s.haze_distance),
        flash: s.flash.extend(s.blocks),
        line_a: s.line_a,
        line_b: s.line_b,
        line_color: s.line_color.extend(0.0),
        fog: s.fog,
        ramp: s.ramp,
        deck: Vec4::new(render_y(deck.base), render_y(deck.top), deck.threshold, deck.flakes),
        deck_field: Vec4::new(
            deck.mean_cover,
            clouds.darken,
            NOISE_PERIOD as f32 / deck.billows.0.max(1) as f32,
            deck.billows.1,
        ),
        map: Vec4::new(centre.x, centre.y, MAP_HALF, deck.cells),
        noise: Vec4::new(
            noise_off(origin.x + clouds.drift.x as f64),
            noise_off(origin.z + clouds.drift.y as f64),
            0.0,
            0.0,
        ),
        params: Vec4::new(
            (*counter % 4096) as f32,
            frame.resolution_scale as f32,
            frame.steps as f32,
            (-origin.y) as f32,
        ),
        layer: Vec4::new(s.haze_top, 0.0, 0.0, 0.0),
        sun_color: s.sun_color,
        goggles: s.goggles,
    };
}

#[cfg(test)]
mod tests {
    /// The march wraps its positions where the floating origin is handed over: anything else leaves
    /// a straight seam through the clouds.
    #[test]
    fn the_shader_has_the_same_period() {
        let shader = include_str!("../shaders/layered_cloud.wgsl");
        let period = shader
            .lines()
            .find_map(|l| l.strip_prefix("const NOISE_PERIOD: f32 = ")?.strip_suffix(';'))
            .and_then(|v| v.parse::<f64>().ok());
        assert_eq!(period, Some(super::NOISE_PERIOD));
    }
}
