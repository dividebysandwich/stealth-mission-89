//! The Rafale's small screens: the touch menu and the fuel readout left of the left lateral
//! display, the standby attitude display right of the right one (the F-35C's standby display,
//! `f35::isfd`: speed and altitude beside the horizon, the heading under it).

use bevy::prelude::*;

use super::Effect;
use super::pages::{BLACK, CYAN, DARK, GREEN, GREY, WHITE};
use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use crate::input::Action;
use crate::mfd::{MfdCmd, MfdParams, MfdSide};

/// The touch menu's canvas (units, texels a unit: a portrait screen, 3 by 4) and the fuel
/// readout's (landscape, 4 by 3).
pub const MENU_CANVAS: (usize, usize, usize) = (75, 100, 2);
pub const FUEL_CANVAS: (usize, usize, usize) = (80, 60, 2);

pub fn menu_units() -> Vec2 {
    Vec2::new(MENU_CANVAS.0 as f32, MENU_CANVAS.1 as f32)
}

/// The touch menu's keys (after the Rafale's): its first page's UPD, COM, IFF / A/A, A/S, EMC
/// / APP, FPL, page 2; its second page's NAV, A/P, NVG / JAM, DCY, MAP / CAUT, TGT, page 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    /// The navigation updated: on to the next steerpoint.
    Upd,
    Com,
    Iff,
    AirToAir,
    AirToSurface,
    /// Emission control: the radar to standby and back.
    Emc,
    /// The approach: the ILS.
    App,
    /// The flight plan: the navigation page on the left display.
    Fpl,
    Nav,
    Autopilot,
    Nvg,
    Jam,
    Decoy,
    Map,
    Caution,
    Target,
    Page(u8),
}

const PAGES: [[MenuKey; 9]; 2] = {
    use MenuKey::*;
    [
        [Upd, Com, Iff, AirToAir, AirToSurface, Emc, App, Fpl, Page(1)],
        [Nav, Autopilot, Nvg, Jam, Decoy, Map, Caution, Target, Page(0)],
    ]
};

impl MenuKey {
    pub fn label(self) -> &'static str {
        use MenuKey::*;
        match self {
            Upd => "UPD",
            Com => "COM",
            Iff => "IFF",
            AirToAir => "A/A",
            AirToSurface => "A/S",
            Emc => "EMC",
            App => "APP",
            Fpl => "FPL",
            Nav => "NAV",
            Autopilot => "A/P",
            Nvg => "NVG",
            Jam => "JAM",
            Decoy => "DCY",
            Map => "MAP",
            Caution => "CAUT",
            Target => "TGT",
            Page(1) => ">2",
            Page(_) => ">1",
        }
    }

    pub fn effect(self) -> Effect {
        use MenuKey::*;
        match self {
            Upd => Effect::Action(Action::NextWaypoint),
            Com => Effect::Action(Action::RadioMenu),
            Iff => Effect::Action(Action::Iff),
            AirToAir => Effect::Action(Action::HudAir),
            AirToSurface => Effect::Action(Action::HudGnd),
            Emc => Effect::Mfd(MfdCmd::RadarStandby),
            App => Effect::Action(Action::Ils),
            Fpl => Effect::Format(MfdSide::Left, crate::avionics::Format::Hsi),
            Nav => Effect::Action(Action::HudNav),
            Autopilot => Effect::Action(Action::Autopilot),
            Nvg => Effect::Action(Action::Nvg),
            Jam => Effect::Action(Action::Ecm),
            Decoy => Effect::Action(Action::Decoy),
            Map => Effect::Action(Action::Maps),
            Caution => Effect::Action(Action::MasterCaution),
            Target => Effect::Action(Action::NearestTarget),
            Page(p) => Effect::MenuPage(p),
        }
    }
}

/// A key's rectangle (min, max): `k` of nine, three to a row.
fn key_rect(k: usize) -> (Vec2, Vec2) {
    let (col, row) = ((k % 3) as f32, (k / 3) as f32);
    let a = Vec2::new(3.0 + col * 24.0, 6.0 + row * 24.0);
    (a, a + Vec2::new(21.0, 20.0))
}

