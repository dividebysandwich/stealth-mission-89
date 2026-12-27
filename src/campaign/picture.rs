//! The air picture the friendly side has, for the war map and the briefing map: its own
//! aircraft and air defences (the Patriot and NASAMS batteries and Gepards a player can man), the
//! other aircraft its sensors hold (`stealth_sim::air_picture`: unknown until identified as
//! hostile), and the enemy air defences it knows of (from recon, or because they gave
//! themselves away by painting the player or firing).

use bevy_egui::egui;
use stealth_campaign::{CampaignState, Side, SiteKind};
use stealth_i18n::t;
use stealth_sim::aaa::{GroundKind, M_PER_MAP, SamBattery};
use stealth_sim::{AircraftKind, Sim, fflags, oflags};

use super::unit_view::UnitRef;
use crate::app6::{Affiliation, Dimension, Echelon, Icon, Symbol};
use crate::map_draw::{
    self, FRIENDLY_BLUE, Layer, MISSILE_RED, MapLayers, MapTips, MapView, UNKNOWN_AMBER, app6,
};
use crate::menu::{BRIGHT, GREEN};

/// Radar cover: friendly places (ground radars) and SAM sites, Patriot batteries, Gepards,
/// friendly aircraft, the player (map units).
use stealth_sim::air_picture::{AIR_RADAR, GEPARD_RADAR, GROUND_RADAR};
const PLAYER_RADAR: i32 = 0x1400;
/// Guns this close to a reconned place are known (6 km).
const RECON_GUNS: i32 = 0x180;

#[derive(Clone)]
pub struct Aircraft {
    /// Flight unit and its type (the unit view checks the slot still holds it).
    pub unit: usize,
    pub spec: i32,
    pub x: i32,
    pub y: i32,
    pub heading: i32,
    pub helicopter: bool,
    /// Its type's name.
    pub name: String,
}

pub struct SamSite {
    pub object: usize,
    pub x: i32,
    pub y: i32,
    pub name: String,
    /// Missile reach and how far it launches at the friendly aircraft (map units).
    pub reach: f32,
    pub engage: f32,
    pub reconned: bool,
}

pub struct Gun {
    /// AAA unit index.
    pub index: usize,
    pub x: i32,
    pub y: i32,
    pub kind: GroundKind,
}

/// A friendly air defence unit: a Patriot or NASAMS battery (its radar), a Gepard, a Stinger
/// team.
pub struct Defence {
    /// AAA unit index.
    pub index: usize,
    pub x: i32,
    pub y: i32,
    pub kind: GroundKind,
    /// The player at its console.
    pub manned: Option<u8>,
    /// Its supplies cut (`stealth_sim::aaa::CUT_POWER`, `CUT_FUEL`).
    pub cut: u8,
}

/// A tank or an infantry fighting vehicle, friendly or seen.
#[derive(Clone, Copy)]
pub struct Vehicle {
    /// AAA unit index.
    pub index: usize,
    pub x: i32,
    pub y: i32,
    pub kind: GroundKind,
    pub blue: bool,
    /// Its heading while its convoy drives (radians, clockwise from north).
    pub heading: Option<f32>,
}

/// A strategic facility of either side (the enemy's are known: they are watched from afar).
#[derive(Clone)]
pub struct FacilityMark {
    pub kind: stealth_campaign::FacilityKind,
    pub x: i32,
    pub y: i32,
    pub blue: bool,
    /// Seconds until it is rebuilt (None: it stands).
    pub back_in: Option<f64>,
    /// Its place's name.
    pub place: String,
}

/// A supply convoy on the road: its vehicles (head first) and its way still to drive to the
/// base (map units).
pub struct SupplyConvoy {
    pub vehicles: Vec<Vehicle>,
    pub route: Vec<(i32, i32)>,
}

/// Map units (x east, y south) of a point in metres.
fn map_of(e: f64, n: f64) -> (i32, i32) {
    ((e / M_PER_MAP) as i32, 0x8000 - (n / M_PER_MAP) as i32)
}

/// The supply convoys of the simulation, with their ways on from their heads.
pub fn supply_convoys(sim: &Sim) -> Vec<SupplyConvoy> {
    sim.convoys()
        .iter()
        .filter(|c| c.supply)
        .filter_map(|c| {
            let vehicles: Vec<Vehicle> = c
                .units
                .iter()
                .map(|&k| k as usize)
                .filter(|&k| sim.units().get(k).is_some_and(|u| !u.destroyed))
                .map(|k| {
                    let u = sim.units()[k];
                    Vehicle {
                        index: k,
                        x: u.x,
                        y: u.y,
                        kind: u.kind,
                        blue: sim.aaa_blue(k),
                        heading: u.fine.map(|f| f.heading),
                    }
                })
                .collect();
            let head = sim.units()
                [*c.units.iter().find(|&&k| !sim.units()[k as usize].destroyed)? as usize];
            let m = head.metres();
            // The route from the point nearest the head on.
            let next = c
                .route
                .iter()
                .enumerate()
                .min_by(|a, b| {
                    let d = |p: &[f64; 2]| (p[0] - m[0]).hypot(p[1] - m[1]);
                    d(a.1).total_cmp(&d(b.1))
                })
                .map_or(0, |(i, _)| i);
            let mut route = vec![(head.x, head.y)];
            route.extend(c.route[next..].iter().map(|p| map_of(p[0], p[1])));
            Some(SupplyConvoy { vehicles, route })
        })
        .collect()
}

