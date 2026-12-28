//! The livery editor: the aircraft in the middle of a window (`view`), painted with the pointer
//! using the tools beside it (`ui`). This is what is being painted: the livery's layers, the
//! tools and the strokes.

use std::sync::Arc;

use bevy::prelude::*;
use bevy_egui::egui;
use stealth_livery::font::{Font, lettering};
use stealth_livery::format::{
    Camo, Facing, Fill, Layer, MAX_NAME, Mark, Pattern, Place, Stripe, Stroke, Text,
};
use stealth_livery::{Catalogue, Colour, Images, Insignia, Livery};

use super::body::Body;
use super::store;
use super::wardrobe::{Liveries, Pick};
use crate::aircraft::AircraftKind;

pub(super) mod ui;
pub(super) mod view;
mod way;

pub use view::EditorCamera;

/// Steps UNDO goes back at most.
const UNDO: usize = 100;
/// A stroke's points are this share of the brush's radius apart; after this many the stroke goes
/// on as a new layer (each layer is painted over the whole of its reach).
const SPACING: f32 = 0.4;
const STROKE_POINTS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    /// Turns the aircraft (the right mouse button does so with every tool).
    Turn,
    Brush,
    Eraser,
    /// Draws straight stripes.
    Stripe,
    /// Fills the panel clicked.
    Panel,
    /// Fills the whole aircraft or a side of it.
    Fill,
    Camo,
    Text,
    Mark,
    /// Takes the colour clicked.
    Pick,
}

impl Tool {
    pub const ALL: [Tool; 10] = [
        Tool::Brush,
        Tool::Eraser,
        Tool::Stripe,
        Tool::Panel,
        Tool::Fill,
        Tool::Camo,
        Tool::Text,
        Tool::Mark,
        Tool::Pick,
        Tool::Turn,
    ];
}

/// The tools' settings.
pub(super) struct Kit {
    pub tool: Tool,
    /// The tool before `Pick`, taken up again after it.
    pub before: Tool,
    pub colour: [u8; 3],
    /// Everything done on one side is done on the other too.
    pub mirror: bool,
    /// The brush's and the eraser's radius (metres).
    pub radius: f32,
    /// How far their strokes are smoothed (percent): from not at all to a straight line.
    pub smooth: f32,
    /// The stripes' thickness (metres) and their angle in the picture: from level, turned to the
    /// right (degrees).
    pub stripe_width: f32,
    pub stripe_angle: f32,
    /// They follow the hull; else they are projected on it.
    pub stripe_hull: bool,
    /// What `Fill` and `Camo` cover.
    pub facing: Option<Facing>,
    pub camo: Camo,
    pub text: String,
    pub font: Font,
    pub text_height: f32,
    pub mark: String,
    pub mark_size: f32,
    /// Texts and marks turned (degrees).
    pub turn: f32,
}

impl Default for Kit {
    fn default() -> Self {
        Self {
            tool: Tool::Brush,
            before: Tool::Brush,
            colour: [0x5b, 0x65, 0x4a],
            mirror: true,
            radius: 0.25,
            smooth: 0.0,
            stripe_width: 0.3,
            stripe_angle: 0.0,
            stripe_hull: false,
            facing: None,
            camo: Camo {
                pattern: Pattern::Blotch,
                colors: vec![Colour([0x4d, 0x5a, 0x3c]), Colour([0x6b, 0x5a, 0x42])],
                scale: 3.0,
                cover: 0.4,
                seed: 1,
                facing: None,
                mirror: false,
            },
            text: "89".into(),
            font: Font::Block,
            text_height: 0.6,
            mark: "us".into(),
            mark_size: 0.9,
            turn: 0.0,
        }
    }
}

/// The livery being painted.
pub(super) struct Work {
    pub livery: Livery,
    /// Its file, once saved.
    pub file: Option<String>,
    /// As it was last saved (or opened).
    saved: Livery,
    undo: Vec<Vec<Layer>>,
    redo: Vec<Vec<Layer>>,
    /// The stroke being painted.
    stroke: Option<Painting>,
    /// The player's own insignia there are to paint with (the livery has those it uses).
    pub pool: Images,
    /// The last thing painted did not fit (`Livery::check`).
    pub full: bool,
}

