//! The F-35C's panoramic cockpit display: one touchscreen across the panel, its top bar over
//! two halves, each one large portal or split into two medium ones. Each medium portal is an
//! MFD side of the avionics (Left, Third, Fourth, Right from the left), so its formats, the
//! radar's, the pod's and the sensor of interest work as on the other jets' MFDs; a large
//! portal shows its left half's side, twice the size (its writing not). A medium portal can have two small
//! windows under its page (`windowed`), each one of the own formats (`pages::MINIS`).
//!
//! Touch: the bezel labels of a portal's page are its buttons (`avionics::label_boxes`), the
//! triangles in its bottom corners join it with its neighbour (or split a large portal), the
//! icon top left of a medium portal opens or shuts its windows, a tap on a window puts its
//! format up in its portal. The top bar: MENU (the formats: pick one, then tap a portal to put
//! it there), SWAP (the halves change places), AP (the autopilot), ICAWS (the cautions list
//! on the right portal), the master mode (steps NAV, A/A, A/S). Everything drawn this frame leaves its touch zones in a [`TouchMap`]
//! for the next touch ([`PcdTouch`], `touch` resolves it).

use bevy::prelude::*;

use super::pages::{self, AMBER, BLACK, CYAN, GREEN, GREY, WHITE};
use crate::avionics::Format;
use crate::canvas::Canvas;
use crate::cockpit::CockpitArt;
use crate::font::{Align, Fonts, stroke_text_at};
use crate::input::Action;
use crate::mfd::{MfdParams, MfdSide};

/// The canvas' size in texels: four medium portals of a page 231 units wide at scale 2 (462
/// texels) across, 720 texels high (a large portal the same page at scale 4), the top bar
/// over them.
pub const TEXELS: (usize, usize) = (1848, 784);
/// Texels per drawing unit of the display's own canvas (its bar and the portals' frames).
pub const SCALE: usize = 2;
/// The canvas in drawing units.
pub const UNITS: (usize, usize) = (TEXELS.0 / SCALE, TEXELS.1 / SCALE);
/// The top bar's height (units).
pub const BAR: usize = 32;
/// A medium portal's page: as wide as an MFD page (`mfd::HIRES`), the display's height under
/// the bar; with its windows its page this high, the windows under it.
const PAGE_W: usize = 231;
const PORTAL_H: usize = UNITS.1 - BAR;
const WINDOWED_H: usize = 242;
/// The medium portals' avionics sides, left to right.
pub const SIDES: [MfdSide; 4] = [MfdSide::Left, MfdSide::Third, MfdSide::Fourth, MfdSide::Right];
/// The touch highlight's time (s).
const PRESS_SHOW: f32 = 0.25;

/// A rectangle in the display's units: x, y, width, height.
pub type Area = [f32; 4];

fn inside(a: &Area, p: Vec2) -> bool {
    p.x >= a[0] && p.y >= a[1] && p.x < a[0] + a[2] && p.y < a[1] + a[3]
}

/// How the display is split and what its windows show.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PcdState {
    /// Each half (left, right) one large portal.
    pub joined: [bool; 2],
    /// The medium portals (left to right) with their two windows under the page.
    pub windowed: [bool; 4],
    /// The windows' formats.
    pub minis: [[Format; 2]; 4],
    /// MENU is open: the formats over the portals.
    pub menu: bool,
    /// The format picked from MENU, to put in the portal tapped next.
    pub pick: Option<Format>,
    /// The touch last pressed and when (seconds; its highlight).
    pub pressed: Option<(Touch, f32)>,
}

impl Default for PcdState {
    fn default() -> Self {
        Self {
            joined: [false; 2],
            // The tactical situation display's portal with its windows: the flight
            // instruments and the threats; the others full height.
            windowed: [true, false, false, false],
            minis: [
                [Format::Adi, Format::Tews],
                [Format::Eng, Format::Fuel],
                [Format::Icaws, Format::Cni],
                [Format::Fcs, Format::Eng],
            ],
            menu: false,
            pick: None,
            pressed: None,
        }
    }
}

/// What a touch on the display does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    /// A portal's button: its avionics side's bezel button.
    Osb(MfdSide, u8),
    /// Join a half's two portals into one, or split it.
    Join(usize),
    Split(usize),
    /// A medium portal's windows open or shut.
    Windows(usize),
    /// A window: its format up in its portal.
    Mini(usize, usize),
    Menu,
    /// A format picked from MENU.
    Pick(Format),
    /// The picked format into the portal there.
    Place(usize),
    Swap,
    /// A format up on the right portal (the bar's ICAWS).
    Show(Format),
    Action(Action),
    /// A weapon on the stores page: its station (`stealth_sim::SELECT_GUN` the gun) selected.
    Weapon(u8),
}

/// The touch zones of the frame drawn last.
#[derive(Resource, Debug, Default, Clone)]
pub struct TouchMap {
    pub zones: Vec<(Area, Touch)>,
}

impl TouchMap {
    /// What lies at a point of the display (units); the last zone drawn wins (they overlap:
    /// a portal's buttons over its page).
    pub fn at(&self, p: Vec2) -> Option<Touch> {
        self.zones.iter().rev().find(|(a, _)| inside(a, p)).map(|z| z.1)
    }
}

