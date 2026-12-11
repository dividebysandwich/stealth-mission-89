//! Avionics unique to the realistic F-117. The retro airframe uses the ordinary shared suite.
use crate::aircraft::AircraftKind;
use crate::avionics::{AvionicsState, Format};
use crate::mfd::{MfdCmd, MfdSide, MfdState};
use crate::settings::{AppState, Settings};
use bevy::prelude::*;

pub(crate) mod aperture;
pub(crate) mod camera;
pub(crate) mod display;
pub(crate) mod pages;
mod sensor;
use aperture::{Preset, Sensor};
pub use sensor::IradsState;
use sensor::{Mode, irads_preset, irads_sensor};

pub struct F117Plugin;
impl Plugin for F117Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            sensor::update
                .after(crate::combat::CombatSystems)
                .after(crate::mfd::mfd_keys)
                .before(crate::trackcam::update_camera)
                .run_if(in_state(AppState::Flight)),
        );
    }
}

pub fn active(settings: &Settings) -> bool {
    settings.aircraft == AircraftKind::F117 && !settings.classic_avionics
}

pub fn configure(av: &mut AvionicsState, enabled: bool) {
    let enabled = enabled && av.aircraft == AircraftKind::F117;
    if enabled == av.f117.is_some() {
        return;
    }
    av.f117 = enabled.then(IradsState::default);
    av.tgp = default();
    av.reset_pages();
    if enabled {
        av.formats = [Format::Hsd, Format::Tgp, Format::Sms, Format::Eng];
        av.sms_ord = false;
        av.soi = Some(Format::Tgp);
    } else {
        let defaults = AvionicsState::default();
        av.formats = defaults.formats;
        av.sms_ord = defaults.sms_ord;
        av.soi = defaults.soi;
        av.set_mfds(av.mfds);
    }
    av.fix_soi();
}

pub fn formats(av: &AvionicsState, row: Option<[Format; 5]>) -> Option<[Format; 5]> {
    av.f117.as_ref().map(|_| pages::row(row))
}
pub fn assignable(av: &AvionicsState, f: Format) -> bool {
    !av.irads() || f != Format::Tgp
}
pub fn reserved(av: &AvionicsState, side: MfdSide, f: Format) -> bool {
    (matches!(f, Format::F117(_)) && !av.irads())
        || (av.irads() && (side == MfdSide::Right || matches!(f, Format::Tgp | Format::Harm)))
}
pub fn sensor_page(av: &AvionicsState, side: MfdSide) -> bool {
    av.irads() && side == MfdSide::Right
}
pub fn keep_sensor_page(av: &mut AvionicsState) {
    if av.irads() {
        av.formats[1] = Format::Tgp;
    }
}
pub fn general_display(av: &AvionicsState) -> Option<MfdSide> {
    av.irads().then_some(if av.mfds >= 3 { MfdSide::Third } else { MfdSide::Left })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Sensor(Sensor),
    Lock,
    Preset(Preset),
    SlewMode,
}

/// Returns true when the aircraft handled this command.
pub fn apply(state: &mut MfdState, cmd: MfdCmd) -> bool {
    if state.av.irads() && pages::apply(state, cmd) {
        return true;
    }
    let av = &mut state.av;
    let Some(ir) = &mut av.f117 else {
        return matches!(cmd, MfdCmd::F117(_));
    };
    match cmd {
        MfdCmd::F117(command) => {
            match command {
                Command::Sensor(sensor) => irads_sensor(ir, sensor),
                Command::Lock => ir.sensor_lock = true,
                Command::Preset(preset) => irads_preset(ir, preset),
                Command::SlewMode => {
                    ir.sensor_slew = ir.sensor_slew.next();
                    ir.sensor_slew_changed = true;
                }
            }
            av.soi = Some(Format::Tgp);
        }
        MfdCmd::Flir => {
            irads_sensor(ir, ir.sensor.next());
            av.soi = Some(Format::Tgp);
        }
        MfdCmd::TgpSp => {
            irads_preset(ir, Preset::Snowplow);
            av.soi = Some(Format::Tgp);
        }
        MfdCmd::TgpSlave | MfdCmd::Cam(_) => {
            ir.mode = Mode::Slaved;
            ir.sensor_memory = None;
            ir.sensor_hold = false;
            if let MfdCmd::Cam(d) = cmd {
                state.cam_dir = d;
                av.show(Format::Tgp);
            }
        }
        MfdCmd::TgpCz => ir.cz = true,
        MfdCmd::Row(MfdSide::Right, _) => {}
        MfdCmd::Assign(side, f)
            if side == MfdSide::Right || matches!(f, Format::Tgp | Format::Harm) => {}
        MfdCmd::Ils => {
            state.ils = !state.ils;
            let side = if av.mfds >= 3 { MfdSide::Third } else { MfdSide::Left };
            if state.ils {
                let format = av.format(side);
                av.f117.as_mut().unwrap().before_ils = Some(format);
                av.show(Format::Hsi);
            } else if let Some(f) = ir.before_ils.take() {
                av.select(side, f);
            }
        }
        _ => return false,
    }
    true
}

impl Command {
    pub(crate) fn action(self) -> crate::input::Action {
        use crate::input::Action;
        match self {
            Self::Sensor(_) => Action::Flir,
            Self::Lock => Action::LockCursor,
            Self::Preset(Preset::Horizon) => Action::CamAhead,
            Self::Preset(Preset::Snowplow) => Action::ClearTarget,
            Self::SlewMode => Action::Maps,
        }
    }
    pub(crate) fn tooltip(self) -> String {
        use stealth_i18n::t;
        match self {
            Self::Sensor(sensor) => format!("{}: {}", sensor.label(), t!("tip-cmd-tgp")),
            Self::Lock => t!("tip-lock-cursor").into(),
            Self::Preset(Preset::Horizon) => t!("tip-cmd-cam-ahead").into(),
            Self::Preset(Preset::Snowplow) => t!("tip-cmd-tgp-sp").into(),
            Self::SlewMode => t!("tip-cmd-tgp").into(),
        }
    }
}

/// The bay camera store is a fictional SIGINT receiver on this airframe.
pub fn weapon_info(aircraft: AircraftKind, weapon: usize) -> Option<(&'static str, &'static str)> {
    (aircraft == AircraftKind::F117 && weapon == 16).then_some(("SIGINT POD", "weapon-role-sigint"))
}
pub fn employment(aircraft: AircraftKind, weapon: usize) -> Option<&'static [&'static str]> {
    use stealth_i18n::t_lines;
    (aircraft == AircraftKind::F117 && weapon == 16).then(|| t_lines!("employment-sigint"))
}
pub fn store_name(av: &AvionicsState, spec: i16, short: bool) -> Option<&'static str> {
    (av.irads() && spec == -1).then_some(if short { "SIGINT" } else { "SIGINT POD" })
}

#[cfg(test)]
mod tests;