/// A stroke while it is painted.
struct Painting {
    /// Its last layer so far (the ones before are in the livery).
    now: Stroke,
    /// The spots it goes on at from there to the pointer, and whether each is apart from the one
    /// before: while the pointer goes on they change (`way::Way`).
    loose: Vec<(Spot, bool)>,
    /// The layers before it began.
    before: Vec<Layer>,
}

/// A point of the aircraft's surface: where, and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Spot {
    pub at: Vec3,
    pub normal: Vec3,
}

/// To the millimetre, which keeps the files short.
fn point(p: Vec3) -> [f32; 3] {
    p.to_array().map(|v| (v * 1000.0).round() / 1000.0)
}

/// A surface's direction as a stroke has it (`Stroke::normals`).
fn facing(normal: Vec3) -> [i8; 3] {
    (normal * 100.0).round().to_array().map(|v| v as i8)
}

impl Work {
    pub fn new(livery: Livery, file: Option<String>) -> Self {
        Self {
            saved: livery.clone(),
            pool: livery.images.clone(),
            livery,
            file,
            undo: vec![],
            redo: vec![],
            stroke: None,
            full: false,
        }
    }

    pub fn unsaved(&self) -> bool {
        self.livery != self.saved
    }

    /// Saved to `file`.
    pub fn keep(&mut self, file: String) {
        self.saved = self.livery.clone();
        self.file = Some(file);
    }

    /// The livery's insignia: those its layers use.
    fn take_images(&mut self) {
        let used = |id: &str| {
            let is = |l: &Layer| matches!(l, Layer::Mark(m) if m.id == id);
            self.livery.layers.iter().any(is)
        };
        let images = self.pool.iter().filter(|(id, _)| used(id));
        self.livery.images = images.map(|(id, i)| (id.clone(), i.clone())).collect();
    }

