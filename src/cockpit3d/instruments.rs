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
        // Airspeed: the helicopters' 0-200 knots, the A-10's and the transports' plain one, the
        // fighters' airspeed / Mach indicator.
        (
            Dial::Airspeed,
            P::Ah1z
            | P::Ah64
            | P::Ah64Cpg
            | P::Ch47
            | P::Mh60r
            | P::Oh58
            | P::Oh58Cpg
            | P::Rah66
            | P::Rah66Cpg,
        ) => Some("asi_heli"),
        (Dial::Airspeed, P::A10 | P::C5 | P::C130) => Some("asi_kts"),
        (Dial::Airspeed | Dial::Mach, _) => Some("asi_mach"),
        (Dial::Climb, _) => Some("vvi"),
        (Dial::AoaUnits, _) => Some("aoa_units"),
        (Dial::GMeter, _) => Some("g_meter"),
        (Dial::Clock, _) => Some("clock"),
        (Dial::TurnSlip, _) => Some("turn_slip"),
        // The engine and fuel instruments.
        (Dial::Rpm | Dial::EngRpm(_), _) => Some("eng_rpm"),
        (Dial::Ftit | Dial::EngTbt(_) | Dial::EngEgt(_), _) => Some("eng_temp"),
        (Dial::Oil, _) => Some("oil_press"),
        (Dial::Nozzle | Dial::EngNozzle(_), _) => Some("nozzle"),
        (Dial::EngFlow(_), _) => Some("fuel_flow"),
        (Dial::NozzleAngle, _) => Some("nozzle_angle"),
        (Dial::Fuel, _) => Some("fuel_qty"),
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
    /// The radar altimeter's needle (parked under its mask without a height), and its OFF flag.
    RadAlt,
    Off,
    /// A needle on its scale: the dial's value (`PanelParams::dial_value`), its second value
    /// (`dial_aux`: the slip ball), the most and least it has shown (the G meter's memory
    /// pointers).
    Value,
    Aux,
    Max,
    Min,
    /// The clock's hands.
    Hours,
    Minutes,
    Seconds,
    /// The airspeed / Mach indicator's Mach card: the speed of sound (knots) on its scale.
    Sound,
    /// A counter drum showing the dial's value at its `place` (the fuel total's).
    Drum,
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
            "value" => Self::Value,
            "aux" => Self::Aux,
            "max" => Self::Max,
            "min" => Self::Min,
            "hours" => Self::Hours,
            "minutes" => Self::Minutes,
            "seconds" => Self::Seconds,
            "sound" => Self::Sound,
            _ => return None,
        })
    }

    /// A part's role from its extras (`part`, `role`).
    pub fn of(extras: &serde_json::Value) -> Option<Self> {
        let role = extras["role"].as_str()?;
        match (extras["part"].as_str()?, role) {
            ("drum", "alt_100") => Some(Self::AltDrum100),
            ("drum", "value") => Some(Self::Drum),
            ("needle" | "drum" | "flag", r) => Self::parse(r),
            _ => None,
        }
    }

    /// Follows what it shows at once: geared to the altitude's capsule (the altimeter's
    /// pointer and drums), or a clock (its hands step round past 12).
    fn direct(self) -> bool {
        matches!(
            self,
            Self::Alt100
                | Self::AltDrum100
                | Self::Alt1k
                | Self::Alt10k
                | Self::Hours
                | Self::Minutes
                | Self::Seconds
                | Self::Drum
        )
    }
}

/// A needle's scale: its angle (degrees clockwise from 12 o'clock) at values, linear between,
/// held at its ends (the `scale` extra, from `tools/models/instrument_spec.py`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scale(Vec<(f32, f32)>);

