//! Helmet-mounted displays (the AH-1Z's, and the F-16's HMCS): symbology on the pilot's visor,
//! collimated to infinity like the HUD (assets/shaders/hud_glass.wgsl) and carried by the head
//! (the eye camera with the mouse head look, a headset camera in VR), shown in the cockpit
//! views. The AH-1Z's shows:
//!
//! - the line of sight reticle (where a helmet-slaved gun points): the smoothed helmet sight,
//!   so head tremor does not shake it, else the centre;
//! - the horizon line;
//! - the locked target: a box on a ground target, a diamond on an aircraft; off the visor, an
//!   arrow from the reticle towards it;
//! - the turret gun's pipper (where its rounds go, selected or not) while it is slaved to the
//!   helmet;
//! - with Sidewinders selected, their seeker's circle (the seeker follows the helmet sight as
//!   far as its gimbals turn and locks the aircraft nearest its middle); with Sidearms selected
//!   in AG, theirs (it locks the radar on the air nearest its middle);
//! - where the targeting pod looks on the ground (a small circle with a dot, as on the HUD);
//! - the gun line (rounds and what it is slaved to) under the reticle while the gun is
//!   selected;
//! - the route's waypoints (the current steerpoint larger, with its number; off the visor it
//!   waits crossed out in its direction).
//!
//! The HMCS shows only the horizon, the waypoints, the lock, the targeting pod's ground point
//! and the Sidewinder seeker's circle.
//!
//! The horizon, waypoints, lock, pipper and pod sight are drawn where they are in the world;
//! the speed and altitude boxes either side of the smoothed sight.
//!
//! `Action::HmdMode` (a key and a cockpit cap) steps the display through on, auto (blanked
//! while the head looks through the HUD glass, as the HMCS's HUD blanking) and off.
//!
//! Canvas pixels are angular as on the modern HUD (`hud::modern`): (x, y) is the direction
//! (x - CX, CY - y) / SCALE in the tangent plane one unit in front of the head.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::aircraft::Hmd;
use crate::camera::{EyeCamera, View, ViewState, XrHead};
use crate::canvas::{Canvas, CanvasTexture, CanvasUpload};
use crate::cockpit3d::HudGlass;
use crate::cockpit3d::hud_glass::HmdMaterial;
use crate::flight::{Aircraft, Player};
use crate::font::{Align, stroke_text_at};
use crate::hud::{HudCues, HudMessages, Stores, Waypoints};
use crate::input::{Action, ActionEvent};
use crate::settings::{AppState, Settings};
use crate::world::WorldPos;

pub struct HmdPlugin;

impl Plugin for HmdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Boarded>()
            .add_systems(
                Update,
                (switch_mode, attach, hmcs_align).chain().run_if(in_state(AppState::Flight)),
            )
            .add_systems(OnExit(AppState::Flight), (despawn, |mut b: ResMut<Boarded>| b.0 = None))
            .add_systems(
                PostUpdate,
                (draw, crate::hmd_cues::cues)
                    .after(bevy::transform::TransformSystems::Propagate)
                    .before(CanvasUpload)
                    .run_if(in_state(AppState::Flight)),
            );
    }
}

/// Canvas size, centre (the line of sight) and pixels per unit of the tangent plane: the visor
/// shows 40 x 30 degrees.
const WIDTH: usize = 880;
const HEIGHT: usize = 640;
const CX: f32 = WIDTH as f32 / 2.0;
const CY: f32 = HEIGHT as f32 / 2.0;
pub(crate) const SCALE: f32 = 1200.0;
/// The visor quad's distance in front of the eye (m); its size covers the canvas.
pub(crate) const DISTANCE: f32 = 0.6;
/// Symbols stay this many pixels inside the canvas edge.
const MARGIN: f32 = 30.0;
/// The speed and altitude boxes' inner edges from the centre (pixels, about 15 degrees).
const READOUT: f32 = 320.0;
/// Radius of the circle an off-visor steerpoint waits on (pixels, inside the boxes).
const OFF_VISOR: f32 = 250.0;
/// How far the boxes follow the sight sideways and stay on the visor (pixels).
const READOUT_SLACK: f32 = 80.0;
/// Ink (any colour but the transparent 0) and pen widths.
pub(crate) const INK: u8 = 15;
pub(crate) const PEN: f32 = 2.4;
const THIN: f32 = 1.8;
pub(crate) const TEXT: f32 = 15.0;

#[derive(Component)]
struct Visor;

/// When the helmet display shows (`Settings::hmd_mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum HmdMode {
    /// On, with the targets' cues wherever they are in view (the F-35's helmet,
    /// `crate::hmd_cues`; the other helmets show it as `On`).
    #[default]
    Cues,
    On,
    /// Blanked while the head looks through the HUD glass.
    Auto,
    Off,
}

impl HmdMode {
    /// The mode after this one on helmet `hmd` (CUES only on the F-35's).
    fn next(self, hmd: Hmd) -> Self {
        match self {
            HmdMode::Cues => HmdMode::On,
            HmdMode::On => HmdMode::Auto,
            HmdMode::Auto => HmdMode::Off,
            HmdMode::Off if hmd == Hmd::Hmds => HmdMode::Cues,
            HmdMode::Off => HmdMode::On,
        }
    }

    /// Its name on the HUD's message line and lit on the cockpit's cap (not off).
    pub fn name(self) -> &'static str {
        match self {
            HmdMode::Cues => "CUES",
            HmdMode::On => "ON",
            HmdMode::Auto => "AUTO",
            HmdMode::Off => "OFF",
        }
    }
}

/// The aircraft flown since the flight began (`switch_mode`).
#[derive(Resource, Default)]
struct Boarded(Option<crate::aircraft::AircraftKind>);

