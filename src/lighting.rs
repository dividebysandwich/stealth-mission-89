//! Optional lighting (menu "Shadows" / "Local lighting", `--shadows` / `--local-lights`).
//!
//! - Sun: from the modern-mode light vector (or the moving sun), strength from the live sky
//!   colour (off at night). It lights the 3D cockpit (StandardMaterial) and, through the shadow
//!   maps, the palette-material world (palette.wgsl `lit`), including the background's ground
//!   gradient (shadows taken on the ground plane).
//! - Moon (continuous time of day, modern shading or shadows): its light by the moon's phase
//!   and height.
//! - Two `DirectionalLight`s carry them: the key light (the brighter of the two, with the
//!   shadow maps) and the fill light (the other one, no shadows), so the moon casts the
//!   shadows at night.
//! - Local lights: `LightEmitter` entities (missile motors, flares, impact flashes, cockpit
//!   lamps) plus nearby runway/city dot lights. The nearest ones go to the world shader
//!   (`Globals.lights`) and a few become Bevy `PointLight`s so they also light the cockpit.
//!   A `Spotlight` emitter (landing lights) shines in a cone along its forward direction only
//!   and leaves the cockpit dark.

use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;

use crate::dots::DotLight;
use crate::palette::Palette;
use crate::palette_material::{
    LIGHT_LOCAL, LIGHT_MOON_KEY, LIGHT_SHADOWS, MAX_LOCAL_LIGHTS, PaletteMaterial,
};
use crate::settings::{AppState, Settings};

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        if let Some((.., size)) = shadow_tuning() {
            app.insert_resource(bevy::light::DirectionalLightShadowMap { size });
        }
        app.init_resource::<LightingState>()
            .add_systems(OnEnter(AppState::Flight), spawn_sun)
            .add_systems(OnExit(AppState::Flight), despawn_lights)
            // The scene behind the menu (menu_scene.rs) has them too.
            .add_systems(OnExit(AppState::Menu), despawn_lights)
            // Before the cascades are built (PostUpdate) so a shadow toggle applies at once.
            .add_systems(
                Update,
                (update_sun, sync_mirror_lights).run_if(crate::settings::world_shown),
            )
            // Before the light frusta and shadow visibility are worked out from the cascades.
            .add_systems(
                PostUpdate,
                no_offscreen_shadows
                    .after(bevy::light::SimulationLightSystems::UpdateDirectionalLightCascades)
                    .before(bevy::light::SimulationLightSystems::UpdateLightFrusta),
            )
            .add_systems(
                PostUpdate,
                (collect_local_lights, mirror_point_lights)
                    .chain()
                    .in_set(LightingSystems)
                    .after(TransformSystems::Propagate)
                    .run_if(crate::settings::world_shown),
            );
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LightingSystems;

/// A light source in the world (render-space position from its `GlobalTransform`).
#[derive(Component, Clone, Copy)]
pub struct LightEmitter {
    /// Linear colour times intensity (1.0 ~ doubles the brightness of a surface next to it).
    pub color: Vec3,
    /// Range in metres (light falls to zero there).
    pub range: f32,
}

/// An emitter that lights the world but not the cockpit (the own afterburner's plume, behind
/// the cockpit: it would light the panel from inside).
#[derive(Component, Clone, Copy)]
pub struct NotInCockpit;

/// An emitter that shines along its forward (-z) direction in a cone (`SPOT_INNER`/`SPOT_OUTER`
/// in palette.wgsl), not all round.
#[derive(Component, Clone, Copy)]
pub struct Spotlight;

/// A spotlight's direction for the shader, in its colour's w (0 for a point light): the unit
/// vector folded onto an octahedron, 10 bits per axis, as the whole number 1 + u + 1024 v
/// (exact in an f32).
pub fn encode_spot(dir: Vec3) -> f32 {
    let d = dir / (dir.x.abs() + dir.y.abs() + dir.z.abs()).max(1e-6);
    let mut o = Vec2::new(d.x, d.z);
    if d.y < 0.0 {
        o = (Vec2::ONE - Vec2::new(o.y, o.x).abs()) * o.signum();
    }
    let q = ((o * 0.5 + 0.5) * 1023.0).round();
    1.0 + q.x + 1024.0 * q.y
}