impl Scale {
    /// From a flat list v0, a0, v1, a1, ... (None if there is none).
    pub fn of(extra: &serde_json::Value) -> Option<Self> {
        let flat: Vec<f32> =
            extra.as_array()?.iter().filter_map(|v| v.as_f64()).map(|v| v as f32).collect();
        let pairs: Vec<(f32, f32)> = flat.as_chunks::<2>().0.iter().map(|&[v, a]| (v, a)).collect();
        (pairs.len() >= 2).then_some(Self(pairs))
    }

    pub fn angle(&self, v: f32) -> f32 {
        let t = &self.0;
        if v <= t[0].0 {
            return t[0].1;
        }
        for w in t.windows(2) {
            let ((v0, a0), (v1, a1)) = (w[0], w[1]);
            if v <= v1 {
                return a0 + (a1 - a0) * (v - v0) / (v1 - v0).max(1e-6);
            }
        }
        t[t.len() - 1].1
    }

    /// The highest value it shows (its last mark).
    pub fn top(&self) -> f32 {
        self.0[self.0.len() - 1].0
    }
}

/// A needle, drum or flag of an instrument: what it shows and where it stands at rest.
#[derive(Component, Clone, Debug)]
pub struct InstrumentPart {
    pub dial: Dial,
    pub role: Role,
    pub rest: Transform,
    /// A flag's way out of sight (model metres down the face, up if negative).
    pub slide: f32,
    /// A needle's scale, and where it parks without a reading (the radar altimeter's).
    pub scale: Option<Scale>,
    pub park: f32,
    /// What a needle reads of its value: value / `divide`, modulo `modulo` (a vernier's;
    /// 0: none); a counter drum's place and its counter's lowest.
    pub divide: f32,
    pub modulo: f32,
    pub place: f32,
    pub lowest: f32,
    /// What it shows now (smoothed: the needles' and flags' movement); the most / least the
    /// value has been (the memory pointers').
    shown: f32,
    extreme: f32,
}

impl InstrumentPart {
    /// A part from its model extras (`slide`, `scale`, `park`).
    pub fn new(dial: Dial, role: Role, rest: Transform, extras: &serde_json::Value) -> Self {
        Self {
            dial,
            role,
            rest,
            slide: extras["slide"].as_f64().unwrap_or(0.0) as f32,
            scale: Scale::of(&extras["scale"]),
            park: extras["park"].as_f64().unwrap_or(0.0) as f32,
            divide: extras["divide"].as_f64().unwrap_or(1.0) as f32,
            modulo: extras["modulo"].as_f64().unwrap_or(0.0) as f32,
            place: extras["place"].as_f64().unwrap_or(1.0) as f32,
            lowest: extras["lowest"].as_f64().unwrap_or(1.0) as f32,
            shown: f32::NAN,
            extreme: f32::NAN,
        }
    }
}

/// The radar's attitude limits (degrees of pitch and roll).
const RADALT_LIMITS: (f32, f32) = (45.0, 60.0);
/// The engines' core speed (%) under which the generators are off line: the instruments'
/// flags show.
const POWER_RPM: f32 = 20.0;
/// A G meter's memory pointers at the start (set to 1 g).
const G_SET: f32 = 1.0;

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

/// What the flight gives the instruments this frame.
#[derive(Clone, Copy, Default)]
struct Readings {
    feet: f32,
    /// The radar altimeter's height, None out of its attitude limits.
    radar: Option<f32>,
    powered: bool,
    /// The speed of sound (knots).
    sound: f32,
}

