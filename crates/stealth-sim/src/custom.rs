//! Custom missions (the mission editor's, [`stealth_mission::custom`]) in the simulation: the
//! units the author placed are spawned (aircraft in the air, on a runway or a carrier deck,
//! some of them later; ground units standing or driving their routes), the aircraft fly their
//! routes and do what each waypoint says (fly on, attack a target, a combat air patrol or an
//! armed reconnaissance for some minutes, orbit, land), round and round when looped, and the
//! player's targets are done when everything of them is destroyed, or (those to defend,
//! `defend`) when they outlast their time or their attackers.
//!
//! The aircraft are the campaign's AI aircraft ([`crate::campaign::CampaignFlight`]), hosted by
//! its bookkeeping without making the mission a campaign (as a single mission's escort is):
//! this module sets their goal, role and task as the route goes on. The ground units are the
//! campaign's too (a side each, convoys for those with a route).

use serde::{Deserialize, Serialize};
use stealth_i18n::text;
use stealth_mission::custom::{Action, CustomSetup, SetupKind, SetupUnit, Start, TargetRef};

use crate::AircraftKind;
use crate::Sim;
use crate::aaa::{Fine, GroundKind, GroundUnit};
use crate::ai_loadout::FighterTask;
use crate::ai_missions::{AiTask, KNOT};
use crate::campaign::{CAS_PASSES, M_PER_WU, Role};
use crate::math::{approx, s16, view_z};
use crate::rng::Rng;
use crate::types::*;

/// Campaign tags of a custom mission's aircraft: this, plus the unit's index << 4 plus the
/// aircraft's number in it. Its convoys: [`CONVOY_TAG`] plus the unit's index.
pub const CUSTOM_TAG: u32 = 0xC057_0000;
pub const CONVOY_TAG: u32 = 0xC05C_0000;
/// An aircraft is at its waypoint this close (map units, 1.5 km).
const ARRIVE: i32 = 0x60;
/// It orbits a waypoint this far out (map units, 4 km).
const ORBIT: i32 = 0x100;
/// Seconds between aircraft of a unit taking off from a base.
const TAKEOFF_GAP_S: f64 = 25.0;
/// Map units between aircraft of a unit starting in the air.
const AIR_GAP: i32 = 0x10;
/// How far a placed SAM battery's launchers stand from its radar (map units, 125 m).
const BATTERY_RING: f64 = 8.0;
/// Map units between the vehicles of a standing ground unit.
const VEHICLE_GAP: i32 = 4;
/// How far (world units, 94 m) a forward arming and refuelling point's outer pads are from the
/// middle one.
const PAD_GAP: i32 = 193;
/// A defended target is safe once its attackers have been gone this long (s: their last weapons
/// have come down by then).
const CLEAR_S: u32 = 30;
/// Enemy armour alone within this of a defended place (map units, 1 km) for this long (s) has
/// taken it.
const OVERRUN: i32 = 0x40;
const OVERRUN_S: u32 = 30;
/// Enemy armour whose way leads this near a defended target (map units, 8 km) comes for it.
const ARMOUR_NEAR: i32 = 0x200;
/// An attack on an aircraft is given up after this long (s).
const AIR_ATTACK_S: f64 = 600.0;
/// An armed reconnaissance looks for a target again this often (s).
const RECON_LOOK_S: f64 = 15.0;
/// A route-less aircraft orbits where it is put for this long (minutes): for ever.
const FOREVER_MIN: u16 = u16::MAX;

/// Where an aircraft of a custom mission is in its route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Phase {
    /// Not up yet (a delayed start).
    #[default]
    Pending,
    /// On its way to the waypoint.
    Transit,
    /// Doing the waypoint's timed action (CAP, armed recon, orbit).
    Acting,
    /// Attacking the waypoint's target.
    Attacking,
    /// Flying home to land (its route done, or a landing waypoint).
    Landing,
    /// Landed, or shot down.
    Done,
}

/// One aircraft of a custom mission's unit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AirRun {
    /// The unit (index in [`CustomSetup::units`]).
    pub unit: usize,
    pub tag: u32,
    /// Its flight unit once up.
    pub slot: Option<usize>,
    /// Seconds into the mission it appears.
    pub spawn_at: f64,
    /// The waypoint it is going to (or at).
    pub next: usize,
    pub phase: Phase,
    /// The timed action's end (s); an armed reconnaissance's next look.
    pub until: f64,
    pub look: f64,
    pub destroyed: bool,
}

/// A custom mission's ground unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundRun {
    pub unit: usize,
    /// Its vehicles (`Sim::units`), once placed.
    pub units: Vec<u16>,
    pub placed: bool,
    pub spawn_at: f64,
    /// Its convoy (0: it stands).
    pub tag: u32,
    /// Metres along the route of each waypoint, the waypoint it drives to, laps done.
    pub marks: Vec<f64>,
    pub next: usize,
    pub lap: u32,
}

/// How it goes with a target to defend ([`CustomSetup::defend`], in its order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Defence {
    #[default]
    Open,
    /// It outlasted its time, or its attackers.
    Held,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DefendRun {
    pub state: Defence,
    /// Seconds none of its attackers has been left, and seconds the enemy's armour has stood
    /// in it alone.
    pub clear: u32,
    pub overrun: u32,
}

/// A custom mission running.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomRun {
    pub setup: CustomSetup,
    /// Seconds since the start.
    pub t: f64,
    pub air: Vec<AirRun>,
    pub ground: Vec<GroundRun>,
    /// The primary and secondary targets are done.
    pub done: [bool; 2],
    /// Uninterrupted time landed beside a waiting soldier, in seconds.
    #[serde(default)]
    boarding: f64,
    /// The soldiers aboard (unit ids), in the order they boarded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boarded: Vec<u32>,
    /// They cannot be any more: a defended target lost, or an aircraft landed.
    #[serde(default)]
    pub failed: [bool; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defence: Vec<DefendRun>,
    /// The world objects that go with its ground units.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<crate::carried::Link>,
}

impl CustomRun {
    fn air_of(&self, i: usize) -> Option<&AirRun> {
        self.air.iter().find(|a| a.slot == Some(i) && a.phase != Phase::Done)
    }

    /// The waypoint aircraft `a` is going to.
    fn waypoint(&self, a: &AirRun) -> Option<stealth_mission::custom::Waypoint> {
        self.setup.units.get(a.unit)?.route.get(a.next).copied()
    }

    fn unit_index(&self, id: u32) -> Option<usize> {
        self.setup.units.iter().position(|u| u.id == id)
    }
}

