//! The bindings dialog's MFD PANELS page: for each of the player's MFD panels (MFD1..MFD4,
//! numbered by where they are mounted: `cockpit3d::physical`) its screen (a monitor of its own,
//! `mfd_windows`) and its bezel buttons. ASSIGN PANEL binds a panel's buttons 1 to 20 at once
//! from any button pressed on it; a bezel button of the drawing binds a key or another joystick
//! button to that one (right click clears it). While the page is open each panel's screen shows
//! its number (`mfd_windows::ShowNumbers`).

use std::ops::RangeInclusive;

use stealth_i18n::t;

use bevy::prelude::*;
use bevy_egui::egui;

use super::{Binding, Capture, Found, InputDialog, binding_label};
use crate::cockpit3d::physical::SLOTS;
use crate::hotas::{ButtonTarget, Hotas, InputConfig, Source};
use crate::hotas_profiles::{In, PLATFORM};
use crate::menu::{AMBER, DIM, GREEN, big_button, icon, icon_text};
use crate::mfd_windows::{MfdDisplays, OFFSET_RANGE, PanelScreens, SCALE_RANGE, monitor_name};

/// A panel's bezel buttons.
const OSBS: u8 = 20;

/// The bezel drawing's button size and gap (points).
const CELL: egui::Vec2 = egui::vec2(58.0, 34.0);
const GAP: f32 = 6.0;

/// Where each panel is in a cockpit (the panels' numbering).
const WHERE: [&str; SLOTS] = [
    "input-panel-left",
    "input-panel-right",
    "input-panel-centre",
    "input-panel-fourth",
    "input-panel-large",
];
/// The large display's panel (MFD5): a touchscreen, no bezel buttons.
const LARGE: usize = 4;

/// The short text of a bezel button's binding: "B7" (a joystick's button 7), a key's label.
fn short(config: &InputConfig, target: ButtonTarget) -> Option<(String, String)> {
    if let Some(m) = config.button(target) {
        let short = match PLATFORM.and_then(|p| p.number(m.source)) {
            Some(n) => format!("B{n}"),
            None => m.source.label(),
        };
        let short = if m.shifted { format!("DX+{short}") } else { short };
        return Some((short, binding_label(&m.device, &m.label())));
    }
    config.keys.iter().find(|m| m.target == target).map(|m| {
        let key = crate::input::key_label(m.mods, m.key);
        (key.clone(), key)
    })
}

/// Removes a bezel button's bindings (its keys and joystick button).
fn clear(config: &mut InputConfig, target: ButtonTarget) {
    config.buttons.retain(|m| m.target != target);
    config.keys.retain(|m| m.target != target);
}

/// ASSIGN PANEL: waiting for a button of the panel `k`.
pub(super) fn start_assign(dialog: &mut InputDialog, hotas: &Hotas, k: usize) {
    dialog.capture = None;
    dialog.jump = None;
    dialog.status = Some(t!("input-panel-press", n = k + 1).to_string());
    let what = Binding::Button(ButtonTarget::Osb(k as u8, 1));
    dialog.assign = Some((k, Capture::new(what, hotas.devices())));
}

/// The button an ASSIGN PANEL capture found: the device's buttons 1 to 20 become the panel's
/// bezel buttons 1 to 20 (numbered clockwise from the top left one, as Thrustmaster's panels
/// number them), a known panel's own buttons in its order (`hotas_profiles::panel_buttons`).
pub(super) fn assign(
    dialog: &mut InputDialog,
    config: &mut InputConfig,
    hotas: &Hotas,
    k: usize,
    device: &str,
    found: Found,
) {
    let Found::Button(Source::Button(_)) = found else { return };
    let Some(platform) = PLATFORM else { return };
    let usb_id = hotas.devices().into_iter().find(|d| d.key == device).and_then(|d| d.usb_id());
    let buttons = crate::hotas_profiles::panel_buttons(usb_id);
    let before = config.clone();
    for (n, &b) in (1..=OSBS).zip(&buttons) {
        if let Some(source) = platform.source(In::B(b)) {
            config.bind_button(ButtonTarget::Osb(k as u8, n), device.to_string(), source);
        }
    }
    info!("input binding: MFD{} <- {device}: buttons 1-{OSBS}", k + 1);
    dialog.undo = Some((before, config.clone()));
    dialog.status = Some(t!("input-panel-assigned", n = k + 1, device = device).to_string());
}

