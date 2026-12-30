//! Palettes and colours.
//!
//! - Three flight palettes per theater (day, dusk, night); the live palette steps between
//!   them over the mission (one 6-bit unit per channel per step, one colour range every 16
//!   ticks).
//! - Model colour bytes map through a remap table (by detail level) to colour words; one
//!   `PaletteMaterial` per colour byte (polygons) plus one per colour byte for lines/dots.
//! - Shared shader globals: live palette, sky ring and altitude-dependent ground band offsets.

use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use serde::Deserialize;

use crate::palette_material::{
    FLAG_BACKGROUND, FLAG_LINE, FLAG_NIGHT_DIM, FLAG_WATER, Globals, PaletteMaterial,
    PaletteParams, pack16,
};
use crate::settings::{AppState, MissionSetup, Settings, SetupSet};

pub struct PalettePlugin;

impl Plugin for PalettePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<PaletteMaterial>::default())
            .init_resource::<TimeOfDay>()
            .init_resource::<Viewpoint>()
            .add_systems(OnEnter(AppState::Flight), setup_palette.in_set(SetupSet::Palette))
            .add_systems(OnEnter(AppState::Viewer), setup_palette.in_set(SetupSet::Palette))
            .init_resource::<DetailLevel>()
            .add_systems(
                Update,
                (step_time_of_day, cycle_detail).run_if(resource_exists::<Palette>),
            )
            .add_systems(
                PostUpdate,
                (
                    apply_remap_changes,
                    // After the shadow cascades are built (and shared by the headset's eyes).
                    update_globals
                        .after(crate::lighting::LightingSystems)
                        .after(bevy::light::SimulationLightSystems::UpdateLightFrusta),
                )
                    .run_if(resource_exists::<Palette>),
            )
            .add_systems(PostUpdate, (apply_msaa, crate::palette_material::sync_lighting));
    }
}

/// 6-bit VGA DAC values.
#[derive(Debug, Clone, Deserialize)]
pub struct VgaPalette {
    pub colors: Vec<[u8; 3]>,
}

impl VgaPalette {
    pub fn load(name: &str) -> VgaPalette {
        crate::asset_path::load_ron(&format!("palettes/{name}.ron"))
    }

    pub fn color(&self, i: u8) -> Color {
        let [r, g, b] = self.colors[i as usize];
        let s = |v: u8| v as f32 / 63.0;
        Color::srgb(s(r), s(g), s(b))
    }

    /// Moves every channel of colours `first..first+count` one unit towards `target`.
    fn step_towards(&mut self, target: &VgaPalette, first: usize, count: usize) {
        for i in first..(first + count).min(256) {
            for c in 0..3 {
                let (cur, tgt) = (&mut self.colors[i][c], target.colors[i][c]);
                if *cur < tgt {
                    *cur += 1;
                } else if *cur > tgt {
                    *cur -= 1;
                }
            }
        }
    }
}

/// Day/dusk/night palettes of a theater (desert theaters have their ground ramps patched).
#[derive(Debug, Clone, Deserialize)]
pub struct TheaterPalettes {
    pub day: VgaPalette,
    pub dusk: VgaPalette,
    pub night: VgaPalette,
}

/// Model colour remap table: model colour byte -> colour word.
#[derive(Debug, Clone, Deserialize)]
pub struct RemapTable {
    pub name: String,
    pub entries: Vec<u16>,
}

/// Remap tables in `remap_tables` order.
pub const REMAP_DETAIL_LOW: usize = 0;
pub const REMAP_DETAIL_HIGH: usize = 1;

/// How a model colour is drawn (`palettes/special_colours.ron`), as a colour word: the high
/// byte the fill (0xFF solid, 0xFB hidden, 0xFC checker, 0xFE / 0xFD AND / OR the ground),
/// the low byte its colour or mask.
#[derive(Debug, Clone, Copy, Deserialize)]
enum Fill {
    Solid(u8),
    Hidden(u8),
    Checker(u8),
    AndGround(u8),
    OrGround(u8),
}

impl Fill {
    fn word(self) -> u16 {
        match self {
            Fill::Solid(c) => 0xFF00 | c as u16,
            Fill::Hidden(c) => 0xFB00 | c as u16,
            Fill::Checker(c) => 0xFC00 | c as u16,
            Fill::AndGround(m) => 0xFE00 | m as u16,
            Fill::OrGround(m) => 0xFD00 | m as u16,
        }
    }
}

#[derive(Debug, Deserialize)]
struct SpecialColour {
    colour: u8,
    #[serde(default)]
    low: Option<Fill>,
    #[serde(default)]
    high: Option<Fill>,
    #[serde(default)]
    map: Option<u8>,
}