#[derive(Default)]
pub struct Picture {
    pub friendly: Vec<Aircraft>,
    /// The other aircraft the side's sensors hold: identified as hostile, and not yet.
    pub fighters: Vec<Aircraft>,
    pub unknown: Vec<Aircraft>,
    pub sams: Vec<SamSite>,
    pub guns: Vec<Gun>,
    pub defences: Vec<Defence>,
    /// Armour: the friendly side's, and the enemy's its ground units or drones see now.
    pub armour: Vec<Vehicle>,
    /// The friendly convoys' ways still to drive (map units), to the place they attack.
    pub columns: Vec<Vec<(i32, i32)>>,
    /// The enemy's supply convoys on the roads (always known: the roads are watched).
    pub supply: Vec<SupplyConvoy>,
    /// The supply roads cut: where their bridges came down (map units).
    pub cuts: Vec<(i32, i32)>,
    /// The strategic facilities.
    pub facilities: Vec<FacilityMark>,
    /// The player in the air.
    pub player: Option<(i32, i32)>,
}

pub fn near(ax: i32, ay: i32, bx: i32, by: i32, r: i32) -> bool {
    stealth_campaign::dist(ax - bx, ay - by) < r
}

/// The friendly side's radars other than the player's: where they are and how far they see
/// (map units). A campaign's friendly places, Patriot batteries and Gepards, the friendly SAM
/// sites, and the friendly aircraft in the air.
pub fn friendly_eyes(state: Option<&CampaignState>, sim: &Sim) -> Vec<(i32, i32, i32)> {
    let mut eyes: Vec<(i32, i32, i32)> = state
        .into_iter()
        .flat_map(|s| s.places.iter())
        .filter(|p| p.owner == Side::Blue)
        .map(|p| (p.x, p.y, GROUND_RADAR))
        .collect();
    for (k, u) in sim.units().iter().enumerate() {
        let reach = match u.kind {
            GroundKind::PatriotRadar | GroundKind::NasamsRadar | GroundKind::HawkRadar => {
                GROUND_RADAR
            }
            GroundKind::Gepard | GroundKind::M163 => GEPARD_RADAR,
            _ => continue,
        };
        if !u.destroyed && sim.aaa_blue(k) {
            eyes.push((u.x, u.y, reach));
        }
    }
    for (i, o) in sim.objects().iter().enumerate().take(sim.ground_unit_count()).skip(3) {
        if o.unit_type > 0
            && o.flags & oflags::FRIENDLY != 0
            && o.flags & oflags::DESTROYED == 0
            && (o.x, o.y) != (0, 0)
            && !sim.object_is_ship(i)
        {
            eyes.push((o.x, o.y, GROUND_RADAR));
        }
    }
    for (i, u) in sim.flights().iter().enumerate() {
        if airborne(u) && sim.friendly_unit(i, u.spec) {
            eyes.push((u.x, u.y, AIR_RADAR));
        }
    }
    eyes
}

/// A flight unit in the air (not destroyed, moving).
fn airborne(u: &stealth_sim::FlightUnit) -> bool {
    u.flags & (fflags::EXISTS | fflags::AIRBORNE) == fflags::EXISTS | fflags::AIRBORNE
        && u.flags & fflags::DESTROYED == 0
        && u.speed != 0
}

/// Some radar in `eyes` sees the point (map units).
pub fn seen_by(eyes: &[(i32, i32, i32)], x: i32, y: i32) -> bool {
    eyes.iter().any(|&(ex, ey, r)| near(x, y, ex, ey, r))
}