/// A touch on the display at `uv` (0..1 across, 0..1 down).
#[derive(Message, Debug, Clone, Copy)]
pub struct PcdTouch {
    pub uv: Vec2,
}

/// A portal: its avionics side, where it starts (the medium portal's place, 0..4), large or
/// not, its area and its page's and windows' areas (units).
#[derive(Debug, Clone, PartialEq)]
pub struct Portal {
    pub side: MfdSide,
    pub pos: usize,
    pub large: bool,
    pub area: Area,
    pub page: Area,
    pub windows: Option<[Area; 2]>,
}

impl PcdState {
    /// The portals, left to right.
    pub fn portals(&self) -> Vec<Portal> {
        let (w, h, top) = (PAGE_W as f32, PORTAL_H as f32, BAR as f32);
        let mut out = Vec::new();
        for half in 0..2 {
            if self.joined[half] {
                let pos = 2 * half;
                let area = [pos as f32 * w, top, 2.0 * w, h];
                out.push(Portal {
                    side: SIDES[pos],
                    pos,
                    large: true,
                    area,
                    page: area,
                    windows: None,
                });
                continue;
            }
            for pos in [2 * half, 2 * half + 1] {
                let area = [pos as f32 * w, top, w, h];
                let (page, windows) = if self.windowed[pos] {
                    let ph = WINDOWED_H as f32;
                    let wh = h - ph;
                    let ww = w / 2.0;
                    (
                        [area[0], top, w, ph],
                        Some([[area[0], top + ph, ww, wh], [area[0] + ww, top + ph, ww, wh]]),
                    )
                } else {
                    (area, None)
                };
                out.push(Portal { side: SIDES[pos], pos, large: false, area, page, windows });
            }
        }
        out
    }

    /// The portal showing avionics side `side`, if one does.
    pub fn portal_of(&self, side: MfdSide) -> Option<Portal> {
        self.portals().into_iter().find(|p| p.side == side)
    }
}

/// The page canvas of a portal, filling it texel for texel: an MFD page 231 units wide (scale 2
/// in a medium portal, 4 in a large one) and the portal's height. A large portal's page is
/// twice the size, its writing not (`Canvas::text_scale`); a page that lays itself out on any
/// canvas (`any`, `pages::any_size`) has the large portal's whole width at scale 2.
fn page_canvas(p: &Portal, any: bool) -> Canvas {
    if p.large && any {
        return Canvas::scaled(p.page[2] as usize, p.page[3] as usize, SCALE);
    }
    let scale = if p.large { 2 * SCALE } else { SCALE };
    let h = (p.page[3] as usize * SCALE) / scale;
    let mut c = Canvas::scaled(PAGE_W, h, scale);
    c.text_scale = SCALE as f32 / scale as f32;
    c
}

/// Copies a canvas' texels into `dst` at a point of `dst` (its units).
fn put_texels(dst: &mut Canvas, src: &Canvas, at: Vec2) {
    let (dx, dy) = ((at.x as usize) * dst.scale, (at.y as usize) * dst.scale);
    let (sw, dw) = (src.pw(), dst.pw());
    let w = sw.min(dw.saturating_sub(dx));
    for (row, line) in src.px.chunks_exact(sw).enumerate() {
        let y = dy + row;
        if y >= dst.ph() {
            break;
        }
        dst.px[y * dw + dx..y * dw + dx + w].copy_from_slice(&line[..w]);
    }
}

/// What the top bar shows besides the avionics' own: the autopilot and the cautions.
#[derive(Debug, Clone, Default)]
pub struct Bar {
    pub autopilot: bool,
    pub cautions: usize,
    pub warning: bool,
}

