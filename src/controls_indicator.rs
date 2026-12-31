//! The controls indicator (`Action::ControlsIndicator`, Right Ctrl + Enter): a small see-through
//! panel with where the stick, the throttle, the rudder and the toe brakes stand, and what the
//! stick is trimmed to. On the screen it is in the lower left corner, in the headset it stands
//! left of the HUD in the cockpit.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::canvas::Canvas;
use crate::cockpit3d::CockpitRoot;
use crate::cockpit3d::hud_glass::{LeaveSharp, OverlayMaterial};
use crate::flight::{Aircraft, FlightConstants, FlightSystems, Player};
use crate::input::{Action, ActionEvent, FlightControls};
use crate::settings::{AppState, Settings};

/// The panel's inks (sRGB): its ground, its lines and what shows trim and brakes.
const INKS: [[u8; 4]; 4] = [[0, 0, 0, 0], [70, 40, 40, 110], [225, 30, 30, 255], [255; 4]];
const GROUND: u8 = 1;
const RED: u8 = 2;
const WHITE: u8 = 3;

/// Its texture's size (pixels), each the mean of `FINE` x `FINE` drawn.
const PIXELS: usize = 192;
const FINE: usize = 2;

/// Its size on the screen (percent of the height) and its gap to the corner.
const SHARE: f32 = 22.0;
const GAP: f32 = 1.5;

/// In the headset: its middle and its width (m, cockpit frame, the eye at the origin).
const AT: Vec3 = Vec3::new(-0.27, -0.055, -0.52);
const WIDTH: f32 = 0.12;

pub struct ControlsIndicatorPlugin;

impl Plugin for ControlsIndicatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ControlsIndicator>().add_systems(
            Update,
            (toggle, show).chain().after(FlightSystems).run_if(in_state(AppState::Flight)),
        );
    }
}

/// Whether the indicator is up (it stays so from flight to flight).
#[derive(Resource, Debug, Default)]
pub struct ControlsIndicator(pub bool);

fn toggle(mut actions: MessageReader<ActionEvent>, mut on: ResMut<ControlsIndicator>) {
    for _ in actions.read().filter(|a| a.0 == Action::ControlsIndicator) {
        on.0 = !on.0;
    }
}

/// What the panel shows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shown {
    /// Where the stick stands, its trim in it, and the trim alone: x right, y back (-1..1).
    stick: Vec2,
    trim: Vec2,
    /// -1 (left) .. 1 (right).
    rudder: f32,
    /// 0..1.
    throttle: f32,
    /// Where the afterburner starts on the throttle's travel.
    detent: Option<f32>,
    /// Left and right, 0..1.
    brakes: [f32; 2],
}

impl Shown {
    fn new(a: &Aircraft, k: &FlightConstants, c: &FlightControls) -> Self {
        let one = Vec2::ONE;
        // (`Aircraft::brakes` is the speed brake in the air.)
        let both = a.brakes && a.on_ground;
        // In steps finer than the texture's pixels: a joystick's jitter draws nothing new.
        let step = |x: f32| (x * 128.0).round() / 128.0;
        let step2 = |v: Vec2| Vec2::new(step(v.x), step(v.y)).clamp(-one, one);
        Self {
            stick: step2(Vec2::new(c.roll, c.pitch) + a.stick_trim),
            trim: step2(a.stick_trim),
            rudder: step(c.yaw).clamp(-1.0, 1.0),
            throttle: step(a.lever(k.afterburner())).clamp(0.0, 1.0),
            detent: k.afterburner().then_some(crate::flight::AB_DETENT),
            brakes: c.toe_brakes.map(|b| if both { 1.0 } else { step(b) }),
        }
    }