/// A ground unit kind by its name (`GroundKind`'s serde name, "T90").
pub fn ground_kind(name: &str) -> Option<GroundKind> {
    serde_json::from_value(serde_json::Value::String(name.to_string())).ok()
}

/// The ground unit kinds a custom mission's author may place, by side: (kind, its name).
pub fn placeable_kinds(blue: bool) -> Vec<GroundKind> {
    use GroundKind as K;
    let air_defence: &[K] = if blue {
        &[
            K::PatriotRadar,
            K::NasamsRadar,
            K::HawkRadar,
            K::Gepard,
            K::M163,
            K::Chaparral,
            K::Manpads,
        ]
    } else {
        &[
            K::Sa8,
            K::Sa9,
            K::Sa13,
            K::Sa15,
            K::SiteSa2,
            K::SiteSa3,
            K::SiteSa5,
            K::SiteSa6,
            K::SiteSa10,
            K::SiteSa11,
            K::SiteSa12,
            K::SiteSa17,
            K::SiteSa21,
            K::SiteSa22,
            K::SiteHawk,
            K::Zsu,
            K::Zsu572,
            K::S60,
            K::Ks19,
            K::FireCan,
            K::Manpads,
        ]
    };
    let armour: &[K] = if blue {
        &[K::Leopard2, K::M48, K::Bradley, K::M113, K::ArmyTruck]
    } else {
        &[K::T90, K::T72, K::T55, K::Bmp2, K::Btr60, K::ArmyTruck, K::CivTruck, K::Technical]
    };
    let ships: &[K] = if blue {
        &[K::Burke, K::CargoShip, K::Tanker]
    } else {
        &[K::Destroyer, K::Frigate, K::MissileBoat, K::CargoShip, K::Tanker]
    };
    let structures = [
        K::Farp,
        K::AmmoDepot,
        K::FuelDepot,
        K::PowerPlant,
        K::TankFactory,
        K::DroneFactory,
        K::Headquarters,
    ];
    air_defence.iter().chain(armour).chain(ships).chain(&structures).copied().collect()
}

impl Sim {
    /// A custom mission's units and targets ([`stealth_mission::Mission::custom`]): spawn what
    /// starts at once, keep the rest for later.
    pub(crate) fn setup_custom(&mut self, setup: &CustomSetup, stores: [i32; 4], gun: i32) {
        if self.campaign.is_none() {
            self.campaign = Some(Box::new(self.campaign_state(stores, gun)));
        }
        if self.aaa_rng.is_none() {
            self.aaa_rng = Some(Rng::new(self.rng.hold ^ 0x5EAD_AAA0));
        }
        self.hide_carried();
        let mut setup = setup.clone();
        let mut air = Vec::new();
        let mut ground = Vec::new();
        for (n, u) in setup.units.iter_mut().enumerate() {
            match u.kind {
                SetupKind::Aircraft { count, .. } => {
                    // Without a route it orbits where it is put.
                    if u.route.is_empty() {
                        u.route.push(stealth_mission::custom::Waypoint {
                            action: Action::Hold { minutes: FOREVER_MIN },
                            ..stealth_mission::custom::Waypoint::at(u.x, u.y)
                        });
                    }
                    let on_base = u.start.base().is_some();
                    for k in 0..count.max(1) as usize {
                        let gap = if on_base { k as f64 * TAKEOFF_GAP_S } else { 0.0 };
                        air.push(AirRun {
                            unit: n,
                            tag: CUSTOM_TAG + ((n as u32) << 4) + k as u32,
                            slot: None,
                            spawn_at: u.delay_s as f64 + gap,
                            next: 0,
                            phase: Phase::Pending,
                            until: 0.0,
                            look: 0.0,
                            destroyed: false,
                        });
                    }
                }
                // The soldier is drawn separately, never spawned as a combat vehicle.
                SetupKind::Ground { ref kind, .. } if kind == stealth_mission::custom::RESCUE => {}
                SetupKind::Ground { .. } => ground.push(GroundRun {
                    unit: n,
                    units: Vec::new(),
                    placed: false,
                    spawn_at: u.delay_s as f64,
                    tag: 0,
                    marks: Vec::new(),
                    next: 0,
                    lap: 0,
                }),
            }
        }
        let defence = vec![DefendRun::default(); setup.defend.len()];
        self.custom = Some(Box::new(CustomRun {
            defence,
            setup,
            t: 0.0,
            air,
            ground,
            done: [false; 2],
            boarding: 0.0,
            boarded: Vec::new(),
            failed: [false; 2],
            links: Vec::new(),
        }));
        self.custom_spawns();
    }

    /// The player's start in a custom mission that starts him in the air.
    pub(crate) fn custom_start(&self) -> Option<PlayerState> {
        let (alt, kts, heading, x, y) = self.custom.as_ref()?.setup.airborne?;
        Some(PlayerState {
            x: (x << 5) + 16,
            y: (0x8000 - y) << 5,
            altitude: alt.min(60000) as u16,
            heading: (heading as f64 / 360.0 * 65536.0) as i32 as u16,
            velocity: (kts as u32 * 27).min(u16::MAX as u32) as u16,
            gear_up: true,
            on_ground: false,
            fuel: 10000,
            hud_visible: true,
            ..Default::default()
        })
    }

    /// A custom mission's aircraft orbiting at a waypoint: the CAP's reach (map units).
    pub(crate) fn custom_cap_radius(&self, i: usize) -> Option<i32> {
        let run = self.custom.as_ref()?;
        let a = run.air_of(i).filter(|a| a.phase == Phase::Acting)?;
        match run.waypoint(a)?.action {
            Action::Cap { radius_km, .. } => Some((radius_km.max(1) as i32 * 64).min(0x2800)),
            _ => None,
        }
    }

    /// Where a custom mission's aircraft flies (map x, y, viewZ altitude), None where the
    /// campaign's flying takes over (an attack, a CAS run, flying home).
    pub(crate) fn custom_steer(&self, i: usize, u: &FlightUnit) -> Option<(i32, i32, i32)> {
        let run = self.custom.as_ref()?;
        let a = run.air_of(i)?;
        let w = run.waypoint(a)?;
        let heli = self.aircraft_kind(u.spec) == AircraftKind::Helicopter;
        let ground = self.ground_ahead(u);
        let own = if heli {
            ground + 500
        } else {
            crate::math::clamp_q(u.alt, 6000, 16000).max(ground + 2 * 614)
        };
        let z = w.alt_ft.map_or(own, |ft| view_z(ft.min(60000) as u16).max(ground + 150));
        match a.phase {
            Phase::Transit => Some((w.x, w.y, z)),
            Phase::Acting => {
                let striking = self.campaign_flight(i).is_some_and(|f| f.strike.is_some());
                if matches!(w.action, Action::ArmedRecon { .. } | Action::Sead { .. }) && striking {
                    return None;
                }
                if approx(u.x - w.x, u.y - w.y) > ORBIT + ARRIVE {
                    return Some((w.x, w.y, z));
                }
                // A wide circle round the point.
                let h = s16(u.heading + 0x2000);
                Some((u.x + self.trig.sin_mul(h, ORBIT), u.y - self.trig.cos_mul(h, ORBIT), z))
            }
            _ => None,
        }
    }