/// What the friendly side knows now.
pub fn picture(state: &CampaignState, sim: &Sim) -> Picture {
    let mut pic = Picture::default();
    let mut eyes = friendly_eyes(Some(state), sim);
    // The player's radar too, unless in standby.
    let mut own_eyes = 0;
    if !sim.player_absent() {
        let p = sim.player();
        pic.player = Some((p.mx, p.my));
        if !sim.player_radar_off() {
            eyes.push((p.mx, p.my, PLAYER_RADAR));
            own_eyes = 1;
        }
    }
    let mut enemies = Vec::new();
    for (i, u) in sim.flights().iter().enumerate() {
        if !airborne(u) {
            continue;
        }
        let blue = sim.friendly_unit(i, u.spec);
        let a = Aircraft {
            unit: i,
            spec: u.spec,
            x: u.x,
            y: u.y,
            heading: u.heading,
            helicopter: sim.aircraft_kind(u.spec) == AircraftKind::Helicopter,
            name: sim.aircraft_name(u.spec),
        };
        if blue {
            pic.friendly.push(a);
        } else {
            enemies.push(a);
        }
    }
    // The side's picture (the simulation's: its radars, its sight, their identifications),
    // and the player's own radar; without one (a briefing before the campaign runs) the
    // radars' cover, the aircraft in it hostile.
    let shared = sim.air_picture().is_some();
    let own: Vec<(i32, i32, i32)> =
        if shared { eyes.split_off(eyes.len() - own_eyes) } else { Vec::new() };
    for a in enemies {
        let seen = if shared {
            sim.air_seen(a.unit) || seen_by(&own, a.x, a.y)
        } else {
            seen_by(&eyes, a.x, a.y)
        };
        if !seen {
            continue;
        }
        if !shared || sim.air_hostile(a.unit) {
            pic.fighters.push(a);
        } else {
            pic.unknown.push(a);
        }
    }
    // SAM sites: reconned, or once detected by a friendly aircraft (`CampaignState` spotted).
    let objects = sim.objects();
    for s in state.sites.iter().filter(|s| s.kind == SiteKind::Sam && s.alive()) {
        let i = s.object as usize;
        let Some(o) = objects.get(i) else { continue };
        if o.unit_type == 0 || o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0 {
            continue;
        }
        let reconned = sim.has_intel(i);
        if reconned || s.spotted || sim.site_engaging(i) {
            pic.sams.push(SamSite {
                object: i,
                x: o.x,
                y: o.y,
                name: sim.threat_name(o.unit_type).to_string(),
                reach: (sim.site_lock_range(o.unit_type) * 64) as f32,
                engage: sim.site_engage_reach(i) as f32,
                reconned,
            });
        }
    }
    // Guns and MANPADS: around reconned places, engaging, or found by a command center's drones.
    let reconned: Vec<(i32, i32)> =
        state.places.iter().filter(|p| p.intel(state.clock)).map(|p| (p.x, p.y)).collect();
    let found = |k: usize| sim.uav_known().contains(&stealth_sim::uav::Seen::Aaa(k as u16));
    for (k, u) in sim.units().iter().enumerate() {
        if u.destroyed {
            continue;
        }
        // A supply convoy's vehicles: drawn with their convoy; the strategic facilities from the
        // campaign's list.
        if u.kind.supply() || u.kind.structure() || u.kind.ship() {
            continue;
        }
        // Armour, and the guns with a convoy: the enemy's only while seen.
        let moving = sim.unit_moving(k);
        let escort =
            matches!(u.kind, GroundKind::Zsu | GroundKind::Zsu572) || u.kind.ir_vehicle();
        if u.kind.armour() || moving && escort {
            let blue = sim.aaa_blue(k);
            if blue || sim.unit_seen_by(k, true) {
                let heading = moving.then(|| u.fine.map(|f| f.heading)).flatten();
                if u.kind.armour() {
                    pic.armour.push(Vehicle {
                        index: k,
                        x: u.x,
                        y: u.y,
                        kind: u.kind,
                        blue,
                        heading,
                    });
                } else {
                    pic.guns.push(Gun { index: k, x: u.x, y: u.y, kind: u.kind });
                }
            }
            continue;
        }
        if sim.aaa_blue(k) {
            if matches!(
                u.kind,
                GroundKind::PatriotRadar
                    | GroundKind::NasamsRadar
                    | GroundKind::HawkRadar
                    | GroundKind::Gepard
                    | GroundKind::M163
                    | GroundKind::Chaparral
                    | GroundKind::Manpads
                    | GroundKind::DroneCenter
            ) {
                let manned = sim.manned_by(k);
                let cut = u.cut;
                pic.defences.push(Defence { index: k, x: u.x, y: u.y, kind: u.kind, manned, cut });
            }
            continue;
        }
        if sim.aaa_engaging(k)
            || found(k)
            || reconned.iter().any(|&(x, y)| near(u.x, u.y, x, y, RECON_GUNS))
        {
            pic.guns.push(Gun { index: k, x: u.x, y: u.y, kind: u.kind });
        }
    }
    for v in state.convoys.iter().filter(|v| v.side == Side::Blue && v.active()) {
        pic.columns.push(v.route_left());
    }
    pic.supply = supply_convoys(sim);
    if let Some(net) = sim.road_net() {
        pic.cuts = state
            .cut_roads
            .iter()
            .filter_map(|&k| net.edges.get(k)?.arch)
            .map(|(x, y, _)| map_of(x, y))
            .collect();
    }
    pic.facilities = state
        .facilities
        .iter()
        .filter_map(|f| {
            let side = state.facility_side(f);
            (side != Side::Neutral).then(|| FacilityMark {
                kind: f.kind,
                x: f.x,
                y: f.y,
                blue: side == Side::Blue,
                back_in: f.back_at.map(|t| (t - state.clock).max(0.0)),
                place: f
                    .place
                    .and_then(|p| state.place(p))
                    .map_or(String::new(), |p| p.name.clone()),
            })
        })
        .collect();
    pic
}

/// A strategic facility's symbol (an APP-6 installation), faded and crossed out while it is
/// destroyed.
pub(super) fn facility(painter: &egui::Painter, p: egui::Pos2, f: &FacilityMark, k: f32) {
    use stealth_campaign::FacilityKind as F;
    let icon = match f.kind {
        F::AmmoStorage => Icon::Ammunition,
        F::FuelDepot => Icon::Fuel,
        F::PowerPlant => Icon::Power,
        F::DroneFactory | F::TankFactory => Icon::Production,
        F::Headquarters => Icon::Headquarters,
    };
    let aff = if f.blue { Affiliation::Friend } else { Affiliation::Hostile };
    let alpha = if f.back_in.is_some() { 0.45 } else { 1.0 };
    Symbol::new(aff, Dimension::Installation, icon).draw(painter, p, k, alpha);
    // The drone factory: the drone's V over its roof.
    if f.kind == F::DroneFactory {
        let ink = egui::Stroke::new((1.2 * k).max(0.8), egui::Color32::BLACK.gamma_multiply(alpha));
        let at = |x: f32, y: f32| p + egui::vec2(x, y) * k;
        painter.add(egui::Shape::line(vec![at(-2.0, -1.5), at(0.0, 0.0), at(2.0, -1.5)], ink));
    }
    if f.back_in.is_some() {
        let stroke = egui::Stroke::new(2.0 * k.max(1.0), MISSILE_RED);
        let d = 6.0 * k;
        painter.line_segment([p + egui::vec2(-d, -d), p + egui::vec2(d, d)], stroke);
        painter.line_segment([p + egui::vec2(-d, d), p + egui::vec2(d, -d)], stroke);
    }
}

/// A supply truck (a box over two wheels) or a technical (a box with a gun's stroke); APP-6: a
/// supply unit or an air defence gun, `k` its size.
pub(super) fn truck(painter: &egui::Painter, p: egui::Pos2, v: &Vehicle, k: f32) {
    if app6() {
        let side = if v.blue { Affiliation::Friend } else { Affiliation::Hostile };
        let icon = if v.kind.truck() { Icon::Supply } else { Icon::AirDefenceGun };
        let mut sym = Symbol::new(side, Dimension::Ground, icon);
        if let Some(h) = v.heading {
            sym = sym.heading(h);
        }
        sym.draw(painter, p, k, 1.0);
        return;
    }
    let col = if v.blue { FRIENDLY_BLUE } else { MISSILE_RED };
    let stroke = egui::Stroke::new(1.2, col);
    let r = egui::Rect::from_center_size(p - egui::vec2(0.0, 1.0), egui::vec2(7.0, 4.0));
    painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
    if v.kind.truck() {
        painter.circle_filled(p + egui::vec2(-2.0, 2.5), 1.2, col);
        painter.circle_filled(p + egui::vec2(2.0, 2.5), 1.2, col);
    } else {
        painter.line_segment([p + egui::vec2(0.0, -3.0), p + egui::vec2(3.0, -6.0)], stroke);
        painter.rect_filled(r, 0.0, col);
    }
}