    /// The panel's shapes, back to front, each a quadrangle in the unit square (x right, y
    /// down) and its ink.
    fn shapes(&self) -> Vec<([Vec2; 4], u8)> {
        let v = Vec2::new;
        let mut out = Vec::new();
        let mut line = |a: Vec2, b: Vec2, w: f32, ink: u8| {
            let n = (b - a).normalize_or_zero().perp() * w / 2.0;
            out.push(([a + n, b + n, b - n, a - n], ink));
        };
        line(v(0.0, 0.5), v(1.0, 0.5), 1.0, GROUND);
        // The stick's travel: a cross of scales with ticks at every quarter.
        const MIDDLE: Vec2 = Vec2::new(0.56, 0.44);
        const REACH: f32 = 0.36;
        const THIN: f32 = 0.008;
        for axis in [Vec2::X, Vec2::Y] {
            line(MIDDLE - axis * REACH, MIDDLE + axis * REACH, THIN, RED);
            for i in -4..=4 {
                let at = MIDDLE + axis * REACH * i as f32 / 4.0;
                let long = if i % 4 == 0 { 0.03 } else { 0.017 };
                line(at - axis.perp() * long, at + axis.perp() * long, THIN, RED);
            }
        }
        // The throttle at the left, full at the top.
        let throttle = |t: f32| v(0.09, MIDDLE.y + REACH - 2.0 * REACH * t);
        line(throttle(0.0), throttle(1.0), THIN, RED);
        for t in [Some(0.0), self.detent, Some(1.0)].into_iter().flatten() {
            line(throttle(t) - v(0.03, 0.0), throttle(t) + v(0.03, 0.0), THIN, RED);
        }
        let t = throttle(self.throttle);
        line(t - v(0.05, 0.0), t + v(0.05, 0.0), 0.03, RED);
        // The rudder along the bottom, a toe brake's bar rising at either end.
        let rudder = |x: f32| v(MIDDLE.x + REACH * x, 0.91);
        line(rudder(-1.0), rudder(1.0), THIN, RED);
        line(rudder(0.0) - v(0.0, 0.03), rudder(0.0) + v(0.0, 0.03), THIN, RED);
        let r = rudder(self.rudder);
        line(r - v(0.0, 0.045), r + v(0.0, 0.045), 0.03, RED);
        for (side, brake) in [-1.0, 1.0].into_iter().zip(self.brakes) {
            let foot = v(rudder(side).x + side * 0.035, 0.96);
            line(foot - v(0.018, 0.0), foot + v(0.018, 0.0), THIN, WHITE);
            line(foot, foot - v(0.0, 0.11 * brake), 0.036, WHITE);
        }
        // The trim's cross, and the stick's diamond over it.
        let trim = MIDDLE + self.trim * REACH;
        for axis in [Vec2::X, Vec2::Y] {
            line(trim - axis * 0.04, trim + axis * 0.04, 0.012, WHITE);
        }
        let stick = MIDDLE + self.stick * REACH;
        let diamond = |r: f32| [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].map(|d| stick + d * r);
        out.push((diamond(0.038), WHITE));
        out.push((diamond(0.026), RED));
        out
    }
}

/// The panel, on the screen or in the cockpit: its texture and what that shows.
#[derive(Component)]
struct Panel(Handle<Image>, Shown);

