//! The Rafale's displays, after its cockpit's:
//! - The two lateral displays (`MfdSide::Left` and `Right`): touchscreens. Each shows one page,
//!   the avionics' format of its side, picked by touching its tab: the navigation (the HSI),
//!   the terrain following, the engines, the fuel, the weapons along the bottom; the pod, the
//!   ground map, the air-to-air radar and the threats along the top (`pages`). The weapons
//!   page is the Rafale's own: its stores across, a touch selecting one.
//! - The head-level display (`MfdSide::Third`) under the HUD: the tactical situation (`pages`),
//!   or a lateral display's page sent there by its HLD tab (the pod's picture with it, collimated
//!   alike: `cockpit3d::model`); HLD on the display that got the situation sends it back.
//! - The small screens left of the left display: the touch menu (UPD, COM, IFF, A/A, A/S, EMC,
//!   APP, FPL, a second page and a third with the sensor of interest, the pod's infrared and the
//!   targets) over the autopilot display (touched too); right of the right
//!   display the standby attitude display over the fuel display (`small`).
//!
//! Touches come from the cockpit (a click, a VR fingertip), an MFD panel's own screen or a
//! script as [`RafaleTouch`]es (uv on the screen's picture).

use bevy::prelude::*;

pub mod pages;
pub mod small;

use crate::avionics::Format;
use crate::input::{Action, ActionEvent};
use crate::mfd::{MfdCmd, MfdCommand, MfdSide, MfdState};

pub struct RafalePlugin;

impl Plugin for RafalePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuPage>()
            .add_message::<RafaleTouch>()
            .add_systems(Update, touches.run_if(in_state(crate::settings::AppState::Flight)));
    }
}

/// The touch menu's page shown (0: the first, 1: the second).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MenuPage(pub u8);

/// The Rafale's touchscreens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Left,
    Right,
    Menu,
    /// The autopilot display under the touch menu.
    Autopilot,
}

impl Screen {
    pub fn side(self) -> Option<MfdSide> {
        match self {
            Screen::Left => Some(MfdSide::Left),
            Screen::Right => Some(MfdSide::Right),
            Screen::Menu | Screen::Autopilot => None,
        }
    }
}

/// A touch on one of the Rafale's touchscreens at `uv` (0..1 across, 0..1 down).
#[derive(Message, Debug, Clone, Copy)]
pub struct RafaleTouch {
    pub screen: Screen,
    pub uv: Vec2,
}

/// What a touch on the screens does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// A lateral display's page.
    Format(MfdSide, Format),
    /// A station's weapon (or the gun) selected.
    Select(u8),
    Action(Action),
    Mfd(MfdCmd),
    /// The touch menu's other page.
    MenuPage(u8),
}

/// The effect of a touch (None: nothing there).
pub fn touch(
    t: RafaleTouch,
    av: &crate::avionics::AvionicsState,
    stations: usize,
    menu: u8,
) -> Option<Effect> {
    match t.screen.side() {
        Some(side) => {
            let at = t.uv * pages::LATERAL_UNITS;
            match pages::tab_at(at) {
                Some(pages::Tab::Page(f)) => return Some(Effect::Format(side, f)),
                // The page over to the head-level display (the avionics swap them).
                Some(pages::Tab::Hld) => {
                    return Some(Effect::Format(MfdSide::Third, av.format(side)));
                }
                None => {}
            }
            // (On the page: its units.)
            let at = at - Vec2::new(0.0, pages::page_top());
            if av.format(side) == Format::Sms && !av.sms_ord {
                return pages::station_at(at, stations).map(Effect::Select);
            }
            // Anywhere on the page: it is the sensor of interest (if it can be).
            Some(Effect::Mfd(MfdCmd::Soi(side)))
        }
        None if t.screen == Screen::Autopilot => {
            small::ap_key_at(t.uv * small::ap_units()).map(|k| k.effect())
        }
        None => small::menu_key_at(t.uv * small::menu_units(), menu).and_then(|k| k.effect()),
    }
}

