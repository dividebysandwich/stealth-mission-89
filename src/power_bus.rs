//! What the flown aircraft's electrical power feeds now: its lights, its avionics, its screens
//! and gauges. An aircraft with a start procedure (`flight::start`) has its own electrics that
//! write `Bus` (and `viper::power::Gates`, what the avionics allow) each frame, in `PowerSet`;
//! every other aircraft has everything powered.

use bevy::prelude::*;

use crate::settings::AppState;

/// The systems that write `Bus` and `Gates`: the electrics of the aircraft that have them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PowerSet;

/// The screens: dark, running their built-in test (MFD TEST), or on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screens {
    Off,
    Test,
    #[default]
    On,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Bus {
    /// Any power (the battery's will do): the warning and caution lights.
    pub lamps: bool,
    /// The generators' (or an emergency unit's): the avionics.
    pub ac: bool,
    /// The HUD's symbology brightness (0: dark .. 1), for the aircraft that do not set it
    /// themselves (the F-16's in `cockpit3d::displays::hud_intensity`).
    pub hud: f32,
    /// The multifunction displays.
    pub screens: Screens,
    /// The RWR scope.
    pub rwr: bool,
    /// The gauges on the avionics' power (oil, nozzle, fuel); the engine's own speed and
    /// temperature gauges read without it.
    pub gauges: bool,
    /// The ENGINE warning light: an engine below idle with the lights powered.
    pub engine_light: bool,
    /// The APU's speed (%) and exhaust temperature for its gauges (an aircraft with one).
    pub apu: Option<(f32, f32)>,
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            lamps: true,
            ac: true,
            hud: 1.0,
            screens: Screens::On,
            rwr: true,
            gauges: true,
            engine_light: false,
            apu: None,
        }
    }
}

impl Bus {
    /// The lights on the battery (or more), the avionics on the generators.
    pub fn of(lamps: bool, ac: bool) -> Self {
        Self {
            lamps: lamps || ac,
            ac,
            hud: if ac { 1.0 } else { 0.0 },
            screens: if ac { Screens::On } else { Screens::Off },
            rwr: ac,
            gauges: ac,
            engine_light: false,
            apu: None,
        }
    }
}

pub struct PowerBusPlugin;

impl Plugin for PowerBusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bus>()
            .init_resource::<crate::flight::checklist::StartChecklist>()
            .add_systems(OnEnter(AppState::Flight), reset)
            .add_systems(Update, (everything_powered, auto_start, crew_starts).in_set(PowerSet));
    }
}

/// Changes `r` only when it differs (keeps change detection quiet).
pub fn set<T: PartialEq, R: std::ops::DerefMut<Target = T>>(r: &mut R, v: T) {
    if **r != v {
        **r = v;
    }
}

fn reset(mut bus: ResMut<Bus>, mut list: ResMut<crate::flight::checklist::StartChecklist>) {
    *bus = default();
    *list = default();
}

/// An aircraft without electrics of its own: everything powered, every gate open.
fn everything_powered(
    k: Res<crate::flight::FlightConstants>,
    mut bus: ResMut<Bus>,
    mut gates: ResMut<crate::viper::power::Gates>,
    mut list: ResMut<crate::flight::checklist::StartChecklist>,
) {
    if k.start.is_none() {
        set(&mut bus, Bus::default());
        set(&mut gates, default());
        set(&mut list, default());
    }
}

/// AUTO START: the crew starts the aircraft by its checklist (again: stops).
fn auto_start(
    mut actions: MessageReader<crate::input::ActionEvent>,
    k: Res<crate::flight::FlightConstants>,
    mut list: ResMut<crate::flight::checklist::StartChecklist>,
    mut msg: ResMut<crate::hud::HudMessages>,
) {
    for crate::input::ActionEvent(a) in actions.read() {
        if *a != crate::input::Action::AutoStart || k.start.is_none() {
            continue;
        }
        if list.complete() {
            msg.show(stealth_i18n::text!("hud-auto-start-done"));
        } else {
            list.auto = !list.auto;
            msg.show(stealth_i18n::text!(if list.auto {
                "hud-auto-start-on"
            } else {
                "hud-auto-start-off"
            }));
        }
    }
}

/// The player in another seat of a cold aircraft (the EA-18G's EWO, a WSO, a RIO, a gunner): the
/// AI pilot starts it by its checklist.
fn crew_starts(
    manning: Option<Res<crate::station::Manning>>,
    k: Res<crate::flight::FlightConstants>,
    mut list: ResMut<crate::flight::checklist::StartChecklist>,
) {
    let back_seat = manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner());
    if back_seat && k.start.is_some() && !list.complete() && !list.lines.is_empty() && !list.auto {
        list.auto = true;
    }
}