/// What one part shows: a needle's angle (degrees clockwise), a drum's digits turned, a flag 1
/// shown .. 0 out of sight. `value` / `aux` are its dial's.
fn target(part: &mut InstrumentPart, r: Readings, value: f32, aux: f32) -> f32 {
    let on_scale = |part: &InstrumentPart, v: f32| part.scale.as_ref().map_or(0.0, |s| s.angle(v));
    match part.role {
        Role::Alt100 => (r.feet % 1000.0) / 1000.0 * 360.0,
        Role::AltDrum100 => drum_digits(r.feet, 100.0, 100.0),
        Role::Alt1k => drum_digits(r.feet, 1000.0, 100.0),
        Role::Alt10k => drum_digits(r.feet, 10000.0, 100.0),
        Role::Stby | Role::Off => (!r.powered) as u32 as f32,
        Role::RadAlt => match (r.radar, &part.scale) {
            (Some(h), Some(s)) if r.powered && h <= s.top() => s.angle(h),
            _ => part.park,
        },
        Role::Value | Role::Aux => {
            let v = if part.role == Role::Value { value } else { aux } / part.divide;
            on_scale(part, if part.modulo > 0.0 { v.rem_euclid(part.modulo) } else { v })
        }
        Role::Drum => drum_digits(value, part.place, part.lowest),
        Role::Max | Role::Min => {
            let e = if part.extreme.is_nan() { G_SET } else { part.extreme };
            part.extreme = if part.role == Role::Max { e.max(value) } else { e.min(value) };
            on_scale(part, part.extreme)
        }
        Role::Hours => on_scale(part, (value % 43200.0) / 3600.0),
        Role::Minutes => on_scale(part, (value % 3600.0) / 60.0),
        Role::Seconds => on_scale(part, value % 60.0),
        Role::Sound => on_scale(part, r.sound),
    }
}

/// How fast a needle or a flag follows (1/s): a needle's mechanism lags a little.
const FOLLOW: f32 = 12.0;

/// Turns the needles, drums and cards and slides the flags to what their dials show.
pub(super) fn animate(
    panel: PanelParams,
    time: Res<Time>,
    mut parts: Query<(&mut InstrumentPart, &mut Transform)>,
) {
    if parts.is_empty() {
        return;
    }
    let Ok(a) = panel.aircraft.single() else { return };
    let (_, pitch, roll) = a.euler();
    let r = Readings {
        feet: panel.dial_value(Dial::Altimeter),
        // The radar's height within its attitude limits.
        radar: (pitch.to_degrees().abs() <= RADALT_LIMITS.0
            && roll.to_degrees().abs() <= RADALT_LIMITS.1)
            .then(|| panel.dial_value(Dial::RadarAlt)),
        powered: panel
            .engines()
            .is_none_or(|e| e.core.iter().take(e.engines.max(1)).any(|&c| c >= POWER_RPM)),
        sound: crate::hud::speed_of_sound(a.altitude).1 / KNOT_FT_S,
    };
    let k = 1.0 - (-FOLLOW * time.delta_secs()).exp();
    for (mut part, mut t) in &mut parts {
        let (value, aux) = match part.role {
            Role::Value
            | Role::Max
            | Role::Min
            | Role::Hours
            | Role::Minutes
            | Role::Seconds
            | Role::Drum => (panel.dial_value(part.dial), 0.0),
            Role::Aux => (0.0, panel.dial_aux(part.dial)),
            _ => (0.0, 0.0),
        };
        let want = target(&mut part, r, value, aux);
        // (A vernier wraps round: as it is.)
        let shown = if part.role.direct() || part.modulo > 0.0 || part.shown.is_nan() {
            want
        } else {
            part.shown + (want - part.shown) * k
        };
        if shown == part.shown {
            continue;
        }
        part.shown = shown;
        let rest = part.rest;
        // (glTF frame: the face towards +Z, up +Y; a drum turns about +X.)
        *t = match part.role {
            Role::AltDrum100 | Role::Alt1k | Role::Alt10k | Role::Drum => rest
                .with_rotation(rest.rotation * Quat::from_rotation_x(-(shown * 36.0).to_radians())),
            Role::Stby | Role::Off => {
                rest.with_translation(rest.translation - Vec3::Y * part.slide * (1.0 - shown))
            }
            _ => rest.with_rotation(rest.rotation * Quat::from_rotation_z(-shown.to_radians())),
        };
    }
}

