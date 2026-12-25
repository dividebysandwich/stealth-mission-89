//! The radio menu in VR (`radio_menu.rs`): its page on a panel in the cockpit, low and to the
//! left of the HUD, turned to the eye, in reach of a fingertip. A short tap of the radio button
//! (the right thumbstick click by default, push-to-talk when held: `cockpit3d::levers`) opens
//! and closes it.
//!
//! A fingertip on an entry lights it (with a light haptic tick), the trigger calls it; BACK goes
//! up a page (on the stations page it closes), CLOSE closes. Without letting go of the throttle,
//! the left thumbstick works it too (the right one when that hand holds nothing): up and down
//! move the highlight, right calls the highlighted entry, left goes back. Meanwhile those
//! thumbsticks neither slew the sensor cursor nor press their mapped buttons. The digit keys
//! still work. The panel in use keeps the menu open.
//!
//! Outside the cockpit views the panel hangs in front of the head (as the flight menu's
//! screen): the thumbsticks and the trigger work it there.
//!
//! Drawn in the flight menu's greens (`flight_menu::ink`) with the stroke font, so in the
//! player's language (`ts!`).

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use stealth_i18n::{Language, t_in};

use crate::camera::{View, ViewState};
use crate::canvas::{Canvas, CanvasTexture, TRANSPARENT};
use crate::cockpit3d::{
    BUTTON_STICK_DOWN, BUTTON_STICK_LEFT, BUTTON_STICK_RIGHT, BUTTON_STICK_UP, CockpitRoot, Hands,
};
use crate::flight_menu::{draw_row, fill_poly, fit, ink, slash};
use crate::font::{Align, stroke_text_at};
use crate::radio_menu::{Page, PanelPick, RadioMenu};
use crate::settings::{AppState, Settings};

pub struct RadioPanelPlugin;

impl Plugin for RadioPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RadioPanel>()
            .configure_sets(
                PreUpdate,
                PanelInput
                    .after(crate::input::InputSystemsSet)
                    .after(crate::cockpit3d::HandsUpdate),
            )
            .add_systems(
                PreUpdate,
                panel_input
                    .in_set(PanelInput)
                    .run_if(in_state(AppState::Flight))
                    .run_if(|s: Res<Settings>| s.vr),
            )
            .add_systems(
                Update,
                (spawn_panel, anchor_panel, draw)
                    .chain()
                    .run_if(in_state(AppState::Flight))
                    .run_if(|s: Res<Settings>| s.vr),
            )
            .add_systems(OnExit(AppState::Flight), |mut p: ResMut<RadioPanel>| {
                *p = RadioPanel::default()
            });
    }
}

/// The panel's fingertips and thumbsticks (PreUpdate): before the cockpit's controls, which
/// must not take a trigger that called an entry, and before the radio menu, which makes the call.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PanelInput;

/// The panel's size (metres) and where its middle is from the eye (right, up, back). A page
/// with fewer than ten entries leaves the bottom of it see-through (its top stays put).
const SIZE: Vec2 = Vec2::new(0.24, 0.364);
const POSITION: Vec3 = Vec3::new(-0.17, -0.202, -0.42);
/// Outside the cockpit views, in front of the head: lower and nearer the middle.
const AT_HEAD: Vec3 = Vec3::new(-0.10, -0.162, -0.50);
/// Canvas size (drawing units) and texels per unit.
const W: usize = 480;
const H: usize = 728;
const SCALE: usize = 2;
/// The panel's edge (inset from the canvas, room for its glow) and its cut corners.
const EDGE: f32 = 4.0;
const CUT: f32 = 20.0;
/// The bottom of the title's band.
const HEADER_Y: f32 = 56.0;
/// The entries' rows: the first's top, their height and gap; left and right ends.
const ROW_TOP: f32 = 70.0;
const ROW_H: f32 = 50.0;
const ROW_GAP: f32 = 6.0;
const ROW_X: [f32; 2] = [18.0, W as f32 - 18.0];
/// The footer under the entries: its buttons' top and bottom from its line, the hint's
/// middle and the panel's bottom edge.
const BUTTONS: [f32; 2] = [8.0, 50.0];
const HINT: f32 = 70.0;
const FOOT_END: f32 = 88.0;
/// A fingertip touches the panel from this far in front of it to this far behind it (metres).
const TOUCH_FRONT: f32 = 0.04;
const TOUCH_BEHIND: f32 = 0.08;