/// What the world shader gets this frame (copied into `Globals` by `palette::update_globals`).
#[derive(Resource, Default)]
pub struct LightingState {
    pub sun: Vec4,
    /// Direction to the moon (xyz) and its strength (w); zero but in modern shading or with
    /// shadows.
    pub moon: Vec4,
    /// `Globals::shadow` and `Globals::shadow_bounds`.
    pub shadow: Vec4,
    pub shadow_bounds: Vec4,
    pub ambient: Vec4,
    /// (position, range), (colour, 0) pairs.
    pub lights: Vec<(Vec4, Vec4)>,
    /// Per light: it lights the world only, not the cockpit (`NotInCockpit`).
    pub outside: Vec<bool>,
    /// Daylight 0 (night) .. 1 (day), from the sky colour.
    pub daylight: f32,
    /// The moon's light on the ground as a share of a full moon's high up, 0..1: none by day
    /// or under a full overcast.
    pub moonlit: f32,
    /// The cockpit's ambient light from the sky above and from the ground below, as factors
    /// of Bevy's ambient light (`GlobalAmbientLight`; their mean over the sphere is 1), linear
    /// rgb (`Effects::cockpit_sky`).
    pub cockpit_sky: Vec3,
    pub cockpit_ground: Vec3,
    /// The world's ambient light from the sky above and from the ground below, as factors of
    /// the world shader's (grey) ambient light, linear rgb (`Effects::world_light`).
    pub world_sky: Vec3,
    pub world_ground: Vec3,
}

impl LightingState {
    /// Direction to the light that casts the shadows: the sun, or the moon when it is the
    /// brighter.
    pub fn key_light(&self) -> Vec3 {
        if self.moon.w > self.sun.w { self.moon.truncate() } else { self.sun.truncate() }
    }
}

/// The directional light with the shadow maps: the sun, or the moon when it is the brighter.
#[derive(Component)]
struct KeyLight;

/// The other one of the sun and the moon (no shadows).
#[derive(Component)]
struct FillLight;

/// The light balance of modern shading and of the shadows option: the world shader's sun
/// strength (classic shaders without shadows: 0.45) and the
/// moon's in a full moon high up; shadowed flat ground as a share of the sunlit (the ambient
/// light follows the direct light on the ground, so shadows keep their depth with the sun
/// low); the cockpit's ambient light (night, day) and sun illuminance (lux).
#[derive(Clone, Copy)]
struct Balance {
    sun: f32,
    moon: f32,
    shadow: f32,
    cockpit_ambient: (f32, f32),
    cockpit_sun: f32,
}

const MODERN: Balance = Balance {
    sun: 1.1,
    moon: 0.7,
    shadow: 0.4,
    cockpit_ambient: (300.0, 550.0),
    cockpit_sun: 5000.0,
};

/// `SM89_LIGHT=sun,moon,shadow,ambient_night,ambient_day,cockpit_sun` overrides [`MODERN`]
/// (tuning).
fn modern_balance() -> Balance {
    let v: Vec<f32> = std::env::var("SM89_LIGHT")
        .ok()
        .map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_default();
    match v[..] {
        [sun, moon, shadow, an, ad, cs] => {
            Balance { sun, moon, shadow, cockpit_ambient: (an, ad), cockpit_sun: cs }
        }
        _ => MODERN,
    }
}

/// A `PointLight` mirroring one of the nearest emitters (for StandardMaterial surfaces).
#[derive(Component)]
struct MirrorLight(usize);

/// Point lights mirrored for the cockpit.
const MIRRORED: usize = 4;

/// Direction to the sun: the sim data's (unused) light vector (-36, 36, 36), as in modern mode.
pub fn sun_direction() -> Vec3 {
    Vec3::new(-36.0, 36.0, 36.0).normalize()
}

/// `SM89_SHADOW=cascades,max_m,first_m,map_size` (tuning).
fn shadow_tuning() -> Option<(usize, f32, f32, usize)> {
    let v: Vec<f32> =
        std::env::var("SM89_SHADOW").ok()?.split(',').filter_map(|x| x.parse().ok()).collect();
    match v[..] {
        [c, m, f, s] => Some((c as usize, m, f, s as usize)),
        _ => None,
    }
}