    /// One frame of a custom mission: spawns due, routes flown, targets judged.
    pub(crate) fn update_custom(&mut self) {
        let Some(run) = self.custom.as_mut() else { return };
        run.t += 1.0 / self.fs.max(1) as f64;
        // Shot down this frame (the campaign's bookkeeping freed their slots).
        let downed: Vec<u32> = self
            .events
            .iter()
            .filter_map(|e| match e {
                SimEvent::CampaignFlightDestroyed { tag, .. } => Some(*tag),
                _ => None,
            })
            .collect();
        for a in run.air.iter_mut().filter(|a| downed.contains(&a.tag)) {
            a.destroyed = true;
            a.phase = Phase::Done;
            a.slot = None;
        }
        self.custom_spawns();
        let n = self.custom.as_ref().map_or(0, |r| r.air.len());
        for k in 0..n {
            self.custom_fly(k);
        }
        self.custom_drive();
        self.sync_carried();
        self.custom_targets();
    }

    /// The units whose time has come.
    fn custom_spawns(&mut self) {
        let Some(mut run) = self.custom.take() else { return };
        for k in 0..run.air.len() {
            let a = run.air[k];
            if a.phase != Phase::Pending || run.t < a.spawn_at {
                continue;
            }
            let u = run.setup.units[a.unit].clone();
            let n = run.air.iter().take(k).filter(|b| b.unit == a.unit).count();
            let slot = self.spawn_custom_air(&u, n, a.tag);
            let r = &mut run.air[k];
            r.slot = slot;
            r.phase = if slot.is_some() { Phase::Transit } else { Phase::Done };
        }
        for g in run.ground.iter_mut().filter(|g| !g.placed && run.t >= g.spawn_at) {
            let u = &run.setup.units[g.unit];
            g.placed = true;
            self.place_custom_ground(u, g);
            if let Some(object) = u.object {
                self.link_carried(g, object, &mut run.links);
            }
        }
        self.custom = Some(run);
    }

    /// Aircraft `n` of unit `u` up (in the air, or on its base); its flight unit.
    fn spawn_custom_air(&mut self, u: &SetupUnit, n: usize, tag: u32) -> Option<usize> {
        let SetupKind::Aircraft { spec, .. } = u.kind else { return None };
        if spec < 0 || spec as usize >= self.aircraft_types.len() {
            return None;
        }
        let base = u.start.base().map(|b| b as usize).filter(|&b| b < self.objects.len());
        let heli = self.ac_type(spec).kind == AircraftKind::Helicopter;
        let home = base.or_else(|| self.custom_home(u.x, u.y, u.blue, heli)).unwrap_or(0);
        let first = u.route.first().map_or((u.x, u.y), |w| (w.x, w.y));
        let mut f = self.mission_flight(spec, AiTask::Patrol(first.0, first.1), tag, u.blue, home);
        f.role = Role::Strike;
        f.task = FighterTask::Patrol;
        let missile = f.loadout.stores[0].missile;
        let i = self.campaign_slot();
        match (u.start, base) {
            (Start::Ground { .. } | Start::Carrier { .. }, Some(b)) => {
                self.flights[i] = FlightUnit { spec, missile, ..Default::default() };
                self.spawn(i, b);
                if self.objects[b].flags & oflags::FARP != 0 {
                    // From the pads beside the middle one (the player's), one after the other.
                    let e = (self.objects[b].x << 5) + [PAD_GAP, -PAD_GAP][n % 2];
                    let n = self.objects[b].y << 5;
                    let f = &mut self.flights[i];
                    (f.wx, f.wy, f.x, f.y) = (e, n, e >> 5, n >> 5);
                }
            }
            (start, _) => {
                let (alt_ft, kts) = match start {
                    Start::Airborne { alt_ft, kts } => (alt_ft, kts),
                    _ => (15000, 420),
                };
                let t = self.ac_type(spec).clone();
                let (x, y) = (u.x + AIR_GAP * n as i32, u.y + AIR_GAP * n as i32);
                let (wx, wy) = (x << 5, y << 5);
                let speed = (kts as f64 * KNOT / M_PER_WU).round() as i32;
                let floor =
                    if t.kind == AircraftKind::Helicopter { 1 } else { t.max_speed as i32 / 2 };
                self.flights[i] = FlightUnit {
                    spec,
                    missile,
                    wx,
                    wy,
                    x,
                    y,
                    alt: view_z(alt_ft.min(60000) as u16).max(20),
                    heading: s16((u.heading as f64 / 360.0 * 65536.0) as i32),
                    speed: speed.max(floor),
                    flags: fflags::EXISTS | fflags::AIRBORNE,
                    wp: home as i32,
                    timer: 0x7FFF,
                    ..Default::default()
                };
            }
        }
        f.goal = first;
        if let Some(c) = self.campaign.as_mut() {
            c.flights.resize(self.flights.len(), None);
            c.flights[i] = Some(f);
        }
        Some(i)
    }

    /// The nearest airfield of a side (object index; a helicopter's may be a forward arming and
    /// refuelling point), for an aircraft that started in the air to land at.
    fn custom_home(&self, x: i32, y: i32, blue: bool, heli: bool) -> Option<usize> {
        (3..self.objects.len())
            .filter(|&k| {
                let o = &self.objects[k];
                let farp = if heli { oflags::FARP } else { 0 };
                o.flags & (oflags::AIRFIELD | oflags::CARRIER | farp) != 0
                    && o.flags & oflags::DESTROYED == 0
                    && o.flags & oflags::NEUTRAL == 0
                    && (o.flags & oflags::FRIENDLY != 0) == blue
            })
            .min_by_key(|&k| approx(self.objects[k].x - x, self.objects[k].y - y))
    }