    /// Ends a step: `before` it the layers were these. Taken back if it doesn't fit.
    fn step(&mut self, before: Vec<Layer>) {
        if self.livery.layers == before {
            return;
        }
        self.take_images();
        self.full = self.livery.check().is_err();
        if self.full {
            self.livery.layers = before;
            self.take_images();
            return;
        }
        self.undo.push(before);
        if self.undo.len() > UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Paints a layer over the rest.
    pub fn paint(&mut self, layer: Layer) {
        let before = self.livery.layers.clone();
        // (Nothing shows under a coat all over.)
        if matches!(&layer, Layer::Fill(f) if f.facing.is_none() && f.panel.is_none()) {
            self.livery.layers.clear();
        }
        self.livery.layers.push(layer);
        self.step(before);
    }

    /// Paints the camouflage being chosen, which shows all over the aircraft before it is painted:
    /// what is saved is what is seen. The brush is next. False if it did not fit.
    pub fn paint_shown(&mut self, kit: &mut Kit) -> bool {
        if kit.tool != Tool::Camo {
            return true;
        }
        if let Some(l) = kit.coat() {
            self.paint(l);
        }
        kit.tool = Tool::Brush;
        !self.full
    }

    /// Starts over from these layers (one step for UNDO).
    pub fn replace(&mut self, layers: Vec<Layer>) {
        let before = std::mem::replace(&mut self.livery.layers, layers);
        self.step(before);
    }

    pub fn can_undo(&self) -> bool {
        self.stroke.is_none() && !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        self.stroke.is_none() && !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        if self.can_undo()
            && let Some(l) = self.undo.pop()
        {
            self.redo.push(std::mem::replace(&mut self.livery.layers, l));
            self.take_images();
        }
    }

    pub fn redo(&mut self) {
        if self.can_redo()
            && let Some(l) = self.redo.pop()
        {
            self.undo.push(std::mem::replace(&mut self.livery.layers, l));
            self.take_images();
        }
    }

    pub fn stroking(&self) -> bool {
        self.stroke.is_some()
    }

    /// The brush (`color`) or the eraser (None) at a spot: the stroke goes on there, or `apart`
    /// from where it was.
    pub fn stroke(
        &mut self,
        spot: Spot,
        color: Option<Colour>,
        radius: f32,
        mirror: bool,
        apart: bool,
    ) {
        let s = self.painting(color, radius, mirror);
        let done = go_on(&mut s.now, spot, apart);
        self.livery.layers.extend(done);
    }

    /// From there the stroke goes on at these spots (each `apart` or not) to the pointer, until
    /// it is given others: they are its own once the pointer is let go.
    pub fn loose(
        &mut self,
        spots: Vec<(Spot, bool)>,
        color: Option<Colour>,
        radius: f32,
        mirror: bool,
    ) {
        if self.stroking() || !spots.is_empty() {
            self.painting(color, radius, mirror).loose = spots;
        }
    }

    /// The stroke being painted, begun if there is none.
    fn painting(&mut self, color: Option<Colour>, radius: f32, mirror: bool) -> &mut Painting {
        self.stroke.get_or_insert_with(|| Painting {
            now: Stroke { color, radius, points: vec![], normals: vec![], mirror },
            loose: vec![],
            before: self.livery.layers.clone(),
        })
    }

    /// The pointer is let go: the stroke is one step.
    pub fn end_stroke(&mut self) {
        let rest = self.live();
        let Some(s) = self.stroke.take() else { return };
        self.livery.layers.extend(rest);
        self.step(s.before);
    }

    /// The layers of the stroke being painted that aren't in the livery yet, up to the pointer.
    pub fn live(&self) -> Vec<Layer> {
        let Some(Painting { now, loose, .. }) = &self.stroke else { return vec![] };
        let mut now = now.clone();
        let mut layers: Vec<Layer> =
            loose.iter().filter_map(|&(spot, apart)| go_on(&mut now, spot, apart)).collect();
        // (To the pointer itself, however near the point before is.)
        if let Some((end, _)) = loose.last()
            && now.points.last() != Some(&point(end.at))
        {
            now.points.push(point(end.at));
            now.normals.push(facing(end.normal));
        }
        if !now.points.is_empty() {
            layers.push(layer_of(thinned(now)));
        }
        layers
    }
}

/// A stroke goes on to a spot, or `apart` from where it was. Returns the layer it leaves behind
/// if it goes on as a new one.
fn go_on(s: &mut Stroke, spot: Spot, apart: bool) -> Option<Layer> {
    let (at, normal) = (point(spot.at), facing(spot.normal));
    let mut done = None;
    if let Some(&last) = s.points.last() {
        let moved = Vec3::from(last).distance(spot.at) >= s.radius * SPACING;
        if !moved && !apart && s.normals.last().is_none_or(|n| *n == normal) {
            return None;
        }
        // On as a new layer, from where this one ends unless it is apart.
        if apart || s.points.len() >= STROKE_POINTS {
            let end = (last, s.normals.last().copied());
            let mut next = Stroke { points: vec![], normals: vec![], ..s.clone() };
            if !apart {
                next.points.push(end.0);
                next.normals.extend(end.1);
            }
            done = Some(layer_of(thinned(std::mem::replace(s, next))));
        }
    }
    s.points.push(at);
    s.normals.push(normal);
    done
}

fn layer_of(s: Stroke) -> Layer {
    if s.color.is_some() { Layer::Brush(s) } else { Layer::Erase(s) }
}

/// Without the points that change nothing: on the line between their neighbours, on a surface
/// facing the same way.
fn thinned(mut s: Stroke) -> Stroke {
    let n = s.points.len();
    let mut keep = vec![true; n];
    let mut last = 0;
    for i in 1..n.saturating_sub(1) {
        let [a, b] = [last, i + 1].map(|k| Vec3::from(s.points[k]));
        let d = b - a;
        let same = s.normals[last] == s.normals[i] && s.normals[i] == s.normals[i + 1];
        // (Every point left out since the last one kept: on a gentle curve each is on the line
        // between its neighbours.)
        let straight = same
            && s.points[last + 1..=i].iter().map(|p| Vec3::from(*p)).all(|p| {
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + d * t) < s.radius * 0.03
            });
        if straight {
            keep[i] = false;
        } else {
            last = i;
        }
    }
    let mut kept = keep.iter();
    s.points.retain(|_| *kept.next().expect("one a point"));
    let mut kept = keep.iter();
    s.normals.retain(|_| *kept.next().expect("one a point"));
    s
}