#[derive(Debug, Deserialize)]
struct SpecialColours {
    colours: Vec<SpecialColour>,
    map_shades: Vec<u8>,
    map_ramps: Vec<(u8, u8)>,
}

/// The remap tables (low detail, high detail, the maps' 16 colours) from
/// `palettes/special_colours.ron`: every other colour drawn as itself.
pub fn remap_tables() -> Vec<RemapTable> {
    let text =
        crate::asset_path::read_to_string("palettes/special_colours.ron").unwrap_or_default();
    let special: SpecialColours = match ron::from_str(&text) {
        Ok(s) => s,
        Err(e) => {
            warn!("palettes/special_colours.ron: {e}");
            SpecialColours { colours: vec![], map_shades: vec![], map_ramps: vec![] }
        }
    };
    let identity: Vec<u16> = (0..=255u16).map(|c| 0xFF00 | c).collect();
    let (mut low, mut high, mut map) = (identity.clone(), identity.clone(), identity);
    for s in &special.colours {
        let c = s.colour as usize;
        low[c] = s.low.map_or(low[c], Fill::word);
        high[c] = s.high.map_or(high[c], Fill::word);
        map[c] = s.map.map_or(map[c], |m| 0xFF00 | m as u16);
    }
    let shades = &special.map_shades;
    for &(first, last) in &special.map_ramps {
        let n = (last - first) as usize + 1;
        for k in 0..n {
            if let Some(&shade) = shades.get(k * shades.len() / n) {
                map[first as usize + k] = 0xFF00 | shade as u16;
            }
        }
    }
    [("detail_low", low), ("detail_high", high), ("map16", map)]
        .into_iter()
        .map(|(name, entries)| RemapTable { name: name.into(), entries })
        .collect()
}

#[derive(Resource)]
pub struct Palette {
    /// The live palette.
    pub active: VgaPalette,
    pub theater: TheaterPalettes,
    pub remaps: Vec<RemapTable>,
    /// Index of the active remap table (detail 3 = REMAP_DETAIL_HIGH).
    pub remap: usize,
    /// Polygon material per model colour byte.
    pub materials: Vec<Handle<PaletteMaterial>>,
    /// `materials` without the water's look, for what stands up from the ground (a blue tent or
    /// roof is no water).
    dry_materials: Vec<Handle<PaletteMaterial>>,
    /// Line/dot material per model colour byte (always solid, with haze).
    pub line_materials: Vec<Handle<PaletteMaterial>>,
    /// Polygons of several colours, each vertex with its colour word
    /// (`ATTRIBUTE_PALETTE_WORD`).
    pub per_vertex: Handle<PaletteMaterial>,
    pub background: Handle<PaletteMaterial>,
    pub background_flir: Handle<PaletteMaterial>,
    /// The background in each sky variant (`palette_material::SKY_VARIANTS`), drawn by
    /// invisible twins of the spheres so all of them stay compiled.
    pub background_twins: Vec<Handle<PaletteMaterial>>,
    pub globals: Handle<ShaderBuffer>,
}

impl Palette {
    pub fn material(&self, c: u8) -> Handle<PaletteMaterial> {
        self.materials[c as usize].clone()
    }

    /// [`Self::material`] for a face that is not part of the ground: a blue one is not water.
    pub fn dry_material(&self, c: u8) -> Handle<PaletteMaterial> {
        self.dry_materials[c as usize].clone()
    }

    /// Flags of the line material for model colour `c`: lights keep their brightness in the
    /// theater's night palette (or gain it), scenery colours fade there and get darkened with
    /// the ground on a moonless night.
    pub fn line_flags(&self, c: u8) -> u32 {
        let i = (self.word(c) & 0xFF) as usize;
        let max = |p: &VgaPalette| p.colors[i].into_iter().max().unwrap_or(0) as f32;
        let dim = max(&self.theater.night) < 0.7 * max(&self.theater.day);
        FLAG_LINE | if dim { FLAG_NIGHT_DIM } else { 0 }
    }

    pub fn line_material(&self, c: u8) -> Handle<PaletteMaterial> {
        self.line_materials[c as usize].clone()
    }

    pub fn color(&self, i: u8) -> Color {
        self.active.color(i)
    }

    pub fn word(&self, c: u8) -> u16 {
        self.remaps.get(self.remap).map_or(0xFF00 | c as u16, |t| t.entries[c as usize])
    }

    /// Flags of the polygon material for model colour `c`: water colours get their dots.
    pub fn polygon_flags(&self, c: u8) -> u32 {
        if is_water(self.word(c), &self.theater.day) { FLAG_WATER } else { 0 }
    }

