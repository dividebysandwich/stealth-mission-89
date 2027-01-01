//! Weather: the mission's clouds (stealth_mission::weather) as
//! flat-shaded geometry, the overcast sky, the whiteout inside clouds and storm effects.
//!
//! - Deck (overcast, storm): two huge planes at the deck's base and top following the
//!   viewpoint; past their edges the background sphere draws the same deck (palette.wgsl).
//! - Cumulus and cumulonimbus: volumetric clouds (bevy_fast_clouds, a union of spheres
//!   carved by wavelet noise) streamed around the viewpoint from the shared cloud field, so
//!   what is drawn is what blocks the simulation's lines of sight. They are shaded down the
//!   palette's grey cloud ramp, so they follow the time of day; classic mode dithers them.
//! - High ice clouds (cirrus in streaks, cirrocumulus in ripples, cirrostratus as a veil with
//!   its halo): a thin sheet over the other clouds. The background draws it from below (palette.wgsl `cirrus`), so that all other clouds stand in
//!   front of it; from above it is a plane following the viewpoint. Only a picture: the
//!   simulation sees through it. Modern shading only.
//! - Every cloud has the form its species gives it (`stealth_mission::weather::Form`), leant over
//!   by the wind ([`lean`]), and every sheet its species' pattern and light ([`SheetLook`]).
//! - The deck is shaded by the palette shader (`FLAG_CLOUD`): the grey ramp by face
//!   orientation, hazed per pixel with the weather's visibility.

use std::collections::HashMap;

use bevy::math::DVec3;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use bevy_fast_clouds::library::Form as Shape;
use bevy_fast_clouds::{
    CloudDeck, CloudMode, CloudRenderSettings, CloudShading, CloudSystems, CloudVolume,
    FastCloudsPlugin, LayeredClouds,
};
use stealth_campaign::weather::{FADE, Forecast, LAYERS, Now, cloud_fade};
use stealth_mission::Weather;
use stealth_mission::weather::{CELL, Cloud, CloudKind, Form, Layer, STORM_CELL, Species};

use crate::camera::EyeCamera;
use crate::camera::OffscreenCamera;
use crate::mission::ActiveMission;
use crate::palette::Palette;
use crate::palette_material::{
    FLAG_CIRRUS, FLAG_CLOUD, FLAG_DECK_SOLID, FLAG_DECK_THIN, PaletteMaterial, PaletteParams,
    mesh_tag,
};
use crate::settings::{AppState, SetupSet};
use crate::world::{FloatingOrigin, WU, WorldPos, wu_to_bevy};

mod billboard;
mod polygon;
pub mod sheets;

pub struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<crate::lightning::BoltMaterial>::default(),
            FastCloudsPlugin,
        ))
        .init_resource::<WeatherState>()
        .init_resource::<billboard::Billboards>()
        .init_resource::<polygon::Polygons>()
        .add_systems(Startup, sheets::add_sheets)
        .add_systems(OnEnter(AppState::Flight), setup_weather.in_set(SetupSet::Spawn))
        .add_systems(OnExit(AppState::Flight), (teardown_weather, billboard::reset, polygon::reset))
        // The menu's scenes show a weather of theirs (`SceneWeather`).
        .add_systems(OnExit(AppState::Menu), (teardown_weather, billboard::reset, polygon::reset))
        .add_systems(
            Update,
            scene_weather
                .run_if(resource_exists::<SceneWeather>)
                .run_if(resource_exists::<Palette>)
                .run_if(in_state(AppState::Menu)),
        )
        .add_systems(
            Update,
            turbulence
                .after(crate::flight::FlightSystems)
                .before(crate::camera::RigSystems)
                .run_if(in_state(AppState::Flight)),
        )
        .add_systems(
            PostUpdate,
            (
                update_weather,
                track_eye,
                follow_deck,
                follow_cirrus,
                stream_clouds,
                fade_clouds,
                cloud_shadows,
                layered_clouds,
                lightning,
                rain,
            )
                .chain()
                .after(bevy::transform::TransformSystems::Propagate)
                .before(crate::lighting::LightingSystems)
                .run_if(crate::settings::world_shown),
        )
        .add_systems(
            PostUpdate,
            (
                shade_clouds,
                billboard::hide_volumes,
                billboard::draw_billboards,
                polygon::draw_polygons,
            )
                .chain()
                .after(crate::lighting::LightingSystems)
                .before(CloudSystems)
                .run_if(crate::settings::world_shown),
        );
    }
}

/// Cumulus are drawn this far around the viewpoint (map units, 64 per km).
const DRAW_RADIUS: i32 = 40 * 64;
/// The storms': towers ten kilometres high and their anvils are seen from far off.
const STORM_RADIUS: i32 = 90 * 64;
/// The slot of a storm's anvil in [`WeatherState::puffs`] (a storm cell is the only one in its
/// square).
const ANVIL_SLOT: u8 = 1;
/// Size of the deck planes (metres from the viewpoint to their edge).
const DECK_HALF: f32 = 280_000.0;
/// Horizontal period of the cloud texture (metres, `NOISE_PERIOD` in palette.wgsl).
const NOISE_PERIOD: f64 = 81920.0;
/// Horizontal period of the cirrus' pattern (metres, `CIRRUS_PERIOD` in palette.wgsl).
pub const CIRRUS_PERIOD: f64 = 655_360.0;

#[derive(Resource, Default)]
pub struct WeatherState {
    /// The clouds the lines of sight see (with changing weather, those at least half built up).
    pub weather: Weather,
    /// The dynamic campaign's changing weather.
    forecast: Option<Forecast>,
    /// Its weather now and what comes next.
    pub now: Option<Now>,
    /// Drawn coverage of the cumulus, stratus, cumulonimbus and high layers (percent,
    /// unrounded).
    cover: [f32; LAYERS],
    /// Stratus field threshold 0..1 of the drawn deck.
    stratus_threshold: f32,
    /// Storm cells built up, 0..1.
    storm: f32,
    vis_km: f32,
    /// Viewpoint: map units and feet.
    pub eye_map: (i32, i32),
    pub eye_ft: f32,
    /// In the shade of a cloud (under covered stratus or a storm cell), 0..1, eased.
    pub shade: f32,
    /// The sun hidden from the whole world (under a full overcast or a storm cell), 0..1,
    /// eased: under a broken deck its gaps are sunlit (the cloud shadows shade the rest).
    pub world_shade: f32,
    /// How grey and dim the day is under the clouds, 0..1, eased.
    gloom: f32,
    /// Under (or in) a storm cell: rain, turbulence, close lightning.
    pub under_storm: bool,
    /// The mean wind (the mission's, or the campaign's now).
    pub wind: stealth_mission::Wind,
    /// Sea state 0..8 (`stealth_mission::wind::sea_state`, following the wind in a campaign).
    pub sea: f32,
    /// The air's velocity at the player (m/s, Bevy frame): the wind at its height with gusts,
    /// storm outflow and turbulence (`crate::wind::update_air`).
    pub air: Vec3,
    /// Turbulence felt by the player, 0 (smooth) .. 1 (severe) and more.
    pub turb: f32,
    /// Storm cells' outflow at the player (m/s, east and north components).
    pub outflow: Vec2,
    /// 0 clear air .. 1 inside a cloud (eased).
    pub whiteout: f32,
    /// Lightning flash brightness.
    pub flash: f32,
    /// `--strike`: seconds until the test strike.
    next_flash: f32,
    /// The running lightning strikes.
    bolts: Vec<Strike>,
    /// The simulation frame lightning last looked at (the host's on a coop client).
    strike_step: Option<u32>,
    /// `--strike ground|cloud` (test automation): a strike of that kind after 2 s, held at
    /// its peak.
    test_strike: Option<bool>,
    /// Seconds until the thunder of each strike, and the strike's distance (m).
    thunder: Vec<(f32, f32)>,
    /// Eye position last frame (Bevy metres), for the rain's relative wind.
    prev_eye: Option<DVec3>,
    /// The ground under the aircraft (metres), smoothed: the ground mist lies on it.
    mist_ground: Option<f32>,
    /// `Globals::shadow_*` (`cloud_shadows`).
    pub shadows: CloudShadows,
    rain: Option<Entity>,
    drops: Vec<Vec3>,
    rng: Rng,
    /// Cumulus and cumulonimbus volumes.
    puffs: HashMap<CloudKey, Streamed>,
    /// Where and with which layers the clouds were last streamed.
    streamed: Option<((i32, i32), Layer, Layer)>,
    /// The deck is drawn by the layered clouds ([`layered_on`]), not by its planes and the sky.
    pub deck_volumetric: bool,
    /// Flat shaded polygons (`CloudQuality::Polygon`): the deck in triangles, no cirrus.
    pub polygons: bool,
}

impl WeatherState {
    /// `Globals::sea`: the sea state, the downwind direction (Bevy x, z) and the whitecaps.
    pub fn sea_globals(&self) -> Vec4 {
        let (e, n) = self.wind.velocity();
        // Calm: the waves keep a direction all the same.
        let d = Vec2::new(e, -n).try_normalize().unwrap_or(Vec2::new(0.8, 0.6));
        Vec4::new(self.sea, d.x, d.y, smoothstep(2.0, 5.5, self.sea))
    }

    /// How built up the storm cells are, 0..1.
    pub(crate) fn storm_built(&self) -> f32 {
        self.storm
    }

    /// It rains around the eye: under storm cells, and under a sheet that rains.
    pub fn raining(&self) -> bool {
        self.under_storm || (self.weather.sheet_rains() && self.shade > 0.5)
    }

    /// How murky the air under the clouds is, 0..1: in storms, in the rain of a nimbostratus and
    /// under low stratus.
    fn murk(&self) -> f32 {
        let sheet = match self.weather.stratus.species {
            Species::Stratus | Species::Nimbostratus => self.cover[1] / 100.0,
            _ => 0.0,
        };
        self.storm.max(sheet)
    }

    /// How dark a storm sky is round its cells, 0..1: between scattered ones the sun shines.
    pub(crate) fn storm_gloom(&self) -> f32 {
        let dark = match self.weather.cumulonimbus.species {
            Species::AirMass => 0.3,
            Species::Supercell => 0.45,
            Species::Squall => 0.7,
            _ => 1.0,
        };
        dark * self.storm
    }

    /// Haze distance scale for the world under the clouds (reduced visibility where the air is
    /// murky).
    pub fn haze_scale(&self) -> f32 {
        let under = if self.under_storm { 1.0 } else { self.shade };
        1.0 + ((20.0 / self.vis_km.max(1.0)).max(1.0) - 1.0) * self.murk() * under
    }

    /// Shader `storm_haze`: in murky air, haze under the deck as thick as the deck covers the sky
    /// (x), reaching the visibility in metres (y).
    /// z: 1 while the layered clouds draw the deck (the sky leaves it out), 2 while it is cut into
    /// flat triangles (`WeatherState::polygons`).
    pub fn storm_haze(&self) -> Vec4 {
        Vec4::new(
            self.murk() * self.cover[1] / 100.0,
            (self.vis_km * 1000.0).max(1000.0),
            if self.polygons { 2.0 } else { self.deck_volumetric as u32 as f32 },
            0.0,
        )
    }