/// Draws the display: the bar, the portals' pages (the avionics' and the own formats), their
/// windows and frames, MENU's formats; the touch zones into `map`. `now`: seconds (the touch
/// highlight); `see_through`: a pod's live picture shows through a portal (index 0 there).
#[allow(clippy::too_many_arguments)]
pub fn draw(
    c: &mut Canvas,
    p: &MfdParams,
    s: &PcdState,
    bar: &Bar,
    art: &CockpitArt,
    fonts: &Fonts,
    map: &mut TouchMap,
    now: f32,
) {
    map.zones.clear();
    c.reset_clip();
    c.clear(BLACK);
    let ac = p.aircraft.single().ok();
    let pressed = s.pressed.filter(|(_, t)| now - t < PRESS_SHOW).map(|p| p.0);
    for portal in s.portals() {
        // The page: the avionics' format on this portal's side, on the whole page if it lays
        // itself out on any height, else the MFD page in its middle.
        let f = p.state.av.format(portal.side);
        let mut page = page_canvas(&portal, pages::any_size(f, &p.state.av));
        if full_height(p.state.av.format(portal.side)) {
            crate::avionics::draw_full(p, portal.side, &mut page, art, fonts);
        } else {
            crate::avionics::draw(p, portal.side, &mut page, art, fonts);
        }
        put_texels(c, &page, Vec2::new(portal.page[0], portal.page[1]));
        let k = portal.page[2] / page.w as f32;
        let to_display =
            |[x, y, w, h]: [f32; 4]| [portal.page[0] + x * k, portal.page[1] + y * k, w * k, h * k];
        // The stores page's weapons: a touch selects one (under the bezel labels' buttons).
        let av = &p.state.av;
        if f == Format::Sms && !av.sms_ord && av.menu(portal.side).is_none() {
            for (a, station) in super::sms::zones(&p.stores, page.w as f32, page.h as f32) {
                let (a, t) = (to_display(a), Touch::Weapon(station));
                if pressed == Some(t) {
                    c.frame(Vec2::new(a[0], a[1]), Vec2::new(a[0] + a[2], a[1] + a[3]), 1.0, WHITE);
                }
                map.zones.push((a, t));
            }
        }
        // Its buttons: the bezel labels' boxes, a little larger to touch.
        for (slot, [x, y, w, h], _) in
            crate::avionics::label_boxes(page.w, page.h, page.text_scale, portal.side, &p.state)
        {
            let a = [
                portal.page[0] + (x as f32 - 2.0) * k,
                portal.page[1] + (y as f32 - 2.0) * k,
                (w as f32 + 4.0) * k,
                (h as f32 + 4.0) * k,
            ];
            let t = Touch::Osb(portal.side, slot);
            if pressed == Some(t) {
                c.frame(Vec2::new(a[0], a[1]), Vec2::new(a[0] + a[2], a[1] + a[3]), 1.0, WHITE);
            }
            map.zones.push((a, t));
        }
        // The windows under the page.
        if let Some(windows) = portal.windows {
            for (i, w) in windows.iter().enumerate() {
                let mut mini =
                    Canvas::scaled((w[2] as usize).max(1), (w[3] as usize).max(1), SCALE);
                let f = s.minis[portal.pos][i];
                pages::draw_own(p, f, &mut mini, ac, false);
                put_texels(c, &mini, Vec2::new(w[0], w[1]));
                c.frame(
                    Vec2::new(w[0] + 0.5, w[1] + 0.5),
                    Vec2::new(w[0] + w[2] - 0.5, w[1] + w[3] - 0.5),
                    1.0,
                    GREY,
                );
                map.zones.push((*w, Touch::Mini(portal.pos, i)));
            }
        }
        chrome(c, s, &portal, map, pressed);
    }
    draw_bar(c, p, s, bar, map, pressed);
    if s.menu {
        menu(c, p, map);
    } else if let Some(f) = s.pick {
        // The picked format waits for a portal: each one a target.
        for portal in s.portals() {
            let a = portal.area;
            c.frame(
                Vec2::new(a[0] + 2.0, a[1] + 2.0),
                Vec2::new(a[0] + a[2] - 2.0, a[1] + a[3] - 2.0),
                2.0,
                AMBER,
            );
            let msg = format!("{} HERE", f.f35_label());
            text(c, a[0] + a[2] / 2.0, a[1] + a[3] / 2.0, &msg, 10.0, AMBER, Align::Centre);
            map.zones.push((a, Touch::Place(portal.pos)));
        }
    }
}

/// A menu scene's display (`menu_scene::duel`): the pages by `page` (the portal's place, its
/// canvas) in the portals of `s`, their frames, and the bar's buttons with the flight's heading
/// (rad), speed (knots) and the missiles left.
pub fn draw_scene(
    c: &mut Canvas,
    s: &PcdState,
    (heading, knots, missiles, secs): (f32, f32, u32, u32),
    mut page: impl FnMut(usize, &mut Canvas),
) {
    let mut map = TouchMap::default();
    c.reset_clip();
    c.clear(BLACK);
    for portal in s.portals() {
        let mut pc = page_canvas(&portal, false);
        page(portal.pos, &mut pc);
        put_texels(c, &pc, Vec2::new(portal.page[0], portal.page[1]));
        chrome(c, s, &portal, &mut map, None);
    }
    let h = BAR as f32;
    c.stroke(Vec2::new(0.0, h - 0.5), Vec2::new(UNITS.0 as f32, h - 0.5), 1.0, CYAN);
    let rows = [
        [("TOT", "12.8".to_string()), ("MRM", missiles.to_string())],
        [("INT", "12.8".to_string()), ("SRM", "2".to_string())],
        [("EXT", "0.0".to_string()), ("A-G", "0".to_string())],
    ];
    for (row, [(a, v), (b, n)]) in rows.into_iter().enumerate() {
        let y = 6.0 + 9.0 * row as f32;
        text(c, 4.0, y, a, 6.0, GREEN, Align::Left);
        text(c, 46.0, y, &v, 6.0, WHITE, Align::Right);
        text(c, 62.0, y, &n, 6.0, WHITE, Align::Right);
        text(c, 65.0, y, b, 6.0, GREEN, Align::Left);
    }
    text(c, 251.0, 11.0, "ICAWS", 9.0, GREEN, Align::Centre);
    text(c, 251.0, 22.0, "0", 7.0, GREEN, Align::Centre);
    for (x, w, label) in [
        (300.0, 30.0, "AP"),
        (338.0, 52.0, "SWAP"),
        (622.0, 48.0, "MENU"),
        (836.0, 48.0, "A/A"),
    ] {
        button(c, &mut map, [x, 5.0, w, 22.0], label, Touch::Menu, false, None, 7.0);
    }
    for (k, (name, freq)) in [("1", "251.00"), ("2", "305.55")].into_iter().enumerate() {
        let x = 420.0 + 56.0 * k as f32;
        c.circle(x, 13.0, 8.0, CYAN);
        text(c, x, 13.0, name, 6.0, WHITE, Align::Centre);
        text(c, x, 27.0, freq, 5.5, GREEN, Align::Centre);
    }
    text(c, 500.0, 8.0, "NAV", 6.0, GREEN, Align::Left);
    text(c, 500.0, 20.0, "TCN 73X", 6.0, WHITE, Align::Left);
    text(c, 582.0, 8.0, "RECORD", 6.0, AMBER, Align::Centre);
    let clock = format!("0:{:02}:{:02}", secs / 60 % 60, secs % 60);
    text(c, 582.0, 20.0, &clock, 6.0, WHITE, Align::Centre);
    let hdg = heading.to_degrees().rem_euclid(360.0);
    text(c, 690.0, 8.0, &format!("HDG {hdg:03.0}"), 6.0, WHITE, Align::Left);
    text(c, 690.0, 20.0, &format!("SPD {knots:.0}"), 6.0, WHITE, Align::Left);
    text(c, 756.0, 8.0, "MAN", 6.0, GREEN, Align::Left);
    text(c, 756.0, 20.0, "GCAS AUTO", 6.0, GREEN, Align::Left);
}