    /// Lights come on when the sky gets dark (red of colour 136 < 20).
    pub fn lights_on(&self) -> bool {
        self.active.colors[136][0] < 20
    }
}

/// Whether a polygon colour word shows water (blue) over the middle of the ground gradient in
/// the day palette.
pub fn is_water(word: u16, day: &VgaPalette) -> bool {
    let lo = (word & 0xFF) as u8;
    let shown = match word >> 8 {
        0xFB => return false,
        0xFD => 0x78 | lo,
        0xFE => 0x78 & lo,
        _ => lo,
    };
    let [r, g, b] = day.colors[shown as usize].map(i32::from);
    b > r + 8 && b > g + 8
}

/// Parses a colour byte from a name containing `pal_NNN` (Blender may append `.001`).
pub fn index_from_name(name: &str) -> Option<u8> {
    let i = name.rfind("pal_")?;
    name.get(i + 4..i + 7)?.parse().ok()
}

/// [`TimeOfDay::seed`] bit: the palette starts settled (a mission starting in the middle of the
/// day or the night, not at dawn or dusk).
pub const TOD_SETTLED: u8 = 0x10;

/// Mission time of day.
#[derive(Resource)]
pub struct TimeOfDay {
    pub night_mission: bool,
    /// Per-mission seed n (0..15): the palette starts 2n steps along.
    pub seed: u8,
    pub ticks: u32,
    timer: f32,
    /// Alt-N style override: jump straight to the target palette.
    pub frozen: bool,
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self { night_mission: false, seed: 6, ticks: 0, timer: 0.0, frozen: false }
    }
}

impl TimeOfDay {
    fn start_and_target<'a>(&self, p: &'a TheaterPalettes) -> (&'a VgaPalette, &'a VgaPalette) {
        if self.night_mission { (&p.dusk, &p.night) } else { (&p.night, &p.day) }
    }

    /// The live palette at the start of the mission.
    pub fn initial(&self, p: &TheaterPalettes) -> VgaPalette {
        let (start, target) = self.start_and_target(p);
        // Settled (`TOD_SETTLED`): the day's or the night's palette from the start.
        if self.seed & TOD_SETTLED != 0 {
            return target.clone();
        }
        let mut cur = start.clone();
        for _ in 0..2 * (self.seed & 15) {
            cur.step_towards(target, 0, 256);
        }
        cur
    }
}

/// The eye position used for the sky/ground gradient (set by the camera rig).
#[derive(Resource, Default)]
pub struct Viewpoint {
    /// Altitude in world units.
    pub altitude_wu: f32,
}

pub fn load_theater_palettes(theater: &str) -> TheaterPalettes {
    crate::asset_path::load_ron(&format!("palettes/tod_{theater}.ron"))
}

fn setup_palette(
    mut commands: Commands,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    setup: Res<MissionSetup>,
    mut tod: ResMut<TimeOfDay>,
) {
    *tod = TimeOfDay { night_mission: setup.night, seed: setup.tod_seed, ..default() };
    commands.insert_resource(Palette::new(&setup.theater, &tod, &mut materials, &mut buffers));
}

impl Palette {
    /// A theater's palette and materials, the live palette as the time of day starts.
    pub fn new(
        theater: &str,
        tod: &TimeOfDay,
        materials: &mut Assets<PaletteMaterial>,
        buffers: &mut Assets<ShaderBuffer>,
    ) -> Self {
        let theater = load_theater_palettes(theater);
        let remaps = remap_tables();
        // Bound as storage, or as a uniform without storage buffers (palette_material.rs
        // `globals_bind_group!`).
        let mut globals = ShaderBuffer::from(Globals::default());
        globals.buffer_description.usage |= bevy::render::render_resource::BufferUsages::UNIFORM;
        let globals = buffers.add(globals);
        let active = tod.initial(&theater);
        let mut palette = Palette {
            active,
            theater,
            remaps,
            remap: REMAP_DETAIL_HIGH,
            materials: vec![],
            dry_materials: vec![],
            line_materials: vec![],
            per_vertex: Handle::default(),
            background: Handle::default(),
            background_flir: Handle::default(),
            background_twins: vec![],
            globals: globals.clone(),
        };
        let mk = |word: u16, flags: u32| PaletteMaterial {
            params: PaletteParams { word: word as u32, flags, ..default() },
            globals: globals.clone(),
            ..default()
        };
        palette.materials = (0..=255u8)
            .map(|c| materials.add(mk(palette.word(c), palette.polygon_flags(c))))
            .collect();
        // The same material where no detail level draws the colour as water.
        palette.dry_materials = (0..=255u8)
            .map(|c| {
                let water = [REMAP_DETAIL_LOW, REMAP_DETAIL_HIGH]
                    .iter()
                    .filter_map(|&r| palette.remaps.get(r))
                    .any(|t| is_water(t.entries[c as usize], &palette.theater.day));
                if water {
                    materials.add(mk(palette.word(c), 0))
                } else {
                    palette.materials[c as usize].clone()
                }
            })
            .collect();
        palette.line_materials = (0..=255u8)
            .map(|c| materials.add(mk(0xFF00 | (palette.word(c) & 0xFF), palette.line_flags(c))))
            .collect();
        palette.per_vertex = materials.add(PaletteMaterial {
            params: PaletteParams { word: crate::palette_material::WORD_PER_VERTEX, ..default() },
            globals: globals.clone(),
            ..default()
        });
        palette.background = materials.add(mk(0, FLAG_BACKGROUND));
        palette.background_flir =
            materials.add(mk(0, FLAG_BACKGROUND | crate::palette_material::FLAG_FLIR));
        palette.background_twins = crate::palette_material::SKY_VARIANTS
            .iter()
            .map(|_| materials.add(mk(0, FLAG_BACKGROUND)))
            .collect();
        palette
    }
}