impl Kit {
    /// What the tool would paint at a spot: a text, an insignia, a panel.
    pub fn layer_at(&self, spot: Spot) -> Option<Layer> {
        let facing = Some(Facing::of(spot.normal));
        // A text or an insignia so near the middle that it would touch its mirrored copy: one,
        // right in the middle.
        let half = match self.tool {
            Tool::Text => lettering(self.text.trim(), self.font).width / 2.0,
            _ => 0.7,
        } * if self.tool == Tool::Text { self.text_height } else { self.mark_size };
        let across = !matches!(facing, Some(Facing::Left | Facing::Right));
        let middle = self.mirror && across && spot.at.x.abs() < half;
        let mirror = self.mirror && !middle;
        let x = if middle { 0.0 } else { spot.at.x };
        let at = Place::Point(point(Vec3 { x, ..spot.at }));
        Some(match self.tool {
            Tool::Panel => Layer::Fill(Fill {
                color: Colour(self.colour),
                facing: None,
                panel: Some(point(spot.at)),
                mirror: self.mirror,
            }),
            Tool::Text if !self.text.trim().is_empty() => Layer::Text(Text {
                text: self.text.trim().into(),
                font: self.font,
                at,
                facing,
                height: self.text_height,
                color: Colour(self.colour),
                turn: self.turn,
                mirror,
                shift: [0.0; 2],
            }),
            Tool::Mark => Layer::Mark(Mark {
                id: self.mark.clone(),
                at,
                facing,
                size: self.mark_size,
                turn: self.turn,
                mirror,
            }),
            _ => return None,
        })
    }

    /// The stripe drawn from `from` to `to` in the picture (0..1 from its top left), as thick as
    /// wanted at `depth`: at the angle set as far as `to` is along it, or without `to` right
    /// across the aircraft.
    fn stripe(
        &self,
        look: &view::Look,
        frame: &view::Frame,
        from: egui::Vec2,
        to: Option<egui::Vec2>,
        depth: Vec3,
    ) -> Layer {
        let (eye, right, up) = look.eye(frame);
        let (s, c) = self.stripe_angle.to_radians().sin_cos();
        let along = right * c - up * s;
        let at = look.across(frame, from, depth);
        let by = to.map(|to| (look.across(frame, to, depth) - at).dot(along));
        Layer::Stripe(Stripe {
            color: Colour(self.colour),
            width: self.stripe_width,
            from: point(at),
            to: point(at + along * by.unwrap_or(5.0)),
            eye: point(eye),
            whole: by.is_none(),
            hull: self.stripe_hull,
            mirror: self.mirror,
        })
    }

    /// What `Fill` and `Camo` paint on the whole aircraft.
    pub fn coat(&self) -> Option<Layer> {
        match self.tool {
            Tool::Fill => {
                let color = Colour(self.colour);
                Some(Layer::Fill(Fill { color, facing: self.facing, panel: None, mirror: false }))
            }
            Tool::Camo => Some(Layer::Camo(Camo {
                facing: self.facing,
                mirror: self.mirror,
                ..self.camo.clone()
            })),
            _ => None,
        }
    }
}

/// What the player is asked before leaving or deleting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ask {
    Leave,
    Delete,
}

/// An aircraft in the editor.
pub(super) struct Session {
    pub kind: AircraftKind,
    /// Its type (`f16`).
    pub aircraft: String,
    pub work: Work,
    /// The pointer's way while the brush is down.
    pub way: way::Way,
    /// The layer under the pointer, or the camouflage being chosen: shown, not yet painted.
    pub ghost: Option<Layer>,
    /// Where the stripe being drawn began (0..1 of the picture from its top left).
    pub stripe: Option<egui::Vec2>,
    pub body: Option<Arc<Body>>,
    pub ask: Option<Ask>,
    /// The aircraft the player goes on to when this one is left.
    pub next: Option<AircraftKind>,
    /// The last thing said, and whether it is an error.
    pub message: Option<(String, bool)>,
    /// The files an import can be picked from (desktop), and whether they are insignia.
    pub importing: Option<(Vec<(String, std::path::PathBuf)>, bool)>,
    /// The text pasted for an import (Android).
    pub pasted: Option<String>,
}

impl Session {
    /// Something seen on the aircraft is not saved: painted, or the camouflage being chosen.
    pub fn unsaved(&self, kit: &Kit) -> bool {
        self.work.unsaved() || kit.tool == Tool::Camo
    }
}

#[derive(Resource, Default)]
pub struct LiveryEditor {
    session: Option<Session>,
    kit: Kit,
    view: view::View,
    /// `--livery-editor <aircraft>`: opened with the menu (screenshots).
    asked: Option<AircraftKind>,
}