    /// `Globals::atmos`: ground mist (`Effects::mist`; strength, depth and the ground it lies on,
    /// in metres) at dawn, dusk
    /// and night, thin in the deserts and gone in storms, more or less of it by the mission; and
    /// the cloud shadows' strength (`Effects::cloud_shadows`) by day and by moonlight
    /// (`moonlit`, `LightingState::moonlit`). Modern shading only.
    pub fn atmos(
        &self,
        settings: &crate::settings::Settings,
        theater: &str,
        daylight: f32,
        moonlit: f32,
    ) -> Vec4 {
        if !settings.modern_shading {
            return Vec4::ZERO;
        }
        let dry = dry_theater(theater);
        let mist = if settings.effects.mist {
            let time = ((MIST_DAYLIGHT - daylight) / 0.5).clamp(0.0, 1.0);
            let air = if dry { 0.25 } else { 1.0 };
            MIST_MAX * air * time * (0.3 + 0.7 * self.roll(0x6D15)) * (1.0 - self.storm)
        } else {
            0.0
        };
        let top = MIST_TOP.0 + (MIST_TOP.1 - MIST_TOP.0) * self.roll(0x7019);
        let shadows = if settings.effects.cloud_shadows {
            CLOUD_SHADOW * daylight.max(moonlit).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Vec4::new(mist, top, shadows, self.mist_ground.unwrap_or(0.0))
    }

    /// The stratus deck as drawn: its coverage (percent) and field threshold 0..1 (covered
    /// where `Weather::stratus_field` reaches it).
    pub fn drawn_deck(&self) -> (f32, f32) {
        (self.cover[1], self.stratus_threshold)
    }

    /// The ground under the aircraft (metres), as the mist lies on it.
    pub fn ground_m(&self) -> f32 {
        self.mist_ground.unwrap_or(0.0)
    }

    /// The weather of a moment of the forecast.
    fn set(&mut self, now: Now) {
        self.weather = now.weather;
        self.cover = now.cover;
        self.stratus_threshold = now.stratus_threshold;
        self.storm = now.storm;
        self.vis_km = now.vis_km;
    }

    /// Drawn opacity of a cumulus or cumulonimbus (fixed weather: all of them).
    fn fade(&self, kind: CloudKind, rank: u8) -> f32 {
        match (&self.forecast, kind) {
            (None, _) => 1.0,
            (_, CloudKind::Cumulonimbus) => cloud_fade(self.cover[2], rank),
            _ => cloud_fade(self.cover[0], rank),
        }
    }

    /// The lightning channel as a line light in render space: (end, intensity), (other end,
    /// reach in metres).
    pub fn bolt_light(&self, origin: DVec3) -> (Vec4, Vec4) {
        let brightest = self.bolts.iter().max_by(|a, b| a.light.total_cmp(&b.light));
        match brightest {
            Some(b) if b.light > 0.0 => (
                (b.light_a - origin).as_vec3().extend(b.light),
                (b.light_b - origin).as_vec3().extend(BOLT_REACH),
            ),
            _ => (Vec4::ZERO, Vec4::ZERO),
        }
    }

    /// A number 0..1 of the weather's own.
    fn roll(&self, k: u64) -> f32 {
        ((self.weather.seed as u64 ^ k).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as f32
            / (1u64 << 24) as f32
    }

    /// `Globals::cirrus`: the high ice clouds.
    pub fn cirrus(&self, origin: DVec3, modern: bool) -> Vec4 {
        if !modern || self.polygons {
            return Vec4::ZERO;
        }
        let at = |v: f64, k: u64| {
            (v + self.roll(k) as f64 * CIRRUS_PERIOD).rem_euclid(CIRRUS_PERIOD) as f32
        };
        Vec4::new(
            (self.cover[3] / 100.0).powf(0.8),
            (self.weather.high.base_ft as f64 * WU - origin.y) as f32,
            at(origin.x, 0xC133),
            at(origin.z, 0xC144),
        )
    }

    /// `Globals::high`: how much of the high clouds is grains (x) and an even veil (y), the rest
    /// filaments, and the wind's way ([`way`], zw).
    pub fn high(&self) -> Vec4 {
        let l = &self.weather.high;
        let (grains, veil) = match l.species {
            Species::Cirrocumulus => (1.0, 0.0),
            Species::Cirrostratus => (0.0, 1.0),
            _ => (0.0, 0.0),
        };
        let (x, z) = way(l);
        Vec4::new(grains, veil, x, z)
    }

    /// `Globals::deck_cells`, `deck_weights`, `deck_look` and `deck_grain`: the sheet's field, its
    /// look and how its pattern lies.
    pub fn deck(&self) -> [Vec4; 4] {
        let l = &self.weather.stratus;
        let f = l.sheet_field();
        let [a, b, c] = f.octaves;
        let look = SheetLook::of(l.species);
        let (x, z) = way(l);
        [
            Vec4::new(a.0, b.0, c.0, f.stretch),
            Vec4::new(a.1, b.1, f.along.0, f.along.1),
            Vec4::new(look.genus as f32, look.relief, look.through, look.dark),
            Vec4::new(x, z, self.roll(0xDEC1), self.roll(0xDEC2)),
        ]
    }

    /// Shader globals: (stratus base and top in render metres, stratus present, whiteout),
    /// (haze scale, flash, cloud visibility m, gloom), the cloud texture's origin and seed, and
    /// the stratus coverage field (threshold, seed, floating origin x / z).
    pub fn globals(&self, origin: DVec3) -> (Vec4, Vec4, Vec4, Vec4) {
        let w = &self.weather;
        let l = w.stratus;
        let clouds = Vec4::new(
            (l.base_ft as f64 * WU - origin.y) as f32,
            (l.top_ft as f64 * WU - origin.y) as f32,
            (self.cover[1] > 0.0) as u32 as f32,
            self.whiteout,
        );
        let stratus = Vec4::new(
            self.stratus_threshold,
            (w.layer_seed(CloudKind::Stratus) & 0xFFFF) as f32,
            origin.x as f32,
            origin.z as f32,
        );
        let vis_m = (self.vis_km * 1000.0).max(4000.0);
        let noise = Vec4::new(
            origin.x.rem_euclid(NOISE_PERIOD) as f32,
            origin.z.rem_euclid(NOISE_PERIOD) as f32,
            (w.layer_seed(CloudKind::Stratus) & 0xFFFF) as f32,
            self.cover[1] / 100.0,
        );
        (clouds, Vec4::new(self.haze_scale(), self.flash, vis_m, self.gloom), noise, stratus)
    }
}

/// The way a layer's wind blows, for the shaders' patterns: one of eight, two steps along one axis
/// and one along the other, so that a pattern turned that way still repeats with its period.
fn way(l: &stealth_mission::weather::Layer) -> (f32, f32) {
    let (x, z) = l.downwind();
    let step = |v: f32, other: f32| if v.abs() >= other.abs() { 2.0 } else { 1.0 };
    (step(x, z) * 1f32.copysign(x), (3.0 - step(x, z)) * 1f32.copysign(z))
}

/// How a sheet looks close up (`Globals::deck_look`).
struct SheetLook {
    /// The shader's number of its genus (`DECK_STRATOCUMULUS`...).
    genus: u32,
    /// How deep the hollows of its top are (metres).
    relief: f32,
    /// How much sunlight comes through it, 0..1.
    through: f32,
    /// Ramp steps its underside is darker.
    dark: f32,
}

impl SheetLook {
    fn of(species: Species) -> Self {
        let (genus, relief, through, dark) = match species {
            Species::Stratus => (1, 170.0, 0.15, 0.5),
            Species::Altocumulus => (2, 150.0, 0.7, -3.5),
            Species::Altostratus => (3, 120.0, 1.0, -0.5),
            Species::Nimbostratus => (4, 260.0, 0.0, 4.0),
            _ => (0, 420.0, 0.25, 0.0),
        };
        Self { genus, relief, through, dark }
    }
}

/// The billows of a sheet drawn as a volume (`CloudDeck::billows`): small apart flakes, broad
/// heads, or hardly any.
fn billows(species: Species) -> (u32, f32) {
    match species {
        Species::Altocumulus => (20, 1.15),
        Species::Stratus => (5, 0.3),
        Species::Altostratus => (3, 0.35),
        Species::Nimbostratus => (3, 0.6),
        _ => (10, 1.0),
    }
}

/// How much daylight a full overcast of a sheet takes, 0..1.
fn sheet_gloom(species: Species) -> f32 {
    match species {
        Species::Altocumulus => 0.35,
        Species::Altostratus => 0.6,
        Species::Nimbostratus => 1.0,
        _ => 0.8,
    }
}

/// The volumetric shape of a cloud.
fn shape(form: Form) -> Shape {
    match form {
        Form::Fractus => Shape::Fractus,
        Form::Humilis => Shape::Humilis,
        Form::Mediocris => Shape::Mediocris,
        Form::Congestus => Shape::Congestus,
        Form::Castellanus => Shape::Castellanus,
        Form::Lenticular => Shape::Lenticular,
        Form::Calvus => Shape::Calvus,
        Form::Capillatus => Shape::Capillatus,
        Form::Supercell => Shape::Supercell,
    }
}

/// How far a cloud `height` metres tall leans over (metres, x and z): the wind blows harder at its
/// top than at its base, and no cloud grows quite straight. A lens stands in the wind; it only
/// knows where that blows.
fn lean(layer: &Layer, form: Form, height: f32, seed: u32) -> Vec2 {
    let share = match form {
        Form::Lenticular => 0.0,
        Form::Calvus | Form::Capillatus | Form::Supercell => 0.25,
        Form::Humilis | Form::Castellanus | Form::Fractus => 0.5,
        Form::Mediocris | Form::Congestus => 1.0,
    };
    let own = |shift: u32| ((seed >> shift) & 0xFF) as f32 / 127.5 - 1.0;
    // (Map x and y are the world's x and z.)
    let wind = Vec2::from(layer.downwind());
    let shear = 0.01 + (0.012 * layer.wind_kt as f32).min(0.4);
    height * (0.01 * wind + share * (shear * wind + 0.08 * Vec2::new(own(0), own(8))))
}

/// The far part of a storm's anvil and where it stands from the storm (metres): under the
/// tropopause like its top, all but a little of it downwind, some just spreading, some already
/// far away.
fn anvil(storm: &CloudVolume, wind: Vec2) -> (Vec3, CloudVolume) {
    let own = |k: u64| billboard::hash((storm.seed as u64) << 8 ^ k);
    let giant = if storm.form == Shape::Supercell { 1.25 } else { 1.0 };
    let radius = storm.radius * giant * (2.2 + 1.6 * own(1));
    let height = storm.height * (0.2 + 0.08 * own(2));
    let at = storm.lean + wind * (0.66 * radius - 0.3 * storm.radius);
    let up = 0.955 * storm.height - height;
    let form = Shape::Anvil;
    (Vec3::new(at.x, up, at.y), CloudVolume { radius, height, form, lean: wind, ..*storm })
}

#[cfg(test)]
mod cloud_tests {
    use super::*;

    #[test]
    fn clouds_lean_downwind() {
        for from in [0u16, 45, 90, 200, 330] {
            let l = Layer { wind_deg: from, wind_kt: 25, ..Layer::new(40, 3000, 9000) };
            let to = (from as f32 + 180.0).to_radians();
            // North is -z.
            let to = Vec2::new(to.sin(), -to.cos());
            for seed in 0..50u32 {
                let seed = seed.wrapping_mul(0x9E37_79B9);
                let v = lean(&l, Form::Congestus, 1000.0, seed);
                assert!(v.normalize().dot(to) > 0.8 && v.length() < 500.0, "{from}: {v}");
                // An anvil and a lens stand as the wind blows.
                for form in [Form::Capillatus, Form::Lenticular] {
                    assert!(lean(&l, form, 1000.0, seed).normalize().dot(to) > 0.7);
                }
            }
        }
    }

    #[test]
    fn high_clouds_run_along_the_wind() {
        for from in (0..360u16).step_by(15) {
            let mut s = WeatherState::default();
            s.weather.high =
                Layer { wind_deg: from, wind_kt: 30, ..Layer::new(50, 30_000, 31_000) };
            let along = Vec2::new(s.high().z, s.high().w);
            assert_eq!(along.length_squared(), 5.0);
            let wind = Vec2::from(s.weather.high.downwind());
            assert!(along.normalize().dot(wind) > 0.85, "{from}: {along}");
        }
    }
}

#[cfg(test)]
mod origin_tests {
    use super::*;

    #[test]
    fn cloud_heights_follow_the_render_origin() {
        let state = WeatherState::default();
        let (base, _, _, _) = state.globals(DVec3::ZERO);
        let (shifted, _, _, _) = state.globals(DVec3::new(200_000.0, 9000.0, -300_000.0));
        assert_eq!(shifted.x + 9000.0, base.x);
        assert_eq!(shifted.y + 9000.0, base.y);
        assert_eq!(shifted.zw(), base.zw());
    }
}

/// Xorshift random numbers.
#[derive(Default)]
struct Rng(u32);

impl Rng {
    /// 0..1.
    fn random(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

#[derive(Component)]
struct CloudEntity;

/// A cloud of the field: its kind, layer seed, grid square and slot in it.
type CloudKey = (CloudKind, u32, i32, i32, u8);
/// A streamed cloud: its entity, centre (map units) and rank.
type Streamed = (Entity, (i32, i32), u8);

/// The high clouds seen from above.
#[derive(Component)]
struct CirrusPlane;

/// Stratus plane at the layer's base or top: offset from the viewpoint is kept at zero
/// horizontally.
#[derive(Component)]
struct DeckPlane {
    top: bool,
}

/// Positions only (the palette material treats UVs as dot corners).
fn positions_only(mut mesh: Mesh) -> Mesh {
    mesh.remove_attribute(Mesh::ATTRIBUTE_NORMAL);
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
    mesh
}

fn hash(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// How much darker storm cells are drawn (fraction of their brightness taken away).
const STORM_DARKEN: f32 = 0.5;
/// The same for the low clouds under a full overcast.
const UNDER_DECK: f32 = 0.8;

#[allow(clippy::too_many_arguments)]
fn setup_weather(
    mut commands: Commands,
    mission: Option<Res<ActiveMission>>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    mut state: ResMut<WeatherState>,
) {
    let weather = mission.as_ref().map(|m| m.0.weather).unwrap_or_default();
    let wind = mission.as_ref().map(|m| m.0.wind).unwrap_or_default();
    let assets = (&mut *meshes, &mut *materials);
    start(
        &mut commands,
        weather,
        wind,
        campaign.as_deref(),
        &palette,
        assets,
        &mut state,
    );
}

/// The weather shown behind the menu (`menu_scene`): set it to change the clouds.
#[derive(Resource, Clone, Copy, PartialEq)]
pub struct SceneWeather(pub Weather);

/// The menu scene's weather, laid out again when it changes.
#[allow(clippy::too_many_arguments)]
fn scene_weather(
    mut commands: Commands,
    want: Res<SceneWeather>,
    palette: Res<Palette>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    mut state: ResMut<WeatherState>,
    clouds: Query<Entity, With<CloudEntity>>,
    (mut billboards, mut polygons): (ResMut<billboard::Billboards>, ResMut<polygon::Polygons>),
) {
    if !want.is_changed() && !palette.is_changed() {
        return;
    }
    for e in &clouds {
        commands.entity(e).try_despawn();
    }
    *billboards = billboard::Billboards::default();
    *polygons = polygon::Polygons::default();
    let assets = (&mut *meshes, &mut *materials);
    let calm = stealth_mission::Wind::default();
    start(&mut commands, want.0, calm, None, &palette, assets, &mut state);
}

/// Lays out a weather's clouds (a campaign's changing one from its forecast).
#[allow(clippy::too_many_arguments)]
fn start(
    commands: &mut Commands,
    weather: Weather,
    mission_wind: stealth_mission::Wind,
    campaign: Option<&crate::campaign::ActiveCampaign>,
    palette: &Palette,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<PaletteMaterial>),
    state: &mut WeatherState,
) {
    let mut forecast = campaign.and_then(|c| Forecast::new(&c.state().setup));
    // A campaign under a clear sky has a steady wind; the changing weather's comes with it.
    let (wind, sea) = match (&campaign, forecast.as_mut()) {
        (Some(c), Some(f)) => {
            let now = f.at(c.state().clock);
            (now.wind, now.sea)
        }
        (Some(c), None) => {
            let w = stealth_campaign::weather::steady_wind(&c.state().setup);
            (w, stealth_mission::wind::sea_state(w.kt))
        }
        _ => (mission_wind, stealth_mission::wind::sea_state(mission_wind.kt)),
    };
    // Stratus sheets are cut out by their coverage field, in two halves: the solid part and the
    // thin one blended over the volumetric clouds.
    let sheets: Vec<_> = [FLAG_DECK_SOLID, FLAG_DECK_THIN]
        .iter()
        .map(|half| {
            materials.add(PaletteMaterial {
                params: PaletteParams { word: 0xFFE0, flags: FLAG_CLOUD | half, ..default() },
                globals: palette.globals.clone(),
                ..default()
            })
        })
        .collect();
    let args: Vec<String> = std::env::args().collect();
    let test_strike = args
        .iter()
        .position(|a| a == "--strike")
        .and_then(|i| args.get(i + 1))
        .map(|k| k == "ground");
    let l = weather.stratus;
    *state = WeatherState {
        weather,
        forecast,
        wind,
        sea,
        cover: [weather.cumulus, l, weather.cumulonimbus, weather.high].map(|l| l.cover as f32),
        stratus_threshold: weather.stratus_threshold as f32 / 65535.0,
        storm: weather.has_storms() as u32 as f32,
        vis_km: weather.vis_km as f32,
        test_strike,
        rng: Rng(weather.seed | 1),
        next_flash: if test_strike.is_some() { 2.0 } else { 3.0 },
        ..default()
    };
    info!(
        "wind: {:.0} kt from {:.0}, gusts {:.0}, sea state {:.1}",
        wind.kt, wind.from_deg, wind.gust_kt, state.sea
    );
    // The high clouds from above.
    let plane = Plane3d::new(Vec3::Y, Vec2::splat(DECK_HALF)).mesh().build();
    commands.spawn((
        CloudEntity,
        CirrusPlane,
        Mesh3d(meshes.add(positions_only(plane))),
        MeshMaterial3d(materials.add(PaletteMaterial {
            params: PaletteParams {
                word: 0xFFE0,
                flags: FLAG_CLOUD | FLAG_DECK_THIN | FLAG_CIRRUS,
                ..default()
            },
            globals: palette.globals.clone(),
            ..default()
        })),
        MeshTag(mesh_tag(1, 0, true)),
        WorldPos(DVec3::new(0.0, weather.high.base_ft as f64 * WU, 0.0)),
        Transform::default(),
        Visibility::Hidden,
        bevy::camera::visibility::NoFrustumCulling,
        bevy::light::NotShadowCaster,
    ));
    if !l.present() && state.forecast.is_none() {
        info!("weather: {}", weather.describe());
        return;
    }
    // The base seen from below, the top seen from above.
    for (normal, top) in [(Vec3::NEG_Y, false), (Vec3::Y, true)] {
        let alt_ft = if top { l.top_ft } else { l.base_ft };
        let mesh =
            meshes.add(positions_only(Plane3d::new(normal, Vec2::splat(DECK_HALF)).mesh().build()));
        for sheet in &sheets {
            commands.spawn((
                CloudEntity,
                DeckPlane { top },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(sheet.clone()),
                MeshTag(mesh_tag(1, 0, true)),
                WorldPos(DVec3::new(0.0, alt_ft as f64 * WU, 0.0)),
                Transform::default(),
                bevy::camera::visibility::NoFrustumCulling,
                bevy::light::NotShadowCaster,
            ));
        }
    }
}

fn teardown_weather(
    mut commands: Commands,
    q: Query<Entity, With<CloudEntity>>,
    mut state: ResMut<WeatherState>,
) {
    for e in &q {
        commands.entity(e).try_despawn();
    }
    *state = WeatherState::default();
}

/// The main viewpoint: the eye camera (XR root in VR), else the free camera.
type Eyes<'w, 's> = Query<
    'w,
    's,
    (&'static GlobalTransform, Has<EyeCamera>),
    (Or<(With<EyeCamera>, With<Camera3d>)>, Without<OffscreenCamera>),
>;

fn eye_position(eyes: &Eyes, origin: &FloatingOrigin) -> Option<DVec3> {
    let (tf, _) = eyes.iter().max_by_key(|(_, eye)| *eye)?;
    Some(tf.translation().as_dvec3() + origin.origin)
}

/// The dynamic campaign's weather now (from the campaign clock, the same on every computer
/// of a session); a coop client's mirror simulation gets it too.
fn update_weather(
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    combat: Option<ResMut<crate::combat::Combat>>,
    mut state: ResMut<WeatherState>,
) {
    let Some(c) = campaign else { return };
    let before = state.weather.sky;
    let Some(f) = state.forecast.as_mut() else { return };
    let now = f.at(c.state().clock);
    state.set(now);
    state.now = Some(now);
    state.wind = now.wind;
    state.sea = now.sea;
    if now.weather.sky != before {
        info!("weather: {}", now.weather.describe());
    }
    if c.role == crate::campaign::Role::Client
        && let Some(mut combat) = combat
    {
        combat.sim.set_weather(now.weather);
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Viewpoint position, whiteout, shade and deck state.
fn track_eye(
    time: Res<Time>,
    origin: Res<FloatingOrigin>,
    eyes: Eyes,
    mut state: ResMut<WeatherState>,
    player: Query<&crate::flight::Aircraft, With<crate::flight::Player>>,
) {
    // The ground the mist lies on: under the aircraft, following it slowly over the hills.
    if let Ok(a) = player.single() {
        let ground = a.ground_altitude * WU as f32;
        let k = 1.0 - (-time.delta_secs() / MIST_FOLLOW).exp();
        state.mist_ground = Some(state.mist_ground.map_or(ground, |g| g + (ground - g) * k));
    }
    let Some(p) = eye_position(&eyes, &origin) else { return };
    let (east, north, alt) = crate::world::bevy_to_wu(p);
    let map = ((east / 32.0) as i32, (0x8000 as f64 - north / 32.0) as i32);
    let ft = alt as f32;
    let w = state.weather;
    let inside = w.in_cloud(map.0, map.1, ft as i32);
    let dt = time.delta_secs();
    let k = (dt * 3.0).min(1.0);
    state.whiteout += ((inside as u32 as f32) - state.whiteout) * k;
    state.eye_map = map;
    state.eye_ft = ft;
    state.under_storm = w.under_storm(map.0, map.1, ft as i32);
    // Under the deck where the drawn sheet covers the sun (palette.wgsl `stratus_cover`).
    let below = state.cover[1] > 0.0 && ft < w.stratus.base_ft as f32;
    let deck = if below {
        let thr = state.stratus_threshold;
        smoothstep(thr, thr + 0.035, w.stratus_field(map.0 as f32, map.1 as f32))
    } else {
        0.0
    };
    let shade = if state.under_storm { 1.0 } else { deck };
    state.shade += (shade - state.shade) * (dt * 0.5).min(1.0);
    let world = if state.under_storm { 1.0 } else { deck * overcast_share(state.cover[1]) };
    state.world_shade += (world - state.world_shade) * (dt * 0.5).min(1.0);
    // Grey days: under a deck the more it covers the sky (a broken one barely), and in storms.
    let overcast = if ft < w.stratus.top_ft as f32 { state.cover[1] / 100.0 } else { 0.0 };
    let sheet = sheet_gloom(w.stratus.species) * overcast * overcast;
    let under_storm = 0.3 * state.under_storm as u32 as f32;
    let gloom = (sheet + 0.6 * state.storm_gloom() + under_storm).min(1.0);
    state.gloom += (gloom - state.gloom) * (dt * 0.3).min(1.0);
}

/// The high clouds' plane under the viewpoint, only while there are any and that is over them
/// (modern shading, and not with polygon clouds).
fn follow_cirrus(
    origin: Res<FloatingOrigin>,
    eyes: Eyes,
    mut state: ResMut<WeatherState>,
    settings: Res<crate::settings::Settings>,
    mut planes: Query<(&mut WorldPos, &mut Visibility), With<CirrusPlane>>,
) {
    state.polygons = settings.cloud_quality == CloudQuality::Polygon;
    let Some(p) = eye_position(&eyes, &origin) else { return };
    let height = state.weather.high.base_ft as f64 * WU;
    let there = settings.modern_shading && !state.polygons && state.cover[3] > 0.0;
    let above = there && p.y > height;
    for (mut pos, mut vis) in &mut planes {
        vis.set_if_neq(if above { Visibility::Inherited } else { Visibility::Hidden });
        if above {
            pos.0 = DVec3::new(p.x.round(), height, p.z.round());
        }
    }
}

fn follow_deck(
    origin: Res<FloatingOrigin>,
    eyes: Eyes,
    state: Res<WeatherState>,
    mut decks: Query<(&DeckPlane, &mut WorldPos)>,
) {
    let Some(p) = eye_position(&eyes, &origin) else { return };
    let l = state.weather.stratus;
    for (deck, mut pos) in &mut decks {
        let alt_ft = if deck.top { l.top_ft } else { l.base_ft };
        let want = DVec3::new(p.x.round(), alt_ft as f64 * WU, p.z.round());
        if pos.0 != want {
            pos.0 = want;
        }
    }
}

/// Spawns the cumulus and cumulonimbus near the viewpoint and drops the ones left behind.
fn stream_clouds(
    mut commands: Commands,
    origin: Res<FloatingOrigin>,
    mut state: ResMut<WeatherState>,
) {
    if !clouds_enabled() {
        return;
    }
    let (x, y) = state.eye_map;
    // Changing weather: the clouds still or already faintly there are drawn too.
    let mut w = state.weather;
    if state.forecast.is_some() {
        for (l, c) in [(&mut w.cumulus, state.cover[0]), (&mut w.cumulonimbus, state.cover[2])] {
            l.cover = (c * (100.0 + FADE) / 100.0).ceil().clamp(0.0, 100.0) as u8;
        }
    }
    if let Some(((sx, sy), cu, cb)) = state.streamed
        && (sx - x).abs() < CELL / 2
        && (sy - y).abs() < CELL / 2
        && cu == w.cumulus
        && cb == w.cumulonimbus
    {
        return;
    }
    state.streamed = Some(((x, y), w.cumulus, w.cumulonimbus));
    state.puffs.retain(|&(kind, seed, gx, gy, slot), (e, (cx, cy), _)| {
        let (dx, dy) = ((*cx - x) as i64, (*cy - y) as i64);
        // A storm's anvil goes with it.
        let (far, slot) =
            if kind == CloudKind::Cumulonimbus { (STORM_RADIUS, 0) } else { (DRAW_RADIUS, slot) };
        let keep = (far + STORM_CELL) as i64;
        let near = dx * dx + dy * dy <= keep * keep;
        let still = w.layer_seed(kind) == seed && w.cloud_slot(kind, gx, gy, slot).is_some();
        if !(near && still) {
            commands.entity(*e).try_despawn();
        }
        near && still
    });
    let new: Vec<Cloud> = w
        .clouds_near(x, y, STORM_RADIUS)
        .filter(|c| {
            let (dx, dy) = ((c.x - x) as f32, (c.y - y) as f32);
            c.kind == CloudKind::Cumulonimbus || dx.hypot(dy) <= DRAW_RADIUS as f32
        })
        .filter(|c| !state.puffs.contains_key(&(c.kind, w.layer_seed(c.kind), c.gx, c.gy, c.slot)))
        .collect();
    for c in new {
        let h = hash(
            ((w.layer_seed(c.kind) as u64) << 32)
                ^ ((c.gx as u16 as u64) << 16)
                ^ c.gy as u16 as u64
                ^ (c.slot as u64) << 56
                ^ 0xC10D,
        );
        let r_m = c.r as f32 * 32.0 * WU as f32;
        let pos = wu_to_bevy(c.x as f64 * 32.0, (0x8000 - c.y) as f64 * 32.0, c.base_ft as f64);
        let h_m = (c.top_ft - c.base_ft) as f32 * WU as f32;
        let layer = if c.kind == CloudKind::Cumulonimbus { &w.cumulonimbus } else { &w.cumulus };
        let lean = lean(layer, c.form, h_m, h as u32);
        // Its middle stays where the simulation's upright cloud is.
        let pos = pos - 0.5 * DVec3::new(lean.x as f64, 0.0, lean.y as f64);
        let volume = CloudVolume {
            radius: r_m,
            height: h_m,
            form: shape(c.form),
            seed: h as u32,
            lean,
            fill: state.fade(c.kind, c.rank),
            darken: darken(&state, c.kind),
        };
        let mut spawn = |pos: DVec3, volume: CloudVolume, slot: u8| {
            let tf = Transform::from_translation((pos - origin.origin).as_vec3());
            let e = commands
                .spawn((
                    CloudEntity,
                    CloudShade,
                    volume,
                    WorldPos(pos),
                    tf,
                    // Drawn this frame: transforms were already propagated.
                    GlobalTransform::from(tf),
                    Visibility::default(),
                ))
                .id();
            let key = (c.kind, w.layer_seed(c.kind), c.gx, c.gy, slot);
            state.puffs.insert(key, (e, (c.x, c.y), c.rank));
        };
        spawn(pos, volume, c.slot);
        if volume.form.has_anvil() {
            let (at, anvil) = anvil(&volume, Vec2::from(layer.downwind()));
            spawn(pos + at.as_dvec3(), anvil, ANVIL_SLOT);
        }
    }
}

/// Marks the streamed cumulus and cumulonimbus, which cast shadows (`Effects::cloud_shadows`).
#[derive(Component)]
struct CloudShade;

/// Cloud shadows (`Effects::cloud_shadows`): a grid of `SHADOW_GRID` x `SHADOW_GRID` squares
/// `SHADOW_CELL` metres wide where the sun sees the clouds above the ground round the eye, each
/// listing up to four of `SHADOW_CLOUDS` cloud discs; past it the shade fades to the layers'
/// average (palette.wgsl `cloud_shadow`).
pub const SHADOW_GRID: usize = 12;
pub const SHADOW_CLOUDS: usize = 112;
const SHADOW_CELL: f32 = 3000.0;
/// How far the grid is moved towards the sun from above the eye at most (m; a low sun).
const SHADOW_REACH: f32 = 12_000.0;
/// Darkness of a cumulus's shadow (a storm tower's: 1).
const CUMULUS_SHADE: f32 = 0.85;

/// The shader's cloud shadow data (`Globals::shadow_*`).
#[derive(Clone, Copy)]
pub struct CloudShadows {
    /// The grid's corner x, z (render space), square size (m), the cumulus base height the
    /// discs are projected to (render space).
    pub grid: Vec4,
    /// Cumulus shadows on (x), stratus shadows' strength (y), the average shade past the grid
    /// (z).
    pub far: Vec4,
    /// Per square: up to four cloud numbers (1-based, 0 = none).
    pub cells: [Vec4; SHADOW_GRID * SHADOW_GRID],
    /// Discs: centre x, z where the sun sees them from the base height, radius, darkness.
    pub clouds: [Vec4; SHADOW_CLOUDS],
}

impl Default for CloudShadows {
    fn default() -> Self {
        Self {
            grid: Vec4::ZERO,
            far: Vec4::new(0.0, 1.0, 0.0, 0.0),
            cells: [Vec4::ZERO; SHADOW_GRID * SHADOW_GRID],
            clouds: [Vec4::ZERO; SHADOW_CLOUDS],
        }
    }
}

/// How fully a deck of `cover` percent overcasts the sky: below it the sun is hidden
/// everywhere, not only under its sheet.
fn overcast_share(cover: f32) -> f32 {
    smoothstep(80.0, 98.0, cover)
}

/// The clouds' shadows round the eye (`WeatherState::shadows`).
fn cloud_shadows(
    settings: Res<crate::settings::Settings>,
    origin: Res<FloatingOrigin>,
    eyes: Eyes,
    lighting: Res<crate::lighting::LightingState>,
    clouds: Query<(&WorldPos, &CloudVolume), With<CloudShade>>,
    mut state: ResMut<WeatherState>,
) {
    let mut sh = CloudShadows::default();
    // A full overcast hides the sun and the moon everywhere (`world_shade`), not in patches.
    sh.far.y = 1.0 - overcast_share(state.cover[1]);
    // By night the moon casts them.
    let sun = lighting.key_light();
    let eye = eye_position(&eyes, &origin);
    let w = state.weather;
    let layer = if w.cumulus.present() { w.cumulus } else { w.cumulonimbus };
    let (Some(eye), true) = (eye, layer.present() && sun.y >= 0.05) else {
        state.shadows = sh;
        return;
    };
    if !settings.effects.cloud_shadows || !settings.modern_shading {
        state.shadows = sh;
        return;
    }
    let base = (layer.base_ft as f64 * WU - origin.origin.y) as f32;
    let slope = Vec2::new(sun.x, sun.z) / sun.y;
    // Centred where the ground under the eye sees the clouds.
    let ground = state.mist_ground.unwrap_or(0.0) - origin.origin.y as f32;
    let e = (eye - origin.origin).as_vec3();
    let centre = Vec2::new(e.x, e.z) + (slope * (base - ground)).clamp_length_max(SHADOW_REACH);
    let half = SHADOW_CELL * SHADOW_GRID as f32 / 2.0;
    let corner = centre - half;
    sh.grid = Vec4::new(corner.x, corner.y, SHADOW_CELL, base);
    let mut near: Vec<(f32, Vec4)> = clouds
        .iter()
        .filter(|(_, v)| v.fill > 0.0)
        .map(|(p, v)| {
            let r = (p.0 - origin.origin).as_vec3();
            // Where the sun sees it from the base height: one projection for all of them.
            let c = Vec2::new(r.x, r.z) - slope * (r.y - base);
            let dark = if v.form.is_storm() { 1.0 } else { CUMULUS_SHADE };
            (c.distance(centre), Vec4::new(c.x, c.y, v.radius * v.fill.min(1.0), dark))
        })
        .filter(|(d, c)| *d - c.z < half * std::f32::consts::SQRT_2)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let last = SHADOW_GRID as i32 - 1;
    for (i, (_, c)) in near.into_iter().take(SHADOW_CLOUDS).enumerate() {
        sh.clouds[i] = c;
        let square = |v: f32| ((v - c.z) / SHADOW_CELL).floor() as i32;
        let (x0, y0) = (square(c.x - corner.x), square(c.y - corner.y));
        let (x1, y1) = (square(c.x - corner.x + 2.0 * c.z), square(c.y - corner.y + 2.0 * c.z));
        for gy in y0.max(0)..=y1.min(last) {
            for gx in x0.max(0)..=x1.min(last) {
                let cell = &mut sh.cells[gy as usize * SHADOW_GRID + gx as usize];
                if let Some(k) = (0..4).find(|&k| cell[k] == 0.0) {
                    cell[k] = (i + 1) as f32;
                }
            }
        }
    }
    // The average shade: the share of the ground under the discs (about 0.35 of a square's
    // width across), soft edged.
    let share = |cover: f32| cover / 100.0 * std::f32::consts::PI * 0.35 * 0.35 * 0.7;
    sh.far.x = 1.0;
    sh.far.z = (share(state.cover[0]) * CUMULUS_SHADE + share(state.cover[2])).min(1.0);
    state.shadows = sh;
}

/// How much everything is darkened under a storm sky or in the rain.
fn gloomy(state: &WeatherState) -> f32 {
    let rain = state.weather.sheet_rains() as u32 as f32 * state.cover[1] / 100.0;
    STORM_DARKEN / 2.0 * state.storm_gloom().max(rain)
}

/// Storm cells are dark, and so are the shreds and heaps under an overcast.
fn darken(state: &WeatherState, kind: CloudKind) -> f32 {
    let w = &state.weather;
    match kind {
        CloudKind::Cumulonimbus => STORM_DARKEN,
        _ if w.cumulus.base_ft < w.stratus.base_ft => {
            gloomy(state).max(UNDER_DECK * overcast_share(state.cover[1]))
        }
        _ => gloomy(state),
    }
}

/// Clouds fade in and out as their layer's coverage changes.
fn fade_clouds(state: Res<WeatherState>, mut volumes: Query<&mut CloudVolume>) {
    if state.forecast.is_none() {
        return;
    }
    for (&(kind, ..), &(e, _, rank)) in &state.puffs {
        let Ok(mut v) = volumes.get_mut(e) else { continue };
        let (fill, dark) = (state.fade(kind, rank), darken(&state, kind));
        if v.fill != fill || v.darken != dark {
            v.fill = fill;
            v.darken = dark;
        }
    }
}

/// `SM89_CLOUDS=0`: no cumulus or cumulonimbus drawn (measuring their cost).
fn clouds_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("SM89_CLOUDS").map_or(true, |v| v != "0"))
}

/// Lightning colour on the clouds (`BOLT_COLOR` in palette.wgsl).
const BOLT_COLOR: Vec3 = Vec3::new(0.55, 0.58, 0.75);
/// The palette's grey cloud ramp (`CLOUD_RAMP` in palette.wgsl).
const CLOUD_RAMP: u8 = 0xE0;
/// Upper sky band (`band` in palette.wgsl): what night clouds are lit like.
const NIGHT_SKY: u8 = 0x8B;

/// The volumetric clouds' light and colours, from the same globals as the palette shader:
/// the live palette's cloud ramp (it changes with the time of day), the sun, the haze, the
/// lightning; in classic mode whole ramp colours, dithered. For measuring: `SM89_CLOUD_STEPS`
/// (march steps), `SM89_CLOUD_RELIEF=0|1` (the billows' own shade), `SM89_CLOUD_SCALE` (view
/// pixels per marched pixel).
#[allow(clippy::too_many_arguments)]
fn shade_clouds(
    palette: Res<Palette>,
    lighting: Res<crate::lighting::LightingState>,
    settings: Res<crate::settings::Settings>,
    (hud, tube): (Option<Res<crate::hud::HudState>>, Option<Res<crate::goggles::Tube>>),
    origin: Res<FloatingOrigin>,
    state: Res<WeatherState>,
    mut shading: ResMut<CloudShading>,
    mut render: ResMut<CloudRenderSettings>,
    sky: Res<crate::sky::Sky>,
    bursts: Res<crate::flashes::Bursts>,
) {
    // With the goggles' tube (goggles.rs) the clouds are shaded as the goggles see them, unseen,
    // and the composite shows them through the goggles inside the tube, in the night's light
    // round it (`CloudShading::goggles`).
    let tube = tube.is_some_and(|t| t.0);
    let nvg = hud.is_some_and(|h| h.nvg) && !tube;
    // A night without moonlight blacks the clouds out too (but for the goggles).
    let night_lit = if !sky.on { 1.0 } else { 1.0 - sky.dark };
    let lit = if nvg || tube { 1.0 } else { night_lit };
    let tint = |c: Vec3| if nvg { nvg_color(c, lighting.daylight) } else { c };
    let flash_scale = 1.0 + (0.3 - 1.0) * lighting.daylight.clamp(0.0, 1.0);
    let (mut line_a, mut line_b) = state.bolt_light(origin.origin);
    let mut line_color = BOLT_COLOR * flash_scale;
    // While no lightning uses it, a combat flash lights the clouds near it (flashes.rs).
    if line_a.w <= 0.0
        && let Some((p, i, colour, reach)) = bursts.light
    {
        let p = (p - origin.origin).as_vec3();
        (line_a, line_b) = (p.extend(i), p.extend(reach));
        line_color = tint(colour) * flash_scale;
    }
    let linear = |i: u8| {
        let c = palette.color(i).to_linear();
        Vec3::new(c.red, c.green, c.blue)
    };
    // The night palette's cloud ramp is all but black: by night the clouds are lit by the
    // moon and the sky instead, tops brighter than the sky behind them, bases darker.
    let night = 1.0 - lighting.daylight.clamp(0.0, 1.0);
    let (sun_color, warmth) = sun_lit_color(linear(CLOUD_RAMP), sky.sun.y, sky.on && !nvg);
    let sky = linear(NIGHT_SKY);
    // Moonlight is greyer than the sky.
    let sky = sky.lerp(Vec3::splat(sky.dot(Vec3::new(0.2126, 0.7152, 0.0722))), 0.5);
    let moonlit = |k: f32| (sky * (1.8 - 1.3 * k) + Vec3::splat(0.004 * (1.0 - k))) * night;
    let moonlit_top = moonlit(0.0);
    // The haze lies up to a little over the lowest cloud bases.
    let w = &state.weather;
    let base_ft = [w.cumulus, w.stratus, w.cumulonimbus]
        .iter()
        .filter(|l| l.present())
        .map(|l| l.base_ft)
        .min()
        .unwrap_or(0);
    // Under an overcast no cloud is sunlit, and the far ones fade into the shader's `storm_haze`.
    let roofed = if state.eye_ft < w.stratus.base_ft as f32 && !state.polygons {
        overcast_share(state.cover[1])
    } else {
        0.0
    };
    let lightest = (3.0 * roofed).round() as u8;
    *shading = CloudShading {
        sun_dir: lighting.sun.truncate(),
        ramp: std::array::from_fn(|i| {
            let moonlit = moonlit(i as f32 / 15.0);
            // Grey days (`whiteout` in palette.wgsl).
            let c = linear(CLOUD_RAMP + lightest.max(i as u8));
            let c = c.max(moonlit) * (1.0 - 0.3 * state.gloom) * lit;
            tint(c).extend(1.0)
        }),
        haze_distance: (state.vis_km * 1000.0).max(4000.0),
        haze_top: (base_ft as f64 * WU - origin.origin.y) as f32 + HAZE_OVER_BASE,
        flash: BOLT_COLOR * state.flash * flash_scale,
        line_a,
        line_b,
        line_color,
        // Inside a cloud everything fades into it (`whiteout` in palette.wgsl).
        fog: tint(linear(CLOUD_RAMP + 2) * lit).extend(state.whiteout),
        sun_color: tint(
            sun_color.max(moonlit_top * (1.0 + (MOONLIT_GAIN - 1.0) * smoothstep(0.7, 1.0, night)))
                * (1.0 - 0.6 * state.gloom)
                * lit,
        )
        .extend(warmth),
        goggles: if tube {
            Vec4::new(
                crate::goggles::TUBE_R,
                crate::goggles::TUBE_Y,
                lighting.daylight.clamp(0.0, 1.0),
                night_lit,
            )
        } else {
            Vec4::ZERO
        },
        // Pixelize tells the clouds it leaves as they are from the rest by it.
        alpha: if crate::palette::pixel_sharp(&settings, crate::effects::ViewPart::Sky) {
            crate::pixelize::SKY_ALPHA
        } else {
            1.0
        },
        blocks: crate::pixelize::cloud_block(&settings) as f32,
    };
    let q = settings.cloud_quality.level(settings.vr);
    let env = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u32>().ok());
    // Ultra's layered sky marches more steps at half resolution; High's as many as its hulls.
    let layered = layered_on(&settings, &state.weather.stratus);
    let (steps, scale) = if layered && settings.cloud_quality == CloudQuality::Ultra {
        (LAYERED_STEPS, LAYERED_SCALE)
    } else {
        (q.step_count, q.resolution_scale)
    };
    let want = CloudRenderSettings {
        mode: if layered { CloudMode::Layered } else { CloudMode::Hulls },
        step_count: env("SM89_CLOUD_STEPS").unwrap_or(steps),
        relief: env("SM89_CLOUD_RELIEF").map_or(q.relief, |v| v != 0),
        fine: q.fine,
        dither: !settings.modern_shading,
        resolution_scale: env("SM89_CLOUD_SCALE").unwrap_or(scale),
    };
    if *render != want {
        *render = want;
    }
}

/// How far the haze reaches over the lowest cloud bases (metres).
const HAZE_OVER_BASE: f32 = 1200.0;
/// The sunlit side over the palette's brightest cloud grey by day (up to white): the grey is
/// what whole clouds are drawn in elsewhere, their lit edges are brighter.
const SUNLIT_GAIN: f32 = 1.45;

/// The moonlit side over the night clouds' brightest grey.
const MOONLIT_GAIN: f32 = 2.5;

/// Brightest channel of the sunset colour on the clouds (`sun_lit_color`).
const WARM_MAX: f32 = 1.0;

/// The clouds' sunlit side (`CloudShading::sun_color`): the palette's sunlit cloud grey in the
/// sun's colour (`sun_colour` in palette.wgsl), its brightness kept and a little raised, from
/// warm white up high to orange as the sun sets and pink below the horizon, fading out once
/// it is well below. `h` is the sun's true elevation (sine; the light's is clamped); `on`: continuous time of day (the classic
/// palettes have no sunset). Also returns the warmth 0..1.
fn sun_lit_color(sunlit: Vec3, h: f32, on: bool) -> (Vec3, f32) {
    let day = sunlit * SUNLIT_GAIN.min(1.0 / sunlit.max_element().max(1e-3)).max(1.0);
    let w = if on { (1.0 - smoothstep(0.12, 0.45, h)) * smoothstep(-0.2, -0.11, h) } else { 0.0 };
    if w <= 0.0 {
        return (day, 0.0);
    }
    let lum = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    // Below the horizon the afterglow on the clouds' undersides turns pink.
    let low =
        Vec3::new(1.0, 0.25, 0.28).lerp(Vec3::new(1.0, 0.38, 0.06), smoothstep(-0.13, -0.06, h));
    let sun = low.lerp(Vec3::new(1.0, 0.93, 0.78), smoothstep(-0.06, 0.3, h));
    // Brightest and deepest as the sun goes down (seen from the air the horizon dips: the
    // disc meets it at about -0.06).
    let near = 1.0 - smoothstep(0.0, 0.12, (h + 0.06).abs());
    // The palette's cloud grey is already dimming for dusk then: hold a floor so the glow
    // peaks at the horizon instead of fading with it.
    let bright = lum(sunlit).max(0.22 * near);
    let warm = sun * (bright / lum(sun)) * (1.0 + 0.6 * w + 1.4 * near);
    // Past 1 the channels clip one by one and the colour washes out to white: scale it down
    // as a whole instead (a bright palette's grey times the boost is well past 1).
    let warm = warm * (WARM_MAX / warm.max_element().max(WARM_MAX));
    (day.lerp(warm, w), w)
}

/// Ultra's layered clouds: most primary march steps and view pixels per marched pixel.
const LAYERED_STEPS: u32 = 64;
const LAYERED_SCALE: u32 = 2;

/// `--gl-vr`: the headset drawn by glvr, which has only the hull march.
pub(crate) fn gl_vr() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::args().any(|a| a == "--gl-vr"))
}

/// Ultra draws every deck as layered clouds (Bevy's renderer, modern shading), High on the
/// screen a stratocumulus (the other genera keep their finer patterns there), once their noise
/// textures are made; until then, and with glvr or classic shading, as planes and sky with the
/// hull march.
pub fn layered_on(settings: &crate::settings::Settings, deck: &Layer) -> bool {
    let quality = match settings.cloud_quality {
        CloudQuality::Ultra => true,
        // (In VR two eyes would march it: not measured there.)
        CloudQuality::High | CloudQuality::Auto => {
            !settings.vr && deck.present() && deck.species == Species::Stratocumulus
        }
        _ => false,
    };
    if !quality || !settings.modern_shading || gl_vr() {
        return false;
    }
    bevy_fast_clouds::layered::noise::start();
    bevy_fast_clouds::layered::noise::ready()
}

/// The layered clouds' deck ([`layered_on`]): the stratus layer as the simulation has it.
/// The cumulus and the storms are drawn one by one. The deck's planes are hidden
/// meanwhile, and the sky leaves the deck out (`WeatherState::deck_volumetric`).
fn layered_clouds(
    settings: Res<crate::settings::Settings>,
    origin: Res<FloatingOrigin>,
    time: Res<Time>,
    mut decks: Query<&mut Visibility, With<DeckPlane>>,
    mut layered: ResMut<LayeredClouds>,
    mut state: ResMut<WeatherState>,
) {
    let on = layered_on(&settings, &state.weather.stratus) && clouds_enabled();
    state.deck_volumetric = on && state.cover[1] > 0.0;
    let want = if on { Visibility::Hidden } else { Visibility::Inherited };
    for mut v in &mut decks {
        v.set_if_neq(want);
    }
    if !on {
        layered.deck = None;
        return;
    }
    let w = state.weather;
    let l = w.stratus;
    let field = l.sheet_field();
    layered.origin = origin.origin;
    layered.deck = (state.cover[1] > 0.0).then(|| CloudDeck {
        base: (l.base_ft as f64 * WU) as f32,
        top: (l.top_ft as f64 * WU) as f32,
        threshold: state.stratus_threshold,
        seed: w.layer_seed(CloudKind::Stratus) & 0xFFFF,
        unit: (32.0 * WU) as f32,
        octaves: field.octaves,
        along: Vec2::from(field.along),
        stretch: field.stretch,
        mean_cover: state.cover[1] / 100.0,
        billows: billows(l.species),
        flakes: (l.species == Species::Altocumulus) as u32 as f32,
        cells: (l.species == Species::Stratocumulus) as u32 as f32,
    });
    layered.darken = gloomy(&state);
    // The clouds' texture drifts at a quarter of the wind (knots to m/s; east +x, north -z).
    let (e, n) = state.wind.velocity();
    let drift = layered.drift - Vec2::new(e, -n) * 0.514 * 0.25 * time.delta_secs();
    let period = bevy_fast_clouds::layered::NOISE_PERIOD as f32;
    layered.drift = Vec2::new(drift.x.rem_euclid(period), drift.y.rem_euclid(period));
}

/// How the clouds are drawn (`Settings::cloud_quality`, OPTIONS): as billboards or polygons, or
/// how finely the volumetric clouds are marched, and from High on decks with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CloudQuality {
    /// Low in VR, high on the screen.
    Auto,
    /// Camera-facing puffs instead of the volumetric clouds (weather/billboard.rs): the
    /// Android app's default.
    Billboard,
    /// Flat shaded polygons, the deck too, and no cirrus (weather/polygon.rs), as in the DOS
    /// flight simulators.
    Polygon,
    /// The Steam Frame's default.
    Low,
    Medium,
    /// A stratocumulus marched as a volume (`bevy_fast_clouds::layered`) on the screen.
    High,
    /// As High, every deck as a volume, in VR too, and in more steps.
    Ultra,
}

impl Default for CloudQuality {
    fn default() -> Self {
        if cfg!(target_os = "android") {
            CloudQuality::Billboard
        } else if crate::effects::HEAVY_EFFECTS_OFF {
            CloudQuality::Low
        } else {
            CloudQuality::Auto
        }
    }
}

/// A cloud quality's march: steps, the billows' own shade, the finest grain and view pixels per
/// marched pixel.
pub struct CloudLevel {
    pub step_count: u32,
    pub relief: bool,
    pub fine: bool,
    pub resolution_scale: u32,
}

impl CloudQuality {
    pub const ALL: [CloudQuality; 7] = [
        CloudQuality::Auto,
        CloudQuality::Billboard,
        CloudQuality::Polygon,
        CloudQuality::Low,
        CloudQuality::Medium,
        CloudQuality::High,
        CloudQuality::Ultra,
    ];