fn step_time_of_day(
    time: Res<Time>,
    settings: Res<Settings>,
    mut tod: ResMut<TimeOfDay>,
    mut palette: ResMut<Palette>,
) {
    // Continuous time of day sets the palette from the sun (sky.rs).
    if tod.frozen || settings.continuous_time {
        return;
    }
    tod.timer += time.delta_secs();
    while tod.timer >= 1.0 {
        tod.timer -= 1.0;
        tick(&mut tod, &mut palette);
    }
}

/// One second of the classic time of day: every 16 s the live palette steps towards the target.
fn tick(tod: &mut TimeOfDay, palette: &mut Palette) {
    tod.ticks += 1;
    let t = tod.ticks;
    if t & 15 != 0 {
        return;
    }
    let target =
        if tod.night_mission { palette.theater.night.clone() } else { palette.theater.day.clone() };
    let p = &mut palette.active;
    match t & 0x30 {
        0x00 => {
            if t & 0x40 != 0 {
                p.step_towards(&target, 0x10, 0x40)
            }
        }
        0x10 => p.step_towards(&target, 0x60, 0x40),
        0x20 => p.step_towards(&target, 0xA0, 0x30),
        _ => p.step_towards(&target, 0xD0, 0x30),
    }
}

impl TimeOfDay {
    /// What a saved game keeps: the seconds run and the part of the next one.
    pub fn saved(&self) -> (u32, f32) {
        (self.ticks, self.timer)
    }

    /// A saved game's time of day: the live palette run on from the start to where it was.
    pub fn restore(&mut self, palette: &mut Palette, (ticks, timer): (u32, f32)) {
        while self.ticks < ticks {
            tick(self, palette);
        }
        self.timer = timer;
    }
}

fn apply_remap_changes(palette: Res<Palette>, mut materials: ResMut<Assets<PaletteMaterial>>) {
    if !palette.is_changed() {
        return;
    }
    for c in 0..=255u8 {
        let word = palette.word(c) as u32;
        let polygon = palette.polygon_flags(c);
        if let Some(mut m) = materials.get_mut(&palette.materials[c as usize])
            && (m.params.word != word || m.params.flags != polygon)
        {
            m.params.word = word;
            m.params.flags = polygon;
        }
        let dry = &palette.dry_materials[c as usize];
        if *dry != palette.materials[c as usize]
            && let Some(mut m) = materials.get_mut(dry)
            && m.params.word != word
        {
            m.params.word = word;
        }
        let (line, flags) = (0xFF00 | (word & 0xFF), palette.line_flags(c));
        if let Some(mut m) = materials.get_mut(&palette.line_materials[c as usize])
            && (m.params.word != line || m.params.flags != flags)
        {
            m.params.word = line;
            m.params.flags = flags;
        }
    }
}

/// `SM89_MSAA=off|2|4|8`: anti-aliasing whatever the option says (for measuring its cost).
fn msaa_override() -> Option<Msaa> {
    static MSAA: std::sync::OnceLock<Option<Msaa>> = std::sync::OnceLock::new();
    *MSAA.get_or_init(|| {
        let v = std::env::var("SM89_MSAA").ok()?;
        let m = match v.trim() {
            "off" | "0" | "1" => Msaa::Off,
            "2" => Msaa::Sample2,
            "4" => Msaa::Sample4,
            "8" => Msaa::Sample8,
            _ => {
                warn!("SM89_MSAA={v}: expected off, 2, 4 or 8");
                return None;
            }
        };
        info!("SM89_MSAA: {} samples", m.samples());
        Some(m)
    })
}