/// A tank or an infantry fighting vehicle: a filled box (crossed for the infantry), its
/// heading a tick when it drives; APP-6: an armour or mechanised infantry unit, `k` its size.
pub(super) fn vehicle(painter: &egui::Painter, p: egui::Pos2, v: &Vehicle, k: f32) {
    if app6() {
        let side = if v.blue { Affiliation::Friend } else { Affiliation::Hostile };
        let icon = if v.kind.tank() { Icon::Armour } else { Icon::MechInfantry };
        let mut sym = Symbol::new(side, Dimension::Ground, icon);
        if let Some(h) = v.heading {
            sym = sym.heading(h);
        }
        sym.draw(painter, p, k, 1.0);
        return;
    }
    let col = if v.blue { FRIENDLY_BLUE } else { MISSILE_RED };
    let stroke = egui::Stroke::new(1.3, col);
    let r = egui::Rect::from_center_size(p, egui::vec2(7.0, 5.0));
    if v.kind.tank() {
        painter.rect_filled(r, 1.0, col);
    } else {
        painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
        painter.line_segment([r.left_top(), r.right_bottom()], stroke);
        painter.line_segment([r.left_bottom(), r.right_top()], stroke);
    }
    if let Some(h) = v.heading {
        let fwd = egui::vec2(h.sin(), -h.cos());
        painter.line_segment([p + fwd * 4.0, p + fwd * 9.0], stroke);
    }
}

/// An aircraft symbol: a dot for a helicopter, an arrowhead along the heading for a plane (APP-6:
/// a fixed or rotary wing air track, heading `None` for the legend's).
pub(super) fn aircraft(painter: &egui::Painter, p: egui::Pos2, a: &Aircraft, col: egui::Color32) {
    if app6() {
        let side = match col {
            MISSILE_RED => Affiliation::Hostile,
            UNKNOWN_AMBER => Affiliation::Unknown,
            _ => Affiliation::Friend,
        };
        let icon = if a.helicopter { Icon::RotaryWing } else { Icon::FixedWing };
        let mut sym = Symbol::new(side, Dimension::Air, icon);
        if a.unit != usize::MAX {
            sym = sym.heading(a.heading as f32 / 65536.0 * std::f32::consts::TAU);
        }
        // Dimmed colours (the air defence map's friendly aircraft) dim the symbol.
        sym.draw(painter, p, 0.8, col.a() as f32 / 255.0);
        return;
    }
    if a.helicopter {
        painter.circle_filled(p, 3.0, col);
        painter.circle_stroke(p, 5.0, egui::Stroke::new(1.0, col));
        return;
    }
    let h = a.heading as f32 / 65536.0 * std::f32::consts::TAU;
    let fwd = egui::vec2(h.sin(), -h.cos());
    let side = egui::vec2(fwd.y, -fwd.x);
    let pts = vec![p + fwd * 6.0, p - fwd * 4.0 + side * 4.0, p - fwd * 4.0 - side * 4.0];
    painter.add(egui::Shape::convex_polygon(pts, col, egui::Stroke::NONE));
}

/// A gun: a small cross (a ring for MANPADS); APP-6: a hostile air defence gun or missile
/// unit, `k` its size.
fn gun(painter: &egui::Painter, p: egui::Pos2, kind: GroundKind, k: f32) {
    if app6() {
        let missile = kind == GroundKind::Manpads || kind.ir_vehicle() || kind.radar_sam();
        let icon = if missile { Icon::AirDefenceMissile } else { Icon::AirDefenceGun };
        let mut sym = Symbol::new(Affiliation::Hostile, Dimension::Ground, icon);
        if kind == GroundKind::Manpads {
            sym = sym.echelon(Echelon::Team);
        }
        sym.draw(painter, p, k, 1.0);
        return;
    }
    let stroke = egui::Stroke::new(1.5, MISSILE_RED);
    if kind == GroundKind::Manpads {
        painter.circle_stroke(p, 2.5, stroke);
    } else if kind.ir_vehicle() || kind.radar_sam() {
        // An SA-9 or SA-13: a ring with its launcher's rails raised.
        painter.circle_stroke(p, 2.5, stroke);
        for dx in [-2.0, 2.0] {
            let foot = p + egui::vec2(dx, -2.0);
            painter.line_segment([foot, foot + egui::vec2(dx * 0.5, -4.0)], stroke);
        }
    } else {
        painter.line_segment([p + egui::vec2(-3.0, -3.0), p + egui::vec2(3.0, 3.0)], stroke);
        painter.line_segment([p + egui::vec2(-3.0, 3.0), p + egui::vec2(3.0, -3.0)], stroke);
    }
}