/// The formats drawn on a portal's whole page (the own ones, the situation display, the
/// stores' and the ground map, `AvionicsState::gm_page`); the A-A radar's and the pod's keep
/// the MFD page's shape in the portal's middle.
fn full_height(f: Format) -> bool {
    pages::has(f) && !matches!(f, Format::Fcr | Format::Tgp)
}

/// The page (its canvas' units) of the first portal showing the ground map, which its picture
/// fills, if one does.
pub fn gm_page(s: &PcdState, av: &crate::avionics::AvionicsState) -> Option<Vec2> {
    let q = s.portals().into_iter().find(|q| av.format(q.side) == Format::Gm)?;
    let c = page_canvas(&q, false);
    Some(Vec2::new(c.w as f32, c.h as f32))
}

/// Where the pod's live picture shows on the display (fractions of it: the page of the first
/// portal showing the pod), None if none does.
pub fn pod_area(s: &PcdState, mfd: &crate::mfd::MfdState) -> Option<Rect> {
    let q = s.portals().into_iter().find(|q| mfd.camera_on(q.side))?;
    let (w, h) = (UNITS.0 as f32, UNITS.1 as f32);
    let a = q.page;
    Some(Rect::new(a[0] / w, a[1] / h, (a[0] + a[2]) / w, (a[1] + a[3]) / h))
}

/// The radar's ground map under the portals showing it (each portal's picture where its page
/// is), else None.
pub fn backdrop(
    p: &MfdParams,
    s: &PcdState,
    prev: Option<std::sync::Arc<crate::canvas::Picture>>,
) -> Option<std::sync::Arc<crate::canvas::Picture>> {
    let gm: Vec<Portal> =
        s.portals().into_iter().filter(|q| p.state.av.format(q.side) == Format::Gm).collect();
    if gm.is_empty() {
        return None;
    }
    let mut rgba = prev
        .and_then(|b| std::sync::Arc::try_unwrap(b).ok())
        .filter(|b| b.w == TEXELS.0 && b.h == TEXELS.1)
        .map(|b| b.rgba)
        .unwrap_or_else(|| vec![0; TEXELS.0 * TEXELS.1 * 4]);
    rgba.fill(0);
    for q in gm {
        let page = page_canvas(&q, false);
        let Some(pic) =
            crate::avionics::gm_backdrop(p, q.side, None, page.pw(), page.ph(), page.scale as f32)
        else {
            continue;
        };
        let (x0, y0) = (q.page[0] as usize * SCALE, q.page[1] as usize * SCALE);
        let row = pic.w * 4;
        // Opaque all over its page (black where the picture has nothing): the pod's picture
        // behind the display must not show through it.
        for (y, line) in pic.rgba.chunks_exact(row).enumerate() {
            let at = ((y0 + y) * TEXELS.0 + x0) * 4;
            if at + row <= rgba.len() {
                let out = &mut rgba[at..at + row];
                out.copy_from_slice(line);
                out.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
            }
        }
    }
    Some(std::sync::Arc::new(crate::canvas::Picture { w: TEXELS.0, h: TEXELS.1, rgba }))
}

/// Where the display is see-through (its texels, row by row): the page of the portal showing
/// the pod's picture, the rest opaque (the ground map's backdrop shows there).
pub fn see_through(area: Rect) -> Vec<bool> {
    let (w, h) = (TEXELS.0, TEXELS.1);
    let x0 = (area.min.x * w as f32).round() as usize;
    let x1 = ((area.max.x * w as f32).round() as usize).min(w);
    let y0 = (area.min.y * h as f32).round() as usize;
    let y1 = ((area.max.y * h as f32).round() as usize).min(h);
    let mut mask = vec![false; w * h];
    for y in y0..y1 {
        mask[y * w + x0..y * w + x1.max(x0)].fill(true);
    }
    mask
}

