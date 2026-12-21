//! Cold starts of the aircraft after the F-16 (whose own is `viper`'s): each type's electrics,
//! starter and switches (`a10`), the engraved plates they stand on (`plates`), and the keys a
//! cockpit control or a script presses (`Key`, `press=Cold(A10(Battery))`).
//!
//! Each type's electrics run in `power_bus::PowerSet` while it is flown: they give its engines
//! what turns and lights them (`flight::start::Supply`), write what its power feeds
//! (`power_bus::Bus`, `viper::power::Gates`) and keep its checklist (`flight::checklist`).

pub mod a10;
pub mod plates;

use bevy::prelude::*;

use crate::cockpit3d::{PanelKey, PanelKeys, PanelOut};
use crate::flight::{Aircraft, Player};
use crate::settings::AppState;

/// A cold start control of one of the types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    A10(a10::Key),
}

impl Key {
    /// From its `Debug` text (`A10(Battery)`).
    pub fn parse(s: &str) -> Option<Key> {
        let (name, inner) = s.trim().split_once('(')?;
        let inner = inner.strip_suffix(')')?;
        match name {
            "A10" => a10::Key::parse(inner).map(Key::A10),
            _ => None,
        }
    }

    /// The control turning this one back (a three-position switch's other way).
    pub fn back(self) -> Option<Key> {
        match self {
            Key::A10(k) => k.back().map(Key::A10),
        }
    }
}

impl PanelKey for Key {
    fn kind(self) -> &'static str {
        match self {
            Key::A10(k) => k.kind(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Key::A10(k) => k.label(),
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Key::A10(k) => k.tip(),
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
}

impl PanelKeys for ColdStart {
    type Key = Key;

    fn press(&mut self, key: Key) -> Option<PanelOut> {
        match key {
            Key::A10(k) => self.a10.press(k),
        }
        None
    }

    fn latched(&self, _: Key) -> bool {
        false
    }

    fn position(&self, key: Key) -> Option<(u8, u8)> {
        match key {
            Key::A10(k) => self.a10.position(k),
        }
    }
}

pub struct ColdPlugin;

impl Plugin for ColdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ColdStart>()
            .add_message::<PressKey>()
            .add_systems(OnEnter(AppState::Flight), reset.after(crate::settings::SetupSet::Spawn))
            .add_systems(Update, a10::electrics.in_set(crate::power_bus::PowerSet));
    }
}

/// A new flight: the switches as the ground crew hands the aircraft over, running or cold.
fn reset(mut cold: ResMut<ColdStart>, player: Query<&Aircraft, With<Player>>) {
    let running = player.single().is_ok_and(|a| a.cores.iter().all(Option::is_none));
    *cold = ColdStart { a10: if running { a10::Start::warm() } else { a10::Start::cold() } };
}