/// Steps the helmet display's mode (aircraft with one), remembered between runs when the game
/// started into the menu. The F-35's helmet, its only head-up display, is on whenever one is
/// boarded (the mode remembered off, say from another aircraft's helmet, turned on).
fn switch_mode(
    mut actions: MessageReader<ActionEvent>,
    mut settings: ResMut<Settings>,
    mut msg: ResMut<HudMessages>,
    mut boarded: ResMut<Boarded>,
    mut icp: ResMut<crate::viper::icp::Icp>,
) {
    let hmd = settings.aircraft.spec().hmd;
    // The F-16's: its symbology knob, off or back on (the DED's HMCS page has its settings).
    if settings.aircraft == crate::aircraft::AircraftKind::F16 {
        for ActionEvent(a) in actions.read() {
            if *a == Action::HmdMode {
                let p = &mut icp.power;
                p.hmcs = if p.hmcs == 0 { 4 } else { 0 };
                msg.show(if p.hmcs == 0 { "HMCS OFF" } else { "HMCS ON" });
            }
        }
        return;
    }
    if boarded.0 != Some(settings.aircraft) {
        boarded.0 = Some(settings.aircraft);
        if hmd == Hmd::Hmds && settings.hmd_mode == HmdMode::Off {
            settings.hmd_mode = HmdMode::Cues;
        }
    }
    let mut changed = false;
    for ActionEvent(a) in actions.read() {
        if *a == Action::HmdMode && hmd != Hmd::None {
            settings.hmd_mode = settings.hmd_mode.next(hmd);
            let name = if hmd == Hmd::Hmcs { "HMCS" } else { "HMD" };
            msg.show(format!("{name} {}", settings.hmd_mode.name()));
            changed = true;
        }
    }
    if changed && settings.initial_state == AppState::Menu {
        crate::prefs::Prefs::save_options(&settings);
    }
}

/// The eye camera: whether it is a camera itself (else the VR tracking root) and its children.
pub(crate) type Eyes<'w, 's> =
    Query<'w, 's, (Entity, Has<Camera3d>, Option<&'static Children>), With<EyeCamera>>;

/// What turns with the head in VR: the headset cameras, or glvr's head.
pub(crate) type Heads<'w, 's> = Query<'w, 's, (), Or<(With<Camera3d>, With<XrHead>)>>;

/// The entity turning with the head: in VR (where the eye camera is the tracking root) its
/// head (`XrHead`, `--gl-vr`, whose root is a camera itself) or first headset camera, else the
/// eye camera.
pub(crate) fn head_camera(eyes: &Eyes, heads: &Heads) -> Option<Entity> {
    let (e, camera, children) = eyes.iter().next()?;
    let head = children.and_then(|c| c.iter().find(|&c| heads.contains(c)));
    head.or(camera.then_some(e))
}

/// Spawns the visor on the head camera of an aircraft with a helmet-mounted display (and moves
/// it to the camera when the rig is rebuilt), shown in the cockpit views (not at a console).
#[allow(clippy::too_many_arguments)]
fn attach(
    mut commands: Commands,
    settings: Res<Settings>,
    view: Res<ViewState>,
    manning: Option<Res<crate::station::Manning>>,
    eyes: Eyes,
    heads: Heads,
    mut visors: Query<
        (Entity, Option<&ChildOf>, &mut Visibility, &MeshMaterial3d<HmdMaterial>),
        With<Visor>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<HmdMaterial>>,
    mut images: ResMut<Assets<Image>>,
    icp: Res<crate::viper::icp::Icp>,
) {
    let head = head_camera(&eyes, &heads).filter(|_| settings.aircraft.spec().hmd != Hmd::None);
    let Some(head) = head else {
        for (e, ..) in &visors {
            commands.entity(e).try_despawn();
        }
        return;
    };
    // Not at a console (the AC-130 gunner's, the MH-60R sensor operator's, an air defence
    // unit's): the helmet display is the pilot's seat's (and a gunner's cockpit's).
    // The F-16's HMCS by its symbology knob (powered by the mission computer, `viper`),
    // the others' by the mode.
    let f16 = settings.aircraft == crate::aircraft::AircraftKind::F16;
    let intensity = if f16 { icp.power.hmcs_intensity() } else { 1.0 };
    let on = if f16 { intensity > 0.0 } else { settings.hmd_mode != HmdMode::Off };
    let shown =
        matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear)
            && on
            && !manning.is_some_and(|m| m.console());
    if let Some((e, parent, mut vis, mat)) = visors.iter_mut().next() {
        if parent.map(|p| p.parent()) != Some(head) {
            commands.entity(head).add_child(e);
        }
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        if materials.get(&mat.0).is_some_and(|m| m.style.y != intensity)
            && let Some(mut m) = materials.get_mut(&mat.0)
        {
            m.style.y = intensity;
        }
        return;
    }
    let tex = CanvasTexture::coverage(Canvas::new(WIDTH, HEIGHT), &mut images);
    let material = materials.add(HmdMaterial {
        tint: Vec4::ZERO,
        image: tex.image.clone(),
        proj: Vec4::new(CX, CY, SCALE, SCALE),
        style: Vec4::new(1.0, 1.0, 0.0, 0.0),
        video: None,
        video_proj: Vec4::ZERO,
        mark: Default::default(),
        ink_depth: false,
    });
    // A little larger than the canvas (the shader leaves the rest clear).
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32) / SCALE * DISTANCE * 1.1;
    let visor = commands
        .spawn((
            Visor,
            tex,
            Mesh3d(meshes.add(Rectangle::from_size(size))),
            MeshMaterial3d(material),
            Transform::from_xyz(0.0, 0.0, -DISTANCE),
            if shown { Visibility::Inherited } else { Visibility::Hidden },
            // Only the eye cameras (not the targeting pod's or the recon cameras).
            RenderLayers::layer(crate::camera::MAIN_LOD_LAYER),
            NoFrustumCulling,
            NotShadowCaster,
        ))
        .id();
    commands.entity(head).add_child(visor);
}

/// The menu's scenes (`menu_scene`): a visor in front of a camera of theirs, drawn with
/// `draw_scene`; its entity carries the canvas.
pub(crate) fn spawn_scene_visor(
    commands: &mut Commands,
    head: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<HmdMaterial>,
    images: &mut Assets<Image>,
) -> Entity {
    let tex = CanvasTexture::coverage(Canvas::new(WIDTH, HEIGHT), images);
    let material = materials.add(HmdMaterial {
        tint: Vec4::ZERO,
        image: tex.image.clone(),
        proj: Vec4::new(CX, CY, SCALE, SCALE),
        style: Vec4::new(1.0, 1.0, 0.0, 0.0),
        video: None,
        video_proj: Vec4::ZERO,
        mark: Default::default(),
        ink_depth: false,
    });
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32) / SCALE * DISTANCE * 1.1;
    let visor = commands
        .spawn((
            tex,
            Mesh3d(meshes.add(Rectangle::from_size(size))),
            MeshMaterial3d(material),
            Transform::from_xyz(0.0, 0.0, -DISTANCE),
            Visibility::Inherited,
            RenderLayers::layer(crate::camera::MAIN_LOD_LAYER),
            NoFrustumCulling,
            NotShadowCaster,
        ))
        .id();
    commands.entity(head).add_child(visor);
    visor
}