#[allow(clippy::too_many_arguments)]
fn touches(
    mut taps: MessageReader<RafaleTouch>,
    mut menu: ResMut<MenuPage>,
    mfd: Res<MfdState>,
    settings: Res<crate::settings::Settings>,
    mut cmds: MessageWriter<MfdCommand>,
    mut actions: MessageWriter<ActionEvent>,
    mut select: MessageWriter<crate::combat::SelectStation>,
    (mut hud, stores): (ResMut<crate::hud::HudState>, Res<crate::hud::Stores>),
) {
    if settings.aircraft != crate::aircraft::AircraftKind::Rafale {
        taps.clear();
        return;
    }
    for &t in taps.read() {
        let Some(e) = touch(t, &mfd.av, stores.stations.len(), menu.0) else { continue };
        match e {
            Effect::Format(side, f) => {
                cmds.write(MfdCommand(MfdCmd::Format(side, f)));
            }
            Effect::Select(station) => {
                // The HUD to the weapon's mode (the gun's: A-A from NAV), as the F-35C's
                // touch does.
                use crate::hud::HudMode;
                let mode = if station == stealth_sim::SELECT_GUN {
                    (hud.mode == HudMode::Nav).then_some(HudMode::Air)
                } else {
                    stores
                        .stations
                        .get(station as usize)
                        .and_then(|&(bay, _)| stores.bays.get(bay?))
                        .map(|b| if b.air_to_air { HudMode::Air } else { HudMode::Gnd })
                };
                if let Some(m) = mode.filter(|&m| m != hud.mode) {
                    hud.mode = m;
                }
                select.write(crate::combat::SelectStation(station));
            }
            Effect::Action(a) => {
                actions.write(ActionEvent(a));
            }
            Effect::Mfd(c) => {
                cmds.write(MfdCommand(c));
            }
            Effect::MenuPage(p) => menu.0 = p,
        }
    }
}

