//! The analog instruments placed in the cockpits by reference: physical 3D instruments from one
//! shared library (`assets/models/instruments.glb`, built by `tools/models/build_instruments.py`
//! from `tools/models/instrument_spec.py`), each a case with its bezel round a bore, the dial face
//! at the bottom of it, needles over the face, counter drums and flags behind its windows and a
//! cover glass. The faces' picture is `assets/textures/instruments.png`
//! (`tools/models/instrument_faces.py`): its colour, and in alpha the share that glows when the
//! instrument lighting is on.
//!
//! [`model_for`] says which library model shows a dial in a cockpit; the layout JSON names it
//! (`instrument`) and the cockpit builders put an empty with that `instrument` extra where the
//! dial's face is (`tools/models/instrument_ref.py`). Spawning the cockpit, the library model's
//! parts go under that empty (`model::Spawner`); its needles, drums and flags
//! ([`InstrumentPart`]) turn and slide with the dial's value ([`animate`]). Dials without a
//! library model are still drawn on the instrument atlas.

use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::layout::{Dial, PanelStyle};
use crate::panel::PanelParams;

/// The library's file stem (`assets/models/instruments.glb`).
pub const LIBRARY: &str = "instruments";
/// The faces' picture.
const TEXTURE: &str = "textures/instruments.png";
/// Its mip levels: down to a sixteenth (a face 32 texels), the smallest a dial is seen.
const TEXTURE_MIPS: usize = 6;

/// The library model showing `dial` in `style`'s cockpit (the real instrument it carried), or
/// None: drawn on the instrument atlas.
pub fn model_for(style: PanelStyle, dial: Dial) -> Option<&'static str> {
    use PanelStyle as P;
    match (dial, style) {
        // The classic panel is a picture.
        (_, P::Classic) => None,
        // The Tornado's altimeter set in millibars.
        (Dial::Altimeter, P::Tornado | P::TornadoWso) => Some("alt_mb"),
        // The AAU-34/A counter-drum-pointer altimeter and its kin (the same face and drums).
        (Dial::Altimeter, _) => Some("alt_aau34"),
        // AN/APN-194's height indicator (the A-6E, the F-14, the F-4E's APN-155 alike).
        (Dial::RadarAlt, _) => Some("radalt_apn194"),
        _ => None,
    }
}

/// The library model in an atlas face's place, if any (`model_for`).
pub fn face_model(style: PanelStyle, face: super::displays::Face) -> Option<&'static str> {
    match face {
        super::displays::Face::Item(super::layout::Elem::Dial(d)) => model_for(style, d),
        _ => None,
    }
}

/// What a moving part of an instrument shows (its `role` extra).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The altimeter's pointer: hundreds of feet, a turn a thousand.
    Alt100,
    /// The altimeter's drums: ten thousands (0 the striped flag), thousands, hundreds.
    Alt10k,
    Alt1k,
    AltDrum100,
    /// The altimeter's standby flag.
    Stby,
    /// The radar altimeter's needle, and its OFF flag.
    RadAlt,
    Off,
}

impl Role {
    fn parse(role: &str) -> Option<Self> {
        Some(match role {
            "alt_100" => Self::Alt100,
            "alt_10k" => Self::Alt10k,
            "alt_1k" => Self::Alt1k,
            // The 100 ft drum (the pointer's role is "alt_100" on a needle).
            "alt_100_drum" => Self::AltDrum100,
            "stby" => Self::Stby,
            "radalt" => Self::RadAlt,
            "off" => Self::Off,
            _ => return None,
        })
    }

    /// A part's role from its extras (`part`, `role`).
    pub fn of(extras: &serde_json::Value) -> Option<Self> {
        let role = extras["role"].as_str()?;
        match (extras["part"].as_str()?, role) {
            ("drum", "alt_100") => Some(Self::AltDrum100),
            ("needle" | "drum" | "flag", r) => Self::parse(r),
            _ => None,
        }
    }
}

/// A needle, drum or flag of an instrument: what it shows and where it stands at rest.
#[derive(Component, Clone, Copy, Debug)]
pub struct InstrumentPart {
    pub dial: Dial,
    pub role: Role,
    pub rest: Transform,
    /// A flag's way out of sight (model metres down the face, up if negative).
    pub slide: f32,
    /// What it shows now (smoothed: the needles' and flags' movement).
    shown: f32,
}

impl InstrumentPart {
    pub fn new(dial: Dial, role: Role, rest: Transform, slide: f32) -> Self {
        Self { dial, role, rest, slide, shown: f32::NAN }
    }
}