/// A scene's visor: the head's and the aircraft's attitudes (world), the target locked
/// (direction in the aircraft's frame), the Sidewinder seeker (world direction), the gun line's
/// text, airspeed and altitude.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_scene(
    c: &mut Canvas,
    head: Quat,
    aircraft: Quat,
    lock: Option<Vec3>,
    seeker: Option<Vec3>,
    line: Option<String>,
    knots: f32,
    alt: f32,
    blink: bool,
    readouts: bool,
) {
    let frame = Frame {
        to_head: head.inverse(),
        declutter: 1,
        threats: Vec::new(),
        align: None,
        aircraft,
        reticle: true,
        sight: Some(head * Vec3::NEG_Z),
        lock: lock.map(|l| (l, true)),
        gun: None,
        rocket: None,
        seeker,
        pod: None,
        waypoints: Vec::new(),
        gun_line: line,
        blink,
        readouts,
        knots,
        alt,
    };
    draw_visor(c, &frame);
}

fn despawn(mut commands: Commands, visors: Query<Entity, With<Visor>>) {
    for e in &visors {
        commands.entity(e).try_despawn();
    }
}

/// The ray from `o` along `d` (the mesh's frame) passes through one of its triangles.
fn ray_hits_mesh(mesh: &Mesh, o: Vec3, d: Vec3) -> bool {
    use bevy::mesh::{Indices, VertexAttributeValues};
    let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return false;
    };
    let tri = |[a, b, c]: [usize; 3]| {
        let (Some(a), Some(b), Some(c)) = (p.get(a), p.get(b), p.get(c)) else { return false };
        ray_hits_triangle(o, d, [Vec3::from(*a), Vec3::from(*b), Vec3::from(*c)])
    };
    match mesh.indices() {
        Some(Indices::U16(i)) => i.as_chunks::<3>().0.iter().any(|t| tri(t.map(|k| k as usize))),
        Some(Indices::U32(i)) => i.as_chunks::<3>().0.iter().any(|t| tri(t.map(|k| k as usize))),
        None => (0..p.len() / 3).any(|k| tri([3 * k, 3 * k + 1, 3 * k + 2])),
    }
}

/// Möller-Trumbore: the ray from `o` along `d` crosses the triangle ahead of `o`.
fn ray_hits_triangle(o: Vec3, d: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return false;
    }
    let t = o - a;
    let u = t.dot(p) / det;
    let q = t.cross(e1);
    let v = d.dot(q) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && e2.dot(q) / det > 0.0
}

/// `d` turned towards `axis` until it is at most `limit` (rad) off it: the sim's seeker gimbals
/// (stealth_sim's `targeting::gimbal`).
fn gimbal(d: Vec3, axis: Vec3, limit: f32) -> Vec3 {
    let cos = d.dot(axis);
    if cos >= limit.cos() {
        return d;
    }
    let across = (d - axis * cos).try_normalize().unwrap_or_else(|| axis.any_orthonormal_vector());
    axis * limit.cos() + across * limit.sin()
}

/// Pixel of a direction in the head frame (x right, y up, -z forward); None behind.
fn project(d: Vec3) -> Option<Vec2> {
    let z = -d.z;
    (z > 1e-3).then(|| Vec2::new(CX + SCALE * d.x / z, CY - SCALE * d.y / z))
}

fn cross_out(c: &mut Canvas, q: Vec2, r: f32) {
    let k = r * 0.7;
    c.stroke(q - Vec2::splat(k), q + Vec2::splat(k), THIN, INK);
    c.stroke(q + Vec2::new(-k, k), q + Vec2::new(k, -k), THIN, INK);
}

fn on_visor(p: Vec2) -> bool {
    p.cmpge(Vec2::splat(MARGIN)).all()
        && p.cmple(Vec2::new(WIDTH as f32, HEIGHT as f32) - MARGIN).all()
}

