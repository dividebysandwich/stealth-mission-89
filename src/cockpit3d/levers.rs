//! Stick (right console, or a centre stick between the knees) and throttle (left console).
//!
//! VR: squeeze the grip (or the grab input, `hotas::VrGrab`) near the stick to take it. Tilting the controller (relative to how it
//! was held when grabbed) deflects pitch (tilt back = nose up) and roll; twisting it about the
//! stick's axis is the rudder. Letting go re-centres the stick. A centre stick between the knees
//! (the UH-60A's cyclic, the Tornado's) is moved by the hand instead: its grip follows the hand
//! about the pivot, so it doesn't swing further than the hand holding it; so, more and more, does
//! a long side stick.
//! Squeeze near the throttle handle and slide it along its rails: forward = more thrust; it stays where it is
//! released, with a haptic tick every 10 %. With an afterburner the lever has a detent at full dry
//! thrust (a tick, and a gap of no change past it); further forward the afterburner lights and goes out with
//! a rumble of its own. While it burns both controllers shake, harder with its setting.
//! The controller buttons are mapped in the input mapping (`InputConfig::vr_buttons`); a trigger
//! only counts while its hand holds the stick or throttle.
//! A V/STOL type's nozzle lever (the AV-8B's, just inboard of the throttle) is taken the same way
//! by the left hand (the nearer of the two handles): pulled back it swings the nozzles down, a
//! tick every 10 degrees and a firm one on the hover stop (90 degrees) and the end stops.
//! A yoke (the C-5M's: a column from the floor with a wheel on top) is taken by the wheel and
//! moved by the hand: fore and aft swings the column about its floor pivot (pitch), twisting the
//! controller about the wheel's axis or moving it sideways turns the wheel (roll). With the
//! throttles right of it (the left seat, the throttles on the pedestal) the left hand takes the
//! yoke and the right one the throttles, or the yoke's right horn (whichever is nearer); with
//! both hands on the wheel the yoke goes by the average of the two.
//! The ejection handle is pulled up with either hand. A hand carrying the kneeboard grabs none.
//! Without VR both animate from the keyboard/gamepad controls.

use bevy::prelude::*;

use super::{
    BUTTON_PRIMARY, BUTTON_SECONDARY, BUTTON_STICK_DOWN, BUTTON_STICK_LEFT, BUTTON_STICK_RIGHT,
    BUTTON_STICK_UP, BUTTON_THUMB, Hands,
};
use crate::flight::{AB_DETENT, AB_GAP, Aircraft, FlightConstants, Player};
use crate::hotas::{ButtonTarget, InputConfig, VrHand, VrInput};
use crate::input::{Action, ActionEvent, FlightControls};

/// Left thumbstick deflection below which it does not slew the cursor.
const SLEW_DEADZONE: f32 = 0.15;
/// Grip centre above the pivot, unless the model says (the stick's `grip`).
const GRIP_HEIGHT: f32 = 0.11;
/// Grip heights over which pitch and roll go from the controller's tilt (a short side stick) to
/// the hand's position about the pivot (a long one).
const LONG_STICK: (f32, f32) = (0.2, 0.5);
/// A stick pivoting this close to the centreline (cockpit frame) is a centre stick: always moved
/// by the hand's position.
const CENTRE_STICK: f32 = 0.05;
/// Full deflection (radians).
const STICK_TILT: f32 = 0.35;
/// A centre stick's grip travel to full deflection (m): less than `STICK_TILT` swings a long one.
const CENTRE_STICK_TRAVEL: f32 = 0.08;
const STICK_TWIST: f32 = 0.45;
/// Rudder deadzone (fraction of full twist); a haptic tick on leaving and re-entering it.
const TWIST_DEADZONE: f32 = 0.15;
/// Re-entering needs this much less twist, so hand jitter at the edge doesn't buzz.
const TWIST_HYSTERESIS: f32 = 0.03;

/// The pilot hid the stick (or yoke) or the throttle, to see the panels behind them: with a
/// right click on it ([`click_levers`]) or the hide controls key. They work as before, also in a
/// VR hand.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HiddenLevers {
    pub stick: bool,
    pub throttle: bool,
}

impl HiddenLevers {
    /// The key: shows what is hidden, else hides both.
    fn toggle(&mut self) {
        let hide = !(self.stick || self.throttle);
        *self = Self { stick: hide, throttle: hide };
    }

    fn of(&mut self, lever: Lever) -> &mut bool {
        match lever {
            Lever::Stick => &mut self.stick,
            Lever::Throttle => &mut self.throttle,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lever {
    Stick,
    Throttle,
}

/// The mouse-look button pressed on a lever: a click if let go within `CLICK_SECS` without
/// moving the mouse more than `CLICK_MOVE` pixels, else a look around.
#[derive(Debug, Clone, Copy)]
pub(super) struct LeverPress {
    lever: Lever,
    secs: f32,
    moved: f32,
}

const CLICK_SECS: f32 = 0.35;
const CLICK_MOVE: f32 = 8.0;

impl LeverPress {
    fn click(&self) -> bool {
        self.secs <= CLICK_SECS && self.moved <= CLICK_MOVE
    }
}

/// How near the ray has to pass to where a hidden lever stands to bring it back (m): the
/// stick's or the yoke's shaft, the throttle's handle.
const SHAFT_RADIUS: f32 = 0.04;
const HANDLE_RADIUS: f32 = 0.05;

/// The distance between the ray `o` + t `d` (t >= 0) and the segment from `a` to `b`.
fn ray_segment(o: Vec3, d: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (d, s) = (d.normalize_or_zero(), b - a);
    let w = a - o;
    let (ss, ds) = (s.length_squared(), d.dot(s));
    let den = ss - ds * ds;
    // The nearest point of the segment to the ray's line, then of the ray to it.
    let k = if den > 1e-9 { (ds * w.dot(d) - w.dot(s)) / den } else { 0.0 }.clamp(0.0, 1.0);
    let p = a + s * k;
    let t = (p - o).dot(d).max(0.0);
    (o + d * t).distance(p)
}

/// A right click (the mouse-look button, let go at once) on the stick, the yoke or the throttle
/// hides it, one where it stood brings it back. A knob under the cursor goes first
/// (`controls::interact`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn click_levers(
    time: Res<Time<Real>>,
    view: Res<crate::camera::ViewState>,
    menu: Res<crate::flight_menu::FlightMenu>,
    manning: Option<Res<crate::station::Manning>>,
    pointer: Res<FlightControls>,
    motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    mut picker: super::pick::Picker,
    controls: Query<
        (Entity, &super::controls::Control, &Transform),
        Without<super::controls::Unused>,
    >,
    sticks: Query<(), Or<(With<Stick>, With<Yoke>, With<YokeWheel>)>>,
    throttle: Query<(Entity, &Transform), With<ThrottleLever>>,
    anchors: Res<CockpitAnchors>,
    mut hidden: ResMut<HiddenLevers>,
    mut press: Local<Option<LeverPress>>,
) {
    use super::pick::Pointed;
    use crate::camera::View;
    if let Some(p) = &mut *press {
        p.secs += time.delta_secs();
        p.moved += motion.delta.length();
        if !pointer.mouse_look {
            if p.click() {
                let h = hidden.of(p.lever);
                *h = !*h;
            }
            *press = None;
        }
        return;
    }
    let cockpit =
        matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);
    // (A console's hand controller stays.)
    if !cockpit || !pointer.mouse_look_pressed || menu.open || manning.is_some_and(|m| !m.cockpit())
    {
        return;
    }
    let Some(ray) = picker.cursor_ray() else { return };
    let picked = {
        let all: Vec<_> = controls.iter().collect();
        picker.pick(ray, &all, |_| true)
    };
    let shown = match picked {
        Some(Pointed::Tip(e)) if sticks.contains(e) => Some(Lever::Stick),
        Some(Pointed::Tip(e)) if throttle.contains(e) => Some(Lever::Throttle),
        _ => None,
    };
    let lever = shown.or_else(|| {
        let (o, d) = picker.in_cockpit(ray)?;
        let top = anchors.yoke_hub.unwrap_or(anchors.stick_pivot + Vec3::Y * anchors.grip_height);
        if hidden.stick && ray_segment(o, d, anchors.stick_pivot, top) < SHAFT_RADIUS {
            return Some(Lever::Stick);
        }
        let at = throttle.single().ok()?.1.translation;
        (hidden.throttle && ray_segment(o, d, at, at) < HANDLE_RADIUS).then_some(Lever::Throttle)
    });
    *press = lever.map(|lever| LeverPress { lever, secs: 0.0, moved: 0.0 });
}

/// A click on the throttle itself (or a VR fingertip on it and the trigger), in the aircraft with
/// a start procedure: between OFF and idle. Of two engines the one whose half of the handle it is.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct ThrottleClick<'w, 's> {
    lever: Query<'w, 's, &'static GlobalTransform, With<ThrottleLever>>,
    aircraft: Query<'w, 's, &'static Aircraft, With<Player>>,
    k: Option<Res<'w, FlightConstants>>,
    manning: Option<Res<'w, crate::station::Manning>>,
}