/// Test aid `SM89_F35_PNG=<dir>`: the display as drawn, its ground map under it, to
/// `<dir>/f35_pcd_<n>.png` once a second (n counting the seconds from the first).
pub fn dump_png(tex: &crate::canvas::CanvasTexture, palette: &crate::palette::Palette) {
    use std::sync::Mutex;
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let Ok(dir) = std::env::var("SM89_F35_PNG") else { return };
    let Ok(mut last) = LAST.lock() else { return };
    let now = std::time::Instant::now();
    if last.is_some_and(|l| now.duration_since(l).as_secs_f32() < 1.0) {
        return;
    }
    *last = Some(now);
    let c = &tex.canvas;
    let mut px = Vec::with_capacity(c.px.len() * 3);
    for (i, &v) in c.px.iter().enumerate() {
        let rgb = match tex.backdrop.as_ref().filter(|_| v == 0) {
            Some(b) if b.rgba.len() >= (i + 1) * 4 => {
                [b.rgba[i * 4], b.rgba[i * 4 + 1], b.rgba[i * 4 + 2]]
            }
            _ => {
                let s = palette.color(v).to_srgba();
                [(s.red * 255.0) as u8, (s.green * 255.0) as u8, (s.blue * 255.0) as u8]
            }
        };
        px.extend_from_slice(&rgb);
    }
    if let Some(img) = image::RgbImage::from_raw(c.pw() as u32, c.ph() as u32, px) {
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let _ = img.save(format!("{dir}/f35_pcd_{n:03}.png"));
    }
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// A portal's frame, its join (or split) triangles in the bottom corners and the windows' icon
/// top left.
fn chrome(c: &mut Canvas, s: &PcdState, p: &Portal, map: &mut TouchMap, pressed: Option<Touch>) {
    let a = p.area;
    c.frame(
        Vec2::new(a[0] + 0.5, a[1] + 0.5),
        Vec2::new(a[0] + a[2] - 0.5, a[1] + a[3] - 0.5),
        1.0,
        CYAN,
    );
    let half = p.pos / 2;
    let size = 6.0;
    let bottom = a[1] + a[3] - 1.0;
    // A triangle pointing down in a corner: its tip at the bottom.
    let mut corner = |c: &mut Canvas, x: f32, t: Touch| {
        let tri = [
            Vec2::new(x - size / 2.0, bottom - size),
            Vec2::new(x + size / 2.0, bottom - size),
            Vec2::new(x, bottom),
        ];
        let col = if pressed == Some(t) { WHITE } else { CYAN };
        c.triangle(tri, col);
        map.zones.push(([x - size, bottom - 2.0 * size, 2.0 * size, 2.0 * size], t));
    };
    if p.large {
        corner(c, a[0] + size, Touch::Split(half));
        corner(c, a[0] + a[2] - size, Touch::Split(half));
    } else {
        // Towards the other portal of its half.
        let x = if p.pos % 2 == 0 { a[0] + a[2] - size } else { a[0] + size };
        corner(c, x, Touch::Join(half));
        // The windows' icon: two little boxes under a bigger one.
        let (x0, y0) = (a[0] + 2.0, a[1] + 2.0);
        let t = Touch::Windows(p.pos);
        let col = if s.windowed[p.pos] || pressed == Some(t) { WHITE } else { CYAN };
        c.frame(Vec2::new(x0, y0), Vec2::new(x0 + 7.0, y0 + 4.0), 1.0, col);
        c.frame(Vec2::new(x0, y0 + 5.0), Vec2::new(x0 + 3.0, y0 + 7.0), 1.0, col);
        c.frame(Vec2::new(x0 + 4.0, y0 + 5.0), Vec2::new(x0 + 7.0, y0 + 7.0), 1.0, col);
        map.zones.push(([a[0], a[1], 12.0, 12.0], t));
    }
}

/// A box of the bar: framed, its touch zone if it is a button (lit while it is on or pressed).
#[allow(clippy::too_many_arguments)]
fn button(
    c: &mut Canvas,
    map: &mut TouchMap,
    a: Area,
    label: &str,
    t: Touch,
    on: bool,
    pressed: Option<Touch>,
    th: f32,
) {
    let lit = on || pressed == Some(t);
    if lit {
        c.fill_rect(a[0] as i32, a[1] as i32, a[2] as i32, a[3] as i32, CYAN);
    }
    c.frame(Vec2::new(a[0], a[1]), Vec2::new(a[0] + a[2], a[1] + a[3]), 1.0, CYAN);
    text(
        c,
        a[0] + a[2] / 2.0,
        a[1] + a[3] / 2.0,
        label,
        th,
        if lit { BLACK } else { CYAN },
        Align::Centre,
    );
    map.zones.push((a, t));
}

/// The top bar, left to right: the fuel (total, internal, external), the weapons left, the
/// aircraft with its gear and bay doors, ICAWS, the autopilot, SWAP, the radios and the
/// navigation aid, the recorder's clock, MENU, the master mode, then the mission's clock and
/// the wind.
fn draw_bar(
    c: &mut Canvas,
    p: &MfdParams,
    s: &PcdState,
    bar: &Bar,
    map: &mut TouchMap,
    pressed: Option<Touch>,
) {
    let _ = s;
    let h = BAR as f32;
    let th = 7.0;
    c.fill_rect(0, 0, UNITS.0 as i32, BAR as i32, BLACK);
    c.stroke(Vec2::new(0.0, h - 0.5), Vec2::new(UNITS.0 as f32, h - 0.5), 1.0, CYAN);
    let ac = p.aircraft.single().ok().map(|(a, _)| a);
    // The fuel (thousands of lb).
    let fuel = ac.map_or(0.0, |a| a.fuel.max(0.0));
    let int = ac.map_or(0.0, |a| a.internal_fuel());
    let k = |v: f32| format!("{:.1}", v / 1000.0);
    for (row, (name, v)) in
        [("TOT", k(fuel)), ("INT", k(int)), ("EXT", k(fuel - int))].into_iter().enumerate()
    {
        let y = 6.0 + 9.0 * row as f32;
        text(c, 4.0, y, name, 6.0, GREEN, Align::Left);
        text(c, 46.0, y, &v, 6.0, WHITE, Align::Right);
    }
    // The weapons: air-to-air missiles by kind, the gun's rounds, the air-to-ground stores.
    let mut mrm = 0;
    let mut srm = 0;
    let mut ag = 0;
    for b in p.stores.bays.iter().filter(|b| !b.fuel_tank) {
        match b.short.as_str() {
            s if s.contains("120") || s.contains("AMR") => mrm += b.count,
            s if s.contains("9") && s.contains("AIM") || s.contains("SWD") => srm += b.count,
            _ if b.air_to_air => mrm += b.count,
            _ => ag += b.count,
        }
    }
    let gun = p.stores.gun_rounds.unwrap_or(0);
    for (row, (n, name)) in [(mrm, "MRM"), (srm, "SRM"), (ag as u32, "A-G")].into_iter().enumerate()
    {
        let y = 6.0 + 9.0 * row as f32;
        text(c, 62.0, y, &format!("{n}"), 6.0, WHITE, Align::Right);
        text(c, 65.0, y, name, 6.0, GREEN, Align::Left);
    }
    text(c, 112.0, 6.0, &format!("{gun}"), 6.0, WHITE, Align::Right);
    text(c, 112.0, 15.0, "GUN", 6.0, GREEN, Align::Right);
    // The aircraft from above: its gear and bay doors.
    let o = Vec2::new(150.0, 15.0);
    let jet = [(0.0, -11.0), (3.0, -2.0), (9.0, 4.0), (3.0, 5.0), (5.0, 10.0), (0.0, 9.0)];
    let mut pts: Vec<Vec2> = jet.iter().map(|&(x, y)| o + Vec2::new(x, y)).collect();
    pts.extend(jet.iter().rev().map(|&(x, y)| o + Vec2::new(-x, y)));
    c.polyline(&pts, 1.0, GREEN);
    if let Some(a) = ac {
        if a.gear_down {
            text(c, 176.0, 8.0, "GEAR", 5.5, GREEN, Align::Left);
        }
        if a.bay_open {
            text(c, 176.0, 18.0, "DOORS", 5.5, AMBER, Align::Left);
        }
    }
    // ICAWS: the cautions and warnings on the list (a tap puts the list up).
    let col = if bar.warning {
        pages::RED
    } else if bar.cautions > 0 {
        AMBER
    } else {
        GREEN
    };
    let a = [214.0, 4.0, 74.0, 24.0];
    text(c, a[0] + a[2] / 2.0, 11.0, "ICAWS", 9.0, col, Align::Centre);
    text(c, a[0] + a[2] / 2.0, 22.0, &format!("{}", bar.cautions), 7.0, col, Align::Centre);
    map.zones.push((a, Touch::Show(Format::Icaws)));
    // The autopilot, SWAP.
    button(
        c,
        map,
        [300.0, 5.0, 30.0, 22.0],
        "AP",
        Touch::Action(Action::Autopilot),
        bar.autopilot,
        pressed,
        th,
    );
    button(c, map, [338.0, 5.0, 52.0, 22.0], "SWAP", Touch::Swap, false, pressed, th);
    // The radios and the navigation aid.
    for (k, (name, freq)) in [("COM1", "251.00"), ("COM2", "305.55")].into_iter().enumerate() {
        let x = 420.0 + 56.0 * k as f32;
        c.circle(x, 13.0, 8.0, CYAN);
        text(c, x, 13.0, &name[3..], 6.0, WHITE, Align::Centre);
        text(c, x, 27.0, freq, 5.5, GREEN, Align::Centre);
    }
    text(c, 500.0, 8.0, "NAV", 6.0, GREEN, Align::Left);
    text(c, 500.0, 20.0, "TCN 73X", 6.0, WHITE, Align::Left);
    // The recorder's clock: the mission's time.
    let (hh, mm, ss) = crate::mfd::hms(p.clock.elapsed.unwrap_or(0.0));
    text(c, 582.0, 8.0, "RECORD", 6.0, AMBER, Align::Centre);
    text(c, 582.0, 20.0, &format!("{hh}:{mm:02}:{ss:02}"), 6.0, WHITE, Align::Centre);
    button(
        c,
        map,
        [622.0, 5.0, 48.0, 22.0],
        "MENU",
        Touch::Menu,
        s.menu || s.pick.is_some(),
        pressed,
        th,
    );
    // The steering, the modes and the time and wind on the right.
    if let Some(a) = ac {
        let (hdg, ..) = a.euler();
        text(
            c,
            690.0,
            8.0,
            &format!("HDG {:03.0}", hdg.to_degrees().rem_euclid(360.0)),
            6.0,
            WHITE,
            Align::Left,
        );
        text(c, 690.0, 20.0, &format!("SPD {:.0}", a.knots()), 6.0, WHITE, Align::Left);
        let ap = if a.autopilot() { "ALT HOLD" } else { "MAN" };
        text(c, 756.0, 8.0, ap, 6.0, GREEN, Align::Left);
        text(c, 756.0, 20.0, "GCAS AUTO", 6.0, GREEN, Align::Left);
    }
    // The master mode: a touch steps NAV, A/A, A/S (the HUD's modes).
    button(
        c,
        map,
        [836.0, 5.0, 48.0, 22.0],
        master_mode(&p.state),
        Touch::Action(Action::HudMode),
        false,
        pressed,
        th,
    );
    let wind = p.weather.as_deref().zip(ac).map_or(0.0, |(w, a)| {
        let air =
            w.mean_air(a.altitude - a.ground_altitude) + Vec3::new(w.outflow.x, 0.0, -w.outflow.y);
        air.xz().length() / crate::wind::KNOT_MS
    });
    text(c, 920.0, 8.0, &format!("{hh:02}:{mm:02}"), 6.0, WHITE, Align::Right);
    text(c, 920.0, 20.0, &format!("W {wind:.0}"), 6.0, WHITE, Align::Right);
}

/// The master mode's name as the F-35's displays show it.
pub fn master_mode(s: &crate::mfd::MfdState) -> &'static str {
    if s.air {
        "A/A"
    } else if s.ground {
        "A/S"
    } else {
        "NAV"
    }
}