/// The key at a point of the touch menu (units) on page `page`.
pub fn menu_key_at(at: Vec2, page: u8) -> Option<MenuKey> {
    (0..9).find_map(|k| {
        let (a, b) = key_rect(k);
        (at.x >= a.x && at.x <= b.x && at.y >= a.y && at.y <= b.y)
            .then(|| PAGES[page.min(1) as usize][k])
    })
}

fn text(c: &mut Canvas, x: f32, y: f32, s: &str, h: f32, col: u8, align: Align) {
    stroke_text_at(c, x, y, s, h, (h / 7.0).max(1.0), col, align);
}

/// Draws the touch menu: its page's nine keys (green legends on dark keys, the lit ones'
/// legends brighter), the mission's clock under them.
pub fn draw_menu(c: &mut Canvas, p: &MfdParams, page: u8, hud: crate::hud::HudMode) {
    c.clear(BLACK);
    for (k, key) in PAGES[page.min(1) as usize].into_iter().enumerate() {
        let (a, b) = key_rect(k);
        let lit = matches!(
            (key, hud),
            (MenuKey::AirToAir, crate::hud::HudMode::Air)
                | (MenuKey::AirToSurface, crate::hud::HudMode::Gnd)
                | (MenuKey::Nav, crate::hud::HudMode::Nav)
        ) || (key == MenuKey::Emc && p.state.av.radar_standby);
        c.fill_rect(
            a.x as i32,
            a.y as i32,
            (b.x - a.x) as i32,
            (b.y - a.y) as i32,
            if lit { GREEN } else { DARK },
        );
        c.frame(a, b, 1.0, if lit { WHITE } else { GREY });
        let mid = (a + b) / 2.0;
        text(c, mid.x, mid.y, key.label(), 6.0, if lit { BLACK } else { GREEN }, Align::Centre);
    }
    let t = p.clock.start_seconds + p.clock.elapsed.unwrap_or(0.0) * p.clock.rate.max(1.0);
    let (h, m, s) = crate::mfd::hms(t);
    text(c, 4.0, 86.0, "T", 6.0, CYAN, Align::Left);
    text(c, 71.0, 86.0, &format!("{h:02}:{m:02}:{s:02}"), 6.0, WHITE, Align::Right);
}

/// Draws the fuel readout: the fuel inside, the tanks aboard, the fuel flow and the bingo
/// (pounds; amber at the bingo, red under it), after the Rafale's small fuel display.
pub fn draw_fuel(c: &mut Canvas, p: &MfdParams) {
    c.clear(BLACK);
    let Ok((a, _)) = p.aircraft.single() else { return };
    let k = p.constants.as_deref();
    let bingo = k.map_or(2000.0, |k| k.bingo);
    let flow = crate::eng_page::Eng::of(crate::aircraft::AircraftKind::Rafale, a, k).flow;
    let tanks: u32 = p
        .stores
        .stations
        .iter()
        .filter_map(|&(b, n)| {
            b.and_then(|b| p.stores.bays.get(b)).filter(|b| b.fuel_tank).map(|_| n)
        })
        .sum();
    let col = if a.fuel < bingo * 0.8 {
        super::pages::RED
    } else if a.fuel < bingo {
        super::pages::AMBER
    } else {
        GREEN
    };
    let w = FUEL_CANVAS.0 as f32;
    text(c, w / 2.0, 7.0, "FUEL", 7.0, CYAN, Align::Centre);
    let rows = [
        ("INT", format!("{:.0}", a.fuel), col),
        ("TNK", format!("{tanks}"), WHITE),
        ("FF", format!("{:.0}", flow), WHITE),
        ("BGO", format!("{bingo:.0}"), WHITE),
    ];
    for (i, (name, v, col)) in rows.into_iter().enumerate() {
        let y = 19.0 + 11.0 * i as f32;
        text(c, 5.0, y, name, 6.5, GREEN, Align::Left);
        text(c, w - 5.0, y, &v, 6.5, col, Align::Right);
    }
}