impl LiveryEditor {
    pub fn from_args() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let named = args.iter().position(|a| a == "--livery-editor").and_then(|i| args.get(i + 1));
        let asked = named.and_then(|n| AircraftKind::ALL.into_iter().find(|k| k.id() == n));
        Self { asked, ..default() }
    }

    pub fn open(&self) -> bool {
        self.session.is_some() || self.asked.is_some()
    }

    /// Opens from the main menu, on the aircraft last chosen.
    pub fn show(&mut self, liveries: &Liveries, kind: AircraftKind) {
        let takes = |k: &AircraftKind| liveries.catalogue.type_of(k.spec().model).is_some();
        if let Some(kind) = std::iter::once(kind).chain(AircraftKind::ALL).find(takes) {
            self.start(liveries, kind);
        }
    }

    /// All the player's own insignia: those of his liveries, and those imported since the editor
    /// was opened.
    fn insignia(&self, liveries: &Liveries) -> Images {
        let mut all = self.session.as_ref().map_or(Images::new(), |s| s.work.pool.clone());
        for p in liveries.own.values() {
            all.extend(p.livery.images.iter().map(|(id, i)| (id.clone(), i.clone())));
        }
        all
    }

    /// Opens on what aircraft `kind` wears: the player's own livery, or a copy of the game's.
    pub(super) fn start(&mut self, liveries: &Liveries, kind: AircraftKind) {
        let Some(aircraft) = liveries.catalogue.type_of(kind.spec().model) else { return };
        let pick = liveries.pick(aircraft);
        let paint = liveries.paint_of(aircraft, &pick);
        let mut work = match (&pick, paint) {
            (Pick::Own(slug), Some(p)) => Work::new(p.livery.clone(), Some(slug.clone())),
            (_, p) => {
                let (name, layers) = p.map_or((None, vec![]), |p| {
                    (Some(p.livery.name.clone()), p.livery.layers.clone())
                });
                let name = liveries.free_name(aircraft, name.as_deref());
                Work::new(Livery::new(&name, aircraft, layers), None)
            }
        };
        // (A livery's own come first: its file may name its pictures as it likes.)
        let mut pool = self.insignia(liveries);
        pool.append(&mut work.pool);
        work.pool = pool;
        self.kit.mark = liveries.first_mark(aircraft, &work.livery.layers);
        self.view.reset();
        // (The last aircraft's camouflage does not show on this one unasked.)
        if self.kit.tool == Tool::Camo {
            self.kit.tool = Tool::Brush;
        }
        self.session = Some(Session {
            kind,
            aircraft: aircraft.into(),
            work,
            way: default(),
            ghost: None,
            stripe: None,
            body: None,
            ask: None,
            next: None,
            message: None,
            importing: None,
            pasted: None,
        });
    }
}

/// The first insignia of a livery's layers.
fn mark_in(layers: &[Layer]) -> Option<String> {
    layers.iter().find_map(|l| if let Layer::Mark(m) = l { Some(m.id.clone()) } else { None })
}

impl Liveries {
    /// The insignia to begin with on a type painted with `layers`: theirs, else its air force's
    /// (not the last aircraft's, nor the US one on a European jet).
    fn first_mark(&self, aircraft: &str, layers: &[Layer]) -> String {
        let of = |e| mark_in(&self.catalogue.livery(e, aircraft).layers);
        mark_in(layers)
            .or_else(|| self.standard(aircraft).and_then(of))
            .or_else(|| self.catalogue.of(aircraft).find_map(of))
            .unwrap_or_else(|| Kit::default().mark)
    }

    /// A name no livery of the type has yet: `name`, else with a number.
    fn free_name(&self, aircraft: &str, name: Option<&str>) -> String {
        let name = name.unwrap_or(stealth_i18n::t!("livery-new-name"));
        let name: String = name.chars().take(MAX_NAME - 4).collect();
        let taken = |n: &str| {
            self.catalogue.of(aircraft).any(|e| e.name == n)
                || self.own.values().any(|p| p.livery.aircraft == aircraft && p.livery.name == n)
        };
        std::iter::once(name.clone())
            .chain((2..).map(|k| format!("{name} {k}")))
            .find(|n| !taken(n))
            .expect("a free name")
    }