/// The cameras that take the MSAA option: the main views, the menu scenes' pod cameras and the
/// REFERENCE window's preview (its cockpits' buttons and lamps as smooth as in flight) and the
/// livery editor's.
type MsaaCameras = (
    With<Camera3d>,
    Or<(
        Without<crate::camera::OffscreenCamera>,
        With<crate::menu_scene::pod::PodCamera>,
        With<crate::reference::ReferenceCamera>,
        With<crate::livery::EditorCamera>,
    )>,
);

/// The MSAA option: 4x MSAA, 2x in VR (4x cost the Steam Frame 2 ms per frame, over its 72 Hz
/// budget). None on WebGL2, nor with the pixelize look. The menu scenes' pod cameras (their
/// screens' pictures) follow it too: with the main camera's MSAA they draw with its pipelines,
/// not a second set (each a stall the first time in the browser).
fn apply_msaa(
    settings: Res<Settings>,
    mut cams: Query<&mut Msaa, MsaaCameras>,
    added: Query<(), Added<Camera3d>>,
) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    let on = if settings.vr { Msaa::Sample2 } else { Msaa::Sample4 };
    let want =
        msaa_override().unwrap_or(if settings.msaa && !crate::WEBGL2 && !pixelized(&settings) {
            on
        } else {
            Msaa::Off
        });
    for mut m in &mut cams {
        if *m != want {
            *m = want;
        }
    }
}

/// Sky band boundaries, 320x200 screen units at f = 256.
pub(crate) const SKY_RING: [f32; 16] =
    [0., 2., 3., 4., 6., 8., 11., 15., 20., 27., 36., 48., 64., 87., 119., 164.];

