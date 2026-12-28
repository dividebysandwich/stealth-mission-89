//! The editor's picture: the aircraft on the preview layer in daylight, its texture painted in
//! the background as the livery changes, and the camera the player turns round it.

use std::sync::Arc;

use bevy::camera::RenderTarget;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use bevy_egui::egui;
use stealth_livery::format::Layer;
use stealth_livery::{Canvas, Colour, Images, Picture, Texels, Tools};

use super::{LiveryEditor, Spot};
use crate::aircraft::AircraftKind;
use crate::aircraft_preview::{DayLit, Twins, day_globals, twin};
use crate::camera::{OffscreenCamera, PREVIEW_LAYER};
use crate::livery::body::Body;
use crate::livery::shop::{Paintshop, Plain, Wears, image_of};
use crate::livery::wardrobe::Liveries;
use crate::models::{LodBias, LodMesh, ModelAssets, ModelLibrary, ModelState};
use crate::palette_material::{Globals, LEVEL_AIRCRAFT, PaletteMaterial};
use crate::rotor_blur::RotorMaterial;
use crate::settings::Settings;

/// Picture size (pixels) and its vertical field of view (degrees).
pub const W: u32 = 1280;
pub const H: u32 = 800;
const FOV: f32 = 25.0;
/// Where the aircraft is: far below the scene, away from the other previews.
const AT: Vec3 = Vec3::new(4000.0, -30_000.0, 0.0);
const SKY: [u8; 3] = [92, 112, 132];
/// The size of the texture painted on, and the frames it has to reach the graphics card.
const TEXTURE: u32 = 1024;
const SETTLE: u8 = 3;
/// How far the view tilts (radians) and zooms, and where it starts (turn, tilt).
const TILT: f32 = 1.56;
const ZOOM: (f32, f32) = (0.7, 16.0);
const START: (f32, f32) = (-0.7, 0.35);
/// How much of the picture the aircraft fills at first and from the sides' buttons.
const FILLS: f32 = 0.88;

#[derive(Component)]
pub struct EditorCamera;

/// The aircraft's root in the picture.
#[derive(Component)]
pub(in crate::livery) struct EditorModel;

/// The view round the aircraft: its turn and tilt (radians), its zoom, and what it looks at
/// from the aircraft's middle.
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub off: Vec3,
}

impl Default for Look {
    fn default() -> Self {
        Self { yaw: START.0, pitch: START.1, zoom: 1.0, off: Vec3::ZERO }
    }
}

/// The aircraft's middle and how far it reaches from it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Frame {
    pub centre: Vec3,
    radius: f32,
}

impl Frame {
    fn of(body: &Body) -> Self {
        let points = || body.atlas.faces.iter().flat_map(|f| f.p);
        let lo = points().reduce(Vec3::min).unwrap_or(Vec3::ZERO);
        let hi = points().reduce(Vec3::max).unwrap_or(Vec3::ONE);
        Self { centre: (lo + hi) / 2.0, radius: ((hi - lo).length() / 2.0).max(1.0) }
    }
}