    /// Saves one of the player's own (its last file `old`), chosen for its aircraft from now on.
    /// Returns its file.
    fn save_own(&mut self, l: &Livery, old: Option<&str>) -> anyhow::Result<String> {
        let slug = store::save(l, old)?;
        self.own = store::list();
        self.set_pick(&l.aircraft, Pick::Own(slug.clone()));
        Ok(slug)
    }

    fn delete_own(&mut self, aircraft: &str, slug: &str) -> anyhow::Result<()> {
        store::delete(slug)?;
        self.own = store::list();
        self.set_pick(aircraft, Pick::Automatic);
        Ok(())
    }

    /// Takes in a livery's JSON: saved, and chosen for the aircraft it names (`aircraft` if it
    /// names none). Returns it and its file.
    fn import(&mut self, text: &str, aircraft: &str) -> anyhow::Result<(Livery, String)> {
        let mut l = Livery::from_json(text)?;
        if l.aircraft.is_empty() {
            l.aircraft = aircraft.into();
        }
        anyhow::ensure!(kind_of(&self.catalogue, &l.aircraft).is_some(), "{}?", l.aircraft);
        let name = l.name.trim().to_string();
        l.name = self.free_name(&l.aircraft, (!name.is_empty()).then_some(name.as_str()));
        let slug = self.save_own(&l, None)?;
        Ok((l, slug))
    }
}

/// An insignia of an image file's content (PNG, JPEG).
fn insignia_of(data: &[u8]) -> anyhow::Result<Insignia> {
    use image::ImageDecoder;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(8192), Some(8192));
    limits.max_alloc = Some(256 << 20);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let turned = decoder.orientation()?;
    let mut picture = image::DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(turned);
    let picture = picture.into_rgba8();
    let (w, h) = picture.dimensions();
    Insignia::from_pixels(w as usize, h as usize, picture.as_raw().as_chunks::<4>().0)
}

/// The aircraft the player flies of a type.
fn kind_of(catalogue: &Catalogue, aircraft: &str) -> Option<AircraftKind> {
    AircraftKind::ALL.into_iter().find(|k| catalogue.type_of(k.spec().model) == Some(aircraft))
}

#[cfg(test)]
mod tests {
    use stealth_livery::Face;

    use super::*;

    fn spot(x: f32) -> Spot {
        Spot { at: Vec3::new(x, 0.5, 0.0), normal: Vec3::Y }
    }

    fn work() -> Work {
        Work::new(Livery::new("Test", "f16", vec![]), None)
    }

    const RED: Option<Colour> = Some(Colour([200, 0, 0]));

    /// A square wing, 8 m across.
    pub fn wing() -> Arc<Body> {
        let [a, b, c, d] =
            [(-4.0, -4.0), (-4.0, 4.0), (4.0, 4.0), (4.0, -4.0)].map(|(x, z)| Vec3::new(x, 0.0, z));
        let faces =
            [[a, b, c], [a, c, d]].map(|p| Face { p, paint: true, weight: 1.0, shown: true });
        Body::new((faces.into(), default()))
    }

    /// How far a point is from the line through these.
    pub fn off(p: [f32; 3], line: &[[f32; 3]]) -> f32 {
        let p = Vec3::from(p);
        line.windows(2)
            .map(|w| {
                let (a, d) = (Vec3::from(w[0]), Vec3::from(w[1]) - Vec3::from(w[0]));
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + d * t)
            })
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn a_mark_in_the_middle_is_there_once() {
        let mut kit = Kit { tool: Tool::Text, text: "89".into(), mirror: true, ..Kit::default() };
        let placed = |kit: &Kit, x| match kit.layer_at(spot(x)) {
            Some(Layer::Text(t)) => (t.at, t.mirror),
            Some(Layer::Mark(m)) => (m.at, m.mirror),
            l => panic!("{l:?}"),
        };
        assert_eq!(placed(&kit, 0.2), (Place::Point([0.0, 0.5, 0.0]), false));
        assert_eq!(placed(&kit, 2.0), (Place::Point([2.0, 0.5, 0.0]), true));
        kit.tool = Tool::Mark;
        assert_eq!(placed(&kit, 0.2), (Place::Point([0.0, 0.5, 0.0]), false));
        kit.mirror = false;
        assert_eq!(placed(&kit, 0.2), (Place::Point([0.2, 0.5, 0.0]), false));
    }

