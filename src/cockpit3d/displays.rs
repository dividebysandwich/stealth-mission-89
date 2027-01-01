//! Instrument panel, MFD screens, HUD and the fixed cockpit structure.
//!
//! The panel is modelled from a `layout::PanelLayout`: the face and solid parts take their
//! colours from a 16x16 palette swatch texture (so they follow the flight palette); lamp,
//! LED, gauge, label and bezel button faces are slots of one instrument atlas canvas redrawn
//! every frame (with a glow twin for the lit ones); each MFD and the attitude ball have their
//! own canvas.

use std::collections::HashMap;

use bevy::prelude::*;

use super::hud_glass::HudGlassMaterial;
use super::layout::{Dial, Elem, PanelLayout, PanelStyle, Placed, PxRect};
use super::shading::{
    CockpitMaterial, ScreenKind, as_screen, cockpit_material_bright, cockpit_part, in_part,
};
use crate::canvas::{Canvas, CanvasTexture};
use crate::cockpit::{CockpitArt, Displays};
use crate::effects::ViewPart;
use crate::font::Fonts;
use crate::mfd::{CLASSIC, HIRES, MfdSide, osb};
use crate::panel::{
    BUTTON, GREEN, LAMPS, LampId, draw_arrow, draw_gauge, draw_label, draw_lamp, draw_led,
    draw_led_bars,
};

/// Emissive strength of the displays and lit lights when the cockpit is lit.
const GLOW_NITS: f32 = 1.0;
/// Instrument atlas texels per panel pixel, classic panel.
pub(super) const TEXELS: i32 = 3;
/// Instrument atlas texels per millimetre on the F-16 and F-117A panels (their large round
/// instruments would not fit the atlas at 3; 2 is still more than a VR pixel per texel at the
/// panel).
const MM_TEXELS: i32 = 2;
/// The Typhoon's: its keys' dot-matrix legends want more (some two texels a dot).
const TYPHOON_TEXELS: i32 = 5;
/// Largest label text scale (atlas texels per font pixel), so the labels match in size.
const TEXT_SCALE: i32 = 3;
/// Instrument atlas width (texels), and its height but in [`atlas_rows`]' cockpits.
const ATLAS: usize = 512;

/// The instrument atlas's height (texels): twice the width in the OH-58D's, the MH-60R's and the
/// F/A-18E's cockpits, whose four MFDs' bezel buttons (and the F/A-18E's soft keys) don't fit
/// the square one and in the F-117A's modern one; three times in the A-6's (the whole panel
/// in either seat) and the F-4E's; twice in the F-14's (its many round instruments and lit
/// buttons); four times in the F-16's (its panel plates).
fn atlas_rows(style: PanelStyle) -> usize {
    match style {
        PanelStyle::Oh58 | PanelStyle::Oh58Cpg | PanelStyle::Mh60r => 2 * ATLAS,
        // The F-117A's instruments are the size of the contributed cockpit's cases.
        PanelStyle::Modern => 2 * ATLAS,
        // The A-6's many round instruments, pushbuttons and legends.
        PanelStyle::A6 | PanelStyle::A6Bn => 3 * ATLAS,
        PanelStyle::F14 | PanelStyle::F14Rio => 2 * ATLAS,
        // The F-16's panel plates, engraved finer than the rest (`viper::plates`).
        PanelStyle::F16 => 4 * ATLAS,
        // The A-10C's cold start plates (`cold::plates`).
        PanelStyle::A10 => 4 * ATLAS,
        // The AV-8B's (`cold::plates`).
        PanelStyle::Av8b => 3 * ATLAS,
        PanelStyle::Fa18e => 4 * ATLAS,
        PanelStyle::F15e => 4 * ATLAS,
        PanelStyle::Ah64 => 2 * ATLAS,
        // The F-111's whole panel in either seat: three MFDs' bezel buttons, the tapes.
        PanelStyle::F111 | PanelStyle::F111Wso => 2 * ATLAS,
        // The F-4E's many round instruments and its knobs' legend plates.
        PanelStyle::F4e | PanelStyle::F4eWso => 3 * ATLAS,
        // The Typhoon's hundred and seventeen dot-matrix keys.
        PanelStyle::Typhoon => 5 * ATLAS,
        _ => ATLAS,
    }
}

/// A cockpit material whose `unlit` follows the lighting options (see `sync_materials`).
#[derive(Component)]
pub struct LitMaterial(pub Handle<CockpitMaterial>);

/// What a canvas shows (`update_displays` draws them).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CanvasRole {
    Atlas,
    Glow,
    Left,
    Right,
    Third,
    /// The F-22A's fourth MFD.
    Fourth,
    Adi,
    Hud,
    Approach,
    Rwr,
    Hsi,
    /// The Tornado's terrain following radar display (`crate::tfr`).
    Tfr,
    /// The RAH-66's multipurpose displays: threats and warnings (left), engines (right)
    /// (`crate::mpd`).
    Lmpd,
    Rmpd,
    /// A small display of its own (`PanelLayout::aux`): the Rafale's fuel display.
    Aux,
    Ded,
    /// The A-6's displays (`intruder`): the pilot's vertical display indicator and his
    /// horizontal display, the bombardier/navigator's direct view radar indicator and his
    /// sensor scope's overlay (over the pod's picture, its `trackcam`).
    Vdi,
    Phd,
    Dvri,
    Sensor,
    /// The F-14's displays (`tomcat::displays`): the pilot's vertical display indicator and
    /// horizontal situation display, the radar intercept officer's detail data display,
    /// tactical information display and electronic countermeasures display.
    F14Vdi,
    F14Hsd,
    Ddd,
    Tid,
    Ecmd,
    /// An air defence console's screens (`station` draws them).
    Console(ConsoleScreen),
    /// The F-35C's panoramic cockpit display (`f35::pcd`).
    Pcd,
}

/// The screens of an air defence console (and the drone command center's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleScreen {
    /// The air picture.
    Scope,
    /// The track list and the site's status.
    Board,
    /// The camera's overlay (over the camera picture).
    Eo,
    /// The locked target's data (the drone command center's drone list).
    Info,
    /// The drone command center's ground control station map (its picture in picture shows
    /// through it).
    Map,
    /// The drone command center's camera overlay (over its wide picture).
    Feed,
    /// The MH-60R sensor operator's main display (`asw`): sonar, weapons, map.
    Asw,
}

/// A console screen's canvas (on its mesh).
#[derive(Component, Debug, Clone, Copy)]
pub struct ConsoleCanvas(pub ConsoleScreen);

/// Console screen canvases: drawing units and texels per unit.
pub const SCOPE_CANVAS: (usize, usize) = (320, 320);
pub const BOARD_CANVAS: (usize, usize) = (400, 300);
pub const EO_CANVAS: (usize, usize) = (308, 240);
pub const INFO_CANVAS: (usize, usize) = (320, 240);
pub const MAP_CANVAS: (usize, usize) = (640, 244);
/// The shape of `trackcam::WIDE`.
pub const FEED_CANVAS: (usize, usize) = (640, 270);
pub const ASW_CANVAS: (usize, usize) = (640, 480);
const CONSOLE_SCALE: usize = 2;

/// A face in the instrument atlas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Face {
    Item(Elem),
    /// A lamp that is a button cap on the modern panel (green, `panel::BUTTON`).
    Button(LampId, Option<&'static str>),
    /// The EMV gauge as LED bar graphs on the modern panel (`panel::draw_led_bars`).
    LedBars,
    Osb(MfdSide, u8),
}

/// The instrument atlas' faces and their texel rectangles (x, y, w, h).
#[derive(Component)]
pub(super) struct InstrumentAtlas {
    faces: Vec<(Face, [i32; 4])>,
    /// Texels per panel pixel.
    texels: i32,
}

/// The tracking camera picture behind an MFD screen.
#[derive(Component)]
pub(super) struct TrackCamScreen(pub MfdSide);

/// Texels between atlas faces, so the atlas' mip levels (`ATLAS_MIPS`) don't blend neighbours.
const ATLAS_GAP: i32 = 4;
/// Mip levels of the instrument atlas: the full size, half and quarter.
const ATLAS_MIPS: usize = 3;

/// The atlas texels each face takes. A 3D instrument's face takes none (`super::instruments`),
/// nor does a control with no face; a panel's plate takes more texels than the panel's (its
/// small engraving).
fn face_sizes(layout: &PanelLayout, faces: &[(Face, PxRect)]) -> Vec<(i32, i32)> {
    let k = atlas_scale(layout.style);
    faces
        .iter()
        .enumerate()
        .map(|(i, (f, r))| {
            if super::instruments::face_model(layout.style, *f).is_some() || faceless(layout, i) {
                (0, 0)
            } else if let Face::Item(Elem::ViperPlate(_)) = f {
                texels(r, crate::viper::plates::TEXELS)
            } else if let Face::Item(Elem::ColdPlate(_)) = f {
                let k = crate::cold::plates::TEXELS;
                ((r.w * k).ceil() as i32, (r.h * k).ceil() as i32)
            } else if let Face::Item(Elem::ViperLight(l)) = f {
                texels(r, if crate::viper::plates::panel_light(*l) { 4 } else { k })
            } else {
                texels(r, k)
            }
        })
        .collect()
}

/// Packs rectangles into the atlas in rows, tallest first (rows of similar heights waste
/// little); the slots come back in the order of `sizes`.
fn pack(sizes: &[(i32, i32)], rows: usize) -> Vec<[i32; 4]> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(sizes[i].1));
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut out = vec![[0; 4]; sizes.len()];
    for i in order {
        let (w, h) = sizes[i];
        if x + w > ATLAS as i32 {
            x = 0;
            y += row + ATLAS_GAP;
            row = 0;
        }
        assert!(y + h <= rows as i32, "instrument atlas full");
        out[i] = [x, y, w, h];
        x += w + ATLAS_GAP;
        row = row.max(h);
    }
    out
}

