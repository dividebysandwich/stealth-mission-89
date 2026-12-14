//! Interactive tutorial (single missions, any theater and mission): one step at a time, from
//! the takeoff to the landing, a box says what to do next and which keys do it, an arrow points
//! at the cockpit part to press or look at, and that part blinks sky blue.
//!
//! The lesson follows the mission: the takeoff, each objective in the route's order (the
//! primary target, then the secondary), the return. An objective's steps lead there (the
//! autopilot again after the first one) and through what it asks for: destroy a target with
//! the store on board that does the most against it (a ship, a radar, a bridge...), shoot an
//! aircraft down with the missile that locks the farthest, photograph it, drop supplies on it,
//! or land there.
//!
//! Hands off before eyes down: the autopilot flies before any display is looked at, and stays
//! on while getting ready for the target (`READY_KM`), until about 15 km from it, the target
//! locked (`HANDS_KM`); a missile locking on from farther than `ATTACK_KM` moves the attack and
//! the distances before it out with it (`attack_km`). The displays to discover (the map, the waypoint list,
//! the orders, the tactical page and its zoom) come on a cruise long enough for them (farther
//! than `LEARN_KM`), each once in the flight: on the way to the first objective, else to the
//! next one, else home. Time acceleration is offered only for a longer cruise (farther than
//! `ACCEL_KM`); near the target, the faster time runs the farther out (`NORMAL_TIME_KM`), the
//! lesson asks for normal time. The lesson never acts for the player: every step is theirs.
//!
//! A step ends when its condition holds (gear up, bay open, GND mode, a page shown...), however
//! it was done: a click in the cockpit, a key, the HOTAS or a VR fingertip; steps already done
//! are skipped. An objective's steps are looked at again from its first one every frame, so a
//! step undone (the bay shut, the lock lost, the store spent) shows again, not one to do once
//! (a page to look at, the faster time) once passed. The steps follow the
//! flight: jets or helicopters, a bomb bay or pylons, a runway or a carrier (the catapult, the
//! deck), the AV-8B's nozzles (vertical takeoff and landing), the AC-130's side guns (the pod, the
//! orbit; at its gunner's console the AI pilot orbits), the MH-60R's submarine hunt (the MAD and
//! the torpedo; at the sensor operator's console the buoys, the marks, the torpedo), the classic or the modern avionics (whose MFD pages are formats); the texts name where
//! the seat shows the cues (`sight`) and the aircraft's own rotation speed.
//!
//! The arrow points at the part while the view shows it; otherwise it sticks to the window's
//! edge on the part's side. The box stays in the window's top right corner, off the cockpit
//! parts it names; outside the cockpit views it asks for the cockpit view. The blinking overlay is the part's own meshes drawn again over everything
//! (`OnTop`), so it hugs their shape (and shows in the GL headset too); the box and the arrow
//! are desktop only for now.
//!
//! Every text is in the steps, and `why` (to translate them one day; the aviation terms
//! stay English).

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::MeshAabb;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use stealth_mission::{Mission, MissionKind};
use stealth_sim::{SPECIAL_EQUIPMENT, SimData};

use super::CockpitRoot;
use super::controls::{Control, Highlight, press_target};
use super::displays::CanvasRole;
use super::layout::Effect;
use super::levers::{NozzleLever, Stick, ThrottleLever, YokeWheel};
use super::tooltips::{FONT, OnTop, TipScreenMaterial, keys_text, wrap};
use crate::avionics::Format;
use crate::camera::{EyeCamera, View, ViewState};
use crate::flight::{Aircraft, Player};
use crate::hotas::InputConfig;
use crate::hud::{HudMode as Hud, HudState, Waypoints, map_units};
use crate::input::Action;
use crate::mfd::{CamDir, LeftMfd, MfdCmd, MfdSide, MfdState, OsbFn, RightMfd, osb};
use crate::settings::{AppState, Settings};
use crate::strike_eagle::ufc::{Key as UfcKey, Page as UfcPage, Ufc};
use crate::world::{WU, WorldPos};

/// Sky blue: the blinking overlay, the arrow and the box's outline.
const SKY: Color = Color::srgb(0.53, 0.81, 0.98);
/// The arrow's size on the screen (logical pixels) and its picture's (pixels, pointing right).
const ARROW: f32 = 56.0;
const ARROW_IMAGE: u32 = 64;
/// Gap between the arrow's tip and the part.
const GAP: f32 = 10.0;
/// The box's distance from the window's top right corner.
const BOX_MARGIN: f32 = 16.0;
/// The arrow's tip stays this far inside the window.
const EDGE: f32 = 12.0;
/// A part this near the window's centre gets the arrow from the top left.
const NEAR_CENTRE: f32 = 120.0;
/// The arrow's back and forth (pixels, per second).
const BOB: f32 = 6.0;
const BOB_RATE: f32 = 1.2;
/// The overlay's blinks per second.
const BLINK_RATE: f32 = 1.5;
/// Seconds the last step's box stays up.
const LAST_STEP_SECONDS: f32 = 15.0;
/// Seconds a display to look at (the map, the waypoint list, the orders) stays asked for.
const LOOK_SECONDS: f32 = 15.0;
/// Seconds a threat's box stays up after it is over (no flicker as the lamps blink); not for
/// normal time, which is no lamp.
const ALERT_HOLD: f32 = 3.0;
/// Seconds a warning (a lasting state: fire, low fuel) is shown each time it begins.
const WARNING_SECONDS: f32 = 12.0;
/// A cruise long enough to discover the displays: the objective (the base) farther than this
/// (km). At 600 knots the 30 km before `ATTACK_KM` take about 100 s.
const LEARN_KM: f32 = 60.0;
/// A cruise long enough to run time faster: farther than this (km), well before normal time is
/// asked for again (`NORMAL_TIME_KM`).
const ACCEL_KM: f32 = 100.0;
/// Near an objective (km): getting ready for the run (slower, the TAC page, the lock), with time
/// to do it (about 50 s at 600 knots, more slowed down); then the run itself. Farther for a
/// missile locking on from farther (`attack_km`): the distances before it with it.
const ATTACK_KM: f32 = 30.0;
/// Normal time asked for this near an objective or the base (km), by acceleration level (off,
/// ACCEL, ACCEL x2, ACCEL x3: time 2, 4, 6 times faster): the faster time runs, the farther out,
/// for the player to see it in time.
const NORMAL_TIME_KM: [f32; 4] = [ATTACK_KM, 60.0, 75.0, 90.0];
/// Getting ready for a target this near it (km), the autopilot still on: the threats around it
/// and the camera on it.
const READY_KM: f32 = 50.0;
/// The autopilot off this near a target (km), once it is locked: flown by hand for the attack
/// (the autopilot steers there until about 8 km out, then turns to the next waypoint).
const HANDS_KM: f32 = 15.0;
const RUN_KM: f32 = 10.0;
/// A V/STOL jet hovers in to land under this speed (knots): any flat spot counts then.
const HOVER_KNOTS: f32 = 50.0;
/// The speed for a run on the ground (knots).
const SLOW_KNOTS: f32 = 420.0;
/// The throttle a takeoff run asks for; the one a carrier's catapult fires at
/// (`Aircraft::catapult_speed`: set all the way).
const TAKEOFF_POWER: f32 = 95.0;
const FULL_POWER: f32 = 100.0;
const HOME_KM: f32 = 20.0;
/// Map units (32 world units) per km.
const MU_PER_KM: f32 = (1000.0 / (32.0 * WU)) as f32;
/// The camera's index in the weapon table (sim.json `weapons`).
const CAMERA: i32 = 16;
/// The `compat` row of gunfire (the simulation's rounds hitting the ground).
const GUNFIRE: i32 = 18;

/// What a step shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Target {
    /// Nothing: the box alone, at the top of the window.
    #[default]
    None,
    /// The control a key action presses (as a script `press=`).
    Action(Action),
    /// That control, else the one its key action presses.
    Effect(Effect),
    /// The bezel button giving that display command.
    Cmd(MfdCmd),
    /// The bezel button giving that display command (a format's), else the part pressing that
    /// key (a cockpit without bezel buttons, a touchscreen).
    Button(MfdCmd, Action),
    /// The MFD's zoom buttons, blinking together: the arrow points between them.
    Zoom,
    /// The WP+ or WP- button: the panel's, else the MFD page's (the classic WAY page, the modern
    /// HSI format), else the button that shows that page.
    Waypoint(Action),
    /// The camera's zoom button (its page's, the TGP's), else the camera's display: the classic
    /// panel has none, its keys zoom.
    CamZoom,
    Display(CanvasRole),
    /// The camera's display: that MFD, else the cockpit's own one showing the pod's picture
    /// (the A-6's sensor scope, the F-14's VDI or TID: they have no MFDs).
    CamDisplay(CanvasRole),
    Stick,
    /// The throttle (a helicopter's collective).
    Throttle,
    /// A V/STOL jet's nozzle lever.
    Nozzle,
}

/// The point of a mesh (its own frame) at texture coordinates `uv`: in the first triangle
/// holding them, by their barycentric coordinates there.
fn uv_on_mesh(m: &Mesh, uv: Vec2) -> Option<Vec3> {
    let Some(VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return None;
    };
    let Some(VertexAttributeValues::Float32x2(t)) = m.attribute(Mesh::ATTRIBUTE_UV_0) else {
        return None;
    };
    let index: Vec<usize> = match m.indices() {
        Some(Indices::U16(i)) => i.iter().map(|&i| i as usize).collect(),
        Some(Indices::U32(i)) => i.iter().map(|&i| i as usize).collect(),
        None => (0..p.len()).collect(),
    };
    for &[a, b, c] in index.as_chunks::<3>().0 {
        let ta = Vec2::from(*t.get(a)?);
        let (e1, e2, d) = (Vec2::from(*t.get(b)?) - ta, Vec2::from(*t.get(c)?) - ta, uv - ta);
        let den = e1.perp_dot(e2);
        if den.abs() < 1e-12 {
            continue;
        }
        let (u, v) = (d.perp_dot(e2) / den, e1.perp_dot(d) / den);
        if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4 {
            let at = |i: usize| p.get(i).map(|&q| Vec3::from(q));
            return Some(at(a)? * (1.0 - u - v) + at(b)? * u + at(c)? * v);
        }
    }
    None
}

/// What a touch zone does for a target (the F-35C's and the Rafale's touchscreens).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Want {
    Action(Action),
    Cmd(MfdCmd),
}

/// What a target's touch zone does, the likeliest first.
fn wants(target: Target, mfd: &MfdState) -> Vec<Want> {
    match target {
        Target::Action(a) => vec![Want::Action(a)],
        // WP+ / WP-, else the button bringing the waypoints' page up.
        Target::Waypoint(a) => {
            let mut w = vec![Want::Action(a)];
            if let Target::Button(c, _) = format_button(mfd, page_side(&mfd.av), Format::Hsi, a) {
                w.push(Want::Cmd(c));
            }
            w
        }
        // The Rafale's menu has a key a mode; the F-35C's master mode key steps them.
        Target::Effect(Effect::HudMode(m)) if mfd.av.rafale() => {
            let modes = [Action::HudNav, Action::HudAir, Action::HudGnd];
            modes.get(m as usize).map(|&a| Want::Action(a)).into_iter().collect()
        }
        Target::Effect(e) => e.action(mfd).map(Want::Action).into_iter().collect(),
        Target::Cmd(c) => vec![Want::Cmd(c)],
        Target::Button(c, key) => vec![Want::Cmd(c), Want::Action(key)],
        Target::Zoom => vec![Want::Cmd(zoom_cmds(mfd)[0])],
        Target::CamZoom => vec![Want::Cmd(MfdCmd::CamZoomCycle)],
        _ => Vec::new(),
    }
}

/// The zoom in and zoom out commands: the classic left MFD's, the modern HSD's range (RNG-,
/// RNG+).
fn zoom_cmds(mfd: &MfdState) -> [MfdCmd; 2] {
    if mfd.modern {
        [MfdCmd::HsdRange(-1), MfdCmd::HsdRange(1)]
    } else {
        [MfdCmd::ZoomIn, MfdCmd::ZoomOut]
    }
}

/// The F-15E's UFC key for key action `a`: the line's button on the page shown, else the key
/// bringing that page up (A/P; MENU, which goes to MENU 1 from any other page and from MENU 1 to
/// MENU 2). None: no line of the UFC does it.
fn strike_eagle_key(a: Action, page: UfcPage) -> Option<UfcKey> {
    use UfcKey::{Ap, Menu, Pb};
    Some(match (a, page) {
        (Action::Autopilot, UfcPage::Menu1) => Pb(6),
        (Action::Autopilot, UfcPage::Autopilot) => Pb(0),
        (Action::Autopilot, _) => Ap,
        (Action::NextWaypoint, UfcPage::Menu1 | UfcPage::Data1 | UfcPage::Autopilot) => Pb(5),
        (Action::NextWaypoint, _) => Menu,
        (Action::Ils, UfcPage::Menu2) => Pb(2),
        (Action::Ils, _) => Menu,
        _ => return None,
    })
}

/// The bezel button that brings a format up on an MFD with the modern avionics: its own bottom
/// button, else the format menu's (opened from the button of the format shown); the F-15E's
/// pages are on its MENU 1 (its M button opens it), the F-4E's scope pictures on its knob; else
/// the part pressing `key`.
fn format_button(mfd: &MfdState, side: MfdSide, format: Format, key: Action) -> Target {
    let av = &mfd.av;
    // The F-4E's scope: its knob's position.
    if av.bare {
        return Target::Button(MfdCmd::Format(MfdSide::Left, format), key);
    }
    if av.f15e() {
        let cmd = match av.menu(side) {
            Some(_) => MfdCmd::Page(side, format),
            None => MfdCmd::Menu(side),
        };
        return Target::Button(cmd, key);
    }
    let row = av.formats(side);
    let button = |f| row.iter().position(|&g| g == f).unwrap_or(0) as u8;
    let cmd = match (av.menu(side), row.iter().position(|&g| g == format)) {
        (Some(_), _) => MfdCmd::Assign(side, format),
        (None, Some(k)) => MfdCmd::Row(side, k as u8),
        (None, None) => MfdCmd::Row(side, button(av.format(side))),
    };
    Target::Button(cmd, key)
}

/// The MFD the pages of the right-hand side come up on with the modern avionics (the orders, the
/// stores, the waypoints), as `AvionicsState::show` puts them: the F-117A's general display (its
/// right MFD is the sensor's), the left MFD when it is the only one.
fn page_side(av: &crate::avionics::AvionicsState) -> MfdSide {
    crate::f117::general_display(av).unwrap_or(if av.mfds == 1 {
        MfdSide::Left
    } else {
        MfdSide::Right
    })
}

/// An MFD's display.
fn side_role(side: MfdSide) -> CanvasRole {
    match side {
        MfdSide::Left => CanvasRole::Left,
        MfdSide::Right => CanvasRole::Right,
        MfdSide::Third => CanvasRole::Third,
        MfdSide::Fourth => CanvasRole::Fourth,
    }
}

/// The key that brings a page up.
fn page_key(page: Page) -> Action {
    match page {
        Page::Map | Page::Tactical => Action::Maps,
        Page::Waypoints => Action::SelectWaypoint,
        Page::Orders => Action::MissionOrders,
        Page::Weapons => Action::Ordnance,
        Page::Camera => Action::CamAhead,
    }
}

/// The part presses key `a` itself: its cap, a bezel button or a lever bound to it, a page's or
/// the camera's own command (the key's); not a command of the key's family only
/// (`mfd::cmd_action`: the HSD's CEN for the pages' key, the F-4E's scope knob for the camera's).
/// The classic panel's page caps press the pages' key to change the page only (`Fire::fire`).
fn presses_key(effect: Effect, a: Action, mfd: &MfdState) -> bool {
    let keyed = |c: MfdCmd| {
        matches!(c, MfdCmd::LeftPage(_) | MfdCmd::RightPage(_) | MfdCmd::Cam(_))
            && crate::mfd::cmd_action(c) == a
    };
    match effect {
        Effect::Osb(side, slot) => match osb(side, slot, mfd).map(|o| o.1) {
            Some(OsbFn::Action(b)) => b == a,
            Some(OsbFn::Cmd(c)) => keyed(c),
            _ => false,
        },
        Effect::Mfd(c) => keyed(c),
        Effect::LeftPage(p) => a == Action::Maps && mfd.left != p,
        e => e.action(mfd) == Some(a),
    }
}

/// An MFD page as the steps know it (with the modern avionics: a format, or a format's page).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Orders,
    Weapons,
    Waypoints,
    /// The classic TAC page, the modern HSD.
    Tactical,
    Map,
    /// The tracking camera (the modern targeting pod).
    Camera,
}

/// What an objective asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Aim {
    /// Destroy something on the ground or at sea.
    Ground,
    /// Shoot down aircraft: the special aircraft, a patrol, the drones.
    Air,
    /// Photograph it (photo recon).
    Photo,
    /// Drop the supplies over its radio beacon.
    Drop,
    /// Land there: a secret airstrip, the troops' landing zone (helicopter).
    Land,
    /// Hunt the submarines round the datum (the MH-60R: `stealth_sim::asw`).
    Hunt,
}

impl Aim {
    /// What a mission target asks for (None: no target).
    fn of(t: &stealth_mission::Target, kind: MissionKind) -> Option<Aim> {
        use stealth_mission::{drones::DRONE_INTERCEPT, insertion::INSERT};
        Some(match t.mission_type {
            0 => return None,
            1 => Aim::Photo,
            3 => Aim::Drop,
            4 => Aim::Land,
            5..=8 => Aim::Air,
            DRONE_INTERCEPT if kind == MissionKind::DroneDefense => Aim::Air,
            INSERT => Aim::Land,
            stealth_mission::asw::HUNT => Aim::Hunt,
            _ => Aim::Ground,
        })
    }
}

/// An objective of the mission, as the steps need it.
#[derive(Debug, Clone)]
struct Objective {
    /// 0 primary, 1 secondary.
    k: usize,
    aim: Aim,
    /// What it is to the weapons (the `compat` column).
    class: u8,
    /// Where it is (map units, y south), or the flight unit to shoot down.
    at: IVec2,
    unit: Option<usize>,
    /// It is over at the deadline.
    deadline: bool,
}

/// The mission's objectives, the primary first (a hunt's secondary is the same hunt: once).
fn objectives(m: &Mission) -> Vec<Objective> {
    let mut o: Vec<Objective> = [&m.primary, &m.secondary]
        .into_iter()
        .enumerate()
        .filter_map(|(k, t)| {
            let aim = Aim::of(t, m.settings.kind)?;
            // The special aircraft is an air mission's primary.
            let special =
                m.special_aircraft.as_ref().filter(|_| k == 0 && (5..=8).contains(&t.mission_type));
            Some(Objective {
                k,
                aim,
                class: t.weapon_class,
                at: IVec2::new(t.position.x, t.position.y),
                unit: special.map(|s| s.flight_unit),
                deadline: t.has_deadline,
            })
        })
        .collect();
    o.dedup_by(|b, a| a.aim == Aim::Hunt && b.aim == Aim::Hunt);
    o
}

/// A store to fire: a weapon (its index in the weapon table), or the gun.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Store {
    Weapon(i32),
    Gun,
}

/// The store to use on an objective: the camera, the supplies, the air-to-air missile that
/// locks the farthest, or the weapon that does the most against the target (`compat`); else
/// the gun when it does something (None: nothing carried fits, or a landing). `carried`: the
/// weapons on board and their rounds.
fn best_store(
    aim: Aim,
    class: u8,
    carried: &[(i32, i32)],
    gun: bool,
    data: &SimData,
) -> Option<Store> {
    let carried = || carried.iter().filter(|&&(_, n)| n > 0).map(|&(w, _)| w);
    let reach = |w: i32| {
        let m = data.missile(data.weapon(w).spec as i32);
        (data.weapon(w).spec > 0 && m.class == 7).then_some(m.lock_range)
    };
    let gun = gun.then_some(Store::Gun);
    match aim {
        Aim::Land => None,
        Aim::Photo => carried().find(|&w| w == CAMERA).map(Store::Weapon),
        Aim::Drop => carried().find(|&w| w == SPECIAL_EQUIPMENT).map(Store::Weapon),
        Aim::Hunt => carried().find(|&w| w == i32::from(crate::loadout::MK54)).map(Store::Weapon),
        Aim::Air => carried()
            .filter_map(|w| Some((w, reach(w)?)))
            .min_by_key(|&(_, r)| std::cmp::Reverse(r))
            .map(|(w, _)| Store::Weapon(w))
            .or(gun),
        Aim::Ground => carried()
            .filter(|&w| w != SPECIAL_EQUIPMENT)
            .map(|w| (w, data.compat_cat(w, class.into())))
            .filter(|&(_, c)| c > 0)
            .min_by_key(|&(_, c)| std::cmp::Reverse(c))
            .map(|(w, _)| Store::Weapon(w))
            .or(gun.filter(|_| data.compat_cat(GUNFIRE, class.into()) > 0)),
    }
}

/// How far out (km) an attack with a store begins: `ATTACK_KM`, or farther for a missile whose
/// seeker locks on from farther (the AMRAAM, the Phoenix, the Harpoon, the HARM).
fn attack_km(store: Option<Store>, data: &SimData) -> f32 {
    let reach = match store {
        Some(Store::Weapon(w)) if data.weapon(w).spec > 0 => {
            stealth_sim::dlz::lock_reach(data.missile(data.weapon(w).spec as i32))
        }
        _ => None,
    };
    reach.map_or(ATTACK_KM, |mu| ATTACK_KM.max(mu as f32 / MU_PER_KM))
}

/// A distance in the steps: "about 50 km" (to 5 km).
fn km_words(km: f32) -> String {
    format!("about {} km", (km / 5.0).round() as i32 * 5)
}

/// A store's name in the steps ("Harpoon (AGM-84A)").
fn store_name(store: Option<Store>, data: &SimData) -> String {
    match store {
        None => "selected weapon".into(),
        Some(Store::Gun) => "gun".into(),
        Some(Store::Weapon(CAMERA)) => "camera".into(),
        Some(Store::Weapon(SPECIAL_EQUIPMENT)) => "supplies".into(),
        Some(Store::Weapon(w)) => {
            let t = data.weapon(w);
            format!("{} ({})", t.long_name, t.short_name)
        }
    }
}

/// Why a store is the one to use (never the target's kind: the orders page tells it).
fn why(aim: Aim, store: Option<Store>) -> &'static str {
    match (aim, store) {
        (Aim::Ground, Some(Store::Weapon(_))) => {
            "It is the weapon on board that does the most damage against the target"
        }
        (Aim::Ground, Some(Store::Gun)) => "Nothing on board fits the target: use the gun",
        (Aim::Air, Some(Store::Weapon(_))) => {
            "Against an aircraft, it is the air-to-air missile on board that locks the farthest"
        }
        (Aim::Air, Some(Store::Gun)) => {
            "Against an aircraft, with no missile left: use the gun, close in"
        }
        (Aim::Photo, _) => "The camera takes the photo",
        (Aim::Drop, _) => "The supplies are dropped over the radio beacon",
        (Aim::Hunt, Some(_)) => "The Mk 54 torpedo searches for the submarine and homes on it",
        _ => "",
    }
}

/// The part of the flight a step is in.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Leg {
    Departure,
    /// Index in `Tutorial::objectives`.
    Objective(usize),
    Return,
}

/// The flight the steps are chosen for.
#[derive(Debug, Clone, Copy, Default)]
struct Flight {
    helicopter: bool,
    bomb_bay: bool,
    /// The crew can eject (not from the helicopters, the C-5, the AC-130).
    ejection: bool,
    /// The gear goes up and down: the jets', the RAH-66's wheels (touching down with them up
    /// wrecks it).
    retract_gear: bool,
    /// The takeoff is a carrier's catapult launch; the landing base a carrier (the jets catch a
    /// wire there).
    catapult: bool,
    carrier: bool,
    /// A V/STOL jet (the AV-8B): its nozzle lever at the hover stop (`modern::Vtol`). It takes
    /// off and lands vertically.
    hover: Option<f32>,
    /// The AC-130 gunship: its side guns fire off the left wing, in a left-hand orbit round
    /// the point the pod looks at (`stealth_sim::gunship`).
    gunship: bool,
    /// The mission is a submarine hunt (its console's steps).
    hunt: bool,
    /// What the leg's objective asks for (None: the departure, the return).
    aim: Option<Aim>,
}