/// Draws the visor's canvas for the head's pose this frame (after the transforms are
/// propagated, so the symbols keep up with the head).
#[allow(clippy::too_many_arguments)]
fn draw(
    mut visors: Query<(&ChildOf, &mut CanvasTexture, &Visibility), With<Visor>>,
    heads: Query<&GlobalTransform>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    cues: Res<HudCues>,
    stores: Res<Stores>,
    mfd: Res<crate::mfd::MfdState>,
    combat: Option<Res<crate::combat::Combat>>,
    waypoints: Res<Waypoints>,
    settings: Res<Settings>,
    time: Res<Time>,
    theater: Option<Res<crate::world::Theater>>,
    glass: Query<(&GlobalTransform, &Mesh3d), With<HudGlass>>,
    meshes: Res<Assets<Mesh>>,
    mut blank: Local<bool>,
    hud: crate::hud::HudParams,
    (icp, emitters): (Res<crate::viper::icp::Icp>, Res<crate::rwr::Emitters>),
) {
    let Ok((parent, mut tex, vis)) = visors.single_mut() else { return };
    if *vis == Visibility::Hidden {
        return;
    }
    let (Ok(head), Ok((a, pos))) = (heads.get(parent.parent()), aircraft.single()) else {
        return;
    };
    let head = head.compute_transform();
    let tex = &mut *tex;
    let f16 = settings.aircraft == crate::aircraft::AircraftKind::F16;
    // Auto (the F-16's HUD BLNK): blank while the line of sight passes through the HUD glass
    // (the HUD shows there).
    let auto = if f16 { icp.hud_blnk } else { settings.hmd_mode == HmdMode::Auto };
    let over_hud = auto
        && glass.iter().any(|(g, mesh)| {
            meshes.get(&mesh.0).is_some_and(|m| {
                let to_glass = g.affine().inverse();
                let o = to_glass.transform_point3(head.translation);
                let d = to_glass.transform_vector3(head.rotation * Vec3::NEG_Z);
                ray_hits_mesh(m, o, d)
            })
        });
    // The F-16's CKPT BLNK: blank while the line of sight is on the cockpit (below the glare
    // shield ahead, the canopy sill aside); neither blanks while the helmet is aligned.
    let look = a.orientation.inverse() * (head.rotation * Vec3::NEG_Z);
    use crate::viper::icp::AlignStage;
    let aligning = f16 && !matches!(icp.hmcs.stage, AlignStage::Idle | AlignStage::Done);
    let in_cockpit = f16 && icp.ckpt_blnk && !aligning && looks_into_cockpit(look);
    if over_hud && !aligning || in_cockpit {
        if !*blank {
            tex.canvas.px.fill(0);
            tex.dirty = true;
            *blank = true;
        }
        return;
    }
    *blank = false;
    let head = head.rotation;
    tex.canvas.px.fill(0);
    // The F-16's helmet as aligned to the aircraft: every symbol off by its misalignment.
    let misalign = if f16 { icp.hmcs.rotation() } else { Quat::IDENTITY };
    let full = settings.aircraft.spec().hmd.full();
    // The F-35's virtual HUD: the HUD's symbols where the nose is (the speed and altitude
    // boxes the visor carries step aside while they are in view).
    let virtual_hud = (settings.aircraft.spec().hmd == Hmd::Hmds)
        .then(|| hud.frame(mfd.camera_shown()))
        .flatten();
    let nose_in_view = (head.inverse() * (a.orientation * Vec3::NEG_Z)).z < -READOUTS_COS;
    let waypoints = waypoints
        .points
        .iter()
        .enumerate()
        .filter(|_| !a.damage.autopilot_failed)
        .filter_map(|(i, w)| {
            let alt = theater.as_ref().map_or(a.ground_altitude as f64, |t| {
                t.ground_wu(w.east, w.north, a.ground_altitude, a.over_deck)
            });
            let p = crate::world::wu_to_bevy(w.east, w.north, alt);
            Some(((p - pos.0).as_vec3().try_normalize()?, i, i == waypoints.current))
        })
        .collect();
    // The RWR's threats on the F-16's helmet (RWR DSPLY): their symbols in their directions.
    let threats = if f16 && icp.rwr_dsply {
        let (oe, on, _) = crate::world::bevy_to_wu(pos.0);
        emitters
            .list
            .iter()
            .filter_map(|t| {
                let wu = crate::world::WU;
                let (de, dn) = ((t.east - oe) * wu, (t.north - on) * wu);
                // A site on the ground lies under the horizon by the aircraft's height.
                let down = if t.air { 0.0 } else { a.altitude as f64 * 0.3048 };
                Vec3::new(de as f32, -down as f32, -dn as f32)
                    .try_normalize()
                    .map(|d| (d, t.label.clone()))
            })
            .collect()
    } else {
        Vec::new()
    };
    let align =
        aligning.then(|| (icp.hmcs.stage, a.orientation * Vec3::NEG_Z, a.orientation * Vec3::Y));
    let frame = Frame {
        to_head: misalign * head.inverse(),
        declutter: if f16 { icp.declutter } else { 1 },
        threats,
        align,
        aircraft: a.orientation,
        reticle: full,
        sight: mfd.av.helmet,
        lock: cues.helmet_lock,
        // A turret's while it follows the helmet, a fixed gun's (no slave) along the nose.
        gun: cues
            .turret_gun
            .filter(|_| full && matches!(stores.gun_slave, Some("HMS") | None))
            .map(|g| g.dir),
        rocket: cues.rocket.filter(|_| full).map(|r| (r.dir, r.range_m)),
        seeker: combat.and_then(|c| {
            // East, north, up to the world frame (x east, y up, -z north).
            let [e, n, u] = c.sim.helmet_seeker()?;
            let stepped = Vec3::new(e as f32, u as f32, -n as f32);
            // The sim moves the seeker 15 times a second: aimed here every frame as the sim
            // aims it (at the held lock, else along the smoothed helmet sight, as far as the
            // gimbals turn from the nose) it follows the head as smoothly as the reticle.
            let aim = if c.sim.helmet_seeker_held() {
                cues.helmet_lock.map(|(d, _)| a.orientation * d)
            } else {
                mfd.av.helmet
            };
            Some(aim.map_or(stepped, |d| {
                gimbal(d, a.orientation * Vec3::NEG_Z, stealth_sim::SEEKER_GIMBAL as f32)
            }))
        }),
        pod: mfd
            .av
            .sight_ground()
            .and_then(|p| {
                let eye = pos.0 + (a.orientation * settings.cockpit_eye()).as_dvec3();
                (p - eye).as_vec3().try_normalize()
            })
            .or(mfd.av.sight_direction()),
        waypoints,
        gun_line: (full && stores.gun_selected).then(|| {
            let rounds = stores.gun_rounds.unwrap_or(0);
            match stores.gun_slave {
                Some(s) => format!("GUN {rounds} {s}"),
                None => format!("GUN {rounds}"),
            }
        }),
        blink: crate::hud::blink(&time),
        knots: a.knots().max(0.0),
        alt: a.altitude.clamp(0.0, 65535.0),
        readouts: virtual_hud.is_none() || !nose_in_view,
    };
    draw_visor(&mut tex.canvas, &frame);
    if let Some(f) = virtual_hud {
        draw_nose_hud(&mut tex.canvas, f, head.inverse() * a.orientation);
    }
    tex.dirty = true;
}

/// The F-35's virtual HUD: the HUD's frame `f` drawn on the visor where the nose is
/// (`to_head`: the aircraft's frame to the head's).
pub(crate) fn draw_nose_hud(c: &mut Canvas, mut f: crate::hud::HudFrame, to_head: Quat) {
    f.field_bottom = None;
    f.field_top = None;
    // Drawn at a large combiner's scale (the aircraft's own is for a HUD glass it doesn't
    // have): the text and tapes as large on the visor as on such a HUD. The visor reads
    // the canvas back at the scale it was drawn at, or the pitch ladder, the horizon and
    // the flight path marker would swing that many times too far.
    f.scale = crate::hud::modern::SCALE;
    let mut h = Canvas::new(crate::hud::modern::WIDTH, crate::hud::modern::HEIGHT);
    crate::hud::modern::draw(&mut h, &f);
    draw_virtual_hud(c, &h, f.scale, to_head);
}

/// What the visor shows this frame.
struct Frame {
    /// World to head frame.
    to_head: Quat,
    /// The F-16's declutter level (1 everything; 2 no readouts; 3 neither the horizon nor the
    /// route).
    declutter: u8,
    /// The RWR's threats (world direction, symbol).
    threats: Vec<(Vec3, String)>,
    /// The F-16's helmet alignment under way: its step, the aircraft's nose and up (world).
    align: Option<(crate::viper::icp::AlignStage, Vec3, Vec3)>,
    /// The aircraft's attitude (the cues are in its frame).
    aircraft: Quat,
    /// The line of sight reticle (not on the HMCS).
    reticle: bool,
    /// The smoothed helmet sight (world).
    sight: Option<Vec3>,
    /// The locked target (aircraft frame) and whether it is an aircraft.
    lock: Option<(Vec3, bool)>,
    /// The gun's pipper (aircraft frame): a turret's while it is slaved to the helmet, a fixed
    /// gun's while it is selected.
    gun: Option<Vec3>,
    /// Rockets selected: where one fired now lands (aircraft frame) and its range (m).
    rocket: Option<(Vec3, f32)>,
    /// Where the Sidewinder seeker looks (world).
    seeker: Option<Vec3>,
    /// Where the targeting pod looks (world direction from the eye: its ground point, else along
    /// its sight), while it is up.
    pod: Option<Vec3>,
    /// The route's waypoints (world direction, index, the current steerpoint).
    waypoints: Vec<(Vec3, usize, bool)>,
    gun_line: Option<String>,
    blink: bool,
    /// Airspeed (knots) and altitude (feet), boxed either side of the visor's centre (unless
    /// not `readouts`: the virtual HUD's are in view).
    readouts: bool,
    knots: f32,
    alt: f32,
}