    /// `--clouds <name>`: auto, billboard, polygon, low, medium, high or ultra.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|q| q.id().strip_prefix("cloud-quality-") == Some(name))
    }

    /// Billboard puffs instead of the volumetric clouds.
    pub fn billboard(self) -> bool {
        self == CloudQuality::Billboard
    }

    /// Marched through, not billboards or polygons.
    pub fn volumetric(self) -> bool {
        !matches!(self, CloudQuality::Billboard | CloudQuality::Polygon)
    }

    fn id(self) -> &'static str {
        match self {
            CloudQuality::Auto => "cloud-quality-auto",
            CloudQuality::Billboard => "cloud-quality-billboard",
            CloudQuality::Polygon => "cloud-quality-polygon",
            CloudQuality::Low => "cloud-quality-low",
            CloudQuality::Medium => "cloud-quality-medium",
            CloudQuality::High => "cloud-quality-high",
            CloudQuality::Ultra => "cloud-quality-ultra",
        }
    }

    pub fn name(self) -> &'static str {
        stealth_i18n::t!(self.id())
    }

    pub fn facts(self) -> &'static [&'static str] {
        stealth_i18n::t_lines!(&format!("{}.facts", self.id()))
    }

    /// How the big blasts (blast_cloud.rs) are marched with it; None: drawn as puffs.
    pub fn blast_level(self, vr: bool) -> Option<bevy_fast_clouds::BlastLevel> {
        let (steps, scale, lobes, blasts, relief, fine) = match self {
            CloudQuality::Auto => {
                return (if vr { CloudQuality::Low } else { CloudQuality::High }).blast_level(vr);
            }
            CloudQuality::Billboard | CloudQuality::Polygon => return None,
            CloudQuality::Low => (14, 3, 6, 4, false, false),
            CloudQuality::Medium => (24, 2, 9, 8, true, false),
            CloudQuality::High => (40, 2, 12, 12, true, true),
            CloudQuality::Ultra => (60, 2, 12, 12, true, true),
        };
        Some(bevy_fast_clouds::BlastLevel { steps, scale, lobes, blasts, relief, fine })
    }

    /// Low (VR's default: two large eye views on a mobile GPU) marches a third of the
    /// resolution in fewer steps, without the billows' own shade; medium and high half of it.
    pub fn level(self, vr: bool) -> CloudLevel {
        match self {
            CloudQuality::Auto => {
                (if vr { CloudQuality::Low } else { CloudQuality::High }).level(vr)
            }
            CloudQuality::Low | CloudQuality::Billboard | CloudQuality::Polygon => {
                CloudLevel { step_count: 16, relief: false, fine: false, resolution_scale: 3 }
            }
            CloudQuality::Medium => {
                CloudLevel { step_count: 28, relief: true, fine: false, resolution_scale: 2 }
            }
            CloudQuality::High | CloudQuality::Ultra => {
                CloudLevel { step_count: 48, relief: true, fine: true, resolution_scale: 2 }
            }
        }
    }
}

