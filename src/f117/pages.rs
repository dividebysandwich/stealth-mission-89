//! The realistic F-117's side-display pages. SMS keeps the shared stores controls;
//! WPN hosts only the selected HARM or SIGINT equipment, and ORD is independent.
use bevy::prelude::*;

use crate::avionics::{AvionicsState, BAND, BLACK, Format, GREY, WHITE};
use crate::canvas::Canvas;
use crate::font::{Align, Fonts, stroke_text_at};
use crate::hud::Stores;
use crate::input::Action;
use crate::mfd::{MfdCmd, MfdParams, MfdSide, MfdState, OsbFn, RightMfd};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Wpn,
    Orders,
}

pub const WPN: Format = Format::F117(Page::Wpn);
pub const ORD: Format = Format::F117(Page::Orders);

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wpn => "WPN",
            Self::Orders => "ORD",
        }
    }
    pub fn action(self) -> Action {
        match self {
            Self::Wpn => Action::Ordnance,
            Self::Orders => Action::MissionOrders,
        }
    }
    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Wpn => "tip-cmd-wpn-page",
            Self::Orders => "tip-cmd-ord-page",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct State {
    selected: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WeaponPage {
    Sigint,
    Harm,
    GroundModeRequired,
    None,
}

/// The selected store comes from the same published inventory SMS uses.
pub fn sync_stores(av: &mut AvionicsState, stores: &Stores) {
    let Some(ir) = &mut av.f117 else { return };
    ir.pages.selected = stores
        .bays
        .get(stores.selected)
        .filter(|b| !stores.gun_selected && b.count > 0)
        .map(|b| b.weapon);
    if av.soi == Some(WPN) && !harm_selected(av) {
        av.soi = Some(Format::Tgp);
    }
}

fn harm_selected(av: &AvionicsState) -> bool {
    av.f117.as_ref().is_some_and(|ir| ir.pages.selected == Some(stealth_sim::HARM_WEAPON))
}

fn weapon_page(state: &MfdState) -> WeaponPage {
    match state.av.f117.as_ref().and_then(|ir| ir.pages.selected) {
        Some(16) if state.ground => WeaponPage::Sigint,
        Some(16) => WeaponPage::GroundModeRequired,
        Some(stealth_sim::HARM_WEAPON) => WeaponPage::Harm,
        _ => WeaponPage::None,
    }
}

pub fn available(av: &AvionicsState) -> impl Iterator<Item = Format> {
    [WPN, ORD].into_iter().filter(move |_| av.irads())
}

pub fn has(av: &AvionicsState, format: Format) -> bool {
    match format {
        Format::F117(_) => av.irads(),
        Format::Harm => !av.irads(),
        _ => true,
    }
}

pub fn row(row: Option<[Format; 5]>) -> [Format; 5] {
    row.filter(|r| !r.contains(&Format::Tgp))
        .map(|r| r.map(|f| if f == Format::Harm { WPN } else { f }))
        .unwrap_or([Format::Hsd, Format::Hsi, Format::Map, Format::Sms, WPN])
}

pub fn soi_capable(av: &AvionicsState, format: Format) -> bool {
    format == WPN && harm_selected(av)
}

/// The WPN emitter display uses the existing HARM cursor, picking and filtering rules.
pub fn cursor_format(av: &AvionicsState, format: Format) -> Format {
    if soi_capable(av, format) { Format::Harm } else { format }
}

/// Preserve F5 for stores and F10 for orders. Neither changes the selected weapon.
pub(super) fn apply(state: &mut MfdState, cmd: MfdCmd) -> bool {
    let page = match cmd {
        MfdCmd::Sms(true) | MfdCmd::RightPage(RightMfd::Ord) => ORD,
        MfdCmd::Sms(false) | MfdCmd::RightPage(RightMfd::Wpn) => Format::Sms,
        _ => return false,
    };
    state.av.sms_ord = false;
    state.av.show(page);
    true
}

/// An outer Some claims the page's buttons, including deliberately empty slots.
pub fn osb(
    side: MfdSide,
    slot: u8,
    state: &MfdState,
) -> Option<Option<(&'static str, OsbFn, bool)>> {
    use OsbFn::{Action as Key, Cmd};
    if !state.av.irads() {
        return None;
    }
    Some(match state.av.format(side) {
        Format::Sms => match slot {
            0 => Some(("WPN", Cmd(MfdCmd::Format(side, WPN)), false)),
            1 => None,
            _ => return None, // Keep SEL, CCIP/CCRP, ripple, spacing and burst altitude.
        },
        Format::F117(Page::Orders) => None,
        Format::F117(Page::Wpn) => match weapon_page(state) {
            WeaponPage::Harm => {
                if slot == 4 {
                    Some(("SOI", Cmd(MfdCmd::Soi(side)), state.av.soi_format() == Some(WPN)))
                } else {
                    crate::avionics::page_osb(side, Format::Harm, slot, state)
                }
            }
            WeaponPage::Sigint => match slot {
                0 => Some((
                    "PWR",
                    Key(Action::FireWeapon),
                    state
                        .av
                        .f117
                        .as_ref()
                        .and_then(|ir| ir.sigint)
                        .is_some_and(|(c, _)| c.status != stealth_sim::sigint::Status::Off),
                )),
                4 => Some(("SMS", Cmd(MfdCmd::Format(side, Format::Sms)), false)),
                _ => None,
            },
            _ => match slot {
                4 => Some(("SMS", Cmd(MfdCmd::Format(side, Format::Sms)), false)),
                _ => None,
            },
        },
        _ => return None,
    })
}

pub fn draw(p: &MfdParams, c: &mut Canvas, format: Format, soi: bool, fonts: &Fonts) -> bool {
    if !p.state.av.irads() {
        return false;
    }
    match format {
        Format::F117(Page::Orders) => {
            let mut page = Canvas::scaled(c.w, c.h - 2 * BAND as usize, c.scale);
            p.draw_ord_hires(&mut page, fonts);
            c.clear(BLACK);
            c.copy_rect(&page, 0, 0, page.w as i32, page.h as i32, 0, BAND);
        }
        Format::F117(Page::Wpn) => match weapon_page(&p.state) {
            WeaponPage::Harm => crate::avionics::draw_harm(p, c, soi),
            WeaponPage::Sigint => {
                let (cue, signal) = p.state.av.f117.as_ref().and_then(|ir| ir.sigint).unwrap_or((
                    stealth_sim::sigint::Cue {
                        status: stealth_sim::sigint::Status::Off,
                        percent: 0,
                    },
                    None,
                ));
                draw_sigint(c, cue, signal, p.time.elapsed_secs_f64());
            }
            kind => {
                c.clear(BLACK);
                text(c, BAND as f32 + 10.0, "WPN", 10.0, WHITE);
                let store = p
                    .stores
                    .bays
                    .get(p.stores.selected)
                    .filter(|b| !p.stores.gun_selected && b.count > 0);
                if let Some(b) = store {
                    text(c, 62.0, &b.name, 8.0, WHITE);
                }
                text(
                    c,
                    93.0,
                    match kind {
                        WeaponPage::GroundModeRequired => "SELECT GND MODE",
                        _ if store.is_none() => "NO STORE SELECTED",
                        _ => "NO WPN FUNCTIONS",
                    },
                    7.0,
                    GREY,
                );
            }
        },
        _ => return false,
    }
    true
}

fn text(c: &mut Canvas, y: f32, text: &str, size: f32, colour: u8) {
    let width = crate::font::stroke_width(text, size).max(1.0);
    let size = size.min(size * (c.w as f32 - 80.0) / width);
    stroke_text_at(c, c.w as f32 / 2.0, y, text, size, 1.0, colour, Align::Centre);
}

fn draw_sigint(c: &mut Canvas, cue: stealth_sim::sigint::Cue, signal: Option<f32>, seconds: f64) {
    c.clear(BLACK);
    text(c, BAND as f32 + 9.0, "SIGINT POD", 10.0, WHITE);
    text(c, 47.0, sigint_status(cue.status), 7.0, WHITE);
    text(c, 65.0, &format!("COLLECTION {}%", cue.percent), 7.0, WHITE);
    let left = 40.0;
    let width = c.w as f32 - 80.0;
    c.frame(Vec2::new(left, 80.0), Vec2::new(left + width, 87.0), 0.6, GREY);
    c.fill_rect(
        left as i32 + 2,
        82,
        ((width - 4.0) * cue.percent.min(100) as f32 / 100.0) as i32,
        3,
        WHITE,
    );
    draw_sigint_signal(c, cue, signal, seconds);
}

/// A scrolling receiver trace on the dedicated weapon page. The range sets its amplitude;
/// deterministic noise only supplies the texture, never a gameplay result.
fn draw_sigint_signal(
    c: &mut Canvas,
    cue: stealth_sim::sigint::Cue,
    signal: Option<f32>,
    seconds: f64,
) {
    let left = 40.0;
    let top = 99.0;
    let width = c.w as f32 - 80.0;
    let height = c.h as f32 - BAND as f32 - top - 7.0;
    c.fill_rect(left as i32, top as i32, width as i32, height as i32, BLACK);
    c.frame(Vec2::new(left, top), Vec2::new(left + width, top + height), 0.6, GREY);
    stroke_text_at(c, left + 4.0, top + 4.0, "SIG", 5.5, 0.8, WHITE, Align::Left);
    stroke_text_at(c, left + width - 4.0, top + 4.0, "THR", 5.0, 0.8, GREY, Align::Right);
    let x = left + 4.0;
    let base = top + height - 4.0;
    let span = height - 18.0;
    let threshold = base - span * 0.5;
    let samples = (width - 8.0) as usize;
    for dx in (0..samples).step_by(5) {
        c.stroke(
            Vec2::new(x + dx as f32, threshold),
            Vec2::new(x + dx as f32 + 2.0, threshold),
            0.7,
            GREY,
        );
    }
    let amplitude = if cue.status == stealth_sim::sigint::Status::Off {
        0.0
    } else {
        signal.map_or(0.08, |s| {
            // Leave a visible gap either side of THR, even just inside/outside range.
            // Noise cannot falsely cross the threshold when collection is out of range.
            if s > 1.0 { (0.60 + (s - 1.0) * 0.30).min(0.94) } else { 0.44 * s.max(0.0) }
        })
    };
    let head = (seconds * 24.0) as u64;
    let mut prev = None;
    for i in 0..=samples {
        let n = head.wrapping_add(i as u64);
        let noise = sigint_noise(n);
        let at = Vec2::new(x + i as f32, base - span * amplitude * noise);
        if let Some(prev) = prev {
            c.stroke(prev, at, 0.8, WHITE);
        }
        prev = Some(at);
    }
}

fn sigint_noise(n: u64) -> f32 {
    // Regular full-height samples keep the amplitude legible at the range boundary.
    if n % 11 == 0 {
        return 1.0;
    }
    let mut hash = (n as u32).wrapping_mul(0x9E37_79B9);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85EB_CA6B);
    hash ^= hash >> 13;
    0.15 + 0.85 * (hash & 0xFFFF) as f32 / 65535.0
}