    #[test]
    fn a_stripe_is_as_thick_and_turned_as_set() {
        let mut kit = Kit { stripe_angle: 30.0, stripe_width: 0.5, ..Kit::default() };
        let (look, frame) = (view::Look::default(), view::tests::frame());
        let depth = Vec3::new(0.0, 1.5, 1.0);
        let from = look.project(&frame, depth).unwrap();
        let Layer::Stripe(s) = kit.stripe(&look, &frame, from, None, depth) else { panic!() };
        assert!(s.whole && s.width == 0.5 && Vec3::from(s.from).distance(depth) < 0.01);
        // In the picture it goes down to the right.
        let turned = |s: &Stripe| {
            let [a, b] = [s.from, s.to].map(|p| look.project(&frame, Vec3::from(p)).unwrap());
            let d = b - a;
            (d.y * view::H as f32).atan2(d.x * view::W as f32).to_degrees()
        };
        assert!((turned(&s) - 30.0).abs() < 0.1, "{}", turned(&s));
        // Drawn, it goes as far as the pointer does along it.
        kit.stripe_angle = 0.0;
        let to = from + egui::vec2(-0.1, 0.2);
        let Layer::Stripe(s) = kit.stripe(&look, &frame, from, Some(to), depth) else { panic!() };
        let end = look.project(&frame, Vec3::from(s.to)).unwrap();
        assert!(!s.whole && (end - from - egui::vec2(-0.1, 0.0)).length() < 1e-3, "{end:?}");
    }

    #[test]
    fn a_stroke_is_one_step() {
        let mut w = work();
        for k in 0..200 {
            w.stroke(spot(k as f32 * 0.05), RED, 0.1, true, false);
        }
        assert!(!w.live().is_empty() && !w.can_undo());
        w.end_stroke();
        // Several layers, each a straight line now: its two ends.
        assert!(w.livery.layers.len() > 1);
        for l in &w.livery.layers {
            let Layer::Brush(s) = l else { panic!("{l:?}") };
            assert_eq!((s.points.len(), s.normals.len()), (2, 2));
            assert!(s.mirror);
        }
        let painted = w.livery.layers.clone();
        w.undo();
        assert!(w.livery.layers.is_empty() && !w.unsaved() && !w.can_undo());
        w.redo();
        assert_eq!(w.livery.layers, painted);
        assert!(w.unsaved() && !w.can_redo());
    }

    #[test]
    fn a_stroke_apart_leaves_a_gap() {
        let mut w = work();
        w.stroke(spot(0.0), None, 0.1, false, false);
        w.stroke(spot(3.0), None, 0.1, false, true);
        w.end_stroke();
        assert_eq!(w.livery.layers.len(), 2);
        assert!(
            w.livery.layers.iter().all(|l| matches!(l, Layer::Erase(s) if s.points.len() == 1))
        );
        w.livery.check().unwrap();
    }

    /// What shows while the pointer is down is what is painted when it is let go, one step.
    #[test]
    fn the_loose_end_is_painted_as_it_shows() {
        let mut w = work();
        // Nothing yet: not even a stroke (the pointer is beside the aircraft).
        w.loose(vec![], RED, 0.1, true);
        assert!(!w.stroking());
        // The end from the pointer's last place gives way to the one to this place.
        w.stroke(spot(0.0), RED, 0.1, true, false);
        for to in [-0.8f32, 1.23] {
            w.loose(
                (1..=20).map(|k| (spot(to * k as f32 / 20.0), k == 11)).collect(),
                RED,
                0.1,
                true,
            );
        }
        let shown = w.live();
        w.end_stroke();
        assert_eq!(w.livery.layers, shown);
        let [Layer::Brush(a), Layer::Brush(b)] = &shown[..] else { panic!("{shown:?}") };
        assert!(a.points.iter().chain(&b.points).all(|p| p[0] >= 0.0));
        assert_eq!(a.points[0][0], 0.0);
        assert_eq!(b.points.last().unwrap()[0], 1.23, "right to the pointer");
        w.undo();
        assert!(w.livery.layers.is_empty() && !w.can_undo());
        // It never came on the aircraft: no step.
        w.loose(vec![(spot(1.0), false)], RED, 0.1, true);
        w.loose(vec![], RED, 0.1, true);
        w.end_stroke();
        assert!(w.livery.layers.is_empty() && !w.can_undo());
    }