/// The sun's shadow cascades: the first one for the cockpit. VR: only one more, to 800 m
/// (each cascade is rendered once per eye; on the Steam Frame four cost about 3 ms more).
/// WebGL2: Bevy has only one, to 300 m.
fn shadow_cascades(vr: bool) -> bevy::light::CascadeShadowConfig {
    let default = if crate::WEBGL2 {
        (1, 300.0, 6.0, 2048)
    } else if vr {
        (2, 800.0, 6.0, 2048)
    } else {
        (4, 3000.0, 6.0, 2048)
    };
    let (num_cascades, maximum_distance, first_cascade_far_bound, _) =
        shadow_tuning().unwrap_or(default);
    CascadeShadowConfigBuilder {
        num_cascades,
        minimum_distance: 0.1,
        first_cascade_far_bound,
        maximum_distance,
        overlap_proportion: 0.2,
    }
    .build()
}

fn spawn_sun(mut commands: Commands, settings: Res<Settings>) {
    spawn_lights(&mut commands, &settings);
}

/// The sun and the moon's lights (and the mirrored point lights with the local lighting).
pub fn spawn_lights(commands: &mut Commands, settings: &Settings) {
    commands.spawn((
        KeyLight,
        DirectionalLight { illuminance: 0.0, shadow_maps_enabled: false, ..default() },
        Transform::IDENTITY.looking_to(-sun_direction(), Vec3::Y),
        // Detail levels picked by only one view are moved off layer 0 (models::LodShown); they
        // still cast shadows.
        bevy::camera::visibility::RenderLayers::from_layers(&[
            0,
            crate::camera::MAIN_LOD_LAYER,
            crate::camera::TRACKCAM_LOD_LAYER,
        ]),
        shadow_cascades(settings.vr),
    ));
    // WebGL2: Bevy keeps one directional light, the first sorted (the one without shadows).
    if !crate::WEBGL2 {
        commands.spawn((
            FillLight,
            DirectionalLight { illuminance: 0.0, shadow_maps_enabled: false, ..default() },
            Transform::default(),
        ));
    }
    // Only with the local lighting option: point lights put the PBR shader's clustered light
    // loop to work in every lit pixel, and on the Steam Frame (Turnip, Adreno 750) that loop
    // hangs the GPU.
    if settings.local_lights {
        spawn_mirror_lights(commands);
    }
}

fn spawn_mirror_lights(commands: &mut Commands) {
    for i in 0..MIRRORED {
        commands.spawn((
            MirrorLight(i),
            PointLight { intensity: 0.0, range: 1.0, shadow_maps_enabled: false, ..default() },
            Transform::default(),
        ));
    }
}

/// Adds or removes the mirrored point lights when the local lights option changes in flight.
fn sync_mirror_lights(
    mut commands: Commands,
    settings: Res<Settings>,
    lights: Query<Entity, With<MirrorLight>>,
) {
    if !settings.is_changed() || settings.local_lights != lights.is_empty() {
        return;
    }
    if settings.local_lights {
        spawn_mirror_lights(&mut commands);
    } else {
        for e in &lights {
            commands.entity(e).despawn();
        }
    }
}

#[allow(clippy::type_complexity)]
fn despawn_lights(
    mut commands: Commands,
    q: Query<Entity, Or<(With<KeyLight>, With<FillLight>, With<MirrorLight>)>>,
) {
    for e in &q {
        commands.entity(e).try_despawn();
    }
}

/// The offscreen cameras (targeting pod, recon photos) get no shadow cascades: Bevy would
/// render the shadow maps once more for each of them (palette.wgsl `offscreen_view` skips the
/// lookup there).
fn no_offscreen_shadows(
    mut lights: Query<&mut bevy::light::Cascades, With<KeyLight>>,
    cams: Query<Entity, With<crate::camera::OffscreenCamera>>,
) {
    for mut cascades in &mut lights {
        for cam in &cams {
            if let Some(c) = cascades.cascades.get_mut(&cam) {
                c.clear();
            }
        }
    }
}

