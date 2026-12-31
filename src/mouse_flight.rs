//! Mouse flight (`Action::MouseFlight`, Alt + M): the mouse flies the aircraft's stick on the
//! desktop. *Relative*: it moves a steering point about the screen, which is where the stick
//! stands (in the middle: straight on). *Absolute*: the stick follows the mouse's movement, so
//! the aircraft rolls and pitches as far as the mouse goes and stops with it.
//! The cursor is locked meanwhile (`cockpit3d::mouse_look`) and clicks nothing in the cockpit;
//! with the mouse look button held the mouse looks around, the steering point staying.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use crate::camera::{View, ViewState};
use crate::flight::FlightConstants;
use crate::input::{Action, ActionEvent, FlightControls, InputBlock, VirtualStick, stronger};
use crate::settings::{AppState, Settings};

/// Relative: the mouse's way (its counts) from the middle to the stick's stop.
const TRAVEL: f32 = 400.0;

/// Relative: this near the middle the stick is let go (the aircraft holds its path).
const DEAD: f32 = 0.05;

/// Absolute: the mouse's speed (counts a second) that moves the stick to its stop.
const FULL_SPEED: f32 = 1500.0;

/// Absolute: the mouse's movement is flown over about this long (s), as it comes in jerks, and
/// what a faster one is ahead of the aircraft is forgotten beyond `AHEAD` (s at full stick): it
/// stops soon after the mouse.
const SMOOTH: f32 = 0.05;
const AHEAD: f32 = 0.1;

/// Absolute: a slower turn than this part of the fastest is none (the stick let go).
const STILL: f32 = 0.004;

/// The steering point's reach from the middle and the marks' sizes (percent of the height).
const REACH: f32 = 30.0;
const DOT: f32 = 1.6;
const MIDDLE: f32 = 0.7;

/// What the mouse does in mouse flight (`Settings::mouse_flight_mode`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum MouseFlightMode {
    /// Moves the steering point.
    #[default]
    Relative,
    /// Rolls and pitches the aircraft while it moves.
    Absolute,
}

impl MouseFlightMode {
    pub const ALL: [Self; 2] = [Self::Relative, Self::Absolute];

    fn id(self) -> &'static str {
        match self {
            Self::Relative => "mouse-flight-relative",
            Self::Absolute => "mouse-flight-absolute",
        }
    }

    pub fn name(self) -> &'static str {
        stealth_i18n::t!(self.id())
    }

    /// Its name in the in-flight menu (the stroke font).
    pub fn flight_name(self) -> &'static str {
        stealth_i18n::ts!(self.id())
    }

    pub fn facts(self) -> &'static [&'static str] {
        stealth_i18n::t_lines!(&format!("{}.facts", self.id()))
    }

    pub fn other(self) -> Self {
        match self {
            Self::Relative => Self::Absolute,
            Self::Absolute => Self::Relative,
        }
    }
}

pub struct MouseFlightPlugin;

impl Plugin for MouseFlightPlugin {
    fn build(&self, app: &mut App) {
        // (`steer` runs with the input's systems: input.rs.)
        app.add_systems(Update, show_point.run_if(in_state(AppState::Flight)));
    }
}

#[derive(Resource, Debug, Default)]
pub struct MouseFlight {
    /// Switched on (it stays so from flight to flight).
    on: bool,
    /// Relative: the steering point, x right, y down (-1..1): the stick's roll and pitch.
    point: Vec2,
    /// Absolute: the movement not flown yet (s at full stick).
    ahead: Vec2,
}

impl MouseFlight {
    /// The stick (roll, pitch: the mouse pulled back raises the nose) for the mouse moved by
    /// `delta` counts in `dt` seconds.
    fn stick(&mut self, mode: MouseFlightMode, delta: Vec2, dt: f32, heli: bool) -> Vec2 {
        match mode {
            MouseFlightMode::Relative => {
                self.ahead = Vec2::ZERO;
                self.point = (self.point + delta / TRAVEL).clamp(Vec2::NEG_ONE, Vec2::ONE);
                let free = |v: f32| v.signum() * ((v.abs() - DEAD) / (1.0 - DEAD)).max(0.0);
                Vec2::new(free(self.point.x), free(self.point.y))
            }
            MouseFlightMode::Absolute => {
                self.point = Vec2::ZERO;
                let most = Vec2::splat(AHEAD);
                self.ahead = (self.ahead + delta / FULL_SPEED).clamp(-most, most);
                let rate = (self.ahead / SMOOTH.max(dt)).clamp(Vec2::NEG_ONE, Vec2::ONE);
                self.ahead -= rate * dt;
                // A jet's stick is squared (`flight::modern::shaped_sticks`): its root turns the
                // aircraft in proportion to the mouse. A helicopter's is not.
                let stick = |v: f32| match v.abs() {
                    a if a < STILL => 0.0,
                    _ if heli => v,
                    a => v.signum() * a.sqrt(),
                };
                Vec2::new(stick(rate.x), stick(rate.y))
            }
        }
    }