/// The page (in the dialog's scrolling body); `start` takes a bezel button's binding capture.
pub(super) fn page(
    ui: &mut egui::Ui,
    dialog: &mut InputDialog,
    config: &mut InputConfig,
    hotas: &Hotas,
    screens: &mut PanelScreens,
    start: &mut Option<Binding>,
) {
    ui.label(egui::RichText::new(t!("input-panels-help")).color(DIM));
    ui.label(egui::RichText::new(t!("input-panels-single")).color(DIM));
    match &dialog.status {
        Some(text) => ui.colored_label(AMBER, text),
        None => ui.label(egui::RichText::new(t!("input-panel-buttons-help")).color(DIM)),
    };
    icp_section(ui, dialog, config, hotas);
    // Each panel's screen shows its number while the page is open.
    if let Some(numbers) = screens.numbers.as_deref_mut() {
        numbers.0 = true;
    }
    if screens.displays.is_none() {
        ui.colored_label(AMBER, t!("input-panel-no-screens"));
    }
    let mut monitors: Vec<(String, String)> = screens
        .monitors
        .iter()
        .map(|m| {
            let name = monitor_name(m);
            let p = m.physical_position;
            let text =
                format!("{name}  {}x{}  @ {},{}", m.physical_width, m.physical_height, p.x, p.y);
            (name, text)
        })
        .collect();
    monitors.sort();
    let mut changed = false;
    for k in 0..SLOTS {
        ui.separator();
        // The bezel drawn on the left, the panel's choices right of it.
        ui.horizontal_top(|ui| {
            if k != LARGE {
                bezel(ui, dialog, config, k, start);
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("MFD{}", k + 1)).color(GREEN).size(18.0));
                    ui.label(egui::RichText::new(t!(WHERE[k])).color(DIM));
                });
                if let Some(displays) = screens.displays.as_deref_mut() {
                    changed |= screen_row(ui, displays, &monitors, k);
                }
                if k == LARGE {
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    let assigning = dialog.assign.as_ref().is_some_and(|(a, _)| *a == k);
                    let mut button = big_button(t!("input-panel-assign"))
                        .icon(icon::KEYS)
                        .min_size(egui::vec2(150.0, 36.0));
                    if assigning {
                        button = button.fill(AMBER.gamma_multiply(0.35));
                    }
                    if ui.add(button).on_hover_text(t!("input-panel-assign.facts")).clicked() {
                        if assigning {
                            dialog.assign = None;
                            dialog.status = None;
                        } else {
                            start_assign(dialog, hotas, k);
                        }
                    }
                    let clear_all = big_button(t!("fm-key-clear"))
                        .icon(icon::CLEAR)
                        .min_size(egui::vec2(120.0, 36.0));
                    if ui.add(clear_all).clicked() {
                        let before = config.clone();
                        for n in 1..=OSBS {
                            clear(config, ButtonTarget::Osb(k as u8, n));
                        }
                        dialog.undo = Some((before, config.clone()));
                    }
                    // The device most of its buttons are on.
                    let mut devices: Vec<&str> = (1..=OSBS)
                        .filter_map(|n| config.button(ButtonTarget::Osb(k as u8, n)))
                        .map(|m| m.device.as_str())
                        .collect();
                    devices.sort();
                    let bound = devices.len();
                    devices.dedup();
                    let text = match devices.as_slice() {
                        [] => t!("input-panel-unbound").to_string(),
                        [d] => format!("{d}: {bound}/{OSBS}"),
                        _ => format!("{bound}/{OSBS}"),
                    };
                    ui.label(egui::RichText::new(text).color(if bound > 0 { GREEN } else { DIM }));
                });
            });
        });
    }
    if changed && let Some(d) = screens.displays.as_deref() {
        d.save();
    }
}