/// Layout item `i` is a control with no face of its own in the model: a thumbwheel's half (the
/// wheel's drum is the model's), a switch, knob, guard or plain button on a panel plate (their
/// legends engraved on it).
pub(super) fn faceless(layout: &PanelLayout, i: usize) -> bool {
    let kind = layout.items.get(i).and_then(|p| p.cap).and_then(|e| e.panel_kind());
    const FACELESS: [&str; 9] =
        ["wheel", "toggle", "pointer", "lever", "ball", "bat", "paddle", "guard", "button"];
    kind.is_some_and(|k| FACELESS.contains(&k))
}

/// Atlas size of a face: `k` texels per layout unit (the classic panel keeps its tall 320x200
/// pixels).
fn texels(r: &PxRect, k: i32) -> (i32, i32) {
    ((r.w * k as f32).ceil() as i32, (r.h * k as f32).ceil() as i32)
}

/// Yellow and black diagonal stripes.
fn hazard(c: &mut Canvas, r: [i32; 4], k: i32) {
    let band = 4 * k;
    for y in 0..r[3] {
        for x in 0..r[2] {
            let colour = if (x + y) / band % 2 == 0 { 18 } else { 38 };
            c.set(r[0] + x, r[1] + y, colour);
        }
    }
}

/// The gear lights face: an aircraft seen from above, a lamp at the nose wheel and at each main
/// wheel, green with the gear down.
fn gear_lights(c: &mut Canvas, r: [i32; 4], down: bool) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 38);
    let (w, h) = (w as f32, h as f32);
    let p = |u: f32, v: f32| Vec2::new(x as f32 + u * w, y as f32 + v * h);
    let pen = (h / 40.0).max(1.0);
    let outline = [
        p(0.5, 0.06),
        p(0.56, 0.3),
        p(0.95, 0.62),
        p(0.95, 0.7),
        p(0.57, 0.62),
        p(0.56, 0.82),
        p(0.7, 0.94),
        p(0.3, 0.94),
        p(0.44, 0.82),
        p(0.43, 0.62),
        p(0.05, 0.7),
        p(0.05, 0.62),
        p(0.44, 0.3),
        p(0.5, 0.06),
    ];
    c.polyline(&outline, pen, 7);
    let lamp = if down { 47 } else { 44 };
    let s = (h * 0.13).max(2.0);
    for (u, v) in [(0.5, 0.3), (0.32, 0.6), (0.68, 0.6)] {
        let q = p(u, v);
        c.fill_rect((q.x - s) as i32, (q.y - s) as i32, (2.0 * s) as i32, (2.0 * s) as i32, lamp);
    }
}

/// The panel's run-time materials: the palette swatch for the solid parts, and the instrument
/// atlas (with its glow twin) holding every lamp, readout, label and bezel button face.
pub(super) struct PanelMaterials {
    pub solid: Handle<CockpitMaterial>,
    pub atlas: Handle<CockpitMaterial>,
    /// The atlas with its see-through texels (index 0) left out: faces drawn over the model's
    /// own plate (`atlas_cut`).
    pub atlas_cut: Handle<CockpitMaterial>,
    /// Atlas rectangle (uv min, max) of each face, by face key (`Face`'s `Debug` text).
    pub faces: HashMap<String, (Vec2, Vec2)>,
}

/// Creates the swatch and atlas canvases (children of the cockpit root) and their materials.
pub(super) fn panel_materials(
    commands: &mut Commands,
    root: Entity,
    layout: &PanelLayout,
    materials: &mut Assets<CockpitMaterial>,
    images: &mut Assets<Image>,
) -> PanelMaterials {
    // Palette swatch for the solid parts (their UVs point at one cell each).
    let mut swatch = Canvas::new(16, 16);
    for (i, p) in swatch.px.iter_mut().enumerate() {
        *p = i as u8;
    }
    let swatch = CanvasTexture::new(swatch, images, false);
    let solid = materials.add(cockpit_part(
        StandardMaterial {
            base_color_texture: Some(swatch.image.clone()),
            perceptual_roughness: 0.8,
            cull_mode: None,
            unlit: true,
            fog_enabled: false,
            ..default()
        },
        ViewPart::Cockpit,
    ));
    let e = commands.spawn((swatch, LitMaterial(solid.clone()))).id();
    commands.entity(root).add_child(e);

    // Instrument atlas: every lamp, readout, label and bezel button face.
    let faces = atlas_faces(layout);
    let k = atlas_scale(layout.style);
    let rows = atlas_rows(layout.style);
    let slots = pack(&face_sizes(layout, &faces), rows);
    let uv = |s: &[i32; 4]| {
        let n = Vec2::new(ATLAS as f32, rows as f32);
        (
            Vec2::new(s[0] as f32, s[1] as f32) / n,
            Vec2::new((s[0] + s[2]) as f32, (s[1] + s[3]) as f32) / n,
        )
    };
    // See-through index 0 (black where the faces are opaque, as the palette's 0).
    let atlas_tex =
        CanvasTexture::mipmapped_levels(Canvas::new(ATLAS, rows), images, true, ATLAS_MIPS);
    let glow_tex =
        CanvasTexture::mipmapped_levels(Canvas::new(ATLAS, rows), images, false, ATLAS_MIPS);
    let mut atlas = cockpit_part(
        StandardMaterial {
            base_color_texture: Some(atlas_tex.image.clone()),
            emissive_texture: Some(glow_tex.image.clone()),
            emissive: LinearRgba::rgb(GLOW_NITS, GLOW_NITS, GLOW_NITS),
            perceptual_roughness: 0.6,
            cull_mode: None,
            unlit: true,
            fog_enabled: false,
            ..default()
        },
        ViewPart::Gauges,
    );
    atlas.extension.glow_twin = true;
    let atlas = materials.add(atlas);
    let mut cut = materials.get(&atlas).cloned().expect("atlas material");
    cut.base.alpha_mode = AlphaMode::Mask(0.5);
    let atlas_cut = materials.add(cut);
    let e = commands.spawn(LitMaterial(atlas_cut.clone())).id();
    commands.entity(root).add_child(e);
    let info = InstrumentAtlas {
        faces: faces.iter().zip(&slots).map(|((f, _), s)| (*f, *s)).collect(),
        texels: k,
    };
    let e = commands.spawn((CanvasRole::Atlas, info, atlas_tex, LitMaterial(atlas.clone()))).id();
    commands.entity(root).add_child(e);
    let e = commands.spawn((CanvasRole::Glow, glow_tex)).id();
    commands.entity(root).add_child(e);
    let faces = faces.iter().zip(&slots).map(|((f, _), s)| (format!("{f:?}"), uv(s))).collect();
    PanelMaterials { solid, atlas, atlas_cut, faces }
}

/// Atlas texels per layout unit.
fn atlas_scale(style: PanelStyle) -> i32 {
    match style {
        PanelStyle::Classic => TEXELS,
        PanelStyle::Modern
        | PanelStyle::F16
        | PanelStyle::Ah1z
        | PanelStyle::Tornado
        | PanelStyle::A10
        | PanelStyle::Rah66
        | PanelStyle::Av8b
        | PanelStyle::Oh58
        | PanelStyle::Ch47
        | PanelStyle::F22
        | PanelStyle::F35c
        | PanelStyle::C5
        | PanelStyle::C130
        | PanelStyle::Ah64
        | PanelStyle::Ah64Cpg
        | PanelStyle::Oh58Cpg
        | PanelStyle::Rah66Cpg
        | PanelStyle::Mh60r
        | PanelStyle::Fa18e
        | PanelStyle::Ea18gEwo
        | PanelStyle::A6
        | PanelStyle::A6Bn
        | PanelStyle::F14
        | PanelStyle::F14Rio
        | PanelStyle::TornadoWso
        | PanelStyle::F111
        | PanelStyle::F111Wso
        | PanelStyle::F4e
        | PanelStyle::F4eWso
        | PanelStyle::F15e
        | PanelStyle::F15eWso
        | PanelStyle::Rafale
        | PanelStyle::Humvee => MM_TEXELS,
        PanelStyle::Typhoon => TYPHOON_TEXELS,
    }
}

/// The faces of the instrument atlas and their panel rectangles.
pub(super) fn atlas_faces(layout: &PanelLayout) -> Vec<(Face, PxRect)> {
    let modern = layout.style != PanelStyle::Classic;
    // The master caution is a push-light: lit in its warning colours, not a button's.
    let face_of = |p: &Placed| match p.elem {
        Elem::Lamp(id, label) if modern && p.cap.is_some() && id != LampId::Mw => {
            Face::Button(id, label)
        }
        Elem::Gauge if modern => Face::LedBars,
        elem => Face::Item(elem),
    };
    let mut faces: Vec<(Face, PxRect)> =
        layout.items.iter().map(|p| (face_of(p), p.rect)).collect();
    for m in &layout.mfds {
        faces.extend(layout.osbs(m).into_iter().map(|(slot, r)| (Face::Osb(m.side, slot), r)));
    }
    faces
}