/// Draws the picture's shown `layers`: friendly air defences (a battery with its missile
/// reach), known enemy defences (with their missile reach), enemy fighters, friendly aircraft,
/// the player; and their `tips`. The symbols `k` times their size. `selected`: the unit being
/// watched and the colour its outline has now (it blinks).
pub fn draw(
    painter: &egui::Painter,
    view: &MapView,
    pic: &Picture,
    layers: &MapLayers,
    tips: &mut MapTips,
    k: f32,
    selected: Option<(UnitRef, egui::Color32)>,
) {
    let lit = |r: UnitRef| selected.filter(|s| s.0 == r).map(|s| s.1);
    let scaled =
        |c, draw: &dyn Fn(&egui::Painter, egui::Pos2)| map_draw::scaled(painter, c, k, draw);
    let at = |x: i32, y: i32| view.to_screen(x as f32, y as f32);
    for d in &pic.defences {
        let c = at(d.x, d.y);
        let battery = d.kind.battery_radar();
        let (layer, reach_layer) = match battery {
            // The Hawk: the Patriot's stand-in in the eras before it.
            Some(SamBattery::Patriot | SamBattery::Hawk) => {
                (Layer::Patriots, Some(Layer::PatriotReach))
            }
            Some(SamBattery::Nasams) => (Layer::Nasams, Some(Layer::NasamsReach)),
            None => (Layer::Gepards, None),
        };
        let reach = battery.map_or(0.0, |b| b.map_range());
        if reach_layer.is_some_and(|l| layers.shows(l)) {
            painter.extend(reach_circle(c, reach / view.scale));
        }
        if !layers.shows(layer) {
            continue;
        }
        let kind = d.kind;
        let ink = lit(UnitRef::Aaa(d.index));
        scaled(c, &|p, c| map_draw::marked(p, ink, || defence(p, c, kind, 0.8)));
        let tip = tips.add(c, defence_name(kind), "", FRIENDLY_BLUE);
        tip.symbol(move |p, c| defence(p, c, kind, 0.8));
        if battery.is_some() {
            tip.line(t!("mt-missile-range", km = format!("{:.0}", reach / 64.0)));
        }
        if d.manned.is_some() {
            painter.circle_stroke(c, map_draw::halo(9.0) * k, egui::Stroke::new(1.5, GREEN));
            tip.line(t!("mt-manned"));
        }
        match d.cut {
            0 => {}
            3 => {
                tip.line(t!("mt-offline"));
            }
            1 => {
                tip.line(t!("mt-no-power"));
            }
            _ => {
                tip.line(t!("mt-no-fuel"));
            }
        }
    }
    if layers.shows(Layer::Facilities) {
        for f in &pic.facilities {
            let c = at(f.x, f.y);
            let mark = f.clone();
            scaled(c, &|p, c| facility(p, c, &mark, 0.8));
            let colour = if f.blue { FRIENDLY_BLUE } else { MISSILE_RED };
            let tip = tips.add(c, t!(f.kind.name_id()), &f.place, colour);
            let mark = f.clone();
            tip.symbol(move |p, c| facility(p, c, &mark, 0.8));
            match f.back_in {
                Some(s) => {
                    tip.line(t!("mt-facility-down", mins = (s / 60.0).ceil() as i64));
                }
                None => {
                    tip.line(t!("mt-facility-up"));
                }
            }
        }
    }
    for s in pic.sams.iter().filter(|s| layers.shows_type(&s.name)) {
        let c = at(s.x, s.y);
        if layers.shows(Layer::MissileRange) {
            painter.extend(map_draw::missile_circle(c, s.reach / view.scale, 0.7));
        }
        if layers.shows(Layer::EngagementRange) {
            painter.add(map_draw::engagement_circle(c, s.engage / view.scale, 0.8));
        }
        if !layers.shows(Layer::Sams) {
            continue;
        }
        let ink = lit(UnitRef::Site(s.object));
        map_draw::site_marked(painter, view, c, &s.name, 1.0, k, ink);
        let tip = tips.add(c, t!("mt-enemy-sam"), &s.name, MISSILE_RED);
        tip.symbol(|p, c| map_draw::site_symbol(p, c, 1.0));
        tip.line(t!("mt-missile-range", km = format!("{:.0}", s.reach / 64.0)));
        if s.reconned {
            painter.circle_stroke(c, map_draw::halo(6.0) * k, egui::Stroke::new(1.0, BRIGHT));
            tip.line(t!("pic-reconned"));
        }
    }
    if layers.shows(Layer::Armour) {
        // Our columns' way to the place they attack, an arrowhead at its end.
        let faint = egui::Stroke::new(1.2, FRIENDLY_BLUE.gamma_multiply(0.6));
        for route in &pic.columns {
            let pts: Vec<egui::Pos2> = route.iter().map(|&(x, y)| at(x, y)).collect();
            painter.extend(map_draw::dashed_line(&pts, faint, 4.0, 3.0));
            if let [.., a, b] = pts[..] {
                let fwd = (b - a).normalized();
                let side = egui::vec2(-fwd.y, fwd.x);
                let tip = vec![b, b - fwd * 7.0 + side * 4.0, b - fwd * 7.0 - side * 4.0];
                painter.add(egui::Shape::convex_polygon(tip, faint.color, egui::Stroke::NONE));
            }
        }
        for v in &pic.armour {
            let p = at(v.x, v.y);
            let ink = lit(UnitRef::Aaa(v.index));
            scaled(p, &|pa, p| map_draw::marked(pa, ink, || vehicle(pa, p, v, 0.7)));
            let kind = match (v.blue, v.kind.tank()) {
                (true, true) => t!("mt-friendly-tank"),
                (true, false) => t!("mt-friendly-ifv"),
                (false, true) => t!("mt-enemy-tank"),
                (false, false) => t!("mt-enemy-ifv"),
            };
            let colour = if v.blue { FRIENDLY_BLUE } else { MISSILE_RED };
            let tip = tips.add(p, kind, v.kind.name(), colour);
            let v = *v;
            tip.symbol(move |p, c| vehicle(p, c, &v, 0.7));
            if v.heading.is_some() {
                tip.line(t!("mt-moving"));
            }
            if !v.blue {
                tip.line(t!("mt-in-sight"));
            }
        }
    }
    if layers.shows(Layer::Supply) {
        // The enemy's supply convoys: their way on to the base, faint, and their vehicles.
        for s in &pic.supply {
            let faint = egui::Stroke::new(1.0, MISSILE_RED.gamma_multiply(0.45));
            let pts: Vec<egui::Pos2> = s.route.iter().map(|&(x, y)| at(x, y)).collect();
            painter.extend(map_draw::dashed_line(&pts, faint, 3.0, 3.0));
            for v in &s.vehicles {
                let p = at(v.x, v.y);
                let ink = lit(UnitRef::Aaa(v.index));
                scaled(p, &|pa, p| map_draw::marked(pa, ink, || truck(pa, p, v, 0.6)));
                let kind =
                    if v.kind.truck() { t!("mt-enemy-truck") } else { t!("mt-enemy-technical") };
                let colour = if v.blue { FRIENDLY_BLUE } else { MISSILE_RED };
                let v = *v;
                tips.add(p, kind, v.kind.name(), colour).symbol(move |p, c| truck(p, c, &v, 0.6));
            }
        }
    }
    if layers.shows(Layer::Supply) {
        // A cut road: a red cross over its bridge.
        for &(x, y) in &pic.cuts {
            let c = at(x, y);
            let stroke = egui::Stroke::new(2.5 * k.max(1.0), MISSILE_RED);
            let d = 6.0 * k.max(1.0);
            painter.line_segment([c + egui::vec2(-d, -d), c + egui::vec2(d, d)], stroke);
            painter.line_segment([c + egui::vec2(-d, d), c + egui::vec2(d, -d)], stroke);
            tips.add(c, t!("mt-road-cut"), "", MISSILE_RED);
        }
    }
    for g in &pic.guns {
        let c = at(g.x, g.y);
        // A KS-19 battery's Fire Can: no gun of its own (its guns show their reach).
        let reach = stealth_sim::campaign::gun_reach(g.kind);
        if layers.shows(Layer::EngagementRange) && reach > 0.0 {
            painter.add(map_draw::engagement_circle(c, reach / view.scale, 0.6));
        }
        if layers.shows(Layer::Guns) {
            let ink = lit(UnitRef::Aaa(g.index));
            scaled(c, &|p, c| map_draw::marked(p, ink, || gun(p, c, g.kind, 0.7)));
            let kind = match g.kind {
                GroundKind::Manpads => t!("mt-enemy-manpads"),
                k if k.ir_vehicle() || k.radar_sam() => t!("mt-enemy-sam"),
                GroundKind::FireCan => t!("mt-enemy-gun-radar"),
                _ => t!("mt-enemy-gun"),
            };
            let what = g.kind;
            let tip = tips.add(c, kind, g.kind.name(), MISSILE_RED);
            let tip = if reach > 0.0 {
                tip.line(t!("mt-engagement-range", km = format!("{:.1}", reach / 64.0)))
            } else {
                tip
            };
            tip.symbol(move |p, c| gun(p, c, what, 0.7));
        }
    }
    if layers.shows(Layer::EnemyFighters) {
        for a in &pic.fighters {
            let p = at(a.x, a.y);
            let ink = lit(UnitRef::Flight { index: a.unit, spec: a.spec });
            scaled(p, &|pa, p| map_draw::marked(pa, ink, || aircraft(pa, p, a, MISSILE_RED)));
            aircraft_tip(tips, p, a, false);
        }
    }
    // Not identified: no type, nothing to watch.
    if layers.shows(Layer::UnknownAircraft) {
        for a in &pic.unknown {
            let p = at(a.x, a.y);
            scaled(p, &|pa, p| aircraft(pa, p, a, UNKNOWN_AMBER));
            let heading = (a.heading as u16 as f32 / 65536.0 * 360.0).round() as i32 % 360;
            let a = a.clone();
            tips.add(p, t!("pic-unknown-aircraft"), "", UNKNOWN_AMBER)
                .line(t!("mt-heading", heading = format!("{heading:03}")))
                .symbol(move |p, c| aircraft(p, c, &a, UNKNOWN_AMBER));
        }
    }
    for a in &pic.friendly {
        let layer = if a.helicopter { Layer::FriendlyHelicopters } else { Layer::FriendlyAircraft };
        if layers.shows(layer) {
            let p = at(a.x, a.y);
            let ink = lit(UnitRef::Flight { index: a.unit, spec: a.spec });
            scaled(p, &|pa, p| map_draw::marked(pa, ink, || aircraft(pa, p, a, FRIENDLY_BLUE)));
            aircraft_tip(tips, p, a, true);
        }
    }
    if let Some((x, y)) = pic.player {
        painter.circle_stroke(at(x, y), 6.0 * k, egui::Stroke::new(2.0, GREEN));
        tips.add(at(x, y), t!("pic-you"), "", GREEN).symbol(|p, c| {
            p.circle_stroke(c, 6.0, egui::Stroke::new(2.0, GREEN));
        });
    }
}