/// The screen choices of panel `k`: its monitor, turn, fill and brightness.
fn screen_row(
    ui: &mut egui::Ui,
    displays: &mut MfdDisplays,
    monitors: &[(String, String)],
    k: usize,
) -> bool {
    let mut changed = false;
    let d = &mut displays.slots[k];
    ui.horizontal(|ui| {
        ui.label(t!("input-panel-screen"));
        let none = t!("input-panel-no-screen").to_string();
        let shown = match &d.monitor {
            None => none.clone(),
            Some(name) => monitors
                .iter()
                .find(|(n, _)| n == name)
                .map_or_else(|| format!("{name} ({})", t!("input-panel-missing")), |m| m.1.clone()),
        };
        egui::ComboBox::from_id_salt(("mfd_panel_monitor", k))
            .selected_text(shown)
            .width(260.0)
            .show_ui(ui, |ui| {
                changed |= ui.selectable_value(&mut d.monitor, None, none).changed();
                for (name, text) in monitors {
                    changed |=
                        ui.selectable_value(&mut d.monitor, Some(name.clone()), text).changed();
                }
            });
        ui.label(t!("input-panel-turn"));
        egui::ComboBox::from_id_salt(("mfd_panel_turn", k))
            .selected_text(format!("{}°", d.rotation))
            .width(60.0)
            .show_ui(ui, |ui| {
                for r in [0, 90, 180, 270] {
                    changed |= ui.selectable_value(&mut d.rotation, r, format!("{r}°")).changed();
                }
            })
            .response
            .on_hover_text(t!("input-panel-turn.facts"));
    });
    ui.horizontal(|ui| {
        changed |= ui.checkbox(&mut d.stretch, t!("input-panel-stretch")).changed();
        ui.add_space(12.0);
        ui.label(t!("input-panel-brightness"));
        let mut percent = d.brightness * 100.0;
        let slider = egui::Slider::new(&mut percent, 10.0..=100.0)
            .step_by(5.0)
            .fixed_decimals(0)
            .suffix("%");
        if ui.add(slider).changed() {
            d.brightness = percent / 100.0;
            changed = true;
        }
    });
    // Fitting the picture to the part of the screen a panel's cover leaves visible.
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = 90.0;
        let mut percent = |ui: &mut egui::Ui, v: &mut f32, range: RangeInclusive<f32>, id| {
            ui.label(t!(id));
            let mut p = *v * 100.0;
            let range = range.start() * 100.0..=range.end() * 100.0;
            let slider =
                egui::Slider::new(&mut p, range).step_by(1.0).fixed_decimals(0).suffix("%");
            if ui.add(slider).on_hover_text(t!("input-panel-fit.facts")).changed() {
                *v = p / 100.0;
                changed = true;
            }
        };
        percent(ui, &mut d.offset[0], OFFSET_RANGE, "input-panel-offset-x");
        percent(ui, &mut d.offset[1], OFFSET_RANGE, "input-panel-offset-y");
        percent(ui, &mut d.scale, SCALE_RANGE, "input-panel-scale");
        let moved = d.offset != [0.0, 0.0] || d.scale != 1.0;
        if ui
            .add_enabled(moved, egui::Button::new(icon_text(ui, icon::RESET, "")))
            .on_hover_text(t!("input-panel-fit-reset"))
            .clicked()
        {
            d.offset = [0.0, 0.0];
            d.scale = 1.0;
            changed = true;
        }
    });
    changed
}

/// Where bezel button `n` (1..=20, clockwise from the top left one) is drawn, as a cell's
/// column and row of a 7 x 7 grid round the screen.
fn cell(n: u8) -> (f32, f32) {
    let i = (n - 1) % 5;
    let f = i as f32;
    match (n - 1) / 5 {
        0 => (1.0 + f, 0.0),
        1 => (6.0, 1.0 + f),
        2 => (5.0 - f, 6.0),
        _ => (0.0, 5.0 - f),
    }
}

/// The panel's bezel drawn with its 20 buttons: each shows its binding; a click binds a key or
/// a joystick button to it, a right click clears it. The button just pressed lights up.
fn bezel(
    ui: &mut egui::Ui,
    dialog: &mut InputDialog,
    config: &mut InputConfig,
    k: usize,
    start: &mut Option<Binding>,
) {
    let size = egui::vec2(7.0 * CELL.x + 6.0 * GAP, 7.0 * CELL.y + 6.0 * GAP);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    // The cells placed in a child (`put` moves the cursor of the ui it is called on).
    let mut grid = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let step = CELL + egui::vec2(GAP, GAP);
    let screen =
        egui::Rect::from_min_max(rect.min + step, rect.min + step * 6.0 - egui::vec2(GAP, GAP));
    grid.painter().rect_stroke(screen, 4.0, egui::Stroke::new(1.0, DIM), egui::StrokeKind::Inside);
    grid.painter().text(
        screen.center(),
        egui::Align2::CENTER_CENTER,
        format!("MFD{}", k + 1),
        egui::FontId::monospace(20.0),
        DIM,
    );
    for n in 1..=OSBS {
        let target = ButtonTarget::Osb(k as u8, n);
        let what = Binding::Key(target);
        let capturing = dialog.capture.as_ref().is_some_and(|c| c.what == what);
        let (col, row) = cell(n);
        let at = egui::Rect::from_min_size(rect.min + egui::vec2(col * step.x, row * step.y), CELL);
        let bound = short(config, target);
        let text = match (&bound, capturing) {
            (_, true) => "...".to_string(),
            (Some((s, _)), _) => s.clone(),
            (None, _) => "-".to_string(),
        };
        let lit = dialog.jump.as_ref().is_some_and(|(t, _)| *t == target);
        let label = egui::RichText::new(format!("{n}\n{text}")).size(11.0);
        let label = if bound.is_some() { label.color(GREEN) } else { label.color(DIM) };
        let mut button = egui::Button::new(label).selected(capturing);
        if lit {
            button = button.fill(AMBER.gamma_multiply(0.35));
        }
        let hover = match &bound {
            Some((_, full)) => format!("OSB {n}: {full}"),
            None => format!("OSB {n}"),
        };
        let r = grid.put(at, button).on_hover_text(hover);
        if r.clicked() {
            *start = if capturing { None } else { Some(what) };
            if capturing {
                dialog.capture = None;
            }
        }
        if r.secondary_clicked() {
            clear(config, target);
        }
    }
}