/// A self-luminous screen: an MFD (`Left` / `Right` / `Third`), the attitude ball, the RWR scope, the HSI,
/// the terrain following radar display or the approach indexer, with its canvas.
pub(super) fn screen(
    role: CanvasRole,
    layout: &PanelLayout,
    hires: bool,
    materials: &mut Assets<CockpitMaterial>,
    images: &mut Assets<Image>,
) -> (CanvasTexture, Handle<CockpitMaterial>) {
    let (canvas, transparent) = match role {
        CanvasRole::Left | CanvasRole::Right | CanvasRole::Third | CanvasRole::Fourth if hires => {
            // A screen taller than the canvas' shape (the F-117A's square side MFDs) has a
            // taller canvas: the page in its middle (`avionics::tall_offset`).
            let side = match role {
                CanvasRole::Left => MfdSide::Left,
                CanvasRole::Right => MfdSide::Right,
                CanvasRole::Third => MfdSide::Third,
                _ => MfdSide::Fourth,
            };
            let h = if layout.style == PanelStyle::Typhoon {
                // (Square, all three: the ground map lays itself out on that page.)
                crate::avionics::TYPHOON_PAGE
            } else {
                layout
                    .mfds
                    .iter()
                    .find(|m| m.side == side)
                    .map_or(HIRES.1, |m| {
                        (HIRES.0 as f32 * m.screen.h / m.screen.w).round() as usize
                    })
                    .max(HIRES.1)
            };
            (Canvas::scaled(HIRES.0, h, crate::mfd::HIRES_SCALE), false)
        }
        CanvasRole::Left | CanvasRole::Right | CanvasRole::Third | CanvasRole::Fourth => {
            (Canvas::scaled(CLASSIC.0, CLASSIC.1, crate::mfd::CLASSIC_SCALE), false)
        }
        CanvasRole::Pcd => {
            use crate::f35::pcd::{SCALE, UNITS};
            let canvas = if layout.pcd.is_some() {
                Canvas::scaled(UNITS.0, UNITS.1, SCALE)
            } else {
                Canvas::new(8, 8)
            };
            (canvas, false)
        }
        CanvasRole::Adi | CanvasRole::Rwr | CanvasRole::Hsi | CanvasRole::Tfr => {
            let r = match role {
                CanvasRole::Rwr => layout.rwr,
                CanvasRole::Hsi => layout.hsi,
                CanvasRole::Tfr => layout.tfr,
                _ => Some(layout.adi),
            };
            let n = (r.map_or(90.0, |r| r.w) * TEXELS as f32) as usize;
            (Canvas::new(n, n), true)
        }
        CanvasRole::Console(s) => {
            let (w, h) = match s {
                ConsoleScreen::Scope => SCOPE_CANVAS,
                ConsoleScreen::Board => BOARD_CANVAS,
                ConsoleScreen::Eo => EO_CANVAS,
                ConsoleScreen::Info => INFO_CANVAS,
                ConsoleScreen::Map => MAP_CANVAS,
                ConsoleScreen::Feed => FEED_CANVAS,
                ConsoleScreen::Asw => ASW_CANVAS,
            };
            (
                Canvas::scaled(w, h, CONSOLE_SCALE),
                matches!(s, ConsoleScreen::Eo | ConsoleScreen::Map | ConsoleScreen::Feed),
            )
        }
        // Only the RAH-66, the CH-47F and the F-22A have the multipurpose displays.
        CanvasRole::Lmpd | CanvasRole::Rmpd => (
            if layout.style == PanelStyle::Rafale && layout.lmpd.is_some() {
                // The Rafale's touch menu and autopilot display (rafale::small).
                use crate::rafale::small::{AP_CANVAS, MENU_CANVAS};
                let (w, h, k) = if role == CanvasRole::Lmpd { MENU_CANVAS } else { AP_CANVAS };
                Canvas::scaled(w, h, k)
            } else if (if role == CanvasRole::Lmpd { layout.lmpd } else { layout.rmpd }).is_some() {
                let (w, h) = crate::mpd::MPD_CANVAS;
                Canvas::scaled(w, h, crate::mpd::MPD_SCALE)
            } else {
                Canvas::new(8, 8)
            },
            false,
        ),
        // The Rafale's fuel display, the Typhoon's engine and fuel panel.
        CanvasRole::Aux => (
            if layout.aux.is_some() {
                let (w, h, k) = if layout.style == PanelStyle::Typhoon {
                    crate::typhoon::small::ENGINES_CANVAS
                } else {
                    crate::rafale::small::FUEL_CANVAS
                };
                Canvas::scaled(w, h, k)
            } else {
                Canvas::new(8, 8)
            },
            false,
        ),
        // Only the A-6 has these.
        CanvasRole::Vdi | CanvasRole::Phd | CanvasRole::Dvri | CanvasRole::Sensor => {
            let a6 = layout.a6.unwrap_or_default();
            let (there, (w, h), scale) = match role {
                CanvasRole::Vdi => {
                    (a6.vdi, crate::intruder::vdi::CANVAS, crate::intruder::vdi::SCALE)
                }
                CanvasRole::Sensor => (
                    a6.sensor,
                    crate::intruder::scope::SENSOR_CANVAS,
                    crate::intruder::scope::SCALE,
                ),
                _ => (
                    if role == CanvasRole::Phd { a6.phd } else { a6.dvri },
                    crate::intruder::scope::CANVAS,
                    crate::intruder::scope::SCALE,
                ),
            };
            let canvas =
                if there.is_some() { Canvas::scaled(w, h, scale) } else { Canvas::new(8, 8) };
            (canvas, role == CanvasRole::Sensor)
        }
        // Only the F-14 has these.
        CanvasRole::F14Vdi
        | CanvasRole::F14Hsd
        | CanvasRole::Ddd
        | CanvasRole::Tid
        | CanvasRole::Ecmd => {
            use crate::tomcat::displays as d;
            let f14 = layout.f14.unwrap_or_default();
            let (there, (w, h)) = match role {
                CanvasRole::F14Vdi => (f14.vdi, d::VDI_CANVAS),
                CanvasRole::F14Hsd => (f14.hsd, d::HSD_CANVAS),
                CanvasRole::Ddd => (f14.ddd, d::DDD_CANVAS),
                CanvasRole::Tid => (f14.tid, d::TID_CANVAS),
                _ => (f14.ecmd, d::ECMD_CANVAS),
            };
            let canvas =
                if there.is_some() { Canvas::scaled(w, h, d::SCALE) } else { Canvas::new(8, 8) };
            // The TID and the VDI show the pod's picture through them in TV mode.
            (canvas, matches!(role, CanvasRole::Tid | CanvasRole::F14Vdi))
        }
        // The classic cockpit has no data entry display.
        CanvasRole::Ded => (
            if layout.ded.is_some() {
                let (w, h) = super::layout::ded_canvas(layout.style);
                Canvas::new(w, h)
            } else {
                Canvas::new(8, 8)
            },
            true,
        ),
        _ => (Canvas::new(crate::panel::INDEXER_CANVAS.0, crate::panel::INDEXER_CANVAS.1), true),
    };
    let mut tex = CanvasTexture::mipmapped(canvas, images, transparent);
    // The A-6's tubes have their phosphors' own colours, at every time of day.
    tex.colours = match role {
        CanvasRole::Vdi => Some(crate::intruder::vdi::colours()),
        CanvasRole::Phd => Some(crate::intruder::scope::phd_colours()),
        CanvasRole::Dvri => Some(crate::intruder::scope::dvri_colours()),
        CanvasRole::Sensor => Some(crate::intruder::scope::sensor_colours()),
        CanvasRole::Ddd => Some(crate::tomcat::displays::ddd_colours()),
        CanvasRole::Left if layout.style.bare_scopes() => Some(crate::phantom::dscg::colours()),
        CanvasRole::F14Vdi | CanvasRole::F14Hsd | CanvasRole::Tid | CanvasRole::Ecmd => {
            Some(crate::tomcat::displays::colours())
        }
        _ => None,
    };
    // What kind of screen it is: the backlit instruments (the attitude ball, the HSI) have the
    // instrument lighting's ink, the air defence consoles' shelter is dark day and night.
    let kind = match role {
        CanvasRole::Adi | CanvasRole::Hsi | CanvasRole::Console(_) => None,
        CanvasRole::Approach => Some(ScreenKind::Lamp),
        _ if tex.colours.is_some() => Some(ScreenKind::Tube),
        CanvasRole::Rwr | CanvasRole::Tfr => Some(ScreenKind::Tube),
        _ => Some(ScreenKind::Lcd),
    };
    let material = materials.add(as_screen(
        cockpit_part(
            StandardMaterial {
                base_color_texture: Some(tex.image.clone()),
                emissive_texture: Some(tex.image.clone()),
                emissive: LinearRgba::rgb(GLOW_NITS, GLOW_NITS, GLOW_NITS),
                alpha_mode: AlphaMode::Mask(0.5),
                perceptual_roughness: 0.3,
                cull_mode: None,
                unlit: true,
                fog_enabled: false,
                ..default()
            },
            ViewPart::Gauges,
        ),
        kind,
    ));
    if role == CanvasRole::Right {
        crate::f117::camera::tint(
            layout.style,
            MfdSide::Right,
            &mut materials.get_mut(&material).unwrap().base,
        );
    }
    (tex, material)
}

/// The tracking camera picture behind the right screen (seen where its page is see-through),
/// in grey with `mono` (the F-14's LANTIRN).
pub(super) fn trackcam_material(
    materials: &mut Assets<CockpitMaterial>,
    tc_image: Option<&crate::trackcam::TrackCamImage>,
    mono: bool,
) -> Handle<CockpitMaterial> {
    let mut m = cockpit_material_bright(StandardMaterial {
        base_color_texture: tc_image.map(|i| i.0.clone()),
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    m.extension.mono = mono;
    // Seen through a screen: dimmed with it.
    m.extension.screen = Some(ScreenKind::Lcd);
    materials.add(in_part(m, ViewPart::Gauges))
}

/// A side panel button label (the button's text on a green cap).
/// A side panel button's label text, and its light's colour while lit (`ConsolePanel`).
#[derive(Component)]
pub(super) struct SideLabel {
    pub text: String,
    pub lit: Option<u8>,
}

/// An MFD bezel button's cap, after the F-16's: a raised grey square standing out of the dark
/// bezel, outlined dark, its top and left edges catching the light and its bottom and right in
/// shadow (`k`: atlas texels per panel pixel).
const OSB_FACE: u8 = 8;
/// The HMMWV's display's keys' legends and frames.
const OSB_YELLOW: u8 = 18;
fn osb_cap(c: &mut Canvas, r: [i32; 4], k: i32) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, 0);
    let (x, y, w, h) = (x + k, y + k, w - 2 * k, h - 2 * k);
    c.fill_rect(x, y, w, h, OSB_FACE);
    c.fill_rect(x, y, w, k, 7);
    c.fill_rect(x, y, k, h, 7);
    c.fill_rect(x, y + h - k, w, k, 5);
    c.fill_rect(x + w - k, y, k, h, 5);
}