#[derive(Component)]
struct PanelScreen;

/// What can be touched on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Spot {
    /// An entry (its place on the page, not its key).
    Row(usize),
    Back,
    Close,
}

/// The panel's state: the highlighted entry (the thumbsticks'), what each fingertip touches.
#[derive(Resource, Default)]
struct RadioPanel {
    cursor: usize,
    hover: [Option<Spot>; 2],
    /// The page the cursor is on (a new page starts at its first entry).
    page: Option<Page>,
    /// The thumbsticks work the panel (their `Hand::scrolling` set, cleared when it closes).
    steering: bool,
    /// What was drawn last (page, highlight): redrawn only on a change.
    drawn: Option<(Page, Option<Spot>, Language)>,
}

/// The row of entry `i` (x0, y0, x1, y1).
fn row_rect(i: usize) -> [f32; 4] {
    let y0 = ROW_TOP + i as f32 * (ROW_H + ROW_GAP);
    [ROW_X[0], y0, ROW_X[1], y0 + ROW_H]
}

/// The footer's line under `n` entries (at least one row's room).
fn foot(n: usize) -> f32 {
    ROW_TOP + n.max(1) as f32 * (ROW_H + ROW_GAP) + 2.0
}

/// The footer's BACK and CLOSE (x0, y0, x1, y1) under `n` entries.
fn back_rect(n: usize) -> [f32; 4] {
    let y = foot(n);
    [ROW_X[0], y + BUTTONS[0], W as f32 / 2.0 - 8.0, y + BUTTONS[1]]
}

fn close_rect(n: usize) -> [f32; 4] {
    let y = foot(n);
    [W as f32 / 2.0 + 8.0, y + BUTTONS[0], ROW_X[1], y + BUTTONS[1]]
}

fn inside(p: Vec2, [x0, y0, x1, y1]: [f32; 4]) -> bool {
    p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1
}

/// What is at a canvas point of a page with `n` entries (BACK only on a `sub` page).
fn spot_at(p: Vec2, n: usize, sub: bool) -> Option<Spot> {
    if sub && inside(p, back_rect(n)) {
        return Some(Spot::Back);
    }
    if inside(p, close_rect(n)) {
        return Some(Spot::Close);
    }
    (0..n).find(|&i| inside(p, row_rect(i))).map(Spot::Row)
}

/// Canvas point of a point in the panel's local frame (None off the panel).
fn to_canvas(local: Vec3) -> Option<Vec2> {
    let u = local.x / SIZE.x + 0.5;
    let v = 0.5 - local.y / SIZE.y;
    ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v))
        .then(|| Vec2::new(u * W as f32, v * H as f32))
}

/// Outside the cockpit views (the cockpit, and the panel in it, is hidden there).
fn at_head(view: &ViewState) -> bool {
    !matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear)
}

/// The panel's place: turned to the eye (its face, +Z, towards it).
fn placed(at: Vec3) -> Transform {
    Transform::from_translation(at).looking_to(at, Vec3::Y)
}

/// What the panel's spot calls.
fn pick_of(spot: Spot, page: &Page) -> Option<PanelPick> {
    match spot {
        Spot::Row(i) => page.entries.get(i).map(|&(k, _)| PanelPick::Key(k)),
        Spot::Back => Some(PanelPick::Back),
        Spot::Close => Some(PanelPick::Close),
    }
}

