//! Cold starts of the aircraft after the F-16 (whose own is `viper`'s): each type's electrics,
//! starter and switches (`a10`), the engraved plates they stand on (`plates`), and the keys a
//! cockpit control or a script presses (`Key`, `press=Cold(A10(Battery))`).
//!
//! Each type's electrics run in `power_bus::PowerSet` while it is flown: they give its engines
//! what turns and lights them (`flight::start::Supply`), write what its power feeds
//! (`power_bus::Bus`, `viper::power::Gates`) and keep its checklist (`flight::checklist`).

pub mod a10;
pub mod apache;
pub mod av8b;
pub mod hornet;
pub mod phantom;
pub mod plates;
pub mod strike_eagle;
pub mod tomcat;

use bevy::prelude::*;

use crate::cockpit3d::{PanelKey, PanelKeys, PanelOut};
use crate::flight::{Aircraft, Player};
use crate::settings::AppState;

/// A cold start control of one of the types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    A10(a10::Key),
    Av8b(av8b::Key),
    Hornet(hornet::Key),
    F15e(strike_eagle::Key),
    F4e(phantom::Key),
    F14(tomcat::Key),
    Ah64(apache::Key),
}

impl Key {
    /// From its `Debug` text (`A10(Battery)`).
    pub fn parse(s: &str) -> Option<Key> {
        let (name, inner) = s.trim().split_once('(')?;
        let inner = inner.strip_suffix(')')?;
        match name {
            "A10" => a10::Key::parse(inner).map(Key::A10),
            "Av8b" => av8b::Key::parse(inner).map(Key::Av8b),
            "Hornet" => hornet::Key::parse(inner).map(Key::Hornet),
            "F15e" => strike_eagle::Key::parse(inner).map(Key::F15e),
            "F4e" => phantom::Key::parse(inner).map(Key::F4e),
            "F14" => tomcat::Key::parse(inner).map(Key::F14),
            "Ah64" => apache::Key::parse(inner).map(Key::Ah64),
            _ => None,
        }
    }

    /// The control turning this one back (a three-position switch's other way).
    pub fn back(self) -> Option<Key> {
        match self {
            Key::A10(k) => k.back().map(Key::A10),
            Key::Av8b(k) => k.back().map(Key::Av8b),
            Key::Hornet(k) => k.back().map(Key::Hornet),
            Key::F15e(k) => k.back().map(Key::F15e),
            Key::F4e(_) => None,
            Key::F14(k) => k.back().map(Key::F14),
            Key::Ah64(k) => k.back().map(Key::Ah64),
        }
    }

    /// A knob's turn from its first position to its last (rad).
    pub fn sweep(self) -> Option<f32> {
        match self {
            Key::A10(_) => None,
            Key::Av8b(k) => k.sweep(),
            Key::Hornet(k) => k.sweep(),
            Key::F15e(k) => k.sweep(),
            Key::F4e(_) | Key::F14(_) | Key::Ah64(_) => None,
        }
    }
}

impl PanelKey for Key {
    fn kind(self) -> &'static str {
        match self {
            Key::A10(k) => k.kind(),
            Key::Av8b(k) => k.kind(),
            Key::Hornet(k) => k.kind(),
            Key::F15e(k) => k.kind(),
            Key::F4e(k) => k.kind(),
            Key::F14(k) => k.kind(),
            Key::Ah64(k) => k.kind(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Key::A10(k) => k.label(),
            Key::Av8b(k) => k.label(),
            Key::Hornet(k) => k.label(),
            Key::F15e(k) => k.label(),
            Key::F4e(k) => k.label(),
            Key::F14(k) => k.label(),
            Key::Ah64(k) => k.label(),
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Key::A10(k) => k.tip(),
            Key::Av8b(k) => k.tip(),
            Key::Hornet(k) => k.tip(),
            Key::F15e(k) => k.tip(),
            Key::F4e(k) => k.tip(),
            Key::F14(k) => k.tip(),
            Key::Ah64(k) => k.tip(),
        }
    }
}

/// A script's press of a cold start control.
#[derive(Message, Debug, Clone, Copy)]
pub struct PressKey(pub Key);

/// The types' cold start states (only the flown one's changes).
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct ColdStart {
    pub a10: a10::Start,
    pub av8b: av8b::Start,
    pub hornet: hornet::Start,
    pub strike_eagle: strike_eagle::Start,
    pub phantom: phantom::Start,
    pub tomcat: tomcat::Start,
    pub apache: apache::Start,
}

/// A cold start panel's light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Light {
    /// The F/A-18's APU READY (green).
    HornetApuReady,
    /// The F-15E's JFS READY (green).
    F15eJfsReady,
    /// The AH-64D's APU ON (green).
    Ah64ApuOn,
}

impl ColdStart {
    /// Whether a light is lit.
    pub fn lit(&self, light: Light) -> bool {
        match light {
            Light::HornetApuReady => self.hornet.ready(),
            Light::F15eJfsReady => self.strike_eagle.ready(),
            Light::Ah64ApuOn => self.apache.apu_light(),
        }
    }
}

/// A light's square, green lit (the palette's).
pub fn draw_light(c: &mut crate::canvas::Canvas, r: [i32; 4], on: bool) {
    let [x, y, w, h] = r;
    c.fill_rect(x, y, w, h, if on { 47 } else { 44 });
}

impl PanelKeys for ColdStart {
    type Key = Key;