/// Draws a side panel button's label: light text on the dark cap, dark text on the lit one.
pub(super) fn draw_side_label(canvas: &mut Canvas, fonts: &Fonts, text: &str, lit: Option<u8>) {
    let (back, ink) = match lit {
        Some(c) => (c, 5),
        None => (44, 47),
    };
    canvas.clear(back);
    let w = text_width(fonts, text);
    fonts.text(canvas, (canvas.w as i32 - w) / 2, 3, text.as_bytes(), ink);
}

/// A text's width in the panel font (texels).
fn text_width(fonts: &Fonts, text: &str) -> i32 {
    fonts.text(&mut Canvas::new(128, 16), 0, 0, text.as_bytes(), 47)
}

/// A side panel button's label on its quad (`aspect`: its width over its height): 11 texels
/// high, at least 28 wide, wider on a wider quad so its text keeps a key's size.
pub(super) fn side_label(
    text: &str,
    aspect: f32,
    fonts: &Fonts,
    materials: &mut Assets<CockpitMaterial>,
    images: &mut Assets<Image>,
) -> (CanvasTexture, Handle<CockpitMaterial>) {
    let w = ((11.0 * aspect).round() as usize).max(28);
    let mut canvas = Canvas::new(w, 11);
    draw_side_label(&mut canvas, fonts, text, None);
    let tex = CanvasTexture::mipmapped(canvas, images, false);
    let m = materials.add(cockpit_part(
        StandardMaterial {
            base_color_texture: Some(tex.image.clone()),
            emissive_texture: Some(tex.image.clone()),
            emissive: LinearRgba::rgb(1.0, 1.0, 1.0),
            unlit: true,
            fog_enabled: false,
            ..default()
        },
        ViewPart::Gauges,
    ));
    (tex, m)
}

/// A legend printed on the panel: its material, whose glow takes the night lighting's colour.
#[derive(Component)]
pub(super) struct Legend(pub Handle<CockpitMaterial>);

/// The legends' faint glow (by day, and the night lighting's at full).
pub(super) const LEGEND_GLOW: f32 = 0.12;

/// A legend printed on a panel (a section's name over its keys, a placard): pale text on the
/// panel itself, no cap round it, lit like the paint it is with a faint glow to read at night.
pub(super) fn legend(
    text: &str,
    aspect: f32,
    fonts: &Fonts,
    materials: &mut Assets<CockpitMaterial>,
    images: &mut Assets<Image>,
) -> (CanvasTexture, Handle<CockpitMaterial>) {
    const INK: u8 = 7;
    let tw = text_width(fonts, text);
    let w = ((9.0 * aspect).round() as i32).max(tw + 2) as usize;
    let mut canvas = Canvas::new(w, 9);
    canvas.clear(crate::canvas::TRANSPARENT);
    fonts.text(&mut canvas, (w as i32 - tw) / 2, 2, text.as_bytes(), INK);
    let tex = CanvasTexture::mipmapped(canvas, images, true);
    let m = materials.add(cockpit_part(
        StandardMaterial {
            base_color_texture: Some(tex.image.clone()),
            emissive_texture: Some(tex.image.clone()),
            emissive: LinearRgba::rgb(LEGEND_GLOW, LEGEND_GLOW, LEGEND_GLOW),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.8,
            fog_enabled: false,
            ..default()
        },
        ViewPart::Gauges,
    ));
    (tex, m)
}

/// The HUD combiner glass material and canvas.
pub(super) fn hud_material(
    materials: &mut Assets<HudGlassMaterial>,
    images: &mut Assets<Image>,
    classic: bool,
    scale: f32,
) -> (CanvasTexture, Handle<HudGlassMaterial>) {
    let (tex, proj, style) = hud_canvas(images, classic, scale);
    let material = materials.add(HudGlassMaterial {
        tint: Vec4::ZERO,
        image: tex.image.clone(),
        proj,
        style,
        mark: Default::default(),
        ink_depth: false,
        video: None,
        video_proj: Vec4::ZERO,
    });
    (tex, material)
}

/// The HUD canvas for the classic (320x200 palette picture) or the modern HUD (large
/// monochrome mask, filtered), with the glass projection and style.
fn hud_canvas(
    images: &mut Assets<Image>,
    classic: bool,
    scale: f32,
) -> (CanvasTexture, Vec4, Vec4) {
    let ((w, h), proj, style) = HudGlassMaterial::layout(classic, scale);
    let tex = if classic {
        CanvasTexture::new(Canvas::new(w, h), images, true)
    } else {
        CanvasTexture::coverage(Canvas::new(w, h), images)
    };
    (tex, proj, style)
}

/// The HUD glass's brightness: the F-16's at its SYM wheel's intensity (`viper`; fully down:
/// off) and its HUD panel's brightness, another's as its power gives it (`power_bus`).
pub(super) fn hud_intensity(
    settings: Res<crate::settings::Settings>,
    icp: Res<crate::viper::icp::Icp>,
    bus: Res<crate::power_bus::Bus>,
    lighting: Res<crate::lighting::LightingState>,
    mut materials: ResMut<Assets<HudGlassMaterial>>,
    q: Query<(&CanvasRole, &MeshMaterial3d<HudGlassMaterial>)>,
) {
    let f16 = settings.aircraft == crate::aircraft::AircraftKind::F16;
    for (role, mat) in &q {
        if *role != CanvasRole::Hud {
            continue;
        }
        // (Nor without its generators; dimmed by the HUD panel's DAY, AUTO BRT, NIGHT switch.)
        let sym = if !f16 {
            bus.hud
        } else if icp.power.ac {
            icp.sym * icp.hud_panel.brightness(lighting.daylight)
        } else {
            0.0
        };
        if materials.get(&mat.0).is_some_and(|m| m.style.y != sym)
            && let Some(mut m) = materials.get_mut(&mat.0)
        {
            m.style.y = sym;
        }
    }
}

/// Switches the HUD canvas between the classic and the modern HUD when the setting changes.
pub(super) fn restyle_hud(
    settings: Res<crate::settings::Settings>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<HudGlassMaterial>>,
    mut q: Query<(&CanvasRole, &mut CanvasTexture, &MeshMaterial3d<HudGlassMaterial>)>,
) {
    if !settings.is_changed() {
        return;
    }
    let classic = settings.classic_hud;
    for (role, mut tex, mat) in &mut q {
        if *role != CanvasRole::Hud || (tex.canvas.w == 320) == classic {
            continue;
        }
        let (new, proj, style) = hud_canvas(&mut images, classic, settings.hud_glass_scale());
        if let Some(mut m) = materials.get_mut(&mat.0) {
            m.image = new.image.clone();
            m.proj = proj;
            m.style = style;
        }
        *tex = new;
    }
}

/// The Typhoon's MHDD page of a side with its bezel legends, which the cockpit's MHDD leaves to
/// its dot-matrix keys: what an MFD panel's monitor shows of that side
/// (`physical::publish`).
#[derive(Component)]
pub struct TyphoonPanelCopy(pub MfdSide);