/// Feet a second in a knot.
const KNOT_FT_S: f32 = 1.6878;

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

    fn part(role: Role, scale: &[(f32, f32)], park: f32) -> InstrumentPart {
        let flat: Vec<f32> = scale.iter().flat_map(|&(v, a)| [v, a]).collect();
        let extras = serde_json::json!({"scale": flat, "park": park});
        InstrumentPart::new(Dial::Altimeter, role, Transform::IDENTITY, &extras)
    }

    fn readings(feet: f32, radar: Option<f32>, powered: bool) -> Readings {
        Readings { feet, radar, powered, sound: 661.0 }
    }

    #[test]
    fn altimeter_drums_and_pointer() {
        // 12,345 ft: 1 / 2 / 3.45 on the drums, the pointer at 345/1000 of a turn.
        let mut p = part(Role::Alt100, &[], 0.0);
        assert!((target(&mut p, readings(12345.0, None, true), 0.0, 0.0) - 124.2).abs() < 0.01);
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
    fn radar_altimeter_parks_without_a_height() {
        let scale = [(0.0, 0.0), (100.0, 44.0), (200.0, 86.0), (5000.0, 322.0)];
        let mut p = part(Role::RadAlt, &scale, 344.0);
        assert_eq!(target(&mut p, readings(0.0, Some(150.0), true), 0.0, 0.0), 65.0);
        assert_eq!(target(&mut p, readings(0.0, Some(8000.0), true), 0.0, 0.0), 344.0);
        assert_eq!(target(&mut p, readings(0.0, None, true), 0.0, 0.0), 344.0);
        assert_eq!(target(&mut p, readings(0.0, Some(300.0), false), 0.0, 0.0), 344.0);
    }

    #[test]
    fn flags_show_unpowered() {
        let mut p = part(Role::Stby, &[], 0.0);
        assert_eq!(target(&mut p, readings(0.0, None, false), 0.0, 0.0), 1.0);
        let mut p = part(Role::Off, &[], 0.0);
        assert_eq!(target(&mut p, readings(0.0, None, true), 0.0, 0.0), 0.0);
    }

    #[test]
    fn memory_pointers_keep_the_extremes() {
        let g = [(-4.0, 182.0), (10.0, 490.0)];
        let (mut max, mut min) = (part(Role::Max, &g, 0.0), part(Role::Min, &g, 0.0));
        let r = readings(0.0, None, true);
        for v in [1.0, 5.0, 2.0, -1.5, 1.0] {
            target(&mut max, r, v, 0.0);
            target(&mut min, r, v, 0.0);
        }
        assert_eq!(target(&mut max, r, 1.0, 0.0), 270.0 + 5.0 * 22.0);
        assert_eq!(target(&mut min, r, 1.0, 0.0), 270.0 - 1.5 * 22.0);
    }

    #[test]
    fn clock_hands() {
        let twelve = [(0.0, 0.0), (12.0, 360.0)];
        let sixty = [(0.0, 0.0), (60.0, 360.0)];
        let r = readings(0.0, None, true);
        // 15:30:15.
        let t = 15.0 * 3600.0 + 30.0 * 60.0 + 15.0;
        assert!((target(&mut part(Role::Hours, &twelve, 0.0), r, t, 0.0) - 105.125).abs() < 1e-3);
        assert!((target(&mut part(Role::Minutes, &sixty, 0.0), r, t, 0.0) - 181.5).abs() < 1e-3);
        assert!((target(&mut part(Role::Seconds, &sixty, 0.0), r, t, 0.0) - 90.0).abs() < 1e-3);
    }

    #[test]
    fn vernier_and_total_drums() {
        let r = readings(0.0, None, true);
        // 873 deg C: the vernier's needle at 7 tens (its sub-dial's 0..10 a turn).
        let extras =
            serde_json::json!({"scale": [0.0, 0.0, 10.0, 360.0], "divide": 10.0, "modulo": 10.0});
        let mut v = InstrumentPart::new(Dial::Ftit, Role::Value, Transform::IDENTITY, &extras);
        assert!((target(&mut v, r, 873.0, 0.0) - 262.8).abs() < 1e-3);
        // 10,350 lbs on 10,000 / 1000 / 100 lb drums: 1, 0, 3.5.
        let drum = |place: f32| {
            let extras = serde_json::json!({"place": place, "lowest": 100.0});
            InstrumentPart::new(Dial::Fuel, Role::Drum, Transform::IDENTITY, &extras)
        };
        assert_eq!(target(&mut drum(10000.0), r, 10350.0, 0.0), 1.0);
        assert_eq!(target(&mut drum(1000.0), r, 10350.0, 0.0), 0.0);
        assert!((target(&mut drum(100.0), r, 10350.0, 0.0) - 3.5).abs() < 1e-3);
    }

    /// The Mach card turned by the speed of sound on the logarithmic knots scale puts each Mach
    /// mark under the needle at that Mach number's knots (instrument_spec.py `mach_angle`).
    #[test]
    fn mach_card_reads_true() {
        let k = 330.0 / (850.0f32 / 80.0).ln();
        let scale: Vec<(f32, f32)> =
            (8..=85).map(|i| i as f32 * 10.0).map(|v| (v, k * (v / 80.0).ln())).collect();
        let r = Readings { sound: 590.0, ..readings(0.0, None, true) };
        let card = target(&mut part(Role::Sound, &scale, 0.0), r, 0.0, 0.0);
        for mach in [0.6f32, 0.9, 1.2] {
            let needle = Scale(scale.clone()).angle(mach * 590.0);
            assert!((card + k * mach.ln() - needle).abs() < 0.3, "Mach {mach}");
        }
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
            // (A copilot's copy of an instrument places it twice.)
            wanted.sort();
            found.sort();
            found.dedup();
            assert_eq!(wanted, found, "{stem}: rebuild it (tools/models/instrument_ref.py)");
            placed += found.len();
        }
        assert!(placed > 0);
    }

    /// The classic F-117A panel (`PanelStyle::Classic`, a picture of the DOS era panel) keeps
    /// every dial on its atlas: no library instrument in its layout or its model.
    #[test]
    fn classic_cockpit_untouched() {
        use super::super::displays::atlas_faces;
        use super::super::layout::PanelLayout;
        for (face, _) in atlas_faces(&PanelLayout::classic()) {
            assert_eq!(face_model(PanelStyle::Classic, face), None, "{face:?}");
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let model = gltf_json(&root.join("assets/models/cockpit_classic.glb"));
        let nodes = model["nodes"].as_array().unwrap();
        assert!(nodes.iter().all(|n| n["extras"]["instrument"].is_null()));
        let materials: Vec<&str> = model["materials"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["name"].as_str())
            .collect();
        assert!(!materials.iter().any(|m| m.starts_with("inst_")), "{materials:?}");
    }

    /// Every needle the library turns on a scale has one, the radar altimeter's its park.
    #[test]
    fn needles_have_scales() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let lib = gltf_json(&root.join(format!("assets/models/{LIBRARY}.glb")));
        for n in lib["nodes"].as_array().unwrap() {
            let e = &n["extras"];
            let Some(role) = Role::of(e) else { continue };
            let p = InstrumentPart::new(Dial::Altimeter, role, Transform::IDENTITY, e);
            let scaled = !matches!(
                role,
                Role::Alt100
                    | Role::Alt10k
                    | Role::Alt1k
                    | Role::AltDrum100
                    | Role::Stby
                    | Role::Off
                    | Role::Drum
            );
            assert_eq!(p.scale.is_some(), scaled, "{}", n["name"]);
            if role == Role::RadAlt {
                assert!(p.park > 300.0);
            }
        }
    }
}