    fn press(&mut self, key: Key) -> Option<PanelOut> {
        match key {
            Key::A10(k) => self.a10.press(k),
            Key::Av8b(k) => self.av8b.press(k),
            Key::Hornet(k) => self.hornet.press(k),
            Key::F15e(k) => self.strike_eagle.press(k),
            Key::F4e(k) => self.phantom.press(k),
            Key::F14(k) => self.tomcat.press(k),
            Key::Ah64(k) => self.apache.press(k),
        }
        None
    }

    fn latched(&self, _: Key) -> bool {
        false
    }

    fn position(&self, key: Key) -> Option<(u8, u8)> {
        match key {
            Key::A10(k) => self.a10.position(k),
            Key::Av8b(k) => self.av8b.position(k),
            Key::Hornet(k) => self.hornet.position(k),
            Key::F15e(k) => self.strike_eagle.position(k),
            Key::F4e(k) => self.phantom.position(k),
            Key::F14(k) => self.tomcat.position(k),
            Key::Ah64(k) => self.apache.position(k),
        }
    }
}

pub struct ColdPlugin;

impl Plugin for ColdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ColdStart>()
            .init_resource::<GroundCrew>()
            .add_message::<PressKey>()
            .add_systems(OnEnter(AppState::Flight), reset.after(crate::settings::SetupSet::Spawn))
            .add_systems(Update, ground_crew.before(crate::power_bus::PowerSet))
            .add_systems(
                Update,
                (
                    a10::electrics,
                    av8b::electrics,
                    hornet::electrics,
                    strike_eagle::electrics,
                    phantom::electrics,
                    tomcat::electrics,
                    apache::electrics,
                )
                    .in_set(crate::power_bus::PowerSet),
            );
    }
}

/// A new flight: the switches as the ground crew hands the aircraft over, running or cold.
fn reset(
    mut cold: ResMut<ColdStart>,
    mut crew: ResMut<GroundCrew>,
    player: Query<&Aircraft, With<Player>>,
) {
    *crew = default();
    let running = player.single().is_ok_and(|a| a.cores.iter().all(Option::is_none));
    *cold = if running {
        ColdStart {
            a10: a10::Start::warm(),
            av8b: av8b::Start::warm(),
            hornet: hornet::Start::warm(),
            strike_eagle: strike_eagle::Start::warm(),
            phantom: phantom::Start::warm(),
            tomcat: tomcat::Start::warm(),
            apache: apache::Start::warm(),
        }
    } else {
        ColdStart {
            a10: a10::Start::cold(),
            av8b: av8b::Start::cold(),
            hornet: hornet::Start::cold(),
            strike_eagle: strike_eagle::Start::cold(),
            phantom: phantom::Start::cold(),
            tomcat: tomcat::Start::cold(),
            apache: apache::Start::cold(),
        }
    };
}

/// A call to the ground crew (the radio menu's GROUND CREW station): an external power cart, a
/// start air cart, both taken away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroundCall {
    Power,
    Air,
    Disconnect,
}

impl GroundCall {
    pub const ALL: [GroundCall; 3] = [GroundCall::Power, GroundCall::Air, GroundCall::Disconnect];

    /// The menu's line (hud.ftl).
    pub fn id(self) -> &'static str {
        match self {
            GroundCall::Power => "radio-ground-power",
            GroundCall::Air => "radio-ground-air",
            GroundCall::Disconnect => "radio-ground-disconnect",
        }
    }
}

/// Seconds the ground crew takes to bring a cart and plug it in.
pub const GROUND_SECS: f32 = 8.0;

/// What the ground crew has plugged in: an external power cart, a start air cart (the aircraft
/// that start on carts: the F-4E, the F-14B); the call they are working on and its seconds left.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct GroundCrew {
    pub power: bool,
    pub air: bool,
    pub working: Option<(GroundCall, f32)>,
}

impl GroundCrew {
    pub fn call(&mut self, c: GroundCall) {
        self.working = Some((c, if c == GroundCall::Disconnect { 2.0 } else { GROUND_SECS }));
    }
}

/// The types whose engines start on a ground crew's carts (the radio menu offers the ground
/// crew in them, on the ground and standing still).
pub fn needs_carts(kind: crate::aircraft::AircraftKind) -> bool {
    use crate::aircraft::AircraftKind as K;
    matches!(kind, K::F4E | K::F14)
}

/// The ground crew at work: a cart plugged in after a while; the carts taken away as the
/// aircraft moves.
fn ground_crew(
    time: Res<Time>,
    mut crew: ResMut<GroundCrew>,
    player: Query<&Aircraft, With<Player>>,
    mut msg: ResMut<crate::hud::HudMessages>,
) {
    let moving = player.single().is_ok_and(|a| !a.on_ground || a.ground_knots() > 2.0);
    if moving {
        if crew.power || crew.air || crew.working.is_some() {
            *crew = GroundCrew::default();
            msg.show(stealth_i18n::text!("hud-ground-disconnected"));
        }
        return;
    }
    let Some((call, left)) = crew.working else { return };
    let left = left - time.delta_secs();
    if left > 0.0 {
        crew.working = Some((call, left));
        return;
    }
    crew.working = None;
    match call {
        GroundCall::Power => crew.power = true,
        GroundCall::Air => crew.air = true,
        GroundCall::Disconnect => (crew.power, crew.air) = (false, false),
    }
    msg.show(stealth_i18n::text!(match call {
        GroundCall::Power => "hud-ground-power",
        GroundCall::Air => "hud-ground-air",
        GroundCall::Disconnect => "hud-ground-disconnected",
    }));
}