/// Bevy light units for a lit-surface brightness of 1.0 at the default camera exposure.
pub const LUX_PER_UNIT: f32 = 2600.0;

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_sun(
    settings: Res<Settings>,
    palette: Option<Res<Palette>>,
    celestial: Res<crate::sky::Sky>,
    mut state: ResMut<LightingState>,
    mut key: Query<
        (&mut DirectionalLight, &mut Transform, &bevy::light::CascadeShadowConfig),
        (With<KeyLight>, Without<FillLight>),
    >,
    mut fill: Query<(&mut DirectionalLight, &mut Transform), With<FillLight>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    weather: Res<crate::weather::WeatherState>,
    scene: Option<Res<crate::menu_scene::MenuScene>>,
    bursts: Res<crate::flashes::Bursts>,
) {
    // The scene behind the menu always has them.
    let shadows_on = settings.shadows || scene.is_some();
    let Some(palette) = palette else { return };
    // Sky colour 0x8F (top band) as a daylight measure.
    let sky = palette.color(0x8F).to_linear();
    let lum = 0.2126 * sky.red + 0.7152 * sky.green + 0.0722 * sky.blue;
    let daylight = ((lum - 0.02) / 0.25).clamp(0.0, 1.0);
    state.daylight = daylight;
    // World shader: ambient + sun keeps sunlit faces near the classic brightness and
    // darkens shadowed ones. Under a full overcast the sun is hidden from the world (a broken
    // deck's shadows are the shader's); the cockpit is in the shade of the clouds over it.
    let shade = weather.world_shade.max(weather.whiteout);
    let cockpit_shade = weather.shade.max(weather.whiteout);
    // The balance balance, also for classic shaders with shadows (the classic one leaves
    // shadows faint, the more so with the sun low).
    let balance = (settings.modern_shading || shadows_on).then(modern_balance);
    // How far the sun is up: 0 below the horizon .. 1 a few degrees above it (without the
    // moving sun, from the sky colour).
    let sun_up = if celestial.on {
        let t = ((celestial.sun.y + 0.03) / 0.09).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else {
        (daylight * 4.0).min(1.0)
    };
    // The sun's strength follows its height, not the sky's brightness (the palette has
    // that), so a low sun still casts deep shadows.
    let strength = match balance {
        Some(b) => b.sun * sun_up,
        None => 0.45 * daylight,
    } * (1.0 - 0.85 * shade);
    // Continuous time of day: the moving sun, kept a little above the horizon for the shading.
    let dir = if celestial.on {
        let s = celestial.sun;
        Vec3::new(s.x, s.y.max(0.08), s.z).normalize()
    } else {
        sun_direction()
    };
    state.sun = dir.extend(strength);
    // Modern shading or shadows: the moon lights the night (`Sky::moonlight` fades it out as
    // it sets); a full overcast hides it altogether (a broken deck's shadows are the shader's).
    state.moonlit = match balance.filter(|_| celestial.on) {
        Some(_) => celestial.moonlight * (1.0 - daylight) * (1.0 - shade),
        None => 0.0,
    };
    let moon_strength = balance.map_or(0.0, |b| b.moon * state.moonlit);
    let m = celestial.moon.normalize_or(Vec3::Y);
    let moon_dir = Vec3::new(m.x, m.y.max(0.08), m.z).normalize();
    state.moon = moon_dir.extend(moon_strength);
    // The moon casts the shadows when it is the brighter one.
    let moon_key = moon_strength > strength;
    let flags = (shadows_on as u32 * LIGHT_SHADOWS)
        | (settings.local_lights as u32 * LIGHT_LOCAL)
        | (moon_key as u32 * LIGHT_MOON_KEY);
    state.ambient = match balance {
        // The ambient light as a share of the direct light on flat ground: shadowed ground at
        // `Balance::shadow` of the sunlit, more under an overcast; little direct light (dusk)
        // leaves little to shadow.
        Some(b) => {
            let r = b.shadow + (0.9 - b.shadow) * shade;
            let on_ground = strength * dir.y.max(0.15) + moon_strength * moon_dir.y.max(0.15);
            let a = r / (1.0 - r) * on_ground + 0.02;
            Vec4::new(a, a, a * 1.05, flags as f32)
        }
        None => {
            let l = strength + moon_strength;
            Vec4::new(1.0 - l * 0.6, 1.0 - l * 0.6, 1.0 - l * 0.55, flags as f32)
        }
    };
    // Cockpit: (direction, illuminance, colour) of the sun and the moon, the moon in the same
    // proportion to the sun as in the world shader.
    // The sun reddens as it gets low (without the moving sun: the noon colour).
    let sun_c = if celestial.on { sun_colour(celestial.sun.y) } else { SUN_NOON };
    let sun_light = (
        dir,
        match balance {
            Some(b) => b.cockpit_sun * daylight * (1.0 - 0.85 * cockpit_shade),
            // A little light at night.
            None => LUX_PER_UNIT * (0.15 + 0.85 * daylight) * daylight.max(0.05),
        },
        Color::linear_rgb(sun_c.x, sun_c.y, sun_c.z),
    );
    let moon_light = (
        moon_dir,
        balance.map_or(0.0, |b| b.cockpit_sun * moon_strength / b.sun),
        Color::linear_rgb(0.75, 0.85, 1.0),
    );
    let (k, f) = if moon_key { (moon_light, sun_light) } else { (sun_light, moon_light) };
    let shadows = shadows_on && shade < 0.5;
    let set = |light: &mut DirectionalLight,
               tf: &mut Transform,
               (dir, lux, colour): (Vec3, f32, Color)| {
        *tf = Transform::IDENTITY.looking_to(-dir, Vec3::Y);
        light.illuminance = lux;
        light.color = colour;
    };
    if let Ok((mut light, mut tf)) = fill.single_mut() {
        set(&mut light, &mut tf, f);
        light.shadow_maps_enabled = false;
    }
    state.shadow = Vec4::ZERO;
    if let Ok((mut light, mut tf, config)) = key.single_mut() {
        set(&mut light, &mut tf, k);
        light.shadow_maps_enabled = shadows;
        // Bevy sorts the directional lights without shadow maps (the fill light) first.
        if shadows {
            let n = config.bounds.len().min(4);
            // The rest of it is the cascades' (palette.rs `shadow_cascades`).
            state.shadow = Vec4::new(0.0, n as f32, 0.0, 0.0);
            let mut b = [f32::MAX; 4];
            b[..n].copy_from_slice(&config.bounds[..n]);
            state.shadow_bounds = Vec4::from_array(b);
        }
    }
    // Cockpit ambient: dim at night (the instrument lights take over), in the sky's colour
    // (warm at sunset), greyer under an overcast.
    let sky_colour = sky_ambient(&palette, cockpit_shade);
    ambient.color = Color::linear_rgb(sky_colour.x, sky_colour.y, sky_colour.z);
    (state.cockpit_sky, state.cockpit_ground) = hemisphere(sky_colour, sun_c, cockpit_shade);
    // The world's: under the world's overcast, the sky's colour in both.
    let world_colour = sky_ambient(&palette, shade);
    let world_colour = world_colour / world_colour.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(1e-4);
    let (up, down) = hemisphere(world_colour, sun_c, shade);
    (state.world_sky, state.world_ground) = (world_colour * up, world_colour * down);
    // Lightning lights the cockpit too.
    let flash = 6000.0 * weather.flash;
    ambient.brightness = match balance {
        // The night's light fades out as the sun comes up (it would soften the shadows of a
        // low sun); an overcast turns the hidden sun's light into ambient light.
        Some(b) => {
            let (night, day) = b.cockpit_ambient;
            let day = day + b.cockpit_sun / std::f32::consts::PI * 0.85 * shade * 0.7;
            night * (1.0 - sun_up) + day * daylight + flash
        }
        None => 600.0 + 800.0 * daylight + flash,
    };
    // So does a combat flash near the aircraft, in its colour (flashes.rs).
    if let Some((.., colour, _)) = bursts.light.filter(|_| bursts.cockpit > 0.0) {
        let burst = 6000.0 * bursts.cockpit * (1.0 - 0.7 * daylight.clamp(0.0, 1.0));
        let base = sky_colour * ambient.brightness;
        ambient.brightness += burst;
        let c = (base + colour * burst) / ambient.brightness.max(1e-3);
        ambient.color = Color::linear_rgb(c.x, c.y, c.z);
    }
}

/// The cockpit sun's colour high up, a few degrees up (`SUN_LOW_SIN`) and at the horizon
/// (linear): it reddens through more air.
const SUN_NOON: Vec3 = Vec3::new(1.0, 0.97, 0.9);
const SUN_LOW: Vec3 = Vec3::new(1.0, 0.8, 0.55);
const SUN_HORIZON: Vec3 = Vec3::new(1.0, 0.55, 0.3);
/// The sines of the sun's elevation where it is `SUN_LOW`'s colour (10°) and from where it is
/// the noon's (30°).
const SUN_LOW_SIN: f32 = 0.17;
const SUN_HIGH_SIN: f32 = 0.5;

/// The cockpit sun's colour at an elevation's sine.
fn sun_colour(sin_el: f32) -> Vec3 {
    if sin_el < SUN_LOW_SIN {
        SUN_HORIZON.lerp(SUN_LOW, (sin_el / SUN_LOW_SIN).clamp(0.0, 1.0))
    } else {
        let t = ((sin_el - SUN_LOW_SIN) / (SUN_HIGH_SIN - SUN_LOW_SIN)).clamp(0.0, 1.0);
        SUN_LOW.lerp(SUN_NOON, t * t * (3.0 - 2.0 * t))
    }
}

/// The cockpit's ambient light colour as it was before it took the sky's (linear): a cool
/// sky light, and what an overcast greys it towards.
const AMBIENT_BASE: Vec3 = Vec3::new(0.8, 0.85, 1.0);
const AMBIENT_GREY: Vec3 = Vec3::new(0.9, 0.9, 0.95);
/// How much of the sky's own colour the cockpit's ambient light takes.
const AMBIENT_SKY: f32 = 0.6;

/// The cockpit's ambient light colour: the sky's bands' mean (horizon to zenith) as bright
/// as `AMBIENT_BASE`, part of it, greyed by `shade` (an overcast).
fn sky_ambient(palette: &Palette, shade: f32) -> Vec3 {
    let lum = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let sum = (0x80..0x90u8)
        .map(|i| {
            let c = palette.color(i).to_linear();
            Vec3::new(c.red, c.green, c.blue)
        })
        .sum::<Vec3>();
    let target = lum(AMBIENT_BASE);
    let sky = if lum(sum) > 1e-4 { sum * (target / lum(sum)) } else { AMBIENT_BASE };
    // Not more saturated than this (a deep blue night sky).
    let sky = sky.min(Vec3::splat(1.6 * target));
    let c = AMBIENT_BASE.lerp(sky, AMBIENT_SKY).lerp(AMBIENT_GREY, shade.clamp(0.0, 1.0));
    c * (target / lum(c).max(1e-4))
}

/// The ground's light against the sky's on the cockpit, clear and under an overcast (a lit
/// cloud deck over it, the ground in its shade).
const GROUND_SHARE: (f32, f32) = (0.3, 0.6);
/// The ground's colour lit white (linear): fields, woods and towns.
const GROUND_ALBEDO: Vec3 = Vec3::new(0.8, 0.9, 0.6);

/// The sky's and the ground's light as factors of the ambient light of colour `sky` (their
/// mean 1, the ground's in its own colour, lit by the sun's colour `sun`).
fn hemisphere(sky: Vec3, sun: Vec3, shade: f32) -> (Vec3, Vec3) {
    let lum = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(1e-4);
    let g = GROUND_SHARE.0 + (GROUND_SHARE.1 - GROUND_SHARE.0) * shade.clamp(0.0, 1.0);
    let ground = GROUND_ALBEDO * sun;
    let ground = (ground / lum(ground)).lerp(Vec3::ONE, shade.clamp(0.0, 1.0));
    let sky = sky / lum(sky);
    // In 1/64 steps: a change re-uploads every cockpit material.
    let q = |v: Vec3| (v * 64.0).round() / 64.0;
    (
        q(Vec3::splat(2.0 / (1.0 + g))),
        q(ground / sky.max(Vec3::splat(0.05)) * (2.0 * g / (1.0 + g))),
    )
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn collect_local_lights(
    settings: Res<Settings>,
    palette: Option<Res<Palette>>,
    mut state: ResMut<LightingState>,
    cams: Query<&GlobalTransform, With<crate::camera::EyeCamera>>,
    emitters: Query<(
        &LightEmitter,
        &GlobalTransform,
        &InheritedVisibility,
        Has<Spotlight>,
        Has<NotInCockpit>,
    )>,
    dots: Query<
        (
            &GlobalTransform,
            &InheritedVisibility,
            &MeshMaterial3d<PaletteMaterial>,
            Option<&bevy::camera::visibility::RenderLayers>,
        ),
        With<DotLight>,
    >,
    materials: Res<Assets<PaletteMaterial>>,
    lamps: Query<(&crate::scenery::LampBatch, &GlobalTransform, &InheritedVisibility)>,
) {
    state.lights.clear();
    state.outside.clear();
    if !settings.local_lights {
        return;
    }
    let Ok(eye) = cams.single() else { return };
    let eye = eye.translation();
    let mut all: Vec<(f32, Vec4, Vec4, bool)> = Vec::new();
    for (em, tf, vis, spot, outside) in &emitters {
        if !vis.get() {
            continue;
        }
        let p = tf.translation();
        // Score: distance relative to range (bright, big lights win).
        let d = p.distance(eye);
        let w = if spot { encode_spot(*tf.forward()) } else { 0.0 };
        all.push((d / em.range, p.extend(em.range), em.color.extend(w), outside));
    }
    // Dot lights (runway, approach, city lights) within 600 m, only when they are lit.
    if let Some(palette) = palette.filter(|p| p.lights_on()) {
        let track_only =
            bevy::camera::visibility::RenderLayers::layer(crate::camera::TRACKCAM_LOD_LAYER);
        for (tf, vis, mat, layers) in &dots {
            // Skip dots of a detail level only the tracking camera draws.
            if !vis.get() || layers == Some(&track_only) {
                continue;
            }
            let p = tf.translation();
            let d = p.distance(eye);
            if d > 600.0 {
                continue;
            }
            let Some(m) = materials.get(&mat.0) else { continue };
            let c = palette.color((m.params.word & 0xFF) as u8).to_linear();
            let range = 25.0;
            let c = Vec4::new(c.red, c.green, c.blue, 0.0) * 0.8;
            all.push((d / range, p.extend(range), c, false));
        }
        // Street lamps and lit windows of the extra scenery (hidden by day).
        for (batch, tf, vis) in &lamps {
            if !vis.get() || tf.translation().distance(eye) > 600.0 + batch.radius {
                continue;
            }
            for (&l, &colour) in batch.points.iter().zip(&batch.colours) {
                let p = tf.transform_point(l);
                let d = p.distance(eye);
                if d < 600.0 {
                    let c = palette.color(colour).to_linear();
                    let colour = Vec4::new(c.red, c.green, c.blue, 0.0) * 0.8;
                    all.push((d / 25.0, p.extend(25.0), colour, false));
                }
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, p, c, outside) in all.into_iter().take(MAX_LOCAL_LIGHTS) {
        state.lights.push((p, c));
        state.outside.push(outside);
    }
}

/// The nearest emitters as Bevy point lights (so explosions and flares light the cockpit).
fn mirror_point_lights(
    settings: Res<Settings>,
    state: Res<LightingState>,
    mut q: Query<(&MirrorLight, &mut PointLight, &mut Transform, &mut GlobalTransform)>,
) {
    for (m, mut light, mut tf, mut gt) in &mut q {
        // Not the spotlights (they shine away from the cockpit), nor what lights only the world.
        let inside = !state.outside.get(m.0).copied().unwrap_or(false);
        match state.lights.get(m.0).filter(|(_, c)| settings.local_lights && c.w == 0.0 && inside) {
            Some((p, c)) => {
                tf.translation = p.truncate();
                // Set after the propagation: a frame late, the light was off by a whole
                // floating origin shift on the frame it moved.
                *gt = GlobalTransform::from(*tf);
                light.range = p.w;
                light.color = Color::linear_rgb(c.x, c.y, c.z);
                // Point light intensity in lumens for roughly the same effect as the shader.
                light.intensity = LUX_PER_UNIT
                    * 4.0
                    * std::f32::consts::PI
                    * (p.w * 0.3).powi(2)
                    * c.truncate().max_element();
            }
            None => light.intensity = 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// palette.wgsl `spot_direction`.
    fn decode_spot(w: f32) -> Vec3 {
        let k = w - 1.0;
        let v = (k / 1024.0).floor();
        let o = Vec2::new(k - v * 1024.0, v) / 1023.0 * 2.0 - 1.0;
        let mut n = Vec3::new(o.x, 1.0 - o.x.abs() - o.y.abs(), o.y);
        let t = (-n.y).max(0.0);
        n.x += if n.x >= 0.0 { -t } else { t };
        n.z += if n.z >= 0.0 { -t } else { t };
        n.normalize()
    }

    #[test]
    fn spot_directions_survive_the_packing() {
        for dir in [
            Vec3::NEG_Z,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::X,
            Vec3::new(0.0, -0.05, -1.0),
            Vec3::new(-0.3, -0.8, 0.5),
            Vec3::new(0.7, 0.1, 0.7),
        ] {
            let dir = dir.normalize();
            let w = encode_spot(dir);
            assert!(w >= 1.0 && w == w.round(), "{w}");
            assert!(decode_spot(w).dot(dir) > 0.99995, "{dir} -> {}", decode_spot(w));
        }
    }
}