/// MENU: the formats in a grid over the portals (a tap picks one), CANCEL under them.
fn menu(c: &mut Canvas, p: &MfdParams, map: &mut TouchMap) {
    let formats: Vec<Format> =
        crate::avionics::ALL_FORMATS.into_iter().filter(|f| p.state.av.offered(*f)).collect();
    let (cols, bw, bh, gap) = (5usize, 110.0, 44.0, 12.0);
    let rows = formats.len().div_ceil(cols);
    let width = cols as f32 * (bw + gap) - gap;
    let height = (rows + 1) as f32 * (bh + gap) - gap;
    let x0 = (UNITS.0 as f32 - width) / 2.0;
    let y0 = BAR as f32 + (PORTAL_H as f32 - height) / 2.0;
    c.fill_rect(
        (x0 - 10.0) as i32,
        (y0 - 10.0) as i32,
        (width + 20.0) as i32,
        (height + 20.0) as i32,
        BLACK,
    );
    c.frame(
        Vec2::new(x0 - 10.0, y0 - 10.0),
        Vec2::new(x0 + width + 10.0, y0 + height + 10.0),
        1.5,
        CYAN,
    );
    for (i, f) in formats.iter().enumerate() {
        let a = [x0 + (i % cols) as f32 * (bw + gap), y0 + (i / cols) as f32 * (bh + gap), bw, bh];
        c.frame(Vec2::new(a[0], a[1]), Vec2::new(a[0] + a[2], a[1] + a[3]), 1.0, CYAN);
        text(c, a[0] + bw / 2.0, a[1] + bh / 2.0, f.f35_label(), 12.0, WHITE, Align::Centre);
        map.zones.push((a, Touch::Pick(*f)));
    }
    let a = [x0 + width / 2.0 - bw / 2.0, y0 + rows as f32 * (bh + gap), bw, bh];
    c.frame(Vec2::new(a[0], a[1]), Vec2::new(a[0] + a[2], a[1] + a[3]), 1.0, AMBER);
    text(c, a[0] + bw / 2.0, a[1] + bh / 2.0, "CANCEL", 11.0, AMBER, Align::Centre);
    map.zones.push((a, Touch::Menu));
}