    fn centre(&mut self) {
        self.point = Vec2::ZERO;
        self.ahead = Vec2::ZERO;
    }
}

/// Switches the mouse flight and adds the mouse's stick to the other sources' (after them).
#[allow(clippy::too_many_arguments)]
pub fn steer(
    mut mouse: ResMut<MouseFlight>,
    mut actions: MessageReader<ActionEvent>,
    mut controls: ResMut<FlightControls>,
    mut keys: ResMut<VirtualStick>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    time: Res<Time<Real>>,
    block: Res<InputBlock>,
    settings: Option<Res<Settings>>,
    state: Option<Res<State<AppState>>>,
    view: Option<Res<ViewState>>,
    k: Option<Res<FlightConstants>>,
    manning: Option<Res<crate::station::Manning>>,
) {
    controls.mouse_flies = false;
    let flight = state.is_some_and(|s| *s.get() == AppState::Flight);
    let (Some(settings), true) = (settings.filter(|s| !s.vr), flight) else {
        actions.clear();
        mouse.centre();
        return;
    };
    for ActionEvent(a) in actions.read() {
        match a {
            Action::MouseFlight => {
                mouse.on = !mouse.on;
                mouse.centre();
            }
            // They let go at the touch of the stick: it is centred for them.
            Action::Autopilot | Action::Hover => mouse.centre(),
            _ => {}
        }
    }
    // The menus and consoles have the mouse, and so has the free camera (as it has the keys);
    // under the parachute there is nothing to fly.
    let elsewhere = view.is_some_and(|v| matches!(v.view, View::Free | View::Pilot))
        || manning.is_some_and(|m| !m.cockpit());
    if !mouse.on || block.0 || elsewhere {
        mouse.ahead = Vec2::ZERO;
        return;
    }
    controls.mouse_flies = true;
    // (The cursor is locked somewhere, unseen.)
    controls.click = false;
    controls.click_pressed = false;
    controls.mouse_look_pressed = false;
    let moved = motion.map_or(Vec2::ZERO, |m| m.delta);
    let delta = if controls.mouse_look { Vec2::ZERO } else { moved * keys.sensitivity() };
    let heli = k.is_some_and(|k| k.heli.is_some());
    let stick = mouse.stick(settings.mouse_flight_mode, delta, time.delta_secs(), heli);
    if stick != Vec2::ZERO {
        controls.roll = stronger(controls.roll, stick.x);
        controls.pitch = stronger(controls.pitch, stick.y);
        keys.let_go(&mut controls);
    }
}

/// The steering point on the screen.
#[derive(Component)]
struct Point;

/// The steering point and the mark in the middle.
#[derive(Component)]
struct Marks;

fn show_point(
    mut commands: Commands,
    mouse: Res<MouseFlight>,
    controls: Res<FlightControls>,
    settings: Res<Settings>,
    mut marks: Query<&mut Visibility, With<Marks>>,
    mut points: Query<&mut Node, With<Point>>,
) {
    let shown = controls.mouse_flies && settings.mouse_flight_mode == MouseFlightMode::Relative;
    let vis = if shown { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut marks {
        v.set_if_neq(vis);
    }
    let at = mouse.point * REACH;
    for mut n in &mut points {
        let margin = margin(at, DOT);
        if n.margin != margin {
            n.margin = margin;
        }
    }
    if !shown || !marks.is_empty() {
        return;
    }
    let mark = |at: Vec2, size: f32, alpha: f32| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: percent(50.0),
                top: percent(50.0),
                margin: margin(at, size),
                width: vh(size),
                height: vh(size),
                border: UiRect::all(vh(0.15)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.55, 0.05, alpha)),
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, alpha * 0.7)),
        )
    };
    commands.spawn((
        Marks,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.0),
            height: percent(100.0),
            ..default()
        },
        // (Under the kneeboard and the menus.)
        GlobalZIndex(5),
        DespawnOnExit(AppState::Flight),
        children![mark(Vec2::ZERO, MIDDLE, 0.6), (Point, mark(at, DOT, 0.9))],
    ));
}