impl ThrottleClick<'_, '_> {
    /// What the click does on part `e` where `ray` meets it (None: not the throttle, or nothing).
    pub fn action(&self, picker: &super::pick::Picker, e: Entity, ray: Ray3d) -> Option<Action> {
        let lever = self.lever.get(e).ok()?;
        let k = self.k.as_ref()?;
        // (A helicopter's lever is its collective: the engines have levers of their own.)
        let spec = k.start.as_ref().filter(|_| k.heli.is_none())?;
        if self.manning.as_ref().is_some_and(|m| !m.cockpit()) {
            return None;
        }
        let at = lever.affine().inverse().transform_point3(picker.point_on(e, ray)?);
        let (engine, action) = throttle_half(crate::flight::start::engines(Some(spec)), at.x);
        self.aircraft.single().ok()?.throttle_click(engine).then_some(action)
    }
}

/// The engine whose throttle is at `x` across the handle (from its middle, right positive), and
/// the action moving it between OFF and idle.
fn throttle_half(engines: usize, x: f32) -> (usize, Action) {
    match (engines, x < 0.0) {
        (1, _) => (0, Action::ThrottleCutOff),
        (_, true) => (0, Action::ThrottleCutOffLeft),
        (_, false) => (1, Action::ThrottleCutOffRight),
    }
}

/// The stick, the yoke and the throttle shown or not (`HiddenLevers`), and the key for it. At a
/// station's console its hand controller is the station's (`console_stick`).
pub(super) fn hide_levers(
    mut actions: MessageReader<ActionEvent>,
    manning: Option<Res<crate::station::Manning>>,
    mut hidden: ResMut<HiddenLevers>,
    mut levers: Query<
        (&mut Visibility, Has<ThrottleLever>),
        Or<(With<Stick>, With<Yoke>, With<YokeWheel>, With<ThrottleLever>)>,
    >,
) {
    let pressed = actions.read().filter(|a| a.0 == Action::HideControls).count();
    if manning.is_some_and(|m| !m.cockpit()) {
        return;
    }
    for _ in 0..pressed {
        hidden.toggle();
    }
    for (mut v, throttle) in &mut levers {
        let hide = if throttle { hidden.throttle } else { hidden.stick };
        v.set_if_neq(if hide { Visibility::Hidden } else { Visibility::Inherited });
    }
}

/// Positions in the cockpit frame taken from the cockpit model: the stick pivot (`stick`
/// object), the throttle handle at idle (`throttle` object) and at full thrust (the
/// `throttle_full` anchor), and the ejection handle (the `eject` control). A helicopter's
/// collective is a throttle lever swinging up about its pivot (the `throttle_pivot` anchor).
#[derive(Resource, Clone, Copy, Debug)]
pub struct CockpitAnchors {
    pub stick_pivot: Vec3,
    /// The stick's grip centre above the pivot.
    pub grip_height: f32,
    /// The stick senses the controller's tilt wherever it stands (the model's `tilt`: the
    /// F-14 RIO's hand controller on its pedestal on the centre line), not the hand's position.
    pub tilt_stick: bool,
    /// The stick is linked to the other seat's (the model's `follows`: the F-15E's back
    /// seat's): it shows the stick the flight model applies, the seat's own input moves it
    /// not.
    pub follows_pilot: bool,
    pub throttle_idle: Vec3,
    pub throttle_full: Vec3,
    /// The pivot of a collective or of a throttle swinging on its quadrant (none: the throttle
    /// slides along its rail).
    pub throttle_pivot: Option<Vec3>,
    /// A V/STOL type's nozzle lever: its knob forward (nozzles aft, the `nozzle` object) and
    /// pulled back to the braking stop (the `nozzle_down` anchor), swinging about its pivot
    /// (`nozzle_pivot`). None of them: no nozzle lever.
    pub nozzle_aft: Option<Vec3>,
    pub nozzle_down: Option<Vec3>,
    pub nozzle_pivot: Option<Vec3>,
    pub eject: Vec3,
    /// The model has an ejection handle (the C-5M's has none: `eject` is only where the
    /// kneeboard rests from).
    pub eject_handle: bool,
    /// The middle of the HUD combiner glass's lower edge (cockpit frame, metres from the eye):
    /// the modern HUD's field reaches down to it (`HudFrame::field_bottom`).
    pub hud_glass_bottom: Option<Vec3>,
    /// The middle of its upper edge: the modern HUD's heading tape stays under it
    /// (`HudFrame::field_top`).
    pub hud_glass_top: Option<Vec3>,
    /// A yoke instead of a stick (the `yoke` object, its column pivoting about `stick_pivot`):
    /// its wheel's hub at rest (the `yoke_wheel` object).
    pub yoke_hub: Option<Vec3>,
}

impl Default for CockpitAnchors {
    fn default() -> Self {
        Self {
            stick_pivot: Vec3::new(0.40, -0.48, -0.22),
            grip_height: GRIP_HEIGHT,
            tilt_stick: false,
            follows_pilot: false,
            throttle_idle: Vec3::new(-0.40, -0.40, -0.12),
            throttle_full: Vec3::new(-0.40, -0.40, -0.30),
            throttle_pivot: None,
            nozzle_aft: None,
            nozzle_down: None,
            nozzle_pivot: None,
            eject: Vec3::new(0.0, -0.74, -0.20),
            eject_handle: true,
            hud_glass_bottom: None,
            hud_glass_top: None,
            yoke_hub: None,
        }
    }
}

impl CockpitAnchors {
    /// The yoke column's tilt at full pitch (radians).
    fn yoke_tilt(&self) -> f32 {
        let arm = self.yoke_hub.map_or(1.0, |h| h.distance(self.stick_pivot));
        (YOKE_TRAVEL / arm.max(0.1)).atan()
    }

    /// The yoke column's rotation about its pivot at a pitch input (back = nose up = +).
    fn yoke_rotation(&self, pitch: f32) -> Quat {
        Quat::from_rotation_x(pitch * self.yoke_tilt())
    }

    /// The yoke wheel's hub at a pitch input (none: a stick).
    fn yoke_hub_at(&self, pitch: f32) -> Option<Vec3> {
        let h = self.yoke_hub?;
        Some(self.stick_pivot + self.yoke_rotation(pitch) * (h - self.stick_pivot))
    }

    /// The throttle is right of the stick (or yoke): the right hand takes it, the left one the
    /// stick.
    fn throttle_right(&self) -> bool {
        self.throttle_idle.x > self.stick_pivot.x
    }

    fn throttle_handle(&self, t: f32) -> Vec3 {
        match self.throttle_pivot {
            Some(p) => p + self.throttle_rotation(t) * (self.throttle_idle - p),
            None => self.throttle_idle.lerp(self.throttle_full, t.clamp(0.0, 1.0)),
        }
    }

    /// The collective's rotation about its pivot at setting `t` (none for a sliding throttle).
    fn throttle_rotation(&self, t: f32) -> Quat {
        let Some(p) = self.throttle_pivot else { return Quat::IDENTITY };
        let (a, b) = (self.throttle_idle - p, self.throttle_full - p);
        if a.length_squared() < 1e-6 || b.length_squared() < 1e-6 {
            return Quat::IDENTITY;
        }
        Quat::IDENTITY
            .slerp(Quat::from_rotation_arc(a.normalize(), b.normalize()), t.clamp(0.0, 1.0))
    }

    /// Throttle setting change for a hand movement (along the rail).
    fn throttle_travel(&self, d: Vec3) -> f32 {
        let rail = self.throttle_full - self.throttle_idle;
        d.dot(rail) / rail.length_squared().max(1e-6)
    }

    /// The nozzle lever's pivot and its knob's offsets from it forward and back (None: no
    /// nozzle lever).
    fn nozzle_arc(&self) -> Option<(Vec3, Vec3, Vec3)> {
        let (p, a, b) = (self.nozzle_pivot?, self.nozzle_aft?, self.nozzle_down?);
        let (a, b) = (a - p, b - p);
        (a.length_squared() > 1e-6 && b.length_squared() > 1e-6).then_some((p, a, b))
    }

    /// The nozzle lever's rotation about its pivot at lever `t`.
    fn nozzle_rotation(&self, t: f32) -> Quat {
        let Some((_, a, b)) = self.nozzle_arc() else { return Quat::IDENTITY };
        Quat::IDENTITY
            .slerp(Quat::from_rotation_arc(a.normalize(), b.normalize()), t.clamp(0.0, 1.0))
    }

    /// The nozzle lever's knob at lever `t`.
    fn nozzle_handle(&self, t: f32) -> Option<Vec3> {
        let (p, a, _) = self.nozzle_arc()?;
        Some(p + self.nozzle_rotation(t) * a)
    }

