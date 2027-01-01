//! The era selector: a single mission or campaign in the Vietnam era, the Cold War or today
//! (`stealth_mission::eras`). The era picks the theaters that suit it, the enemy's aircraft and
//! air defences of the time, and (unless the players may fly any) the aircraft and stores
//! offered.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use bevy_egui::egui;
use stealth_i18n::{t, t_lines};
use stealth_mission::{Era, GameData, Years};

use crate::aircraft::AircraftKind;

/// Per theater: the periods it is flown in and their first missions' dates.
static THEATERS: OnceLock<Vec<Vec<(Era, (u8, u8, u16))>>> = OnceLock::new();

/// Keeps the theaters' eras of the loaded mission data (`MissionData::load`).
pub fn remember(data: &GameData) {
    let _ = THEATERS.set(
        data.theaters
            .iter()
            .map(|t| t.periods().into_iter().map(|e| (e, t.date_for(e))).collect())
            .collect(),
    );
}

/// Theater `theater` (`THEATERS` index) is flown in `era` (any theater in the theater's own,
/// [`Era::Native`]; every one before the mission data is loaded).
pub fn offers(theater: usize, era: Era) -> bool {
    era.is_native()
        || THEATERS
            .get()
            .is_none_or(|t| t.get(theater).is_some_and(|p| p.iter().any(|e| e.0 == era)))
}

/// The year of a theater's first mission in `era`.
pub fn year(theater: usize, era: Era) -> Option<u16> {
    let t = THEATERS.get()?.get(theater)?;
    if era.is_native() {
        return None;
    }
    t.iter().find(|e| e.0 == era).map(|e| e.1.2)
}

/// A first theater flown in `era`, in the menus' order.
pub fn first_theater(era: Era) -> usize {
    crate::menu::THEATER_ORDER.into_iter().find(|&i| offers(i, era)).unwrap_or(3)
}

/// The era's name.
pub fn name(era: Era) -> &'static str {
    stealth_i18n::tr(&format!("era-{}", era.code().replace('_', "-")))
}

fn facts(era: Era) -> &'static [&'static str] {
    stealth_i18n::tr_lines(&format!("era-{}.facts", era.code().replace('_', "-")))
}

/// Years an aircraft (its family) is in service.
pub fn aircraft_years(k: AircraftKind) -> Years {
    match k {
        // The M1151's first ones reached the units in 2006 (no campaign airframe of its own).
        AircraftKind::Humvee => Years::since(2006),
        _ => crate::campaign::airframe_of(k).years(),
    }
}

/// The players fly aircraft `k` in `era` (any one with `any`).
pub fn flies(era: Era, any: bool, k: AircraftKind) -> bool {
    any || era.allows(aircraft_years(k))
}

/// Years a player's store (weapon type, `loadout::WEAPONS`) is in service (its family: the
/// first Sidewinders, Sparrows and Paveways).
pub fn weapon_years(w: u8) -> Years {
    const ANY: Years = Years::ANY;
    const YEARS: [Years; 47] = [
        Years::since(1956),         // AIM-9
        Years::since(1991),         // AIM-120
        Years::since(1985),         // HARM
        Years::since(1972),         // Penguin
        Years::since(1977),         // Harpoon
        Years::since(1972),         // Maverick
        Years::since(1968),         // Paveway
        Years::since(1968),         // Rockeye
        Years::since(1977),         // Durandal
        Years::since(1955),         // Mk 82
        Years::since(1964),         // Snakeye
        Years::since(1968),         // Rockeye II
        Years::since(1960),         // Fireye
        Years::since(1970),         // CBU-72
        Years::since(1960),         // Mk 35
        Years::since(1975),         // mines
        ANY,                        // camera
        ANY,                        // fuel tank
        ANY,                        // special cargo
        ANY,                        // cannon
        Years::since(1984),         // Hellfire
        Years::since(1981),         // Stinger
        ANY,                        // gun pod
        Years::since(1997),         // CBU-105
        Years::since(2004),         // Mk 54
        Years::since(2000),         // SLAM-ER
        Years::since(1999),         // JSOW
        Years::since(2009),         // MALD
        ANY,                        // paratroopers
        Years::since(1972),         // ALQ-99
        Years::between(1985, 1999), // JP233
        Years::since(1960),         // Hydra 70
        Years::since(2012),         // APKWS
        Years::since(1955),         // Mk 83
        Years::since(1955),         // Mk 84
        Years::between(1965, 1992), // Shrike
        Years::since(1957),         // Zuni
        Years::since(1986),         // Sidearm
        Years::since(1974),         // Phoenix
        Years::since(1958),         // Sparrow
        Years::since(2024),         // AIM-174B
        Years::since(1990),         // ALARM
        Years::since(2001),         // MICA IR
        Years::since(2001),         // MICA EM
        Years::since(2008),         // AASM Hammer
        Years::since(2016),         // Meteor
        Years::since(1998),         // ASRAAM
    ];
    YEARS.get(w as usize).copied().unwrap_or(ANY)
}