/// `nvg` in palette.wgsl without the grain: a colour as the night vision goggles show it.
pub(crate) fn nvg_color(rgb: Vec3, daylight: f32) -> Vec3 {
    let lum = rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let gain = 14.0 + (2.5 - 14.0) * daylight.clamp(0.0, 1.0);
    let v = (1.0 - (-lum * gain).exp()).sqrt();
    let t = ((v - 0.12) / (0.95 - 0.12)).clamp(0.0, 1.0);
    let v = t * t * (3.0 - 2.0 * t);
    let c = Vec3::new(0.0, 0.04, 0.01).lerp(Vec3::new(0.3, 0.85, 0.2), v)
        + Vec3::new(0.5, 0.15, 0.4) * v * v * v;
    c.min(Vec3::ONE).powf(2.2)
}

/// Reach of a strike's light (metres from the channel).
const BOLT_REACH: f32 = 10000.0;
/// Strikes happen in storm cells this far around the viewpoint (map units).
const STRIKE_RADIUS: i32 = 45 * 64;

/// One lightning strike: its mesh and stroke timeline.
struct Strike {
    entity: Entity,
    /// Seconds since the strike began.
    age: f32,
    /// Return strokes: start time and duration (s).
    strokes: Vec<(f32, f32)>,
    /// Cloud-to-ground (with a continuing current between strokes) or in-cloud.
    ground: bool,
    /// Light of the channel (world metres) and its current intensity.
    light_a: DVec3,
    light_b: DVec3,
    light: f32,
    /// Distance to the viewpoint (m), for the far-reaching flash and the thunder.
    distance: f32,
}