    /// How far round its arc (lever units: 1 = forward to the braking stop) a point is from
    /// the knob's forward position, seen along the pivot's axis.
    fn nozzle_angle(&self, at: Vec3) -> f32 {
        let Some((p, a, b)) = self.nozzle_arc() else { return 0.0 };
        let axis = a.cross(b).normalize_or_zero();
        let full = a.angle_between(b).max(1e-3);
        let v = at - p;
        axis.dot(a.cross(v)).atan2(a.dot(v)) / full
    }
}

/// The nozzles' travel: lever 1 (the braking stop) sets them this far down from aft (degrees).
pub(super) const NOZZLE_TRAVEL_DEG: f32 = 98.5;
/// The nozzle lever's hover stop (90 degrees) and the 10-degree ticks.
const NOZZLE_HOVER: f32 = 90.0 / NOZZLE_TRAVEL_DEG;
const NOZZLE_NOTCH: f32 = 10.0 / NOZZLE_TRAVEL_DEG;

/// Reach for grabbing (metres from the grip centre).
const GRAB_REACH: f32 = 0.10;
/// Where a cockpit without a throttle has it (the F-14 RIO's): out of every hand's reach, left
/// of the stick (a throttle right of it would give the stick to the left hand).
pub(super) const NO_THROTTLE: Vec3 = Vec3::new(-1.0e4, 0.0, 0.0);

#[derive(Component)]
pub(super) struct Stick;

#[derive(Component)]
pub(super) struct ThrottleLever;

/// A yoke's column (it swings fore and aft about its pivot, its origin) and its wheel (it turns
/// about its local Z, the axis towards the pilot).
#[derive(Component)]
pub(super) struct Yoke;

#[derive(Component)]
pub(super) struct YokeWheel;

#[derive(Component)]
pub(super) struct NozzleLever;

#[derive(Default)]
pub(super) struct Grabs {
    stick: Option<StickGrab>,
    /// The throttle hand on the yoke's other horn.
    yoke_other: Option<StickGrab>,
    /// The yoke's last pitch and roll from the hands on it.
    yoke_last: (f32, f32),
    throttle: Option<ThrottleGrab>,
    nozzle: Option<NozzleGrab>,
    eject: Option<(usize, f32)>,
    /// A held VR button set the wheel brakes (they come off when it is let go).
    brakes: bool,
    /// The throttle hand's rumble playing, and seconds into it.
    rumble: Option<(Rumble, f32)>,
    /// The stick's stall buffet: seconds left of the current knock or gap, and its amplitude.
    buffet: (f32, f32),
    /// Each hand's radio button (bound to push-to-talk) held since (real seconds).
    radio: [Option<f32>; 2],
}

/// A radio button pressed for less than this (s) is a tap: it opens or closes the radio menu
/// (`radio_menu.rs`, in VR its panel `radio_panel.rs`); held longer it talks.
pub(super) const RADIO_TAP: f32 = 0.3;

/// A VR button bound to push-to-talk, `held` or not at `now` (real seconds), pressed `since`:
/// (talks, tapped: the radio menu).
pub(super) fn radio_button(since: &mut Option<f32>, held: bool, now: f32) -> (bool, bool) {
    match (held, *since) {
        (true, None) => {
            *since = Some(now);
            (false, false)
        }
        (true, Some(t)) => (now - t >= RADIO_TAP, false),
        (false, Some(t)) => {
            *since = None;
            (false, now - t < RADIO_TAP)
        }
        (false, None) => (false, false),
    }
}

/// A haptic pattern: (start s, end s, amplitude at start, at end) pulses.
type Rumble = &'static [(f32, f32, f32, f32)];

/// The afterburner lighting: two hard knocks and a fading rumble; going out: one soft fade.
const RUMBLE_AB_ON: Rumble =
    &[(0.0, 0.06, 1.0, 1.0), (0.12, 0.18, 1.0, 1.0), (0.24, 0.7, 0.8, 0.15)];
const RUMBLE_AB_OFF: Rumble = &[(0.0, 0.25, 0.6, 0.05)];
/// Both controllers' shake while the afterburner burns: amplitude at its lowest and full
/// setting, and its uneven flutter (amplitude +-, two rates in Hz).
const AB_SHAKE: (f32, f32) = (0.2, 0.4);
const AB_FLUTTER: (f32, f32, f32) = (0.08, 7.3, 2.9);

/// The afterburner's shake `t` seconds into the flight at a setting `ab` (0 out .. 1 full).
fn ab_shake(ab: f32, t: f32) -> f32 {
    if ab <= 0.0 {
        return 0.0;
    }
    let (amp, f1, f2) = AB_FLUTTER;
    let flutter =
        amp * (std::f32::consts::TAU * f1 * t).sin() * (std::f32::consts::TAU * f2 * t).cos();
    AB_SHAKE.0 + (AB_SHAKE.1 - AB_SHAKE.0) * ab + flutter
}

/// The stall buffet's depth (`shake::stall_buffet`) at which the stick's rumble is full.
const BUFFET_DEEP: f32 = 2.0;
/// A missile's wake (`trails::WakeTurbulence` 1) rattles the hands as a buffet this deep.
const WAKE_DEPTH: f32 = 2.0;
/// Knock length (s) and the gap between knocks (s, shortening as the stall deepens).
const BUFFET_KNOCK: (f32, f32) = (0.03, 0.09);
const BUFFET_GAP: (f32, f32) = (0.05, 0.35);

/// The stick's stall buffet: irregular knocks of random length, strength and spacing, sparse and
/// light at the edge of the buffet and a hard, near-constant hammering deep in the stall. `state`
/// is `Grabs::buffet`; `rng` draws in 0..1.
fn stall_rumble(depth: f32, dt: f32, state: &mut (f32, f32), mut rng: impl FnMut() -> f32) -> f32 {
    if depth <= 0.0 {
        *state = (0.0, 0.0);
        return 0.0;
    }
    let d = (depth / BUFFET_DEEP).min(1.0);
    state.0 -= dt;
    if state.0 <= 0.0 {
        if rng() < 0.35 + 0.5 * d {
            state.0 = BUFFET_KNOCK.0 + (BUFFET_KNOCK.1 - BUFFET_KNOCK.0) * rng();
            state.1 = (0.15 + 0.85 * d) * (0.5 + 0.5 * rng());
        } else {
            state.0 = (BUFFET_GAP.0 + (BUFFET_GAP.1 - BUFFET_GAP.0) * rng()) * (1.0 - 0.7 * d);
            state.1 = 0.0;
        }
    }
    state.1
}

/// The rumble's amplitude `t` seconds in (None: over).
fn rumble_at(r: Rumble, t: f32) -> Option<f32> {
    if r.last().is_none_or(|p| t >= p.1) {
        return None;
    }
    Some(
        r.iter()
            .find(|p| (p.0..p.1).contains(&t))
            .map_or(0.0, |p| p.2 + (p.3 - p.2) * (t - p.0) / (p.1 - p.0)),
    )
}

/// The afterburner stays on this far back of where it lights (hand jitter at the edge).
const AB_HYSTERESIS: f32 = 0.015;

/// Where a throttle lever position is: 0 dry thrust, 1 in the detent, 2 afterburner.
fn throttle_zone(t: f32) -> u8 {
    if t >= AB_DETENT + AB_GAP {
        2
    } else if t >= AB_DETENT {
        1
    } else {
        0
    }
}

struct StickGrab {
    /// A yoke's: the pitch and roll inputs this hand started from when it grabbed.
    pitch0: f32,
    roll0: f32,
    rot0: Quat,
    /// Hand position from the pivot when grabbed.
    p0: Vec3,
    /// Twist outside the rudder deadzone.
    twisted: bool,
}

struct ThrottleGrab {
    /// Hand position when grabbed.
    p0: Vec3,
    t0: f32,
    /// Last 10 % detent passed (for the haptic ticks).
    notch: i32,
    /// The lever's afterburner zone (`throttle_zone`; with an afterburner).
    zone: u8,
}

struct NozzleGrab {
    /// The hand's angle round the lever's arc when grabbed (`CockpitAnchors::nozzle_angle`).
    a0: f32,
    t0: f32,
    /// Last 10-degree tick passed.
    notch: i32,
}

/// Throttle detents per full travel (one haptic tick each).
const THROTTLE_NOTCHES: f32 = 10.0;

/// A yoke's full pitch: the wheel's travel fore and aft (m), and how far the wheel turns at full
/// roll (radians).
const YOKE_TRAVEL: f32 = 0.12;
const WHEEL_TURN: f32 = 1.2;
/// Sideways hand travel to full roll (m), on top of the twist.
const YOKE_ROLL_REACH: f32 = 0.15;
/// Reach for grabbing the yoke (metres from the wheel's hub): its horns stand out either side.
const YOKE_REACH: f32 = 0.22;