/// Daylight (`LightingState::daylight`) below which the lit windows brighten towards full,
/// and the least share they show at once the lamps are on.
const CITY_DUSK: f32 = 0.4;
const CITY_DUSK_LEAST: f32 = 0.35;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_globals(
    palette: Res<Palette>,
    viewpoint: Res<Viewpoint>,
    settings: Res<Settings>,
    lighting: Res<crate::lighting::LightingState>,
    weather: Res<crate::weather::WeatherState>,
    origin: Res<crate::world::FloatingOrigin>,
    (hud, tube): (Option<Res<crate::hud::HudState>>, Option<Res<crate::goggles::Tube>>),
    mfd: Option<Res<crate::mfd::MfdState>>,
    (trackcam, wide, console, manning, unit_view, scene_flir): (
        Option<Res<crate::trackcam::TrackCamImage>>,
        Option<Res<crate::trackcam::TrackCamWide>>,
        Option<Res<crate::station::ConsoleEo>>,
        Option<Res<crate::station::Manning>>,
        Option<Res<crate::campaign::UnitView>>,
        Option<Res<crate::menu_scene::SceneFlir>>,
    ),
    images: Res<Assets<Image>>,
    time: Res<Time>,
    sky: Res<crate::sky::Sky>,
    (shadow_lights, world_cameras): (ShadowLights, WorldCameras),
    (bursts, ocean, downwash, mirrors): (
        Res<crate::flashes::Bursts>,
        Res<crate::ocean::Ocean>,
        Option<Res<crate::rotor_blur::Downwash>>,
        Query<&Camera, With<crate::water_ssr::WaterMirror>>,
    ),
    (theater, budget): (
        Option<Res<crate::world::Theater>>,
        Option<Res<crate::scenery::budget::SceneryBudget>>,
    ),
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let Some(mut buf) = buffers.get_mut(&palette.globals) else { return };
    let mut g = Globals::default();
    for i in 0..256 {
        let c = palette.active.color(i as u8).to_linear();
        g.palette[i] = Vec4::new(c.red, c.green, c.blue, 1.0);
        let c = palette.theater.day.color(i as u8).to_linear();
        g.recon_palette[i] = Vec4::new(c.red, c.green, c.blue, 1.0);
    }
    g.sky_ring = pack16(SKY_RING);
    // Ground bands: g[k] = alt/((16-k)*32) - alt/512 (integer maths).
    let alt = viewpoint.altitude_wu.max(0.0) as i32;
    let mut ground = [0f32; 16];
    for (k, v) in ground.iter_mut().enumerate().skip(1) {
        *v = (alt / ((16 - k as i32) * 32) - alt / 512) as f32;
    }
    g.ground_g = pack16(ground);
    let flir = mfd.is_some_and(|m| m.flir_on());
    g.params = Vec4::new(
        1.0,
        crate::world::WU as f32,
        flir as u32 as f32,
        settings.modern_shading as u32 as f32,
    );
    g.sun = lighting.sun;
    g.moon = lighting.moon;
    (g.shadow, g.shadow_bounds) = (lighting.shadow, lighting.shadow_bounds);
    shadow_cascades(&mut g, &shadow_lights, &world_cameras);
    g.ambient = lighting.ambient;
    g.light_info.x = lighting.lights.len() as f32;
    g.light_info.y = lighting.daylight;
    let nvg = hud.is_some_and(|h| h.nvg);
    let tube = tube.is_some_and(|t| t.0);
    // 2: with the goggles effect (halos round the lights, stronger grain); 3: only inside the
    // goggles' tube (goggles.rs), the eye's own night round it.
    g.light_info.z = match (nvg, settings.effects.nvg) {
        (false, _) => 0.0,
        (true, false) => 1.0,
        (true, true) if tube => 3.0,
        (true, true) => 2.0,
    };
    // `SM89_FLAT_SHADER=<bits>`: flat colours (measuring the fragment shader's cost): 1 all,
    // 2 the background sphere, 4 objects, 8 clouds and smoke.
    g.light_info.w =
        std::env::var("SM89_FLAT_SHADER").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)
            as f32;
    g.dots.x = if settings.vr { crate::dots::XR_ANGLE } else { 0.0 };
    g.dots.y = time.elapsed_secs_wrapped() % 3600.0;
    // The tracking camera's picture (the FLIR view): the drone command center's wide one there.
    let shown = match (console.as_ref().is_some_and(|c| c.wide), wide) {
        (true, Some(w)) => Some(w.0.clone()),
        _ => trackcam.map(|t| t.0.clone()),
    };
    if let Some(img) = shown.and_then(|h| images.get(&h)) {
        (g.dots.z, g.dots.w) = (img.width() as f32, img.height() as f32);
    }
    // The campaign's unit view in infrared: its picture (its own size) is drawn as the FLIR
    // one (the Ops screen and a console's camera are never up together).
    if unit_view.is_some_and(|v| v.infrared_on()) {
        g.params.z = 1.0;
        (g.dots.z, g.dots.w) =
            (crate::campaign::unit_view::W as f32, crate::campaign::unit_view::H as f32);
    }
    // A menu scene's console camera in FLIR (`menu_scene`).
    if let Some((w, h)) = scene_flir.and_then(|f| f.0) {
        g.params.z = 1.0;
        (g.dots.z, g.dots.w) = (w as f32, h as f32);
    }
    for (i, (p, c)) in lighting.lights.iter().enumerate() {
        g.local_lights[2 * i] = *p;
        g.local_lights[2 * i + 1] = *c;
    }
    (g.clouds, g.weather, g.noise, g.stratus) = weather.globals(origin.origin);
    (g.bolt_a, g.bolt_b) = weather.bolt_light(origin.origin);
    g.storm_haze = weather.storm_haze();
    g.cirrus = weather.cirrus(origin.origin, settings.modern_shading);
    g.high = weather.high();
    [g.deck_cells, g.deck_weights, g.deck_look, g.deck_grain] = weather.deck();
    // An air defence console's camera (Gepard, NASAMS, Patriot) shows aircraft as dots far out.
    if console.is_some() && manning.is_some_and(|m| !m.drones() && !m.gunner()) {
        g.storm_haze.w = crate::station::SPOT_RANGE;
    }
    (g.burst, g.burst_colour) = bursts.globals(origin.origin);
    let theater = theater.as_ref().map_or("", |t| t.id.as_str());
    g.atmos = weather.atmos(&settings, theater, lighting.daylight, lighting.moonlit);
    g.atmos.w -= origin.origin.y as f32;
    let sh = &weather.shadows;
    (g.shadow_grid, g.shadow_far) = (sh.grid, sh.far);
    (g.shadow_cells, g.shadow_clouds) = (sh.cells, sh.clouds);
    g.retro = view_retro(&settings);
    let period = crate::palette_material::DETAIL_PERIOD;
    g.ground_detail = Vec4::new(
        crate::palette_material::ground_detail(&settings) as u32 as f32,
        origin.origin.x.rem_euclid(period) as f32,
        origin.origin.z.rem_euclid(period) as f32,
        0.0,
    );
    (g.world_sky, g.world_ground) = if crate::palette_material::world_light(&settings) {
        (lighting.world_sky.extend(1.0), lighting.world_ground.extend(0.0))
    } else {
        (Vec4::ZERO, Vec4::ZERO)
    };
    if crate::palette_material::city_lights(&settings) {
        // The windows come on with the lamps, brightening as the dusk deepens.
        let night = (palette.lights_on() as u32 as f32)
            * ((CITY_DUSK - lighting.daylight) / CITY_DUSK).clamp(CITY_DUSK_LEAST, 1.0);
        let near = budget.as_ref().map_or(0.0, |b| b.town_radius(&settings) as f32);
        g.city = Vec4::new(night, near, 1.0, 0.0);
    } else {
        g.city = Vec4::ZERO;
    }
    // Also supplies sea level and absolute heights to the shaders when city lights are off.
    g.city_origin = origin.origin.as_vec3().extend(0.0);
    g.sea = weather.sea_globals();
    (g.ocean, g.ocean_mask, g.ocean_levels) = ocean.globals(origin.origin);
    // Taken before this frame's origin shift: moved into the shifted render space.
    g.downwash = downwash.as_ref().map_or([Vec4::ZERO; 2], |d| {
        let shift = (d.origin - origin.origin).as_vec3();
        d.slots.map(|s| if s.w > 0.0 { (s.truncate() + shift).extend(s.w) } else { s })
    });
    g.wash_vel = downwash.as_ref().map_or([Vec4::ZERO; 2], |d| d.vel);
    let on = |b: bool| b as u32 as f32;
    // The main view's size (the window's, or the scaled view's image, render_scale.rs) while
    // its water mirrors the picture (water_ssr.rs), and while it is pixelized: below 0 but for its
    // sky and clouds, which are then marked (pixelize.rs `SKY_ALPHA`).
    let main_view =
        mirrors.iter().find_map(Camera::physical_target_size).map_or(Vec2::ZERO, |s| s.as_vec2());
    let size_if = |on: bool| if on { main_view } else { Vec2::ZERO };
    let mirror = size_if(crate::water_ssr::active(&settings));
    let blocks = size_if(pixelized(&settings))
        * if pixel_sharp(&settings, crate::effects::ViewPart::Sky) { -1.0 } else { 1.0 };
    (g.retro.z, g.retro.w) = (blocks.x, blocks.y);
    g.reflections = Vec4::new(
        on(crate::palette_material::glass(&settings)),
        on(crate::palette_material::water(&settings)),
        mirror.x,
        mirror.y,
    );
    // The northern lights over the North Cape.
    if settings.effects.night_sky {
        g.sky_fx = Vec4::new((theater == "north_cape") as u32 as f32, 1.0, 1.0, 0.0);
    }
    // Specks on the open desert to judge the height by, as over water (not with the ground
    // detail, whose grain does that job).
    g.sky_fx.w = (crate::weather::dry_theater(theater)
        && !crate::palette_material::ground_detail(&settings)) as u32 as f32;
    if sky.on || sky.classic_bodies {
        // w: 2 with the continuous time of day (the shaders' `night_deep`), 1 over the classic
        // palette.
        g.sky_sun = sky.sun.extend(if sky.on { 2.0 } else { 1.0 });
        g.sky_moon = sky.moon.extend(sky.stars);
        let f = sky.star_frame;
        g.star_frame = [f.x_axis, f.y_axis, f.z_axis].map(|c| c.extend(0.0));
        // Night vision goggles see as well on a moonless night (with the tube, the shaders
        // lift the darkness inside it).
        g.sky_night = Vec4::new(if nvg && !tube { 0.0 } else { sky.dark }, sky.glow, 0.0, 0.0);
    }
    // The recon cameras see by day and night alike.
    let (rw, rh) = crate::recon::render_size();
    (g.sky_night.z, g.sky_night.w) = (rw as f32, rh as f32);
    buf.set_data(g);
}