fn draw_visor(c: &mut Canvas, f: &Frame) {
    c.reset_clip();
    let head = |d_aircraft: Vec3| f.to_head * (f.aircraft * d_aircraft);
    let lo = Vec2::splat(MARGIN);
    let hi = Vec2::new(WIDTH as f32, HEIGHT as f32) - MARGIN;
    let centre =
        f.sight.and_then(|d| project(f.to_head * d)).map_or(Vec2::new(CX, CY), |p| p.clamp(lo, hi));
    // Line of sight reticle.
    if f.reticle {
        for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            c.stroke(centre + d * 6.0, centre + d * 18.0, PEN, INK);
        }
    }
    if let Some(p) = f.seeker.and_then(|d| project(f.to_head * d)) {
        c.ring(p, stealth_sim::HELMET_SEEKER.tan() as f32 * SCALE, THIN, INK);
    }
    // The helmet's alignment: its cross on the visor's middle (coarse), the aircraft's
    // boresight cross as the helmet has it (fine), with its vertical line (roll).
    if let Some((stage, nose, up)) = f.align {
        use crate::viper::icp::AlignStage as S;
        let arm = 30.0;
        let at = match stage {
            S::Coarse => Some(Vec2::new(CX, CY)),
            _ => project(f.to_head * nose),
        };
        if let Some(p) = at {
            c.stroke(p - Vec2::X * arm, p + Vec2::X * arm, PEN, INK);
            c.stroke(p - Vec2::Y * arm, p + Vec2::Y * arm, PEN, INK);
            if stage == S::Roll
                && let (Some(a), Some(b)) = (
                    project(f.to_head * (nose + up * 0.12)),
                    project(f.to_head * (nose - up * 0.12)),
                )
            {
                c.stroke(a, b, THIN, INK);
            }
            let word = if stage == S::Coarse { "READY" } else { "FA" };
            stroke_text_at(c, p.x, p.y + 60.0, word, TEXT, PEN * 0.85, INK, Align::Centre);
        }
        return;
    }
    for (d, label) in &f.threats {
        if let Some(p) = project(f.to_head * *d).filter(|&p| on_visor(p)) {
            stroke_text_at(c, p.x, p.y, label, TEXT, PEN * 0.85, INK, Align::Centre);
        }
    }
    if f.declutter < 3 {
        horizon(c, f.to_head);
    }
    for &(d, i, current) in f.waypoints.iter().filter(|_| f.declutter < 3) {
        let d = f.to_head * d;
        let Some(p) = project(d).filter(|&p| on_visor(p)) else {
            // The steerpoint off the visor waits on a circle inside the readouts in its
            // direction, crossed out, so the route is never lost.
            if current && let Some(dir) = Vec2::new(d.x, -d.y).try_normalize() {
                let q = Vec2::new(CX, CY) + dir * OFF_VISOR;
                c.ring(q, 9.0, PEN, INK);
                cross_out(c, q, 9.0);
                let n = (i + 1).to_string();
                stroke_text_at(c, q.x, q.y + 28.0, &n, TEXT, PEN * 0.85, INK, Align::Centre);
            }
            continue;
        };
        if current {
            c.ring(p, 9.0, PEN, INK);
            let n = (i + 1).to_string();
            stroke_text_at(c, p.x, p.y + 28.0, &n, TEXT, PEN * 0.85, INK, Align::Centre);
        } else {
            c.ring(p, 5.0, THIN, INK);
        }
    }
    if let Some(d) = f.pod.map(|d| f.to_head * d) {
        match project(d).filter(|&p| on_visor(p)) {
            Some(p) => {
                c.ring(p, 9.0, THIN, INK);
                c.circle(p.x, p.y, 1.8, INK);
            }
            // Off the visor: crossed out on the circle in its direction.
            None => {
                if let Some(dir) = Vec2::new(d.x, -d.y).try_normalize() {
                    let q = Vec2::new(CX, CY) + dir * OFF_VISOR;
                    c.ring(q, 9.0, THIN, INK);
                    cross_out(c, q, 9.0);
                }
            }
        }
    }
    if let Some((d, air)) = f.lock {
        let d = head(d);
        match project(d).filter(|&p| on_visor(p)) {
            Some(p) if air => diamond(c, p, 16.0, PEN),
            Some(p) => c.frame(p - Vec2::splat(14.0), p + Vec2::splat(14.0), PEN, INK),
            // Off the visor: an arrow from the reticle towards it.
            None => {
                let dir = Vec2::new(d.x, -d.y).try_normalize().unwrap_or(Vec2::Y);
                let (a, b) = (centre + dir * 40.0, centre + dir * 110.0);
                let side = Vec2::new(-dir.y, dir.x);
                c.stroke(a, b, PEN, INK);
                c.polyline(
                    &[b - dir * 14.0 + side * 9.0, b, b - dir * 14.0 - side * 9.0],
                    PEN,
                    INK,
                );
            }
        }
    }
    if let Some(g) = f.gun.and_then(|d| project(head(d))) {
        // Kept on the visor, crossed out when it is not where the rounds go.
        let q = g.clamp(lo, hi);
        let r = 20.0;
        c.ring(q, r, PEN, INK);
        c.ring(q, 1.5, PEN * 1.4, INK);
        if q != g && f.blink {
            c.stroke(q - Vec2::splat(r * 0.7), q + Vec2::splat(r * 0.7), THIN, INK);
            c.stroke(q + Vec2::new(-r * 0.7, r * 0.7), q + Vec2::new(r * 0.7, -r * 0.7), THIN, INK);
        }
    }
    if let Some((d, m)) = f.rocket
        && let Some(g) = project(head(d))
    {
        let q = g.clamp(lo, hi);
        let r = 18.0;
        crate::hud::modern::rocket_reticle(c, q, r, q != g && f.blink);
        let km = format!("{:.1}", m / 1000.0);
        stroke_text_at(c, q.x, q.y + r + 26.0, &km, TEXT, PEN * 0.85, INK, Align::Centre);
    }
    if let Some(s) = &f.gun_line {
        stroke_text_at(c, centre.x, centre.y + 150.0, s, TEXT, PEN * 0.85, INK, Align::Centre);
    }
    // Speed and altitude as on the HUD: the boxed readouts only, either side of the smoothed
    // sight like the reticle (head tremor does not shake them), as far as the visor has room.
    let at = centre.clamp(
        Vec2::new(CX - READOUT_SLACK, MARGIN + 20.0),
        Vec2::new(CX + READOUT_SLACK, HEIGHT as f32 - MARGIN - 20.0),
    );
    if !f.readouts || f.declutter >= 2 {
        return;
    }
    let speed = format!("{}", f.knots.round() as i32);
    crate::hud::modern::boxed(c, at.x - READOUT, at.y, &speed, 3, Align::Left);
    let alt = crate::hud::modern::altitude_text(f.alt);
    crate::hud::modern::boxed(c, at.x + READOUT, at.y, &alt, 6, Align::Right);
}