/// Draws the panel while it is up, but under no page over the flight.
#[allow(clippy::too_many_arguments)]
fn show(
    mut commands: Commands,
    on: Res<ControlsIndicator>,
    settings: Res<Settings>,
    controls: Res<FlightControls>,
    k: Res<FlightConstants>,
    aircraft: Query<&Aircraft, With<Player>>,
    menu: Res<crate::flight_menu::FlightMenu>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    crash: Res<crate::own_crash::OwnCrash>,
    root: Query<Entity, With<CockpitRoot>>,
    mut panels: Query<(&mut Panel, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<OverlayMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let covered = menu.open || campaign.is_some_and(|c| c.screen_open()) || crash.wrecked();
    let shown = aircraft.single().ok().filter(|_| on.0 && !covered);
    let Some(shown) = shown.map(|a| Shown::new(a, &k, &controls)) else {
        for (_, mut v) in &mut panels {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    for (mut panel, mut v) in &mut panels {
        v.set_if_neq(Visibility::Inherited);
        if panel.1 != shown {
            panel.1 = shown;
            if let Some(mut texture) = images.get_mut(&panel.0) {
                *texture = image(&shown);
            }
        }
    }
    if !panels.is_empty() {
        return;
    }
    if !settings.vr {
        let texture = images.add(image(&shown));
        commands.spawn((
            Panel(texture.clone(), shown),
            ImageNode::new(texture),
            Node {
                position_type: PositionType::Absolute,
                left: vh(GAP),
                bottom: vh(GAP),
                height: vh(SHARE),
                aspect_ratio: Some(1.0),
                ..default()
            },
            // (Under the kneeboard and the menus.)
            GlobalZIndex(5),
            DespawnOnExit(AppState::Flight),
        ));
        return;
    }
    let Ok(root) = root.single() else { return };
    let texture = images.add(image(&shown));
    let mesh = meshes.add(Rectangle::new(WIDTH, WIDTH));
    let material = materials.add(OverlayMaterial {
        base: StandardMaterial {
            base_color_texture: Some(texture.clone()),
            // (Never quite opaque: cockpit3d/hud_glass.rs `Mark::Colours`.)
            base_color: Color::WHITE.with_alpha(0.985),
            unlit: true,
            fog_enabled: false,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: LeaveSharp::default(),
    });
    // Spawned only if the cockpit still stands when the commands apply.
    commands.entity(root).queue_silenced(move |mut root: EntityWorldMut| {
        root.with_child((
            Panel(texture, shown),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            // Facing the eye.
            Transform::from_translation(AT).looking_to(AT, Vec3::Y),
            NotShadowCaster,
        ));
    });
}

/// The panel as a texture.
fn image(shown: &Shown) -> Image {
    let fine = PIXELS * FINE;
    let mut c = Canvas::new(fine, fine);
    for (p, ink) in shown.shapes() {
        let [a, b, d, e] = p.map(|p| p * fine as f32);
        c.triangle([a, b, d], ink);
        c.triangle([a, d, e], ink);
    }
    let mut data = Vec::with_capacity(PIXELS * PIXELS * 4);
    for i in 0..PIXELS * PIXELS {
        let (x, y) = (i % PIXELS * FINE, i / PIXELS * FINE);
        // The colours by how much of each covers the pixel.
        let mut sum = [0u32; 4];
        for k in 0..FINE * FINE {
            let ink = INKS[c.px[(y + k / FINE) * fine + x + k % FINE] as usize].map(u32::from);
            for (s, v) in sum.iter_mut().zip([ink[0] * ink[3], ink[1] * ink[3], ink[2] * ink[3]]) {
                *s += v;
            }
            sum[3] += ink[3];
        }
        let a = sum[3].max(1);
        let mean = [sum[0] / a, sum[1] / a, sum[2] / a, sum[3] / (FINE * FINE) as u32];
        data.extend(mean.map(|v| v as u8));
    }
    let size = Extent3d { width: PIXELS as u32, height: PIXELS as u32, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut image = Image::new(size, TextureDimension::D2, data, format, default());
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stick shows with its trim in it, both brakes with the wheel brakes set on the
    /// ground, and nothing leaves the panel at the controls' stops.
    #[test]
    fn shows_the_controls() {
        let k = FlightConstants::default();
        let mut a = Aircraft::new_on_runway(5000.0);
        a.stick_trim = Vec2::new(0.1, -0.2);
        a.brakes = true;
        let mut c = FlightControls { pitch: 0.5, toe_brakes: [0.0, 0.4], ..default() };
        let s = Shown::new(&a, &k, &c);
        assert!((s.stick - Vec2::new(0.1, 0.3)).length() < 0.01);
        assert!((s.trim - a.stick_trim).length() < 0.01);
        assert_eq!(s.brakes, [1.0; 2]);
        a.brakes = false;
        assert_eq!(Shown::new(&a, &k, &c).brakes, [0.0, 51.0 / 128.0]);
        a.set_thrust = 100.0;
        for sign in [-1.0, 1.0] {
            (c.roll, c.pitch, c.yaw, c.toe_brakes) = (sign, sign, sign, [1.0; 2]);
            for (points, ink) in Shown::new(&a, &k, &c).shapes() {
                let inside = |p: Vec2| p.min_element() >= -1e-4 && p.max_element() <= 1.0 + 1e-4;
                assert!(points.into_iter().all(inside), "{points:?} {ink}");
            }
        }
    }
}