fn sigint_status(status: stealth_sim::sigint::Status) -> &'static str {
    use stealth_sim::sigint::Status;
    match status {
        Status::Off => "OFF",
        Status::BayClosed => "OPEN BAY",
        Status::TrackRequired => "DLIR TRACK REQUIRED",
        Status::Masked => "MASKED",
        Status::Memory => "MEMORY",
        Status::TargetRequired => "RECON TARGET REQUIRED",
        Status::OutOfRange => "OUT OF RANGE",
        Status::Obscured => "OBSCURED",
        Status::Collecting => "COLLECT",
        Status::Complete => "COMPLETE",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aircraft::AircraftKind;
    use crate::avionics::{HarmFilter, apply, osb};
    use crate::hud::{Bay, HudState};
    use crate::mfd::{MapRaster, MfdCommand, TrackCam, mfd_keys};
    use stealth_sim::sigint::{Cue, Status};

    fn state() -> MfdState {
        let mut s = MfdState { modern: true, ground: true, ..default() };
        s.av.aircraft = AircraftKind::F117;
        s.av.set_mfds(3);
        super::super::configure(&mut s.av, true);
        s
    }

    fn stores(weapon: i32) -> Stores {
        Stores {
            bays: vec![Bay { weapon, count: 1, ..Stores::default().bays[0].clone() }],
            ..default()
        }
    }

    #[test]
    fn pages_are_exclusive_to_the_realistic_modern_f117() {
        for kind in AircraftKind::ALL {
            for modern in [false, true] {
                let mut s = MfdState { modern, ..default() };
                s.av.aircraft = kind;
                let old_harm = s.av.offered(Format::Harm);
                super::super::configure(&mut s.av, modern);
                let active = modern && kind == AircraftKind::F117;
                let offered: Vec<_> = s.av.available().collect();
                for f in [WPN, ORD] {
                    assert_eq!(offered.contains(&f), active, "{kind:?}, modern={modern}");
                    if !active {
                        let before = s.av.formats;
                        s.av.select(MfdSide::Left, f);
                        assert_eq!(s.av.formats, before, "{kind:?}");
                    }
                }
                assert_eq!(s.av.offered(Format::Harm), !active && old_harm, "{kind:?}");
                if !active {
                    s.av.select(MfdSide::Right, Format::Sms);
                    assert_eq!(super::osb(MfdSide::Right, 0, &s), None);
                    apply(&mut s, &mut MapRaster::default(), MfdCmd::Sms(true));
                    assert!(s.av.sms_ord, "legacy SMS ORD still works on {kind:?}");
                }
            }
        }
    }

    #[test]
    fn sms_keeps_its_settings_and_orders_have_their_own_page() {
        let mut s = state();
        let mut raster = MapRaster::default();
        let side = MfdSide::Third;
        s.av.ripple = 3;
        s.av.ripple_spacing = 2;
        s.av.burst = 2;
        s.av.f117.as_mut().unwrap().sigint =
            Some((Cue { status: Status::Collecting, percent: 42 }, Some(1.2)));
        for sfw in [false, true] {
            s.sfw = sfw;
            for slot in [2, 3, 4, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19] {
                assert_eq!(
                    osb(side, slot, &s),
                    crate::avionics::page_osb(side, Format::Sms, slot, &s)
                );
            }
        }
        assert_eq!(osb(side, 1, &s), None, "no ORD submode on SMS");
        let Some(("WPN", OsbFn::Cmd(cmd), _)) = osb(side, 0, &s) else { panic!("SMS WPN button") };
        apply(&mut s, &mut raster, cmd);
        assert_eq!(s.av.format(side), WPN);
        for cmd in [MfdCmd::RightPage(RightMfd::Ord), MfdCmd::Sms(true)] {
            apply(&mut s, &mut raster, cmd);
            assert_eq!(s.av.format(side), ORD);
            assert!(!s.av.sms_ord);
            assert_eq!(osb(side, 0, &s), None);
            apply(&mut s, &mut raster, MfdCmd::RightPage(RightMfd::Wpn));
            assert_eq!(s.av.format(side), Format::Sms);
        }
        assert_eq!(s.av.format(MfdSide::Right), Format::Tgp);
        assert_eq!((s.av.ripple, s.av.ripple_spacing, s.av.burst), (3, 2, 2));
        assert_eq!(s.av.f117.as_ref().unwrap().sigint.unwrap().0.percent, 42);
        assert_eq!(s.av.soi_format(), Some(Format::Tgp));
    }

    /// Exercise the inventory and master-mode publication used in flight, plus F5/F10.
    #[test]
    fn wpn_follows_the_selected_store_and_sigint_requires_ground_mode() {
        use crate::hud::HudMode;
        use crate::input::ActionEvent;
        let mut settings = crate::settings::Settings::from_args();
        settings.aircraft = AircraftKind::F117;
        settings.classic_avionics = false;
        let mut app = App::new();
        app.add_message::<ActionEvent>()
            .add_message::<MfdCommand>()
            .add_message::<crate::hotas::TgpZoomAxis>()
            .init_resource::<MapRaster>()
            .init_resource::<TrackCam>()
            .init_resource::<HudState>()
            .insert_resource(state())
            .insert_resource(stores(16))
            .insert_resource(settings)
            .add_systems(Update, mfd_keys);
        for (weapon, mode, page, power) in [
            (16, HudMode::Gnd, WeaponPage::Sigint, true),
            (16, HudMode::Nav, WeaponPage::GroundModeRequired, false),
            (16, HudMode::Air, WeaponPage::GroundModeRequired, false),
            (stealth_sim::HARM_WEAPON, HudMode::Gnd, WeaponPage::Harm, false),
            (stealth_sim::HARM_WEAPON, HudMode::Nav, WeaponPage::Harm, false),
            (0, HudMode::Gnd, WeaponPage::None, false),
        ] {
            app.insert_resource(stores(weapon));
            app.world_mut().resource_mut::<HudState>().mode = mode;
            app.world_mut().write_message(MfdCommand(MfdCmd::Format(MfdSide::Third, WPN)));
            app.update();
            let s = app.world().resource::<MfdState>();
            assert_eq!(weapon_page(s), page);
            assert_eq!(
                osb(MfdSide::Third, 0, s).is_some_and(|b| b.1 == OsbFn::Action(Action::FireWeapon)),
                power
            );
            assert_eq!(s.av.soi_capable(WPN), page == WeaponPage::Harm);
        }
        for (action, page) in [(Action::MissionOrders, ORD), (Action::Ordnance, Format::Sms)] {
            app.world_mut().write_message(ActionEvent(action));
            app.update();
            let s = app.world().resource::<MfdState>();
            assert_eq!(s.av.format(MfdSide::Third), page);
            assert_eq!(s.av.format(MfdSide::Right), Format::Tgp);
        }
        let mut s = state();
        s.av.select(MfdSide::Third, WPN);
        sync_stores(&mut s.av, &stores(stealth_sim::HARM_WEAPON));
        s.av.soi = Some(WPN);
        sync_stores(&mut s.av, &stores(16));
        assert_eq!(s.av.soi_format(), Some(Format::Tgp));
        for status in [Status::Off, Status::Collecting, Status::Masked, Status::Complete] {
            s.av.f117.as_mut().unwrap().sigint = Some((Cue { status, percent: 42 }, Some(1.2)));
            assert_eq!(osb(MfdSide::Third, 0, &s).map(|b| b.2), Some(status != Status::Off));
        }
        let mut empty = stores(16);
        empty.bays[0].count = 0;
        sync_stores(&mut s.av, &empty);
        assert_eq!(weapon_page(&s), WeaponPage::None);
    }

    /// WPN must feed the real HARM cursor/lock system, including the emitter filter.
    #[test]
    fn harm_wpn_slews_filters_and_designates_with_the_existing_handler() {
        use crate::avionics::{LockRequest, PodDesignate, PodTrack, RadarDesignate, Unlock};
        use crate::input::{ActionEvent, FlightControls};
        use crate::mfd::{ContactRef, Contacts};
        use crate::rwr::{EmitterView, Emitters};
        let mut s = state();
        sync_stores(&mut s.av, &stores(stealth_sim::HARM_WEAPON));
        s.av.select(MfdSide::Third, WPN);
        let Some(("SOI", OsbFn::Cmd(cmd), _)) = osb(MfdSide::Third, 4, &s) else {
            panic!("HARM SOI")
        };
        apply(&mut s, &mut MapRaster::default(), cmd);
        assert_eq!(s.av.soi_format(), Some(WPN));
        let emitter = EmitterView {
            source: stealth_sim::EmitterSource::Site(17),
            east: 0.0,
            north: 500.0,
            alt: 0.0,
            rel_bearing: 0.0,
            range_km: 8.0,
            lock_range_km: 12.0,
            label: "10".into(),
            air: false,
            tracking: true,
            launch: false,
            priority: 1,
            heard: true,
            receiving: true,
        };
        let at = crate::rwr::scope_point(&emitter, Vec2::new(115.5, 90.0), 70.0);
        s.av.harm_cursor = at;
        let mut app = App::new();
        app.add_message::<ActionEvent>()
            .add_message::<LockRequest>()
            .add_message::<PodDesignate>()
            .add_message::<PodTrack>()
            .add_message::<Unlock>()
            .add_message::<RadarDesignate>()
            .init_resource::<Time>()
            .init_resource::<FlightControls>()
            .init_resource::<HudState>()
            .init_resource::<Contacts>()
            .insert_resource(Emitters { list: vec![emitter], ..default() })
            .insert_resource(s)
            .add_systems(Update, crate::avionics::slew_and_lock);
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(0.1));
        for (filter, picks) in [(HarmFilter::All, 1), (HarmFilter::Sam, 1), (HarmFilter::Air, 0)] {
            let s = app.world().resource::<MfdState>();
            assert_eq!(s.av.harm_filter, filter);
            assert_eq!(
                osb(MfdSide::Third, 0, s),
                crate::avionics::page_osb(MfdSide::Third, Format::Harm, 0, s)
            );
            app.world_mut().write_message(ActionEvent(Action::LockCursor));
            app.update();
            let picked: Vec<_> = app
                .world_mut()
                .resource_mut::<Messages<LockRequest>>()
                .drain()
                .map(|r| r.0)
                .collect();
            assert_eq!(picked, vec![ContactRef::Object(17); picks]);
            let mut s = app.world_mut().resource_mut::<MfdState>();
            apply(&mut s, &mut MapRaster::default(), MfdCmd::HarmFilter);
        }
        app.world_mut().resource_mut::<FlightControls>().slew = Vec2::X;
        app.update();
        let s = app.world().resource::<MfdState>();
        assert!(s.av.harm_cursor.x > at.x);
        assert_eq!(s.av.harm_cursor.y, at.y);
        assert_eq!(s.av.format(MfdSide::Right), Format::Tgp);
    }
}