/// An aircraft's tooltip: its side, kind and type, its heading.
pub(super) fn aircraft_tip(tips: &mut MapTips, p: egui::Pos2, a: &Aircraft, blue: bool) {
    let kind = match (blue, a.helicopter) {
        (true, false) => t!("pic-friendly-aircraft"),
        (true, true) => t!("pic-friendly-helicopter"),
        (false, false) => t!("mt-enemy-aircraft"),
        (false, true) => t!("mt-enemy-helicopter"),
    };
    let colour = if blue { FRIENDLY_BLUE } else { MISSILE_RED };
    let heading = (a.heading as u16 as f32 / 65536.0 * 360.0).round() as i32 % 360;
    let a = a.clone();
    tips.add(p, kind, &a.name, colour)
        .line(t!("mt-heading", heading = format!("{heading:03}")))
        .symbol(move |p, c| aircraft(p, c, &a, colour));
}

/// A friendly air defence unit's name on the maps.
pub(super) fn defence_name(kind: GroundKind) -> &'static str {
    match kind {
        GroundKind::PatriotRadar => t!("ops-patriot"),
        GroundKind::NasamsRadar => t!("ops-nasams"),
        GroundKind::HawkRadar => "I-HAWK",
        k => k.name_on(true),
    }
}

/// A friendly air defence unit: a Patriot battery a square with its launcher rails, a NASAMS
/// battery a smaller one with three, a Gepard a square with its two barrels, a Stinger team a
/// ring. APP-6: a friendly air defence missile
/// battery, a tracked air defence gun, a missile team; `k` its size.
pub(super) fn defence(painter: &egui::Painter, p: egui::Pos2, kind: GroundKind, k: f32) {
    if app6() {
        let sym = |icon| Symbol::new(Affiliation::Friend, Dimension::Ground, icon);
        let sym = match kind {
            GroundKind::PatriotRadar | GroundKind::NasamsRadar | GroundKind::HawkRadar => {
                sym(Icon::AirDefenceMissile).echelon(Echelon::Battery)
            }
            GroundKind::Gepard | GroundKind::M163 => sym(Icon::AirDefenceGun).tracked(),
            GroundKind::Chaparral => sym(Icon::AirDefenceMissile).tracked(),
            GroundKind::DroneCenter => {
                Symbol::new(Affiliation::Friend, Dimension::Installation, Icon::Uav)
            }
            _ => sym(Icon::AirDefenceMissile).echelon(Echelon::Team),
        };
        sym.draw(painter, p, k, 1.0);
        return;
    }
    let stroke = egui::Stroke::new(1.5, FRIENDLY_BLUE);
    match kind {
        GroundKind::PatriotRadar | GroundKind::HawkRadar => {
            let r = egui::Rect::from_center_size(p, egui::vec2(9.0, 9.0));
            painter.rect_filled(r, 0.0, FRIENDLY_BLUE.gamma_multiply(0.35));
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
            for dx in [-2.0, 2.0] {
                painter.line_segment([p + egui::vec2(dx, 3.0), p + egui::vec2(dx, -3.0)], stroke);
            }
        }
        GroundKind::NasamsRadar => {
            let r = egui::Rect::from_center_size(p, egui::vec2(9.0, 7.0));
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
            for dx in [-2.5, 0.0, 2.5] {
                painter.line_segment([p + egui::vec2(dx, 2.0), p + egui::vec2(dx, -2.0)], stroke);
            }
        }
        GroundKind::Gepard | GroundKind::M163 => {
            let r = egui::Rect::from_center_size(p, egui::vec2(7.0, 7.0));
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
            for dx in [-1.5, 1.5] {
                painter.line_segment([p + egui::vec2(dx, -3.5), p + egui::vec2(dx, -7.5)], stroke);
            }
        }
        // A Chaparral: a square with its two pairs of rails raised either side.
        GroundKind::Chaparral => {
            let r = egui::Rect::from_center_size(p, egui::vec2(7.0, 7.0));
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
            for dx in [-3.5, 3.5] {
                let foot = p + egui::vec2(dx, 1.5);
                painter.line_segment([foot, foot + egui::vec2(dx * 0.6, -8.0)], stroke);
            }
        }
        // A drone command center: a square with a drone's wings in it.
        GroundKind::DroneCenter => {
            let r = egui::Rect::from_center_size(p, egui::vec2(9.0, 9.0));
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Middle);
            painter.line_segment([p + egui::vec2(-3.5, -1.5), p + egui::vec2(0.0, 1.5)], stroke);
            painter.line_segment([p + egui::vec2(0.0, 1.5), p + egui::vec2(3.5, -1.5)], stroke);
        }
        _ => {
            painter.circle_stroke(p, 2.5, stroke);
        }
    }
}