type ShadowLights<'w, 's> = Query<
    'w,
    's,
    (&'static DirectionalLight, &'static GlobalTransform, &'static bevy::light::Cascades),
>;
type WorldCameras<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Camera),
    (With<Camera3d>, Without<crate::camera::OffscreenCamera>),
>;

/// The key light's shadow cascades as Bevy built them this frame for the camera drawing the
/// world (`Globals::shadow_cascades`): the headset's eyes share one set (xr.rs
/// `share_eye_cascades`), the offscreen cameras have none (lighting.rs). None yet: no shadows.
fn shadow_cascades(g: &mut Globals, lights: &ShadowLights, cameras: &WorldCameras) {
    let Some((light, transform, cascades)) = lights.iter().find(|(l, ..)| l.shadow_maps_enabled)
    else {
        return;
    };
    let set = cameras
        .iter()
        .filter(|(_, c)| c.is_active)
        .find_map(|(e, _)| cascades.cascades.get(&e).filter(|c| !c.is_empty()));
    let Some(set) = set else {
        g.shadow.y = 0.0;
        return;
    };
    let n = set.len().min(4);
    g.shadow.y = g.shadow.y.min(n as f32);
    // As Bevy hands them to its shaders (the normal bias for a texel's diagonal).
    g.shadow.z = light.shadow_normal_bias * std::f32::consts::SQRT_2;
    g.shadow.w = light.shadow_depth_bias;
    for (i, c) in set.iter().take(n).enumerate() {
        g.shadow_cascades[i] = c.clip_from_world;
        g.shadow_texel[i] = c.texel_size;
    }
    g.shadow_light = transform.back().extend(0.0);
}