/// What a touch does to the display's own state, and the avionics' commands and actions it
/// sends (the caller sends them).
pub fn touch(
    t: Touch,
    s: &mut PcdState,
    av: &crate::avionics::AvionicsState,
    now: f32,
) -> Vec<Effect> {
    s.pressed = Some((t, now));
    let mut out = Vec::new();
    match t {
        Touch::Osb(side, slot) => out.push(Effect::Osb(side, slot)),
        Touch::Join(half) => s.joined[half] = true,
        Touch::Split(half) => s.joined[half] = false,
        Touch::Windows(pos) => s.windowed[pos] = !s.windowed[pos],
        Touch::Mini(pos, i) => {
            let f = s.minis[pos][i];
            // The window and the portal change places when the portal's format can go in a window.
            let side = s
                .portals()
                .into_iter()
                .find(|p| p.pos == pos || (p.large && p.pos == pos & !1))
                .map(|p| p.side);
            if let Some(side) = side {
                let now_up = av.format(side);
                if pages::MINIS.contains(&now_up) {
                    s.minis[pos][i] = now_up;
                }
                out.push(Effect::Format(side, f));
            }
        }
        Touch::Menu => {
            s.menu = !s.menu;
            s.pick = None;
        }
        Touch::Pick(f) => {
            s.menu = false;
            s.pick = Some(f);
        }
        Touch::Place(pos) => {
            if let Some(f) = s.pick.take()
                && let Some(p) = s.portals().into_iter().find(|p| p.pos == pos)
            {
                out.push(Effect::Format(p.side, f));
            }
        }
        Touch::Swap => {
            // The halves change places: their splits and windows, and their formats (an MFD's
            // format put on another swaps the two).
            s.joined.swap(0, 1);
            s.windowed = [s.windowed[2], s.windowed[3], s.windowed[0], s.windowed[1]];
            s.minis = [s.minis[2], s.minis[3], s.minis[0], s.minis[1]];
            out.push(Effect::Format(MfdSide::Left, av.format(MfdSide::Fourth)));
            out.push(Effect::Format(MfdSide::Third, av.format(MfdSide::Right)));
        }
        Touch::Show(f) => {
            let right = s.portals().last().map_or(MfdSide::Right, |p| p.side);
            out.push(Effect::Format(right, f));
        }
        Touch::Action(a) => out.push(Effect::Action(a)),
        Touch::Weapon(station) => out.push(Effect::Select(station)),
    }
    out
}