/// A friendly battery's missile reach: a faint dashed circle.
fn reach_circle(c: egui::Pos2, r: f32) -> Vec<egui::Shape> {
    let n = ((r * std::f32::consts::TAU / 2.0) as usize).clamp(24, 720);
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|k| c + egui::Vec2::angled(k as f32 / n as f32 * std::f32::consts::TAU) * r)
        .collect();
    let stroke = egui::Stroke::new(1.2, FRIENDLY_BLUE.gamma_multiply(0.3));
    map_draw::dashed_line(&pts, stroke, 3.0, 5.0)
}

/// The legend lines of the picture, with their layers' checkboxes; the SAM sites' (and a
/// checkbox per SAM type) only with `pic`.
pub fn legend(ui: &mut egui::Ui, layers: &mut MapLayers, pic: Option<&Picture>) {
    // (No unit: no heading staff on the APP-6 symbol.)
    let a = |helicopter| Aircraft {
        unit: usize::MAX,
        spec: 0,
        x: 0,
        y: 0,
        heading: 0,
        helicopter,
        name: String::new(),
    };
    layers.legend(ui, Layer::FriendlyAircraft, t!("pic-friendly-aircraft"), |p, c0| {
        aircraft(p, c0, &a(false), FRIENDLY_BLUE);
    });
    layers.legend(ui, Layer::FriendlyHelicopters, t!("pic-friendly-helicopter"), |p, c0| {
        aircraft(p, c0, &a(true), FRIENDLY_BLUE);
    });
    layers.legend(ui, Layer::EnemyFighters, t!("pic-enemy-fighter"), |p, c0| {
        aircraft(p, c0, &a(false), MISSILE_RED);
    });
    layers.legend(ui, Layer::UnknownAircraft, t!("pic-unknown-aircraft"), |p, c0| {
        aircraft(p, c0, &a(false), UNKNOWN_AMBER);
    });
    layers.legend(ui, Layer::Patriots, t!("ops-patriot"), |p, c0| {
        defence(p, c0, GroundKind::PatriotRadar, 0.8)
    });
    layers.legend(ui, Layer::PatriotReach, t!("pic-patriot-reach"), |p, c0| {
        p.extend(reach_circle(c0, 6.0));
    });
    layers.legend(ui, Layer::Nasams, t!("ops-nasams"), |p, c0| {
        defence(p, c0, GroundKind::NasamsRadar, 0.8)
    });
    layers.legend(ui, Layer::NasamsReach, t!("pic-nasams-reach"), |p, c0| {
        p.extend(reach_circle(c0, 4.0));
    });
    layers.legend(ui, Layer::Gepards, t!("pic-gepard-stinger"), |p, c0| {
        if app6() {
            defence(p, c0 - egui::vec2(7.5, 0.0), GroundKind::Gepard, 0.65);
            defence(p, c0 + egui::vec2(7.5, 1.0), GroundKind::Manpads, 0.65);
        } else {
            defence(p, c0 - egui::vec2(4.0, -2.0), GroundKind::Gepard, 1.0);
            defence(p, c0 + egui::vec2(6.0, 0.0), GroundKind::Manpads, 1.0);
        }
    });
    if let Some(pic) = pic {
        layers.legend(ui, Layer::Sams, t!("pic-sam-known"), |p, c0| {
            map_draw::site_symbol(p, c0, 1.0);
        });
        layers.types(ui, "SAM types", pic.sams.iter().map(|s| s.name.as_str()).collect());
        layers.legend(ui, Layer::MissileRange, t!("pic-missile-range"), |p, c0| {
            p.extend(map_draw::missile_circle(c0, 6.0, 1.0));
        });
        // (The route editor has its own line for the engagement range.)
        layers.legend(ui, Layer::EngagementRange, t!("pic-engagement-range"), |p, c0| {
            p.add(map_draw::engagement_circle(c0, 6.0, 1.0));
        });
    }
    let tank = |blue| Vehicle { index: 0, x: 0, y: 0, kind: GroundKind::T90, blue, heading: None };
    let ifv = |blue| Vehicle { kind: GroundKind::Bmp2, ..tank(blue) };
    layers.legend(ui, Layer::Armour, t!("pic-armour"), |p, c0| {
        let (dx, k) = if app6() { (7.5, 0.65) } else { (5.0, 1.0) };
        vehicle(p, c0 - egui::vec2(dx, 0.0), &tank(true), k);
        vehicle(p, c0 + egui::vec2(dx, 0.0), &ifv(false), k);
    });
    layers.legend(ui, Layer::Facilities, t!("pic-facilities"), |p, c0| {
        let mark = |kind, blue| FacilityMark {
            kind,
            x: 0,
            y: 0,
            blue,
            back_in: None,
            place: String::new(),
        };
        let (blue, red) = (
            mark(stealth_campaign::FacilityKind::PowerPlant, true),
            mark(stealth_campaign::FacilityKind::Headquarters, false),
        );
        facility(p, c0 - egui::vec2(7.5, 0.0), &blue, 0.6);
        facility(p, c0 + egui::vec2(7.5, 0.0), &red, 0.6);
    });
    let lorry = Vehicle { kind: GroundKind::ArmyTruck, ..tank(false) };
    layers.legend(ui, Layer::Supply, t!("pic-supply"), |p, c0| {
        truck(p, c0, &lorry, if app6() { 0.65 } else { 1.0 });
    });
    layers.legend(ui, Layer::Guns, t!("pic-guns-known"), |p, c0| {
        if app6() {
            gun(p, c0 - egui::vec2(7.5, 0.0), GroundKind::Zsu, 0.65);
            gun(p, c0 + egui::vec2(7.5, 1.0), GroundKind::Manpads, 0.65);
        } else {
            gun(p, c0 - egui::vec2(4.0, 0.0), GroundKind::Zsu, 1.0);
            gun(p, c0 + egui::vec2(5.0, 0.0), GroundKind::Manpads, 1.0);
        }
    });
    // Not layers: lined up with the lines with a checkbox.
    let unchecked = |ui: &mut egui::Ui, text, draw: &dyn Fn(&egui::Painter, egui::Pos2)| {
        ui.horizontal(|ui| {
            ui.add_space(ui.spacing().icon_width);
            map_draw::legend(ui, text, draw);
        });
    };
    unchecked(ui, t!("pic-reconned"), &|p, c0| {
        p.circle_stroke(c0, if app6() { 7.5 } else { 6.0 }, egui::Stroke::new(1.0, BRIGHT));
    });
    unchecked(ui, t!("pic-you"), &|p, c0| {
        p.circle_stroke(c0, 5.0, egui::Stroke::new(2.0, GREEN));
    });
}