/// The line of sight (aircraft frame) is on the cockpit: below the glare shield ahead (some 11
/// degrees down), the canopy sill aside (some 50 degrees down abeam and behind).
fn looks_into_cockpit(look: Vec3) -> bool {
    let az = look.x.atan2(-look.z);
    let el = look.y.clamp(-1.0, 1.0).asin();
    let side = if az.cos() < 0.0 { 1.0 } else { az.sin().abs() };
    el < (-11.0 - 39.0 * side).to_radians()
}

/// The F-16's HMCS alignment (the DED's HMCS ALIGN page): the coarse step taken where the head
/// looks (the pilot looking at the HUD's cross: what is left is how far off it), the fine
/// steps moved with the cursor slew.
#[allow(clippy::too_many_arguments)]
fn hmcs_align(
    settings: Res<Settings>,
    mut icp: ResMut<crate::viper::icp::Icp>,
    controls: Res<crate::input::FlightControls>,
    time: Res<Time>,
    eyes: Eyes,
    heads: Heads,
    transforms: Query<&GlobalTransform>,
    aircraft: Query<&Aircraft, With<Player>>,
) {
    use crate::viper::icp::AlignStage as S;
    if settings.aircraft != crate::aircraft::AircraftKind::F16 {
        return;
    }
    // Degrees a second the slew moves the fine alignment.
    const RATE: f32 = 1.0;
    let step = RATE.to_radians() * time.delta_secs();
    let slew = controls.slew;
    match icp.hmcs.stage {
        S::AzEl if slew != Vec2::ZERO => {
            icp.hmcs.error.x += slew.x * step;
            icp.hmcs.error.y += slew.y * step;
        }
        S::Roll if slew.x != 0.0 => icp.hmcs.error.z += slew.x * step,
        _ => {}
    }
    if icp.hmcs.capture {
        icp.hmcs.capture = false;
        let head = head_camera(&eyes, &heads).and_then(|e| transforms.get(e).ok());
        if let (Some(head), Ok(a)) = (head, aircraft.single()) {
            let look = a.orientation.inverse() * (head.rotation() * Vec3::NEG_Z);
            icp.hmcs.error.x = look.x.atan2(-look.z);
            icp.hmcs.error.y = look.y.clamp(-1.0, 1.0).asin();
        }
    }
}

/// The virtual HUD's symbols are drawn while the nose is within this cosine of the line of
/// sight (about 55 degrees: the HUD canvas's corners); its boxes replace the visor's within it.
const VIRTUAL_HUD_COS: f32 = 0.57;
/// The virtual HUD's speed and altitude boxes are on the visor while the nose is within this
/// cosine of the line of sight (about 12 degrees): the visor's own step aside for them.
const READOUTS_COS: f32 = 0.978;

/// The HUD canvas `hud` (`hud::modern`'s canvas, its centre the nose, drawn at `scale` pixels
/// per unit of the tangent plane: its `HudFrame::scale`) drawn on the visor where it lies seen
/// from the head (`to_head`: the aircraft's frame to the head's): each visor pixel looks along
/// its direction into the HUD's.
fn draw_virtual_hud(c: &mut Canvas, hud: &Canvas, scale: f32, to_head: Quat) {
    use crate::hud::modern::{CX as HX, CY as HY};
    let hs = scale;
    let nose = to_head * Vec3::NEG_Z;
    if -nose.z < VIRTUAL_HUD_COS {
        return;
    }
    let m = Mat3::from_quat(to_head.inverse());
    let (hw, hh) = (hud.w as i32, hud.h as i32);
    for y in 0..HEIGHT {
        let dy = (CY - y as f32 - 0.5) / SCALE;
        for x in 0..WIDTH {
            let d = m * Vec3::new((x as f32 + 0.5 - CX) / SCALE, dy, -1.0);
            if d.z > -1e-3 {
                continue;
            }
            let hx = (HX + hs * d.x / -d.z) as i32;
            let hy = (HY - hs * d.y / -d.z) as i32;
            if hx >= 0 && hy >= 0 && hx < hw && hy < hh && hud.px[(hy * hw + hx) as usize] != 0 {
                c.px[y * WIDTH + x] = INK;
            }
        }
    }
}

/// The horizon: the level great circle round the head's heading, as far as the visor reaches.
fn horizon(c: &mut Canvas, to_head: Quat) {
    let fwd = to_head.inverse() * Vec3::NEG_Z;
    // Looking straight down (up), the horizon lies the way the top (bottom) of the head points.
    let up = to_head.inverse() * Vec3::Y * -fwd.y.signum();
    let level = Vec3::new(fwd.x, 0.0, fwd.z)
        .try_normalize()
        .unwrap_or_else(|| up.with_y(0.0).normalize_or(Vec3::NEG_Z));
    let right = Vec3::new(-level.z, 0.0, level.x);
    let pts: Vec<Option<Vec2>> = (-30..=30)
        .map(|k| {
            let t = (k as f32 * 2.0).to_radians();
            project(to_head * (level * t.cos() + right * t.sin()))
        })
        .collect();
    let mut run = Vec::new();
    for p in pts.into_iter().chain([None]) {
        match p {
            Some(p) => run.push(p),
            None => {
                if run.len() > 1 {
                    c.polyline(&run, PEN, INK);
                }
                run.clear();
            }
        }
    }
}