impl Strike {
    fn end(&self) -> f32 {
        self.strokes.last().map_or(0.0, |&(t, d)| t + d + 0.15)
    }

    /// Brightness 0..1 at the strike's age: each return stroke flares and decays; a
    /// cloud-to-ground channel glows faintly between them.
    fn intensity(&self) -> f32 {
        let mut v: f32 = 0.0;
        for &(t, d) in &self.strokes {
            let x = self.age - t;
            if (0.0..d + 0.12).contains(&x) {
                v = v.max(if x < d { 1.0 - 0.4 * x / d } else { 0.6 * (1.0 - (x - d) / 0.12) });
            }
        }
        if self.ground && self.age < self.end() - 0.15 {
            v = v.max(0.12);
        }
        v
    }
}

/// A lightning channel from `a` to `b`: recursive midpoint displacement (the jagged
/// tortuous path) with forked side branches. Returns line segments with their widths.
fn bolt_path(
    rng: &mut Rng,
    a: Vec3,
    b: Vec3,
    ground: bool,
    out: &mut Vec<(Vec3, Vec3, f32)>,
    width: f32,
    depth: u32,
) {
    let mut pts = vec![a, b];
    let mut rough = 0.22;
    for _ in 0..7 {
        let mut next = Vec::with_capacity(pts.len() * 2);
        for w in pts.windows(2) {
            let (p, q) = (w[0], w[1]);
            let len = p.distance(q);
            let off = Vec3::new(
                rng.random() - 0.5,
                (rng.random() - 0.5) * if ground { 0.3 } else { 0.6 },
                rng.random() - 0.5,
            ) * 2.0
                * len
                * rough;
            next.push(p);
            next.push((p + q) * 0.5 + off);
        }
        next.push(*pts.last().unwrap());
        pts = next;
        rough *= 0.62;
    }
    for w in pts.windows(2) {
        out.push((w[0], w[1], width));
    }
    if depth == 0 {
        return;
    }
    // Branches fork off downwards (cloud-to-ground) or sideways (in-cloud, "spider").
    let n =
        if ground { 3 + (rng.random() * 4.0) as usize } else { 4 + (rng.random() * 5.0) as usize };
    let span = a.distance(b);
    for _ in 0..n {
        let i = (rng.random() * (pts.len() - 1) as f32 * if ground { 0.8 } else { 1.0 }) as usize;
        let start = pts[i];
        let main = (b - a).normalize_or_zero();
        let side = Vec3::new(rng.random() - 0.5, 0.0, rng.random() - 0.5).normalize_or_zero();
        let dir = if ground {
            (main * 0.7 + side * 0.6).normalize_or_zero()
        } else {
            (side + Vec3::Y * (rng.random() - 0.5) * 0.3).normalize_or_zero()
        };
        let len = span * (0.12 + 0.25 * rng.random());
        bolt_path(rng, start, start + dir * len, ground, out, width * 0.5, depth - 1);
    }
}