/// Test aid: with `SM89_RAFALE_PNG=<dir>` each Rafale screen's picture is written there as
/// `rafale_<screen>.png` (palette colours, about once a second).
pub fn dump_png(c: &crate::canvas::Canvas, palette: &crate::palette::Palette, screen: &str) {
    use std::sync::Mutex;
    static LAST: Mutex<Vec<(String, std::time::Instant)>> = Mutex::new(Vec::new());
    let Ok(dir) = std::env::var("SM89_RAFALE_PNG") else { return };
    let Ok(mut last) = LAST.lock() else { return };
    let now = std::time::Instant::now();
    match last.iter_mut().find(|l| l.0 == screen) {
        Some(l) if now.duration_since(l.1).as_secs_f32() < 1.0 => return,
        Some(l) => l.1 = now,
        None => last.push((screen.to_string(), now)),
    }
    let colour = |i: u8| {
        let c = palette.color(i).to_srgba();
        [(c.red * 255.0) as u8, (c.green * 255.0) as u8, (c.blue * 255.0) as u8]
    };
    let px: Vec<u8> = c.px.iter().flat_map(|&i| colour(i)).collect();
    if let Some(img) = image::RgbImage::from_raw(c.pw() as u32, c.ph() as u32, px) {
        let _ = img.save(format!("{dir}/rafale_{}.png", screen.to_lowercase()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tap(screen: Screen, u: f32, v: f32) -> RafaleTouch {
        RafaleTouch { screen, uv: Vec2::new(u, v) }
    }

    /// The tutorial's arrow on the touchscreens: a menu key's spot does its effect, from any
    /// page within the pages' count of taps (its page key's spot, then its own); a tab's spot
    /// brings its page up; the autopilot display's engage key engages it.
    #[test]
    fn the_tutorial_spots_do_their_effects() {
        let mut av = crate::avionics::AvionicsState::default();
        av.aircraft = crate::aircraft::AircraftKind::Rafale;
        av.rafale_start();
        let wanted = [
            Effect::Action(Action::NextWaypoint),
            Effect::Action(Action::HudNav),
            Effect::Action(Action::Decoy),
            Effect::Action(Action::SelectWeapon),
            Effect::Mfd(MfdCmd::Flir),
        ];
        for effect in wanted {
            for start in 0..3u8 {
                let mut page = start;
                let done = (0..3).any(|_| {
                    let at =
                        small::menu_key_for(effect, page).expect("a key") / small::menu_units();
                    match touch(tap(Screen::Menu, at.x, at.y), &av, 11, page) {
                        Some(Effect::MenuPage(p)) => {
                            page = p;
                            false
                        }
                        e => e == Some(effect),
                    }
                });
                assert!(done, "{effect:?} from page {start}");
            }
        }
        assert_eq!(small::menu_key_for(Effect::Action(Action::Chaff), 0), None);
        for f in [Format::Sms, Format::Hsi, Format::Tgp] {
            let at = pages::tab_centre(f).expect("a tab") / pages::LATERAL_UNITS;
            assert_eq!(
                touch(tap(Screen::Left, at.x, at.y), &av, 11, 0),
                Some(Effect::Format(MfdSide::Left, f))
            );
        }
        let at = small::ap_engage_key() / small::ap_units();
        assert_eq!(
            touch(tap(Screen::Autopilot, at.x, at.y), &av, 11, 0),
            Some(Effect::Action(Action::Autopilot))
        );
    }

    /// The lateral displays' tabs bring up their pages, HLD sends the page to the head-level
    /// display; on the weapons page a touch on a store selects its station, one on the gun's
    /// box the gun, elsewhere a touch makes the page the sensor of interest.
    #[test]
    fn lateral_tabs_and_stations() {
        let mut av = crate::avionics::AvionicsState::default();
        av.aircraft = crate::aircraft::AircraftKind::Rafale;
        av.rafale_start();
        // The bottom row's last tab: WPNS; the top row's first: TGP.
        assert_eq!(
            touch(tap(Screen::Left, 0.95, 0.97), &av, 11, 0),
            Some(Effect::Format(MfdSide::Left, Format::Sms))
        );
        assert_eq!(
            touch(tap(Screen::Right, 0.05, 0.03), &av, 11, 0),
            Some(Effect::Format(MfdSide::Right, Format::Tgp))
        );
        // The top row's last tab: HLD, the page over to the head-level display.
        assert_eq!(
            touch(tap(Screen::Right, 0.95, 0.03), &av, 11, 0),
            Some(Effect::Format(MfdSide::Third, av.format(MfdSide::Right)))
        );
        // A store: on the weapons page it selects its station (the centre line's, a
        // wingtip's); on another page a touch makes the page the sensor of interest.
        // (A page point's place on the display.)
        let on_display = |p: Vec2| (p + Vec2::new(0.0, pages::page_top())) / pages::LATERAL_UNITS;
        let at = |i: usize| on_display(pages::store_at(i).unwrap());
        let (centre, tip) = (at(5), at(0));
        assert_eq!(
            touch(tap(Screen::Left, centre.x, centre.y), &av, 11, 0),
            Some(Effect::Mfd(MfdCmd::Soi(MfdSide::Left)))
        );
        av.formats[0] = Format::Sms;
        assert_eq!(
            touch(tap(Screen::Left, centre.x, centre.y), &av, 11, 0),
            Some(Effect::Select(5))
        );
        assert_eq!(touch(tap(Screen::Left, tip.x, tip.y), &av, 11, 0), Some(Effect::Select(0)));
        let gun = on_display(Vec2::new(165.0, 48.0));
        assert_eq!(
            touch(tap(Screen::Left, gun.x, gun.y), &av, 11, 0),
            Some(Effect::Select(stealth_sim::SELECT_GUN))
        );
    }

    /// The pages at the start stay up in NAV (the situation is on the head-level display); the
    /// weapons tab swaps the left display's page with the one showing it.
    #[test]
    fn start_pages() {
        use crate::hud::HudMode;
        let mut av = crate::avionics::AvionicsState::default();
        av.aircraft = crate::aircraft::AircraftKind::Rafale;
        av.set_mfds(4);
        av.rafale_start();
        assert!(!av.set_master(HudMode::Nav));
        assert_eq!(av.format(MfdSide::Third), Format::Hsd);
        av.select(MfdSide::Left, Format::Sms);
        assert_eq!(
            (av.format(MfdSide::Left), av.format(MfdSide::Third)),
            (Format::Sms, Format::Hsd)
        );
        // HLD on the right display (the pod): the pod's page up on the head-level display, the
        // situation on the right one; HLD there again swaps them back.
        av.select(MfdSide::Right, Format::Tgp);
        let Some(Effect::Format(side, f)) = touch(tap(Screen::Right, 0.95, 0.03), &av, 11, 0)
        else {
            panic!("HLD");
        };
        av.select(side, f);
        assert_eq!(
            (av.format(MfdSide::Right), av.format(MfdSide::Third)),
            (Format::Hsd, Format::Tgp)
        );
        let Some(Effect::Format(side, f)) = touch(tap(Screen::Right, 0.95, 0.03), &av, 11, 0)
        else {
            panic!("HLD");
        };
        av.select(side, f);
        assert_eq!(
            (av.format(MfdSide::Right), av.format(MfdSide::Third)),
            (Format::Tgp, Format::Hsd)
        );
    }

    /// The touch menu's keys: A/A on its first page, its page key over to the second.
    #[test]
    fn menu_keys() {
        let av = crate::avionics::AvionicsState::default();
        let at = |k: usize| {
            let (col, row) = ((k % 3) as f32, (k / 3) as f32);
            (Vec2::new(12.5 + col * 25.0, 12.5 + row * 25.0) / small::menu_units()).into()
        };
        let key = |k: usize, page: u8| {
            let uv: Vec2 = at(k);
            touch(tap(Screen::Menu, uv.x, uv.y), &av, 11, page)
        };
        assert_eq!(key(3, 0), Some(Effect::Action(Action::HudAir)));
        assert_eq!(key(5, 0), Some(Effect::Mfd(MfdCmd::RadarStandby)));
        assert_eq!(key(8, 0), Some(Effect::MenuPage(1)));
        assert_eq!(key(8, 1), Some(Effect::MenuPage(2)));
        assert_eq!(key(8, 2), Some(Effect::MenuPage(0)));
        // The third page: the sensor of interest, the pod's infrared, the targets.
        assert_eq!(key(0, 2), Some(Effect::Mfd(MfdCmd::SwapSoi)));
        assert_eq!(key(1, 2), Some(Effect::Mfd(MfdCmd::Flir)));
        assert_eq!(key(3, 2), Some(Effect::Action(Action::SelectTarget)));
        assert_eq!(key(7, 2), None);
        assert_eq!(key(1, 1), Some(Effect::Action(Action::Autopilot)));
    }

    /// The autopilot display's keys engage the autopilot; its table under them is not touched.
    #[test]
    fn autopilot_keys() {
        let av = crate::avionics::AvionicsState::default();
        let ap = |x: f32, y: f32| {
            let uv = Vec2::new(x, y) / small::ap_units();
            touch(tap(Screen::Autopilot, uv.x, uv.y), &av, 11, 0)
        };
        assert_eq!(ap(14.0, 15.0), Some(Effect::Action(Action::Autopilot)));
        assert_eq!(ap(66.0, 15.0), Some(Effect::Action(Action::Autopilot)));
        assert_eq!(ap(40.0, 50.0), None);
    }
}