    /// The points left out of a gentle curve don't add up to a visible corner.
    #[test]
    fn a_curve_keeps_its_shape_with_fewer_points() {
        let points: Vec<[f32; 3]> =
            (0..STROKE_POINTS).map(|k| k as f32 * 0.1).map(|z| [z * z / 60.0, 0.0, z]).collect();
        let normals = vec![[0, 100, 0]; points.len()];
        let s = Stroke { color: RED, radius: 0.25, points, normals, mirror: false };
        let thin = thinned(s.clone());
        assert!(thin.points.len() < s.points.len() / 2);
        let worst = s.points.iter().map(|p| off(*p, &thin.points)).fold(0.0, f32::max);
        assert!(worst < s.radius * 0.031, "{worst} m off, a brush of {} m", s.radius);
    }

    #[test]
    fn the_camouflage_shown_is_painted_once() {
        let mut w = work();
        let mut kit = Kit { tool: Tool::Camo, ..default() };
        assert!(w.paint_shown(&mut kit) && w.paint_shown(&mut kit));
        assert!(matches!(w.livery.layers[..], [Layer::Camo(_)]));
        assert!(kit.tool == Tool::Brush && w.unsaved());
        // One that does not fit is not taken for painted.
        let mark = Kit { tool: Tool::Mark, ..default() }.layer_at(spot(1.0)).unwrap();
        w.livery.layers = vec![mark; stealth_livery::format::MAX_LAYERS];
        kit.tool = Tool::Camo;
        assert!(!w.paint_shown(&mut kit));
    }

    /// The livery has the insignia painted on it, the others stay to be used.
    #[test]
    fn own_insignia_go_with_what_is_painted() {
        let mut png = std::io::Cursor::new(Vec::new());
        let red = image::RgbaImage::from_pixel(600, 300, image::Rgba([200, 0, 0, 255]));
        red.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let red = insignia_of(png.get_ref()).unwrap();
        assert_eq!((red.width, red.height), (256, 128));
        assert!(insignia_of(b"no picture").is_err());
        let mut w = work();
        w.pool.insert(red.id(), red.clone());
        assert!(w.livery.images.is_empty());
        let kit = Kit { tool: Tool::Mark, mark: red.id(), ..default() };
        w.paint(kit.layer_at(spot(1.0)).unwrap());
        assert!(w.livery.images[&red.id()] == red);
        let read = Livery::from_json(&w.livery.to_json()).unwrap();
        assert!(read == w.livery);
        w.undo();
        assert!(w.livery.images.is_empty() && !w.unsaved());
        w.redo();
        assert_eq!(w.livery.images.len(), 1);
        w.replace(vec![]);
        assert!(w.livery.images.is_empty() && w.pool.len() == 1);
    }

    #[test]
    fn the_insignia_offered_first_is_the_aircrafts_own() {
        let liveries = Liveries::from_world(&mut World::new());
        let first = |aircraft| liveries.first_mark(aircraft, &[]);
        let first = ["typhoon", "rafale", "tornado", "f16"].map(first);
        assert!(first.iter().all(|m| liveries.catalogue.marks.0.contains_key(m)));
        assert_eq!(first.map(|m| m.starts_with("us")), [false, false, false, true]);
        // A livery's own goes first.
        let kit = Kit { tool: Tool::Mark, mark: "raf".into(), ..default() };
        let layers = [kit.layer_at(spot(1.0)).unwrap()];
        assert_eq!(liveries.first_mark("f16", &layers), "raf");
    }

    #[test]
    fn what_does_not_fit_is_taken_back() {
        let mut w = work();
        let kit = Kit { tool: Tool::Mark, ..default() };
        w.livery.layers =
            vec![kit.layer_at(spot(1.0)).unwrap(); stealth_livery::format::MAX_LAYERS];
        let before = w.livery.layers.len();
        w.paint(kit.layer_at(spot(1.0)).unwrap());
        assert!(w.full);
        assert_eq!(w.livery.layers.len(), before);
        // A coat all over leaves nothing under it.
        w.paint(Kit { tool: Tool::Fill, ..default() }.coat().unwrap());
        assert!(!w.full);
        assert_eq!(w.livery.layers.len(), 1);
    }
}
