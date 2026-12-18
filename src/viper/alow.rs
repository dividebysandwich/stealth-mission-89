//! The F-16's altitude advisories (the DED's ALOW page): descending through the radar altitude
//! floor (CARA ALOW) or the barometric one (MSL FLOOR) flashes AL in the HUD under the radar
//! altitude and calls "altitude" until WARN RESET, or until the aircraft is back above the
//! floor. Each floor arms again once the aircraft is 100 ft over it.

use super::icp::Icp;
use crate::aircraft::AircraftKind;
use crate::flight::{Aircraft, Player};
use bevy::prelude::*;

/// Feet over a floor that arm its advisory again.
const REARM_FT: f32 = 100.0;
/// The radar altimeter's reach (ft): above it there is no radar altitude.
const RADAR_ALT_REACH: f32 = 50_000.0;

/// Which floors are armed (the aircraft has been over them since they last warned), the WARN
/// RESETs seen.
#[derive(Default)]
pub(super) struct Armed {
    cara: bool,
    msl: bool,
    resets: u32,
}

/// Arms, trips and clears the advisories.
#[allow(clippy::too_many_arguments)]
pub(super) fn monitor(
    settings: Res<crate::settings::Settings>,
    icp: Res<Icp>,
    player: Query<&Aircraft, With<Player>>,
    mut hud: ResMut<crate::hud::HudState>,
    mut msg: ResMut<crate::hud::HudMessages>,
    tts: Option<ResMut<crate::tts::Tts>>,
    mut armed: Local<Armed>,
) {
    let f16 = settings.aircraft == AircraftKind::F16;
    let shown = f16.then_some(icp.cara_ft);
    if hud.alow != shown {
        hud.alow = shown;
    }
    let Some(a) = player.single().ok().filter(|_| f16) else {
        if hud.alow_warn {
            hud.alow_warn = false;
        }
        return;
    };
    let (trip, clear) = check(&mut armed, &icp, a);
    if armed.resets != icp.warn_resets {
        armed.resets = icp.warn_resets;
        hud.alow_warn = false;
    }
    if clear && hud.alow_warn {
        hud.alow_warn = false;
    }
    if trip {
        hud.alow_warn = true;
        msg.show("ALTITUDE");
        if let Some(mut tts) = tts {
            crate::atc::speak_aircrew(&mut tts, &settings, "VMS", "Altitude. Altitude.");
        }
    }
}

/// Whether a floor was just descended through (`.0`), and whether the aircraft is clear over
/// both again (`.1`).
fn check(armed: &mut Armed, icp: &Icp, a: &Aircraft) -> (bool, bool) {
    let agl = (a.altitude - a.ground_altitude).max(0.0);
    let radar = !a.on_ground && agl < RADAR_ALT_REACH && icp.power.radalt();
    let mut trip = false;
    let cara = icp.cara_ft as f32;
    if icp.cara_ft > 0 && radar {
        if agl > cara + REARM_FT {
            armed.cara = true;
        } else if armed.cara && agl < cara {
            armed.cara = false;
            trip = true;
        }
    }
    let floor = icp.msl_floor_ft as f32;
    if icp.msl_floor_ft > 0 && !a.on_ground {
        if a.altitude > floor + REARM_FT {
            armed.msl = true;
        } else if armed.msl && a.altitude < floor {
            armed.msl = false;
            trip = true;
        }
    }
    let clear = (icp.cara_ft == 0 || agl > cara + REARM_FT)
        && (icp.msl_floor_ft == 0 || a.altitude > floor + REARM_FT);
    (trip, clear)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(alt: f32, ground: f32) -> Aircraft {
        let mut a = Aircraft::new_on_runway(5000.0);
        a.on_ground = false;
        a.altitude = alt;
        a.ground_altitude = ground;
        a
    }

    /// Descending through the radar altitude floor warns once; it arms again 100 ft over it.
    #[test]
    fn floors_warn_once_on_the_way_down() {
        let icp = Icp { cara_ft: 300, msl_floor_ft: 5000, ..Default::default() };
        let mut armed = Armed::default();
        // Starting low: not armed, no warning.
        assert_eq!(check(&mut armed, &icp, &at(1200.0, 1000.0)), (false, false));
        assert!(!check(&mut armed, &icp, &at(5600.0, 1000.0)).0);
        // Through the barometric floor.
        assert_eq!(check(&mut armed, &icp, &at(4900.0, 1000.0)), (true, false));
        assert!(!check(&mut armed, &icp, &at(4800.0, 1000.0)).0);
        // Through the radar altitude floor.
        assert!(check(&mut armed, &icp, &at(1250.0, 1000.0)).0);
        assert!(!check(&mut armed, &icp, &at(1200.0, 1000.0)).0);
        // Back over both: clear, armed again.
        assert_eq!(check(&mut armed, &icp, &at(5200.0, 1000.0)), (false, true));
        assert!(check(&mut armed, &icp, &at(4990.0, 1000.0)).0);
        // Floors at 0 never warn.
        let off = Icp { cara_ft: 0, msl_floor_ft: 0, ..Default::default() };
        let mut armed = Armed::default();
        check(&mut armed, &off, &at(9000.0, 0.0));
        assert_eq!(check(&mut armed, &off, &at(10.0, 0.0)), (false, true));
    }
}