/// The pitch and roll a hand on the yoke sets: the column swung about its pivot by the hand's
/// travel fore and aft, the wheel turned by its twist about the wheel's axis and its sideways
/// travel.
fn yoke_hand(anchors: &CockpitAnchors, g: &StickGrab, grip: &Transform) -> (f32, f32) {
    let at = grip.translation - anchors.stick_pivot;
    let (moved, _) = stick_angles_moved(g.p0, at);
    let twist = twist_about(grip.rotation * g.rot0.inverse(), Vec3::Z);
    (
        g.pitch0 + moved / anchors.yoke_tilt(),
        g.roll0 - twist / WHEEL_TURN + (at.x - g.p0.x) / YOKE_ROLL_REACH,
    )
}

/// Twist of a rotation about an axis (swing-twist decomposition), radians.
fn twist_about(q: Quat, axis: Vec3) -> f32 {
    let v = Vec3::new(q.x, q.y, q.z);
    let p = axis * v.dot(axis);
    let t = Quat::from_xyzw(p.x, p.y, p.z, q.w);
    if t.length_squared() < 1e-9 {
        return 0.0;
    }
    let t = t.normalize();
    let angle = 2.0 * t.w.clamp(-1.0, 1.0).acos();
    let sign = if Vec3::new(t.x, t.y, t.z).dot(axis) >= 0.0 { 1.0 } else { -1.0 };
    let a = sign * angle;
    // Wrap to -pi..pi.
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// Stick angles of a hand rotation since the grab: (pitch: back = +, roll: right = +).
/// The stick axis is tilted as the controller was; twist about the axis is ignored here.
fn stick_angles(delta: Quat) -> (f32, f32) {
    let v = delta * Vec3::Y;
    (v.z.atan2(v.y), v.x.atan2(v.y))
}

/// Stick angles of the hand moving about the pivot from `p0` to `p` (as `stick_angles`).
fn stick_angles_moved(p0: Vec3, p: Vec3) -> (f32, f32) {
    (p.z.atan2(p.y) - p0.z.atan2(p0.y), p.x.atan2(p.y) - p0.x.atan2(p0.y))
}

/// How much the hand's position (rather than the controller's tilt) moves a stick: fully a
/// centre stick, a side stick by its length; a `tilt` sensing one not at all.
fn stick_follow(pivot: Vec3, grip_height: f32, tilt: bool) -> f32 {
    if tilt {
        return 0.0;
    }
    if pivot.x.abs() < CENTRE_STICK {
        return 1.0;
    }
    ((grip_height - LONG_STICK.0) / (LONG_STICK.1 - LONG_STICK.0)).clamp(0.0, 1.0)
}

/// A stick's full deflection (radians): a centre stick's by its grip's travel.
fn stick_tilt(pivot: Vec3, grip_height: f32, tilt: bool) -> f32 {
    if !tilt && pivot.x.abs() < CENTRE_STICK {
        return (CENTRE_STICK_TRAVEL / grip_height.max(0.01)).atan().min(STICK_TILT);
    }
    STICK_TILT
}

/// `Hand::buttons` bit of a controller input (the trigger and the grip are analog).
pub(super) fn vr_bit(input: VrInput) -> u8 {
    match input {
        VrInput::Trigger | VrInput::Grip => 0,
        VrInput::Primary => BUTTON_PRIMARY,
        VrInput::Secondary => BUTTON_SECONDARY,
        VrInput::ThumbClick => BUTTON_THUMB,
        VrInput::ThumbUp => BUTTON_STICK_UP,
        VrInput::ThumbDown => BUTTON_STICK_DOWN,
        VrInput::ThumbLeft => BUTTON_STICK_LEFT,
        VrInput::ThumbRight => BUTTON_STICK_RIGHT,
    }
}

/// VR grabbing: writes `FlightControls` (after the keyboard/gamepad) and the mapped controller
/// buttons.
#[allow(clippy::too_many_arguments)]
pub(super) fn grab_levers(
    mut hands: ResMut<Hands>,
    config: Res<InputConfig>,
    mut grabs: Local<Grabs>,
    mut controls: ResMut<FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    aircraft: Query<&Aircraft, With<Player>>,
    (block, console): (Res<crate::input::InputBlock>, Res<crate::input::ConsoleStick>),
    console_throttle: Res<crate::input::ConsoleThrottle>,
    anchors: Res<CockpitAnchors>,
    (hide, manning, wake): (
        Option<Res<crate::camera::HideOwnAircraft>>,
        Option<Res<crate::station::Manning>>,
        Option<Res<crate::trails::WakeTurbulence>>,
    ),
    k: Res<FlightConstants>,
    time: Res<Time>,
    real: Res<Time<Real>>,
) {
    // The cockpit is not there (VR, the campaign's Ops screen): nothing is held, and of the
    // mapped buttons only the in-flight menu's works.
    if hide.is_some_and(|h| h.0) {
        if grabs.nozzle.is_some() {
            controls.nozzle = None;
        }
        *grabs = Grabs::default();
        for hand in hands.hands.iter_mut() {
            hand.lever = false;
        }
        let [left, right] = &hands.hands;
        for (side, hand) in [(VrHand::Left, left), (VrHand::Right, right)] {
            for m in config.vr_buttons.iter().filter(|m| m.hand == side) {
                if hand.active
                    && m.target == ButtonTarget::Action(Action::Menu)
                    && !config.vr_grabs(side, m.input)
                    && match m.input {
                        VrInput::Trigger => false,
                        VrInput::Grip => hand.grip_button().1,
                        input => hand.just_pressed(vr_bit(input)),
                    }
                {
                    actions.write(ActionEvent(Action::Menu));
                }
            }
        }
        return;
    }
    let ab = k.afterburner();
    let set_thrust =
        console_throttle.0.unwrap_or_else(|| aircraft.single().map_or(0.0, |a| a.lever(ab)));
    let brakes_on = aircraft.single().is_ok_and(|a| a.brakes);
    let set_nozzle = aircraft.single().map_or(0.0, |a| a.nozzle_lever);
    let [left, right] = &mut hands.hands;
    // The hands on the stick and on the throttle: the right and the left one, or the other way
    // round with the throttle right of the stick (the C-5M's left seat).
    let swap = anchors.throttle_right();
    let (sh, th) = if swap { (&mut *left, &mut *right) } else { (&mut *right, &mut *left) };

    // --- stick or yoke
    let yoke = anchors.yoke_hub.is_some();
    let held_before = (grabs.stick.is_some(), grabs.yoke_other.is_some());
    // A hand taking the yoke the other one holds starts from where it is.
    let start = |other: bool, now: f32, last: f32| if other { last } else { now };
    let hub = anchors.yoke_hub_at(controls.pitch);
    let grip_centre = hub.unwrap_or(anchors.stick_pivot + Vec3::Y * anchors.grip_height);
    let reach = if hub.is_some() { YOKE_REACH } else { GRAB_REACH };
    if !sh.active || !sh.grab {
        if grabs.stick.take().is_some() {
            sh.haptic = sh.haptic.max(0.2);
        }
    } else if grabs.stick.is_none()
        && !sh.carrying
        && sh.grab
        && sh.grip.translation.distance(grip_centre) < reach
    {
        let other = grabs.yoke_other.is_some();
        grabs.stick = Some(StickGrab {
            pitch0: start(other, controls.pitch, grabs.yoke_last.0),
            roll0: start(other, 0.0, grabs.yoke_last.1),
            rot0: sh.grip.rotation,
            p0: sh.grip.translation - anchors.stick_pivot,
            twisted: false,
        });
        sh.haptic = sh.haptic.max(0.4);
    }
    // The throttle hand on the yoke's other horn (when it is nearer than the throttle handle).
    let handle = anchors.throttle_handle(set_thrust);
    let to_throttle = th.grip.translation.distance(handle);
    let to_nozzle = anchors
        .nozzle_handle(set_nozzle)
        .map_or(f32::INFINITY, |h| th.grip.translation.distance(h));
    if let Some(hub) = hub.filter(|_| yoke) {
        let side = if swap { 1.0 } else { -1.0 };
        let to_yoke = th.grip.translation.distance(hub);
        if !th.active || !th.grab {
            if grabs.yoke_other.take().is_some() {
                th.haptic = th.haptic.max(0.2);
            }
        } else if grabs.yoke_other.is_none()
            && grabs.throttle.is_none()
            && grabs.nozzle.is_none()
            && !th.carrying
            && to_yoke < YOKE_REACH
            && to_yoke < to_throttle.min(to_nozzle)
            && (th.grip.translation.x - hub.x) * side > 0.0
        {
            let other = grabs.stick.is_some();
            grabs.yoke_other = Some(StickGrab {
                pitch0: start(other, controls.pitch, grabs.yoke_last.0),
                roll0: start(other, 0.0, grabs.yoke_last.1),
                rot0: th.grip.rotation,
                p0: th.grip.translation - anchors.stick_pivot,
                twisted: false,
            });
            th.haptic = th.haptic.max(0.4);
        }
    }
    if yoke {
        // One hand let go of the wheel the other still holds: that one goes on from where the
        // two had it.
        let held = (grabs.stick.is_some(), grabs.yoke_other.is_some());
        // (Only from both to one: a first hand grabbing starts from its own tilt as neutral.)
        if held_before == (true, true) && held.0 != held.1 {
            let gr = &mut *grabs;
            let (g, grip) = match (&mut gr.stick, &mut gr.yoke_other) {
                (Some(g), _) => (g, &sh.grip),
                (_, Some(g)) => (g, &th.grip),
                _ => unreachable!(),
            };
            let (p, r) = yoke_hand(&anchors, g, grip);
            g.pitch0 += gr.yoke_last.0 - p;
            g.roll0 += gr.yoke_last.1 - r;
        }
        // The yoke: by the hand on it, or the average of both. No rudder.
        let hands: Vec<(f32, f32)> = [
            grabs.stick.as_ref().map(|g| yoke_hand(&anchors, g, &sh.grip)),
            grabs.yoke_other.as_ref().map(|g| yoke_hand(&anchors, g, &th.grip)),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !hands.is_empty() {
            let n = hands.len() as f32;
            let p = hands.iter().map(|h| h.0).sum::<f32>() / n;
            let r = hands.iter().map(|h| h.1).sum::<f32>() / n;
            grabs.yoke_last = (p, r);
            controls.pitch = p.clamp(-1.0, 1.0);
            controls.roll = r.clamp(-1.0, 1.0);
        }
    } else if let Some(g) = &mut grabs.stick {
        let delta = sh.grip.rotation * g.rot0.inverse();
        let (tp, tr) = stick_angles(delta);
        let (mp, mr) = stick_angles_moved(g.p0, sh.grip.translation - anchors.stick_pivot);
        let w = stick_follow(anchors.stick_pivot, anchors.grip_height, anchors.tilt_stick);
        let (p, r) = (tp + (mp - tp) * w, tr + (mr - tr) * w);
        let tilt = stick_tilt(anchors.stick_pivot, anchors.grip_height, anchors.tilt_stick);
        controls.pitch = (p / tilt).clamp(-1.0, 1.0);
        controls.roll = (r / tilt).clamp(-1.0, 1.0);
        // Twisting clockwise (seen from above) = nose right.
        let twist = twist_about(delta, Vec3::Y);
        let yaw = -twist / STICK_TWIST;
        let edge = if g.twisted { TWIST_DEADZONE - TWIST_HYSTERESIS } else { TWIST_DEADZONE };
        if (yaw.abs() > edge) != g.twisted {
            g.twisted = !g.twisted;
            sh.haptic = sh.haptic.max(0.15);
        }
        // Rescaled past the deadzone so the rudder starts from zero at its edge.
        controls.yaw = if g.twisted {
            (yaw.signum() * (yaw.abs() - TWIST_DEADZONE).max(0.0) / (1.0 - TWIST_DEADZONE))
                .clamp(-1.0, 1.0)
        } else {
            0.0
        };
    }

    // --- throttle and nozzle lever (the throttle hand): the nearer handle
    if !th.active || !th.grab {
        if grabs.throttle.take().is_some() {
            th.haptic = th.haptic.max(0.2);
        }
        if grabs.nozzle.take().is_some() {
            controls.nozzle = None;
            th.haptic = th.haptic.max(0.2);
        }
    } else if grabs.throttle.is_none()
        && grabs.nozzle.is_none()
        && grabs.yoke_other.is_none()
        && !th.carrying
        && th.grab
        && to_throttle.min(to_nozzle) < GRAB_REACH
    {
        if to_nozzle < to_throttle {
            let a0 = anchors.nozzle_angle(th.grip.translation);
            let notch = (set_nozzle / NOZZLE_NOTCH).floor() as i32;
            grabs.nozzle = Some(NozzleGrab { a0, t0: set_nozzle, notch });
        } else {
            let notch = (set_thrust * THROTTLE_NOTCHES).floor() as i32;
            let zone = throttle_zone(set_thrust);
            grabs.throttle =
                Some(ThrottleGrab { p0: th.grip.translation, t0: set_thrust, notch, zone });
        }
        th.haptic = th.haptic.max(0.4);
    }
    if let Some(g) = &mut grabs.nozzle {
        let moved = anchors.nozzle_angle(th.grip.translation) - g.a0;
        let t = (g.t0 + moved).clamp(0.0, 1.0);
        let before = controls.nozzle.unwrap_or(set_nozzle);
        // A firm tick on the end stops and the hover stop, a light one every 10 degrees (with
        // hysteresis, so hand jitter on one doesn't buzz).
        let crossed = |at: f32| (before < at) != (t < at);
        if (t >= 1.0 && before < 1.0) || (t <= 0.0 && before > 0.0) || crossed(NOZZLE_HOVER) {
            th.haptic = th.haptic.max(0.5);
        }
        let pos = t / NOZZLE_NOTCH;
        if pos >= (g.notch + 1) as f32 + 0.1 || pos < g.notch as f32 - 0.1 {
            g.notch = pos.floor() as i32;
            th.haptic = th.haptic.max(0.15);
        }
        controls.nozzle = Some(t);
    }
    let mut rumble = None;
    if let Some(g) = &mut grabs.throttle {
        let mut t = (g.t0 + anchors.throttle_travel(th.grip.translation - g.p0)).clamp(0.0, 1.0);
        if ab {
            if g.zone == 2 && t >= AB_DETENT + AB_GAP - AB_HYSTERESIS {
                t = t.max(AB_DETENT + AB_GAP);
            }
            let zone = throttle_zone(t);
            match (g.zone, zone) {
                (a, b) if a == b => {}
                (_, 2) => rumble = Some(RUMBLE_AB_ON),
                (2, _) => rumble = Some(RUMBLE_AB_OFF),
                // Into the detent from either side, or through it.
                _ => th.haptic = th.haptic.max(0.6),
            }
            g.zone = zone;
        }
        // A light tick at each detent, a firm one at the idle and full stops.
        let before = set_thrust;
        if (t >= 1.0 && before < 1.0) || (t <= 0.0 && before > 0.0) {
            th.haptic = th.haptic.max(0.5);
        }
        // Hysteresis so hand jitter on a detent doesn't buzz. A collective has none, nor the
        // transports' levers; an afterburning type's pivoting throttle (the F-14's) does.
        let pos = t * THROTTLE_NOTCHES;
        if (ab || anchors.throttle_pivot.is_none())
            && (pos >= (g.notch + 1) as f32 + 0.1 || pos < g.notch as f32 - 0.1)
        {
            g.notch = pos.floor() as i32;
            th.haptic = th.haptic.max(0.15);
        }
        controls.throttle = Some(t);
    }
    if let Some(r) = rumble {
        grabs.rumble = Some((r, 0.0));
    }
    if let Some((r, t)) = &mut grabs.rumble {
        match rumble_at(r, *t) {
            Some(amp) => th.haptic = th.haptic.max(amp),
            None => grabs.rumble = None,
        }
        if let Some((_, t)) = &mut grabs.rumble {
            *t += time.delta_secs();
        }
    }
    // The stall buffet shakes the hand on the stick; a missile's wake rattles the whole
    // airframe, both hands whatever they hold.
    let depth = aircraft
        .single()
        .ok()
        .filter(|a| a.ended.is_none() && (grabs.stick.is_some() || grabs.yoke_other.is_some()))
        .map_or(0.0, crate::shake::stall_buffet);
    let wake = wake.map_or(0.0, |w| w.0);
    let depth = depth.max(WAKE_DEPTH * wake);
    let buffet = stall_rumble(depth, time.delta_secs(), &mut grabs.buffet, rand::random::<f32>);
    if grabs.stick.is_some() || wake > 0.0 {
        sh.haptic = sh.haptic.max(buffet);
    }
    if grabs.yoke_other.is_some() || wake > 0.0 {
        th.haptic = th.haptic.max(buffet);
    }
    let shake = aircraft
        .single()
        .ok()
        .filter(|a| a.ended.is_none())
        .map_or(0.0, |a| ab_shake(a.afterburner, time.elapsed_secs()));
    if shake > 0.0 {
        for h in [&mut *th, &mut *sh] {
            h.haptic = h.haptic.max(shake);
        }
    }

    // --- sensor/cursor slew: the left thumbstick
    // At a console (but the drone command center's) the left controller works the console's
    // camera and lock (`station::vr_console`): no slew, none of its mapped buttons but the menu.
    let at_console = manning.as_deref().is_some_and(|m| !m.drones() && m.console());
    let gunner = manning.as_deref().is_some_and(|m| m.gunner());
    if left.active
        && !block.0
        && !at_console
        && !left.scrolling
        && left.thumb.length() > SLEW_DEADZONE
    {
        controls.slew = left.thumb.clamp(Vec2::splat(-1.0), Vec2::ONE);
    }

    // --- mapped buttons; a trigger only while its hand holds the throttle / stick (otherwise it
    // presses the cockpit control under the fingertip), but for the brakes
    let mut brakes_held = false;
    // (The throttle hand on the yoke counts as holding: its trigger fires.)
    let throttle_held =
        grabs.throttle.is_some() || grabs.nozzle.is_some() || grabs.yoke_other.is_some();
    let stick_held = grabs.stick.is_some();
    let (left_holds, right_holds) =
        if swap { (stick_held, throttle_held) } else { (throttle_held, stick_held) };
    for (side, hand, holding) in
        [(VrHand::Left, &*left, left_holds), (VrHand::Right, &*right, right_holds)]
    {
        if !hand.active {
            grabs.radio[side as usize] = None;
            continue;
        }
        for m in
            config.vr_buttons.iter().filter(|m| m.hand == side && !config.vr_grabs(side, m.input))
        {
            if at_console && side == VrHand::Left && m.target != ButtonTarget::Action(Action::Menu)
            {
                continue;
            }
            // At a gunner's seat the right stick zooms and the left Y toggles the FLIR
            // (`station::vr_console`): none of their mapped buttons, nor the left X's.
            let gunner_input = match side {
                VrHand::Right => matches!(
                    m.input,
                    VrInput::ThumbUp
                        | VrInput::ThumbDown
                        | VrInput::ThumbLeft
                        | VrInput::ThumbRight
                ),
                VrHand::Left => matches!(m.input, VrInput::Primary | VrInput::Secondary),
            };
            if gunner && gunner_input && m.target != ButtonTarget::Action(Action::Menu) {
                continue;
            }
            // The brakes also on the trigger of a free hand that touches no control.
            let brakes = m.target == ButtonTarget::Action(Action::Brakes)
                && (!hand.touching || grabs.brakes);
            let (held, pressed) = match m.input {
                VrInput::Trigger if !holding && !brakes => continue,
                VrInput::ThumbUp
                | VrInput::ThumbDown
                | VrInput::ThumbLeft
                | VrInput::ThumbRight
                    if hand.scrolling =>
                {
                    continue;
                }
                VrInput::Trigger => (hand.trigger > 0.7, hand.trigger_pulled()),
                VrInput::Grip => hand.grip_button(),
                input => (hand.held(vr_bit(input)), hand.just_pressed(vr_bit(input))),
            };
            match m.target {
                // At an air defence console the trigger (fire) fires its gun, not the gun button.
                ButtonTarget::Gun => controls.gun |= held && !block.0,
                // (Not offered for the VR controllers: `vr_targets`.)
                ButtonTarget::Osb(..) | ButtonTarget::Viper(_) => {}
                ButtonTarget::Action(Action::FireWeapon) if held && (!block.0 || console.0) => {
                    controls.fire = true;
                    if pressed {
                        actions.write(ActionEvent(Action::FireWeapon));
                    }
                }
                // The wheel brakes are on while the button is held (released only if it set them).
                ButtonTarget::Action(Action::Brakes) if !block.0 => {
                    brakes_held |= held;
                    if pressed && !brakes_on {
                        actions.write(ActionEvent(Action::Brakes));
                        grabs.brakes = true;
                    }
                }
                ButtonTarget::Action(Action::VoiceCommand) => {
                    controls.voice_command |= held && !block.0;
                }
                ButtonTarget::Action(Action::LockCursor) if held && !block.0 => {
                    controls.mark = true;
                    if pressed {
                        actions.write(ActionEvent(Action::LockCursor));
                    }
                }
                // The radio: a tap opens the radio menu (not over the flight menu), held it
                // talks, also at a console or the menu.
                ButtonTarget::Action(Action::Ptt) => {
                    let since = &mut grabs.radio[side as usize];
                    let (talk, tap) = radio_button(since, held, real.elapsed_secs());
                    controls.talk |= talk;
                    if tap && !block.0 {
                        actions.write(ActionEvent(Action::RadioMenu));
                    }
                }
                ButtonTarget::Action(a) if a.trim_direction().is_some() => {
                    if held && !block.0 {
                        controls.trim += a.trim_direction().unwrap_or_default();
                    }
                }
                ButtonTarget::Action(a) if a.antenna_direction().is_some() => {
                    if held && !block.0 {
                        let d = a.antenna_direction().unwrap_or_default();
                        controls.antenna_rate = (controls.antenna_rate + d).clamp(-1.0, 1.0);
                    }
                }
                ButtonTarget::Action(a) if pressed && (!block.0 || a == Action::Menu) => {
                    actions.write(ActionEvent(a));
                }
                ButtonTarget::Action(_) => {}
            }
        }
    }
    if grabs.brakes && !brakes_held {
        grabs.brakes = false;
        if brakes_on {
            actions.write(ActionEvent(Action::Brakes));
        }
    }

    // --- ejection handle: grab with either hand and pull up 6 cm
    let handle = anchors.eject;
    for (i, h) in [&mut *left, &mut *right].into_iter().enumerate() {
        let is_grabbing_other = [left_holds, right_holds][i];
        match grabs.eject {
            Some((who, y0)) if who == i => {
                if !h.active || !h.grab {
                    grabs.eject = None;
                } else if h.grip.translation.y - y0 > 0.06 {
                    actions.write(ActionEvent(Action::Eject));
                    h.haptic = 1.0;
                    grabs.eject = None;
                }
            }
            None if h.active
                && anchors.eject_handle
                && !is_grabbing_other
                && !h.carrying
                && h.grab
                && h.grip.translation.distance(handle) < 0.07 =>
            {
                grabs.eject = Some((i, h.grip.translation.y));
                h.haptic = h.haptic.max(0.3);
            }
            _ => {}
        }
    }
    left.lever = left_holds || grabs.eject.is_some_and(|(who, _)| who == 0);
    right.lever = right_holds || grabs.eject.is_some_and(|(who, _)| who == 1);
    left.holding |= left.lever;
    right.holding |= right.lever;
}

/// The yoke's column and wheel at the given controls (their local rotations).
fn yoke_pose(anchors: &CockpitAnchors, pitch: f32, roll: f32) -> (Quat, Quat) {
    (anchors.yoke_rotation(pitch), Quat::from_rotation_z(-roll * WHEEL_TURN))
}

/// Stick (or yoke), throttle and nozzle lever follow the controls (whatever the input source).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn animate_levers(
    controls: Res<FlightControls>,
    console_throttle: Res<crate::input::ConsoleThrottle>,
    aircraft: Query<&Aircraft, With<Player>>,
    mut stick: Query<&mut Transform, (With<Stick>, Without<ThrottleLever>, Without<NozzleLever>)>,
    mut throttle: Query<&mut Transform, (With<ThrottleLever>, Without<NozzleLever>)>,
    mut nozzle: Query<&mut Transform, With<NozzleLever>>,
    mut yoke: Query<
        &mut Transform,
        (
            With<Yoke>,
            Without<Stick>,
            Without<ThrottleLever>,
            Without<NozzleLever>,
            Without<YokeWheel>,
        ),
    >,
    mut wheel: Query<
        &mut Transform,
        (With<YokeWheel>, Without<Stick>, Without<ThrottleLever>, Without<NozzleLever>),
    >,
    anchors: Res<CockpitAnchors>,
    k: Res<FlightConstants>,
    gunner: Res<crate::gunner::GunnerState>,
) {
    let (column, turn) = yoke_pose(&anchors, controls.pitch, controls.roll);
    if let Ok(mut tf) = yoke.single_mut() {
        tf.rotation = column;
    }
    if let Ok(mut tf) = wheel.single_mut() {
        tf.rotation = turn;
    }
    if let Ok(mut tf) = stick.single_mut() {
        let tilt = stick_tilt(anchors.stick_pivot, anchors.grip_height, anchors.tilt_stick);
        // A gunner's cockpit's stick (the A-6's slew stick) as his hand has it: it slews the
        // pod, the AI flies.
        let (pitch, roll, yaw) = match (gunner.stick, aircraft.single()) {
            // A stick linked to the pilot's (the F-15E's back seat's, the model's `follows`):
            // it moves as he (or the AI flying) moves his.
            (_, Ok(a)) if anchors.follows_pilot => {
                let s = a.applied_stick();
                (s.y, s.x, 0.0)
            }
            (Some(s), _) => (s.y.clamp(-1.0, 1.0), s.x.clamp(-1.0, 1.0), 0.0),
            _ => (controls.pitch, controls.roll, controls.yaw),
        };
        tf.rotation = Quat::from_rotation_x(pitch * tilt)
            * Quat::from_rotation_z(-roll * tilt)
            * Quat::from_rotation_y(-yaw * STICK_TWIST);
    }
    if let (Ok(mut tf), Ok(a)) = (throttle.single_mut(), aircraft.single()) {
        let t = controls.throttle.or(console_throttle.0).unwrap_or(a.lever(k.afterburner()));
        tf.translation = anchors.throttle_handle(t);
        tf.rotation = anchors.throttle_rotation(t);
        // At OFF it stands behind idle (with one of two engines' at OFF, half as far).
        let off = a.cut_off_share(k.start.as_ref());
        if off > 0.0 {
            let rail = anchors.throttle_full - anchors.throttle_idle;
            tf.translation -= rail.normalize_or_zero() * CUT_OFF_TRAVEL * off;
        }
    }
    if let (Ok(mut tf), Ok(a)) = (nozzle.single_mut(), aircraft.single()) {
        let t = controls.nozzle.unwrap_or(a.nozzle_lever);
        if let Some(at) = anchors.nozzle_handle(t) {
            tf.translation = at;
            tf.rotation = anchors.nozzle_rotation(t);
        }
    }
}

/// How far behind idle the throttle's handle stands at its cut-off (m).
const CUT_OFF_TRAVEL: f32 = 0.022;

#[cfg(test)]
mod tests {
    use super::*;

    /// The key hides both levers and shows whatever is hidden; a quick right click counts, a
    /// look around does not.
    #[test]
    fn levers_hide_and_come_back() {
        let mut h = HiddenLevers::default();
        h.toggle();
        assert!(h.stick && h.throttle);
        h.toggle();
        assert_eq!(h, HiddenLevers::default());
        *h.of(Lever::Stick) = true;
        h.toggle();
        assert_eq!(h, HiddenLevers::default());
        let p = LeverPress { lever: Lever::Stick, secs: 0.1, moved: 2.0 };
        assert!(p.click());
        assert!(!LeverPress { secs: 0.6, ..p }.click() && !LeverPress { moved: 40.0, ..p }.click());
    }

    /// A click on a twin's throttle moves its half's engine, on a single's the only one.
    #[test]
    fn throttle_halves_are_the_engines() {
        assert_eq!(throttle_half(1, -0.03), (0, Action::ThrottleCutOff));
        assert_eq!(throttle_half(1, 0.03), (0, Action::ThrottleCutOff));
        assert_eq!(throttle_half(2, -0.03), (0, Action::ThrottleCutOffLeft));
        assert_eq!(throttle_half(2, 0.03), (1, Action::ThrottleCutOffRight));
    }

    /// A ray past a shaft: beside it, over its top, and one pointing away from it.
    #[test]
    fn rays_pass_a_shaft_at_their_distance() {
        let (a, b) = (Vec3::new(0.0, -1.0, -1.0), Vec3::new(0.0, -0.5, -1.0));
        let at = |x: f32, y: f32| Vec3::new(x, y, -1.0);
        assert!(ray_segment(Vec3::ZERO, at(0.0, -0.7), a, b) < 1e-5);
        let d = ray_segment(Vec3::ZERO, at(0.1, -0.7), a, b);
        assert!((0.07..0.1).contains(&d), "{d}");
        assert!(ray_segment(Vec3::ZERO, at(0.0, 0.0), a, b) > 0.4);
        assert!(ray_segment(Vec3::ZERO, -at(0.0, -0.7), a, b) > 1.0);
        // A point (the throttle's handle).
        assert!(ray_segment(Vec3::ZERO, at(0.0, -0.5), b, b) < 1e-5);
    }

    /// The radio button: a tap opens the radio menu without talking, held it talks from
    /// `RADIO_TAP` on and opens nothing when let go.
    #[test]
    fn radio_button_taps_or_talks() {
        let mut since = None;
        assert_eq!(radio_button(&mut since, true, 10.0), (false, false));
        assert_eq!(radio_button(&mut since, true, 10.1), (false, false));
        assert_eq!(radio_button(&mut since, false, 10.15), (false, true));
        assert_eq!(radio_button(&mut since, false, 10.2), (false, false));
        assert_eq!(radio_button(&mut since, true, 11.0), (false, false));
        assert_eq!(radio_button(&mut since, true, 11.0 + RADIO_TAP), (true, false));
        assert_eq!(radio_button(&mut since, true, 13.0), (true, false));
        assert_eq!(radio_button(&mut since, false, 13.1), (false, false));
    }

    /// The yoke: pulling the hand back 12 cm (about the floor pivot) is full nose up and tilts
    /// the column so its wheel follows the hand; the wheel turns the right way; the throttles
    /// right of it go to the right hand.
    #[test]
    fn yoke_follows_the_hand() {
        let pivot = Vec3::new(0.0, -1.2, -0.45);
        let hub = Vec3::new(0.0, -0.45, -0.42);
        let anchors = CockpitAnchors {
            stick_pivot: pivot,
            yoke_hub: Some(hub),
            throttle_idle: Vec3::new(0.62, -0.62, -0.2),
            ..default()
        };
        assert!(anchors.throttle_right());
        assert!(!CockpitAnchors::default().throttle_right());
        let p0 = hub - pivot;
        let (moved, _) = stick_angles_moved(p0, p0 + Vec3::Z * YOKE_TRAVEL);
        let pitch = moved / anchors.yoke_tilt();
        assert!((pitch - 1.0).abs() < 0.1, "{pitch}");
        let back = anchors.yoke_hub_at(1.0).unwrap();
        assert!(back.z > hub.z + 0.1 && (back - pivot).length() - (hub - pivot).length() < 1e-4);
        // Roll right: the wheel's right horn goes down.
        let (_, turn) = yoke_pose(&anchors, 0.0, 1.0);
        assert!((turn * Vec3::X).y < -0.5);
        // Twisting the controller clockwise (seen from the seat) is roll right.
        let cw = Quat::from_rotation_z(-0.5);
        assert!(-twist_about(cw, Vec3::Z) / WHEEL_TURN > 0.3);
    }

    /// Both hands on the yoke (the C-5M's left seat: the right hand takes its right horn
    /// rather than the throttles when it is nearer): the yoke goes by the average of the two
    /// hands' pitch and roll, by the one left holding it without a jump when the other lets go,
    /// and the right hand's trigger then fires.
    #[test]
    fn two_hands_on_the_yoke() {
        use crate::input::{ConsoleStick, ConsoleThrottle, InputBlock};
        let pivot = Vec3::new(0.0, -1.2, -0.45);
        let hub = Vec3::new(0.0, -0.45, -0.42);
        let anchors = CockpitAnchors {
            stick_pivot: pivot,
            yoke_hub: Some(hub),
            throttle_idle: Vec3::new(0.62, -0.62, -0.2),
            throttle_full: Vec3::new(0.62, -0.62, -0.4),
            ..default()
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<ActionEvent>()
            .insert_resource(anchors)
            .insert_resource(InputConfig::default())
            .insert_resource(FlightConstants::default())
            .init_resource::<Hands>()
            .init_resource::<FlightControls>()
            .init_resource::<InputBlock>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ConsoleThrottle>()
            .add_systems(Update, grab_levers);
        let horn = |x: f32| Transform::from_translation(hub + Vec3::X * x);
        let set = |app: &mut App, k: usize, grip: Option<Transform>| {
            let h = &mut app.world_mut().resource_mut::<Hands>().hands[k];
            h.active = true;
            h.grab = grip.is_some();
            if let Some(g) = grip {
                h.grip = g;
            }
        };
        let step = |app: &mut App| {
            app.world_mut().resource_mut::<FlightControls>().pitch = 0.0;
            app.world_mut().resource_mut::<FlightControls>().roll = 0.0;
            app.update();
            let c = app.world().resource::<FlightControls>();
            (c.pitch, c.roll)
        };
        // Both hands take the horns.
        set(&mut app, 0, Some(horn(-0.15)));
        set(&mut app, 1, Some(horn(0.15)));
        step(&mut app);
        assert!(app.world().resource::<Hands>().hands[1].lever, "the right hand holds the yoke");
        // The left hand pulls back half the travel, the right one stays: a quarter.
        set(&mut app, 0, Some(horn(-0.15).with_translation(hub + Vec3::new(-0.15, 0.0, 0.06))));
        let (p, _) = step(&mut app);
        assert!((p - 0.25).abs() < 0.05, "pitch {p}");
        // Both pull back half the travel: a half.
        set(&mut app, 1, Some(horn(0.15).with_translation(hub + Vec3::new(0.15, 0.0, 0.06))));
        let (p, _) = step(&mut app);
        assert!((p - 0.5).abs() < 0.05, "pitch {p}");
        // Both turn the wheel right (clockwise seen from the seat): the average of the two.
        let turn = |q: f32, at: Vec3| {
            Transform::from_translation(at).with_rotation(Quat::from_rotation_z(-q))
        };
        set(&mut app, 0, Some(turn(0.6, hub + Vec3::new(-0.15, 0.0, 0.06))));
        set(&mut app, 1, Some(turn(0.2, hub + Vec3::new(0.15, 0.0, 0.06))));
        let (p, r) = step(&mut app);
        let want = (0.6 + 0.2) / 2.0 / WHEEL_TURN;
        assert!((r - want).abs() < 0.03 && (p - 0.5).abs() < 0.05, "roll {r} want {want}");
        // The left hand lets go: no jump, then the right one alone moves it.
        set(&mut app, 0, None);
        let (p2, r2) = step(&mut app);
        assert!((p2 - p).abs() < 0.02 && (r2 - r).abs() < 0.02, "{p2} {r2} vs {p} {r}");
        set(&mut app, 1, Some(turn(0.2, hub + Vec3::new(0.15, 0.0, 0.12))));
        let (p3, _) = step(&mut app);
        assert!((p3 - (p + 0.5)).abs() < 0.08, "pitch {p3}");
        // The right hand's trigger fires while it holds the yoke.
        let h = &mut app.world_mut().resource_mut::<Hands>().hands[1];
        h.trigger = 1.0;
        step(&mut app);
        assert!(app.world().resource::<FlightControls>().fire);
        // Near the throttles it takes them instead.
        set(&mut app, 1, None);
        step(&mut app);
        set(&mut app, 1, Some(Transform::from_translation(Vec3::new(0.62, -0.62, -0.2))));
        step(&mut app);
        assert!(app.world().resource::<FlightControls>().throttle.is_some());
    }

    /// The F-14 RIO's hand controller on its pedestal (no throttle in his cockpit): the right
    /// hand takes it and tilting the controller moves it.
    #[test]
    fn the_rios_hand_controller_takes_the_right_hand() {
        use crate::input::{ConsoleStick, ConsoleThrottle, InputBlock};
        let pivot = Vec3::new(0.0, -0.698, -0.315);
        let anchors = CockpitAnchors {
            stick_pivot: pivot,
            grip_height: 0.057,
            tilt_stick: true,
            throttle_idle: NO_THROTTLE,
            throttle_full: NO_THROTTLE,
            ..default()
        };
        assert!(!anchors.throttle_right());
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<ActionEvent>()
            .insert_resource(anchors)
            .insert_resource(InputConfig::default())
            .insert_resource(FlightConstants::default())
            .init_resource::<Hands>()
            .init_resource::<FlightControls>()
            .init_resource::<InputBlock>()
            .init_resource::<ConsoleStick>()
            .init_resource::<ConsoleThrottle>()
            .add_systems(Update, grab_levers);
        let grip = Transform::from_translation(pivot + Vec3::Y * 0.057);
        let set = |app: &mut App, grip: Transform| {
            let h = &mut app.world_mut().resource_mut::<Hands>().hands[1];
            h.active = true;
            h.grab = true;
            h.grip = grip;
        };
        set(&mut app, grip);
        app.update();
        assert!(app.world().resource::<Hands>().hands[1].lever, "the right hand holds it");
        // Tilted back (the top of the controller towards the seat): pitch up.
        set(&mut app, grip.with_rotation(Quat::from_rotation_x(0.2)));
        app.update();
        let pitch = app.world().resource::<FlightControls>().pitch;
        assert!(pitch > 0.3, "pitch {pitch}");
    }

    /// The stall buffet: nothing outside it, knocks with gaps at its edge, and on average harder
    /// and more often the deeper the stall.
    #[test]
    fn stall_buffet_rumble() {
        let mut seed = 12345u32;
        let mut rng = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32
        };
        let mut state = (0.0, 0.0);
        assert_eq!(stall_rumble(0.0, 0.011, &mut state, &mut rng), 0.0);
        let mut mean = |depth: f32| {
            let mut state = (0.0, 0.0);
            let amps: Vec<f32> =
                (0..2000).map(|_| stall_rumble(depth, 0.011, &mut state, &mut rng)).collect();
            assert!(amps.contains(&0.0) || depth >= BUFFET_DEEP);
            assert!(amps.iter().all(|&a| a <= 1.0));
            amps.iter().sum::<f32>() / amps.len() as f32
        };
        let (edge, stall, deep) = (mean(0.3), mean(1.0), mean(2.0));
        assert!(edge > 0.0 && edge < stall && stall < deep, "{edge} {stall} {deep}");
    }

    /// The afterburner's rumbles: knocks with a gap between them, then a fade; over at their end.
    #[test]
    fn afterburner_rumbles() {
        assert_eq!(rumble_at(RUMBLE_AB_ON, 0.03), Some(1.0));
        assert_eq!(rumble_at(RUMBLE_AB_ON, 0.09), Some(0.0));
        let fading = rumble_at(RUMBLE_AB_ON, 0.5).unwrap();
        assert!(0.15 < fading && fading < 0.8, "{fading}");
        assert_eq!(rumble_at(RUMBLE_AB_ON, 0.7), None);
        assert!(rumble_at(RUMBLE_AB_OFF, 0.1).unwrap() < 0.6);
        assert_eq!(rumble_at(RUMBLE_AB_OFF, 0.3), None);
        assert_eq!(ab_shake(0.0, 1.0), 0.0);
        let (low, full) = (ab_shake(0.01, 0.0), ab_shake(1.0, 0.0));
        assert!(0.15 < low && low < full && full <= 0.5, "{low} {full}");
        assert_eq!(
            [0.5, AB_DETENT + 0.01, AB_DETENT + AB_GAP, 1.0].map(throttle_zone),
            [0, 1, 2, 2]
        );
    }

    /// The nozzle lever swings about its pivot: forward at 0, the braking stop at 1, the hover
    /// stop between; the hand's angle round the arc reads back as the lever position.
    #[test]
    fn nozzle_lever_arc() {
        let p = Vec3::new(-0.30, -0.66, 0.10);
        let (fwd, back) = (40f32.to_radians(), -35f32.to_radians());
        let knob = |a: f32| p + 0.13 * Vec3::new(0.0, a.cos(), -a.sin());
        let anchors = CockpitAnchors {
            nozzle_pivot: Some(p),
            nozzle_aft: Some(knob(fwd)),
            nozzle_down: Some(knob(back)),
            ..default()
        };
        for t in [0.0, NOZZLE_HOVER, 1.0] {
            let at = anchors.nozzle_handle(t).unwrap();
            assert!(at.distance(knob(fwd + (back - fwd) * t)) < 1e-4, "{t}: {at}");
            assert!((anchors.nozzle_angle(at) - t).abs() < 1e-3, "{t}");
        }
        // Further out along the lever reads the same.
        let far = p + (anchors.nozzle_handle(0.5).unwrap() - p) * 1.5;
        assert!((anchors.nozzle_angle(far) - 0.5).abs() < 1e-3);
        assert!(CockpitAnchors::default().nozzle_handle(0.5).is_none());
    }

    /// A centre stick's grip stays in the hand, however short (the Tornado's, 0.39 m): moving
    /// the hand 10 cm back tilts the stick so its grip moves 10 cm back, and moving it sideways
    /// rolls. A short side stick still goes by the controller's tilt, a long one by the hand.
    #[test]
    fn centre_stick_follows_the_hand() {
        let side = Vec3::new(0.28, -0.66, -0.22);
        assert_eq!(stick_follow(side, 0.11, false), 0.0);
        assert_eq!(stick_follow(side, 0.59, false), 1.0);
        let centre = Vec3::new(0.0, -0.99, -0.32);
        for height in [0.39, 0.59] {
            assert_eq!(stick_follow(centre, height, false), 1.0, "{height}");
        }
        let height = 0.39;
        let p0 = Vec3::Y * height;
        let (pitch, roll) = stick_angles_moved(p0, p0 + Vec3::new(0.0, 0.0, 0.10));
        let grip = Quat::from_rotation_x(pitch) * p0;
        assert!((grip.z - 0.10).abs() < 0.005, "grip at {grip}");
        assert!(roll.abs() < 1e-6);
        let (_, roll) = stick_angles_moved(p0, p0 + Vec3::X * 0.05);
        assert!(roll > 0.0, "hand right = roll right");
        // Full deflection with the grip 8 cm off centre; a side stick keeps its throw.
        let (pitch, _) = stick_angles_moved(p0, p0 + Vec3::new(0.0, 0.0, CENTRE_STICK_TRAVEL));
        assert!((pitch / stick_tilt(centre, height, false) - 1.0).abs() < 0.05, "{pitch}");
        assert_eq!(stick_tilt(side, 0.11, false), STICK_TILT);
        // A tilt sensing stick on the centre line (the F-14 RIO's hand controller) goes by the
        // controller's tilt with the full throw.
        assert_eq!(stick_follow(centre, 0.10, true), 0.0);
        assert_eq!(stick_tilt(centre, 0.10, true), STICK_TILT);
    }
}