pub(crate) fn diamond(c: &mut Canvas, p: Vec2, r: f32, w: f32) {
    c.polyline(
        &[
            p + Vec2::new(0.0, -r),
            p + Vec2::new(r, 0.0),
            p + Vec2::new(0.0, r),
            p + Vec2::new(-r, 0.0),
            p + Vec2::new(0.0, -r),
        ],
        w,
        INK,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Within the gimbals the seeker looks along the sight; beyond them it stops at their limit
    /// on the sight's side of the nose.
    #[test]
    fn seeker_gimbals() {
        let limit = stealth_sim::SEEKER_GIMBAL as f32;
        let nose = Vec3::NEG_Z;
        let near = Quat::from_rotation_y(0.3) * nose;
        assert!(gimbal(near, nose, limit).distance(near) < 1e-6);
        let far = Quat::from_rotation_y(1.2) * nose;
        let held = gimbal(far, nose, limit);
        assert!((held.angle_between(nose) - limit).abs() < 1e-4);
        assert!(held.x < 0.0, "turned left as the sight: {held}");
        let back = gimbal(-nose, nose, limit);
        assert!((back.angle_between(nose) - limit).abs() < 1e-4);
    }

    fn frame(head: Quat) -> Frame {
        Frame {
            to_head: head.inverse(),
            declutter: 1,
            threats: Vec::new(),
            align: None,
            aircraft: Quat::IDENTITY,
            reticle: true,
            sight: None,
            lock: None,
            gun: None,
            rocket: None,
            seeker: None,
            pod: None,
            waypoints: Vec::new(),
            gun_line: None,
            blink: true,
            readouts: true,
            knots: 0.0,
            alt: 0.0,
        }
    }

    /// The virtual HUD's symbols lie where the nose is: straight ahead in the middle of the
    /// visor, off it looking aside.
    #[test]
    fn virtual_hud_follows_the_nose() {
        let mut hud = Canvas::new(crate::hud::modern::WIDTH, crate::hud::modern::HEIGHT);
        let (hx, hy) = (crate::hud::modern::CX as usize, crate::hud::modern::CY as usize);
        hud.px[hy * hud.w + hx] = 1;
        let lit = |to_head: Quat| {
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw_virtual_hud(&mut c, &hud, crate::hud::modern::SCALE, to_head);
            c.px.iter().position(|&p| p == INK).map(|i| (i % WIDTH, i / WIDTH))
        };
        let (x, y) = lit(Quat::IDENTITY).unwrap();
        assert!((x as f32 - CX).abs() <= 1.0 && (y as f32 - CY).abs() <= 1.0, "{x} {y}");
        // The head turned 10 degrees left: the nose to the right of the visor's middle.
        let (x, _) = lit(Quat::from_rotation_y(-10f32.to_radians())).unwrap();
        assert!(x as f32 > CX + 150.0, "{x}");
        // Looking back: nothing.
        assert!(lit(Quat::from_rotation_y(std::f32::consts::PI)).is_none());
    }

    /// The virtual HUD is conformal: a symbol drawn at an angle off the nose is on the visor at
    /// that angle, whatever scale the HUD's canvas was drawn at.
    #[test]
    fn virtual_hud_symbols_lie_at_their_angles() {
        // (Within the canvas's top at both scales.)
        let el = 5f32.to_radians();
        for scale in [crate::hud::modern::SCALE, 2080.0] {
            let mut hud = Canvas::new(crate::hud::modern::WIDTH, crate::hud::modern::HEIGHT);
            let (hx, hy) = (crate::hud::modern::CX, crate::hud::modern::CY - scale * el.tan());
            hud.px[hy as usize * hud.w + hx as usize] = 1;
            let mut c = Canvas::new(WIDTH, HEIGHT);
            draw_virtual_hud(&mut c, &hud, scale, Quat::IDENTITY);
            let lit: Vec<usize> =
                c.px.iter()
                    .enumerate()
                    .filter(|(_, p)| **p == INK)
                    .map(|(i, _)| i / WIDTH)
                    .collect();
            let want = CY - SCALE * el.tan();
            assert!(
                !lit.is_empty() && lit.iter().all(|&y| (y as f32 - want).abs() <= 2.0),
                "{scale}: {lit:?} {want}"
            );
        }
    }

    /// The helmet HUD, nose 6 degrees up and the head level: its horizon line is on the real
    /// horizon (the visor's middle row), not twice as far below it (the F-35's canvas scale read
    /// back at the large combiner's), whatever scale it is drawn at.
    #[test]
    fn virtual_hud_horizon_is_the_horizon() {
        for scale in [crate::hud::modern::SCALE, 2080.0] {
            horizon_at(scale);
        }
    }

    fn horizon_at(scale: f32) {
        use crate::hud::modern;
        // (The horizon inside the HUD's field at both scales.)
        let pitch = 6f32.to_radians();
        let nose_up = Quat::from_rotation_x(pitch);
        let f = crate::hud::HudFrame {
            scale,
            orientation: nose_up,
            path_dir: nose_up * Vec3::NEG_Z,
            pitch: (pitch / std::f32::consts::TAU * 65536.0) as i16,
            knots: 420,
            alt: 12_000,
            gees: 16,
            ..Default::default()
        };
        let mut h = Canvas::new(modern::WIDTH, modern::HEIGHT);
        modern::draw(&mut h, &f);
        let mut c = Canvas::new(WIDTH, HEIGHT);
        // The aircraft's frame to the level head's.
        draw_virtual_hud(&mut c, &h, f.scale, nose_up);
        let row = |y: f32| {
            (y as usize - 2..=y as usize + 2)
                .map(|r| c.px[r * WIDTH..(r + 1) * WIDTH].iter().filter(|&&p| p == INK).count())
                .sum::<usize>()
        };
        let horizon = row(CY);
        let doubled = row(CY + SCALE * pitch.tan());
        assert!(
            horizon > 100 && horizon > 3 * doubled,
            "{scale}: horizon {horizon}, doubled {doubled}"
        );
    }

    /// The line of sight through a triangle ahead, not one behind or beside it.
    #[test]
    fn ray_through_the_glass() {
        let glass =
            [Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, -1.0, -2.0), Vec3::new(0.0, 1.0, -2.0)];
        assert!(ray_hits_triangle(Vec3::ZERO, Vec3::NEG_Z, glass));
        assert!(!ray_hits_triangle(Vec3::ZERO, Vec3::Z, glass));
        assert!(!ray_hits_triangle(Vec3::ZERO, Vec3::new(1.0, 0.0, -1.0), glass));
        let mesh = Mesh::from(Rectangle::new(0.2, 0.1)).translated_by(Vec3::new(0.0, 0.0, -0.5));
        assert!(ray_hits_mesh(&mesh, Vec3::ZERO, Vec3::NEG_Z));
        assert!(!ray_hits_mesh(&mesh, Vec3::ZERO, Vec3::new(0.0, 0.3, -1.0)));
    }

    /// The mode steps on, auto, off and round again.
    #[test]
    fn mode_cycles() {
        let m = HmdMode::default();
        let f35 = |m: HmdMode| m.next(Hmd::Hmds);
        assert_eq!(
            [m, f35(m), f35(f35(m)), f35(f35(f35(m))), f35(f35(f35(f35(m))))],
            [HmdMode::Cues, HmdMode::On, HmdMode::Auto, HmdMode::Off, HmdMode::Cues]
        );
        // The other helmets skip CUES.
        assert_eq!(HmdMode::Off.next(Hmd::Hmcs), HmdMode::On);
        assert_eq!(HmdMode::Cues.next(Hmd::Hmcs), HmdMode::On);
    }

    fn ink(c: &Canvas, x0: usize, x1: usize, y0: usize, y1: usize) -> usize {
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| c.px[y * c.w + x] != 0)
            .count()
    }

    /// Level: the horizon runs through the reticle; looking 10 degrees down it is above it
    /// (left of the speed box).
    #[test]
    fn horizon_follows_the_head() {
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &frame(Quat::IDENTITY));
        assert!(ink(&c, 0, 100, CY as usize - 3, CY as usize + 3) > 150);
        let down = Quat::from_rotation_x(-10f32.to_radians());
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &frame(down));
        let y = CY - SCALE * 10f32.to_radians().tan();
        assert!(ink(&c, 0, 100, y as usize - 3, y as usize + 3) > 150);
        assert_eq!(ink(&c, 0, 100, CY as usize - 3, CY as usize + 3), 0);
    }

    /// The speed and altitude boxes either side of the centre, whichever way the head looks.
    #[test]
    fn speed_and_altitude_boxes() {
        let mut f = frame(Quat::from_rotation_x(-0.5));
        f.reticle = false;
        (f.knots, f.alt) = (350.0, 12_340.0);
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        let (l, r, cy) = ((CX - READOUT) as usize, (CX + READOUT) as usize, CY as usize);
        assert!(ink(&c, l, l + 40, cy - 8, cy + 8) > 0, "speed");
        assert!(ink(&c, r - 60, r, cy - 8, cy + 8) > 0, "altitude");
        assert_eq!(ink(&c, l + 80, r - 120, cy - 8, cy + 8), 0, "nothing between");
    }

    /// A lock and the gun pipper sit on their directions; a lock behind gets an arrow.
    #[test]
    fn lock_and_pipper() {
        let right = Vec3::new(0.1, 0.0, -1.0);
        let mut f = frame(Quat::from_rotation_x(0.05));
        f.lock = Some((right, false));
        f.gun = Some(right);
        let p = project(f.to_head * right).unwrap();
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        let (x, y) = (p.x as usize, p.y as usize);
        assert!(ink(&c, x + 12, x + 17, y - 3, y + 3) > 0, "box edge");
        assert!(ink(&c, x + 18, x + 23, y - 3, y + 3) > 0, "pipper ring");
        // Behind: the arrow points right from the reticle.
        f.lock = Some((Vec3::new(1.0, 0.0, 1.0), false));
        f.gun = None;
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        let (cx, cy) = (CX as usize, CY as usize);
        assert!(ink(&c, cx + 60, cx + 100, cy - 4, cy + 4) > 0);
        assert_eq!(ink(&c, cx - 100, cx - 60, cy - 4, cy + 4), 0);
    }

    /// The reticle sits on the smoothed sight, not the centre of the head.
    #[test]
    fn reticle_on_the_sight() {
        let mut f = frame(Quat::IDENTITY);
        f.sight = Some(Vec3::new(0.05, 0.0, -1.0).normalize());
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        let (x, cy) = ((CX + SCALE * 0.05) as usize, CY as usize);
        assert!(ink(&c, x + 6, x + 18, cy - 2, cy + 2) > 0);
        assert_eq!(ink(&c, CX as usize - 4, CX as usize + 4, cy - 30, cy - 6), 0);
    }

    /// The HMCS: no reticle; the waypoints where they are, the steerpoint larger.
    #[test]
    fn hmcs_waypoints_no_reticle() {
        let mut f = frame(Quat::IDENTITY);
        f.reticle = false;
        let (a, b) = (Vec3::new(0.1, -0.05, -1.0), Vec3::new(-0.1, -0.05, -1.0));
        f.waypoints = vec![(a.normalize(), 0, true), (b.normalize(), 1, false)];
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        let (cx, cy) = (CX as usize, CY as usize);
        assert_eq!(ink(&c, cx - 4, cx + 4, cy - 20, cy - 5), 0, "no reticle");
        let p = project(a).unwrap();
        let (x, y) = (p.x as usize, p.y as usize);
        assert!(ink(&c, x + 7, x + 11, y - 2, y + 2) > 0, "steerpoint ring");
        assert!(ink(&c, x - 8, x + 8, y + 18, y + 38) > 0, "its number");
        let q = project(b).unwrap();
        let (x, y) = (q.x as usize, q.y as usize);
        assert!(ink(&c, x + 3, x + 7, y - 2, y + 2) > 0, "waypoint ring");
        assert_eq!(ink(&c, x + 8, x + 11, y - 2, y + 2), 0, "smaller");
    }

    /// A steerpoint off the visor (here behind, up to the right) waits crossed out on the circle
    /// in its direction; other waypoints off the visor are not drawn.
    #[test]
    fn steerpoint_off_the_visor() {
        let mut f = frame(Quat::IDENTITY);
        f.reticle = false;
        f.waypoints = vec![(Vec3::new(1.0, 1.0, 0.5).normalize(), 0, true)];
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        let q = Vec2::new(CX, CY) + Vec2::new(1.0, -1.0).normalize() * OFF_VISOR;
        let (x, y) = (q.x as usize, q.y as usize);
        assert!(ink(&c, x - 3, x + 3, y - 3, y + 3) > 0, "crossed out");
        assert!(ink(&c, x - 8, x + 8, y + 18, y + 38) > 0, "its number");
        f.waypoints[0].2 = false;
        let mut c = Canvas::new(WIDTH, HEIGHT);
        draw_visor(&mut c, &f);
        assert_eq!(ink(&c, x - 12, x + 12, y - 12, y + 40), 0);
    }
}