/// The flights a step is for.
fn all(_: Flight) -> bool {
    true
}
/// The way to an objective (not home).
fn objective(f: Flight) -> bool {
    f.aim.is_some()
}
fn jets(f: Flight) -> bool {
    !f.helicopter
}
fn helicopters(f: Flight) -> bool {
    f.helicopter
}
/// A jet borne by its wings to and from the ground (not the AV-8B, on its nozzles).
fn wings(f: Flight) -> bool {
    !f.helicopter && f.hover.is_none()
}
/// A V/STOL jet's vertical takeoff and landing.
fn vertical(f: Flight) -> bool {
    f.hover.is_some()
}
/// A jet's takeoff run (a runway, a deck without a catapult); its catapult launch.
fn takeoff_run(f: Flight) -> bool {
    wings(f) && !f.catapult
}
fn catapult(f: Flight) -> bool {
    !f.helicopter && f.catapult
}
/// A jet's landing on a runway (the ILS guides it there); on a carrier's deck (the meatball).
fn runway(f: Flight) -> bool {
    wings(f) && !f.carrier
}
fn deck(f: Flight) -> bool {
    wings(f) && f.carrier
}
/// The gear goes up after the takeoff, down for the landing.
fn gear(f: Flight) -> bool {
    f.retract_gear
}
/// An objective a store is fired at.
fn stores(f: Flight) -> bool {
    f.aim.is_some_and(|a| a != Aim::Land)
}
fn bay(f: Flight) -> bool {
    f.bomb_bay && stores(f)
}
/// An objective on the ground to lock: to destroy or to photograph (not the gunship's: its
/// guns fire where the pod looks).
fn ground(f: Flight) -> bool {
    matches!(f.aim, Some(Aim::Ground | Aim::Photo)) && !f.gunship
}
/// The gunship's attack on the ground: the pod on it, the orbit round it, the side guns.
fn gunship_attack(f: Flight) -> bool {
    f.gunship && f.aim == Some(Aim::Ground)
}
/// The gunship at its gunner's console, the AI pilot flying the orbit.
fn gunship(f: Flight) -> bool {
    f.gunship
}
/// A submarine hunt: the leg's, the mission's (at the sensor operator's console).
fn hunt(f: Flight) -> bool {
    f.aim == Some(Aim::Hunt)
}
fn hunt_console(f: Flight) -> bool {
    f.hunt
}
/// An objective seen through the camera (not a submarine under the sea).
fn sighted(f: Flight) -> bool {
    f.aim != Some(Aim::Hunt)
}
/// An objective needing the HUD's attack mode.
fn attack(f: Flight) -> bool {
    matches!(f.aim, Some(Aim::Ground | Aim::Photo | Aim::Air))
}
/// A jet's run on something on the ground (not a chase, nor a landing).
fn run_slower(f: Flight) -> bool {
    !f.helicopter && matches!(f.aim, Some(Aim::Ground | Aim::Photo | Aim::Drop))
}
fn destroy(f: Flight) -> bool {
    f.aim == Some(Aim::Ground) && !f.gunship
}
fn air(f: Flight) -> bool {
    f.aim == Some(Aim::Air)
}
fn photo(f: Flight) -> bool {
    f.aim == Some(Aim::Photo)
}
fn supplies(f: Flight) -> bool {
    f.aim == Some(Aim::Drop)
}
fn land_jets(f: Flight) -> bool {
    f.aim == Some(Aim::Land) && !f.helicopter
}
fn land_helicopters(f: Flight) -> bool {
    f.aim == Some(Aim::Land) && f.helicopter
}
fn land_gear(f: Flight) -> bool {
    f.aim == Some(Aim::Land) && f.retract_gear
}
fn ejects(f: Flight) -> bool {
    f.ejection
}
/// A jet without ejection seats (the C-5, the AC-130).
fn jets_no_ejection(f: Flight) -> bool {
    !f.helicopter && !f.ejection
}
/// A jet's strike on the ground, an interception: from the other seat the AI pilot flies the
/// bomb run (`bomb_run`: free-fall and laser-guided bombs), the attack on a locked aircraft
/// (`crew_combat`); else the run is the AI pilot's way on, the store the player's. (The
/// gunship's other seat is its gunner's console: its own steps.)
fn jet_strike(f: Flight) -> bool {
    !f.helicopter && !f.gunship && f.aim == Some(Aim::Ground)
}
fn jet_intercept(f: Flight) -> bool {
    !f.helicopter && f.aim == Some(Aim::Air)
}
fn crew_run(f: Flight) -> bool {
    stores(f) && !jet_strike(f) && !jet_intercept(f) && !f.gunship && sighted(f)
}

/// How a leg stands this frame.
#[derive(Debug, Clone, Copy, Default)]
struct LegState {
    /// Its objective is done, or can no longer be (the time is up, the aircraft escaped).
    over: bool,
    /// Near enough to attack (to land, going home): `attack_km` out; close enough for the run.
    attack_km: f32,
    near: bool,
    close: bool,
    /// Near enough for time back to normal at the acceleration running (`NORMAL_TIME_KM`). Not
    /// on the ground, nor once it is over.
    time_back: bool,
    /// Far enough for the displays to discover (`LEARN_KM`); for faster time (`ACCEL_KM`).
    leisure: bool,
    long_way: bool,
    /// Near enough to get ready for the target (`READY_KM`); to fly by hand (`HANDS_KM`).
    ready: bool,
    hands: bool,
    /// The current waypoint leads there; is past it (a waypoint back leads there).
    on_route: bool,
    past: bool,
    /// Its target is locked (the aircraft to shoot down; any ground lock); the selected
    /// missile fired now reaches it (its launch zone, in the leg's HUD mode): the shot need not
    /// wait for the run.
    locked: bool,
    in_zone: bool,
    /// The store to use there, and the HUD mode it is used in (against an aircraft, at the
    /// ground; the camera and the supplies in any).
    best: Option<Store>,
    mode: Option<Hud>,
    /// The store leaves only with the bay doors open (`Sim::behind_doors`).
    doors: bool,
}

/// The countermeasures used since a threat began (its alert asks for them until then): against
/// a radar-guided missile chaff, the ECM or a decoy; an infrared one flares, the IR jammer or a
/// decoy; a radar tracking the aircraft a decoy (no alarm while it flies) or the ECM (the
/// radars' alert rises half as fast).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Countered {
    radar: bool,
    ir: bool,
    tracking: bool,
}

impl Countered {
    /// This frame's: a countermeasure released shows its lamp, else one fewer is left (no free
    /// slot to light it; `was`: the flares, chaff and decoys last frame); a threat over forgets.
    fn update(
        self,
        lights: &stealth_sim::Lights,
        stores: (i32, i32, i32),
        was: (i32, i32, i32),
        tracked: bool,
    ) -> Self {
        let (flare, chaff, decoy) = (
            lights.flare || stores.0 < was.0,
            lights.chaff || stores.1 < was.1,
            lights.decoy || stores.2 < was.2,
        );
        Self {
            radar: lights.rad_threat && (self.radar || chaff || decoy || lights.ecm),
            ir: lights.ir_threat && (self.ir || flare || decoy || lights.irj),
            tracking: tracked && (self.tracking || decoy || lights.ecm),
        }
    }
}

/// A submarine hunt as the player's crew has it (`stealth_sim::asw::AswCrew`): the layer known
/// (a BT reported it), the BTs and the DIFARs left, the DIFARs in the water, a contact pinned
/// down (one letter marked on two sensors or more, or the tracker's fixes: echoes, the MAD's
/// marks), the MAD's bird down.
#[derive(Debug, Clone, Copy, Default)]
struct HuntState {
    layer: bool,
    bts: u8,
    difars_left: u8,
    difars: usize,
    fix: bool,
    mad: bool,
}

/// What the steps read.
struct Ctx<'a> {
    /// The flight (which alerts are for it).
    flight: Flight,
    a: &'a Aircraft,
    hud: &'a HudState,
    mfd: &'a MfdState,
    /// Seconds on the step.
    dwell: f32,
    /// The step was passed already (a step to do once is not asked for again); an MFD's zoom
    /// changed while on it.
    passed: bool,
    zoomed: bool,
    /// The display the step points at was clicked: looked at, the next step comes.
    clicked: bool,
    /// The step's leg.
    leg: LegState,
    /// The selected store (None: nothing on board).
    selected: Option<Store>,
    /// The threat and countermeasure lamps, the flares, chaff and decoys left.
    lights: stealth_sim::Lights,
    stores: (i32, i32, i32),
    /// A radar tracks the aircraft.
    tracked: bool,
    /// A fire burns on board; the bay doors are jammed open (damage: they no longer close).
    fire: bool,
    jammed: bool,
    /// The countermeasures used against the threats; the HUD mode the nearest-target key puts
    /// the HUD in with the modern avionics (`Stores::nearest_mode`).
    countered: Countered,
    nearest: Hud,
    /// Time acceleration is on.
    accel: bool,
    /// The fuel (lbs) below which the low-fuel light blinks (the flown aircraft's bingo).
    bingo: f32,
    /// The gunship's side guns (None: not the gunship); a submarine hunt's state.
    side_guns: Option<stealth_sim::gunship::SideGuns>,
    hunt: HuntState,
    /// The player is in the other seat (the AI pilot flies), at a console there; the seat has
    /// MFDs (the A-6's and the F-14's have none: their own displays show no pages).
    crew: bool,
    console: bool,
    screens: bool,
}

impl Ctx<'_> {
    fn knots(&self) -> f32 {
        self.a.velocity / 27.0
    }

    /// The gunship's pod looks at the ground: its guns have a solution there; they bear (the
    /// solution inside their gimbal); they still have rounds.
    fn pod_on_ground(&self) -> bool {
        self.side_guns.is_some_and(|g| g.tof > 0)
    }

    fn guns_bear(&self) -> bool {
        self.pod_on_ground() && self.side_guns.is_some_and(|g| !g.out_of_gimbal)
    }

    fn guns_left(&self) -> bool {
        self.side_guns.is_some_and(|g| g.rounds.iter().any(|&n| n > 0))
    }

    /// A V/STOL jet's nozzle lever at the hover stop or past it (to the braking stop).
    fn nozzles_down(&self) -> bool {
        self.flight.hover.is_some_and(|h| self.a.nozzle_lever >= h - 0.01)
    }

    /// The leg's store is selected (or there is none to select).
    fn best_selected(&self) -> bool {
        self.leg.best.is_none_or(|b| self.selected == Some(b))
    }

    /// With the modern avionics the nearest-target key puts the HUD in the selected weapon's
    /// mode, not the leg's (a turret gun's is GND, against an aircraft): the 'B' key picks the
    /// target in the HUD's mode as it is.
    fn nearest_misses(&self) -> bool {
        self.mfd.modern && self.leg.mode.is_some_and(|m| m != self.nearest)
    }

    /// The realistic (modern) avionics select each weapon in its own HUD mode only
    /// (`mode_weapons`): the store waits for the attack mode, its steps come back with it.
    fn store_waits(&self) -> bool {
        // (Not in the other seat: `combat`'s `mode_weapons` is the pilot's.)
        self.mfd.modern && !self.crew && self.leg.mode.is_some_and(|m| self.hud.mode != m)
    }

    /// The format a page is on with the modern avionics: the F-117A's orders are a format of
    /// their own (ORD), not an SMS page; without a MAP format (the F-15E, the F-35C, the
    /// Rafale) the HSD is the moving map.
    fn page_format(&self, page: Page) -> Format {
        let av = &self.mfd.av;
        match page {
            Page::Orders if av.irads() => crate::f117::pages::ORD,
            Page::Orders | Page::Weapons => Format::Sms,
            Page::Map if !av.offered(Format::Map) => Format::Hsd,
            Page::Waypoints | Page::Map => Format::Map,
            Page::Tactical => Format::Hsd,
            Page::Camera => Format::Tgp,
        }
    }

    /// The aircraft's displays cannot show the page (its steps are skipped): the F-4E's radar
    /// scopes, with the modern avionics, show only the radar's and the pod's pictures; the A-6's
    /// and the F-14's seats have no MFDs (their own displays show the pod's picture).
    fn no_page(&self, page: Page) -> bool {
        (!self.screens && page != Page::Camera)
            || self.mfd.modern
                && self.mfd.av.bare
                && !crate::avionics::AvionicsState::scope_format(self.page_format(page))
    }

    /// The page is up, or the aircraft cannot show it (its step is done).
    fn shows(&self, page: Page) -> bool {
        self.page(page).is_some() || self.no_page(page)
    }

    /// The MFD showing a page (None: not shown).
    fn page(&self, page: Page) -> Option<MfdSide> {
        let m = self.mfd;
        if m.modern {
            let av = &m.av;
            let format = self.page_format(page);
            let shown = av.shown(format);
            return match (page, format) {
                (Page::Orders, Format::Sms) => shown.filter(|_| av.sms_ord),
                (Page::Weapons, _) => shown.filter(|_| !av.sms_ord),
                (Page::Waypoints, _) => shown.filter(|_| av.map_way),
                (Page::Map, Format::Map) => shown.filter(|_| !av.map_way),
                _ => shown,
            };
        }
        let (side, shown) = match page {
            Page::Orders => (MfdSide::Right, m.right == RightMfd::Ord),
            Page::Weapons => (MfdSide::Right, m.right == RightMfd::Wpn),
            Page::Waypoints => (MfdSide::Right, m.right == RightMfd::Way),
            Page::Tactical => (MfdSide::Left, m.left == LeftMfd::Tac),
            Page::Map => (MfdSide::Left, m.left == LeftMfd::Map),
            Page::Camera => (MfdSide::Right, m.right == RightMfd::Camera),
        };
        shown.then_some(side)
    }

    /// The button that shows a page: with the modern avionics the format's own button when the
    /// format shows (ORD, WPN, WAY; WAY again back to the map), else the format's button (on
    /// the MFD `page_side` names; the camera's on the right one, if any). The page's key when
    /// no button shows it: the F-117A's orders (but the format menu's), a page on a format the
    /// aircraft has not (the waypoints without a MAP format).
    fn page_button(&self, page: Page) -> Target {
        if !self.mfd.modern {
            return Target::Effect(match page {
                Page::Tactical => Effect::LeftPage(LeftMfd::Tac),
                Page::Map => Effect::LeftPage(LeftMfd::Map),
                p => Effect::Action(page_key(p)),
            });
        }
        let av = &self.mfd.av;
        let format = self.page_format(page);
        if (page == Page::Orders && av.irads()) || !av.offered(format) {
            return Target::Effect(Effect::Action(page_key(page)));
        }
        let (right, camera) =
            (page_side(av), if av.mfds == 1 { MfdSide::Left } else { MfdSide::Right });
        let (own, side) = match page {
            Page::Orders => (Some(MfdCmd::Sms(true)), right),
            Page::Weapons => (Some(MfdCmd::Sms(false)), right),
            Page::Waypoints => (Some(MfdCmd::MapWay), right),
            Page::Tactical => (None, MfdSide::Left),
            Page::Map => ((format == Format::Map).then_some(MfdCmd::MapWay), MfdSide::Left),
            Page::Camera => (None, camera),
        };
        match own {
            Some(cmd) if av.shown(format).is_some() => Target::Cmd(cmd),
            _ => format_button(self.mfd, side, format, page_key(page)),
        }
    }

    /// The display showing a page.
    fn page_display(&self, page: Page) -> Target {
        self.page(page).map_or(Target::None, |side| match page {
            Page::Camera => Target::CamDisplay(side_role(side)),
            _ => Target::Display(side_role(side)),
        })
    }

    /// The map draws the route by itself: the modern MAP format, the hires classic map (the DOS
    /// era map only with the WAY page up).
    fn route_on_map(&self) -> bool {
        self.mfd.modern || self.mfd.hires
    }

    /// The map, else the button that shows it.
    fn route_display(&self) -> Target {
        if self.no_page(Page::Map) {
            return Target::None;
        }
        match self.page_display(Page::Map) {
            Target::None => self.page_button(Page::Map),
            t => t,
        }
    }

    /// The route on the map: the map, then with the DOS era map the WAY page (which draws the
    /// route on it), then the map itself.
    fn route_way(&self) -> Target {
        if self.no_page(Page::Map) {
            Target::None
        } else if self.page(Page::Map).is_none() {
            self.page_button(Page::Map)
        } else if !self.route_on_map() && self.page(Page::Waypoints).is_none() {
            self.page_button(Page::Waypoints)
        } else {
            self.page_display(Page::Map)
        }
    }

    /// The display showing the way: the TAC page, else the map.
    fn way_display(&self) -> Target {
        match self.page_display(Page::Tactical) {
            Target::None => self.page_display(Page::Map),
            t => t,
        }
    }
}

/// Whose step it is: the pilot's, the other seat's (the player at the RIO's, the weapon systems
/// officer's, the bombardier/navigator's or a gunner's place: the AI pilot flies, takes off and
/// lands), or either's.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Seats {
    Any,
    Pilot,
    Crew,
}

impl Seats {
    /// The step is for the seat the player is in (`crew`: the other seat).
    fn fits(self, crew: bool) -> bool {
        match self {
            Seats::Any => true,
            Seats::Pilot => !crew,
            Seats::Crew => crew,
        }
    }
}

struct Step {
    only: fn(Flight) -> bool,
    seat: Seats,
    phase: &'static str,
    /// `{target}` (`{TARGET}`) is the leg's objective, `{name}` what it is ("the next target",
    /// "the landing base": the lesson never names a real target or place), `{weapon}` the store
    /// to use, `{why}` why that one, `{how}` how it is used (its range and height, the loadout
    /// editor's facts, one per line after the text; nothing for the gun).
    title: &'static str,
    detail: &'static str,
    keys: &'static [Action],
    target: fn(&Ctx) -> Target,
    done: fn(&Ctx) -> bool,
}

const TAKEOFF: &str = "TAKEOFF";
/// The displays to discover, on a long enough cruise.
const CRUISE: &str = "CRUISE";
const OBJECTIVE: &str = "{TARGET}";
const RETURN: &str = "RETURN";
const LANDING: &str = "LANDING";

/// From the runway to the climb, clean (gear and flaps up).
static DEPARTURE: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        Step {
            only: wings,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Flaps down",
            detail: "Flaps down: more lift at low speed, so the aircraft takes off sooner and \
                     with a shorter run",
            keys: &[Flaps],
            target: |_| T::Action(Flaps),
            done: |c| c.a.flaps || !c.a.on_ground,
        },
        Step {
            only: takeoff_run,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Full throttle",
            detail: "The engine runs: push the throttle to full power for the takeoff run",
            keys: &[ThrottleMax, ThrottleUp],
            target: |_| T::Throttle,
            done: |c| c.a.set_thrust >= TAKEOFF_POWER || !c.a.on_ground,
        },
        Step {
            only: catapult,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Full throttle",
            detail: "On the catapult, push the throttle all the way: it fires at full power only",
            keys: &[ThrottleMax, ThrottleUp],
            target: |_| T::Throttle,
            done: |c| c.a.set_thrust >= FULL_POWER || !c.a.on_ground,
        },
        Step {
            only: takeoff_run,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Rotate at {rotate}",
            detail: "Pull the stick back gently until the aircraft leaves the ground, then climb",
            keys: &[PitchUp],
            target: |_| T::Stick,
            done: |c| !c.a.on_ground,
        },
        Step {
            only: vertical,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Nozzles to the hover stop",
            detail: "The nozzle lever to the hover stop: the thrust points straight down, for a \
                     vertical takeoff",
            keys: &[NozzleHover, NozzleDown],
            target: |_| T::Nozzle,
            done: |c| c.nozzles_down() || !c.a.on_ground,
        },
        Step {
            only: vertical,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Vertical takeoff",
            detail: "Full power: the aircraft lifts off at about 90 % thrust. Climb straight up, \
                     clear of what stands around",
            keys: &[ThrottleMax, ThrottleUp],
            target: |_| T::Throttle,
            done: |c| !c.a.on_ground,
        },
        Step {
            only: catapult,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Catapult launch",
            detail: "At full power the shooter's signal, then the catapult throws the aircraft off \
                     the bow faster than it stalls: pull the stick back gently and climb",
            keys: &[PitchUp],
            target: |_| T::Stick,
            done: |c| !c.a.on_ground,
        },
        Step {
            only: helicopters,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Lift off",
            detail: "Raise the collective until the helicopter leaves the ground",
            keys: &[ThrottleUp],
            target: |_| T::Throttle,
            done: |c| !c.a.on_ground,
        },
        Step {
            only: gear,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Gear up",
            detail: "Once climbing: the gear out is slow and seen by the radars",
            keys: &[Gear],
            target: |_| T::Action(Gear),
            done: |c| !c.a.gear_down,
        },
        Step {
            only: vertical,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Nozzles aft",
            detail: "Ease the nozzles aft a notch at a time as the speed builds and the wings take \
                     over, then fully aft: a jet again",
            keys: &[NozzleAft, NozzleFullAft],
            target: |_| T::Nozzle,
            done: |c| c.a.nozzle_lever <= 0.0,
        },
        Step {
            only: jets,
            seat: Seats::Pilot,
            phase: TAKEOFF,
            title: "Flaps up",
            detail: "Reduces the drag for the climb and the cruise",
            keys: &[Flaps],
            target: |_| T::Action(Flaps),
            done: |c| !c.a.flaps,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: TAKEOFF,
            title: "The pilot takes off",
            detail: "In the other seat the AI pilot flies: the takeoff, the route, the attack runs \
                     and the landing. Yours are the displays, the sensor (the stick slews it), the \
                     lock and the weapons. The in-flight menu's PILOT'S SEAT takes you back",
            keys: &[Menu],
            target: |_| T::None,
            done: |c| !c.a.on_ground,
        },
    ]
};

/// The way to an objective, before anything else: the waypoint, then the autopilot (hands off,
/// for the displays to discover).
static OBJECTIVE_ROUTE: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Waypoint to the {target}",
            detail: "The autopilot and the steering on {sight} lead to the current waypoint: step \
                     to the one leading to {name}",
            keys: &[NextWaypoint, LastWaypoint],
            target: |c| T::Waypoint(if c.leg.past { LastWaypoint } else { NextWaypoint }),
            done: |c| c.leg.on_route || c.leg.near || c.leg.over,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: OBJECTIVE,
            title: "Waypoint to the {target}",
            detail: "The AI pilot flies to the current waypoint: step to the one leading to {name} \
                     (the radio menu's crew orders send him there too)",
            keys: &[NextWaypoint, LastWaypoint, RadioMenu],
            target: |c| T::Waypoint(if c.leg.past { LastWaypoint } else { NextWaypoint }),
            done: |c| c.leg.on_route || c.leg.near || c.leg.over,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Autopilot to the {target}",
            detail: "Flies the waypoints to {name}, hands off: time to look at the displays. Any \
                     stick input takes the controls back",
            keys: &[Autopilot],
            target: |_| T::Action(Autopilot),
            done: |c| {
                c.a.autopilot_alt > 0.0 || c.a.damage.autopilot_failed || c.leg.near || c.leg.over
            },
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Autopilot out of order",
            detail: "Avionics damage: fly by hand to {name}, the steerpoint diamond on {sight} \
                     shows the way",
            keys: &[],
            target: |_| T::Stick,
            done: |c| !c.a.damage.autopilot_failed || c.leg.near || c.leg.over,
        },
    ]
};

/// The first of the orders' steps in `DISCOVERY`.
const ORDERS: usize = 7;