/// The radar altimeter's scale: its needle's angle (degrees clockwise from 12 o'clock) at the
/// labelled heights (feet), linear between (`instrument_spec.py` `RADALT_SCALE`).
const RADALT_SCALE: [(f32, f32); 12] = [
    (0.0, 0.0),
    (100.0, 44.0),
    (200.0, 86.0),
    (300.0, 126.0),
    (400.0, 157.0),
    (600.0, 188.0),
    (800.0, 212.0),
    (1000.0, 231.0),
    (2000.0, 255.0),
    (3000.0, 278.0),
    (4000.0, 300.0),
    (5000.0, 322.0),
];
/// Where its needle parks under the mask: no height to show (above 5000 ft, out of its
/// attitude limits, unpowered).
const RADALT_PARK: f32 = 344.0;
/// The radar's attitude limits (degrees of pitch and roll).
const RADALT_LIMITS: (f32, f32) = (45.0, 60.0);
/// The engines' core speed (%) under which the generators are off line: the instruments'
/// flags show.
const POWER_RPM: f32 = 20.0;

/// The radar altimeter needle's angle (degrees) at a height (feet).
pub fn radalt_angle(feet: f32) -> f32 {
    let v = feet.clamp(0.0, 5000.0);
    for w in RADALT_SCALE.windows(2) {
        let ((f0, a0), (f1, a1)) = (w[0], w[1]);
        if v <= f1 {
            return a0 + (a1 - a0) * (v - f0) / (f1 - f0);
        }
    }
    RADALT_SCALE[RADALT_SCALE.len() - 1].1
}

/// A counter drum's position (digits turned from 0) showing `value` at `place` (units a
/// digit) over drums down to the `lowest` place: the lowest drum turns on with the value, a
/// higher one only while the one under it rolls from 9 to 0, carrying as a real counter's does.
pub fn drum_digits(value: f32, place: f32, lowest: f32) -> f32 {
    let v = value.max(0.0) / place;
    if place <= lowest {
        return v % 10.0;
    }
    let below = drum_digits(value, place / 10.0, lowest);
    v.floor() % 10.0 + (below - 9.0).clamp(0.0, 1.0)
}

/// What one part shows: a needle's angle (degrees clockwise), a drum's digits turned, a flag 1
/// shown .. 0 out of sight.
fn target(role: Role, feet: f32, radar: Option<f32>, powered: bool) -> f32 {
    match role {
        Role::Alt100 => (feet % 1000.0) / 1000.0 * 360.0,
        Role::AltDrum100 => drum_digits(feet, 100.0, 100.0),
        Role::Alt1k => drum_digits(feet, 1000.0, 100.0),
        Role::Alt10k => drum_digits(feet, 10000.0, 100.0),
        Role::Stby | Role::Off => (!powered) as u32 as f32,
        Role::RadAlt => match radar {
            Some(h) if powered && h <= 5000.0 => radalt_angle(h),
            _ => RADALT_PARK,
        },
    }
}

/// How fast a needle or a flag follows (1/s): a needle's mechanism lags a little.
const FOLLOW: f32 = 12.0;

/// Turns the needles and drums and slides the flags to what their dials show.
pub(super) fn animate(
    panel: PanelParams,
    time: Res<Time>,
    mut parts: Query<(&mut InstrumentPart, &mut Transform)>,
) {
    if parts.is_empty() {
        return;
    }
    let Ok(a) = panel.aircraft.single() else { return };
    let powered = panel
        .engines()
        .is_none_or(|e| e.core.iter().take(e.engines.max(1)).any(|&c| c >= POWER_RPM));
    let feet = panel.dial_value(Dial::Altimeter);
    // The radar's height within its attitude limits.
    let (_, pitch, roll) = a.euler();
    let radar = (pitch.to_degrees().abs() <= RADALT_LIMITS.0
        && roll.to_degrees().abs() <= RADALT_LIMITS.1)
        .then(|| panel.dial_value(Dial::RadarAlt));
    let k = 1.0 - (-FOLLOW * time.delta_secs()).exp();
    for (mut part, mut t) in &mut parts {
        let feet = match part.dial {
            Dial::Altimeter => feet,
            d => panel.dial_value(d),
        };
        let want = target(part.role, feet, radar, powered);
        let shown = match part.role {
            // The drums and the altimeter's pointer are geared to the capsule: as they are.
            Role::Alt100 | Role::AltDrum100 | Role::Alt1k | Role::Alt10k => want,
            _ if part.shown.is_nan() => want,
            _ => part.shown + (want - part.shown) * k,
        };
        if shown == part.shown {
            continue;
        }
        part.shown = shown;
        let rest = part.rest;
        // (glTF frame: the face towards +Z, up +Y; a drum turns about +X.)
        *t = match part.role {
            Role::Alt100 | Role::RadAlt => {
                rest.with_rotation(rest.rotation * Quat::from_rotation_z(-shown.to_radians()))
            }
            Role::AltDrum100 | Role::Alt1k | Role::Alt10k => rest
                .with_rotation(rest.rotation * Quat::from_rotation_x(-(shown * 36.0).to_radians())),
            Role::Stby | Role::Off => {
                rest.with_translation(rest.translation - Vec3::Y * part.slide * (1.0 - shown))
            }
        };
    }
}