/// What a touch asks of the avionics and the controls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    Osb(MfdSide, u8),
    Format(MfdSide, Format),
    Action(Action),
    /// Select the weapon on a station (`combat::SelectStation`).
    Select(u8),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The portals tile the display under the bar in every split, each side once.
    #[test]
    fn portals_tile_the_display() {
        for joined in [[false, false], [true, false], [false, true], [true, true]] {
            for windowed in [[false; 4], [true; 4], [true, false, true, false]] {
                let s = PcdState { joined, windowed, ..Default::default() };
                let ps = s.portals();
                let area: f32 = ps.iter().map(|p| p.area[2] * p.area[3]).sum();
                assert_eq!(area, (UNITS.0 * PORTAL_H) as f32, "{joined:?}");
                let mut sides: Vec<MfdSide> = ps.iter().map(|p| p.side).collect();
                sides.dedup();
                assert_eq!(sides.len(), ps.len());
                for p in &ps {
                    // The page fills its portal texel for texel.
                    for any in [false, true] {
                        let c = page_canvas(p, any);
                        assert_eq!(
                            (c.pw(), c.ph()),
                            ((p.page[2] as usize) * SCALE, (p.page[3] as usize) * SCALE)
                        );
                    }
                    if let Some(w) = p.windows {
                        assert!(!p.large);
                        assert_eq!(w[0][1], p.page[1] + p.page[3]);
                    }
                }
            }
        }
    }

    /// Join, split, windows, MENU and a pick, and SWAP: the state and the effects.
    #[test]
    fn touches_change_the_display() {
        let mut av = crate::avionics::AvionicsState::default();
        av.aircraft = crate::aircraft::AircraftKind::F35C;
        let mut s = PcdState::default();
        assert!(touch(Touch::Join(1), &mut s, &av, 0.0).is_empty());
        assert_eq!(s.portals().len(), 3);
        touch(Touch::Split(1), &mut s, &av, 0.0);
        assert_eq!(s.portals().len(), 4);
        touch(Touch::Windows(1), &mut s, &av, 0.0);
        assert!(s.windowed[1]);
        touch(Touch::Menu, &mut s, &av, 0.0);
        assert!(s.menu);
        touch(Touch::Pick(Format::Fuel), &mut s, &av, 0.0);
        assert_eq!((s.menu, s.pick), (false, Some(Format::Fuel)));
        assert_eq!(
            touch(Touch::Place(2), &mut s, &av, 0.0),
            vec![Effect::Format(MfdSide::Fourth, Format::Fuel)]
        );
        assert_eq!(s.pick, None);
        let before = s.clone();
        let fx = touch(Touch::Swap, &mut s, &av, 0.0);
        assert_eq!(fx.len(), 2);
        assert_eq!(
            s.windowed,
            [before.windowed[2], before.windowed[3], before.windowed[0], before.windowed[1]]
        );
        let map = TouchMap {
            zones: vec![
                ([0.0, 0.0, 10.0, 10.0], Touch::Menu),
                ([5.0, 5.0, 10.0, 10.0], Touch::Swap),
            ],
        };
        assert_eq!(map.at(Vec2::new(6.0, 6.0)), Some(Touch::Swap));
        assert_eq!(map.at(Vec2::new(1.0, 1.0)), Some(Touch::Menu));
        assert_eq!(map.at(Vec2::new(30.0, 1.0)), None);
    }
}