    /// Ground unit `u` placed: standing (a missile battery: its radar and launchers), or a
    /// column setting off along its route.
    fn place_custom_ground(&mut self, u: &SetupUnit, g: &mut GroundRun) {
        let SetupKind::Ground { ref kind, count } = u.kind else { return };
        let Some(kind) = ground_kind(kind) else { return };
        let heading = (u.heading as f64).to_radians();
        let count = count.max(1) as usize;
        let stands = kind.structure() || kind.battery().is_some() || kind.sam_battery();
        if !u.route.is_empty() && !stands {
            let mut route = vec![crate::ground::metres_of(u.x, u.y)];
            route.extend(u.route.iter().map(|w| crate::ground::metres_of(w.x, w.y)));
            if u.looped {
                route.push(route[0]);
            }
            let mut s = 0.0;
            g.marks = route
                .windows(2)
                .map(|w| {
                    s += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
                    s
                })
                .take(u.route.len())
                .collect();
            g.tag = CONVOY_TAG + g.unit as u32;
            g.units = self.spawn_custom_convoy(g.tag, u.blue, &vec![kind; count], route, u.looped);
            return;
        }
        // Standing: side by side across the way it faces.
        let (dx, dy) = (heading.cos(), heading.sin());
        for n in 0..count {
            let off = (n as f64 - (count - 1) as f64 / 2.0) * VEHICLE_GAP as f64;
            let (x, y) = (u.x + (dx * off).round() as i32, u.y + (dy * off).round() as i32);
            g.units.extend(self.place_custom_unit(kind, x, y, u.blue, heading as f32));
        }
    }

    /// One ground unit (a missile battery's radar with its three launchers) of a side at
    /// (x, y), facing `heading` (rad, clockwise from north); the units placed.
    fn place_custom_unit(
        &mut self,
        kind: GroundKind,
        x: i32,
        y: i32,
        blue: bool,
        heading: f32,
    ) -> Vec<u16> {
        let mut parts = vec![(kind, x, y)];
        if let Some(b) = kind.battery_radar() {
            for k in 0..3 {
                let t = heading as f64 + (k as f64 - 1.0) * 1.2 + std::f64::consts::PI;
                let r = 14.0;
                parts.push((b.launcher(), x + (t.sin() * r) as i32, y - (t.cos() * r) as i32));
            }
        }
        if let Some((_, n)) = kind.sam_site() {
            // Its launchers in a ring round the radar, none straight ahead of it.
            for k in 0..n {
                let t = heading as f64 + (k as f64 + 0.5) * std::f64::consts::TAU / n as f64;
                let (dx, dy) = (t.sin() * BATTERY_RING, t.cos() * BATTERY_RING);
                let at = (x + dx.round() as i32, y - dy.round() as i32);
                parts.push((GroundKind::SamLauncher, at.0, at.1));
            }
        }
        let span = self.span;
        let Some(mut c) = self.campaign.take() else { return Vec::new() };
        let mut placed = Vec::new();
        for (kind, x, y) in parts {
            if self.units.len() >= crate::ground::MAX_GROUND {
                break;
            }
            c.aaa_blue.resize(self.units.len(), false);
            c.aaa_target.resize(self.units.len(), None);
            c.ground.convoy_of.resize(self.units.len(), 0);
            let (x, y) = span.clamp(x, y, 0x40);
            let mut unit = GroundUnit {
                kind,
                x,
                y,
                aim_az: heading,
                aim_el: kind.battery().map_or(0.3, |b| b.elevation()),
                rounds: kind
                    .battery_launcher()
                    .map_or_else(|| crate::station::gun_rounds(kind), |b| b.rounds()),
                ..Default::default()
            };
            // It faces the way its author set: a vehicle from the start of a column's way, the
            // rest where they stand (the middle of the map unit).
            let missiles = kind.sam_vehicle() || kind.ir_vehicle() || kind.radar_sam();
            let vehicle = kind.armour() || missiles || kind.supply() || kind.ship();
            let [e, n] = crate::ground::metres_of(x, y);
            // (A forward point's middle pad is where a helicopter of it starts.)
            let mid =
                if vehicle || kind == GroundKind::Farp { 0.0 } else { crate::aaa::M_PER_MAP / 2.0 };
            unit.fine = Some(Fine { e: e + mid, n: n - mid, heading });
            if vehicle {
                unit.aim_el = 0.0;
            }
            self.units.push(unit);
            c.aaa_blue.push(blue);
            c.aaa_target.push(None);
            c.ground.convoy_of.push(0);
            placed.push((self.units.len() - 1) as u16);
        }
        self.campaign = Some(c);
        if kind.structure() {
            self.level_structures();
        }
        placed
    }