/// Fingertips, triggers and thumbsticks on the panel.
fn panel_input(
    view: Res<ViewState>,
    mut hands: ResMut<Hands>,
    mut menu: ResMut<RadioMenu>,
    mut panel: ResMut<RadioPanel>,
    screens: Query<&Transform, With<PanelScreen>>,
    flight_menu: Res<crate::flight_menu::FlightMenu>,
) {
    let page = menu.shown.clone().filter(|_| !flight_menu.open);
    let Some(page) = page else {
        if std::mem::take(&mut panel.steering) {
            for hand in hands.hands.iter_mut() {
                hand.scrolling = false;
            }
        }
        panel.hover = [None; 2];
        panel.page = None;
        return;
    };
    if panel.page.as_ref() != Some(&page) {
        panel.cursor = 0;
        panel.page = Some(page.clone());
    }
    let n = page.entries.len();
    let at_head = at_head(&view);
    let mut pick: Option<PanelPick> = None;
    let mut busy = false;

    // Fingertips (in the cockpit frame, the panel's parent there).
    if let Ok(tf) = screens.single()
        && !at_head
    {
        let local_from_cockpit = tf.compute_affine().inverse();
        for (h, hand) in hands.hands.iter_mut().enumerate() {
            let spot = (hand.active && !hand.grab)
                .then(|| local_from_cockpit.transform_point3(hand.finger))
                .filter(|l| l.z < TOUCH_FRONT && l.z > -TOUCH_BEHIND)
                .and_then(to_canvas);
            busy |= spot.is_some();
            let spot = spot.and_then(|p| spot_at(p, n, page.sub));
            if spot.is_some() && spot != panel.hover[h] {
                hand.haptic = hand.haptic.max(0.1);
            }
            panel.hover[h] = spot;
            if let Some(Spot::Row(i)) = spot {
                panel.cursor = i;
            }
            if let Some(spot) = spot
                && hand.trigger_pulled()
            {
                hand.haptic = hand.haptic.max(0.6);
                // Taken: the cockpit's control behind it, the brakes, the gun not.
                hand.prev_trigger = hand.trigger;
                pick = pick.or(pick_of(spot, &page));
            }
        }
    } else {
        panel.hover = [None; 2];
    }

    // Thumbsticks: the left one's always, the right one's while that hand holds nothing.
    panel.steering = true;
    for (h, hand) in hands.hands.iter_mut().enumerate() {
        let usable = at_head || (hand.active && (h == 0 || !hand.lever));
        if !usable {
            continue;
        }
        hand.scrolling = true;
        let mut step = 0i32;
        if hand.just_pressed(BUTTON_STICK_UP) {
            step -= 1;
        }
        if hand.just_pressed(BUTTON_STICK_DOWN) {
            step += 1;
        }
        if step != 0 && n > 0 {
            panel.cursor = (panel.cursor as i32 + step).rem_euclid(n as i32) as usize;
            hand.haptic = hand.haptic.max(0.1);
            busy = true;
        }
        if hand.just_pressed(BUTTON_STICK_RIGHT) {
            pick = pick.or(pick_of(Spot::Row(panel.cursor), &page));
        }
        if hand.just_pressed(BUTTON_STICK_LEFT) {
            pick = pick.or(Some(PanelPick::Back));
        }
        // Outside the cockpit no fingertip reaches it: the trigger calls the highlighted entry.
        if at_head && hand.trigger_pulled() {
            hand.prev_trigger = hand.trigger;
            pick = pick.or(pick_of(Spot::Row(panel.cursor), &page));
        }
    }
    if pick.is_some() {
        menu.panel_pick = pick;
    }
    if busy {
        menu.panel_busy = true;
    }
}

/// The panel, in the cockpit (spawned again when the cockpit is rebuilt).
fn spawn_panel(
    mut commands: Commands,
    roots: Query<Entity, With<CockpitRoot>>,
    screens: Query<(), With<PanelScreen>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut panel: ResMut<RadioPanel>,
) {
    let Ok(root) = roots.single() else { return };
    if !screens.is_empty() {
        return;
    }
    // See-through past the cut corners.
    let mut tex = CanvasTexture::new(Canvas::scaled(W, H, SCALE), &mut images, true);
    tex.colours = Some(crate::flight_menu::colours());
    if let Some(mut img) = images.get_mut(&tex.image) {
        img.sampler = bevy::image::ImageSampler::linear();
    }
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(tex.image.clone()),
        alpha_mode: AlphaMode::Mask(0.5),
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let screen = (
        PanelScreen,
        tex,
        Mesh3d(meshes.add(Rectangle::new(SIZE.x, SIZE.y))),
        MeshMaterial3d(material),
        placed(POSITION),
        Visibility::Hidden,
        NotShadowCaster,
    );
    panel.drawn = None;
    // Only if the cockpit still stands when the commands apply.
    commands.entity(root).queue_silenced(move |mut root: EntityWorldMut| {
        root.with_child(screen);
    });
}