impl Look {
    pub fn turn(&mut self, by: egui::Vec2) {
        self.yaw = (self.yaw - by.x * 0.008).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + by.y * 0.008).clamp(-TILT, TILT);
    }

    /// Looks from a side: a turn and a tilt (degrees), all of the aircraft.
    pub fn from_side(&mut self, yaw: f32, pitch: f32) {
        let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians().clamp(-TILT, TILT));
        *self = Self { yaw, pitch, ..default() };
    }

    /// Moves and zooms so that the aircraft (`body`) fills the picture, seen from where it is.
    pub fn fit(&mut self, frame: &Frame, body: &Body) {
        (self.zoom, self.off) = (1.0, Vec3::ZERO);
        // (A step closer each time: moving changes the perspective a little.)
        for _ in 0..4 {
            let points = || body.atlas.faces.iter().flat_map(|f| f.p);
            let seen = || points().filter_map(|p| self.project(frame, p));
            let Some(lo) = seen().reduce(egui::Vec2::min) else { return };
            let hi = seen().reduce(egui::Vec2::max).unwrap_or(lo);
            let by = egui::vec2(0.5, 0.5) - (lo + hi) / 2.0;
            let size = (hi - lo).max_elem().max(0.05);
            self.pan(frame, egui::vec2(by.x * W as f32 / H as f32, by.y));
            self.zoom = (self.zoom * FILLS / size).clamp(ZOOM.0, ZOOM.1);
        }
    }

    /// Nearer or further: towards the spot under the pointer, back to the aircraft's middle.
    pub fn zoom_by(&mut self, factor: f32, frame: &Frame, spot: Option<Vec3>) {
        let was = self.zoom;
        self.zoom = (self.zoom * factor).clamp(ZOOM.0, ZOOM.1);
        if self.zoom > was {
            if let Some(p) = spot {
                self.off += (p - frame.centre - self.off) * (1.0 - was / self.zoom);
            }
        } else if was > 1.0 {
            self.off *= ((self.zoom - 1.0) / (was - 1.0)).clamp(0.0, 1.0);
        }
    }

    /// Moves what it looks at, `by` a share of the picture's height.
    pub fn pan(&mut self, frame: &Frame, by: egui::Vec2) {
        let tf = self.camera(frame);
        let high = self.distance(frame) * 2.0 * (FOV.to_radians() / 2.0).tan();
        let off = self.off - (tf.right() * by.x - tf.up() * by.y) * high;
        self.off = off.clamp_length_max(frame.radius);
    }

    fn distance(&self, frame: &Frame) -> f32 {
        frame.radius / (FOV.to_radians() / 2.0).sin() * 0.72 / self.zoom
    }

    /// The camera, in the aircraft's space.
    fn camera(&self, frame: &Frame) -> Transform {
        let (p, y) = (self.pitch, self.yaw);
        let back = Vec3::new(p.cos() * y.sin(), p.sin(), p.cos() * y.cos());
        let to = frame.centre + self.off;
        Transform::from_translation(to + back * self.distance(frame)).looking_at(to, Vec3::Y)
    }

    /// The ray through a point of the picture (0..1 from its top left), in the aircraft's space.
    pub fn ray(&self, frame: &Frame, at: egui::Vec2) -> (Vec3, Vec3) {
        let tan = (FOV.to_radians() / 2.0).tan();
        let aspect = W as f32 / H as f32;
        let d = Vec3::new((at.x * 2.0 - 1.0) * tan * aspect, (1.0 - at.y * 2.0) * tan, -1.0);
        let tf = self.camera(frame);
        (tf.translation, (tf.rotation * d).normalize())
    }

    /// The camera's place, its right and its up, in the aircraft's space.
    pub fn eye(&self, frame: &Frame) -> (Vec3, Vec3, Vec3) {
        let tf = self.camera(frame);
        (tf.translation, *tf.right(), *tf.up())
    }

    /// The point under a place of the picture (0..1 from its top left), as far away as `depth`.
    pub fn across(&self, frame: &Frame, at: egui::Vec2, depth: Vec3) -> Vec3 {
        let (from, dir) = self.ray(frame, at);
        let back = *self.camera(frame).back();
        from + dir * ((depth - from).dot(back) / dir.dot(back))
    }

    /// Where a point of the aircraft is in the picture (0..1 from its top left).
    pub fn project(&self, frame: &Frame, p: Vec3) -> Option<egui::Vec2> {
        let tf = self.camera(frame);
        let v = tf.rotation.inverse() * (p - tf.translation);
        let tan = (FOV.to_radians() / 2.0).tan();
        let aspect = W as f32 / H as f32;
        (v.z < 0.0).then(|| {
            egui::vec2((v.x / -v.z / tan / aspect + 1.0) / 2.0, (1.0 - v.y / -v.z / tan) / 2.0)
        })
    }

    /// How large a share of the picture's height is at a spot (metres).
    pub fn metres(&self, frame: &Frame, spot: Vec3) -> f32 {
        let far = self.camera(frame).translation.distance(spot);
        far * 2.0 * (FOV.to_radians() / 2.0).tan()
    }
}

/// What a painting task hands back: what the next one goes on from, and the picture.
struct Done {
    texels: Arc<Texels>,
    base: Canvas,
    /// The layers on `base`; the picture has `shown`.
    layers: Vec<Layer>,
    shown: Vec<Layer>,
    picture: Picture,
}

#[derive(Default)]
struct Painter {
    task: Option<Task<Done>>,
    base: Option<(Arc<Texels>, Canvas, Vec<Layer>)>,
    /// The layers painted in the picture that shows.
    shown: Option<Vec<Layer>>,
    /// That picture's pixels.
    pixels: Vec<u8>,
    /// Its frames so far.
    age: u8,
}