    /// One frame of aircraft `k`'s route.
    fn custom_fly(&mut self, k: usize) {
        let Some(run) = self.custom.as_ref() else { return };
        let a = run.air[k];
        let t = run.t;
        let w = run.waypoint(&a);
        let Some(i) = a.slot.filter(|_| !matches!(a.phase, Phase::Pending | Phase::Done)) else {
            return;
        };
        // Landed (or gone): its slot is free again.
        let Some(f) = self.campaign_flight(i).filter(|f| f.tag == a.tag) else {
            self.set_air(k, |a| {
                a.phase = Phase::Done;
                a.slot = None;
            });
            return;
        };
        let u = self.flights[i];
        if u.flags & fflags::DESTROYED != 0 || u.flags & fflags::EXISTS == 0 {
            return;
        }
        if a.phase == Phase::Landing {
            return;
        }
        // On its route its fuel lasts (a looped patrol flies on for ever).
        self.flights[i].timer = 0x7FFF;
        let Some(w) = w else { return };
        match a.phase {
            Phase::Transit => {
                if let Some(c) = self.campaign.as_mut()
                    && let Some(Some(f)) = c.flights.get_mut(i)
                {
                    f.goal = (w.x, w.y);
                }
                // A SEAD flight sets to work at the edge of its area, not over its middle.
                let there = match w.action {
                    Action::Sead { radius_km, .. } => (radius_km as i32 * 64).max(ARRIVE),
                    _ => ARRIVE,
                };
                // Taking off: not there before it is up.
                if u.flags & fflags::TAKEOFF != 0 && approx(u.x - w.x, u.y - w.y) < there {
                    return;
                }
                if approx(u.x - w.x, u.y - w.y) < there {
                    self.custom_begin(k, i, w.action, t);
                }
            }
            Phase::Acting => {
                let over = t >= a.until;
                match w.action {
                    Action::Cap { .. } => {
                        self.with_flight(i, |f| {
                            f.quiet = 0;
                            f.anchor = (w.x, w.y);
                        });
                        // Called home by the CAP's own rules: not while it is on station.
                        self.flights[i].flags &= !fflags::RTB;
                    }
                    Action::ArmedRecon { radius_km, .. } => {
                        if f.strike.is_none() {
                            // Its pass done (the CAS sends it home): back to the point.
                            self.flights[i].flags &= !fflags::RTB;
                            if !over && t >= a.look {
                                let r = radius_km.max(1) as i32 * 64;
                                let found = self.recon_target(w.x, w.y, r, f.blue);
                                if let Some((tx, ty, ship)) = found {
                                    self.with_flight(i, |f| {
                                        f.goal = (tx, ty);
                                        // (A ship is attacked as the world object it is.)
                                        f.strike = Some(ship.map_or(0, |o| o as i32));
                                        f.strike_unit = ship.is_none();
                                        f.strike_aaa = false;
                                        f.passes = CAS_PASSES;
                                        f.pass_wait = 0;
                                    });
                                }
                                self.set_air(k, |a| a.look = t + RECON_LOOK_S);
                            }
                        }
                    }
                    Action::Sead { radius_km, .. } if f.strike.is_none() => {
                        // Its missile away (the strike's rules send it home): back to the point.
                        self.flights[i].flags &= !fflags::RTB;
                        if !over && t >= a.look {
                            let r = radius_km.max(1) as i32 * 64;
                            if let Some((n, unit)) = self.sead_target(w.x, w.y, r, f.blue) {
                                let at = if unit {
                                    (self.units[n].x, self.units[n].y)
                                } else {
                                    (self.objects[n].x, self.objects[n].y)
                                };
                                self.with_flight(i, |f| {
                                    f.goal = at;
                                    f.strike = Some(n as i32);
                                    f.strike_aaa = unit;
                                    f.strike_unit = false;
                                    f.iron = false;
                                });
                            }
                            self.set_air(k, |a| a.look = t + RECON_LOOK_S);
                        }
                    }
                    _ => {}
                }
                if over {
                    self.custom_advance(k, i);
                }
            }
            Phase::Attacking => {
                let Action::Attack(target) = w.action else {
                    self.custom_advance(k, i);
                    return;
                };
                let down = self.custom_down(target);
                match target {
                    TargetRef::Unit(id) if self.custom_unit_is_air(id) => {
                        // Going for the aircraft: its goal follows the nearest of them.
                        let at = self.custom_air_position(id, u.x, u.y);
                        if let Some(p) = at {
                            self.with_flight(i, |f| f.goal = p);
                        }
                        if down || at.is_none() || t >= a.until {
                            self.custom_advance(k, i);
                        }
                    }
                    _ => {
                        // A moving ground target: the run in follows it.
                        if let Some(p) = self.custom_target_position(target)
                            && f.strike_unit
                        {
                            self.with_flight(i, |f| f.goal = p);
                        }
                        if down || f.strike.is_none() {
                            self.custom_advance(k, i);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn set_air(&mut self, k: usize, f: impl FnOnce(&mut AirRun)) {
        if let Some(a) = self.custom.as_mut().and_then(|r| r.air.get_mut(k)) {
            f(a);
        }
    }

    fn with_flight(&mut self, i: usize, f: impl FnOnce(&mut crate::campaign::CampaignFlight)) {
        if let Some(Some(cf)) = self.campaign.as_mut().and_then(|c| c.flights.get_mut(i)) {
            f(cf);
        }
    }

    /// Aircraft `k` (flight unit `i`) at its waypoint: it begins what the waypoint says.
    fn custom_begin(&mut self, k: usize, i: usize, action: Action, t: f64) {
        let minutes = |m: u16| if m == FOREVER_MIN { f64::INFINITY } else { m as f64 * 60.0 };
        match action {
            Action::Continue => self.custom_advance(k, i),
            Action::Cap { minutes: m, .. } => {
                let w = self.custom.as_ref().and_then(|r| r.waypoint(&r.air[k]));
                let at = w.map_or((0, 0), |w| (w.x, w.y));
                self.with_flight(i, |f| {
                    f.role = Role::Fighter;
                    f.task = FighterTask::Cap;
                    f.anchor = at;
                    f.goal = at;
                    f.quiet = 0;
                });
                self.set_air(k, |a| {
                    a.phase = Phase::Acting;
                    a.until = t + minutes(m);
                });
            }
            Action::ArmedRecon { minutes: m, .. } | Action::Sead { minutes: m, .. } => {
                self.set_air(k, |a| {
                    a.phase = Phase::Acting;
                    a.until = t + minutes(m);
                    a.look = t;
                });
            }
            Action::Hold { minutes: m } => {
                self.set_air(k, |a| {
                    a.phase = Phase::Acting;
                    a.until = t + minutes(m);
                });
            }
            Action::Land { base } => {
                let b = (base >= 0 && (base as usize) < self.objects.len()).then_some(base);
                self.custom_land(k, i, b.map(|b| b as i32));
            }
            Action::Attack(target) => {
                if self.custom_down(target) {
                    self.custom_advance(k, i);
                    return;
                }
                let ok = self.custom_attack(i, target);
                if !ok {
                    self.custom_advance(k, i);
                    return;
                }
                self.set_air(k, |a| {
                    a.phase = Phase::Attacking;
                    a.until = t + AIR_ATTACK_S;
                });
            }
        }
    }

    /// Flight unit `i` set on `target`; false: nothing there to attack.
    fn custom_attack(&mut self, i: usize, target: TargetRef) -> bool {
        match target {
            TargetRef::Object(o) => {
                let o = o.max(0) as usize;
                let Some(obj) = self.objects.get(o).copied() else { return false };
                self.with_flight(i, |f| {
                    f.role = Role::Strike;
                    f.strike = Some(o as i32);
                    f.strike_unit = false;
                    f.strike_aaa = false;
                    f.iron = false;
                    f.goal = (obj.x, obj.y);
                });
                true
            }
            TargetRef::Unit(id) if self.custom_unit_is_air(id) => {
                let Some(u) = self.flights.get(i).copied() else { return false };
                let Some(p) = self.custom_air_position(id, u.x, u.y) else { return false };
                self.with_flight(i, |f| {
                    f.role = Role::Fighter;
                    f.task = FighterTask::Patrol;
                    f.goal = p;
                });
                true
            }
            TargetRef::Unit(id) => {
                let units = self.custom_ground_units(id);
                let alive: Vec<u16> =
                    units.into_iter().filter(|&k| !self.units[k as usize].destroyed).collect();
                let Some(&first) = alive.first() else { return false };
                // A SAM site of its own: as the theater's.
                let structure = self.units[first as usize].kind.structure();
                if let Some(o) = self.carried_by(first as usize).filter(|_| !structure) {
                    return self.custom_attack(i, TargetRef::Object(o as i16));
                }
                let g = self.units[first as usize];
                let tag = self.campaign_flight(i).map_or(0, |f| f.tag);
                if g.kind.structure() {
                    // A building takes bombs.
                    self.with_flight(i, |f| {
                        f.role = Role::Strike;
                        f.strike = Some(first as i32);
                        f.strike_aaa = true;
                        f.strike_unit = false;
                        f.iron = true;
                        f.goal = (g.x, g.y);
                    });
                } else {
                    if let Some(c) = self.campaign.as_mut() {
                        c.cas_units.retain(|(t, _)| *t != tag);
                        c.cas_units.push((tag, alive));
                    }
                    self.with_flight(i, |f| {
                        f.role = Role::Strike;
                        f.strike = Some(0);
                        f.strike_unit = true;
                        f.strike_aaa = false;
                        f.iron = false;
                        f.passes = CAS_PASSES;
                        f.pass_wait = 0;
                        f.goal = (g.x, g.y);
                    });
                }
                true
            }
        }
    }

    /// Aircraft `k` on to its next waypoint (round again when looped, else home).
    fn custom_advance(&mut self, k: usize, i: usize) {
        let Some(run) = self.custom.as_ref() else { return };
        let a = run.air[k];
        let u = &run.setup.units[a.unit];
        let (len, looped) = (u.route.len(), u.looped);
        let next = a.next + 1;
        let tag = self.campaign_flight(i).map_or(0, |f| f.tag);
        if let Some(c) = self.campaign.as_mut() {
            c.cas_units.retain(|(t, _)| *t != tag);
        }
        // Back to flying the route: no target, no RTB of the campaign's.
        self.with_flight(i, |f| {
            f.role = Role::Strike;
            f.task = FighterTask::Patrol;
            f.strike = None;
            f.strike_unit = false;
            f.strike_aaa = false;
            f.iron = false;
            f.target = None;
            f.defending = false;
            f.passes = 0;
            f.pass_wait = 0;
        });
        self.flights[i].flags &= !fflags::RTB;
        if next < len {
            self.set_air(k, |a| {
                a.next = next;
                a.phase = Phase::Transit;
            });
        } else if looped && len > 0 {
            self.set_air(k, |a| {
                a.next = 0;
                a.phase = Phase::Transit;
            });
        } else {
            self.custom_land(k, i, None);
        }
    }

    /// Aircraft `k` flies home (or to `base`) and lands.
    fn custom_land(&mut self, k: usize, i: usize, base: Option<i32>) {
        let u = self.flights[i];
        let f = self.campaign_flight(i);
        let blue = f.is_some_and(|f| f.blue);
        let heli = self.aircraft_kind(u.spec) == AircraftKind::Helicopter;
        let home = base
            .or_else(|| f.map(|f| f.home).filter(|&h| h > 2))
            .or_else(|| self.custom_home(u.x, u.y, blue, heli).map(|b| b as i32));
        self.set_air(k, |a| a.phase = Phase::Landing);
        let Some(home) = home else { return };
        self.with_flight(i, |f| {
            f.home = home;
            f.role = Role::Strike;
            f.strike = None;
            f.task = FighterTask::Patrol;
        });
        let u = &mut self.flights[i];
        u.flags |= fflags::RTB;
        u.wp = home;
        // Its fuel runs out on the way as it may.
        u.timer = 0x7FFF;
    }

    /// The other side's ground unit nearest (x, y) within `r` map units: its position, and a
    /// ship's world object.
    fn recon_target(
        &self,
        x: i32,
        y: i32,
        r: i32,
        blue: bool,
    ) -> Option<(i32, i32, Option<usize>)> {
        let c = self.campaign.as_ref()?;
        (0..self.units.len())
            .filter(|&k| {
                let u = &self.units[k];
                !u.destroyed
                    && !u.kind.structure()
                    && c.aaa_blue.get(k).copied().unwrap_or(false) != blue
            })
            .map(|k| (k, approx(self.units[k].x - x, self.units[k].y - y)))
            .filter(|&(_, d)| d < r)
            .min_by_key(|&(_, d)| d)
            .map(|(k, _)| {
                let u = &self.units[k];
                (u.x, u.y, self.carried_by(k).filter(|_| u.kind.ship()))
            })
    }

    /// The other side's air defence radar to fire at next within `r` map units of (x, y), with
    /// no anti-radiation missile on its way to it yet and no other aircraft after it: a world
    /// object, or a ground unit (true). The missile systems' before the guns', then the nearest.
    fn sead_target(&self, x: i32, y: i32, r: i32, blue: bool) -> Option<(usize, bool)> {
        let c = self.campaign.as_ref()?;
        let taken = |n: usize, unit: bool| {
            c.missiles.iter().any(|m| m.blue == blue && m.ground == Some(n) && m.ground_aaa == unit)
                || c.flights.iter().flatten().any(|f| {
                    f.blue == blue
                        && f.strike == Some(n as i32)
                        && f.strike_aaa == unit
                        && !f.strike_unit
                })
        };
        let sites = self.objects.iter().enumerate().skip(3).filter(|&(i, o)| {
            i < self.ground_units
                && o.unit_type != 0
                && o.flags & (oflags::DESTROYED | oflags::NEUTRAL | oflags::AIRFIELD) == 0
                && (o.flags & oflags::FRIENDLY != 0) != blue
        });
        let sites = sites.map(|(i, o)| (i, false, false, approx(o.x - x, o.y - y)));
        let units = self.units.iter().enumerate().filter(|&(k, u)| {
            !u.destroyed && u.kind.emits() && c.aaa_blue.get(k).copied().unwrap_or(false) != blue
        });
        let units =
            units.map(|(k, u)| (k, true, u.kind.battery().is_none(), approx(u.x - x, u.y - y)));
        sites
            .chain(units)
            .filter(|&(n, unit, _, d)| d < r && !taken(n, unit))
            .min_by_key(|&(_, _, gun, d)| (gun, d))
            .map(|(n, unit, ..)| (n, unit))
    }

    fn custom_unit_is_air(&self, id: u32) -> bool {
        self.custom.as_ref().is_some_and(|r| {
            r.setup.units.iter().any(|u| u.id == id && matches!(u.kind, SetupKind::Aircraft { .. }))
        })
    }

    /// The ground units (`Sim::units`) of unit `id`.
    fn custom_ground_units(&self, id: u32) -> Vec<u16> {
        let Some(run) = self.custom.as_ref() else { return Vec::new() };
        let Some(n) = run.unit_index(id) else { return Vec::new() };
        run.ground.iter().filter(|g| g.unit == n).flat_map(|g| g.units.clone()).collect()
    }

    /// Where the nearest live aircraft of unit `id` is (to (x, y)).
    fn custom_air_position(&self, id: u32, x: i32, y: i32) -> Option<(i32, i32)> {
        let run = self.custom.as_ref()?;
        let n = run.unit_index(id)?;
        run.air
            .iter()
            .filter(|a| a.unit == n && !a.destroyed)
            .filter_map(|a| a.slot)
            .filter_map(|i| self.flights.get(i))
            .filter(|u| u.flags & fflags::DESTROYED == 0 && u.flags & fflags::EXISTS != 0)
            .min_by_key(|u| approx(u.x - x, u.y - y))
            .map(|u| (u.x, u.y))
    }

    /// Where a target is now (a ground unit's first live vehicle).
    fn custom_target_position(&self, t: TargetRef) -> Option<(i32, i32)> {
        match t {
            TargetRef::Object(o) => self.objects.get(o.max(0) as usize).map(|o| (o.x, o.y)),
            TargetRef::Unit(id) => self
                .custom_ground_units(id)
                .into_iter()
                .map(|k| self.units[k as usize])
                .find(|u| !u.destroyed)
                .map(|u| (u.x, u.y)),
        }
    }

    /// Everything of target `t` is destroyed.
    pub(crate) fn custom_down(&self, t: TargetRef) -> bool {
        let Some(run) = self.custom.as_ref() else { return false };
        match t {
            TargetRef::Object(o) => self
                .objects
                .get(o.max(0) as usize)
                .is_some_and(|o| o.flags & oflags::DESTROYED != 0),
            TargetRef::Unit(id) => {
                let Some(n) = run.unit_index(id) else { return false };
                if run.setup.units[n].is_soldier() {
                    return run.boarded.contains(&id);
                }
                match run.setup.units[n].kind {
                    SetupKind::Aircraft { .. } => {
                        let mine: Vec<&AirRun> = run.air.iter().filter(|a| a.unit == n).collect();
                        !mine.is_empty() && mine.iter().all(|a| a.destroyed)
                    }
                    SetupKind::Ground { .. } => {
                        let g: Vec<&GroundRun> =
                            run.ground.iter().filter(|g| g.unit == n).collect();
                        !g.is_empty()
                            && g.iter().all(|g| g.placed)
                            // (A SAM battery is done for without its radar.)
                            && g.iter()
                                .flat_map(|g| &g.units)
                                .filter_map(|&k| self.units.get(k as usize))
                                .all(|u| u.destroyed || u.kind == GroundKind::SamLauncher)
                    }
                }
            }
        }
    }

    /// The columns' holds at their waypoints.
    fn custom_drive(&mut self) {
        let Some(mut run) = self.custom.take() else { return };
        let fs = self.fs.max(1);
        for g in run.ground.iter_mut().filter(|g| g.placed && g.tag != 0) {
            let u = &run.setup.units[g.unit];
            let Some(v) = self.convoys().iter().find(|v| v.tag == g.tag) else { continue };
            let length = v.length();
            if length <= 0.0 {
                continue;
            }
            let pos = v.along - g.lap as f64 * length;
            if u.looped && pos >= length {
                g.lap += 1;
                g.next = 0;
                continue;
            }
            let Some(&mark) = g.marks.get(g.next) else { continue };
            // (The column's head starts this far along already.)
            if pos >= mark {
                if let Some(Action::Hold { minutes }) = u.route.get(g.next).map(|w| w.action) {
                    let frames = (minutes as i64 * 60 * fs as i64).min(i32::MAX as i64) as i32;
                    self.hold_convoy(g.tag, frames);
                }
                g.next += 1;
            }
        }
        self.custom = Some(run);
    }

    /// A defended target is lost: destroyed (a missile battery: without its radar), or taken.
    fn custom_lost(&self, t: TargetRef) -> bool {
        if self.custom_down(t) {
            return true;
        }
        let TargetRef::Unit(id) = t else { return false };
        let units = self.custom_ground_units(id);
        let mut radars = units
            .iter()
            .filter_map(|&k| self.units.get(k as usize))
            .filter(|u| u.kind.battery_radar().is_some())
            .peekable();
        radars.peek().is_some() && radars.all(|u| u.destroyed)
    }

    /// Target `t` is an aircraft unit of which some are home, and the rest shot down.
    fn custom_landed(&self, t: TargetRef) -> bool {
        let TargetRef::Unit(id) = t else { return false };
        let Some(run) = self.custom.as_ref() else { return false };
        let Some(n) = run.unit_index(id) else { return false };
        let mut mine = run.air.iter().filter(|a| a.unit == n).peekable();
        mine.peek().is_some()
            && mine.clone().all(|a| a.phase == Phase::Done)
            && mine.any(|a| !a.destroyed)
    }

    /// Target `t` is the blue side's.
    fn custom_blue(&self, t: TargetRef) -> bool {
        match t {
            TargetRef::Object(o) => self
                .objects
                .get(o.max(0) as usize)
                .is_some_and(|o| o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0),
            TargetRef::Unit(id) => self
                .custom
                .as_ref()
                .is_some_and(|r| r.setup.units.iter().any(|u| u.id == id && u.blue)),
        }
    }

    /// Whether anything of the other side is still to attack target `t`: aircraft with an attack
    /// on it (or armed reconnaissance, SEAD or a CAP that covers it) ahead of them, armour on
    /// its way there. None: nothing ever was.
    fn attackers_left(&self, t: TargetRef) -> Option<bool> {
        let run = self.custom.as_ref()?;
        let blue = self.custom_blue(t);
        let air = matches!(t, TargetRef::Unit(id) if self.custom_unit_is_air(id));
        let unit = matches!(t, TargetRef::Unit(_)) && !air;
        let at = match t {
            TargetRef::Unit(id) if air => self.custom_air_position(id, 0, 0),
            _ => self.custom_target_position(t),
        };
        let near = |x: i32, y: i32, r: i32| at.is_some_and(|p| approx(p.0 - x, p.1 - y) < r);
        let covers = |w: &stealth_mission::custom::Waypoint| match w.action {
            Action::Attack(a) => a == t,
            Action::ArmedRecon { radius_km, .. } | Action::Sead { radius_km, .. } => {
                unit && near(w.x, w.y, radius_km as i32 * 64)
            }
            Action::Cap { radius_km, .. } => air && near(w.x, w.y, radius_km as i32 * 64),
            _ => false,
        };
        let mut left = None;
        for a in &run.air {
            let u = &run.setup.units[a.unit];
            let Some(last) = u.route.iter().rposition(covers).filter(|_| u.blue != blue) else {
                continue;
            };
            let over = a.destroyed
                || a.phase == Phase::Done
                || !u.looped && (a.phase == Phase::Landing || a.next > last);
            left = Some(left.unwrap_or(false) || !over);
        }
        for g in &run.ground {
            let u = &run.setup.units[g.unit];
            let SetupKind::Ground { ref kind, .. } = u.kind else { continue };
            let comes = near(u.x, u.y, ARMOUR_NEAR)
                || u.route.last().is_some_and(|w| near(w.x, w.y, ARMOUR_NEAR));
            if air || u.blue == blue || !comes || !ground_kind(kind).is_some_and(|k| k.armour()) {
                continue;
            }
            let over = g.placed && g.units.iter().all(|&k| self.units[k as usize].destroyed);
            left = Some(left.unwrap_or(false) || !over);
        }
        left
    }

    /// The enemy's armour stands in the defended place `t` with none of its own side's there.
    fn overrun(&self, t: TargetRef) -> bool {
        let TargetRef::Object(_) = t else { return false };
        let Some((x, y)) = self.custom_target_position(t) else { return false };
        let blue = self.custom_blue(t);
        let there = |side: bool| {
            self.units.iter().enumerate().any(|(k, u)| {
                !u.destroyed
                    && u.kind.armour()
                    && self.aaa_blue(k) == side
                    && approx(u.x - x, u.y - y) < OVERRUN
            })
        };
        there(!blue) && !there(blue)
    }

    /// One second of the targets to defend.
    fn custom_defence(&mut self) {
        let Some(run) = self.custom.as_ref() else { return };
        let (t, list, mut defence) = (run.t, run.setup.defend.clone(), run.defence.clone());
        defence.resize(list.len(), DefendRun::default());
        for (d, r) in list.iter().zip(&mut defence).filter(|(_, r)| r.state == Defence::Open) {
            let there = match d.target {
                TargetRef::Unit(id) => run_delay(self.custom.as_deref(), id),
                TargetRef::Object(_) => 0.0,
            };
            r.overrun = if self.overrun(d.target) { r.overrun + 1 } else { 0 };
            if self.custom_lost(d.target) || r.overrun >= OVERRUN_S {
                r.state = Defence::Lost;
                continue;
            }
            r.clear = if self.attackers_left(d.target) == Some(false) { r.clear + 1 } else { 0 };
            let left = there + d.minutes as f64 * 60.0 - t;
            if left <= 0.0 || r.clear >= CLEAR_S || self.custom_landed(d.target) {
                r.state = Defence::Held;
                self.msg(text!("sim-defend-held"));
                continue;
            }
            // The time to go, every five minutes and for the last one.
            let secs = left.ceil() as i64;
            if t > there + 5.0 && secs % 60 == 0 && (secs % 300 == 0 || secs == 60) {
                self.msg(text!("sim-defend-left", count = secs / 60));
            }
        }
        if let Some(run) = self.custom.as_mut() {
            run.defence = defence;
        }
    }

    /// The player's targets done once everything of them is destroyed, those to defend once
    /// they are safe; failed once one of them is lost or got away.
    fn custom_targets(&mut self) {
        let boarded = self.custom_pickup();
        if self.frame % self.fs.max(1) == 0 {
            self.custom_defence();
        }
        for k in 0..2 {
            let Some(run) = self.custom.as_ref() else { return };
            let list = if k == 0 { &run.setup.primary } else { &run.setup.secondary };
            if run.done[k] || run.failed[k] || list.is_empty() {
                continue;
            }
            let defence = |t: TargetRef| {
                let n = run.setup.defend.iter().position(|d| d.target == t)?;
                run.defence.get(n).map(|r| r.state)
            };
            let done = list.iter().all(|&t| match defence(t) {
                Some(s) => s == Defence::Held,
                None => self.custom_down(t),
            });
            let failed = list.iter().any(|&t| match defence(t) {
                Some(s) => s == Defence::Lost,
                None => self.custom_landed(t),
            });
            let Some(r) = self.custom.as_mut() else { return };
            if done {
                r.done[k] = true;
                self.mark_target_reached(k);
            } else if failed {
                r.failed[k] = true;
                self.msg(if k == 0 {
                    text!("sim-primary-failed")
                } else {
                    text!("sim-secondary-failed")
                });
            }
        }
        // Nothing to do but fetch the soldiers: the last one aboard ends the mission.
        if boarded
            && self.custom.as_ref().is_some_and(|r| {
                r.setup.only_pickups() && r.done[0] && (r.done[1] || r.setup.secondary.is_empty())
            })
        {
            self.finalize(0);
        }
    }

    /// A helicopter standing within 40 m of a waiting soldier for 10 s takes him aboard. True
    /// when one boards.
    fn custom_pickup(&mut self) -> bool {
        let Some(run) = self.custom.as_mut() else { return false };
        let (x, y) = (self.pl.p.wx as f64, 0x100000 as f64 - self.pl.p.wy as f64);
        let standing =
            self.pl.helicopter && self.pl.on_ground && self.pl.p.knots <= 1 && self.pl.eject == 0;
        let near = run
            .setup
            .soldiers()
            .filter(|u| standing && !run.boarded.contains(&u.id))
            .map(|u| {
                let (dx, dy) = (x - u.x as f64 * 32.0, y - u.y as f64 * 32.0);
                ((dx * M_PER_WU).hypot(dy * M_PER_WU), u.id)
            })
            .filter(|&(d, _)| d <= 40.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, id)) = near else {
            run.boarding = 0.0;
            return false;
        };
        run.boarding += 1.0 / self.fs.max(1) as f64;
        if run.boarding + 1e-9 < 10.0 {
            return false;
        }
        run.boarding = 0.0;
        run.boarded.push(id);
        self.msg(text!("sim-rescued"));
        true
    }

    /// A custom mission's run (its units' state), None in other missions.
    pub fn custom_run(&self) -> Option<&CustomRun> {
        self.custom.as_deref()
    }
}

/// Seconds into the mission unit `id` appears.
fn run_delay(run: Option<&CustomRun>, id: u32) -> f64 {
    run.and_then(|r| r.setup.units.iter().find(|u| u.id == id)).map_or(0.0, |u| u.delay_s as f64)
}