/// Store `w` is carried in `era` (any one with `any`).
pub fn carries(era: Era, any: bool, w: u8) -> bool {
    any || era.allows(weapon_years(w))
}

/// A name that lives as long as the game (the dropdowns take static names).
fn keep(s: String) -> &'static str {
    static KEPT: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut m = KEPT.get_or_init(Default::default).lock().unwrap();
    m.entry(s.clone()).or_insert_with(|| Box::leak(s.into_boxed_str()))
}

/// A theater's name in `era`: with the era's year when that is not the theater's own (in
/// place of the year the name carries, "Persian Gulf (1984)", if any).
pub fn theater_name(theater: usize, era: Era) -> &'static str {
    let name = crate::i18n::theater_name(theater);
    match year(theater, era) {
        Some(y) => keep(with_year(name, y)),
        None => name,
    }
}

/// A theater's name in `era` from its code ("persian_gulf"); the code in capitals if unknown.
pub fn theater_name_of(code: &str, era: Era) -> String {
    match crate::menu::THEATERS.iter().position(|t| t.0.eq_ignore_ascii_case(code)) {
        Some(i) => theater_name(i, era).to_string(),
        None => code.to_ascii_uppercase(),
    }
}

/// `name` with year `y`: in place of a year in brackets at its end (full-width ones too),
/// else after it.
fn with_year(name: &str, y: u16) -> String {
    for (open, close) in [("(", ")"), ("\u{ff08}", "\u{ff09}")] {
        let year_at = |inner: &str| {
            let i = inner.rfind(open)?;
            let digits = &inner[i + open.len()..];
            (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(i)
        };
        if let Some(inner) = name.strip_suffix(close)
            && let Some(i) = year_at(inner)
        {
            return format!("{}{open}{y}{close}", &inner[..i]);
        }
    }
    format!("{name} ({y})")
}

/// The era dropdown; `any_aircraft` (when given) the switch to fly aircraft of any era.
pub fn era_options(ui: &mut egui::Ui, era: &mut Era, any_aircraft: Option<&mut bool>) {
    crate::menu::section(ui, t!("section-era"));
    let options = Era::ALL.into_iter().map(|e| (e, name(e), facts(e)));
    crate::menu::dropdown(ui, "era", era, options);
    if let Some(any) = any_aircraft {
        ui.add_enabled_ui(!era.is_native(), |ui| {
            crate::menu::facts(
                ui.checkbox(any, t!("era-any-aircraft")),
                t_lines!("era-any-aircraft.facts"),
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::with_year;

    #[test]
    fn era_year_replaces_the_names_own() {
        assert_eq!(with_year("Persian Gulf (1984)", 2025), "Persian Gulf (2025)");
        assert_eq!(
            with_year("\u{6ce2}\u{65af}\u{6e7e}\u{ff08}1984\u{ff09}", 1968),
            "\u{6ce2}\u{65af}\u{6e7e}\u{ff08}1968\u{ff09}"
        );
        assert_eq!(with_year("Korea", 1968), "Korea (1968)");
        assert_eq!(with_year("Gulf (North)", 1968), "Gulf (North) (1968)");
    }
}