/// The editor's picture and what draws it.
#[derive(Default)]
pub(super) struct View {
    pub look: Look,
    pub frame: Option<Frame>,
    /// Which faces are drawn (the others, an open door's, aren't painted on).
    shown: Vec<bool>,
    picture: Option<Handle<Image>>,
    pub texture: Option<egui::TextureId>,
    /// The aircraft's texture.
    coat: Option<Handle<Image>>,
    painter: Painter,
    camera: Option<Entity>,
    model: Option<(AircraftKind, Entity)>,
    globals: Option<Handle<ShaderBuffer>>,
    day: Twins<PaletteMaterial>,
    day_rotors: Twins<RotorMaterial>,
}

impl View {
    /// For another aircraft or livery.
    pub fn reset(&mut self) {
        self.look = default();
        self.frame = None;
        self.shown.clear();
        self.painter = default();
        self.coat = None;
    }

    pub fn picture(&self) -> Option<Handle<Image>> {
        self.picture.clone()
    }

    /// The aircraft's surface at a point of the picture (0..1 from its top left).
    pub fn spot(&self, body: &Body, at: egui::Vec2) -> Option<(Spot, usize)> {
        let (from, dir) = self.look.ray(self.frame.as_ref()?, at);
        let (at, face) = body.atlas.hit(from, dir, &self.shown)?;
        Some((Spot { at, normal: body.atlas.faces[face].normal() }, face))
    }

    /// The paint there; None where the model's own colour shows.
    pub fn colour_at(&self, body: &Body, at: Vec3, face: usize) -> Option<Colour> {
        let uv = body.atlas.uv[face]?;
        let p = body.atlas.faces[face].p;
        // (Its place in the triangle, by the areas opposite its corners.)
        let area = |a: Vec3, b: Vec3, c: Vec3| (b - a).cross(c - a).length();
        let all = area(p[0], p[1], p[2]).max(1e-9);
        let (a, b) = (area(at, p[1], p[2]) / all, area(p[0], at, p[2]) / all);
        let q = (uv[0] * a + uv[1] * b + uv[2] * (1.0 - a - b)) * TEXTURE as f32;
        let (x, y) = (q.x.max(0.0) as usize, q.y.max(0.0) as usize);
        let px = self.painter.pixels.get((y * TEXTURE as usize + x) * 4..)?.first_chunk::<4>()?;
        (px[3] >= 128).then_some(Colour([px[0], px[1], px[2]]))
    }
}

fn despawn(commands: &mut Commands, v: &mut View) {
    for e in [v.camera.take(), v.model.take().map(|m| m.1)].into_iter().flatten() {
        commands.entity(e).try_despawn();
    }
    v.day.clear();
    v.day_rotors.clear();
    v.painter = default();
    v.coat = None;
}

/// Paints `layers` and then `live` over them, going on from `base` where it has the first of
/// them already.
fn paint(
    body: &Body,
    marks: &stealth_livery::Marks,
    images: &Images,
    base: Option<(Arc<Texels>, Canvas, Vec<Layer>)>,
    layers: Vec<Layer>,
    live: Vec<Layer>,
) -> Done {
    let tools = Tools { atlas: &body.atlas, anchors: &body.anchors, marks, images };
    let (texels, mut canvas, has) = base.unwrap_or_else(|| {
        let texels = Arc::new(Texels::new(&body.atlas, TEXTURE));
        let canvas = Canvas::new(&texels);
        (texels, canvas, vec![])
    });
    let from = if layers.starts_with(&has) {
        has.len()
    } else {
        canvas = Canvas::new(&texels);
        0
    };
    canvas.paint(&texels, tools, &layers[from..]);
    let picture = if live.is_empty() {
        canvas.picture(&texels)
    } else {
        let mut over = canvas.clone();
        over.paint(&texels, tools, &live);
        over.picture(&texels)
    };
    let shown = [&layers[..], &live[..]].concat();
    Done { texels, base: canvas, layers, shown, picture }
}