/// Odds against a strike in a storm cell at each simulation frame (about one a minute).
const STRIKE_ODDS: u64 = 900;

/// Storms: lightning strikes in the storm cells around the viewpoint, cloud-to-ground or
/// in-cloud, each a generated channel mesh with a few return strokes. The channel lights
/// the ground and the clouds around it, a strike's flash reaches far (weaker with distance),
/// and its thunder arrives at the speed of sound. When and how a cell strikes follows from
/// the cell and the simulation frame alone, so every player of a session sees the same
/// strikes (a coop client counts the host's frames).
#[allow(clippy::too_many_arguments)]
fn lightning(
    mut commands: Commands,
    time: Res<Time>,
    origin: Res<FloatingOrigin>,
    eyes: Eyes,
    combat: Option<Res<crate::combat::Combat>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<crate::lightning::BoltMaterial>>,
    bolt_materials: Query<&MeshMaterial3d<crate::lightning::BoltMaterial>>,
    mut thunder: MessageWriter<crate::sound::Thunder>,
    mut state: ResMut<WeatherState>,
) {
    let dt = time.delta_secs();
    state.thunder.retain_mut(|(t, distance)| {
        *t -= dt;
        if *t <= 0.0 {
            thunder.write(crate::sound::Thunder { distance: *distance });
        }
        *t > 0.0
    });
    // The running strikes.
    let test = state.test_strike;
    let mut flash: f32 = 0.0;
    let mut bolts = std::mem::take(&mut state.bolts);
    bolts.retain_mut(|b| {
        b.age = if test.is_some() { 0.01 } else { b.age + dt };
        b.light = b.intensity();
        if let Ok(m) = bolt_materials.get(b.entity)
            && let Some(mut m) = materials.get_mut(&m.0)
        {
            m.params.x = b.light;
        }
        // Far-reaching: the sky and the whole scene brighten, less for distant strikes.
        flash = flash.max(b.light * (0.05 + 0.3 / (1.0 + (b.distance / 6000.0).powi(2))));
        let done = b.age > b.end();
        if done {
            commands.entity(b.entity).try_despawn();
        }
        !done
    });
    state.bolts = bolts;
    state.flash = flash;
    let step = combat.map(|c| c.sim.step_count());
    let last = std::mem::replace(&mut state.strike_step, step);
    let w = state.weather;
    if !w.has_storms() {
        return;
    }
    let Some(eye) = eye_position(&eyes, &origin) else { return };
    let (ex, ey) = state.eye_map;
    let cells: Vec<Cloud> = w
        .clouds_near(ex, ey, STRIKE_RADIUS)
        .filter(|c| c.kind == CloudKind::Cumulonimbus)
        .collect();
    if cells.is_empty() {
        return;
    }
    let mut spawn = |state: &mut WeatherState, c: &Cloud, rng: &mut Rng, ground, centre, age| {
        let s = strike(
            &mut commands,
            &origin,
            &mut meshes,
            &mut materials,
            eye,
            c,
            rng,
            ground,
            centre,
            age,
        );
        // Thunder from the nearest part of the channel, at the speed of sound in the air
        // between (inaudible beyond ~25 km).
        let (near, alt) = nearest_on_channel(s.light_a, s.light_b, eye);
        if near < THUNDER_RANGE {
            state.thunder.push((near / speed_of_sound(alt) - age, near));
        }
        state.bolts.push(s);
    };
    if let Some(ground) = test {
        state.next_flash -= dt;
        if state.next_flash > 0.0 || !state.bolts.is_empty() {
            return;
        }
        let tf = eyes.iter().max_by_key(|(_, e)| *e).map(|(tf, _)| *tf);
        let Some(tf) = tf else { return };
        let f = tf.forward();
        let c = if ground {
            cells[0]
        } else {
            // Test in-cloud strikes: the cell most straight ahead of the view.
            let ahead = |c: &Cloud| {
                let p =
                    wu_to_bevy(c.x as f64 * 32.0, (0x8000 - c.y) as f64 * 32.0, eye.y / WU) - eye;
                (p.as_vec3().normalize_or_zero().dot(*f) * 1000.0) as i32
            };
            *cells.iter().max_by_key(|c| ahead(c)).unwrap()
        };
        // Test strikes to the ground: 8 km ahead of the view.
        let centre = ground.then(|| {
            let f = f.as_vec3().with_y(0.0).normalize_or_zero().as_dvec3();
            DVec3::new(eye.x, 0.0, eye.z) + f * 8000.0
        });
        let mut rng = Rng(w.seed | 1);
        spawn(&mut state, &c, &mut rng, ground, centre, 0.0);
        return;
    }
    // The frames since the last look (none after a jump, as on joining).
    let (Some(step), Some(last)) = (step, last) else { return };
    if step <= last || step - last > 2 * crate::combat::FS as u32 {
        return;
    }
    let seed = w.layer_seed(CloudKind::Cumulonimbus) as u64;
    for s in last + 1..=step {
        for c in &cells {
            let h = hash(
                (seed << 32 ^ (c.gx as u16 as u64) << 16 ^ c.gy as u16 as u64)
                    ^ (s as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            );
            if !h.is_multiple_of(STRIKE_ODDS) {
                continue;
            }
            debug!("lightning: frame {s}, storm cell {} {}", c.gx, c.gy);
            let mut rng = Rng((h >> 32) as u32 | 1);
            let ground = rng.random() < 0.4;
            let age = (step - s) as f32 / crate::combat::FS as f32;
            spawn(&mut state, c, &mut rng, ground, None, age);
        }
    }
}

/// Thunder is heard from strikes this close (m).
pub const THUNDER_RANGE: f32 = 25_000.0;

/// The distance (m) from `eye` to the nearest point of the channel `a`-`b`, and the mean
/// altitude (m) of the way the sound travels.
fn nearest_on_channel(a: DVec3, b: DVec3, eye: DVec3) -> (f32, f32) {
    let ab = b - a;
    let t = ((eye - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let p = a + ab * t;
    (p.distance(eye) as f32, ((p.y + eye.y) * 0.5) as f32)
}

/// Speed of sound (m/s) at `alt` metres in the standard atmosphere: 15 °C at sea level,
/// 6.5 °C colder a kilometre up to the tropopause.
fn speed_of_sound(alt: f32) -> f32 {
    let celsius = 15.0 - 6.5 * (alt.clamp(0.0, 11_000.0) / 1000.0);
    331.3 * (1.0 + celsius / 273.15).sqrt()
}

/// A strike in storm cell `c` (`centre`: on the ground there instead), its channel from
/// `rng`.
#[allow(clippy::too_many_arguments)]
fn strike(
    commands: &mut Commands,
    origin: &FloatingOrigin,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<crate::lightning::BoltMaterial>,
    eye: DVec3,
    c: &Cloud,
    rng: &mut Rng,
    ground: bool,
    centre: Option<DVec3>,
    age: f32,
) -> Strike {
    let ft_m = WU as f32;
    let centre =
        centre.unwrap_or_else(|| wu_to_bevy(c.x as f64 * 32.0, (0x8000 - c.y) as f64 * 32.0, 0.0));
    let r_m = c.r as f32 * 32.0 * ft_m;
    let at = |k: f32, alt_ft: f32, rng: &mut Rng| {
        let a = rng.random() * std::f32::consts::TAU;
        let d = r_m * k * rng.random().sqrt();
        Vec3::new(centre.x as f32 + a.cos() * d, alt_ft * ft_m, centre.z as f32 + a.sin() * d)
    };
    let base = c.base_ft as f32;
    let (a, b) = if ground {
        // From the cloud base down to the ground below it.
        let top = at(0.6, base + 1500.0 + 3000.0 * rng.random(), rng);
        let foot =
            top + Vec3::new((rng.random() - 0.5) * 3000.0, 0.0, (rng.random() - 0.5) * 3000.0);
        (top, Vec3::new(foot.x, 0.0, foot.z))
    } else {
        // Inside the cell: a long, mostly horizontal discharge.
        let h = base + (c.top_ft as f32 - base) * (0.15 + 0.4 * rng.random());
        let p = at(0.7, h, rng);
        (p, at(0.7, h + (rng.random() - 0.5) * 6000.0, rng))
    };
    let mut segs = Vec::new();
    bolt_path(rng, a, b, ground, &mut segs, if ground { 3.0 } else { 2.0 }, 2);
    let main_width = if ground { 9.0 } else { 6.0 };
    let mesh = meshes.add(crate::lightning::bolt_mesh(&segs, a, main_width));
    let material = materials.add(crate::lightning::BoltMaterial {
        params: Vec4::new(0.0, crate::lightning::MIN_HALF_ANGLE, 0.0, 0.0),
    });
    let world_a = a.as_dvec3();
    let entity = commands
        .spawn((
            CloudEntity,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            WorldPos(world_a),
            Transform::from_translation((world_a - origin.origin).as_vec3()),
            bevy::camera::visibility::NoFrustumCulling,
            bevy::light::NotShadowCaster,
        ))
        .id();
    // 1-4 return strokes (cloud-to-ground), in-cloud discharges flicker once or twice.
    let n =
        if ground { 1 + (rng.random() * 4.0) as usize } else { 1 + (rng.random() * 2.0) as usize };
    let mut t = 0.0;
    let mut strokes = Vec::new();
    for _ in 0..n {
        let d = 0.04 + 0.04 * rng.random();
        strokes.push((t, d));
        t += d + 0.05 + 0.12 * rng.random();
    }
    Strike {
        entity,
        age,
        strokes,
        ground,
        // In-cloud: the channel itself; cloud-to-ground: from the ground up to the base.
        light_a: a.as_dvec3(),
        light_b: b.as_dvec3(),
        light: 0.0,
        distance: ((a + b) * 0.5).distance(eye.as_vec3()),
    }
}

/// The desert theaters: dry air (thin mist, vapour only pulling harder).
pub fn dry_theater(id: &str) -> bool {
    matches!(id, "libya" | "persian_gulf" | "middle_east" | "desert_storm")
}

/// Ground mist: strongest (share of the view it hides far away), below this daylight, its top
/// (metres, range); the cloud shadows' darkening at full sun.
const MIST_MAX: f32 = 0.4;
const MIST_DAYLIGHT: f32 = 0.75;
const MIST_TOP: (f32, f32) = (40.0, 120.0);
/// Seconds the mist's ground takes to follow the ground under the aircraft (most of the way).
const MIST_FOLLOW: f32 = 20.0;
const CLOUD_SHADOW: f32 = 0.55;

/// Rain streaks around the eye (`WeatherState::raining`).
const DROPS: usize = 500;
/// Half size of the rain box around the eye (metres).
const RAIN_BOX: f32 = 30.0;
/// Snowflakes' fall (m/s); the colour words of rain (cloud grey) and snow (white, every flight
/// palette's 15).
const SNOW_FALL: f32 = 1.2;
const RAIN_WORD: u32 = 0xFFE4;
const SNOW_WORD: u32 = 0xFF0F;

/// Rain: streaks in a box around the eye, drawn along the wind the eye sees (falling rain
/// plus the aircraft's own speed), on the main view's layer only. The box is world aligned:
/// it is a child of the eye camera, counter-rotated. Above the freezing level (`Effects::snow`)
/// it snows: slow white flakes, streaking only with the aircraft's speed.
#[allow(clippy::too_many_arguments)]
fn rain(
    mut commands: Commands,
    time: Res<Time>,
    origin: Res<FloatingOrigin>,
    eyes: Eyes,
    eye_cams: Query<(Entity, &GlobalTransform), With<EyeCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    palette: Res<Palette>,
    mut tfs: Query<(&mut Transform, &Mesh3d, &MeshMaterial3d<PaletteMaterial>)>,
    mut state: ResMut<WeatherState>,
    settings: Res<crate::settings::Settings>,
    sky: Res<crate::sky::Sky>,
) {
    let eye = eye_position(&eyes, &origin);
    let snow = settings.effects.snow && eye.is_some_and(|p| p.y as f32 > sky.freezing_level());
    let dt = time.delta_secs().max(1e-4);
    let eye_vel = match (eye, state.prev_eye) {
        (Some(p), Some(q)) if (p - q).length() < 2000.0 => ((p - q) / dt as f64).as_vec3(),
        _ => Vec3::ZERO,
    };
    state.prev_eye = eye;
    let Ok((cam, cam_tf)) = eye_cams.single() else { return };
    if !state.raining() {
        if let Some(e) = state.rain.take() {
            commands.entity(e).try_despawn();
        }
        return;
    }
    if state.drops.is_empty() {
        let drops: Vec<Vec3> = (0..DROPS)
            .map(|_| {
                Vec3::new(state.rng.random(), state.rng.random(), state.rng.random())
                    * 2.0
                    * RAIN_BOX
                    - Vec3::splat(RAIN_BOX)
            })
            .collect();
        state.drops = drops;
    }
    // Wind relative to the eye: rain falls at 9 m/s, snow drifts down, both blown along by the
    // wind at the eye's height (and a storm's outflow).
    let fall = if snow { SNOW_FALL } else { 9.0 };
    let agl = state.eye_ft - state.mist_ground.unwrap_or(0.0) / WU as f32;
    let air = state.mean_air(agl) + Vec3::new(state.outflow.x, 0.0, -state.outflow.y);
    let wind = Vec3::new(0.0, -fall, 0.0) + air - eye_vel;
    let (streak, width) = if snow {
        (wind * 0.004 + wind.normalize_or_zero() * 0.05, 0.02)
    } else {
        (wind * 0.012 + wind.normalize_or_zero() * 0.4, 0.012)
    };
    // Snow is no light: a dark night darkens it with the ground.
    use crate::palette_material::{FLAG_LINE, FLAG_NIGHT_DIM};
    let (word, flags) =
        if snow { (SNOW_WORD, FLAG_LINE | FLAG_NIGHT_DIM) } else { (RAIN_WORD, FLAG_LINE) };
    let mut pos = Vec::with_capacity(DROPS * 4);
    for d in state.drops.iter_mut() {
        *d += wind * dt;
        *d = (*d + Vec3::splat(RAIN_BOX)).rem_euclid(Vec3::splat(2.0 * RAIN_BOX))
            - Vec3::splat(RAIN_BOX);
        let side = streak.cross(-*d).normalize_or_zero() * width * (1.0 + d.length() * 0.05);
        let (a, b) = (*d, *d - streak);
        pos.extend([a - side, a + side, b + side, b - side]);
    }
    let rot = cam_tf.compute_transform().rotation.inverse();
    match state.rain {
        Some(e) => {
            if let Ok((mut tf, mesh, material)) = tfs.get_mut(e) {
                tf.rotation = rot;
                if let Some(mut m) = meshes.get_mut(&mesh.0) {
                    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
                }
                if materials
                    .get(&material.0)
                    .is_some_and(|m| m.params.word != word || m.params.flags != flags)
                    && let Some(mut m) = materials.get_mut(&material.0)
                {
                    (m.params.word, m.params.flags) = (word, flags);
                }
            }
        }
        None => {
            // Both windings: the streaks are seen from either side.
            let indices: Vec<u32> = (0..DROPS as u32)
                .flat_map(|i| {
                    let v = i * 4;
                    [v, v + 1, v + 2, v, v + 2, v + 3, v, v + 2, v + 1, v, v + 3, v + 2]
                })
                .collect();
            let mesh = Mesh::new(
                bevy::mesh::PrimitiveTopology::TriangleList,
                bevy::asset::RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_indices(bevy::mesh::Indices::U32(indices));
            let material = materials.add(PaletteMaterial {
                params: PaletteParams { word, flags, ..default() },
                globals: palette.globals.clone(),
                ..default()
            });
            let e = commands
                .spawn((
                    CloudEntity,
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material),
                    MeshTag(mesh_tag(1, 0, true)),
                    Transform::from_rotation(rot),
                    bevy::camera::visibility::NoFrustumCulling,
                    bevy::camera::visibility::RenderLayers::layer(
                        crate::camera::MAIN_BACKGROUND_LAYER,
                    ),
                    bevy::light::NotShadowCaster,
                    ChildOf(cam),
                ))
                .id();
            state.rain = Some(e);
        }
    }
}

/// Roll and pitch rates (rad/s) of turbulence's buffeting: the wings rocked a couple of degrees
/// at the worst, the nose barely (the gusts the flight models fly through already bump it, and
/// more on top doubled the load of every bump).
pub fn buffet(t: f32, s: f32, turb: f32) -> (f32, f32) {
    let strength = turb.min(1.2);
    let wave = |a: f32, b: f32, c: f32| {
        (t * a + s).sin() * 0.6 + (t * b + 2.0 * s).sin() * 0.3 + (t * c + 3.0 * s).sin() * 0.1
    };
    (0.1 * strength * wave(1.7, 4.3, 11.0), 0.03 * strength * wave(2.3, 5.9, 13.0))
}

/// Turbulence's buffeting of the player's attitude (on top of the gusts the flight models fly
/// through, `crate::wind`): strongest inside storm cells.
fn turbulence(
    time: Res<Time>,
    state: Res<WeatherState>,
    mut q: Query<&mut crate::flight::Aircraft, With<crate::flight::Player>>,
) {
    if state.turb < 0.02 {
        return;
    }
    let dt = time.delta_secs();
    let (roll, pitch) = buffet(time.elapsed_secs(), (state.weather.seed % 97) as f32, state.turb);
    let (roll, pitch) = (roll * dt, pitch * dt);
    for mut a in &mut q {
        if a.on_ground || a.ended.is_some() {
            continue;
        }
        let o = a.orientation;
        a.orientation =
            (o * Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch)).normalize();
    }
}