/// The F-16 ICP's controls ASSIGN ICP asks for, in the panel's order: the override buttons,
/// the keypad row by row, WX and the FLIR rocker, the data control switch, the increment /
/// decrement rocker, the drift cut-out switch and WARN RESET. (Its wheels and the FLIR switch
/// are bound one by one, if the device has them as buttons.)
pub(super) const ICP_KEYS: [crate::viper::Key; 33] = {
    use crate::viper::Key as K;
    [
        K::Com1,
        K::Com2,
        K::Iff,
        K::List,
        K::AA,
        K::AG,
        K::Digit(1),
        K::Digit(2),
        K::Digit(3),
        K::Rcl,
        K::Digit(4),
        K::Digit(5),
        K::Digit(6),
        K::Entr,
        K::Digit(7),
        K::Digit(8),
        K::Digit(9),
        K::Digit(0),
        K::Wx,
        K::FlirUp,
        K::FlirDn,
        K::DcsUp,
        K::DcsDn,
        K::DcsRtn,
        K::DcsSeq,
        K::IncUp,
        K::IncDn,
        K::DriftCo,
        K::WarnReset,
        K::Sym(true),
        K::Sym(false),
        K::RetDepr(true),
        K::RetDepr(false),
    ]
};

/// ASSIGN ICP from control `k` on: waiting for its button.
fn ask_icp(dialog: &mut InputDialog, hotas: &Hotas, k: usize) {
    let key = ICP_KEYS[k];
    let what = Binding::Button(ButtonTarget::Viper(key));
    dialog.status = Some(t!("input-icp-press", key = key.binding_name()).to_string());
    dialog.icp_assign = Some((k, Capture::new(what, hotas.devices())));
}

/// The button ASSIGN ICP found for control `k`: bound to it; then the next control.
pub(super) fn icp_found(
    dialog: &mut InputDialog,
    config: &mut InputConfig,
    hotas: &Hotas,
    k: usize,
    device: &str,
    found: Found,
) {
    if let Found::Button(source) = found {
        let key = ICP_KEYS[k];
        let before = config.clone();
        config.bind_button(ButtonTarget::Viper(key), device.to_string(), source);
        info!("input binding: {} <- {device}: {}", key.binding_name(), source.label());
        dialog.undo = Some((before, config.clone()));
    }
    next_icp(dialog, hotas, k);
}

/// The next control after `k`, or done.
fn next_icp(dialog: &mut InputDialog, hotas: &Hotas, k: usize) {
    if k + 1 < ICP_KEYS.len() {
        ask_icp(dialog, hotas, k + 1);
    } else {
        dialog.icp_assign = None;
        dialog.status = Some(t!("input-icp-done").to_string());
    }
}

/// The ICP's section: its DED on a WinWing ViperAce ICP, ASSIGN ICP (SKIP leaves a control
/// unbound).
fn icp_section(
    ui: &mut egui::Ui,
    dialog: &mut InputDialog,
    config: &mut InputConfig,
    hotas: &Hotas,
) {
    ui.add_space(12.0);
    ui.label(egui::RichText::new("F-16 ICP").color(AMBER).strong());
    ui.checkbox(&mut config.icp_ded, t!("input-icp-ded"));
    ui.horizontal(|ui| {
        match dialog.icp_assign.as_ref().map(|a| a.0) {
            None => {
                if ui.add(big_button(t!("input-icp-assign"))).clicked() {
                    dialog.capture = None;
                    dialog.assign = None;
                    ask_icp(dialog, hotas, 0);
                }
            }
            Some(k) => {
                if ui.add(big_button(t!("input-icp-skip"))).clicked() {
                    next_icp(dialog, hotas, k);
                }
            }
        }
        let bound =
            ICP_KEYS.iter().filter(|&&k| config.button(ButtonTarget::Viper(k)).is_some()).count();
        ui.label(egui::RichText::new(format!("{bound}/{}", ICP_KEYS.len())).color(DIM));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The buttons go round the screen clockwise from the top left one, each in its own cell.
    #[test]
    fn bezel_cells_go_clockwise() {
        assert_eq!(cell(1), (1.0, 0.0));
        assert_eq!(cell(5), (5.0, 0.0));
        assert_eq!(cell(6), (6.0, 1.0));
        assert_eq!(cell(10), (6.0, 5.0));
        assert_eq!(cell(11), (5.0, 6.0));
        assert_eq!(cell(15), (1.0, 6.0));
        assert_eq!(cell(16), (0.0, 5.0));
        assert_eq!(cell(20), (0.0, 1.0));
        let mut all: Vec<_> = (1..=20).map(|n| format!("{:?}", cell(n))).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 20);
    }
}