/// The unit nearest a screen point on the map (within a few points, `k` times as many for
/// symbols drawn `k` times their size), its name, and how far from it the point is.
pub fn pick(
    view: &MapView,
    pic: &Picture,
    at: egui::Pos2,
    k: f32,
) -> Option<(super::unit_view::UnitRef, String, f32)> {
    use super::unit_view::UnitRef;
    let screen = |x: i32, y: i32| view.to_screen(x as f32, y as f32);
    let mut best: Option<(f32, UnitRef, String)> = None;
    let mut consider = |p: egui::Pos2, r: UnitRef, name: String| {
        let d = p.distance(at);
        if d < 12.0 * k && best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, r, name));
        }
    };
    for a in pic.friendly.iter().chain(&pic.fighters) {
        consider(screen(a.x, a.y), UnitRef::Flight { index: a.unit, spec: a.spec }, a.name.clone());
    }
    for s in &pic.sams {
        consider(
            screen(s.x, s.y),
            UnitRef::Site(s.object),
            t!("pic-site", place = s.name.as_str()),
        );
    }
    for g in &pic.guns {
        consider(screen(g.x, g.y), UnitRef::Aaa(g.index), g.kind.name().to_string());
    }
    for v in pic.armour.iter().chain(pic.supply.iter().flat_map(|s| &s.vehicles)) {
        consider(screen(v.x, v.y), UnitRef::Aaa(v.index), v.kind.name().to_string());
    }
    for d in &pic.defences {
        consider(screen(d.x, d.y), UnitRef::Aaa(d.index), defence_name(d.kind).to_string());
    }
    best.map(|b| (b.1, b.2, b.0))
}