/// Spawns the camera and the aircraft while the editor is open, keeps its texture as the livery
/// is and the camera where the view is.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::livery) fn update(
    mut commands: Commands,
    mut editor: ResMut<LiveryEditor>,
    mut shop: ResMut<Paintshop>,
    liveries: Res<Liveries>,
    settings: Res<Settings>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
    mut images: ResMut<Assets<Image>>,
    children: Query<&Children>,
    meshes: Query<(Option<&RenderLayers>, &Mesh3d, Option<&Plain>, &InheritedVisibility)>,
    mut cams: Query<&mut Transform, With<EditorCamera>>,
    (mut buffers, mut materials, mut rotor_materials, lit, rotors, all): (
        ResMut<Assets<ShaderBuffer>>,
        ResMut<Assets<PaletteMaterial>>,
        ResMut<Assets<RotorMaterial>>,
        Query<&MeshMaterial3d<PaletteMaterial>, Without<DayLit>>,
        Query<&MeshMaterial3d<RotorMaterial>, Without<DayLit>>,
        Query<&MeshMaterial3d<PaletteMaterial>>,
    ),
) {
    if !editor.open() {
        if editor.view.camera.is_some() || editor.view.model.is_some() {
            despawn(&mut commands, &mut editor.view);
        }
        return;
    }
    let editor = &mut *editor;
    if let Some(kind) = editor.asked.take() {
        editor.start(&liveries, kind);
    }
    let Some(session) = editor.session.as_mut() else { return };
    let v = &mut editor.view;
    let node = session.kind.spec().model;
    if session.body.is_none() {
        session.body = shop.body(&assets, &mut library, &server, node);
        v.frame = session.body.as_ref().map(|b| Frame::of(b));
        if let (Some(frame), Some(body)) = (&v.frame, &session.body) {
            v.look.fit(frame, body);
        }
    }
    let image =
        v.picture.get_or_insert_with(|| images.add(crate::camera::offscreen_target(W, H))).clone();
    let globals = v
        .globals
        .get_or_insert_with(|| {
            // Bound as the scene's are (`Palette::new`).
            let mut b = ShaderBuffer::from(Globals::default());
            b.buffer_description.usage |= bevy::render::render_resource::BufferUsages::UNIFORM;
            buffers.add(b)
        })
        .clone();
    if (v.camera.is_none() || settings.is_changed())
        && let Some(mut b) = buffers.get_mut(&globals)
    {
        b.set_data(day_globals(&assets.palette.theater.day, &settings));
    }
    if v.camera.is_none() {
        let [r, g, b] = SKY;
        v.camera = Some(
            commands
                .spawn((
                    OffscreenCamera,
                    EditorCamera,
                    crate::camera::OffscreenGlobals(globals.clone()),
                    Camera3d::default(),
                    Camera {
                        order: -6,
                        clear_color: ClearColorConfig::Custom(Color::srgb_u8(r, g, b)),
                        ..default()
                    },
                    RenderTarget::Image(image.into()),
                    Projection::Perspective(PerspectiveProjection {
                        fov: FOV.to_radians(),
                        aspect_ratio: W as f32 / H as f32,
                        near: 0.2,
                        far: 1000.0,
                        ..default()
                    }),
                    Tonemapping::None,
                    Msaa::Off,
                    Transform::from_translation(AT + Vec3::Z * 30.0),
                    RenderLayers::layer(PREVIEW_LAYER),
                ))
                .id(),
        );
    }
    // The texture: painted again when something changed, one picture after the other.
    if let Some(body) = &session.body {
        if let Some(task) = v.painter.task.as_mut()
            && let Some(done) = block_on(poll_once(task))
        {
            v.painter.task = None;
            v.painter.base = Some((done.texels, done.base, done.layers));
            v.painter.shown = Some(done.shown);
            v.painter.pixels.clear();
            v.painter.pixels.extend(&done.picture.data[..(TEXTURE * TEXTURE * 4) as usize]);
            let picture = image_of(done.picture);
            match &v.coat {
                Some(h) => {
                    let _ = images.insert(h, picture);
                    // The materials take the new texture.
                    if let Some((_, root)) = v.model {
                        for m in children.iter_descendants(root).filter_map(|e| all.get(e).ok()) {
                            materials.get_mut(&m.0);
                        }
                    }
                }
                None => {
                    v.coat = Some(images.add(picture));
                    v.painter.age = 0;
                }
            }
        }
        v.painter.age = v.painter.age.saturating_add(1);
        let live: Vec<Layer> = session.work.live().or(session.ghost.clone()).into_iter().collect();
        let layers = &session.work.livery.layers;
        let current = v.painter.shown.as_ref().is_some_and(|s| {
            s.len() == layers.len() + live.len()
                && s.starts_with(layers)
                && s[layers.len()..] == live[..]
        });
        if v.painter.task.is_none() && !current {
            let (body, all) = (body.clone(), liveries.catalogue.clone());
            let (base, layers) = (v.painter.base.take(), layers.clone());
            let images = session.work.pool.clone();
            let task = async move { paint(&body, &all.marks, &images, base, layers, live) };
            v.painter.task = Some(AsyncComputeTaskPool::get().spawn(task));
        }
    }
    // The aircraft.
    if v.model.is_some_and(|(k, _)| k != session.kind) {
        let (_, e) = v.model.take().expect("checked above");
        commands.entity(e).try_despawn();
    }
    if v.model.is_none() {
        let file = library.load(&server, crate::model_files::file_of_node(node));
        let Some(model) = assets.spawn(&mut commands, &file, node, LEVEL_AIRCRAFT, true) else {
            return;
        };
        // In the air: the gear up. Its finest detail level.
        let mut state = ModelState::default();
        state.0[12] = 1;
        let scale = crate::player::AIRCRAFT_MODEL_SCALE as f32;
        commands.entity(model).insert((
            EditorModel,
            Transform::from_translation(AT).with_scale(Vec3::splat(scale)),
            LodBias(1e9),
            state,
        ));
        v.model = Some((session.kind, model));
        return;
    }
    let Some((_, root)) = v.model else { return };
    if let Some(coat) = v.coat.as_ref().filter(|_| v.painter.age > SETTLE) {
        let live = Some(coat.clone());
        commands.entity(root).try_insert(Wears {
            model: node.into(),
            paint: None,
            live,
            own: true,
        });
    }
    let layer = RenderLayers::layer(PREVIEW_LAYER);
    let mut shown = Vec::new();
    for e in children.iter_descendants(root) {
        if let Ok((layers, mesh, plain, visible)) = meshes.get(e) {
            if layers != Some(&layer) {
                commands.entity(e).try_remove::<LodMesh>().try_insert(layer.clone());
            }
            if visible.get() {
                shown.push(plain.map_or(&mesh.0, |p| &p.0).id());
            }
        }
        if let Ok(m) = lit.get(e)
            && let Some(t) = twin(&m.0, &mut v.day, &mut materials, |t| t.globals = globals.clone())
        {
            commands.entity(e).try_insert((MeshMaterial3d(t), DayLit));
        } else if let Ok(m) = rotors.get(e)
            && let Some(t) =
                twin(&m.0, &mut v.day_rotors, &mut rotor_materials, |t| t.globals = globals.clone())
        {
            commands.entity(e).try_insert((MeshMaterial3d(t), DayLit));
        }
    }
    if let Some(body) = &session.body {
        v.shown = body.faces_of(shown.into_iter());
    }
    if let (Some(frame), Some(Ok(mut cam))) = (&v.frame, v.camera.map(|c| cams.get_mut(c))) {
        let tf = v.look.camera(frame);
        *cam = tf.with_translation(AT + tf.translation);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn frame() -> Frame {
        Frame { centre: Vec3::new(0.0, 1.0, -0.5), radius: 9.0 }
    }

    #[test]
    fn the_ray_meets_what_the_picture_shows() {
        let frame = frame();
        let mut look = Look::default();
        for (yaw, pitch) in [(0.0, 0.0), (-90.0, 0.0), (0.0, 90.0), (0.0, -90.0), (200.0, 30.0)] {
            look.from_side(yaw, pitch);
            look.zoom_by(3.0, &frame, Some(Vec3::new(2.0, 1.0, 3.0)));
            let p = Vec3::new(1.0, 0.7, 2.0);
            let at = look.project(&frame, p).unwrap();
            let (from, dir) = look.ray(&frame, at);
            assert!((p - from).cross(dir).length() < 1e-2, "{yaw} {pitch}");
        }
        // From the left the nose is at the left of the picture.
        look.from_side(-90.0, 0.0);
        let at = |p: Vec3| look.project(&frame, p).unwrap();
        assert!(at(Vec3::NEG_Z * 5.0).x < at(Vec3::Z * 5.0).x);
        // From above the nose is up, the right wing at the right.
        look.from_side(0.0, 90.0);
        let at = |p: Vec3| look.project(&frame, p).unwrap();
        assert!(at(Vec3::NEG_Z * 5.0).y < at(Vec3::Z * 5.0).y);
        assert!(at(Vec3::NEG_X * 5.0).x < at(Vec3::X * 5.0).x);
    }
}