/// Draws the instrument atlas, the MFD, attitude ball, HUD and approach indexer canvases.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_displays(
    art: Res<CockpitArt>,
    fonts: Res<Fonts>,
    d: Displays,
    roles: Query<(Entity, &CanvasRole)>,
    mut texes: Query<&mut CanvasTexture>,
    atlas: Query<&InstrumentAtlas>,
    mut tc: Query<(&TrackCamScreen, &mut Visibility)>,
    settings: Res<crate::settings::Settings>,
    sky: Res<crate::sky::Sky>,
    palette: Option<Res<crate::palette::Palette>>,
    manning: Option<Res<crate::station::Manning>>,
    share: Res<super::NightShare>,
    (pcd, mut touch_map, mut pod_page): (
        Res<crate::f35::pcd::PcdState>,
        ResMut<crate::f35::pcd::TouchMap>,
        Local<Option<Rect>>,
    ),
    (rafale_menu, rafale_hud, mut key_faces, external): (
        Res<crate::rafale::MenuPage>,
        Res<crate::hud::HudState>,
        ResMut<crate::typhoon::keys::KeyFaces>,
        Res<super::physical::ExternalScreens>,
    ),
    (mut commands, mut images, panel_copies): (
        Commands,
        ResMut<Assets<Image>>,
        Query<(Entity, &TyphoonPanelCopy)>,
    ),
    mut frame: Local<u32>,
) {
    // Instrument lighting: with continuous time of day the unlit green lamps and buttons glow
    // once it is night (the darkness of a moonless night leaves them lit).
    let backlit = sky.on && palette.as_ref().is_some_and(|p| p.lights_on());
    // The backlit instruments' white and grey ink in the cockpit's night lighting colour,
    // fading in with the flood light as the daylight goes; the attitude ball all in it (by
    // brightness) once it is night.
    let light = super::night_light(&settings, manning.as_deref())
        .filter(|_| settings.effects.cockpit_night && sky.on);
    let fade = share.night;
    let ink = palette
        .as_deref()
        .zip(light.filter(|_| fade > 0.0))
        .map(|(p, l)| backlight_table(p, l, false, fade));
    let mono = palette
        .as_deref()
        .zip(light.filter(|_| backlit))
        .map(|(p, l)| backlight_table(p, l, true, 1.0));
    // The dials glow while their ink does; only their ink until it is night (their coloured
    // marks join it then).
    let inked = backlit || ink.is_some();
    let ink_only = ink.is_some() && !backlit;
    let find = |r: CanvasRole| roles.iter().find(|(_, x)| **x == r).map(|(e, _)| e);
    // The A-6's sensor scope shows the pod's picture whichever of the avionics' two formats has
    // it (the cockpit has no MFDs to tell them apart).
    let sensor = matches!(settings.cockpit().0, PanelStyle::A6 | PanelStyle::A6Bn)
        && [MfdSide::Left, MfdSide::Right].into_iter().any(|s| d.mfd.camera_see_through(s));
    // The F-14's pod picture behind the TID (the RIO's) or the VDI (the pilot's) in TV mode.
    let tv = crate::tomcat::avionics::tv_shown(&d.panel.tomcat, settings.cockpit().0);
    let sensor = sensor || tv;
    for (screen, mut v) in &mut tc {
        v.set_if_neq(
            if sensor
                || d.mfd.camera_see_through(screen.0)
                || manning.as_deref().is_some_and(|m| m.console())
            {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
    }
    // VR (72 Hz, the Steam Frame's CPU short of time) and classic shading (the LOW preset, a
    // slow computer): the HUD and the ADI, which move with the aircraft's attitude, every frame;
    // the other screens and the instrument atlas every other frame, half of them each (all of
    // them took the Frame 2.7 ms a frame).
    let alternate = settings.vr || !settings.modern_shading;
    *frame = frame.wrapping_add(1);
    let half = |r: CanvasRole| match r {
        CanvasRole::Hud | CanvasRole::Adi | CanvasRole::Vdi => None,
        // The F-117 aperture mask follows this frame's camera pose.
        CanvasRole::Right if d.mfd.state.av.irads() => None,
        CanvasRole::Left
        | CanvasRole::Third
        | CanvasRole::Rwr
        | CanvasRole::Ded
        | CanvasRole::Lmpd => Some(0),
        _ => Some(1),
    };
    // The Typhoon's MHDDs' pages with their bezel legends, for the MFD panels' monitors.
    #[allow(clippy::type_complexity)]
    let mut copies: Vec<(
        MfdSide,
        Canvas,
        bool,
        Option<std::sync::Arc<crate::canvas::Picture>>,
    )> = Vec::new();
    for role in [
        CanvasRole::Left,
        CanvasRole::Right,
        CanvasRole::Third,
        CanvasRole::Fourth,
        CanvasRole::Adi,
        CanvasRole::Hud,
        CanvasRole::Approach,
        CanvasRole::Rwr,
        CanvasRole::Hsi,
        CanvasRole::Tfr,
        CanvasRole::Ded,
        CanvasRole::Lmpd,
        CanvasRole::Rmpd,
        CanvasRole::Aux,
        CanvasRole::Vdi,
        CanvasRole::Phd,
        CanvasRole::Dvri,
        CanvasRole::Sensor,
        CanvasRole::F14Vdi,
        CanvasRole::F14Hsd,
        CanvasRole::Ddd,
        CanvasRole::Tid,
        CanvasRole::Ecmd,
        CanvasRole::Pcd,
    ] {
        if alternate && half(role).is_some_and(|h| h != *frame % 2) {
            continue;
        }
        let Some(mut tex) = find(role).and_then(|e| texes.get_mut(e).ok()) else { continue };
        let tex = tex.as_mut();
        // Each display timed on its own (`SM89_PROFILE`: "display Vdi").
        let _span = bevy::log::info_span!("display", name = ?role).entered();
        tex.canvas.reset_clip();
        match role {
            CanvasRole::Left | CanvasRole::Right | CanvasRole::Third | CanvasRole::Fourth => {
                let side = match role {
                    CanvasRole::Left => MfdSide::Left,
                    CanvasRole::Right => MfdSide::Right,
                    CanvasRole::Third => MfdSide::Third,
                    _ => MfdSide::Fourth,
                };
                // The MFDs unpowered: dark; just switched on, their test (`power_bus`).
                let screens = d.panel.bus.screens;
                if screens != crate::power_bus::Screens::On {
                    tex.transparent = false;
                    tex.canvas.clear(crate::avionics::BLACK);
                    if screens == crate::power_bus::Screens::Test {
                        let (w, h) = (tex.canvas.w as i32, tex.canvas.h as i32);
                        let x = w / 2 - fonts.width(b"MFD TEST") * 3 / 2;
                        fonts.text_scaled(&mut tex.canvas, x, h / 2 - 8, b"MFD TEST", 10, 3);
                    }
                    tex.dirty = true;
                    continue;
                }
                // (The F-4E's scope: the pod's picture through its tube only.)
                tex.transparent = if side == MfdSide::Left && d.mfd.state.av.bare {
                    crate::phantom::dscg::see_through(&d.mfd)
                } else {
                    d.mfd.camera_see_through(side)
                };
                let rafale = settings.aircraft == crate::aircraft::AircraftKind::Rafale
                    && d.mfd.state.modern
                    && side != MfdSide::Fourth;
                let typhoon = settings.aircraft == crate::aircraft::AircraftKind::Typhoon
                    && d.mfd.state.modern
                    && side != MfdSide::Fourth;
                match side {
                    // The Typhoon's MHDDs: their pages without the bezel legends (those are on
                    // the keys' dot-matrix displays), the sensor of interest framed. A hardware
                    // MFD panel's monitor, which has no dot-matrix keys, shows a copy with them
                    // (`TyphoonPanelCopy`).
                    _ if typhoon => {
                        if external.screen.contains(&Some(super::physical::Screen::Mfd(side))) {
                            let mut copy = tex.canvas.clone();
                            copy.reset_clip();
                            crate::avionics::draw_fill(&d.mfd, side, &mut copy, &art, &fonts, true);
                            copies.push((side, copy, tex.transparent, None));
                        }
                        tex.canvas.reset_clip();
                        crate::avionics::draw_fill(
                            &d.mfd,
                            side,
                            &mut tex.canvas,
                            &art,
                            &fonts,
                            false,
                        );
                        let av = &d.mfd.state.av;
                        if av.soi_format() == Some(av.format(side)) {
                            // (Round the page: the whole screen when it fills it.)
                            let (w, h) = (tex.canvas.w as f32, tex.canvas.h as f32);
                            let (top, bottom) = if av.menu(side).is_none()
                                && crate::avionics::fills_any_height(av.format(side))
                            {
                                (0.0, h)
                            } else {
                                let top = crate::avionics::tall_offset(tex.canvas.h) as f32;
                                (top, top + crate::mfd::HIRES.1 as f32)
                            };
                            crate::rafale::pages::soi_frame(
                                &mut tex.canvas,
                                Vec2::new(0.0, top),
                                Vec2::new(w, bottom),
                            );
                        }
                    }
                    // The Rafale's touchscreens: their pages bare under their tabs (the
                    // head-level display has none), `rafale::pages`.
                    _ if rafale => {
                        tex.canvas.reset_clip();
                        crate::avionics::draw_bare(&d.mfd, side, &mut tex.canvas, &art, &fonts);
                        let av = &d.mfd.state.av;
                        let f = av.format(side);
                        let soi = av.soi_format() == Some(f);
                        if side != MfdSide::Third {
                            crate::rafale::pages::chrome(&mut tex.canvas, f, soi);
                        } else if soi {
                            // (Round the page: the tactical situation fills the display, the
                            // others are in its middle.)
                            let (w, h) = (tex.canvas.w as f32, tex.canvas.h as f32);
                            let (top, bottom) = if f == crate::avionics::Format::Hsd {
                                (0.0, h)
                            } else {
                                let top = crate::avionics::tall_offset(tex.canvas.h) as f32;
                                (top, top + crate::mfd::HIRES.1 as f32)
                            };
                            crate::rafale::pages::soi_frame(
                                &mut tex.canvas,
                                Vec2::new(0.0, top),
                                Vec2::new(w, bottom),
                            );
                        }
                    }
                    MfdSide::Left => d.mfd.draw_left(&mut tex.canvas, &art, &fonts),
                    MfdSide::Right => d.mfd.draw_right(&mut tex.canvas, &art, &fonts),
                    MfdSide::Third => d.mfd.draw_third(&mut tex.canvas, &art, &fonts),
                    MfdSide::Fourth => d.mfd.draw_fourth(&mut tex.canvas, &art, &fonts),
                }
                if rafale && let Some(palette) = d.mfd.palette.as_deref() {
                    crate::rafale::dump_png(&tex.canvas, palette, &format!("{side:?}"));
                }
                if typhoon && let Some(palette) = d.mfd.palette.as_deref() {
                    crate::typhoon::dump_png(&tex.canvas, palette, &format!("{side:?}"));
                }
                // The F-15E's: the MPDs green (the phosphor), the MPCDs in colour; the HUD
                // repeater's symbols over its page.
                if settings.aircraft == crate::aircraft::AircraftKind::F15E {
                    use crate::strike_eagle::mpd;
                    tex.mono = mpd::mono(side).then_some(mpd::PHOSPHOR);
                    let av = &d.mfd.state.av;
                    if av.format(side) == crate::avionics::Format::Hud
                        && av.menu(side).is_none()
                        && let Some(frame) = d.hud.frame(d.mfd.state.camera_shown())
                    {
                        crate::strike_eagle::pages::hud_repeat(&mut tex.canvas, &frame);
                    }
                } else {
                    tex.mono = None;
                }
                // The radar's ground map under the page's symbols.
                let (pw, ph, scale) = (tex.canvas.pw(), tex.canvas.ph(), tex.canvas.scale as f32);
                tex.backdrop =
                    crate::avionics::gm_backdrop(&d.mfd, side, tex.backdrop.take(), pw, ph, scale);
                // (And under the Typhoon's copy for an MFD panel's monitor.)
                if let Some(copy) = copies.last_mut().filter(|c| c.0 == side) {
                    copy.3 = tex.backdrop.clone();
                }
                if settings.aircraft == crate::aircraft::AircraftKind::F15E
                    && let Some(palette) = d.mfd.palette.as_deref()
                {
                    crate::strike_eagle::mpd::dump_png(tex, palette, side);
                }
            }
            CanvasRole::Pcd => {
                use crate::f35::pcd;
                let m = &d.mfd;
                let ac = m.aircraft.single().ok().map(|(a, _)| a);
                let bingo = m.constants.as_deref().map_or(3000.0, |k| k.bingo);
                let alerts = crate::mpd::alerts(&m.warnings, ac, &m.cm, bingo);
                let bar = pcd::Bar {
                    autopilot: ac.is_some_and(|a| a.autopilot()),
                    cautions: alerts.iter().filter(|e| e.0 != crate::mpd::Level::Advisory).count(),
                    warning: alerts.iter().any(|e| e.0 == crate::mpd::Level::Warning),
                };
                let now = m.time.elapsed_secs();
                pcd::draw(&mut tex.canvas, m, &pcd, &bar, &art, &fonts, &mut touch_map, now);
                // The pod's picture through the portal showing it; the radar's ground map
                // under the portals' symbols.
                // (See-through only on the pod's page: elsewhere the ground map's picture.)
                tex.transparent = pcd::SIDES
                    .iter()
                    .any(|&s| pcd.portal_of(s).is_some() && m.camera_see_through(s));
                let size = (tex.canvas.pw(), tex.canvas.ph()) == pcd::TEXELS;
                let area = pcd::pod_area(&pcd, &m.state).filter(|_| tex.transparent && size);
                if *pod_page != area || (area.is_some() && tex.mask.is_none()) {
                    *pod_page = area;
                    tex.mask = area.map(pcd::see_through);
                }
                tex.backdrop = pcd::backdrop(m, &pcd, tex.backdrop.take());
                if let Some(palette) = m.palette.as_deref() {
                    pcd::dump_png(tex, palette);
                }
            }
            CanvasRole::Adi
                if matches!(
                    settings.aircraft,
                    crate::aircraft::AircraftKind::Rafale | crate::aircraft::AircraftKind::Typhoon
                ) =>
            {
                // The Rafale's and the Typhoon's standby display: the F-35C's.
                let isfd = d.mfd.aircraft.single().ok().map(|(a, _)| crate::f35::isfd::Isfd::of(a));
                crate::f35::isfd::draw(&mut tex.canvas, &isfd.unwrap_or_default());
                if let Some(palette) = d.mfd.palette.as_deref() {
                    crate::rafale::dump_png(&tex.canvas, palette, "Adi");
                }
            }
            CanvasRole::Adi => {
                let style = settings.cockpit().0;
                d.panel.draw_adi(&mut tex.canvas, style);
                // A ball (not a standby flight display's screen) is lit like the dials.
                let ball = !matches!(
                    style,
                    PanelStyle::F22 | PanelStyle::F35c | PanelStyle::C5 | PanelStyle::C130
                );
                let mono = mono.filter(|_| ball);
                tex.set_ramp(mono.map(|m| m.1));
                if let Some((table, ..)) = &mono {
                    let (w, h) = (tex.canvas.w as i32, tex.canvas.h as i32);
                    tex.canvas.remap_rect(0, 0, w, h, table);
                }
            }
            CanvasRole::Rwr => d.panel.draw_rwr(&mut tex.canvas),
            CanvasRole::Hsi => {
                d.panel.draw_hsi(&mut tex.canvas);
                tex.set_ramp(ink.map(|i| i.1));
                if let Some((table, ..)) = &ink {
                    let (w, h) = (tex.canvas.w as i32, tex.canvas.h as i32);
                    tex.canvas.remap_rect(0, 0, w, h, table);
                }
            }
            CanvasRole::Tfr => crate::tfr::draw(&mut tex.canvas, &fonts, &d.panel.radar),
            CanvasRole::Ded => d.panel.draw_ded(&mut tex.canvas, &fonts),
            CanvasRole::Aux if settings.aircraft == crate::aircraft::AircraftKind::Typhoon => {
                crate::typhoon::small::draw_engines(&mut tex.canvas, &d.mfd);
            }
            CanvasRole::Lmpd | CanvasRole::Rmpd | CanvasRole::Aux
                if settings.aircraft == crate::aircraft::AircraftKind::Rafale =>
            {
                use crate::rafale::small;
                match role {
                    CanvasRole::Lmpd => {
                        small::draw_menu(&mut tex.canvas, &d.mfd, rafale_menu.0, rafale_hud.mode)
                    }
                    CanvasRole::Rmpd => small::draw_ap(&mut tex.canvas, &d.mfd),
                    _ => small::draw_fuel(&mut tex.canvas, &d.mfd),
                }
                if let Some(palette) = d.mfd.palette.as_deref() {
                    crate::rafale::dump_png(&tex.canvas, palette, &format!("{role:?}"));
                }
            }
            CanvasRole::Lmpd => d.panel.draw_lmpd(&mut tex.canvas, &fonts),
            CanvasRole::Rmpd => d.panel.draw_engines(&mut tex.canvas, &fonts),
            CanvasRole::Vdi => d.panel.draw_vdi(&mut tex.canvas, &fonts),
            CanvasRole::Phd => d.panel.draw_phd(&mut tex.canvas, &fonts),
            CanvasRole::Dvri => d.panel.draw_dvri(&mut tex.canvas, &fonts),
            CanvasRole::Sensor => d.panel.draw_sensor(&mut tex.canvas, &fonts),
            CanvasRole::F14Vdi
            | CanvasRole::F14Hsd
            | CanvasRole::Ddd
            | CanvasRole::Tid
            | CanvasRole::Ecmd => {
                use crate::tomcat::displays as f14;
                let p = &d.panel;
                let panel = &*p.tomcat;
                // The VDI repeats the HUD's symbols.
                let frame = (role == CanvasRole::F14Vdi)
                    .then(|| d.hud.frame(d.mfd.state.camera_shown()))
                    .flatten();
                let inputs = f14::Inputs {
                    hud: frame.as_ref(),
                    fonts: &fonts,
                    panel,
                    scene: &p.tomcat_scene,
                    radar: &p.awg9,
                    controls: &p.awg9_controls,
                    emitters: &p.emitters.list,
                    t: p.time.elapsed_secs(),
                };
                let c = &mut tex.canvas;
                match role {
                    CanvasRole::F14Vdi => f14::draw_vdi(c, &inputs),
                    CanvasRole::F14Hsd => f14::draw_hsd(c, &inputs),
                    CanvasRole::Ddd => f14::draw_ddd(c, &inputs),
                    CanvasRole::Tid => f14::draw_tid(c, &inputs),
                    _ => f14::draw_ecmd(c, &inputs),
                }
                // See-through while the pod's picture is up behind it.
                let video = crate::tomcat::avionics::video_up(panel);
                tex.transparent = video
                    && match role {
                        CanvasRole::Tid => panel.tid_mode == crate::tomcat::TidMode::Tv,
                        CanvasRole::F14Vdi => panel.vdi_mode == crate::tomcat::VdiMode::Tv,
                        _ => false,
                    };
            }
            CanvasRole::Hud => {
                tex.canvas.px.fill(0);
                if let Some(frame) = d.hud.frame(d.mfd.state.camera_shown()) {
                    if settings.aircraft == crate::aircraft::AircraftKind::A6 {
                        // The A-6's optical sight: reticles, no symbols.
                        let (panel, computer) = (&d.panel.intruder, &d.panel.computer);
                        crate::intruder::sight::draw(&mut tex.canvas, &frame, panel, computer);
                    } else if settings.aircraft == crate::aircraft::AircraftKind::F4E
                        && tex.canvas.w != 320
                    {
                        // The F-4E's lead computing sight: its reticle only (none with its mode
                        // knob in OFF or STBY).
                        if d.panel.phantom.sight.on() {
                            crate::hud::lcoss::draw(&mut tex.canvas, &frame);
                        }
                    } else if settings.aircraft == crate::aircraft::AircraftKind::F14
                        && tex.canvas.w != 320
                    {
                        crate::hud::vdig::draw(&mut tex.canvas, &frame);
                    } else if tex.canvas.w == 320 {
                        crate::hud::draw(&mut tex.canvas, &art, &fonts, &frame);
                    } else {
                        crate::hud::modern::draw(&mut tex.canvas, &frame);
                    }
                }
            }
            _ => d.panel.draw_approach(&mut tex.canvas),
        }
        tex.dirty = true;
    }
    for (side, canvas, transparent, backdrop) in copies {
        if let Some(palette) = d.mfd.palette.as_deref() {
            crate::typhoon::dump_png(&canvas, palette, &format!("panel_{side:?}"));
        }
        match panel_copies.iter().find(|(_, c)| c.0 == side) {
            Some((e, _)) => {
                if let Ok(mut t) = texes.get_mut(e) {
                    if (t.canvas.pw(), t.canvas.ph()) == (canvas.pw(), canvas.ph()) {
                        t.canvas = canvas;
                    } else {
                        // A copy of another size (made on the frame a campaign sortie's
                        // cockpit replaced the one before, from its screen): a texture of the
                        // new size, the old one too small for the page.
                        *t = CanvasTexture::new(canvas, &mut images, transparent);
                    }
                    t.transparent = transparent;
                    t.backdrop = backdrop;
                    t.dirty = true;
                }
            }
            None => {
                let mut t = CanvasTexture::new(canvas, &mut images, transparent);
                t.backdrop = backdrop;
                t.dirty = true;
                commands.spawn((t, TyphoonPanelCopy(side)));
            }
        }
    }

    if alternate && *frame % 2 != 1 {
        return;
    }
    let (Some(a), Some(g)) = (find(CanvasRole::Atlas), find(CanvasRole::Glow)) else { return };
    let Ok(info) = atlas.get(a) else { return };
    let Ok([mut a, mut g]) = texes.get_many_mut([a, g]) else { return };
    g.canvas.px.fill(0);
    let lit = d.panel.lamp_states();
    // A labelled MW lamp is the modern cockpits' master caution, not the MWS damage light.
    let master_caution = d.panel.master_caution();
    let (emv, egr, ear) = d.panel.gauge_values();
    let (k, t) = (info.texels, TEXT_SCALE);
    a.set_ramp(ink.map(|i| i.1));
    g.set_ramp(ink.map(|i| i.2));
    let (c, glow) = (&mut a.canvas, &mut g.canvas);
    // The Typhoon's keys: each MHDD's on its page (worked out once a frame), the panel's lit
    // by what they work.
    let mut mhdd: [Option<_>; 3] = Default::default();
    let key_status = crate::typhoon::keys::Status {
        autopilot: d.mfd.aircraft.single().is_ok_and(|(a, _)| a.autopilot()),
        ecm: d.panel.cm.ecm,
        declutter: d.panel.hud.declutter > 0,
        nvg: d.panel.hud.nvg,
        lamps: lit,
        chaff: d.panel.cm.chaff,
        flares: d.panel.cm.flares,
    };
    for &(face, r) in &info.faces {
        // A 3D instrument's (`super::instruments`).
        if r[2] == 0 {
            continue;
        }
        // Integrally lit: its ink glows in the lighting colour.
        let instrument = match face {
            Face::Item(
                Elem::Dial(_)
                | Elem::Readout(_)
                | Elem::TomcatReadout(_)
                | Elem::PhantomReadout(_)
                | Elem::Control(_)
                | Elem::Tomcat(_)
                | Elem::Phantom(_)
                | Elem::PhantomPlate(_)
                | Elem::ViperPlate(_)
                | Elem::ColdPlate(_)
                | Elem::Label(..),
            ) => true,
            Face::Button(id, _) => !lit[id as usize],
            _ => false,
        };
        let glows = match face {
            // (The A-10C's PRI and SEP, labelled, are plain lit buttons.)
            Face::Item(Elem::Lamp(id, None)) | Face::Button(id, None)
                if matches!(id, LampId::RwrPri | LampId::RwrSep) =>
            {
                crate::panel::draw_rwr_cap(c, &fonts, r, id, lit[id as usize], k, t)
            }
            Face::Item(Elem::Lamp(id, label)) => {
                let on = if id == LampId::Mw && label.is_some() {
                    master_caution
                } else {
                    lit[id as usize]
                };
                let style = LAMPS[id as usize].2;
                draw_lamp(
                    c,
                    &fonts,
                    r,
                    label.unwrap_or_else(|| d.panel.lamp_label(id)),
                    if on { style.on } else { style.off },
                    k,
                    t,
                );
                on || (backlit && style.off == GREEN.off)
            }
            Face::Button(id, label) => {
                let on = lit[id as usize];
                draw_lamp(
                    c,
                    &fonts,
                    r,
                    label.unwrap_or_else(|| d.panel.lamp_label(id)),
                    if on { BUTTON.on } else { BUTTON.off },
                    k,
                    t,
                );
                on || backlit
            }
            Face::Item(Elem::Led(id)) => {
                draw_led(c, &art.sprites, r, &d.panel.led_text(id), k);
                true
            }
            Face::Item(Elem::Gauge) => {
                draw_gauge(c, r, emv, egr, ear);
                true
            }
            // The Typhoon's warning panel: its captions lit.
            Face::Item(Elem::Typhoon(crate::typhoon::keys::Key::Dwp)) => {
                key_faces.put_dwp(c, r, crate::typhoon::keys::dwp_lit(&key_status));
                true
            }
            // Its identification panel's tall columns.
            Face::Item(Elem::Typhoon(crate::typhoon::keys::Key::Ident(k))) => {
                key_faces.put_ident(c, r, k);
                true
            }
            // A Typhoon key's dot-matrix legend.
            Face::Item(Elem::Typhoon(key)) => {
                use crate::typhoon::keys;
                let legend = match key {
                    keys::Key::Mhdd(side, k) => {
                        let i = match side {
                            MfdSide::Left => 0,
                            MfdSide::Third => 1,
                            _ => 2,
                        };
                        let all =
                            mhdd[i].get_or_insert_with(|| keys::mhdd_keys(side, &d.mfd.state));
                        all[k as usize].0.clone()
                    }
                    k => keys::panel_legend(k, &d.mfd.state, key_status),
                };
                key_faces.put(c, r, &legend);
                true
            }
            // The F-15E's engine monitor display: both engines' readings.
            Face::Item(Elem::StrikeEagle(crate::strike_eagle::Face::Emd)) => {
                if let Ok((a, _)) = d.mfd.aircraft.single() {
                    let kind = d.mfd.state.av.aircraft;
                    let e = crate::eng_page::Eng::of(kind, a, d.mfd.constants.as_deref());
                    let (lo, hi) = (
                        Vec2::new(r[0] as f32, r[1] as f32),
                        Vec2::new((r[0] + r[2]) as f32, (r[1] + r[3]) as f32),
                    );
                    crate::emd::draw_in(c, lo, hi, &e);
                }
                true
            }
            // The F/A-18E's integrated fuel/engine indicator's windows.
            Face::Item(Elem::Ifei(face)) => {
                let (lo, hi) = (
                    Vec2::new(r[0] as f32, r[1] as f32),
                    Vec2::new((r[0] + r[2]) as f32, (r[1] + r[3]) as f32),
                );
                // (Dark without any power, `power_bus`.)
                if !d.panel.bus.lamps {
                    c.fill_rect(r[0], r[1], r[2], r[3], crate::avionics::BLACK);
                } else {
                    match face {
                        crate::ifei::Face::Engine => {
                            if let Ok((a, _)) = d.mfd.aircraft.single() {
                                let kind = d.mfd.state.av.aircraft;
                                let e =
                                    crate::eng_page::Eng::of(kind, a, d.mfd.constants.as_deref());
                                crate::emd::draw_ifei(c, lo, hi, &e);
                            }
                        }
                        crate::ifei::Face::Fuel => {
                            let (fuel, int) = d
                                .mfd
                                .aircraft
                                .single()
                                .map_or((0.0, 0.0), |(a, _)| (a.fuel, a.internal_fuel()));
                            crate::ifei::draw_fuel(c, lo, hi, fuel, int, d.panel.bingo());
                        }
                        crate::ifei::Face::Time => {
                            let day = d.panel.dial_value(Dial::Clock);
                            let now = d.panel.time.elapsed_secs_f64();
                            crate::ifei::draw_time(c, lo, hi, day, d.panel.ifei.elapsed(now));
                        }
                    }
                }
                true
            }
            // The HMMWV's GPS receiver.
            Face::Item(Elem::Dagr) => {
                let own = d.mfd.aircraft.single().ok();
                let at = own.zip(d.mfd.theater.as_deref()).map(|((_, p), theater)| {
                    let (e, n, _) = crate::world::bevy_to_wu(p.0);
                    let wu = crate::world::WU;
                    crate::viper::pages::latlon(
                        crate::world::geo_origin(&theater.id.to_ascii_lowercase()),
                        (e * wu, n * wu),
                    )
                });
                let now = crate::mfd::hms(d.panel.dial_value(Dial::Clock));
                super::vehicle::draw_dagr(c, &fonts, r, t, at, own.map(|(a, _)| a), now);
                true
            }
            // The A-10C's clock and countermeasures set control windows: what lights them.
            Face::Item(Elem::A10(face)) => {
                let on = |id: LampId| lit[id as usize];
                let status = crate::warthog::Cmsc {
                    chaff: d.panel.cm.chaff,
                    flares: d.panel.cm.flares,
                    ecm: d.panel.cm.ecm,
                    tracked: on(LampId::Trak),
                    launch: on(LampId::Rad) || on(LampId::Ir),
                    releasing: on(LampId::ChaffAct) || on(LampId::FlareAct),
                    blink: crate::hud::blink(&d.panel.time),
                };
                let day = d.panel.dial_value(Dial::Clock);
                let now = d.panel.time.elapsed_secs_f64();
                crate::warthog::draw(c, r, face, &d.panel.a10_clock, day, now, &status);
                true
            }
            Face::LedBars => {
                draw_led_bars(c, glow, r, emv, egr, ear);
                false
            }
            // The vehicle's vision enhancer's key: lit while its screen is down.
            Face::Item(Elem::Label(text @ "DVE", ..)) if d.mfd.state.dve_on() => {
                draw_lamp(c, &fonts, r, text, BUTTON.on, k, t);
                true
            }
            Face::Item(Elem::Label(text, fg, bg)) => {
                draw_label(c, &fonts, r, text, fg, bg, t);
                true
            }
            // A touchscreen's soft key: lit with the screen.
            Face::Item(Elem::SoftKey(text)) => {
                draw_lamp(c, &fonts, r, text, BUTTON.off, k, t);
                true
            }
            Face::Item(Elem::Arrow(arrow, fg, bg)) => {
                draw_arrow(c, r, arrow, fg, bg);
                true
            }
            Face::Item(Elem::Hazard) => {
                hazard(c, r, k);
                false
            }
            Face::Item(Elem::GearLights) => {
                let down = lit[LampId::Gear as usize];
                gear_lights(c, r, down);
                down
            }
            Face::Item(Elem::Dial(Dial::Engines)) => {
                if let Some(e) = d.panel.engines() {
                    crate::panel::draw_engine_counters(c, r, &e);
                }
                inked
            }
            // The other dials are 3D instruments (`super::instruments`): nothing to draw.
            Face::Item(Elem::Dial(_)) => inked,
            Face::Item(Elem::Control(key)) => {
                crate::intruder::draw_control(c, &fonts, r, key, &d.panel.intruder, k) || inked
            }
            Face::Item(Elem::Light(light)) => {
                let on = crate::intruder::lit(
                    light,
                    &d.panel.intruder,
                    &d.panel.computer,
                    d.panel.cm.ecm,
                );
                crate::intruder::draw_light(c, &fonts, r, light, on);
                on
            }
            Face::Item(Elem::Readout(readout)) => {
                let text = crate::intruder::readout(readout, &d.panel.intruder, &d.panel.computer);
                crate::intruder::draw_readout(c, r, &text);
                inked
            }
            Face::Item(Elem::Tomcat(key)) => {
                crate::tomcat::draw_control(c, &fonts, r, key, &d.panel.tomcat, k) || inked
            }
            Face::Item(Elem::TomcatLight(light)) => {
                let on = crate::tomcat::lit(light, &d.panel.tomcat, &d.panel.tomcat_status);
                crate::tomcat::draw_light(c, &fonts, r, light, on);
                on
            }
            Face::Item(Elem::Phantom(key)) => {
                let (panel, status) = (&*d.panel.phantom, &*d.panel.phantom_status);
                crate::phantom::draw_control(c, &fonts, r, key, panel, status, k) || inked
            }
            Face::Item(Elem::PhantomPlate(key)) => {
                crate::phantom::draw_plate(c, r, key, k);
                inked
            }
            Face::Item(Elem::ViperPlate(plate)) => {
                crate::viper::plates::draw(c, r, plate);
                inked
            }
            Face::Item(Elem::ColdPlate(plate)) => {
                crate::cold::plates::draw(c, r, plate);
                inked
            }
            Face::Item(Elem::ColdLight(light)) => {
                let on = d.panel.cold.lit(light);
                crate::cold::draw_light(c, r, on);
                on
            }
            Face::Item(Elem::ViperLight(light)) => {
                let on = d.panel.icp.start.lit(light);
                crate::viper::plates::draw_light(c, &fonts, r, light, on, k, t);
                on != [false; 2]
            }
            Face::Item(Elem::PhantomLight(light)) => {
                let (panel, status) = (&*d.panel.phantom, &*d.panel.phantom_status);
                let on =
                    crate::phantom::lit(light, panel, status, crate::hud::blink(&d.panel.time));
                crate::phantom::draw_light(c, r, light, on, status)
            }
            Face::Item(Elem::PhantomReadout(readout)) => {
                crate::phantom::draw_readout(c, r, readout, &d.panel.phantom_status) || inked
            }
            Face::Item(Elem::TomcatReadout(readout)) => {
                let fuel = d.panel.dial_value(Dial::Fuel);
                let text = crate::tomcat::readout(readout, fuel, d.panel.bingo());
                crate::intruder::draw_readout(c, r, &text);
                inked
            }
            // Modern avionics: blank caps, the labels are on the display.
            // (A ground vehicle's display has the labelled caps with either.)
            Face::Osb(..) if d.mfd.state.modern && !d.mfd.state.car => {
                osb_cap(c, r, k);
                false
            }
            Face::Osb(side, slot) => match osb(side, slot, &d.mfd.state) {
                Some((label, _, true)) => {
                    draw_lamp(c, &fonts, r, label, (38, 47), k, t);
                    true
                }
                // The HMMWV's (the AN/UYK-128's): in yellow, framed.
                Some((label, _, false)) if d.mfd.state.car => {
                    c.fill_rect(r[0], r[1], r[2], r[3], OSB_YELLOW);
                    let inner = [r[0] + k, r[1] + k, r[2] - 2 * k, r[3] - 2 * k];
                    draw_label(c, &fonts, inner, label, OSB_YELLOW, 0, t);
                    false
                }
                // Unlit: white label on the grey cap.
                Some((label, _, false)) => {
                    osb_cap(c, r, k);
                    draw_label(
                        c,
                        &fonts,
                        [r[0] + 2 * k, r[1] + 2 * k, r[2] - 4 * k, r[3] - 4 * k],
                        label,
                        15,
                        OSB_FACE,
                        t,
                    );
                    false
                }
                None => {
                    osb_cap(c, r, k);
                    false
                }
            },
        };
        if glows {
            if instrument && let Some((table, ..)) = &ink {
                c.remap_rect(r[0], r[1], r[2], r[3], table);
            }
            glow.copy_rect(c, r[0], r[1], r[2], r[3], r[0], r[1]);
            if instrument && ink_only {
                glow.remap_rect(r[0], r[1], r[2], r[3], &ONLY_RAMP);
            }
        }
    }
    if settings.cockpit().0 == PanelStyle::Typhoon
        && let Some(palette) = palette.as_deref()
    {
        crate::typhoon::dump_png(c, palette, "Atlas");
    }
    a.dirty = true;
    g.dirty = true;
}

/// A face lit from within at night whose glow spills on the panel round it (`super::bake`):
/// a round instrument, a tape instrument, a drum counter.
pub(super) fn backlit_face(face: Face) -> bool {
    matches!(
        face,
        Face::Item(
            Elem::Dial(_) | Elem::Readout(_) | Elem::TomcatReadout(_) | Elem::PhantomReadout(_)
        )
    )
}

/// The least brightness (the brightest channel, sRGB) of a colour the backlighting tints, and
/// the most a channel may differ from the others (white and greys only: coloured marks keep
/// their colour).
const INK_MIN: f32 = 0.3;
const INK_GREY: f32 = 0.12;
/// The least brightness (luminance, sRGB) of a colour the backlighting shows on the attitude
/// ball (`backlight_table`'s `mono`): darker stays as dark as it is.
const MONO_MIN: f32 = 0.05;

/// Keeps only the ramp's texels (the backlit ink), the rest black: the dials' glow while it
/// fades in.
const ONLY_RAMP: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < crate::canvas::RAMP_LEVELS {
        t[crate::canvas::RAMP as usize + i] = crate::canvas::RAMP + i as u8;
        i += 1;
    }
    t
};

/// The ramp's colours: 8-bit sRGB RGBA words.
type Ramp = [u32; crate::canvas::RAMP_LEVELS];

/// The backlit instruments' ink: the table mapping the live palette's whites and greys to the
/// ramp indices (`crate::canvas::RAMP`, by brightness), and the ramp's colours on the face (the
/// greys turning to the lighting colour, from dim to full, as `fade` goes from 0 to 1) and in
/// its glow (the lighting colour, `fade` as bright).
fn backlight_table(
    palette: &crate::palette::Palette,
    light: super::layout::NightLight,
    mono: bool,
    fade: f32,
) -> ([u8; 256], Ramp, Ramp) {
    use crate::canvas::{RAMP, RAMP_LEVELS};
    let n = RAMP_LEVELS as f32;
    let mut table = [0u8; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let c = palette.color(i as u8).to_srgba();
        let (hi, lo) = (c.red.max(c.green).max(c.blue), c.red.min(c.green).min(c.blue));
        let ramp = (RAMP as usize..RAMP as usize + RAMP_LEVELS).contains(&i);
        // `mono`: every colour by its brightness.
        let v = if mono { 0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue } else { hi };
        let shown = if mono { v >= MONO_MIN } else { hi >= INK_MIN && hi - lo <= INK_GREY };
        *t = if !ramp && shown {
            RAMP + ((v * n).ceil() as usize).clamp(1, RAMP_LEVELS) as u8 - 1
        } else {
            i as u8
        };
    }
    let ink = light.ink();
    let word = |c: LinearRgba| {
        let c = Srgba::from(c);
        u32::from_le_bytes([
            (c.red * 255.0).round() as u8,
            (c.green * 255.0).round() as u8,
            (c.blue * 255.0).round() as u8,
            255,
        ])
    };
    let grey = |l: usize| LinearRgba::from(Srgba::gray((l + 1) as f32 / n)).red;
    let tinted = |l: usize| LinearRgba::rgb(ink.red, ink.green, ink.blue) * grey(l);
    let face = std::array::from_fn(|l| word(LinearRgba::gray(grey(l)).mix(&tinted(l), fade)));
    let glow = std::array::from_fn(|l| word(tinted(l) * fade));
    (table, face, glow)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every layout's faces fit the instrument atlas (`pack` asserts).
    #[test]
    fn atlas_fits() {
        for style in [
            PanelStyle::Classic,
            PanelStyle::Modern,
            PanelStyle::F16,
            PanelStyle::Ah1z,
            PanelStyle::Tornado,
            PanelStyle::A10,
            PanelStyle::Rah66,
            PanelStyle::Av8b,
            PanelStyle::Oh58,
            PanelStyle::Ch47,
            PanelStyle::F22,
            PanelStyle::C5,
            PanelStyle::C130,
            PanelStyle::Ah64,
            PanelStyle::Ah64Cpg,
            PanelStyle::Oh58Cpg,
            PanelStyle::Rah66Cpg,
            PanelStyle::Mh60r,
            PanelStyle::Fa18e,
            PanelStyle::Ea18gEwo,
            PanelStyle::A6,
            PanelStyle::A6Bn,
            PanelStyle::F14,
            PanelStyle::F14Rio,
            PanelStyle::TornadoWso,
            PanelStyle::F111,
            PanelStyle::F111Wso,
            PanelStyle::F4e,
            PanelStyle::F4eWso,
            PanelStyle::F15e,
            PanelStyle::F15eWso,
        ] {
            let layout = PanelLayout::for_style(style);
            let rows = atlas_rows(style);
            let slots = pack(&face_sizes(&layout, &atlas_faces(&layout)), rows);
            let used = slots.iter().map(|s| s[1] + s[3]).max().unwrap_or(0);
            println!("{style:?}: {} faces, atlas rows used {used}/{rows}", slots.len());
        }
    }
}