/// Puts the middle of a mark of `size` at `at` from the screen's middle (percent of its height).
fn margin(at: Vec2, size: f32) -> UiRect {
    UiRect { left: vh(at.x - size / 2.0), top: vh(at.y - size / 2.0), ..default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    /// The steering point keeps the stick over with the mouse still, and lets it go back in the
    /// middle; it stops at the edge.
    #[test]
    fn relative_holds_the_stick() {
        let mut m = MouseFlight::default();
        let mut go =
            |x: f32, y: f32| m.stick(MouseFlightMode::Relative, Vec2::new(x, y), DT, false);
        assert!(go(200.0, 100.0).cmpgt(Vec2::splat(0.1)).all());
        let held = go(0.0, 0.0);
        assert!(held.x > 0.4 && held.y > 0.1);
        assert_eq!(go(-195.0, -105.0), Vec2::ZERO);
        assert_eq!(go(10_000.0, 0.0).x, 1.0);
        assert!(go(-400.0, 0.0).x.abs() < 0.1, "no travel lost past the edge");
    }

    /// Absolute: the turn (the squared stick over time) is as far as the mouse went, whatever its
    /// speed and the frame rate, and ends with it.
    #[test]
    fn absolute_turns_with_the_mouse() {
        for dt in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 240.0] {
            for speed in [150.0, 600.0, 1400.0] {
                let mut m = MouseFlight::default();
                let mut turned = 0.0;
                let mut go = |x: f32| {
                    let s = m.stick(MouseFlightMode::Absolute, Vec2::new(x, 0.0), dt, false);
                    turned += s.x * s.x.abs() * dt;
                    s.x
                };
                let n = (0.5 / dt).round() as usize;
                (0..n).for_each(|_| assert!(go(speed * dt) > 0.0));
                (0..(0.4 / dt) as usize).for_each(|_| _ = go(0.0));
                assert_eq!(go(0.0), 0.0);
                let want = speed * 0.5 / FULL_SPEED;
                assert!((turned - want).abs() < 0.03 * want, "{dt} {speed}: {turned} {want}");
            }
        }
    }

    /// A jerk of the mouse beyond what the aircraft follows is over soon.
    #[test]
    fn absolute_stops_soon() {
        let mut m = MouseFlight::default();
        m.stick(MouseFlightMode::Absolute, Vec2::new(0.0, -5000.0), DT, true);
        let mut frames = 0;
        while m.stick(MouseFlightMode::Absolute, Vec2::ZERO, DT, true) != Vec2::ZERO {
            frames += 1;
        }
        assert!(frames as f32 * DT < 0.4, "{frames}");
    }

    /// The key switches it on and off; on, it takes the clicks, and leaves the stick alone while
    /// a menu has the mouse or the player looks around.
    #[test]
    fn switched_by_its_key() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .insert_state(AppState::Flight)
            .init_resource::<MouseFlight>()
            .init_resource::<FlightControls>()
            .init_resource::<VirtualStick>()
            .init_resource::<InputBlock>()
            .init_resource::<Time<Real>>()
            .insert_resource(Settings::from_args())
            .insert_resource(AccumulatedMouseMotion { delta: Vec2::new(200.0, 0.0) })
            .add_message::<ActionEvent>()
            .add_systems(Update, steer);
        let mut frame = |key: bool, block: bool, look: bool| {
            let w = app.world_mut();
            if key {
                w.write_message(ActionEvent(Action::MouseFlight));
            }
            w.resource_mut::<InputBlock>().0 = block;
            *w.resource_mut::<FlightControls>() =
                FlightControls { mouse_look: look, click: true, ..default() };
            app.update();
            let c = app.world().resource::<FlightControls>();
            (c.mouse_flies, c.roll > 0.0, c.click)
        };
        assert_eq!(frame(false, false, false), (false, false, true));
        assert_eq!(frame(true, false, true), (true, false, false), "looking around");
        assert_eq!(frame(false, false, false), (true, true, false));
        assert_eq!(frame(false, true, false), (false, false, true), "a menu");
        assert_eq!(frame(true, false, false), (false, false, true));
    }
}