/// `Globals::retro` of the pictures shown in the interface: VGA colours, scanlines (the pixelize
/// pass draws them instead while it is on, after its blocks). On the desktop only: a headset has
/// no scanlines, and the interface's panels in its view have the VGA colours' pass.
pub fn retro(settings: &Settings) -> Vec4 {
    if settings.vr {
        return Vec4::ZERO;
    }
    let e = &settings.effects;
    let scanlines = e.scanlines && !pixelized(settings);
    Vec4::new(e.vga as u32 as f32, scanlines as u32 as f32, 0.0, 0.0)
}

/// The main view's `retro` (and the cockpit's, `CockpitShading::retro`): neither with the VGA
/// colours, whose pass draws both (vga.rs).
pub fn view_retro(settings: &Settings) -> Vec4 {
    if settings.effects.vga { Vec4::ZERO } else { retro(settings) }
}

/// The pixelize look is on and leaves this part of the view sharp.
pub fn pixel_sharp(settings: &Settings, part: crate::effects::ViewPart) -> bool {
    pixelized(settings) && settings.effects.sharp(part)
}

/// The pixelize look is on (`Effects::pixelize`; the desktop's pass, `pixelize.rs`).
pub fn pixelized(settings: &Settings) -> bool {
    settings.effects.pixelize && !settings.vr
}

/// Detail level 0..3 and the model LOD range reduction 0..3. Alt-D first halves the models'
/// detail level ranges three times, then cycles the detail level 3 -> 2 -> 1 -> 0 (at the
/// shortest range), then back to full detail. Below 3 the colours use the simpler remap
/// table (solid terrain colours instead of gradient AND/OR overlays).
#[derive(Resource)]
pub struct DetailLevel(pub u8, pub u8);

impl Default for DetailLevel {
    fn default() -> Self {
        Self(3, 0)
    }
}

impl DetailLevel {
    /// Factor on the range of the models' detail levels.
    pub fn lod_range(&self) -> f32 {
        0.5f32.powi(self.1 as i32)
    }
}

fn cycle_detail(
    mut actions: MessageReader<crate::input::ActionEvent>,
    mut detail: ResMut<DetailLevel>,
    mut palette: ResMut<Palette>,
) {
    for crate::input::ActionEvent(a) in actions.read() {
        if *a == crate::input::Action::Detail {
            *detail = match *detail {
                DetailLevel(3, r) if r < 3 => DetailLevel(3, r + 1),
                DetailLevel(0, _) => DetailLevel(3, 0),
                DetailLevel(l, r) => DetailLevel(l - 1, r),
            };
            palette.remap = if detail.0 == 3 { REMAP_DETAIL_HIGH } else { REMAP_DETAIL_LOW };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The special colours expand to full tables: the listed colours drawn their way, the
    /// others as themselves, the shading ramps banded onto the map legend.
    #[test]
    fn remap_tables_from_the_special_colours() {
        let t = remap_tables();
        let (low, high, map) = (&t[REMAP_DETAIL_LOW], &t[REMAP_DETAIL_HIGH], &t[2]);
        assert_eq!(
            (low.name.as_str(), high.name.as_str(), map.name.as_str()),
            ("detail_low", "detail_high", "map16")
        );
        assert!(t.iter().all(|r| r.entries.len() == 256));
        assert_eq!(high.entries[57], 0xFE6F);
        assert_eq!(low.entries[57], 0xFF6C);
        assert_eq!(high.entries[50] >> 8, 0xFB);
        assert_eq!(high.entries[100], 0xFF64);
        assert_eq!(map.entries[57], 0xFF01);
        assert_eq!(map.entries[166] & 0xFF, 7);
        assert_eq!(map.entries[175] & 0xFF, 0);
        assert_eq!(map.entries[176], 0xFFB0);
    }
}