/// The panel goes with the head outside the cockpit views, back into the cockpit in them.
fn anchor_panel(
    mut commands: Commands,
    view: Res<ViewState>,
    mut screens: Query<(Entity, &ChildOf, &mut Transform), With<PanelScreen>>,
    roots: Query<Entity, With<CockpitRoot>>,
    heads: Query<Entity, With<crate::camera::HeadAnchor>>,
) {
    let Ok((screen, parent, mut tf)) = screens.single_mut() else { return };
    let head = at_head(&view);
    let wanted = if head { heads.single() } else { roots.single() };
    if let Ok(wanted) = wanted
        && parent.parent() != wanted
    {
        commands.entity(wanted).add_child(screen);
        *tf = placed(if head { AT_HEAD } else { POSITION });
    }
}

/// Draws the open page (hidden while the menu is closed or the flight menu is up).
fn draw(
    menu: Res<RadioMenu>,
    mut panel: ResMut<RadioPanel>,
    flight_menu: Res<crate::flight_menu::FlightMenu>,
    settings: Res<Settings>,
    mut q: Query<(&mut CanvasTexture, &mut Visibility), With<PanelScreen>>,
) {
    let Ok((mut tex, mut vis)) = q.single_mut() else { return };
    let page = menu.shown.as_ref().filter(|_| !flight_menu.open);
    vis.set_if_neq(if page.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(page) = page else {
        panel.drawn = None;
        return;
    };
    // A fingertip's spot lit, else the thumbsticks' entry.
    let lit = panel.hover.iter().flatten().next().copied().or_else(|| {
        (!page.entries.is_empty()).then_some(Spot::Row(panel.cursor.min(page.entries.len() - 1)))
    });
    let lang = settings.radio_language();
    let now = (page.clone(), lit, lang);
    if panel.drawn.as_ref() == Some(&now) {
        return;
    }
    panel.drawn = Some(now);
    draw_page(&mut tex.canvas, page, lit, lang);
    tex.dirty = true;
}

/// The panel's outline down to `bottom`, its corners cut.
fn outline(bottom: f32) -> [Vec2; 8] {
    let (l, t, r, b) = (EDGE, EDGE, W as f32 - EDGE, bottom);
    let k = CUT;
    [(l + k, t), (r - k, t), (r, t + k), (r, b - k), (r - k, b), (l + k, b), (l, b - k), (l, t + k)]
        .map(|(x, y)| Vec2::new(x, y))
}

fn draw_page(c: &mut Canvas, page: &Page, lit: Option<Spot>, lang: Language) {
    c.clear(TRANSPARENT);
    let n = page.entries.len();
    let panel = outline(foot(n) + FOOT_END);
    fill_poly(c, &panel, ink::PANEL);
    // The title band, its slashes, the title.
    let band = [
        Vec2::new(EDGE + CUT, EDGE),
        Vec2::new(W as f32 - EDGE - CUT, EDGE),
        Vec2::new(W as f32 - EDGE, EDGE + CUT),
        Vec2::new(W as f32 - EDGE, HEADER_Y),
        Vec2::new(EDGE, HEADER_Y),
        Vec2::new(EDGE, EDGE + CUT),
    ];
    fill_poly(c, &band, ink::TAB);
    c.stroke(Vec2::new(EDGE, HEADER_Y), Vec2::new(W as f32 - EDGE, HEADER_Y), 1.6, ink::LINE);
    for i in 0..2 {
        slash(c, Vec2::new(20.0 + 14.0 * i as f32, 44.0), 8.0, 24.0, 10.0, ink::TEXT);
    }
    let title = page.title_text(lang);
    let x0 = 62.0;
    let size = fit(&title, 24.0, W as f32 - x0 - 24.0);
    let mid = (EDGE + HEADER_Y) / 2.0 + 1.0;
    stroke_text_at(c, x0, mid, &title, size, 3.0, ink::LIT_TEXT, Align::Left);

    // The entries: the radio's key in a frame, the call.
    for (i, &(k, id)) in page.entries.iter().enumerate() {
        let r = row_rect(i);
        let on = lit == Some(Spot::Row(i));
        draw_row(c, r, on);
        let col = if on { ink::LIT_TEXT } else { ink::TEXT };
        let [x0, y0, x1, y1] = r;
        let mid = (y0 + y1) / 2.0;
        let (k0, k1) = (x0 + 8.0, x0 + 46.0);
        c.frame(Vec2::new(k0, y0 + 8.0), Vec2::new(k1, y1 - 8.0), 1.6, col);
        stroke_text_at(
            c,
            (k0 + k1) / 2.0,
            mid,
            &crate::radio_menu::key_digit(k).to_string(),
            18.0,
            2.4,
            col,
            Align::Centre,
        );
        let label = t_in!(lang, id).to_string();
        let size = fit(&label, 19.0, x1 - k1 - 24.0);
        stroke_text_at(c, k1 + 14.0, mid, &label, size, 2.4, col, Align::Left);
    }

    // The footer: BACK on a station's page or a sub-page, CLOSE, the hint.
    let y = foot(n);
    c.stroke(Vec2::new(ROW_X[0], y), Vec2::new(ROW_X[1], y), 1.6, ink::LINE);
    let back = page.sub.then_some((Spot::Back, back_rect(n), "back", "<"));
    for (spot, r, id, arrow) in back.into_iter().chain([(Spot::Close, close_rect(n), "close", "X")])
    {
        let on = lit == Some(spot);
        draw_row(c, r, on);
        let col = if on { ink::LIT_TEXT } else { ink::TEXT };
        let [x0, y0, x1, y1] = r;
        let mid = (y0 + y1) / 2.0;
        stroke_text_at(c, x0 + 22.0, mid, arrow, 16.0, 2.2, col, Align::Centre);
        let text = t_in!(lang, id);
        let size = fit(text, 17.0, x1 - x0 - 56.0);
        stroke_text_at(c, (x0 + x1) / 2.0 + 12.0, mid, text, size, 2.3, col, Align::Centre);
    }
    let hint = t_in!(lang, "radio-panel-hint");
    let size = fit(hint, 11.0, W as f32 - 48.0);
    stroke_text_at(c, W as f32 / 2.0, y + HINT, hint, size, 1.6, ink::NOTE, Align::Centre);

    let mut edge = panel.to_vec();
    edge.push(panel[0]);
    c.polyline(&edge, 6.0, ink::GLOW);
    c.polyline(&edge, 2.4, ink::EDGE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every entry of the longest page (the radio's ten keys) and the footer under it fit on
    /// the panel, and the spots are where they are drawn.
    #[test]
    fn rows_fit_and_spots_hit() {
        let n = crate::input::RADIO_KEYS.len();
        assert!(row_rect(n - 1)[3] < foot(n));
        assert!(foot(n) + FOOT_END <= H as f32 - EDGE, "{}", foot(n) + FOOT_END);
        assert_eq!(spot_at(Vec2::new(100.0, ROW_TOP + 1.0), 3, true), Some(Spot::Row(0)));
        assert_eq!(spot_at(Vec2::new(100.0, row_rect(2)[1] + 10.0), 3, true), Some(Spot::Row(2)));
        // Below the footer (the see-through part): nothing.
        assert_eq!(spot_at(Vec2::new(100.0, foot(3) + FOOT_END + 10.0), 3, true), None);
        let buttons = foot(3) + 30.0;
        assert_eq!(spot_at(Vec2::new(60.0, buttons), 3, true), Some(Spot::Back));
        // The stations page has no BACK.
        assert_eq!(spot_at(Vec2::new(60.0, buttons), 3, false), None);
        assert_eq!(spot_at(Vec2::new(W as f32 - 60.0, buttons), 3, false), Some(Spot::Close));
        // Between two rows: nothing.
        assert_eq!(spot_at(Vec2::new(100.0, ROW_TOP + ROW_H + ROW_GAP / 2.0), 3, true), None);
    }

    /// The panel faces the eye: its normal points back at the origin.
    #[test]
    fn panel_faces_the_eye() {
        let tf = placed(POSITION);
        let normal = tf.rotation * Vec3::Z;
        assert!(normal.dot(-POSITION.normalize()) > 0.999, "{normal:?}");
        // A point on the panel's face maps into its canvas, its corners to the canvas' corners.
        let local = tf.compute_affine().inverse().transform_point3(POSITION);
        assert_eq!(to_canvas(local), Some(Vec2::new(W as f32 / 2.0, H as f32 / 2.0)));
    }

    /// An entry calls its key (not its place on the page: a page may skip keys).
    #[test]
    fn rows_call_their_keys() {
        let page = Page {
            title: "radio-menu-title",
            caps: false,
            entries: vec![(1, "radio-station-awacs"), (3, "radio-station-crew")],
            sub: false,
        };
        assert_eq!(pick_of(Spot::Row(1), &page), Some(PanelPick::Key(3)));
        assert_eq!(pick_of(Spot::Row(2), &page), None);
        assert_eq!(pick_of(Spot::Back, &page), Some(PanelPick::Back));
    }
}