/// The displays to discover while the autopilot flies, each once in the flight, in the order of
/// the story: the flight plan on a cruise long enough (`leisure`): where to go (the map, the
/// route on it and the same route as a list: the distance and the time to each waypoint), what
/// is around (the tactical page and its zoom); then what to do (the orders, from `ORDERS` on:
/// before the first target however short the way, to choose the weapon next). Not done on the
/// way, they come on the next one. The route on the map before the list where the map draws it
/// by itself, after it on the DOS era map (only with the WAY page up).
static DISCOVERY: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "Map page",
            detail: "Where to go: the map shows the land around, the airbases and the enemy \
                     radars",
            keys: &[Maps],
            target: |c| c.page_button(Page::Map),
            done: |c| c.shows(Page::Map),
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "The route on the map",
            detail: "The lines join the waypoints: from the takeoff to the targets, then back to \
                     the landing base. The autopilot flies them one after the other",
            keys: &[],
            target: |c| c.route_display(),
            done: |c| {
                c.dwell >= LOOK_SECONDS || c.clicked || !c.route_on_map() || c.no_page(Page::Map)
            },
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "Waypoint page",
            detail: "The flight plan: the waypoints of the route, one after the other",
            keys: &[SelectWaypoint],
            target: |c| c.page_button(Page::Waypoints),
            done: |c| c.shows(Page::Waypoints),
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "The waypoint list",
            detail: "Each line is a leg of the route, in order: its distance (from the aircraft, \
                     then from the waypoint before), the time to fly it and the estimated time \
                     of arrival (ETA)",
            keys: &[],
            target: |c| match c.page_display(Page::Waypoints) {
                T::None => c.page_button(Page::Waypoints),
                t => t,
            },
            done: |c| c.dwell >= LOOK_SECONDS || c.clicked || c.no_page(Page::Waypoints),
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "The route on the map",
            detail: "With the waypoint page up, the map joins the waypoints with lines: from the \
                     takeoff to the targets, then back to the landing base. The autopilot flies \
                     them one after the other",
            keys: &[],
            target: |c| c.route_display(),
            done: |c| {
                c.dwell >= LOOK_SECONDS || c.clicked || c.route_on_map() || c.no_page(Page::Map)
            },
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "Tactical page",
            detail: "What is around the aircraft: the enemy radars and the circles they see in, \
                     the aircraft, the targets",
            keys: &[Maps],
            target: |c| c.page_button(Page::Tactical),
            done: |c| c.shows(Page::Tactical),
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: CRUISE,
            title: "Zoom in and out",
            detail: "The zoom buttons (+ and -, RNG- and RNG+ on a modern MFD) zoom the page in \
                     and out: try them",
            keys: &[MapZoomIn, MapZoomOut],
            target: |_| T::Zoom,
            done: |c| c.zoomed || c.no_page(Page::Tactical),
        },
        Step {
            only: objective,
            seat: Seats::Any,
            phase: CRUISE,
            title: "Mission orders page",
            detail: "The orders name the primary and the secondary targets: find out what each \
                     one is (a ship, a radar, a bridge, aircraft...) to choose the weapon for it",
            keys: &[MissionOrders],
            target: |c| c.page_button(Page::Orders),
            done: |c| c.shows(Page::Orders),
        },
        Step {
            only: objective,
            seat: Seats::Any,
            phase: CRUISE,
            title: "Read your orders",
            detail: "Familiarize yourself with each of the objectives: \
                     each kind of target has the weapons that fit it",
            keys: &[],
            target: |c| match c.page_display(Page::Orders) {
                T::None => c.page_button(Page::Orders),
                t => t,
            },
            done: |c| c.dwell >= LOOK_SECONDS || c.clicked || c.no_page(Page::Orders),
        },
    ]
};

/// An objective, from the store to the way out: looked at again from its route's first step
/// every frame (`over`: done, or no longer possible, ends the steps up to the way out).
static OBJECTIVE_STEPS: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        // The orders read, the store for this target, before the cruise; with the realistic
        // avionics at the attack mode, where it can be selected. Once chosen its page is no
        // longer asked for (the classic camera, later, shares its MFD).
        Step {
            only: stores,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Weapons page",
            detail: "Shows the stores on board and the selected one, to choose the one for {name}",
            keys: &[Ordnance],
            target: |c| c.page_button(Page::Weapons),
            done: |c| c.shows(Page::Weapons) || c.best_selected() || c.store_waits() || c.leg.over,
        },
        Step {
            only: stores,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Select the {weapon}",
            detail: "{why}",
            keys: &[SelectWeapon],
            target: |_| T::Action(SelectWeapon),
            done: |c| c.best_selected() || c.store_waits() || c.leg.over,
        },
        // Faster time only for a long cruise, once ready: normal time is asked for before the
        // target (an alert), the farther out the faster time runs.
        Step {
            only: all,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Time acceleration",
            detail: "Press TIME to speed up the cruise to {name}: each press runs time faster \
                     (ACCEL, ACCEL x2, ACCEL x3), and it stops by itself on a threat. Before the \
                     target, turn it off",
            keys: &[TimeAccel],
            target: |_| T::Effect(Effect::TimeToggle),
            done: |c| c.passed || c.accel || !c.leg.long_way || c.leg.over,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Fly to the {target}",
            detail: "Head for {name}: on the map, the line of the waypoints shows the way. \
                     {Ready} out, getting ready for it",
            keys: &[Maps, SelectWaypoint],
            target: |c| c.route_way(),
            done: |c| c.leg.ready || c.leg.near || c.leg.over,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: OBJECTIVE,
            title: "The pilot flies to the {target}",
            detail: "The AI pilot flies the waypoints to {name}: on the map, the line of the \
                     waypoints shows the way (the radio menu's crew orders send him straight \
                     there). {Ready} out, getting ready for it",
            keys: &[Maps, RadioMenu],
            target: |c| c.route_way(),
            done: |c| c.leg.ready || c.leg.near || c.leg.over,
        },
        // 50 km out, the autopilot still on: the threats around the target and the camera on it.
        Step {
            only: all,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Tactical page",
            detail: "Shows the threats around {name} and the way to it, for the run",
            keys: &[Maps],
            target: |c| c.page_button(Page::Tactical),
            done: |c| c.passed || c.shows(Page::Tactical) || c.leg.over,
        },
        // The attack mode before the camera, the mode brings its own formats back (the camera's
        // page is then chosen in it, and stays).
        Step {
            only: air,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Air-to-air mode",
            detail: "AIR mode: the aircraft and the missile cues on {sight}",
            keys: &[HudMode],
            target: |_| T::Effect(Effect::HudMode(1)),
            done: |c| c.hud.mode == Hud::Air || c.leg.over,
        },
        Step {
            only: ground,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Air-to-ground mode",
            detail: "GND mode: the ground targets and the weapon cues on {sight}",
            keys: &[HudMode],
            target: |_| T::Effect(Effect::HudMode(2)),
            done: |c| c.hud.mode == Hud::Gnd || c.leg.over,
        },
        Step {
            only: sighted,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Target camera",
            detail: "The tracking camera, ahead: its display shows {name} as you close in (a \
                     photo counts with it in the picture)",
            keys: &[CamAhead],
            target: |c| c.page_button(Page::Camera),
            done: |c| {
                c.page(Page::Camera).is_some() && (c.mfd.modern || c.mfd.cam_dir == CamDir::Ahead)
                    || c.leg.over
            },
        },
        Step {
            only: sighted,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Camera zoom",
            detail: "The camera may already be zoomed in: its zoom button steps through AUTO \
                     (set by the range), then 1X up to 20X; its keys zoom in and out a step at a \
                     time",
            keys: &[CameraZoomIn, CameraZoomOut],
            target: |_| T::CamZoom,
            done: |c| c.passed || c.zoomed || c.dwell >= LOOK_SECONDS || c.leg.over,
        },
        Step {
            only: sighted,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Approach the {target}",
            detail: "Keep on towards {name}, the camera on it: {attack} out, getting ready for \
                     the run",
            keys: &[],
            target: |c| match c.page_display(Page::Camera) {
                T::None => c.way_display(),
                t => t,
            },
            done: |c| c.leg.near || c.leg.over,
        },
        // 30 km out, getting ready for the attack: slower, the lock (the attack mode came before
        // the camera); about 15 km out, the target locked, the autopilot off. 10 km out, the
        // run.
        Step {
            only: run_slower,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Slow down",
            detail: "Throttle back to about 400 knots: more time to aim, and a lower EMV",
            keys: &[ThrottleDown],
            target: |_| T::Throttle,
            done: |c| c.knots() <= SLOW_KNOTS || c.leg.close || c.leg.over,
        },
        Step {
            only: ground,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Designate the {target}",
            detail: "Lock {name}: a box frames it on {sight}",
            keys: &[DesignateTarget, NearestTarget, SelectTarget],
            target: |_| T::Action(DesignateTarget),
            done: |c| c.leg.locked || c.leg.over || c.leg.hands && c.a.autopilot_alt > 0.0,
        },
        Step {
            only: gunship_attack,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Pod on the {target}",
            detail: "On the TGP page, CZ cues the pod to the steerpoint: slew it onto the vehicles \
                     of {name}, it snaps onto one. The guns fire where it looks",
            keys: &[],
            target: |_| T::Cmd(MfdCmd::TgpCz),
            done: |c| c.pod_on_ground() || c.leg.over,
        },
        Step {
            only: air,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Lock the {target}",
            detail: "Lock {name}, the nearest aircraft first: a box frames it on {sight}",
            keys: &[NearestTarget, SelectTarget],
            target: |c| {
                if c.nearest_misses() {
                    T::Effect(Effect::Action(SelectTarget))
                } else {
                    T::Action(NearestTarget)
                }
            },
            done: |c| c.leg.locked || c.leg.over || c.leg.hands && c.a.autopilot_alt > 0.0,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Autopilot off",
            detail: "About 15 km from {name}: fly by hand for the attack, the autopilot \
                     would turn to the next waypoint about 8 km from it",
            keys: &[Autopilot],
            target: |_| T::Action(Autopilot),
            done: |c| c.a.autopilot_alt <= 0.0 || !c.leg.hands || c.leg.over,
        },
        // 10 km out: the run itself.
        Step {
            only: |f| !f.gunship && sighted(f),
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Close in",
            detail: "Keep on towards {name}, ready: the shot comes once in range (the cue on \
                     {sight}), at the latest about 10 km from it{how}",
            keys: &[],
            target: |c| c.page_display(Page::Camera),
            done: |c| c.leg.close || c.leg.in_zone || c.leg.over,
        },
        Step {
            only: jet_strike,
            seat: Seats::Crew,
            phase: OBJECTIVE,
            title: "The pilot's bomb run",
            detail: "With {name} locked, the AI pilot flies over it and releases the bombs \
                     (free-fall or laser-guided) himself; keep the lock until they hit. Another \
                     store is yours to fire, in range{how}",
            keys: &[DesignateTarget],
            target: |c| c.page_display(Page::Camera),
            done: |c| c.leg.close || c.leg.in_zone || c.leg.over,
        },
        Step {
            only: jet_intercept,
            seat: Seats::Crew,
            phase: OBJECTIVE,
            title: "The pilot attacks",
            detail: "With {name} locked, the AI pilot flies at it and fires a missile from inside \
                     its launch zone; you can fire too{how}",
            keys: &[FireWeapon],
            target: |_| T::None,
            done: |c| c.leg.close || c.leg.in_zone || c.leg.over,
        },
        Step {
            only: crew_run,
            seat: Seats::Crew,
            phase: OBJECTIVE,
            title: "Close in",
            detail: "The AI pilot flies on towards {name}: the shot is yours, once in range \
                     (at the latest about 10 km from it){how}",
            keys: &[],
            target: |c| c.page_display(Page::Camera),
            done: |c| c.leg.close || c.leg.in_zone || c.leg.over,
        },
        Step {
            only: bay,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Open the {bay}",
            detail: "Only now: the {weapon} leaves with the {bay} open only, and open it is seen \
                     by the radars",
            keys: &[BayDoors],
            target: |_| T::Action(BayDoors),
            done: |c| c.a.bay_open || !c.leg.doors || c.leg.over,
        },
        // The hunt from the pilot's seat: the MAD and his own torpedo release (the buoys and the
        // sonar are the sensor operator's).
        Step {
            only: hunt,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "The hunt",
            detail: "The submarine is somewhere round the datum, a few km off. The buoys, the sonar \
                     and the torpedo's program are the sensor operator's: the in-flight menu's \
                     GUNNER'S SEAT takes you to his console, the AI flying. From here, the MAD \
                     and your own torpedo release hunt it",
            keys: &[Menu],
            target: |_| T::None,
            done: |c| c.passed || c.dwell >= LOOK_SECONDS || c.leg.over,
        },
        Step {
            only: hunt,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "MAD down",
            detail: "On the MAD page, MAD lowers the bird (at most 120 knots): it feels a \
                     submarine's steel within some 700 m, flown at most 300 ft over the sea",
            keys: &[],
            target: |_| T::None,
            done: |c| c.hunt.mad || c.hunt.fix || c.leg.over,
        },
        Step {
            only: hunt,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "MAD runs",
            detail: "Low and straight, under 300 ft at 60 to 100 knots, crossing runs over the \
                     datum (a cloverleaf): a pass over the submarine drops a mark, a red cross on \
                     the map",
            keys: &[],
            target: |_| T::Stick,
            done: |c| c.hunt.fix || c.leg.over,
        },
        Step {
            only: hunt,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Drop the {weapon}",
            detail: "Over the mark, at most 300 ft and 100 knots, release it: it searches and \
                     homes by itself. Again after a miss{how}",
            keys: &[FireWeapon],
            target: |_| T::Stick,
            done: |c| c.leg.over || c.leg.best.is_none(),
        },
        Step {
            only: gunship_attack,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Orbit the {target}",
            detail: "The guns fire off the left wing only: pass {name} on your left and roll into a \
                     left turn round it, 2 to 4 km out, about 30 degrees of bank, at 6,000 to \
                     10,000 ft. They bear when the TGP's gimbal scope turns green (IN RNG on \
                     {sight})",
            keys: &[RollLeft],
            target: |_| T::Stick,
            done: |c| c.guns_bear() || c.leg.over,
        },
        Step {
            only: gunship_attack,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Fire the side guns",
            detail: "Hold the trigger: the 40 mm on the lighter vehicles, the 105 mm on the tanks \
                     (weapon select changes guns). Keep the bank steady, wider if the cross drifts \
                     below the box, tighter above; then the pod onto the next vehicle, until \
                     {name} is destroyed",
            keys: &[FireWeapon, SelectWeapon],
            target: |_| T::Stick,
            done: |c| c.leg.over || !c.guns_left(),
        },
        Step {
            only: destroy,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Fire the {weapon}",
            detail: "In range (the cue on {sight}), release it; again until {name} is destroyed{how}",
            keys: &[FireWeapon],
            target: |_| T::Stick,
            done: |c| c.leg.over || c.leg.best.is_none(),
        },
        Step {
            only: air,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Fire the {weapon}",
            detail: "In range (the cue on {sight}), launch it; again until {name} goes down{how}",
            keys: &[FireWeapon],
            target: |_| T::Stick,
            done: |c| c.leg.over || c.leg.best.is_none(),
        },
        Step {
            only: photo,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Take the photo",
            detail: "Nose on {name}, close enough (the cue on {sight}): the trigger takes a \
                     frame{how}",
            keys: &[FireWeapon],
            target: |_| T::Stick,
            done: |c| c.leg.over || c.leg.best.is_none(),
        },
        Step {
            only: supplies,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Drop the supplies",
            detail: "Press the trigger over the radio beacon, when DROP SUPPLIES NOW shows on \
                     {sight}",
            keys: &[FireWeapon],
            target: |_| T::Stick,
            done: |c| c.leg.over || c.leg.best.is_none(),
        },
        Step {
            only: land_gear,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Gear down",
            detail: "Lower the gear for the landing at {name}",
            keys: &[Gear],
            target: |_| T::Action(Gear),
            done: |c| c.a.gear_down || c.leg.over,
        },
        Step {
            only: land_jets,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Land at the {target}",
            detail: "Touch down at {name} and stop until the cargo is unloaded",
            keys: &[Brakes],
            target: |_| T::Display(CanvasRole::Approach),
            done: |c| c.leg.over,
        },
        Step {
            only: land_helicopters,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Land at the {target}",
            detail: "Set down within 500 m of {name} and stay until the troops are out",
            keys: &[ThrottleDown],
            target: |_| T::Throttle,
            done: |c| c.leg.over,
        },
        Step {
            only: |f| f.aim == Some(Aim::Land),
            seat: Seats::Crew,
            phase: OBJECTIVE,
            title: "Land at the {target}",
            detail: "The AI pilot does not land there: take his seat (the in-flight menu's \
                     PILOT'S SEAT) to land at {name}",
            keys: &[Menu],
            target: |_| T::None,
            done: |c| c.leg.over,
        },
        Step {
            only: land_jets,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Take off again",
            detail: "Flaps down, then full throttle, rotate at {rotate} and climb",
            keys: &[Flaps, ThrottleMax, PitchUp],
            target: |c| {
                if !c.a.flaps {
                    T::Action(Flaps)
                } else if c.a.set_thrust < TAKEOFF_POWER {
                    T::Throttle
                } else {
                    T::Stick
                }
            },
            done: |c| !c.a.on_ground,
        },
        Step {
            only: land_helicopters,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Lift off",
            detail: "Raise the collective: on to the next leg",
            keys: &[ThrottleUp],
            target: |_| T::Throttle,
            done: |c| !c.a.on_ground,
        },
        Step {
            only: land_gear,
            seat: Seats::Pilot,
            phase: OBJECTIVE,
            title: "Gear up",
            detail: "Once climbing: the gear out is slow and seen by the radars",
            keys: &[Gear],
            target: |_| T::Action(Gear),
            done: |c| !c.a.gear_down,
        },
        Step {
            only: bay,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Close the {bay}",
            detail: "Close it: open, it is seen by the radars",
            keys: &[BayDoors],
            target: |_| T::Action(BayDoors),
            done: |c| !c.a.bay_open || c.jammed,
        },
        Step {
            only: attack,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Navigation mode",
            detail: "NAV mode: the steering to the next waypoint on {sight}",
            keys: &[HudMode],
            target: |_| T::Effect(Effect::HudMode(0)),
            done: |c| c.hud.mode == Hud::Nav,
        },
    ]
};

/// The way home after the last objective.
static RETURN_ROUTE: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: RETURN,
            title: "Waypoint to the landing base",
            detail: "The autopilot and the steering on {sight} lead to the current waypoint: step \
                     to the one leading to {name}",
            keys: &[NextWaypoint, LastWaypoint],
            target: |_| T::Waypoint(NextWaypoint),
            done: |c| c.leg.on_route || c.leg.near,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: RETURN,
            title: "Waypoint to the landing base",
            detail: "The AI pilot flies to the current waypoint: step to the one leading to {name} \
                     (the radio menu's crew orders send him home too)",
            keys: &[NextWaypoint, LastWaypoint, RadioMenu],
            target: |_| T::Waypoint(NextWaypoint),
            done: |c| c.leg.on_route || c.leg.near,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: RETURN,
            title: "Autopilot to the landing base",
            detail: "Flies the waypoints to {name}; any stick input takes the controls back",
            keys: &[Autopilot],
            target: |_| T::Action(Autopilot),
            done: |c| c.a.autopilot_alt > 0.0 || c.a.damage.autopilot_failed || c.leg.near,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: RETURN,
            title: "Autopilot out of order",
            detail: "Avionics damage: fly by hand to {name}, the steerpoint diamond on {sight} \
                     shows the way",
            keys: &[],
            target: |_| T::Stick,
            done: |c| !c.a.damage.autopilot_failed || c.leg.near,
        },
    ]
};

/// From the cruise home to the stop after landing.
static RETURN_STEPS: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        Step {
            only: all,
            seat: Seats::Any,
            phase: RETURN,
            title: "Time acceleration",
            detail: "Press TIME to speed up the way home: each press runs time faster, and it \
                     stops by itself on a threat. Before the landing, turn it off",
            keys: &[TimeAccel],
            target: |_| T::Effect(Effect::TimeToggle),
            done: |c| c.passed || c.accel || !c.leg.long_way,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: RETURN,
            title: "Fly to the landing base",
            detail: "The autopilot flies to {name}: on the map, the line of the waypoints shows the \
                     way. About 20 km out, the landing begins",
            keys: &[Maps, SelectWaypoint],
            target: |c| c.route_way(),
            done: |c| c.leg.near,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: RETURN,
            title: "The pilot flies home",
            detail: "The AI pilot flies to {name} and lands there: on the map, the line of the \
                     waypoints shows the way",
            keys: &[Maps, SelectWaypoint],
            target: |c| c.route_way(),
            done: |c| c.leg.near,
        },
        Step {
            only: runway,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "ILS",
            detail: "Press ILS: once the runway is ahead, two steering bars show on {sight}, the \
                     upright one for the centreline, the level one for the 3 degree glide path. \
                     Until then the steerpoint diamond leads to it",
            keys: &[Ils],
            target: |_| T::Action(Ils),
            done: |c| c.mfd.ils,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Autopilot off",
            detail: "Fly the approach by hand: the autopilot holds the altitude, the landing is \
                     yours",
            keys: &[Autopilot],
            target: |_| T::Action(Autopilot),
            done: |c| c.a.autopilot_alt <= 0.0 || c.a.on_ground,
        },
        Step {
            only: wings,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Reduce the throttle",
            detail: "Slow down for the approach, below 250 knots; the final speed is the one that \
                     shows the green circle (on speed)",
            keys: &[ThrottleDown, ThrottleIdle],
            target: |_| T::Throttle,
            done: |c| c.a.set_thrust <= 60.0,
        },
        Step {
            only: gear,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Gear down",
            detail: "Lower the gear: the gear lights turn green once it is down",
            keys: &[Gear],
            target: |_| T::Action(Gear),
            done: |c| c.a.gear_down,
        },
        Step {
            only: wings,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Flaps down",
            detail: "For the landing: more lift and about 20 % lower stall speed, so a lower and \
                     safer approach speed",
            keys: &[Flaps],
            target: |_| T::Action(Flaps),
            done: |c| c.a.flaps,
        },
        Step {
            only: runway,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Touch down",
            detail: "Fly the flight path marker (the circle with wings) to where the two ILS bars \
                     cross, keeping the green circle (on speed); over the threshold, throttle \
                     back and flare gently",
            keys: &[],
            target: |_| T::Display(CanvasRole::Approach),
            done: |c| c.a.on_ground && c.a.has_flown,
        },
        Step {
            only: deck,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Touch down on the deck",
            detail: "No ILS bars on a carrier: line up with the angled deck (about 9 degrees left \
                     of the bow) and fly the meatball, the lens on its left edge, down the 3.5 \
                     degree glide slope (the amber ball level with the green lights), on speed. \
                     No flare: a wire catches the aircraft as it touches and stops it",
            keys: &[],
            target: |_| T::Display(CanvasRole::Approach),
            done: |c| c.a.on_ground && c.a.has_flown,
        },
        Step {
            only: vertical,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Nozzles down",
            detail: "Slow down with the nozzles at the braking stop (the lever pulled all the way), \
                     then over {name} below 50 knots, the nozzles at the hover stop",
            keys: &[NozzleDown, NozzleHover],
            target: |_| T::Nozzle,
            done: |c| c.nozzles_down() && c.knots() < HOVER_KNOTS || c.a.on_ground,
        },
        Step {
            only: vertical,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Vertical landing",
            detail: "Hovering over a flat spot (the deck, a road, a field: any one counts), lower \
                     the power gently until the wheels touch",
            keys: &[ThrottleDown],
            target: |_| T::Throttle,
            done: |c| c.a.on_ground && c.a.has_flown,
        },
        Step {
            only: helicopters,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Land",
            detail: "Slow to a hover over {name}, then lower the collective gently",
            keys: &[ThrottleDown],
            target: |_| T::Throttle,
            done: |c| c.a.on_ground && c.a.has_flown,
        },
        Step {
            only: runway,
            seat: Seats::Pilot,
            phase: LANDING,
            title: "Brakes",
            detail: "Down: throttle to idle and hold BRAKE to stop on the runway (in the air it is \
                     the speed brake: not before the touchdown)",
            keys: &[Brakes, ThrottleIdle],
            target: |_| T::Action(Brakes),
            done: |c| c.a.on_ground && (c.a.brakes || c.knots() < 5.0),
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: LANDING,
            title: "The pilot lands",
            detail: "The AI pilot flies the approach and lands. To land yourself, take his seat: \
                     the in-flight menu's PILOT'S SEAT",
            keys: &[Menu],
            target: |_| T::None,
            done: |c| c.a.on_ground && c.a.has_flown && c.knots() < 5.0,
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: LANDING,
            title: "Mission complete",
            detail: "The tutorial is over. The in-flight menu switches it off",
            keys: &[Menu],
            target: |_| T::None,
            done: |_| false,
        },
    ]
};

const DANGER: &str = "DANGER";
/// At a console, not the cockpit.
const CREW: &str = "CREW";
const THREAT: &str = "THREAT";
/// A lasting state: shown for `WARNING_SECONDS` each time it begins, then the lesson again.
const WARNING: &str = "WARNING";