/// The faces' picture: as loaded (`source`), and as drawn: the colour with its mipmaps (`base`)
/// and what glows of it (`glow`, the colour times its alpha), made once it has loaded.
#[derive(Resource)]
pub struct InstrumentTexture {
    source: Option<Handle<Image>>,
    pub base: Handle<Image>,
    pub glow: Handle<Image>,
}

impl InstrumentTexture {
    pub fn load(server: &AssetServer, images: &mut Assets<Image>) -> Self {
        let blank = |images: &mut Assets<Image>| {
            images.add(Image::new_fill(
                bevy::render::render_resource::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                bevy::render::render_resource::TextureDimension::D2,
                &[0, 0, 0, 255],
                TextureFormat::Rgba8UnormSrgb,
                bevy::asset::RenderAssetUsages::default(),
            ))
        };
        Self { source: Some(server.load(TEXTURE)), base: blank(images), glow: blank(images) }
    }
}

/// Once the faces' picture has loaded: its mipmapped colour and glow.
pub(super) fn prepare_texture(
    mut tex: ResMut<InstrumentTexture>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(source) = tex.source.as_ref() else { return };
    let Some(image) = images.get(source) else { return };
    let (w, h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_ref().filter(|d| d.len() == w * h * 4) else {
        warn!("instruments: {TEXTURE} is not 8-bit RGBA");
        tex.source = None;
        return;
    };
    let mut colour = data.clone();
    let mut glow = data.clone();
    let pixels = colour.as_chunks_mut::<4>().0.iter_mut().zip(glow.as_chunks_mut::<4>().0);
    for (c, g) in pixels {
        let a = c[3] as u32;
        for v in &mut g[..3] {
            *v = ((*v as u32 * a + 127) / 255) as u8;
        }
        c[3] = 255;
        g[3] = 255;
    }
    let base = mipmapped(&image.clone(), colour, w, h);
    let glow = mipmapped(image, glow, w, h);
    let (b, g) = (tex.base.clone(), tex.glow.clone());
    let _ = images.insert(&b, base);
    let _ = images.insert(&g, glow);
    tex.source = None;
}

/// `like` with `data` as its first level and the mip levels after it, sampled trilinear and
/// anisotropic.
fn mipmapped(like: &Image, data: Vec<u8>, w: usize, h: usize) -> Image {
    let levels = crate::canvas::mip_sizes(w, h, TEXTURE_MIPS);
    let mut all = data;
    all.resize(levels.iter().map(|(w, h)| w * h * 4).sum(), 0);
    crate::canvas::build_mips(&mut all, w, h, levels.len());
    let mut image = like.clone();
    image.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.data = Some(all);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        anisotropy_clamp: 16,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// The instruments' ink's glow at full night: their thinner strokes than the atlas dials'
/// read as bright as those.
const INK_GLOW: f32 = 1.4;

/// The instruments' glow at night: their ink in the night lighting's colour, as bright as the
/// atlas dials' (`displays::backlight_table`), fading in with the flood light.
pub(super) fn instrument_light(
    share: Res<super::NightShare>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    mats: Res<super::CockpitMaterials>,
    mut materials: ResMut<Assets<super::shading::CockpitMaterial>>,
) {
    let glow = match super::night_light(&settings, manning.as_deref()) {
        Some(l) if share.night > 0.0 => l.ink() * (share.night * INK_GLOW),
        _ => LinearRgba::BLACK,
    };
    if materials.get(&mats.inst_face).is_some_and(|m| m.base.emissive != glow)
        && let Some(mut m) = materials.get_mut(&mats.inst_face)
    {
        m.base.emissive = glow;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn altimeter_drums_and_pointer() {
        // 12,345 ft: 1 / 2 / 3.45 on the drums, the pointer at 345/1000 of a turn.
        assert!((target(Role::Alt100, 12345.0, None, true) - 124.2).abs() < 0.01);
        assert!((drum_digits(12345.0, 100.0, 100.0) - 3.45).abs() < 1e-3);
        assert_eq!(drum_digits(12345.0, 1000.0, 100.0), 2.0);
        assert_eq!(drum_digits(12345.0, 10000.0, 100.0), 1.0);
        // 9,950 ft: the thousands drum half way from 9 to 0, the ten thousands from the striped
        // flag to 1.
        assert!((drum_digits(9950.0, 1000.0, 100.0) - 9.5).abs() < 1e-3);
        assert!((drum_digits(9950.0, 10000.0, 100.0) - 0.5).abs() < 1e-3);
        // Below 10,000 ft the ten thousands drum shows the flag (its cell 0).
        assert_eq!(drum_digits(8000.0, 10000.0, 100.0), 0.0);
        assert_eq!(drum_digits(10000.0, 10000.0, 100.0), 1.0);
    }

    #[test]
    fn radar_altimeter_scale() {
        assert_eq!(radalt_angle(0.0), 0.0);
        assert_eq!(radalt_angle(150.0), 65.0);
        assert_eq!(radalt_angle(5000.0), 322.0);
        assert_eq!(radalt_angle(9000.0), 322.0);
        assert_eq!(target(Role::RadAlt, 0.0, Some(8000.0), true), RADALT_PARK);
        assert_eq!(target(Role::RadAlt, 0.0, None, true), RADALT_PARK);
        assert_eq!(target(Role::RadAlt, 0.0, Some(300.0), false), RADALT_PARK);
    }

    #[test]
    fn flags_show_unpowered() {
        assert_eq!(target(Role::Stby, 0.0, None, false), 1.0);
        assert_eq!(target(Role::Off, 0.0, None, true), 0.0);
    }

    /// The JSON part of a .glb file.
    fn gltf_json(path: &std::path::Path) -> serde_json::Value {
        let d = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let len = u32::from_le_bytes(d[12..16].try_into().unwrap()) as usize;
        serde_json::from_slice(&d[20..20 + len]).unwrap()
    }

    /// Every instrument a cockpit's layout names is placed in its model, every one the models
    /// place is in the library, and every moving part there has a role the game knows.
    #[test]
    fn cockpits_place_library_instruments() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let lib = gltf_json(&root.join(format!("assets/models/{LIBRARY}.glb")));
        let nodes = lib["nodes"].as_array().unwrap();
        let models: Vec<&str> = nodes
            .iter()
            .filter(|n| n["extras"]["instrument_model"].is_string())
            .map(|n| n["name"].as_str().unwrap())
            .collect();
        for n in nodes.iter().filter(|n| n["extras"]["part"].is_string()) {
            assert!(Role::of(&n["extras"]).is_some(), "{}: no role {}", n["name"], n["extras"]);
        }
        let mut placed = 0;
        for entry in std::fs::read_dir(root.join("assets-src/blend")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let Some(stem) = name.strip_suffix("_layout.json") else { continue };
            let layout: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let mut wanted: Vec<String> = layout["faces"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|f| f["instrument"].as_str().map(|m| format!("{}={m}", f["key"])))
                .collect();
            let model = gltf_json(&root.join(format!("assets/models/{stem}.glb")));
            let mut found: Vec<String> = model["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|n| {
                    let m = n["extras"]["instrument"].as_str()?;
                    assert!(models.contains(&m), "{stem}: {m} is not in the library");
                    Some(format!("{}={m}", n["extras"]["atlas_face"]))
                })
                .collect();
            wanted.sort();
            found.sort();
            assert_eq!(wanted, found, "{stem}: rebuild it (tools/models/instrument_ref.py)");
            placed += found.len();
        }
        assert!(placed > 0);
    }

    /// The scale matches the face's (tools/models/instrument_spec.py).
    #[test]
    fn scale_matches_the_spec() {
        let spec = std::fs::read_to_string(format!(
            "{}/tools/models/instrument_spec.py",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let flat: String = spec.split_whitespace().collect();
        for (ft, deg) in RADALT_SCALE {
            assert!(flat.contains(&format!("({},{:.1})", ft as i32, deg)), "{ft} ft at {deg}");
        }
        assert!(flat.contains(&format!("RADALT_PARK={RADALT_PARK:.1}")));
    }
}