/// The dangers, threats and warnings, and normal time near the objective, shown before the
/// lesson's step while they last (`done`: over), the first one that applies. A stick input to
/// evade takes the autopilot off: the lesson asks for it again afterwards.
static ALERTS: &[Step] = {
    use Action::*;
    use Target as T;
    &[
        // A console (the AC-130 gunner's, the MH-60R sensor operator's) has its own screen: the
        // lesson waits in the cockpit.
        // The gunship's gunner's console: the AI pilot flies the route, then a left-hand orbit
        // round where the pod looks (`gunner::Orbit`); the pod and the guns are the player's.
        Step {
            only: gunship,
            seat: Seats::Crew,
            phase: CREW,
            title: "The gunner's console",
            detail: "The AI pilot flies the waypoints to {name}. The big screen is the pod's \
                     picture: the hand controller (the stick, the keypad's slew keys) slews it. \
                     The in-flight menu's PILOT'S SEAT takes you back to fly",
            keys: &[Menu],
            target: |_| T::None,
            done: |c| !c.console || c.leg.mode.is_some() && c.leg.near && !c.leg.over,
        },
        Step {
            only: gunship,
            seat: Seats::Crew,
            phase: CREW,
            title: "Pod on the {target}",
            detail: "Slew the pod onto the vehicles of {name}: it snaps onto one, and the AI pilot \
                     flies a left-hand orbit round where it looks",
            keys: &[],
            target: |_| T::None,
            done: |c| !c.console || c.pod_on_ground() || c.leg.over,
        },
        Step {
            only: gunship,
            seat: Seats::Crew,
            phase: CREW,
            title: "Fire the side guns",
            detail: "Once the guns bear (the gimbal scope green), hold the trigger: the 40 mm on the \
                     lighter vehicles, the 105 mm on the tanks (weapon select changes guns). Then \
                     the pod onto the next vehicle, until {name} is destroyed",
            keys: &[FireWeapon, SelectWeapon],
            target: |_| T::None,
            done: |c| !c.console || c.leg.over || !c.guns_left(),
        },
        // The MH-60R's sensor operator's console: the AI pilot flies the route (the operator's
        // own on the MAP page) and holds the dip hover asked for; the hunt is the player's.
        Step {
            only: hunt_console,
            seat: Seats::Crew,
            phase: CREW,
            title: "Drop a BT buoy",
            detail: "At the console the AI pilot flies the route to the datum, where the submarine \
                     was last reported. The keyset's BT drops a buoy where you are: some 25 s \
                     later it reports the layer's depth, which sound bends away from",
            keys: &[],
            target: |_| T::None,
            done: |c| !c.console || c.hunt.layer || c.hunt.bts == 0 || c.leg.over,
        },
        Step {
            only: hunt_console,
            seat: Seats::Crew,
            phase: CREW,
            title: "Lay the DIFARs",
            detail: "Round the datum, a few km apart: the DIFAR key drops one where you are, the \
                     MAP page's D at a point you touch. Each hears which way the submarine is. \
                     The SONAR page's HYD hangs the next ones DEEP, under a shallow layer",
            keys: &[],
            target: |_| T::None,
            done: |c| !c.console || c.hunt.difars >= 2 || c.hunt.difars_left == 0 || c.leg.over,
        },
        Step {
            only: hunt_console,
            seat: Seats::Crew,
            phase: CREW,
            title: "Mark the submarine",
            detail: "On the SONAR page drag the listening cursor along each waterfall: the trace \
                     that is not a ship's screws is the submarine. MARK it with one letter on two \
                     DIFARs or more: on the MAP page their bearings cross in a yellow ring",
            keys: &[],
            target: |_| T::None,
            done: |c| !c.console || c.hunt.fix || c.leg.over,
        },
        Step {
            only: hunt_console,
            seat: Seats::Crew,
            phase: CREW,
            title: "The torpedo",
            detail: "A waypoint on the ring (the MAP page) takes the AI pilot over it; HOVER asks \
                     him for a low hover (at most 300 ft and 100 knots to release). On the WPN \
                     page the Mk 54's program (a CIRCLE round a good fix, the depths round the \
                     layer), ARM, then RELEASE",
            keys: &[],
            target: |_| T::None,
            done: |c| !c.console || c.leg.over,
        },
        Step {
            only: |f| !f.gunship && !f.hunt,
            seat: Seats::Crew,
            phase: CREW,
            title: "At the console",
            detail: "The AI pilot flies the aircraft while you work the console. The lesson goes \
                     on in the pilot's seat: the in-flight menu's PILOT'S SEAT takes you back",
            keys: &[Menu],
            target: |_| T::None,
            done: |c| !c.console,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: DANGER,
            title: "Stall",
            detail: "Too slow to fly: lower the nose and add power until the STALL light goes out",
            keys: &[PitchDown, ThrottleMax],
            target: |_| T::Throttle,
            done: |c| c.a.on_ground || c.a.velocity >= c.a.stall_speed,
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: THREAT,
            title: "Radar-guided missile: chaff",
            detail: "Release chaff and turn hard away from the missile (in the other seat the \
                     AI pilot breaks); the ECM jams it from far enough, a decoy draws it away",
            keys: &[Chaff, Ecm, Decoy],
            target: |_| T::Action(Chaff),
            done: |c| !c.lights.rad_threat || c.countered.radar || c.stores.1 == 0,
        },
        Step {
            only: all,
            seat: Seats::Any,
            phase: THREAT,
            title: "Infrared missile: flares",
            detail: "Release flares and turn hard away from the missile (in the other seat the \
                     AI pilot breaks); the IR jammer jams it from far enough, a decoy draws it away",
            keys: &[Flare, IrJammer, Decoy],
            target: |_| T::Action(Flare),
            done: |c| !c.lights.ir_threat || c.countered.ir || c.stores.0 == 0,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: THREAT,
            title: "Evade the missile",
            detail: "Turn hard away and dive: once its smoke trail ends its motor is out and it \
                     slows down; a decoy draws it away",
            keys: &[Decoy],
            target: |c| {
                if c.stores.2 > 0 && !c.lights.decoy { T::Action(Decoy) } else { T::Stick }
            },
            done: |c| !c.lights.rad_threat && !c.lights.ir_threat,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: THREAT,
            title: "Evade the missile",
            detail: "The AI pilot turns hard away and dives; a decoy draws the missile away",
            keys: &[Decoy],
            target: |c| {
                if c.stores.2 > 0 && !c.lights.decoy { T::Action(Decoy) } else { T::None }
            },
            done: |c| !c.lights.rad_threat && !c.lights.ir_threat,
        },
        // Whatever the step: getting near with time running faster (60 km out with ACCEL, 75 at
        // x2, 90 at x3).
        Step {
            only: all,
            seat: Seats::Any,
            phase: OBJECTIVE,
            title: "Normal time",
            detail: "Getting near {name}: set the time back to normal, to get ready in time",
            keys: &[TimeNormal, TimeAccel],
            target: |_| T::Effect(Effect::TimeToggle),
            done: |c| !c.accel || !c.leg.time_back,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: WARNING,
            title: "In the other seat",
            detail: "The AI pilot flies the aircraft: the route, the attack runs, the evasion and \
                     the landing. Yours are the displays, the sensor (the stick slews it), the \
                     lock and the weapons; the radio menu's crew orders send the pilot \
                     elsewhere, the in-flight menu's PILOT'S SEAT takes you back",
            keys: &[RadioMenu, Menu],
            target: |_| T::None,
            done: |c| c.console || c.a.on_ground,
        },
        Step {
            only: ejects,
            seat: Seats::Pilot,
            phase: WARNING,
            title: "Fire on board",
            detail: "It drains fuel while the throttle is above idle: throttle back as far as you \
                     can and head home; with realistic damage it may blow up: be ready to eject",
            keys: &[ThrottleIdle, Eject],
            target: |_| T::Throttle,
            done: |c| !c.fire,
        },
        Step {
            only: jets_no_ejection,
            seat: Seats::Pilot,
            phase: WARNING,
            title: "Fire on board",
            detail: "It drains fuel while the throttle is above idle: throttle back as far as you \
                     can and land at the nearest airbase; with realistic damage it may blow up, \
                     and there is no ejection seat",
            keys: &[ThrottleIdle],
            target: |_| T::Throttle,
            done: |c| !c.fire,
        },
        Step {
            only: helicopters,
            seat: Seats::Pilot,
            phase: WARNING,
            title: "Fire on board",
            detail: "It drains fuel while the collective is up, and with realistic damage it may \
                     blow up: land as soon as you can (no ejection seat)",
            keys: &[ThrottleDown],
            target: |_| T::Throttle,
            done: |c| !c.fire,
        },
        Step {
            only: ejects,
            seat: Seats::Crew,
            phase: WARNING,
            title: "Fire on board",
            detail: "It drains fuel while the throttle is above idle: the radio menu's crew \
                     orders send the pilot home; with realistic damage it may blow up: be ready \
                     to eject",
            keys: &[RadioMenu, Eject],
            target: |_| T::None,
            done: |c| !c.fire,
        },
        Step {
            only: |f| !f.ejection,
            seat: Seats::Crew,
            phase: WARNING,
            title: "Fire on board",
            detail: "It drains fuel, and with realistic damage it may blow up (no ejection seat): \
                     the radio menu's crew orders send the pilot home, or take his seat (the \
                     in-flight menu's PILOT'S SEAT) to land at once",
            keys: &[RadioMenu, Menu],
            target: |_| T::None,
            done: |c| !c.fire,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: THREAT,
            title: "Tracked by a radar",
            detail: "A decoy stops its alarm while it flies; the ECM slows its alert (but is heard \
                     farther). Then descend, slow down, keep the wings level and the bay shut \
                     until the radar loses you (EMV and signal bars apart)",
            keys: &[Decoy, Ecm, ThrottleDown],
            target: |c| if c.stores.2 > 0 { T::Action(Decoy) } else { T::Action(Ecm) },
            done: |c| !c.tracked || c.countered.tracking || c.leg.near,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: THREAT,
            title: "Tracked by a radar",
            detail: "A decoy stops its alarm while it flies; the ECM slows its alert (but is heard \
                     farther). The radio menu's crew orders take the pilot lower (NOE, low), \
                     out of the radar's sight",
            keys: &[Decoy, Ecm, RadioMenu],
            target: |c| if c.stores.2 > 0 { T::Action(Decoy) } else { T::Action(Ecm) },
            done: |c| !c.tracked || c.countered.tracking || c.leg.near,
        },
        Step {
            only: all,
            seat: Seats::Pilot,
            phase: WARNING,
            title: "Low fuel",
            detail: "Under the bingo fuel, the low-fuel light blinking: leave what is left of the \
                     mission and head for the landing base. Step to the last waypoints, which \
                     lead there; the autopilot flies them",
            keys: &[NextWaypoint],
            target: |_| T::Waypoint(NextWaypoint),
            done: |c| c.a.fuel >= c.bingo || c.a.on_ground,
        },
        Step {
            only: all,
            seat: Seats::Crew,
            phase: WARNING,
            title: "Low fuel",
            detail: "Under the bingo fuel, the low-fuel light blinking: the radio menu's crew \
                     orders send the pilot home to the landing base",
            keys: &[RadioMenu],
            target: |_| T::None,
            done: |c| c.a.fuel >= c.bingo || c.a.on_ground,
        },
    ]
};

/// The alert to show (index in `ALERTS`): the first that applies, a warning only for its first
/// `WARNING_SECONDS`. `since`: when each alert began to apply, kept up to date.
fn pick_alert(ctx: &Ctx, since: &mut Vec<Option<f32>>, now: f32) -> Option<usize> {
    since.resize(ALERTS.len(), None);
    let mut pick = None;
    for (i, (s, since)) in ALERTS.iter().zip(since.iter_mut()).enumerate() {
        if !(s.only)(ctx.flight) || !s.seat.fits(ctx.crew) || (s.done)(ctx) {
            *since = None;
            continue;
        }
        let begun = *since.get_or_insert(now);
        if pick.is_none() && (s.phase != WARNING || now - begun < WARNING_SECONDS) {
            pick = Some(i);
        }
    }
    pick
}

/// A step of the lesson, and its leg; a display to discover: its index in `DISCOVERY` (the same
/// on every leg, done once).
#[derive(Clone, Copy)]
struct Entry {
    step: &'static Step,
    leg: Leg,
    discovery: Option<usize>,
}

/// The lesson for a flight: the takeoff, each objective (`aims`, in the route's order), the
/// return; on each leg's cruise the displays to discover; only the steps for that flight.
fn lesson(f: Flight, aims: &[Aim]) -> Vec<Entry> {
    let part = |steps: &'static [Step], f: Flight, leg: Leg| {
        steps.iter().filter(move |s| (s.only)(f)).map(move |step| Entry {
            step,
            leg,
            discovery: None,
        })
    };
    let discovery = |f: Flight, leg: Leg| {
        DISCOVERY.iter().enumerate().filter(move |(_, s)| (s.only)(f)).map(move |(k, step)| Entry {
            step,
            leg,
            discovery: Some(k),
        })
    };
    let mut plan: Vec<Entry> = part(DEPARTURE, f, Leg::Departure).collect();
    for (i, &aim) in aims.iter().enumerate() {
        let (f, leg) = (Flight { aim: Some(aim), ..f }, Leg::Objective(i));
        plan.extend(part(OBJECTIVE_ROUTE, f, leg));
        plan.extend(discovery(f, leg));
        plan.extend(part(OBJECTIVE_STEPS, f, leg));
    }
    plan.extend(part(RETURN_ROUTE, f, Leg::Return));
    plan.extend(discovery(f, Leg::Return));
    plan.extend(part(RETURN_STEPS, f, Leg::Return));
    plan
}

/// The leg the current waypoint is on: 0 to the primary target, 1 to the secondary, 2 home.
fn route_leg(w: &Waypoints) -> usize {
    let a = |k: usize| w.anchors.get(k).copied().unwrap_or(k);
    if w.current <= a(1) {
        0
    } else if w.current <= a(2) {
        1
    } else {
        2
    }
}

/// What a step's texts were filled for (`Tutorial::filled`).
type Filled = (Option<usize>, usize, Option<Store>, &'static str, i32);

/// The words of a step's leg.
struct Words<'a> {
    /// The objective ("primary target"), what it is, the store to use and why.
    target: &'a str,
    name: &'a str,
    weapon: String,
    why: &'static str,
    /// How the store is used: a line each, after a line break (empty: nothing to say).
    how: String,
    /// Where the seat shows the steering, the lock and the cues (`sight`); what opens for the
    /// stores (the bay, the C-5's ramp); the speed a jet rotates at.
    sight: &'static str,
    bay: &'static str,
    rotate: String,
    /// How far out the attack begins, the getting ready for it (`km_words`).
    attack: String,
    ready: String,
}

/// Where the seat shows the steering, the lock and the cues: the HUD, else the helmet display
/// (the F-35C's, a helicopter's without a HUD), else the sensors' displays (the jets' back
/// seats: the EA-18G's helmet shows no cues).
fn sight(style: super::layout::PanelStyle, hmd: crate::aircraft::Hmd) -> &'static str {
    if style.hud_glass() {
        "the HUD"
    } else if hmd.full() {
        "the helmet display"
    } else {
        "the displays"
    }
}

/// The speed a jet rotates at, in tens of knots (0: not known yet, `rotate_words`).
fn rotate_tens(a: &Aircraft) -> i32 {
    (crate::crew_takeoff::rotate_knots(a) / 10.0).round() as i32
}

fn rotate_words(tens: i32) -> String {
    if tens > 0 { format!("about {} knots", tens * 10) } else { "flying speed".into() }
}

/// How a store is used, as the loadout editor says it: its range, its height.
fn how(store: Option<Store>) -> String {
    let Some(Store::Weapon(w)) = store else { return String::new() };
    let lines = usize::try_from(w).map(crate::loadout::employment).unwrap_or_default();
    lines.iter().map(|line| format!("\n{line}")).collect()
}

/// A step's text with its leg's words.
fn fill(text: &str, w: &Words) -> String {
    if !text.contains('{') {
        return text.into();
    }
    text.replace("{why}", w.why)
        .replace("{target}", w.target)
        .replace("{TARGET}", &w.target.to_uppercase())
        .replace("{name}", w.name)
        .replace("{weapon}", &w.weapon)
        .replace("{how}", &w.how)
        .replace("{sight}", w.sight)
        .replace("{bay}", w.bay)
        .replace("{rotate}", &w.rotate)
        .replace("{attack}", &w.attack)
        .replace("{Ready}", &capital(&w.ready))
}

/// A text with its first letter a capital.
fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// The MFDs' zoom: the classic TAC page's and map's, the modern HSD's range; the camera's.
type Zoom = (i32, i32, usize, Option<u8>);

fn zoom(mfd: &MfdState) -> Zoom {
    (mfd.tac_zoom, mfd.map_zoom, mfd.av.hsd_range, mfd.cam_zoom)
}

/// Where the lesson is.
#[derive(Resource, Default)]
pub(super) struct Tutorial {
    /// Switched on, in a single mission.
    on: bool,
    /// The flight's lesson (made once the flight runs), its objectives and its landing base (map
    /// units).
    plan: Vec<Entry>,
    objectives: Vec<Objective>,
    home: IVec2,
    /// Index in `plan`; the farthest step reached (the steps to do once before it are done);
    /// where the next frame looks from (the first of the leg's steps skipped for the other
    /// seat: back in it, they come again if not done).
    at: usize,
    reached: usize,
    from: usize,
    /// The player is in the other seat (the steps counted are that seat's).
    crew: bool,
    /// The flight the lesson is for (the alerts are chosen for it too).
    flight: Flight,
    /// Where (index in `plan`) each display to discover was done.
    discovered: Vec<Option<usize>>,
    /// Seconds on the step (not while the menu is open).
    dwell: f32,
    /// The MFDs' zoom when the step began.
    zoom: Zoom,
    /// The alert shown (index in `ALERTS`) and when it last applied, when each began to apply
    /// (seconds).
    alert: Option<(usize, f32)>,
    alert_since: Vec<Option<f32>>,
    /// The countermeasures used since each threat began, and the flares, chaff and decoys
    /// last frame (one released: fewer).
    countered: Countered,
    released: (i32, i32, i32),
    /// The step's phase, title and detail with their words, and what they were filled for
    /// (the threat, the step, the store it names, the seat's sight, the rotation speed).
    texts: [String; 3],
    filled: Option<Filled>,
    /// What the step shows, the cockpit part that is and the one blinking with it (the arrow
    /// points at the first).
    target: Target,
    part: Option<Entity>,
    pair: Option<Entity>,
    /// The touch zone the arrow points at on `part` (a touchscreen's uv), if it is one.
    spot: Option<Vec2>,
    /// The parts blinking, and their overlays.
    glowing: [Option<Entity>; 2],
    glows: Vec<Entity>,
}

impl Tutorial {
    /// The threat shown, else the lesson's step.
    fn current(&self) -> Option<&'static Step> {
        match self.alert {
            Some((i, _)) => ALERTS.get(i),
            None => self.plan.get(self.at).map(|e| e.step),
        }
    }

    /// The step's number and the lesson's length, a display to discover counted once: where it
    /// was done, else on the next leg it may still come on.
    fn progress(&self) -> (usize, usize) {
        let ahead = |k: usize| {
            self.plan.iter().enumerate().skip(self.at).find(|(_, e)| e.discovery == Some(k))
        };
        let counts = |(i, e): &(usize, &Entry)| {
            e.step.seat.fits(self.crew)
                && e.discovery.is_none_or(|k| match self.discovered[k] {
                    Some(at) => at == *i,
                    None => ahead(k).is_some_and(|(at, _)| at == *i),
                })
        };
        let steps = self.plan.iter().enumerate();
        (steps.clone().take(self.at + 1).filter(counts).count(), steps.filter(counts).count())
    }
}

/// The arrow's picture, the overlay's material and the box's font.
#[derive(Resource, Clone)]
pub(super) struct TutorialLook {
    arrow: Handle<Image>,
    glow: Handle<TipScreenMaterial>,
    font: Handle<Font>,
}

#[derive(Component)]
pub(super) struct TutorialArrow;

#[derive(Component)]
pub(super) struct TutorialBox;

#[derive(Component)]
pub(super) struct TutorialLine(usize);

/// A part's mesh drawn again in sky blue over everything.
#[derive(Component)]
pub(super) struct TutorialGlow;

fn make_look(
    images: &mut Assets<Image>,
    materials: &mut Assets<TipScreenMaterial>,
    fonts: &mut Assets<Font>,
) -> TutorialLook {
    let size = Extent3d { width: ARROW_IMAGE, height: ARROW_IMAGE, depth_or_array_layers: 1 };
    let arrow = Image::new(
        size,
        TextureDimension::D2,
        arrow_pixels(ARROW_IMAGE),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    TutorialLook {
        arrow: images.add(arrow),
        glow: materials.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: SKY.with_alpha(0.4),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                fog_enabled: false,
                ..default()
            },
            extension: OnTop {},
        }),
        font: fonts.add(Font::from_bytes(FONT.to_vec())),
    }
}

/// An arrow pointing right (+X), white with a dark outline (tinted by the node).
fn arrow_pixels(n: u32) -> Vec<u8> {
    let s = n as f32;
    // The shaft from the left to the middle, the head from there to the right edge.
    let inside = |x: f32, y: f32| {
        let dy = (y - s / 2.0).abs();
        if x < s * 0.06 || x > s * 0.97 {
            false
        } else if x < s * 0.5 {
            dy <= s * 0.11
        } else {
            dy <= (s * 0.97 - x) * 0.85
        }
    };
    const R: f32 = 2.5;
    let outline = |x: f32, y: f32| {
        [(-R, 0.0), (R, 0.0), (0.0, -R), (0.0, R), (-R, -R), (R, R), (-R, R), (R, -R)]
            .iter()
            .any(|&(dx, dy)| inside(x + dx, y + dy))
    };
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
            px.extend_from_slice(&if inside(x, y) {
                [255, 255, 255, 255]
            } else if outline(x, y) {
                [10, 20, 30, 220]
            } else {
                [0, 0, 0, 0]
            });
        }
    }
    px
}

/// The arrow and the box (hidden), the lesson from its start. The first flight makes their
/// look (a flight started from the command line enters before `Startup`).
pub(super) fn spawn_overlay(
    mut commands: Commands,
    look: Option<Res<TutorialLook>>,
    mut tutorial: ResMut<Tutorial>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<TipScreenMaterial>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    *tutorial = Tutorial::default();
    let look = match look {
        Some(look) => look.clone(),
        None => {
            let look = make_look(&mut images, &mut materials, &mut fonts);
            commands.insert_resource(look.clone());
            look
        }
    };
    commands.spawn((
        TutorialArrow,
        ImageNode { color: SKY, ..ImageNode::new(look.arrow) },
        Node {
            position_type: PositionType::Absolute,
            width: px(ARROW),
            height: px(ARROW),
            ..default()
        },
        UiTransform::IDENTITY,
        // Over the box, when the part is off the window that way.
        GlobalZIndex(10),
        Visibility::Hidden,
        DespawnOnExit(AppState::Flight),
    ));
    let line = |i: usize, size: f32, color: Color| {
        (
            TutorialLine(i),
            Text::new(""),
            TextFont {
                font: look.font.clone().into(),
                font_size: bevy::text::FontSize::Px(size),
                ..default()
            },
            TextColor(color),
            TextLayout::no_wrap(),
            Node::default(),
        )
    };
    commands.spawn((
        TutorialBox,
        Node {
            position_type: PositionType::Absolute,
            top: px(BOX_MARGIN),
            right: px(BOX_MARGIN),
            flex_direction: FlexDirection::Column,
            row_gap: px(3.0),
            padding: UiRect::axes(px(10.0), px(7.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.9)),
        Outline::new(px(2.0), Val::ZERO, SKY.with_alpha(0.8)),
        GlobalZIndex(9),
        Visibility::Hidden,
        DespawnOnExit(AppState::Flight),
        children![
            line(0, 12.0, Color::srgb(0.55, 0.65, 0.75)),
            line(1, 18.0, SKY),
            line(2, 14.0, Color::srgb(0.85, 0.87, 0.9)),
            line(3, 13.0, Color::srgb(1.0, 0.85, 0.3)),
        ],
    ));
}

/// Moves to the first step not done (an objective's steps looked at again from its first one; a
/// display to discover only on a long enough cruise, once), puts a threat before it while it
/// lasts, says what that shows and fills its texts. The lesson is made once the flight runs.
#[allow(clippy::too_many_arguments)]
pub(super) fn advance(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    menu: Res<crate::flight_menu::FlightMenu>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut tutorial: ResMut<Tutorial>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    (hud, mfd, wps, time_accel): (
        Res<HudState>,
        Res<MfdState>,
        Res<Waypoints>,
        Res<crate::combat::TimeAccel>,
    ),
    stores_mode: Res<crate::hud::Stores>,
    combat: Option<Res<crate::combat::Combat>>,
    (career, campaign): (
        Option<Res<crate::career::CareerFlight>>,
        Option<Res<crate::campaign::ActiveCampaign>>,
    ),
    (manning, asw_ui): (Option<Res<crate::station::Manning>>, Option<Res<crate::asw::AswUi>>),
    mut tip_clicks: MessageReader<super::controls::TipClick>,
) {
    let tutorial = &mut *tutorial;
    // The display the step points at was clicked (not while a threat's box is up: its part is
    // the threat's).
    let clicked = tip_clicks.read().any(|c| tutorial.part == Some(c.0)) && tutorial.alert.is_none();
    tutorial.on =
        settings.tutorial && crate::mission::single_mission(career.as_deref(), campaign.as_deref());
    let (true, Ok((a, pos)), Some(combat)) = (tutorial.on, aircraft.single(), combat) else {
        return;
    };
    if !menu.open {
        tutorial.dwell += time.delta_secs();
    }
    if tutorial.plan.is_empty() {
        if let Some(m) = &mission {
            let m = &m.0;
            tutorial.objectives = objectives(m);
            let p = m.landing.position;
            tutorial.home = IVec2::new(p.x, p.y);
        }
        let spec = settings.aircraft.spec();
        let retract_gear = spec.flight().heli.as_ref().is_none_or(|r| r.retract_gear.is_some());
        let f = Flight {
            helicopter: spec.helicopter,
            bomb_bay: spec.bomb_bay,
            ejection: settings.aircraft.ejection_seat(),
            retract_gear,
            catapult: a.catapult.is_some(),
            hover: spec.flight().aero.vtol.as_ref().map(|v| v.hover_lever()),
            gunship: settings.aircraft.spectre(),
            hunt: tutorial.objectives.iter().any(|o| o.aim == Aim::Hunt),
            carrier: mission.as_ref().is_some_and(|m| m.0.landing.carrier),
            aim: None,
        };
        tutorial.flight = f;
        let aims: Vec<Aim> = tutorial.objectives.iter().map(|o| o.aim).collect();
        tutorial.plan = lesson(f, &aims);
        tutorial.discovered = vec![None; DISCOVERY.len()];
    }

    // How the legs stand.
    let (sim, data) = (&combat.sim, &*combat.data);
    let obj = sim.objectives();
    let (carried, cur) = sim.weapon_groups();
    let selected = if sim.gun_selected() {
        Some(Store::Gun)
    } else {
        cur.map(|i| Store::Weapon(carried[i].0))
    };
    let gun = sim.has_gun() && sim.gun_ammo() > 0;
    let lock = sim.targeting();
    let (lights, stores, tracked) = (sim.lights(), sim.stores(), sim.identification().2 > 0);
    let countered = tutorial.countered.update(&lights, stores, tutorial.released, tracked);
    (tutorial.countered, tutorial.released) = (countered, stores);
    let nearest = stores_mode.nearest_mode();
    let damage = sim.damage_effects();
    let (fire, jammed) = (damage.bits & stealth_sim::dmg::FIRE != 0, damage.doors_jammed);
    let side_guns = sim.side_guns();
    let hunt = hunt_state(
        sim,
        crate::asw::crew_owner(manning.as_deref(), &combat, &settings),
        asw_ui.as_deref(),
    );
    let accel = time_accel.on();
    let time_back_km = NORMAL_TIME_KM[(time_accel.level as usize).min(NORMAL_TIME_KM.len() - 1)];
    let zoom = zoom(&mfd);
    let me = IVec2::from(map_units(pos));
    let within = |p: IVec2, km: f32| (p - me).as_vec2().length() < km * MU_PER_KM;
    let route = (!wps.points.is_empty()).then(|| route_leg(&wps));
    let leg_state = |leg: Leg| match leg {
        Leg::Departure => LegState::default(),
        Leg::Objective(i) => {
            let o = &tutorial.objectives[i];
            let done = if o.k == 0 { obj.primary_done } else { obj.secondary_done };
            let late = o.deadline && obj.deadline > 0 && obj.tick >= obj.deadline;
            // An aircraft to shoot down is where it flies.
            let at =
                o.unit.and_then(|u| sim.flights().get(u)).map_or(o.at, |u| IVec2::new(u.x, u.y));
            let over = done || late || (o.unit.is_some() && obj.target_escaped);
            let best = best_store(o.aim, o.class, &carried, gun, data);
            // The distances before the attack, farther out with it.
            let attack = attack_km(best, data);
            let ahead = |km: f32| within(at, km + attack - ATTACK_KM);
            let locked = match o.aim {
                Aim::Air => o.unit.map_or(lock.air.is_some(), |u| lock.air == Some(u)),
                _ => lock.ground.is_some(),
            };
            let mode = match o.aim {
                Aim::Air => Some(Hud::Air),
                Aim::Ground => Some(Hud::Gnd),
                Aim::Photo | Aim::Drop | Aim::Land | Aim::Hunt => None,
            };
            let busy = !over && !a.on_ground;
            LegState {
                over,
                attack_km: attack,
                near: within(at, attack),
                close: within(at, RUN_KM),
                time_back: busy && ahead(time_back_km),
                leisure: !over && !ahead(LEARN_KM),
                long_way: !over && !ahead(ACCEL_KM),
                ready: ahead(READY_KM),
                hands: within(at, HANDS_KM),
                on_route: route.is_none_or(|r| r == o.k),
                past: route.is_some_and(|r| r > o.k),
                locked,
                in_zone: locked && mode == Some(hud.mode) && combat.in_launch_zone(),
                best,
                mode,
                doors: matches!(best, Some(Store::Weapon(w)) if sim.behind_doors(w)),
            }
        }
        Leg::Return => LegState {
            over: false,
            attack_km: HOME_KM,
            near: a.on_ground || within(tutorial.home, HOME_KM),
            close: false,
            time_back: !a.on_ground && within(tutorial.home, time_back_km),
            leisure: !a.on_ground && !within(tutorial.home, LEARN_KM),
            long_way: !a.on_ground && !within(tutorial.home, ACCEL_KM),
            ready: false,
            hands: false,
            on_route: route.is_none_or(|r| r == 2),
            past: false,
            locked: false,
            in_zone: false,
            best: None,
            mode: None,
            doors: false,
        },
    };

    // The seat: the pilot's, or the other one (its own gunner's, not another player's: the
    // lesson is a single mission's), maybe at a console (the AC-130's, the MH-60R's). The A-6's
    // and the F-14's seats have no MFDs.
    let crew = manning.as_deref().filter(|m| m.gunner() && !m.remote_gunner());
    let (console, crew) = (crew.is_some_and(|m| m.console()), crew.is_some());
    let screens = settings.cockpit().0.mfd_count() > 0;
    tutorial.crew = crew;

    // An objective's steps from its first one: a step undone shows again. Else from the first
    // step of the leg skipped for the other seat: back in it, it comes again if not done.
    let mut at = match tutorial.plan.get(tutorial.at).map(|e| e.leg) {
        Some(leg @ Leg::Objective(_)) => {
            tutorial.plan.iter().position(|e| e.leg == leg).unwrap_or(tutorial.at)
        }
        _ => tutorial.from.min(tutorial.at),
    };
    let mut state: Option<(Leg, LegState)> = None;
    let mut target = Target::None;
    let mut skipped = None;
    while let Some(&e) = tutorial.plan.get(at) {
        let leg = match state {
            Some((l, s)) if l == e.leg => s,
            _ => {
                let s = leg_state(e.leg);
                state = Some((e.leg, s));
                skipped = None;
                s
            }
        };
        if !e.step.seat.fits(crew) {
            skipped.get_or_insert(at);
            at += 1;
            continue;
        }
        // A display to discover: once, on a cruise long enough (the one being looked at until the
        // approach, 50 km out); the orders until then whatever the way. Left
        // undone, they would hold the approach's steps back.
        let late = leg.ready || leg.near;
        if let Some(k) = e.discovery
            && (tutorial.discovered[k].is_some()
                || if k >= ORDERS { late } else { !leg.leisure && (at != tutorial.at || late) })
        {
            at += 1;
            continue;
        }
        let ctx = Ctx {
            flight: tutorial.flight,
            a,
            hud: &hud,
            mfd: &mfd,
            dwell: if at == tutorial.at { tutorial.dwell } else { 0.0 },
            passed: at < tutorial.reached,
            zoomed: at == tutorial.at && zoom != tutorial.zoom,
            clicked: at == tutorial.at && clicked,
            leg,
            selected,
            lights,
            stores,
            tracked,
            fire,
            jammed,
            countered,
            nearest,
            accel,
            bingo: settings.aircraft.spec().flight().bingo,
            side_guns,
            hunt,
            crew,
            console,
            screens,
        };
        if !(e.step.done)(&ctx) {
            target = (e.step.target)(&ctx);
            break;
        }
        if let Some(k) = e.discovery {
            tutorial.discovered[k] = Some(at);
        }
        at += 1;
    }
    let leg = state.map(|(_, s)| s).unwrap_or_default();
    if at != tutorial.at {
        tutorial.at = at;
        tutorial.dwell = 0.0;
        tutorial.zoom = zoom;
    }
    tutorial.reached = tutorial.reached.max(at);
    tutorial.from = skipped.unwrap_or(at);

    // An alert first, while it lasts and a moment after.
    let ctx = Ctx {
        flight: tutorial.flight,
        a,
        hud: &hud,
        mfd: &mfd,
        dwell: 0.0,
        passed: false,
        zoomed: false,
        clicked: false,
        leg,
        selected,
        lights,
        stores,
        tracked,
        fire,
        jammed,
        countered,
        nearest,
        accel,
        bingo: settings.aircraft.spec().flight().bingo,
        side_guns,
        hunt,
        crew,
        console,
        screens,
    };
    let now = time.elapsed_secs();
    match pick_alert(&ctx, &mut tutorial.alert_since, now) {
        Some(i) => tutorial.alert = Some((i, now)),
        None if tutorial.alert.is_some_and(|(i, t)| {
            // Normal time is no lamp: its box goes as soon as the time is back to normal.
            ALERTS[i].phase == OBJECTIVE || now - t > ALERT_HOLD
        }) =>
        {
            tutorial.alert = None
        }
        None => {}
    }
    let alert = tutorial.alert.map(|(i, _)| i);
    tutorial.target = alert.map_or(target, |i| (ALERTS[i].target)(&ctx));

    // The texts, filled again when the step or its store changes.
    let Some(e) = tutorial.plan.get(at) else { return };
    let best = leg.best;
    let spec = settings.aircraft.spec();
    // (The rotation speed is the ground's steps': in the air it is not followed.)
    let rotate = if a.on_ground { rotate_tens(a) } else { 0 };
    let seat_sight = sight(settings.cockpit().0, spec.hmd);
    let filled = (alert, at, best, seat_sight, rotate);
    if tutorial.filled == Some(filled) {
        return;
    }
    tutorial.filled = Some(filled);
    let (objective, name, aim) = match e.leg {
        Leg::Objective(i) => {
            let o = &tutorial.objectives[i];
            (["primary target", "secondary target"][o.k], "the next target", Some(o.aim))
        }
        _ => ("landing base", "the landing base", None),
    };
    let words = Words {
        target: objective,
        name,
        weapon: store_name(best, data),
        why: aim.map_or("", |aim| why(aim, best)),
        how: how(best),
        sight: seat_sight,
        bay: if settings.aircraft == crate::aircraft::AircraftKind::C5 {
            "cargo ramp"
        } else {
            "weapon bay"
        },
        rotate: rotate_words(rotate),
        attack: km_words(leg.attack_km),
        ready: km_words(leg.attack_km + READY_KM - ATTACK_KM),
    };
    let s = alert.map_or(e.step, |i| &ALERTS[i]);
    tutorial.texts = [fill(s.phase, &words), fill(s.title, &words), fill(s.detail, &words)];
}

/// The hunt of the player's crew (`owner`: its aircraft's pilot), with the console's marks.
fn hunt_state(
    sim: &stealth_sim::Sim,
    owner: Option<(u8, bool)>,
    ui: Option<&crate::asw::AswUi>,
) -> HuntState {
    use stealth_sim::asw::BuoyKind;
    let Some((owner, _)) = owner else { return HuntState::default() };
    let asw = sim.asw();
    let Some(crew) = asw.crews.iter().find(|c| c.owner == owner) else {
        return HuntState::default();
    };
    let marks = ui.map_or(&[][..], |u| &u.marks[..]);
    let crossed = marks.iter().any(|m| marks.iter().any(|n| n.id == m.id && n.sensor != m.sensor));
    HuntState {
        layer: crew.layer.is_some(),
        bts: crew.buoys_left[BuoyKind::Bt as usize],
        difars_left: crew.buoys_left[BuoyKind::Difar as usize],
        difars: asw.buoys_of(owner).filter(|b| b.kind == BuoyKind::Difar && b.fall <= 0.0).count(),
        fix: crossed || !crew.fixes.is_empty() || !crew.tracks.is_empty(),
        mad: crew.mad_down,
    }
}

/// The world bounds (min, max) of each cockpit mesh, in its own frame.
type MeshBounds = HashMap<AssetId<Mesh>, Option<(Vec3, Vec3)>>;

type LineView = (&'static TutorialLine, &'static mut Text, &'static mut Node);

/// The arrow, the box and its lines.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Overlay<'w, 's> {
    arrows: Query<
        'w,
        's,
        (&'static mut Node, &'static mut Visibility, &'static mut UiTransform),
        With<TutorialArrow>,
    >,
    boxes: Query<'w, 's, &'static mut Visibility, (With<TutorialBox>, Without<TutorialArrow>)>,
    lines: Query<'w, 's, LineView, (Without<TutorialBox>, Without<TutorialArrow>)>,
}

/// A stick, or a yoke's wheel.
type StickOrYoke = Or<(With<Stick>, With<YokeWheel>)>;

/// The cockpit parts a step points at.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Parts<'w, 's> {
    controls: Query<'w, 's, (Entity, &'static Control, &'static Transform)>,
    displays: Query<'w, 's, (Entity, &'static CanvasRole), With<Mesh3d>>,
    /// The stick, else a yoke's wheel (the C-5M's, the C-130's).
    sticks: Query<'w, 's, Entity, StickOrYoke>,
    throttles: Query<'w, 's, Entity, With<ThrottleLever>>,
    nozzles: Query<'w, 's, Entity, With<NozzleLever>>,
    root: Query<'w, 's, &'static GlobalTransform, With<CockpitRoot>>,
    children: Query<'w, 's, &'static Children>,
    /// The cockpit's meshes (not the overlays).
    meshes: Query<'w, 's, (&'static Mesh3d, &'static GlobalTransform), Without<TutorialGlow>>,
    mesh_assets: Res<'w, Assets<Mesh>>,
    /// The F-15E's up-front control (its page: which of its keys a step points at).
    ufc: Option<Res<'w, Ufc>>,
    /// The stores on board (which station holds the step's), the A-6's station switches.
    combat: Option<Res<'w, crate::combat::Combat>>,
    intruder: Option<Res<'w, crate::intruder::IntruderPanel>>,
    /// The F-35C's panoramic display: its touch zones (the frame drawn last) and its portals;
    /// the Rafale's touch menu page shown.
    pcd_map: Option<Res<'w, crate::f35::pcd::TouchMap>>,
    pcd: Option<Res<'w, crate::f35::pcd::PcdState>>,
    rafale_menu: Option<Res<'w, crate::rafale::MenuPage>>,
}

impl Parts<'_, '_> {
    /// A touch zone doing what a target does, when no part does it (the modern F-35C's panoramic
    /// display, the Rafale's touchscreens): the display and the zone's middle (uv: 0..1 across,
    /// 0..1 down, as the touches are); for a zone on a page not up, the one bringing it.
    fn spot(&self, target: Target, mfd: &MfdState) -> Option<(Entity, Vec2)> {
        use crate::f35::pcd::{self, Touch};
        use crate::rafale::{pages, small};
        if !mfd.modern {
            return None;
        }
        let display = |role| self.displays.iter().find(|(_, r)| **r == role).map(|(e, _)| e);
        let wants = wants(target, mfd);
        if mfd.av.f35() {
            let e = display(CanvasRole::Pcd)?;
            let units = Vec2::new(pcd::UNITS.0 as f32, pcd::UNITS.1 as f32);
            let centre = |a: &pcd::Area| Vec2::new(a[0] + a[2] / 2.0, a[1] + a[3] / 2.0);
            // An MFD's page: its portal.
            if let Target::Display(role) | Target::CamDisplay(role) = target {
                let side = match role {
                    CanvasRole::Left => MfdSide::Left,
                    CanvasRole::Right => MfdSide::Right,
                    CanvasRole::Third => MfdSide::Third,
                    CanvasRole::Fourth => MfdSide::Fourth,
                    _ => return None,
                };
                return Some((e, centre(&self.pcd.as_deref()?.portal_of(side)?.page) / units));
            }
            let map = self.pcd_map.as_deref()?;
            let does = |t: Touch| match t {
                Touch::Action(a) => Some(Want::Action(a)),
                Touch::Osb(side, slot) => match osb(side, slot, mfd)?.1 {
                    OsbFn::Action(a) => Some(Want::Action(a)),
                    OsbFn::Cmd(c) => Some(Want::Cmd(c)),
                    _ => None,
                },
                _ => None,
            };
            // A zone not hidden by one drawn over it (MENU's).
            let shown = |a: &pcd::Area, t: Touch| map.at(centre(a)) == Some(t);
            let zone = wants.iter().find_map(|&w| {
                let (a, _) =
                    map.zones.iter().rev().find(|&&(a, t)| does(t) == Some(w) && shown(&a, t))?;
                Some(centre(a))
            });
            // Else a window showing the page with its buttons: a tap puts it up in its portal.
            let zone = zone.or_else(|| {
                let page = match wants.first()? {
                    Want::Action(
                        Action::Chaff | Action::Flare | Action::Decoy | Action::Ecm | Action::IrJammer,
                    ) => Format::Tews,
                    Want::Action(Action::NextWaypoint | Action::LastWaypoint) => Format::Hsi,
                    _ => return None,
                };
                let s = self.pcd.as_deref()?;
                let (a, _) = map.zones.iter().rev().find(|&&(a, t)| {
                    matches!(t, Touch::Mini(pos, i) if s.minis.get(pos).is_some_and(|m| m[i] == page))
                        && shown(&a, t)
                })?;
                Some(centre(a))
            });
            return Some((e, zone? / units));
        }
        if !mfd.av.rafale() {
            return None;
        }
        // The autopilot display's keys are always up.
        if wants.contains(&Want::Action(Action::Autopilot)) {
            return Some((display(CanvasRole::Rmpd)?, small::ap_engage_key() / small::ap_units()));
        }
        // A format: its tab on the lateral display.
        if let Target::Button(cmd, _) = target {
            let (side, format) = match cmd {
                MfdCmd::Assign(s, f) | MfdCmd::Format(s, f) | MfdCmd::Page(s, f) => (s, Some(f)),
                MfdCmd::Row(s, k) => (s, mfd.av.formats(s).get(k as usize).copied()),
                _ => (MfdSide::Right, None),
            };
            let role = if side == MfdSide::Left { CanvasRole::Left } else { CanvasRole::Right };
            if let Some(at) = format.and_then(pages::tab_centre) {
                return Some((display(role)?, at / pages::LATERAL_UNITS));
            }
        }
        // The touch menu's key, else its page key towards the page that has it.
        let page = self.rafale_menu.as_deref().map_or(0, |m| m.0);
        let at = wants.iter().find_map(|&w| {
            let effect = match w {
                Want::Action(a) => crate::rafale::Effect::Action(a),
                Want::Cmd(c) => crate::rafale::Effect::Mfd(c),
            };
            small::menu_key_for(effect, page)
        })?;
        Some((display(CanvasRole::Lmpd)?, at / small::menu_units()))
    }

    /// The world point of a uv on a display's mesh (`Picker::uv_at`'s inverse).
    fn uv_point(&self, e: Entity, uv: Vec2) -> Option<Vec3> {
        let (mesh, tf) = self.meshes.get(e).ok()?;
        Some(tf.transform_point(uv_on_mesh(self.mesh_assets.get(mesh.id())?, uv)?))
    }

    /// The weapon key's part without its cap, for store `want`: the F-14 RIO's WPN SEL (it
    /// steps the store, `tomcat::crew::rio_buttons`), else the F-4E's station button of a pylon
    /// holding it (the key pressed until it is selected, `phantom::station_select`), else the
    /// A-6's switch of a station holding it, turned from OFF (`intruder::computer` selects it).
    fn weapon_control(&self, want: Option<Store>) -> Option<Entity> {
        use crate::intruder::{StationSelect, computer::STATION_BAYS};
        use crate::phantom::{GUN, STATIONS};
        let find =
            |e: Effect| self.controls.iter().find(|(_, c, _)| c.effect == e).map(|(e, ..)| e);
        if let Some(e) = find(Effect::Tomcat(crate::tomcat::Key::WeaponSelect)) {
            return Some(e);
        }
        let want = match want? {
            Store::Weapon(w) => w,
            Store::Gun => GUN,
        };
        let (bays, _) = self.combat.as_deref()?.sim.bays();
        // A station's bay holds it (None: the F-4E's gun).
        let holds = |bay: Option<usize>| match bay {
            None => want == GUN,
            Some(b) => bays.get(b).is_some_and(|&(w, n)| w == want && n > 0),
        };
        let pylon = STATIONS
            .into_iter()
            .filter(|s| holds(s.bay()))
            .find_map(|s| find(Effect::Phantom(crate::phantom::Key::Station(s))));
        pylon.or_else(|| {
            let panel = self.intruder.as_deref()?;
            STATION_BAYS.iter().zip(1u8..).find_map(|(&bay, n)| {
                let off = panel.stations.get(n as usize - 1) == Some(&StationSelect::Off);
                (off && bay.is_some() && holds(bay))
                    .then(|| find(Effect::Intruder(crate::intruder::Key::Station(n))))
                    .flatten()
            })
        })
    }

    /// The part a target is (None: not in this cockpit).
    fn entity(&self, target: Target, mfd: &MfdState) -> Option<Entity> {
        let by_action =
            |a: Action| press_target(self.controls.iter().map(|(e, c, _)| (e, c)), a, mfd);
        // A command's or an effect's key: a part that presses that key (`presses_key`).
        let by_key = |a: Action| {
            let keys = self.controls.iter().filter(|(_, c, _)| presses_key(c.effect, a, mfd));
            press_target(keys.map(|(e, c, _)| (e, c)), a, mfd)
        };
        let find = |f: &dyn Fn(Effect) -> bool| {
            self.controls.iter().find(|(_, c, _)| f(c.effect)).map(|(e, ..)| e)
        };
        let display = |role| self.displays.iter().find(|(_, r)| **r == role).map(|(e, _)| e);
        // A bezel button or a panel's control sends the command.
        let sends = |e: Effect, cmd: MfdCmd| match e {
            Effect::Osb(side, slot) => osb(side, slot, mfd).is_some_and(|o| o.1 == OsbFn::Cmd(cmd)),
            e => e == Effect::Mfd(cmd),
        };
        // The F-15E's UFC: the line's button for the key, else the key bringing its page up.
        let ufc_key = |a: Action| {
            let key = strike_eagle_key(a, self.ufc.as_ref()?.page)?;
            find(&|e| e == Effect::StrikeEagle(key))
        };
        // HUD mode `m` without its cap: the F-14's steering button (`tomcat::avionics::
        // steer_mode` sets the HUD's mode), the F-4E's sight knob (a mode a press).
        let panel_mode = |m: u8| {
            use crate::tomcat::SteerMode::{AirToAir, AirToGround, Cruise};
            let steer = Effect::Tomcat(crate::tomcat::Key::Steer(
                *[Cruise, AirToAir, AirToGround].get(m as usize)?,
            ));
            find(&|e| e == steer || e == Effect::Phantom(crate::phantom::Key::SightMode))
        };
        match target {
            Target::None => None,
            Target::Action(a) => by_action(a).or_else(|| ufc_key(a)),
            // The F-16 has no NAV cap: A-A again goes back to NAV.
            Target::Effect(Effect::HudMode(0)) => find(&|e| e == Effect::HudMode(0))
                .or_else(|| find(&|e| e == Effect::HudMode(1)))
                .or_else(|| by_action(Action::HudMode))
                .or_else(|| panel_mode(0)),
            Target::Effect(effect) => find(&|e| e == effect)
                .or_else(|| by_key(effect.action(mfd)?))
                .or_else(|| match effect {
                    Effect::HudMode(m) => panel_mode(m),
                    _ => None,
                }),
            // The classic panel has no bezel buttons: its cap for the command's key.
            Target::Cmd(cmd) => {
                find(&|e| sends(e, cmd)).or_else(|| by_key(crate::mfd::cmd_action(cmd)))
            }
            Target::Button(cmd, key) => find(&|e| sends(e, cmd)).or_else(|| by_key(key)),
            Target::Display(role) => display(role),
            Target::CamDisplay(role) => display(role).or_else(|| {
                [CanvasRole::Sensor, CanvasRole::F14Vdi, CanvasRole::Tid]
                    .into_iter()
                    .find_map(display)
            }),
            Target::Zoom => self.entity(Target::Cmd(zoom_cmds(mfd)[0]), mfd),
            Target::CamZoom => self.entity(Target::Cmd(MfdCmd::CamZoomCycle), mfd).or_else(|| {
                let side = if mfd.modern { mfd.av.shown(Format::Tgp)? } else { MfdSide::Right };
                self.entity(Target::CamDisplay(side_role(side)), mfd)
            }),
            Target::Waypoint(a) => by_action(a).or_else(|| ufc_key(a)).or_else(|| {
                let page = if !mfd.modern {
                    // The classic WAY page is the right MFD's: none in the Tornado's and the
                    // F-4E's cockpits (their key would bring up a page not there).
                    display(CanvasRole::Right)?;
                    Target::Effect(Effect::Action(Action::SelectWaypoint))
                } else if mfd.av.shown(Format::Hsi).is_none() {
                    format_button(mfd, page_side(&mfd.av), Format::Hsi, a)
                } else {
                    return None;
                };
                self.entity(page, mfd)
            }),
            Target::Stick => self.sticks.iter().next(),
            Target::Throttle => self.throttles.iter().next(),
            Target::Nozzle => self.nozzles.iter().next(),
        }
    }

    /// The part blinking with a target's (no arrow): the zoom out button with the zoom in.
    fn pair(&self, target: Target, mfd: &MfdState) -> Option<Entity> {
        match target {
            Target::Zoom => self.entity(Target::Cmd(zoom_cmds(mfd)[1]), mfd),
            _ => None,
        }
    }

    /// Where the arrow points (world): a control's face centre, else the middle of the part's
    /// meshes (the cockpit's have no `Aabb`: they are not frustum culled).
    fn point(&self, e: Entity, cache: &mut MeshBounds) -> Option<Vec3> {
        if let Ok((_, c, tf)) = self.controls.get(e) {
            return Some(self.root.single().ok()?.transform_point(c.face_centre(tf)));
        }
        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        let mut stack = vec![e];
        while let Some(e) = stack.pop() {
            if let Ok((mesh, tf)) = self.meshes.get(e) {
                let bounds = *cache.entry(mesh.id()).or_insert_with(|| {
                    let aabb = self.mesh_assets.get(mesh.id())?.compute_aabb()?;
                    Some((aabb.min().into(), aabb.max().into()))
                });
                if let Some((min, max)) = bounds {
                    for k in 0..8 {
                        let corner = Vec3::new(
                            if k & 1 == 0 { min.x } else { max.x },
                            if k & 2 == 0 { min.y } else { max.y },
                            if k & 4 == 0 { min.z } else { max.z },
                        );
                        let p = tf.transform_point(corner);
                        (lo, hi) = (lo.min(p), hi.max(p));
                    }
                }
            }
            if let Ok(kids) = self.children.get(e) {
                stack.extend(kids.iter());
            }
        }
        (lo.x <= hi.x).then(|| (lo + hi) / 2.0)
    }
}

/// Finds the step's part, and makes it blink: its meshes drawn again in sky blue (not the
/// touch highlight frames).
#[allow(clippy::too_many_arguments)]
pub(super) fn glow(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mfd: Res<MfdState>,
    mut tutorial: ResMut<Tutorial>,
    parts: Parts,
    look: Res<TutorialLook>,
    mut materials: ResMut<Assets<TipScreenMaterial>>,
    glows: Query<(), With<TutorialGlow>>,
    highlights: Query<(), With<Highlight>>,
) {
    let tutorial = &mut *tutorial;
    let (on, target) = (tutorial.on, tutorial.target);
    let want = tutorial.filled.and_then(|f| f.2);
    let part = on.then(|| parts.entity(target, &mfd)).flatten().or_else(|| {
        let weapon = on && target == Target::Action(Action::SelectWeapon);
        weapon.then(|| parts.weapon_control(want)).flatten()
    });
    // Else a touch zone: the arrow at it, the display not blinking all over.
    let spot = (on && part.is_none()).then(|| parts.spot(target, &mfd)).flatten();
    tutorial.part = part.or(spot.map(|s| s.0));
    tutorial.spot = spot.map(|s| s.1);
    tutorial.pair = on.then(|| parts.pair(target, &mfd)).flatten();
    let blinking = [part, tutorial.pair];
    // The overlays went with a rebuilt cockpit: made again.
    let gone = tutorial.glows.iter().any(|&g| !glows.contains(g));
    if blinking != tutorial.glowing || gone {
        for g in tutorial.glows.drain(..) {
            if let Ok(mut ec) = commands.get_entity(g) {
                ec.despawn();
            }
        }
        tutorial.glowing = blinking;
        let mut stack: Vec<Entity> = blinking.into_iter().flatten().collect();
        while let Some(e) = stack.pop() {
            if highlights.contains(e) {
                continue;
            }
            if let Ok((mesh, _)) = parts.meshes.get(e) {
                let g = commands
                    .spawn((
                        TutorialGlow,
                        Mesh3d(mesh.0.clone()),
                        MeshMaterial3d(look.glow.clone()),
                        Transform::IDENTITY,
                        Visibility::Inherited,
                        NotShadowCaster,
                        NoFrustumCulling,
                        ChildOf(e),
                    ))
                    .id();
                tutorial.glows.push(g);
            }
            if let Ok(kids) = parts.children.get(e) {
                stack.extend(kids.iter().filter(|k| !glows.contains(*k)));
            }
        }
    }
    if tutorial.glowing.iter().any(Option::is_some)
        && let Some(mut m) = materials.get_mut(&look.glow)
    {
        let wave = 0.5 + 0.5 * (std::f32::consts::TAU * BLINK_RATE * time.elapsed_secs()).sin();
        m.base.base_color = SKY.with_alpha(0.15 + 0.45 * wave);
    }
}

/// Where the ray from `centre` along `dir` leaves the rectangle `min..max`.
fn edge_point(centre: Vec2, dir: Vec2, min: Vec2, max: Vec2) -> Vec2 {
    let t = |c: f32, d: f32, lo: f32, hi: f32| {
        if d > 1e-6 {
            (hi - c) / d
        } else if d < -1e-6 {
            (lo - c) / d
        } else {
            f32::INFINITY
        }
    };
    let s = t(centre.x, dir.x, min.x, max.x).min(t(centre.y, dir.y, min.y, max.y));
    centre + dir * s
}

/// The arrow's tip and direction (window, logical pixels): at the part while it is in the
/// window (`seen`: where it shows), else on the window's edge on its side (`towards`: its
/// direction on the screen).
fn arrow_for(seen: Option<Vec2>, towards: Vec2, window: Vec2) -> (Vec2, Vec2) {
    let centre = window / 2.0;
    match seen {
        Some(p) => {
            // From the window's centre towards the part.
            let away = p - centre;
            let dir = if away.length() > NEAR_CENTRE {
                away.normalize()
            } else {
                Vec2::new(1.0, 1.0).normalize()
            };
            (p - dir * GAP, dir)
        }
        None => {
            let dir = towards.normalize_or(Vec2::Y);
            (edge_point(centre, dir, Vec2::splat(EDGE), window - EDGE), dir)
        }
    }
}

/// Shows the step's box and the arrow pointing at its part (desktop). Not with the menu or
/// the kneeboard over the view.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    view: Res<ViewState>,
    menu: Res<crate::flight_menu::FlightMenu>,
    hide: Option<Res<crate::camera::HideOwnAircraft>>,
    kneeboard: Option<Res<crate::kneeboard::Kneeboard>>,
    tutorial: Res<Tutorial>,
    input: Res<InputConfig>,
    parts: Parts,
    mut cache: Local<MeshBounds>,
    cams: Query<(&Camera, &GlobalTransform), With<EyeCamera>>,
    windows: Query<&Window>,
    mut overlay: Overlay,
) {
    let step = tutorial.current().filter(|_| {
        tutorial.on
            && !settings.vr
            && !menu.open
            && !hide.is_some_and(|h| h.0)
            && !kneeboard.is_some_and(|k| k.overlay_shown())
            && !(tutorial.at + 1 == tutorial.plan.len() && tutorial.dwell > LAST_STEP_SECONDS)
    });
    let (Ok((mut arrow, mut arrow_vis, mut turn)), Ok(mut box_vis)) =
        (overlay.arrows.single_mut(), overlay.boxes.single_mut())
    else {
        return;
    };
    let window = windows.single().ok().map(|w| w.size());
    let (Some(step), Some(window)) = (step, window) else {
        arrow_vis.set_if_neq(Visibility::Hidden);
        box_vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let cockpit_view =
        matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);

    // The box's lines; outside the cockpit, how to get back to it.
    let [phase, title, detail] = &tutorial.texts;
    let (number, count) = tutorial.progress();
    let header = format!("INTERACTIVE TUTORIAL  {number}/{count}  {phase}");
    let (detail, keys) = if tutorial.part.is_some() && !cockpit_view {
        ("Switch to the cockpit view to see it", keys_text(&[Action::ViewCockpit], &input))
    } else {
        (detail.as_str(), keys_text(step.keys, &input))
    };
    let texts = [header, wrap(title), wrap(detail), wrap(&keys)];
    for (TutorialLine(i), mut text, mut line) in &mut overlay.lines {
        let s = &texts[*i];
        if text.0 != *s {
            text.0.clone_from(s);
        }
        let display = if s.is_empty() { Display::None } else { Display::Flex };
        if line.display != display {
            line.display = display;
        }
    }
    box_vis.set_if_neq(Visibility::Inherited);

    // Two parts blinking together: the arrow points between them.
    let at = tutorial.part.filter(|_| cockpit_view).and_then(|e| {
        let point = match tutorial.spot {
            Some(uv) => parts.uv_point(e, uv)?,
            None => parts.point(e, &mut cache)?,
        };
        match tutorial.pair.and_then(|p| parts.point(p, &mut cache)) {
            Some(other) => Some((point + other) / 2.0),
            None => Some(point),
        }
    });
    let Some(((camera, cam_tf), at)) = cams.single().ok().zip(at) else {
        // Nothing to point at: the box alone.
        arrow_vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let local = cam_tf.affine().inverse().transform_point3(at);
    let seen = (local.z < 0.0)
        .then(|| camera.world_to_viewport(cam_tf, at).ok())
        .flatten()
        .filter(|p| p.cmpge(Vec2::splat(EDGE)).all() && p.cmple(window - EDGE).all());
    let (tip, dir) = arrow_for(seen, Vec2::new(local.x, -local.y), window);
    let bob = dir * BOB * (std::f32::consts::TAU * BOB_RATE * time.elapsed_secs()).sin();
    place(&mut arrow, tip - dir * ARROW / 2.0 + bob - ARROW / 2.0);
    let rotation = UiTransform::from_rotation(Rot2::radians(dir.y.atan2(dir.x)));
    if *turn != rotation {
        *turn = rotation;
    }
    arrow_vis.set_if_neq(Visibility::Inherited);
}

/// Puts a node's top left corner there.
fn place(node: &mut Node, corner: Vec2) {
    if node.left != px(corner.x) || node.top != px(corner.y) {
        node.left = px(corner.x);
        node.top = px(corner.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strike_eagle_ufc_key_does_it_within_three_presses() {
        use crate::cockpit3d::{PanelKeys, PanelOut};
        use UfcPage::*;
        for a in [Action::Autopilot, Action::NextWaypoint, Action::Ils] {
            for page in [Menu1, Menu2, Data1, Data2, Autopilot] {
                let mut ufc = Ufc { page, ..Default::default() };
                let done = (0..3).any(|_| {
                    let key = strike_eagle_key(a, ufc.page).expect("a UFC key");
                    ufc.press(key) == Some(PanelOut::Action(a))
                });
                assert!(done, "{a:?} from {page:?}");
            }
        }
        assert_eq!(strike_eagle_key(Action::Gear, Menu1), None);
    }

    /// A touch zone's point on its display: the uv's place on the mesh (a rectangle 2 by 1,
    /// its uv from the top left corner).
    #[test]
    fn a_touch_zone_is_found_on_its_display() {
        let m = Mesh::from(Rectangle::new(2.0, 1.0));
        let near = |uv: Vec2, p: Vec3| {
            let at = uv_on_mesh(&m, uv).expect("on the mesh");
            assert!(at.distance(p) < 1e-4, "{uv} at {at}, not {p}");
        };
        near(Vec2::ZERO, Vec3::new(-1.0, 0.5, 0.0));
        near(Vec2::splat(0.5), Vec3::ZERO);
        near(Vec2::new(0.75, 0.25), Vec3::new(0.5, 0.25, 0.0));
        near(Vec2::ONE, Vec3::new(1.0, -0.5, 0.0));
        assert_eq!(uv_on_mesh(&m, Vec2::new(1.5, 0.5)), None);
    }

    #[test]
    fn the_arrow_sticks_to_the_window_edge() {
        let w = Vec2::new(800.0, 600.0);
        let (lo, hi) = (Vec2::splat(EDGE), w - EDGE);
        let c = w / 2.0;
        assert_eq!(edge_point(c, Vec2::X, lo, hi), Vec2::new(w.x - EDGE, 300.0));
        assert_eq!(edge_point(c, -Vec2::X, lo, hi), Vec2::new(EDGE, 300.0));
        assert_eq!(edge_point(c, Vec2::Y, lo, hi), Vec2::new(400.0, w.y - EDGE));
        assert_eq!(edge_point(c, -Vec2::Y, lo, hi), Vec2::new(400.0, EDGE));
        // Diagonally: the nearer edge (the top and bottom ones in a wide window).
        let p = edge_point(c, Vec2::new(1.0, 1.0).normalize(), lo, hi);
        assert!((p.y - (w.y - EDGE)).abs() < 1e-3 && p.x < w.x - EDGE, "{p}");
    }

    #[test]
    fn the_arrow_points_at_a_part_in_view() {
        let w = Vec2::new(800.0, 600.0);
        // Right of the centre: the arrow comes from the left, its tip just short of the part.
        let (tip, dir) = arrow_for(Some(Vec2::new(700.0, 300.0)), Vec2::ZERO, w);
        assert_eq!(dir, Vec2::X);
        assert_eq!(tip, Vec2::new(700.0 - GAP, 300.0));
        // Off the window to the left (or behind, to the left): on the left edge.
        let (tip, dir) = arrow_for(None, Vec2::new(-2.0, 0.0), w);
        assert_eq!((tip, dir), (Vec2::new(EDGE, 300.0), -Vec2::X));
    }

    fn ctx<'a>(a: &'a Aircraft, hud: &'a HudState, mfd: &'a MfdState) -> Ctx<'a> {
        Ctx {
            flight: Flight { ejection: true, retract_gear: true, ..default() },
            a,
            hud,
            mfd,
            dwell: 0.0,
            passed: false,
            zoomed: false,
            clicked: false,
            leg: LegState::default(),
            selected: None,
            lights: default(),
            stores: (0, 0, 0),
            tracked: false,
            fire: false,
            jammed: false,
            countered: Countered::default(),
            nearest: Hud::Gnd,
            accel: false,
            bingo: 1500.0,
            side_guns: None,
            hunt: HuntState::default(),
            crew: false,
            console: false,
            screens: true,
        }
    }

    const AIMS: [Aim; 5] = [Aim::Ground, Aim::Air, Aim::Photo, Aim::Drop, Aim::Land];

    fn flights() -> impl Iterator<Item = Flight> {
        // A jet with a bay, one with pylons, a helicopter on skids, one with wheels (the RAH-66),
        // a jet from a carrier and back to it.
        [
            (false, true, true, false),
            (false, false, true, false),
            (true, false, false, false),
            (true, true, true, false),
            (false, false, true, true),
        ]
        .into_iter()
        .map(|(helicopter, bomb_bay, retract_gear, carrier)| Flight {
            helicopter,
            bomb_bay,
            ejection: !helicopter,
            retract_gear,
            catapult: carrier,
            carrier,
            hover: None,
            gunship: false,
            hunt: false,
            aim: None,
        })
    }

    /// A leg's words: the primary target, the Harpoon, the HUD.
    fn words() -> Words<'static> {
        Words {
            target: "primary target",
            name: "the next target",
            weapon: "Harpoon (AGM-84A)".into(),
            why: why(Aim::Ground, Some(Store::Weapon(4))),
            how: how(Some(Store::Weapon(4))),
            sight: "the HUD",
            bay: "weapon bay",
            rotate: rotate_words(15),
            attack: km_words(ATTACK_KM),
            ready: km_words(READY_KM),
        }
    }

    fn every_step() -> impl Iterator<Item = &'static Step> {
        DEPARTURE
            .iter()
            .chain(OBJECTIVE_ROUTE)
            .chain(DISCOVERY)
            .chain(OBJECTIVE_STEPS)
            .chain(RETURN_ROUTE)
            .chain(RETURN_STEPS)
    }

    /// In the other seat the AI pilot flies: no step asks for the flight controls (the takeoff,
    /// the autopilot, the speed, the landing), each objective still has its lock and its shot
    /// (the pilot's bomb run, his attack, else the player's), a landing at an objective asks for
    /// the pilot's seat; the pilot's lesson has none of the other seat's steps.
    #[test]
    fn the_other_seat_has_its_own_lesson() {
        let flying = [
            Action::Flaps,
            Action::Gear,
            Action::Autopilot,
            Action::ThrottleDown,
            Action::ThrottleUp,
            Action::PitchUp,
            Action::Ils,
            Action::Brakes,
        ];
        for f in flights() {
            let plan = lesson(f, &AIMS);
            let seat = |crew: bool| plan.iter().filter(move |e| e.step.seat.fits(crew));
            for e in seat(true) {
                let t = e.step.title;
                assert!(!e.step.keys.iter().any(|k| flying.contains(k)), "{f:?}: {t}");
            }
            assert!(seat(false).all(|e| e.step.seat != Seats::Crew), "{f:?}");
            for (i, aim) in AIMS.into_iter().enumerate() {
                let leg = || seat(true).filter(move |e| e.leg == Leg::Objective(i));
                let has = |t: &str| leg().any(|e| e.step.title.starts_with(t));
                match aim {
                    Aim::Land => assert!(has("Land at"), "{f:?}"),
                    Aim::Ground => {
                        assert!(has("Designate"), "{f:?}");
                        assert!(has("Fire") && (has("The pilot's bomb run") || f.helicopter));
                    }
                    Aim::Air => {
                        assert!(has("Lock") && has("Fire"), "{f:?}");
                        assert_eq!(has("The pilot attacks"), !f.helicopter, "{f:?}");
                    }
                    _ => assert!(has("Close in"), "{f:?} {aim:?}"),
                }
            }
            let last = seat(true).next_back().unwrap().step;
            assert!(std::ptr::eq(last, RETURN_STEPS.last().unwrap()));
            assert!(seat(true).any(|e| e.step.title == "The pilot lands"));
        }
    }

    /// The other seat's alerts: at a console only its own (the lesson waits in the cockpit);
    /// in the cockpit a few seconds' word once airborne, then the threats as the pilot's, the
    /// evasion and the way home the AI pilot's. Its weapons wait for no HUD mode; a seat without
    /// MFDs skips the pages, not the camera.
    #[test]
    fn the_other_seat_is_told_what_is_its() {
        let (mut a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        (a.on_ground, a.fuel) = (false, 10_000.0);
        let mut since = Vec::new();
        let mut alert = |c: &Ctx, now: f32| pick_alert(c, &mut since, now).map(|i| ALERTS[i].title);
        let mut c = ctx(&a, &hud, &mfd);
        c.crew = true;
        c.console = true;
        c.lights.ir_threat = true;
        assert_eq!(alert(&c, 0.0), Some("At the console"));
        c.console = false;
        c.lights = default();
        assert_eq!(alert(&c, 0.0), Some("In the other seat"));
        assert_eq!(alert(&c, WARNING_SECONDS + 1.0), None);
        c.lights.ir_threat = true;
        c.stores = (0, 0, 0);
        let evade = ALERTS.iter().position(|s| s.title == "Evade the missile").unwrap();
        let shown = pick_alert(&c, &mut Vec::new(), 0.0).unwrap();
        assert_eq!(ALERTS[shown].title, "Evade the missile");
        assert_ne!(shown, evade, "the AI pilot's evasion");
        assert_eq!((ALERTS[shown].target)(&c), Target::None);
        // The pilot's seat: none of the other seat's alerts.
        c.crew = false;
        assert_eq!(pick_alert(&c, &mut Vec::new(), 0.0), Some(evade));
        c.lights = default();
        assert_eq!(pick_alert(&c, &mut Vec::new(), 0.0), None);

        let mut modern = MfdState { modern: true, ..default() };
        modern.av.aircraft = crate::aircraft::AircraftKind::F15E;
        let leg = LegState { mode: Some(Hud::Air), ..default() };
        let c = Ctx { leg, ..ctx(&a, &hud, &modern) };
        assert!(c.store_waits());
        assert!(!Ctx { crew: true, ..c }.store_waits());
        let bare = Ctx { screens: false, ..ctx(&a, &hud, &mfd) };
        assert!(bare.no_page(Page::Orders) && bare.no_page(Page::Map) && bare.shows(Page::Weapons));
        assert!(!bare.no_page(Page::Camera));
    }

    /// A fire on board: ejecting only where the crew can (not from the helicopters, the C-5,
    /// the AC-130), a helicopter's collective not throttled back but set down.
    #[test]
    fn a_fire_asks_for_what_the_aircraft_does() {
        // (On the ground: the other seat's word on taking it waits for the air.)
        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        let jet = Flight { ejection: true, retract_gear: true, ..default() };
        let heavy = Flight { ejection: false, ..jet };
        let helicopter = Flight { helicopter: true, ejection: false, ..jet };
        for (flight, eject) in [(jet, true), (heavy, false), (helicopter, false)] {
            for crew in [false, true] {
                let c = Ctx { flight, fire: true, crew, ..ctx(&a, &hud, &mfd) };
                let i = pick_alert(&c, &mut Vec::new(), 0.0).expect("an alert");
                let s = &ALERTS[i];
                assert_eq!(s.title, "Fire on board");
                assert_eq!(s.keys.contains(&Action::Eject), eject, "{flight:?} {crew}");
                assert_eq!(s.detail.contains("be ready to eject"), eject, "{flight:?} {crew}");
            }
        }
        let c = Ctx { flight: helicopter, fire: true, ..ctx(&a, &hud, &mfd) };
        let i = pick_alert(&c, &mut Vec::new(), 0.0).unwrap();
        assert!(ALERTS[i].keys.contains(&Action::ThrottleDown));
    }

    /// A missile reaching the locked target from where the aircraft is (its launch zone) is
    /// fired there: the run's step (the pilot's, his bomb run or attack, the other seat's) does
    /// not hold the shot back until 10 km out.
    #[test]
    fn the_shot_comes_once_in_range() {
        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        let runs: Vec<&Step> = OBJECTIVE_STEPS
            .iter()
            .filter(|s| {
                s.title == "Close in"
                    || s.title == "The pilot's bomb run"
                    || s.title == "The pilot attacks"
            })
            .collect();
        assert_eq!(runs.len(), 4);
        for s in runs {
            let far = Ctx { leg: LegState { locked: true, ..default() }, ..ctx(&a, &hud, &mfd) };
            assert!(!(s.done)(&far), "{}", s.title);
            let leg = LegState { locked: true, in_zone: true, ..default() };
            assert!((s.done)(&Ctx { leg, ..ctx(&a, &hud, &mfd) }), "{}", s.title);
        }
    }

    /// Taking off again from an objective points at what is next: the flaps, the throttle, the
    /// stick.
    #[test]
    fn taking_off_again_points_at_what_is_next() {
        let (hud, mfd) = (HudState::default(), MfdState::default());
        let again = OBJECTIVE_STEPS.iter().find(|s| s.title == "Take off again").unwrap();
        let mut a = Aircraft::new_on_runway(0.0);
        let target = |a: &Aircraft| (again.target)(&ctx(a, &hud, &mfd));
        assert_eq!(target(&a), Target::Action(Action::Flaps));
        a.flaps = true;
        assert_eq!(target(&a), Target::Throttle);
        a.set_thrust = FULL_POWER;
        assert_eq!(target(&a), Target::Stick);
    }

    /// A carrier's catapult fires at full power only (the throttle is asked for all the way)
    /// and throws the aircraft off: no rotation speed. Its deck has no ILS bars and needs no
    /// brakes (a wire stops the jets); a helicopter lands on it as anywhere. A runway's takeoff
    /// rotates at the aircraft's own speed.
    #[test]
    fn a_carrier_has_its_catapult_and_its_deck() {
        let has = |f: Flight, t: &str| lesson(f, &[]).iter().any(|e| e.step.title == t);
        let jet = Flight { ejection: true, retract_gear: true, ..default() };
        let ship = Flight { catapult: true, carrier: true, ..jet };
        let runway_only = ["Rotate at {rotate}", "ILS", "Touch down", "Brakes"];
        let deck_only = ["Catapult launch", "Touch down on the deck"];
        for t in runway_only {
            assert!(has(jet, t) && !has(ship, t), "{t}");
        }
        for t in deck_only {
            assert!(!has(jet, t) && has(ship, t), "{t}");
        }
        let helicopter = Flight { helicopter: true, ..ship };
        assert!(!runway_only.into_iter().chain(deck_only).any(|t| has(helicopter, t)));
        assert!(has(helicopter, "Land"));

        let (hud, mfd) = (HudState::default(), MfdState::default());
        let throttle = |f: Flight| {
            DEPARTURE.iter().find(|s| s.title == "Full throttle" && (s.only)(f)).unwrap()
        };
        let mut a = Aircraft::new_on_runway(0.0);
        a.set_thrust = 96.0;
        assert!((throttle(jet).done)(&ctx(&a, &hud, &mfd)));
        assert!(!(throttle(ship).done)(&ctx(&a, &hud, &mfd)));
        a.set_thrust = FULL_POWER;
        assert!((throttle(ship).done)(&ctx(&a, &hud, &mfd)));

        assert_eq!(rotate_words(15), "about 150 knots");
        assert_eq!(rotate_words(0), "flying speed");
        a.stall_speed = 140.0 * 27.0;
        a.gees = 16.0;
        assert_eq!(rotate_tens(&a), 15);
    }

    /// A V/STOL jet (the AV-8B) takes off and lands on its nozzles: the nozzles to the hover
    /// stop and full power, then aft again; home, slowed down on them to a hover and set down.
    /// No runway's steps (the flaps, the rotation, the ILS, the brakes).
    #[test]
    fn a_vertical_jet_flies_on_its_nozzles() {
        let has = |f: Flight, t: &str| lesson(f, &[]).iter().any(|e| e.step.title == t);
        let hover = 0.85;
        let harrier =
            Flight { ejection: true, retract_gear: true, hover: Some(hover), ..default() };
        let vertical = [
            "Nozzles to the hover stop",
            "Vertical takeoff",
            "Nozzles aft",
            "Nozzles down",
            "Vertical landing",
        ];
        let runway = ["Flaps down", "Full throttle", "Rotate at {rotate}", "ILS", "Brakes"];
        for t in vertical {
            assert!(has(harrier, t) && !has(Flight { hover: None, ..harrier }, t), "{t}");
        }
        for t in runway.into_iter().chain(["Touch down", "Reduce the throttle"]) {
            assert!(!has(harrier, t), "{t}");
        }
        // Back to the carrier: vertically too (the wires are the other jets').
        let ship = Flight { carrier: true, ..harrier };
        assert!(has(ship, "Vertical landing") && !has(ship, "Touch down on the deck"));

        let (hud, mfd) = (HudState::default(), MfdState::default());
        let step = |t: &str| every_step().find(|s| s.title == t).unwrap();
        let mut a = Aircraft::new_on_runway(0.0);
        let done =
            |s: &Step, a: &Aircraft| (s.done)(&Ctx { flight: harrier, ..ctx(a, &hud, &mfd) });
        assert!(!done(step("Nozzles to the hover stop"), &a));
        a.nozzle_lever = hover;
        assert!(done(step("Nozzles to the hover stop"), &a));
        assert!(!done(step("Nozzles aft"), &a));
        (a.on_ground, a.velocity) = (false, 100.0 * 27.0);
        assert!(!done(step("Nozzles down"), &a));
        a.velocity = 40.0 * 27.0;
        assert!(done(step("Nozzles down"), &a));
        a.nozzle_lever = 0.0;
        assert!(done(step("Nozzles aft"), &a));
    }

    /// The gunship (the AC-130) puts its pod on the target, orbits it to the left until its side
    /// guns bear and fires them: no lock, run or store of the jets. At its gunner's console the AI
    /// pilot flies there and orbits: the pod, then the guns.
    #[test]
    fn the_gunship_orbits_and_fires_its_side_guns() {
        use stealth_sim::gunship::SideGuns;
        let f = Flight { gunship: true, retract_gear: true, ..default() };
        let plan = lesson(f, &[Aim::Ground]);
        let at = |t: &str| plan.iter().position(|e| e.step.title == t && e.step.seat.fits(false));
        let (pod, orbit, fire) =
            (at("Pod on the {target}"), at("Orbit the {target}"), at("Fire the side guns"));
        assert!(pod.is_some() && pod < orbit && orbit < fire, "{pod:?} {orbit:?} {fire:?}");
        for t in ["Designate the {target}", "Air-to-ground mode", "Close in", "Fire the {weapon}"] {
            assert!(at(t).is_none(), "{t}");
        }

        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        let guns = |tof, out_of_gimbal, rounds| {
            Some(SideGuns { rounds: [rounds, 0], tof, out_of_gimbal, ..default() })
        };
        let step = |t: &str| &plan[at(t).unwrap()].step;
        let done = |t: &str, side_guns| {
            (step(t).done)(&Ctx { flight: f, side_guns, ..ctx(&a, &hud, &mfd) })
        };
        assert!(!done("Pod on the {target}", guns(0, true, 10)));
        assert!(done("Pod on the {target}", guns(30, true, 10)));
        assert!(!done("Orbit the {target}", guns(30, true, 10)));
        assert!(done("Orbit the {target}", guns(30, false, 10)));
        assert!(!done("Fire the side guns", guns(30, false, 10)));
        assert!(done("Fire the side guns", guns(30, false, 0)));

        let console = |flight, leg, side_guns| {
            let c =
                Ctx { flight, leg, side_guns, crew: true, console: true, ..ctx(&a, &hud, &mfd) };
            ALERTS[pick_alert(&c, &mut Vec::new(), 0.0).unwrap()].title
        };
        let far = LegState { mode: Some(Hud::Gnd), ..default() };
        let near = LegState { near: true, ..far };
        assert_eq!(console(f, far, guns(0, true, 10)), "The gunner's console");
        assert_eq!(console(f, LegState::default(), guns(0, true, 10)), "The gunner's console");
        assert_eq!(console(f, near, guns(0, true, 10)), "Pod on the {target}");
        assert_eq!(console(f, near, guns(30, true, 10)), "Fire the side guns");
        assert_eq!(console(Flight { gunship: false, ..f }, near, None), "At the console");
    }

    /// A submarine hunt (the MH-60R): no camera, run or lock on what is under the sea. From the
    /// pilot's seat the MAD and the torpedo; at the sensor operator's console, the AI pilot
    /// flying, a BT, the DIFARs, a contact marked on two of them, then the torpedo.
    #[test]
    fn a_submarine_hunt_has_its_sensors() {
        let f = Flight { helicopter: true, hunt: true, ..default() };
        let plan = lesson(f, &[Aim::Hunt]);
        let at = |t: &str| plan.iter().position(|e| e.step.title == t && e.step.seat.fits(false));
        let steps = ["The hunt", "MAD down", "MAD runs", "Drop the {weapon}"].map(at);
        assert!(steps[0].is_some() && steps.is_sorted(), "{steps:?}");
        for t in ["Target camera", "Approach the {target}", "Close in", "Designate the {target}"] {
            assert!(at(t).is_none(), "{t}");
        }

        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        let done = |t: &str, hunt| {
            (plan[at(t).unwrap()].step.done)(&Ctx { flight: f, hunt, ..ctx(&a, &hud, &mfd) })
        };
        let start = HuntState { bts: 2, difars_left: 4, ..default() };
        assert!(!done("MAD down", start) && done("MAD down", HuntState { mad: true, ..start }));
        assert!(!done("MAD runs", start) && done("MAD runs", HuntState { fix: true, ..start }));

        let console = |flight, hunt| {
            let c = Ctx { flight, hunt, crew: true, console: true, ..ctx(&a, &hud, &mfd) };
            ALERTS[pick_alert(&c, &mut Vec::new(), 0.0).unwrap()].title
        };
        assert_eq!(console(f, start), "Drop a BT buoy");
        let layer = HuntState { layer: true, ..start };
        assert_eq!(console(f, layer), "Lay the DIFARs");
        let laid = HuntState { difars: 2, ..layer };
        assert_eq!(console(f, laid), "Mark the submarine");
        assert_eq!(console(f, HuntState { fix: true, ..laid }), "The torpedo");
        assert_eq!(console(Flight { hunt: false, ..f }, start), "At the console");
    }

    /// The steering, the lock and the cues are where the seat shows them: the HUD, else the
    /// helmet display, else the back seat's displays. The bay's step names what opens.
    #[test]
    fn the_texts_name_the_seat_sight_and_the_bay() {
        use super::super::layout::PanelStyle;
        use crate::aircraft::Hmd;
        assert_eq!(sight(PanelStyle::F16, Hmd::Hmcs), "the HUD");
        assert_eq!(sight(PanelStyle::Ah1z, Hmd::Full), "the HUD");
        assert_eq!(sight(PanelStyle::F35c, Hmd::Hmds), "the helmet display");
        assert_eq!(sight(PanelStyle::Oh58, Hmd::Full), "the helmet display");
        assert_eq!(sight(PanelStyle::Ea18gEwo, Hmd::Hmcs), "the displays");
        assert_eq!(sight(PanelStyle::F14Rio, Hmd::None), "the displays");
        let words = Words { sight: "the helmet display", bay: "cargo ramp", ..words() };
        assert_eq!(
            fill("Lock {name}: a box frames it on {sight}", &words),
            "Lock the next target: a box frames it on the helmet display"
        );
        assert_eq!(fill("Open the {bay}", &words), "Open the cargo ramp");
        for s in every_step().chain(ALERTS) {
            for text in [s.title, s.detail] {
                assert!(!text.contains("HUD's") && !text.contains("the HUD "), "{}", s.title);
            }
        }
    }

    #[test]
    fn every_step_says_what_to_do() {
        for s in every_step().chain(ALERTS) {
            assert!(!s.title.is_empty() && !s.detail.is_empty(), "{}", s.title);
        }
        // The last one stays up (until it times out), whatever the flight.
        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        for f in flights() {
            let last = lesson(f, &AIMS).last().unwrap().step;
            assert!(std::ptr::eq(last, RETURN_STEPS.last().unwrap()));
            assert!(!(last.done)(&ctx(&a, &hud, &mfd)));
        }
    }

    /// Every flight takes off, flies to each objective and does what it asks for, comes back
    /// and lands: hands off (the autopilot) before eyes down (the displays to discover, on each
    /// leg's cruise), ready (the store, the camera, the HUD mode) before faster time, the
    /// autopilot on until near the target, then the run.
    #[test]
    fn every_lesson_flies_each_objective() {
        for f in flights() {
            let plan = lesson(f, &AIMS);
            for phase in [TAKEOFF, CRUISE, RETURN, LANDING] {
                assert!(plan.iter().any(|e| e.step.phase == phase), "{f:?}: {phase}");
            }
            // The takeoff alone before the first objective's route.
            let departure = plan.iter().take_while(|e| e.leg == Leg::Departure);
            assert!(departure.clone().count() > 0, "{f:?}");
            assert!(departure.clone().all(|e| e.step.phase == TAKEOFF), "{f:?}");
            for (i, aim) in AIMS.into_iter().enumerate() {
                let steps: Vec<&Entry> =
                    plan.iter().filter(|e| e.leg == Leg::Objective(i)).collect();
                let at = |t: &str| steps.iter().position(|e| e.step.title.starts_with(t));
                // The way there, then a store fired, or a landing.
                assert!(steps[0].step.title.starts_with("Waypoint to"), "{f:?} {aim:?}");
                let fires = steps.iter().any(|e| e.step.keys.contains(&Action::FireWeapon));
                assert_eq!(fires, aim != Aim::Land, "{f:?} {aim:?}");
                assert_eq!(at("Land at").is_some(), aim == Aim::Land, "{f:?} {aim:?}");
                // Every display to discover on the way to each objective (done once, where the
                // cruise is long enough), after the autopilot.
                let discovery: Vec<usize> =
                    (0..steps.len()).filter(|&k| steps[k].discovery.is_some()).collect();
                assert_eq!(discovery.len(), DISCOVERY.len(), "{f:?} {aim:?}");
                let autopilot = at("Autopilot to").unwrap();
                assert!(discovery.iter().all(|&k| autopilot < k), "{f:?} {aim:?}");
                // The story: the flight plan (the map before its list, no going back to the
                // map; what is around), the orders, the store they call for, faster time, the
                // cruise on the map's route; 50 km out the autopilot off, the threats and the
                // camera (the attack mode first), the approach; 30 km out getting ready (slower,
                // the lock); then the run.
                let order = [
                    "Map page",
                    "The route on the map",
                    "Waypoint page",
                    "The waypoint list",
                    "Tactical page",
                    "Zoom",
                    "Mission orders page",
                    "Read your orders",
                    "Time acceleration",
                    "Fly to",
                    "Target camera",
                    "Approach",
                    "Autopilot off",
                    "Close in",
                ];
                let order: Vec<usize> = order.iter().map(|t| at(t).unwrap()).collect();
                assert!(order.is_sorted(), "{f:?} {aim:?}: {order:?}");
                assert_eq!(steps[order[6]].discovery, Some(ORDERS), "{f:?} {aim:?}");
                let store = [at("Weapons page"), at("Select the")];
                assert!(store.iter().all(|s| s.is_some() == (aim != Aim::Land)), "{f:?} {aim:?}");
                for s in store.into_iter().flatten() {
                    assert!(order[7] < s && s < order[8], "{f:?} {aim:?}");
                }
                let run = order[13];
                for later in ["Open the {bay}", "Fire", "Take the", "Drop"] {
                    assert!(at(later).is_none_or(|s| s > run), "{f:?} {aim:?}: {later}");
                }
                let slow = at("Slow down");
                assert_eq!(slow.is_some(), run_slower(Flight { aim: Some(aim), ..f }));
                assert!(slow.is_none_or(|s| order[11] < s && s < order[12]), "{f:?} {aim:?}");
                // 50 km out the threats on the HSD, then the attack mode (a target on the
                // ground's, an aircraft's), then the camera.
                let threats = (order[9]..steps.len())
                    .find(|&k| steps[k].step.title == "Tactical page")
                    .unwrap();
                assert!(order[9] < threats && threats < order[10], "{f:?} {aim:?}");
                let modes = [
                    (at("Air-to-ground mode"), ground(Flight { aim: Some(aim), ..f })),
                    (at("Air-to-air mode"), air(Flight { aim: Some(aim), ..f })),
                ];
                for (mode, wanted) in modes {
                    assert_eq!(mode.is_some(), wanted, "{f:?} {aim:?}");
                    assert!(mode.is_none_or(|s| threats < s && s < order[10]), "{f:?} {aim:?}");
                }
                // Normal time is an alert, before any step.
                assert!(at("Normal time").is_none(), "{f:?} {aim:?}");
                assert_eq!(
                    at("Open the {bay}").is_some(),
                    f.bomb_bay && aim != Aim::Land,
                    "{f:?} {aim:?}"
                );
            }
            // Home: the displays not discovered yet (not the orders), faster time, the ILS (to
            // a runway) before the autopilot off and the touch down.
            let home: Vec<&Entry> = plan.iter().filter(|e| e.leg == Leg::Return).collect();
            let find = |t: &str| home.iter().position(|e| e.step.title.starts_with(t));
            let at = |t: &str| find(t).unwrap();
            assert_eq!(home.iter().filter(|e| e.discovery.is_some()).count(), DISCOVERY.len() - 2);
            assert!(at("Autopilot to") < at("Map page") && at("Zoom") < at("Time acceleration"));
            assert_eq!(find("ILS").is_some(), runway(f), "{f:?}");
            assert!(find("ILS").is_none_or(|s| at("Fly to") < s && s < at("Autopilot off")));
            // The objectives in order, each one's steps together.
            let mut legs: Vec<Leg> = plan.iter().map(|e| e.leg).collect();
            legs.dedup();
            let objectives = (0..AIMS.len()).map(Leg::Objective);
            let want: Vec<Leg> =
                [Leg::Departure].into_iter().chain(objectives).chain([Leg::Return]).collect();
            assert_eq!(legs, want, "{f:?}");
        }
    }

    /// The route on the map is looked at where the map draws it: before the waypoint list with
    /// the modern MAP format and the hires classic map, after it (the WAY page up) on the DOS
    /// era map.
    #[test]
    fn the_route_shows_on_the_map() {
        let (a, hud) = (Aircraft::new_on_runway(0.0), HudState::default());
        let at = |t: &'static str| DISCOVERY.iter().enumerate().filter(move |(_, s)| s.title == t);
        let routes: Vec<(usize, &Step)> = at("The route on the map").collect();
        let list = at("The waypoint list").next().unwrap().0;
        assert!(routes.len() == 2 && routes[0].0 < list && list < routes[1].0);
        for (modern, hires, shown) in [(true, false, 0), (false, true, 0), (false, false, 1)] {
            let mfd = MfdState { modern, hires, ..default() };
            let c = ctx(&a, &hud, &mfd);
            for (k, (_, s)) in routes.iter().enumerate() {
                assert_eq!((s.done)(&c), k != shown, "modern {modern}, hires {hires}");
            }
        }
        // The cruise on the route: the DOS era map (on the left) wants the WAY page up first.
        let dos = MfdState { modern: false, hires: false, ..default() };
        let target = |mfd: &MfdState| ctx(&a, &hud, mfd).route_way();
        assert_eq!(target(&dos), Target::Effect(Effect::Action(Action::SelectWaypoint)));
        let dos_way = MfdState { modern: false, hires: false, right: RightMfd::Way, ..default() };
        assert_eq!(target(&dos_way), Target::Display(CanvasRole::Left));
        let hires = MfdState { modern: false, hires: true, ..default() };
        assert_eq!(target(&hires), Target::Display(CanvasRole::Left));
        // The modern MAP format first (the HSD shows on the left).
        let modern = MfdState { modern: true, ..default() };
        assert!(matches!(target(&modern), Target::Button(_, Action::Maps)));
    }

    /// A jammed bay (it no longer closes) and a store spent without hitting (nothing left to
    /// fire) do not hold the lesson: the way on to the next objective, then home.
    #[test]
    fn a_jammed_bay_or_a_spent_store_moves_on() {
        let (mut a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        a.bay_open = true;
        let close = OBJECTIVE_STEPS.iter().find(|s| s.title == "Close the {bay}").unwrap();
        let c = ctx(&a, &hud, &mfd);
        assert!(!(close.done)(&c));
        assert!((close.done)(&Ctx { jammed: true, ..c }));
        let shots = ["Fire the {weapon}", "Take the photo", "Drop the supplies"];
        for step in OBJECTIVE_STEPS.iter().filter(|s| shots.contains(&s.title)) {
            let armed = LegState { best: Some(Store::Gun), ..default() };
            assert!(!(step.done)(&Ctx { leg: armed, ..ctx(&a, &hud, &mfd) }), "{}", step.title);
            assert!((step.done)(&ctx(&a, &hud, &mfd)), "{}", step.title);
        }
    }

    /// With the realistic avionics a weapon is selected in its HUD mode only: the store's steps
    /// wait for the attack mode, then come back (in NAV, SEL could not select it).
    #[test]
    fn the_store_waits_for_its_mode() {
        let a = Aircraft::new_on_runway(0.0);
        let step = |t: &str| OBJECTIVE_STEPS.iter().find(|s| s.title == t).unwrap();
        let (page, select) = (step("Weapons page"), step("Select the {weapon}"));
        let leg = LegState { best: Some(Store::Gun), mode: Some(Hud::Gnd), ..default() };
        for modern in [false, true] {
            // The SMS not up (the classic map and TAC page, the modern HSD and TGP).
            let mut mfd = MfdState { modern, right: RightMfd::Way, ..default() };
            mfd.av.formats[1] = Format::Tgp;
            for mode in [Hud::Nav, Hud::Gnd] {
                let hud = HudState { mode, ..default() };
                let c = Ctx { leg, ..ctx(&a, &hud, &mfd) };
                let waits = modern && mode == Hud::Nav;
                assert_eq!((page.done)(&c), waits, "modern {modern}, {mode:?}");
                assert_eq!((select.done)(&c), waits, "modern {modern}, {mode:?}");
            }
        }
    }

    /// The autopilot asked for on (to the target) and off (for the attack) never at the same
    /// distance: either way round, the other step would show next, back and forth.
    #[test]
    fn the_autopilot_is_never_asked_for_on_and_off() {
        const { assert!(HANDS_KM < ATTACK_KM && ATTACK_KM < READY_KM) };
        let (hud, mfd) = (HudState::default(), MfdState::default());
        let step = |t: &str| OBJECTIVE_ROUTE.iter().chain(OBJECTIVE_STEPS).find(|s| s.title == t);
        let (on, off) =
            (step("Autopilot to the {target}").unwrap(), step("Autopilot off").unwrap());
        // Far, getting ready (50 km), near (30 km), by hand (15 km).
        for (ready, near, hands) in
            [(false, false, false), (true, false, false), (true, true, false), (true, true, true)]
        {
            let mut a = Aircraft::new_on_runway(0.0);
            a.on_ground = false;
            let leg = LegState { ready, near, hands, ..default() };
            a.autopilot_alt = 0.0;
            let wants_on = !(on.done)(&Ctx { leg, ..ctx(&a, &hud, &mfd) });
            a.autopilot_alt = 1000.0;
            let wants_off = !(off.done)(&Ctx { leg, ..ctx(&a, &hud, &mfd) });
            assert!(!(wants_on && wants_off), "ready {ready}, near {near}, hands {hands}");
        }
    }

    /// A display counts once in the lesson's length: where it was discovered, else on the next
    /// leg it may still come on.
    #[test]
    fn a_display_is_discovered_once() {
        let f = Flight { bomb_bay: true, ejection: true, retract_gear: true, ..default() };
        let mut t = Tutorial { plan: lesson(f, &[Aim::Ground, Aim::Ground]), ..default() };
        t.discovered = vec![None; DISCOVERY.len()];
        // (The pilot's: the other seat's steps count in it only.)
        let all = t.plan.iter().filter(|e| e.step.seat.fits(false)).count();
        let copies = t.plan.iter().filter(|e| e.discovery.is_some()).count() - DISCOVERY.len();
        assert_eq!(copies, 2 * DISCOVERY.len() - 2);
        assert_eq!(t.progress(), (1, all - copies));
        // Not discovered on the way to the primary: still to come.
        t.at = t.plan.iter().position(|e| e.leg == Leg::Objective(1)).unwrap();
        assert_eq!(t.progress().1, all - copies);
        for (i, e) in t.plan.iter().enumerate() {
            if e.leg == Leg::Objective(0)
                && let Some(k) = e.discovery
            {
                t.discovered[k] = Some(i);
            }
        }
        t.at = t.plan.len() - 1;
        assert_eq!(t.progress(), (all - copies, all - copies));
        // In the other seat its own steps count instead of the pilot's.
        t.crew = true;
        let crew = t.plan.iter().filter(|e| e.step.seat.fits(true)).count();
        assert_eq!(t.progress(), (crew - copies, crew - copies));
        assert!(crew < all, "{crew} {all}");
    }

    /// A store before an objective's steps say it: the camera, the supplies, the missile that
    /// locks the farthest, the weapon that does the most against the target, else the gun.
    #[test]
    fn the_store_fits_the_objective() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let data = SimData::load_json(&assets.join("sim")).unwrap();
        let best = |aim, class, carried: &[(i32, i32)], gun| {
            best_store(aim, class, carried, gun, &data).map(|s| store_name(Some(s), &data))
        };
        let name = |s: &str| Some(s.to_string());
        // HARM, Harpoon, Maverick, Sidewinders: against a ship the Harpoon, a radar the HARM.
        let strike = [(2, 1), (4, 1), (5, 2), (0, 4)];
        assert_eq!(best(Aim::Ground, 12, &strike, true), name("Harpoon (AGM-84A)"));
        assert_eq!(best(Aim::Ground, 8, &strike, true), name("HARM (AGM-88A)"));
        // A runway: the Durandal; a bridge: the Paveway.
        let bombs = [(6, 2), (8, 2), (9, 3)];
        assert_eq!(best(Aim::Ground, 1, &bombs, true), name("Durandal (BLU-107)"));
        assert_eq!(best(Aim::Ground, 4, &bombs, true), name("Paveway (GBU-12)"));
        // Spent stores do not count; nothing that fits: the gun if it does anything.
        assert_eq!(best(Aim::Ground, 12, &[(4, 0), (6, 2)], true), name("Paveway (GBU-12)"));
        assert_eq!(best(Aim::Ground, 12, &[(8, 2)], false), None);
        // Aircraft: the AMRAAM before the Sidewinder, the gun once they are spent.
        let missiles = [(0, 4), (1, 3)];
        assert_eq!(best(Aim::Air, 0, &missiles, true), name("AMRAAM (AIM-120)"));
        assert_eq!(best(Aim::Air, 0, &[(0, 0), (6, 2)], true), name("gun"));
        // The camera, the supplies; a landing needs none.
        assert_eq!(best(Aim::Photo, 3, &[(16, 1), (6, 2)], true), name("camera"));
        assert_eq!(best(Aim::Drop, 3, &[(18, 1)], true), name("supplies"));
        assert_eq!(best(Aim::Land, 3, &strike, true), None);
    }

    /// The attack begins as far out as the store's missile locks on, 30 km at least: the
    /// AMRAAM, the Phoenix, the Harpoon and the HARM from farther, the Sidewinder, the bombs and
    /// the gun from 30 km.
    #[test]
    fn a_long_range_missile_attacks_from_farther() {
        use crate::loadout::PHOENIX;
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let data = SimData::load_json(&assets.join("sim")).unwrap();
        let km = |w: i32| attack_km(Some(Store::Weapon(w)), &data);
        assert_eq!(km(0), ATTACK_KM);
        assert_eq!(km(6), ATTACK_KM);
        assert_eq!(attack_km(Some(Store::Gun), &data), ATTACK_KM);
        assert_eq!(attack_km(None, &data), ATTACK_KM);
        for w in [1, 2, 4] {
            assert!(km(w) > ATTACK_KM, "{w}: {}", km(w));
        }
        assert!(km(PHOENIX.into()) > km(1), "{}", km(PHOENIX.into()));
        assert_eq!(km_words(37.4), "about 35 km");
        assert_eq!(capital("about 55 km"), "About 55 km");
    }

    /// An air mission: the special aircraft first (shot down where it flies), then a target on
    /// the ground.
    #[test]
    fn objectives_follow_the_mission() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let gdata = stealth_mission::GameData::load_json(&assets.join("mission")).unwrap();
        let settings = stealth_mission::MissionSettings {
            theater: 0,
            kind: MissionKind::Air,
            ..Default::default()
        };
        let m = stealth_mission::generate(&gdata, &settings, stealth_mission::Seed::Srand(0x1a2b))
            .unwrap();
        let o = objectives(&m);
        assert_eq!(
            o.iter().map(|o| (o.k, o.aim)).collect::<Vec<_>>(),
            [(0, Aim::Air), (1, Aim::Ground)]
        );
        assert!(o[0].unit.is_some() && o[1].unit.is_none());
    }

    /// No text names the real target: its name, nor its kind (the orders page tells it).
    #[test]
    fn the_texts_never_name_the_target() {
        let words = words();
        assert_eq!(
            fill("Flies the waypoints to {name}; any stick input takes the controls back", &words),
            "Flies the waypoints to the next target; any stick input takes the controls back"
        );
        for s in every_step() {
            assert!(!s.title.contains("{what}") && !s.detail.contains("{what}"), "{}", s.title);
            assert!(!s.detail.starts_with("{name}"), "{}", s.title);
        }
    }

    /// The waypoints lead to the primary, the secondary, then home (a planned route's points
    /// in between).
    #[test]
    fn the_route_has_a_leg_per_objective() {
        let w = |current, anchors: Vec<usize>| Waypoints {
            current,
            ..Waypoints::planned(vec![crate::hud::Waypoint { east: 0.0, north: 0.0 }; 6], anchors)
        };
        assert_eq!([0, 1, 2, 3].map(|c| route_leg(&w(c, vec![]))), [0, 0, 1, 2]);
        // N1 P N2 S N3 L.
        let legs = [0, 1, 2, 3, 4, 5].map(|c| route_leg(&w(c, vec![0, 1, 3, 5])));
        assert_eq!(legs, [0, 0, 1, 1, 2, 2]);
    }

    /// The first threat that applies: a missile's countermeasure while there is some and it is
    /// not out yet, else evading; a radar tracking only away from the objective.
    #[test]
    fn threats_come_first() {
        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        let mut since = Vec::new();
        let mut alert = |c: &Ctx, now: f32| pick_alert(c, &mut since, now).map(|i| &ALERTS[i]);
        let title = |s: Option<&Step>| s.map(|s| s.title);
        let mut c = ctx(&a, &hud, &mfd);
        assert_eq!(title(alert(&c, 0.0)), None);
        c.stores = (4, 4, 2);
        c.lights.rad_threat = true;
        assert_eq!(title(alert(&c, 0.0)), Some("Radar-guided missile: chaff"));
        // Chaff released (its lamp, then out again): evade, chaff no longer asked for.
        c.lights.chaff = true;
        c.countered = c.countered.update(&c.lights, c.stores, c.stores, false);
        c.lights.chaff = false;
        let evade = alert(&c, 0.0).unwrap();
        assert_eq!(evade.title, "Evade the missile");
        assert_eq!((evade.target)(&c), Target::Action(Action::Decoy));
        c.lights = default();
        c.countered = default();
        c.lights.ir_threat = true;
        c.stores.0 = 0;
        assert_eq!(title(alert(&c, 0.0)), Some("Evade the missile"));
        c.lights = default();
        c.tracked = true;
        assert_eq!(title(alert(&c, 0.0)), Some("Tracked by a radar"));
        c.countered = c.countered.update(&c.lights, (4, 4, 1), c.stores, true);
        assert_eq!(title(alert(&c, 0.0)), None, "a decoy released");
        c.countered = default();
        c.leg.near = true;
        assert_eq!(title(alert(&c, 0.0)), None);
        // A fire is a warning: shown when it starts, then the lesson again until another one.
        c.fire = true;
        assert_eq!(title(alert(&c, 1.0)), Some("Fire on board"));
        assert_eq!(title(alert(&c, 1.0 + WARNING_SECONDS)), None);
        c.fire = false;
        assert_eq!(title(alert(&c, 20.0)), None);
        c.fire = true;
        assert_eq!(title(alert(&c, 21.0)), Some("Fire on board"));
        // In the air: too slow is a stall, before everything; low fuel is a warning.
        let mut flying = Aircraft::new_on_runway(0.0);
        (flying.on_ground, flying.stall_speed, flying.velocity) = (false, 100.0, 90.0);
        flying.fuel = 1500.0 - 1.0;
        let mut c = ctx(&flying, &hud, &mfd);
        c.lights.rad_threat = true;
        assert_eq!(title(alert(&c, 30.0)), Some("Stall"));
        flying.velocity = 200.0;
        let c = ctx(&flying, &hud, &mfd);
        assert_eq!(title(alert(&c, 30.0)), Some("Low fuel"));
    }

    /// A countermeasure counts against the threats it fits, from its release (its lamp, or one
    /// fewer left without a free slot to light it) until the threat is over.
    #[test]
    fn countermeasures_count_until_the_threat_is_over() {
        let mut lights = stealth_sim::Lights { rad_threat: true, ir_threat: true, ..default() };
        let none = Countered::default();
        let both = (4, 4, 2);
        assert_eq!(none.update(&lights, both, both, true), none);
        // Flares against the infrared missile only; one fewer without a lamp counts.
        let c = none.update(&lights, (3, 4, 2), both, true);
        assert_eq!(c, Countered { ir: true, ..none });
        // The ECM against the radar-guided missile and the tracking radar, as long as they last.
        lights.ecm = true;
        let c = c.update(&lights, (3, 4, 2), (3, 4, 2), true);
        assert_eq!(c, Countered { radar: true, ir: true, tracking: true });
        lights = stealth_sim::Lights { rad_threat: true, ..default() };
        assert_eq!(
            c.update(&lights, (3, 4, 2), (3, 4, 2), false),
            Countered { radar: true, ..none }
        );
        // A decoy against all three.
        lights =
            stealth_sim::Lights { rad_threat: true, ir_threat: true, decoy: true, ..default() };
        assert_eq!(
            none.update(&lights, both, both, true),
            Countered { radar: true, ir: true, tracking: true }
        );
    }

    /// Faster time only for a long cruise, asked for once; getting near with it on (60 km with
    /// ACCEL, 75 at x2, 90 at x3), normal time comes before any step. Never set by the lesson.
    #[test]
    fn time_comes_back_to_normal_sooner_the_faster_it_runs() {
        assert_eq!(NORMAL_TIME_KM[1..], [60.0, 75.0, 90.0]);
        let (a, hud, mfd) =
            (Aircraft::new_on_runway(0.0), HudState::default(), MfdState::default());
        let faster = OBJECTIVE_STEPS.iter().find(|s| s.title == "Time acceleration").unwrap();
        let mut c = ctx(&a, &hud, &mfd);
        assert!((faster.done)(&c));
        c.leg.leisure = true;
        assert!((faster.done)(&c));
        c.leg.long_way = true;
        assert!(!(faster.done)(&c));
        c.passed = true;
        assert!((faster.done)(&c));
        let mut since = Vec::new();
        let mut alert = |c: &Ctx| pick_alert(c, &mut since, 0.0).map(|i| ALERTS[i].title);
        c.accel = true;
        assert_eq!(alert(&c), None);
        c.leg.time_back = true;
        assert_eq!(alert(&c), Some("Normal time"));
        c.accel = false;
        assert_eq!(alert(&c), None);
    }

    #[test]
    fn the_texts_name_the_objective_and_the_store() {
        let words = Words { name: "Missile Boat", ..words() };
        assert_eq!(fill(OBJECTIVE, &words), "PRIMARY TARGET");
        assert_eq!(fill("Select the {weapon}", &words), "Select the Harpoon (AGM-84A)");
        assert_eq!(
            fill("{why}", &words),
            "It is the weapon on board that does the most damage against the target"
        );
        assert_eq!(fill("Lock {name}", &words), "Lock Missile Boat");
        // How it is used: the loadout editor's lines, one each; nothing for the gun.
        assert_eq!(
            fill("Release it{how}", &words),
            "Release it\nRange: 6-41 km\nLaunch: 2,000-5,000 ft"
        );
        assert_eq!(how(Some(Store::Gun)), "");
        assert_eq!(how(None), "");
    }

    /// The pages read the same with the classic and the modern avionics (the modern: formats).
    #[test]
    fn pages_follow_the_avionics() {
        let (a, hud) = (Aircraft::new_on_runway(0.0), HudState::default());
        let mut mfd = MfdState { modern: false, ..default() };
        let page = |mfd: &MfdState, p| ctx(&a, &hud, mfd).page(p);
        // Classic: the map on the left, the orders on the right.
        assert_eq!(page(&mfd, Page::Map), Some(MfdSide::Left));
        assert_eq!(page(&mfd, Page::Tactical), None);
        assert_eq!(page(&mfd, Page::Orders), Some(MfdSide::Right));
        // Modern: the HSD on the left, the SMS on the right (on its weapons list, ORD for the
        // orders).
        mfd.modern = true;
        assert_eq!(page(&mfd, Page::Tactical), Some(MfdSide::Left));
        assert_eq!(page(&mfd, Page::Map), None);
        assert_eq!(page(&mfd, Page::Weapons), Some(MfdSide::Right));
        assert_eq!(page(&mfd, Page::Orders), None);
        mfd.av.sms_ord = true;
        assert_eq!(page(&mfd, Page::Orders), Some(MfdSide::Right));
        assert_eq!(page(&mfd, Page::Weapons), None);
        let button = |mfd: &MfdState, p| ctx(&a, &hud, mfd).page_button(p);
        assert_eq!(button(&mfd, Page::Weapons), Target::Cmd(MfdCmd::Sms(false)));
        // The map is on the left MFD's bottom row.
        let map = crate::avionics::formats(MfdSide::Left, false, false)
            .iter()
            .position(|&f| f == Format::Map)
            .unwrap() as u8;
        assert_eq!(
            button(&mfd, Page::Map),
            Target::Button(MfdCmd::Row(MfdSide::Left, map), Action::Maps)
        );
        // One MFD (the Tornado's): the right MFD's formats come up on the left one.
        let mut one = MfdState { modern: true, ..default() };
        one.av.set_mfds(1);
        for p in [Page::Orders, Page::Camera] {
            let Target::Button(MfdCmd::Row(side, _) | MfdCmd::Assign(side, _), _) = button(&one, p)
            else {
                panic!("{p:?}")
            };
            assert_eq!(side, MfdSide::Left, "{p:?}");
        }
        // Every button a modern page step points at is on the MFDs.
        let pages = [Page::Orders, Page::Weapons, Page::Waypoints, Page::Tactical, Page::Map];
        for p in pages.into_iter().chain([Page::Camera]) {
            let (Target::Cmd(cmd) | Target::Button(cmd, _)) = button(&mfd, p) else {
                panic!("{p:?}")
            };
            let on_mfd = [MfdSide::Left, MfdSide::Right].into_iter().any(|side| {
                (0..crate::mfd::OSB_COUNT)
                    .any(|slot| osb(side, slot, &mfd).is_some_and(|o| o.1 == OsbFn::Cmd(cmd)))
            });
            assert!(on_mfd, "{p:?}");
        }
    }

    /// The controls the steps and the threats point at are in every cockpit model, whatever
    /// the avionics (else only the box shows): the F-16's NAV is its A-A cap, the classic
    /// panel's display caps stand for the bezel buttons, WP+ and WP- are on an MFD page in most
    /// cockpits (the Tornado's one MFD: the modern HSI's only). The autopilot flies the
    /// helicopters too. The RAH-66 opens its bay with the key only (the bay steps show their box
    /// alone).
    #[test]
    fn step_buttons_are_in_the_cockpits() {
        use super::super::controls::parse_effect;
        use Action::*;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/models");
        let jet = [Flaps, Autopilot, Gear, Brakes, Ils, BayDoors];
        let heli = [Autopilot, Ils];
        let armed = [Chaff, Flare, Decoy, SelectWeapon, DesignateTarget, NearestTarget];
        let cockpits: [(&str, &[Action], &[Action]); 12] = [
            ("classic", &jet, &armed),
            ("modern", &jet, &armed),
            ("f22", &jet, &armed),
            ("f16", &jet[..5], &armed),
            ("tornado", &jet[..5], &armed),
            ("a10", &jet[..5], &armed),
            ("av8b", &jet[..5], &armed),
            ("ah1z", &heli, &armed),
            ("rah66", &heli, &armed),
            ("oh58", &heli, &armed),
            ("mh60r", &heli, &armed[..3]),
            ("ch47", &heli, &armed[..3]),
        ];
        for (model, flight, weapons) in cockpits {
            let glb = std::fs::read(dir.join(format!("cockpit_{model}.glb"))).unwrap();
            let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
            let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
            let effects: Vec<Effect> = json["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|n| parse_effect(n["extras"]["control"].as_str()?))
                .collect();
            let osbs = effects.iter().any(|e| matches!(e, Effect::Osb(..)));
            for modern in [false, true] {
                let mfd = MfdState { modern, ..default() };
                let has = |a: Action| effects.iter().any(|e| e.action(&mfd) == Some(a));
                for &a in flight.iter().chain(weapons) {
                    assert!(has(a), "{model}: {a:?}");
                }
                // The Tornado's one MFD (the left) shows the modern formats; it has no classic
                // WAY or camera page (those steps show their box alone).
                let one = model == "tornado";
                let (page_mfd, no_page) = if one { (0, !modern) } else { (1, false) };
                let formats = |f: Format| {
                    let mut av = crate::avionics::AvionicsState::default();
                    av.set_mfds(if one { 1 } else { 2 });
                    av.formats[page_mfd] = f;
                    av
                };
                // WP+ and WP-: the panel's, else the classic WAY page's, the modern HSI's.
                let paged = MfdState {
                    modern,
                    right: RightMfd::Way,
                    av: formats(Format::Hsi),
                    ..default()
                };
                for a in [NextWaypoint, LastWaypoint] {
                    let on_page = effects.iter().any(|e| e.action(&paged) == Some(a));
                    assert!(has(a) || on_page || no_page, "{model}: {a:?}");
                }
                // The camera's zoom: its page's button (the classic camera page, the TGP), else
                // the panel's key cap.
                let cam = MfdState {
                    modern,
                    right: RightMfd::Camera,
                    av: formats(Format::Tgp),
                    ..default()
                };
                let cycle = OsbFn::Cmd(MfdCmd::CamZoomCycle);
                let zoom_button = effects.iter().any(|&e| {
                    matches!(e, Effect::Osb(side, slot)
                        if osb(side, slot, &cam).is_some_and(|o| o.1 == cycle))
                });
                // The classic panel has none: the arrow points at the camera's display, its keys
                // zoom.
                assert!(
                    zoom_button || has(CameraZoomIn) || model == "classic" || no_page,
                    "{model}: camera zoom"
                );
                for mode in [0, 1, 2] {
                    let cap = |m| effects.contains(&Effect::HudMode(m));
                    assert!(cap(mode) || mode == 0 && cap(1), "{model}: HUD mode {mode}");
                }
                // Without bezel buttons, the page steps' caps.
                if !osbs {
                    let c = ctx(&Aircraft::new_on_runway(0.0), &HudState::default(), &mfd)
                        .page_button(Page::Orders);
                    let a = match c {
                        Target::Button(_, a) | Target::Effect(Effect::Action(a)) => a,
                        t => panic!("{t:?}"),
                    };
                    assert!(has(a), "{model}: {a:?}");
                    for a in [Ordnance, SelectWaypoint, Maps, CamAhead] {
                        assert!(has(a), "{model}: {a:?}");
                    }
                }
            }
        }
    }

    /// A pilot who presses what the arrow points at brings every page up, in every aircraft's
    /// cockpit and with both avionics: the lesson's pages in its order, from the flight's first
    /// formats (`mfd::reset_mfd`), the keys and buttons working as in flight (`mfd::mfd_keys`).
    /// Returns what went wrong: a page the arrow never brings up, a part not in the cockpit.
    fn follow_the_arrow(kind: crate::aircraft::AircraftKind, classic: bool) -> Vec<String> {
        use super::super::controls::parse_effect;
        use crate::input::ActionEvent;
        use crate::mfd::{MapRaster, MfdCommand, TrackCam, mfd_keys, reset_mfd};
        let mut settings = Settings::from_args();
        settings.aircraft = kind;
        settings.classic_avionics = classic;
        let model = settings.cockpit().1;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/models");
        let glb = std::fs::read(dir.join(format!("{model}.glb"))).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        let effects: Vec<Effect> = json["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|n| parse_effect(n["extras"]["control"].as_str()?))
            .collect();
        let mut app = App::new();
        app.add_message::<ActionEvent>()
            .add_message::<MfdCommand>()
            .add_message::<crate::hotas::TgpZoomAxis>()
            .init_resource::<MapRaster>()
            .init_resource::<TrackCam>()
            .init_resource::<HudState>()
            .init_resource::<crate::hud::Stores>()
            .init_resource::<MfdState>()
            .insert_resource(settings)
            .add_systems(Startup, reset_mfd)
            .add_systems(Update, mfd_keys);
        app.update();
        let (a, hud) = (Aircraft::new_on_runway(0.0), HudState::default());
        // The part the arrow points at, as `Parts::entity` finds it (a key's: a bezel button or
        // a cap, not lit, first).
        let key_part = |a: Action, mfd: &MfdState, keyed: bool| {
            let lit = |e: &Effect| match e {
                Effect::Osb(side, slot) => osb(*side, *slot, mfd).is_some_and(|o| o.2),
                _ => false,
            };
            let mut keys: Vec<Effect> = effects
                .iter()
                .copied()
                .filter(|&e| if keyed { presses_key(e, a, mfd) } else { e.action(mfd) == Some(a) })
                .collect();
            keys.sort_by_key(|e| (!matches!(e, Effect::Osb(..) | Effect::Action(_)), lit(e)));
            keys.first().copied()
        };
        let sends = |e: Effect, cmd: MfdCmd, mfd: &MfdState| match e {
            Effect::Osb(side, slot) => osb(side, slot, mfd).is_some_and(|o| o.1 == OsbFn::Cmd(cmd)),
            e => e == Effect::Mfd(cmd),
        };
        let find = |f: &dyn Fn(Effect) -> bool| effects.iter().copied().find(|&e| f(e));
        let part = |t: Target, mfd: &MfdState| match t {
            Target::Action(a) => key_part(a, mfd, false),
            Target::Effect(e) => find(&|f| f == e).or_else(|| key_part(e.action(mfd)?, mfd, true)),
            Target::Cmd(cmd) => find(&|e| sends(e, cmd, mfd))
                .or_else(|| key_part(crate::mfd::cmd_action(cmd), mfd, true)),
            Target::Button(cmd, key) => {
                find(&|e| sends(e, cmd, mfd)).or_else(|| key_part(key, mfd, true))
            }
            Target::Zoom => {
                let cmd = zoom_cmds(mfd)[0];
                find(&|e| sends(e, cmd, mfd))
                    .or_else(|| key_part(crate::mfd::cmd_action(cmd), mfd, true))
            }
            _ => None,
        };
        // Pressing a part, as `Fire::fire` does.
        let press = |app: &mut App, effect: Effect, mfd: &MfdState| {
            let world = app.world_mut();
            match effect {
                Effect::Action(a) => {
                    world.write_message(ActionEvent(a));
                }
                Effect::LeftPage(p) if mfd.left != p => {
                    world.write_message(ActionEvent(Action::Maps));
                }
                Effect::LeftPage(_) => {}
                Effect::Mfd(cmd) => {
                    world.write_message(MfdCommand(cmd));
                }
                Effect::Osb(side, slot) => match osb(side, slot, mfd).map(|o| o.1) {
                    Some(OsbFn::Cmd(cmd)) => {
                        world.write_message(MfdCommand(cmd));
                    }
                    Some(OsbFn::Action(a)) => {
                        world.write_message(ActionEvent(a));
                    }
                    _ => {}
                },
                e => panic!("{e:?}"),
            }
            app.update();
        };
        let label = |effect: Effect, mfd: &MfdState| match effect {
            Effect::Osb(side, slot) => format!("{:?}", osb(side, slot, mfd)),
            e => format!("{e:?}"),
        };
        let mut wrong = Vec::new();
        // The pages in the lesson's order (the discovery, then an objective's).
        let pages = [
            Page::Map,
            Page::Waypoints,
            Page::Tactical,
            Page::Orders,
            Page::Weapons,
            Page::Tactical,
            Page::Camera,
        ];
        for page in pages {
            // The attack mode before the camera: the mode brings its own formats back.
            if page == Page::Camera {
                app.world_mut().resource_mut::<HudState>().mode = Hud::Gnd;
                app.update();
            }
            let mut pressed = Vec::new();
            loop {
                let mfd = app.world().resource::<MfdState>().clone();
                let c = ctx(&a, &hud, &mfd);
                if c.shows(page) {
                    break;
                }
                if pressed.len() == 6 {
                    wrong.push(format!("{page:?}: still not up, pressed {pressed:?}"));
                    break;
                }
                // No part to point at: the box alone, and the step's key.
                let effect =
                    part(c.page_button(page), &mfd).unwrap_or(Effect::Action(page_key(page)));
                pressed.push(label(effect, &mfd));
                press(&mut app, effect, &mfd);
            }
            // The HSD's (the TAC page's) zoom, the step after the tactical page.
            let mfd = app.world().resource::<MfdState>().clone();
            if page == Page::Tactical && ctx(&a, &hud, &mfd).page(page).is_some() {
                let effect = part(Target::Zoom, &mfd).unwrap_or(Effect::Action(Action::MapZoomIn));
                press(&mut app, effect, &mfd);
                if zoom(app.world().resource::<MfdState>()) == zoom(&mfd) {
                    wrong.push(format!("zoom: {} does not zoom", label(effect, &mfd)));
                }
            }
        }
        wrong
    }

    /// No page step is stuck, in any aircraft with either avionics.
    #[test]
    fn the_arrow_brings_every_page_up() {
        let mut wrong = Vec::new();
        for kind in crate::aircraft::AircraftKind::ALL {
            for classic in [false, true] {
                for w in follow_the_arrow(kind, classic) {
                    wrong.push(format!("{kind:?} classic={classic}: {w}"));
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }
}
