//! Air traffic control: a military tower, approach and GCA controller at the friendly
//! airfields, on the cockpit's notices panel with a radio click. Fully automatic: the pilot's
//! own calls go out by themselves when the aircraft gets there.
//!
//! - Departure: started on the apron, ground control clears the taxi to the runway into the
//!   wind; "ready for departure" on the runway, the tower clears the takeoff (or lines the
//!   aircraft up while traffic is on final), departure control lets it go on its way.
//! - Recovery, VFR: inbound, "report initial", initial, the break, base with the gear down,
//!   cleared to land (or told to go around with the gear up or traffic on the runway).
//! - Recovery, IFR (low cloud or poor visibility at the field): vectors to an 8-mile final and
//!   a GCA talkdown, course and glidepath every few seconds, down to decision height.
//! - Helicopters: straight in to the helipad.
//! - A closed (bombed) or lost field: a diversion to the nearest open one, the landing
//!   waypoint moved there.
//!
//! The AI aircraft don't listen: the controller only works the player around them. The words
//! are `radio_text`'s: read in the player's language, said in English.

use std::collections::VecDeque;

use bevy::math::DVec2;
use bevy::prelude::*;
use stealth_i18n::{Text, text};
use stealth_sim::types::{fflags, oflags};

use crate::flight::{Aircraft, Player};
use crate::radio_text::{clauses, english};
use crate::settings::AppState;
use crate::world::{WU, WorldPos};

pub struct AtcPlugin;

impl Plugin for AtcPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AtcState>()
            .add_systems(OnEnter(AppState::Flight), |mut s: ResMut<AtcState>| {
                *s = AtcState::default();
            })
            .add_systems(Update, control.run_if(in_state(AppState::Flight)));
    }
}

/// Metres in a nautical mile ("miles" on the radio).
const NM: f64 = 1852.0;
/// Seconds before a call made by the pilot and before the controller's answer.
const PILOT_DELAY: f32 = 0.4;
const REPLY_DELAY: f32 = 1.8;
/// The recovery starts this close to the field (metres), closing on it.
const RECOVERY_RANGE: f64 = 40_000.0;
/// Radar service ends beyond this range from the field during an approach (metres).
const SERVICE_RANGE: f64 = 50_000.0;
/// How far from every field an aircraft must have been before it is "coming home" (metres):
/// a jet, a helicopter.
const AWAY_JET: f64 = 12_000.0;
const AWAY_HELI: f64 = 4_000.0;
/// The planned landing field is the one this close to the landing waypoint (metres).
const LANDING_FIELD: f64 = 5_000.0;
/// The initial point's distance out on the runway's centreline (metres).
const INITIAL: f64 = 5_500.0;
/// The GCA's final approach starts this far out (metres).
const GCA_FINAL: f64 = 16_000.0;
/// On the runway, lined up (metres off the centreline, degrees off its heading): at the start
/// (a lined-up start, else the apron), and taxiing out.
const START_OFF: (f64, f64) = (60.0, 30.0);
const LINED_UP: (f64, f64) = (25.0, 15.0);
/// Glide path, degrees.
const GLIDE: f64 = crate::scenery::GLIDE_PATH_DEG;
/// Altitude the GCA descends the aircraft to before the final (ft).
const GCA_ALT: f32 = 2000.0;

/// One end of a runway, as seen from the aircraft landing on it: the touchdown aim point and
/// the unit direction from it out along the approach (ground metres, x east, y north).
#[derive(Debug, Clone, Copy)]
pub struct RunwayEnd {
    pub aim: DVec2,
    pub toward: DVec2,
}

impl RunwayEnd {
    /// Distance out along the approach and offset from the centreline (positive: right of it,
    /// seen from the approach), metres.
    fn along_lateral(&self, p: DVec2) -> (f64, f64) {
        let rel = p - self.aim;
        (rel.dot(self.toward), rel.dot(self.toward.perp()))
    }

    /// The landing heading, degrees.
    fn heading(&self) -> f64 {
        heading_of(-self.toward)
    }

    /// The runway's number, 1..36.
    fn number(&self) -> u32 {
        ((self.heading() / 10.0).round() as u32 + 35) % 36 + 1
    }

    fn name(&self) -> String {
        format!("{:02}", self.number())
    }
}

/// A friendly airfield or carrier.
#[derive(Debug, Clone)]
pub struct Base {
    /// World object index.
    pub id: usize,
    pub name: String,
    pub pos: DVec2,
    /// Not bombed shut.
    pub open: bool,
    pub carrier: bool,
    pub ends: Vec<RunwayEnd>,
}

/// Another aircraft near the fields.
#[derive(Debug, Clone, Copy)]
pub struct Traffic {
    pub pos: DVec2,
    pub alt_ft: f32,
    pub on_ground: bool,
}

/// What the controller sees of the player's aircraft and the world this frame.
pub struct AtcInput<'a> {
    pub dt: f32,
    /// Ground metres (x east, y north), altitude (ft, and metres above the field level) and
    /// height above the ground (ft).
    pub pos: DVec2,
    pub alt_ft: f32,
    pub alt_m: f64,
    pub agl_ft: f32,
    pub knots: f32,
    /// Degrees from north.
    pub heading: f64,
    pub gear_down: bool,
    pub on_ground: bool,
    pub has_flown: bool,
    pub helicopter: bool,
    /// Instrument conditions at the fields (low cloud, poor visibility).
    pub ifr: bool,
    /// The surface wind: degrees it blows from, mean and gust speeds (knots).
    pub wind: (f64, f64, f64),
    /// Visibility (km) and the lowest cloud base covering half the sky or more (ft).
    pub vis_km: i32,
    pub ceiling_ft: Option<i32>,
    /// The landing waypoint is the one steered to.
    pub homeward: bool,
    /// Where the landing waypoint is (None without a route): only its field's approach calls
    /// the pilot up by itself.
    pub landing: Option<DVec2>,
    /// The radio is still saying the last call (the spoken ATC): the next waits.
    pub hold: bool,
    pub bases: &'a [Base],
    pub traffic: &'a [Traffic],
}

/// A radio call: who says it, what (`radio_text`), and whether it is the player's own.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub from: Text,
    pub text: Text,
    pub own: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Phase {
    /// The first frames: on the runway, or already in the air.
    #[default]
    Start,
    /// Started on the apron: taxiing out to the runway.
    Taxi,
    /// Lined up, waiting for traffic on final.
    Holding,
    /// Cleared, climbing out.
    Departing,
    /// Away from the fields (nothing said).
    Enroute,
    /// VFR: heading for the initial point.
    ToInitial,
    /// VFR: the break and the downwind, until the aircraft is on final.
    Pattern,
    /// IFR: vectors to the GCA's final.
    Vectors,
    /// IFR: the talkdown.
    Talkdown,
    /// On final (cleared or waiting for the runway), until touchdown.
    Final,
    /// Down: nothing more to say.
    Landed,
}

/// The controller's state.
#[derive(Debug, Default)]
pub struct Atc {
    callsign: String,
    /// The surface wind the tower reads out (`AtcInput::wind`).
    wind: (f64, f64, f64),
    phase: Phase,
    /// Countdown (s) of the phase's next action.
    wait: f32,
    /// The field being worked and the runway end in use.
    base: Option<usize>,
    end: Option<RunwayEnd>,
    /// Calls waiting to go out, each with its delay after the one before.
    queue: VecDeque<(f32, Call)>,
    /// Has been far from every field (the next approach is a recovery).
    away: bool,
    /// Seconds the range to the nearest field has been shrinking, and that range.
    closing: f32,
    last_range: f64,
    /// Fields announced closed (not chosen again).
    closed: Vec<usize>,
    /// The landing clearance was given, a gear warning was given.
    cleared: bool,
    gear_warned: bool,
    /// GCA: the last heading given, the miles last read out, the descent given, the talkdown's
    /// next call.
    last_heading: Option<i32>,
    last_miles: i32,
    descent_given: bool,
    /// The aircraft came straight in (no initial).
    straight_in: bool,
    /// A diversion to this field: the landing waypoint moves there.
    pub divert: Option<usize>,
    /// The pilot's request from the radio menu, answered next frame.
    request: Option<AtcRequest>,
    /// The field the pilot asked for vectors to (or was diverted to): the recovery goes there
    /// rather than to the landing waypoint's.
    field: Option<usize>,
}

/// A call to the controllers on the radio menu (`radio_menu.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtcRequest {
    /// Vectors to the nearest field, or the recovery at once when close.
    Approach,
    /// The tower's weather: wind, visibility, ceiling.
    Weather,
}

impl AtcRequest {
    pub const ALL: [AtcRequest; 2] = [AtcRequest::Approach, AtcRequest::Weather];

    /// Its message id (hud.ftl): the menu's line.
    pub fn id(self) -> &'static str {
        match self {
            AtcRequest::Approach => "radio-atc-approach",
            AtcRequest::Weather => "radio-atc-weather",
        }
    }
}

impl Atc {
    pub fn new(callsign: String) -> Self {
        Self { callsign, wait: 2.0, ..default() }
    }

    fn say(&mut self, from: Text, text: Text, own: bool) {
        let delay = if own { PILOT_DELAY } else { REPLY_DELAY };
        self.queue.push_back((delay, Call { from, text, own }));
    }

    /// The tower's wind check: "wind 270 at 15" (gusting when the gusts are strong).
    fn wind_check(&self) -> Text {
        let (from, kt, gust) = self.wind;
        let kt = kt.round() as i32;
        if kt < 3 {
            return Text::new("atc-wind-calm");
        }
        let dir = ((from / 10.0).round() as i32 * 10).rem_euclid(360);
        let dir = if dir == 0 { 360 } else { dir };
        let gust = gust.round() as i32;
        let dir = format!("{dir:03}");
        if gust >= kt + 5 {
            text!("atc-wind-gusting", from = dir, knots = kt, gust = gust)
        } else {
            text!("atc-wind", from = dir, knots = kt)
        }
    }

    fn pilot(&mut self, text: Text) {
        let cs = Text::raw(&self.callsign);
        self.say(cs, text, true);
    }

    /// One frame: the calls going out now.
    pub fn step(&mut self, i: &AtcInput) -> Vec<Call> {
        self.wait -= i.dt;
        self.wind = i.wind;
        self.control(i);
        let mut out = Vec::new();
        if i.hold {
            return out;
        }
        let mut dt = i.dt;
        while let Some((delay, _)) = self.queue.front_mut() {
            *delay -= dt;
            if *delay > 0.0 {
                break;
            }
            dt = -*delay;
            out.push(self.queue.pop_front().unwrap().1);
        }
        out
    }

    /// A call is still waiting or being said.
    fn radio_busy(&self, i: &AtcInput) -> bool {
        i.hold || !self.queue.is_empty()
    }

    fn base<'a>(&self, i: &AtcInput<'a>) -> Option<&'a Base> {
        self.base.and_then(|id| i.bases.iter().find(|b| b.id == id))
    }

    /// The nearest airfield still taking aircraft (not a carrier, not announced closed), and
    /// whether a carrier is nearer (its own deck crew handles that).
    fn nearest<'a>(&self, i: &AtcInput<'a>) -> Option<&'a Base> {
        let d = |b: &&Base| b.pos.distance(i.pos);
        let field = i
            .bases
            .iter()
            .filter(|b| !b.carrier && !self.closed.contains(&b.id))
            .min_by(|a, b| d(a).total_cmp(&d(b)))?;
        let carrier = i.bases.iter().filter(|b| b.carrier).map(|b| d(&b)).fold(f64::MAX, f64::min);
        (carrier > d(&field)).then_some(field)
    }

    /// The field the recovery goes to by itself: the one asked for, else the landing waypoint's
    /// (none when that is a carrier, or no field), else without a route the nearest.
    fn destination<'a>(&self, i: &AtcInput<'a>) -> Option<&'a Base> {
        let taking = |b: &&Base| !b.carrier && !self.closed.contains(&b.id);
        if let Some(b) = self.field.and_then(|id| i.bases.iter().find(|b| b.id == id)) {
            return Some(b).filter(taking);
        }
        let Some(land) = i.landing else { return self.nearest(i) };
        let d = |b: &&Base| b.pos.distance(land);
        i.bases
            .iter()
            .filter(|b| !self.closed.contains(&b.id) && d(b) < LANDING_FIELD)
            .min_by(|a, b| d(a).total_cmp(&d(b)))
            .filter(taking)
    }

    fn control(&mut self, i: &AtcInput) {
        if let Some(r) = self.request.take() {
            self.answer(r, i);
        }
        match self.phase {
            Phase::Start => self.start(i),
            Phase::Taxi => self.taxi(i),
            Phase::Holding => self.holding(i),
            Phase::Departing => self.departing(i),
            Phase::Enroute => self.enroute(i),
            Phase::ToInitial => self.toward_initial(i),
            Phase::Pattern => self.pattern(i),
            Phase::Vectors => self.vectors(i),
            Phase::Talkdown => self.talkdown(i),
            Phase::Final => self.final_approach(i),
            // Off again after rearming: a new departure (unannounced) and recovery.
            Phase::Landed if !i.on_ground && i.agl_ft > 200.0 => {
                self.base = None;
                self.field = None;
                self.phase = Phase::Enroute;
            }
            Phase::Landed => {}
        }
    }

    /// The pilot's request: the field being worked, else the nearest (a carrier when nearer).
    fn answer(&mut self, r: AtcRequest, i: &AtcInput) {
        let cs = self.callsign.clone();
        let d = |b: &&Base| b.pos.distance(i.pos);
        let working = !matches!(self.phase, Phase::Start | Phase::Enroute | Phase::Landed);
        let b = self
            .base(i)
            .filter(|_| working)
            .or_else(|| self.nearest(i))
            .or_else(|| i.bases.iter().min_by(|a, b| d(a).total_cmp(&d(b))));
        let Some(b) = b else {
            // No friendly field: nobody answers.
            self.pilot(text!("atc-radio-check", callsign = cs));
            return;
        };
        let rel = i.pos - b.pos;
        match r {
            AtcRequest::Weather => {
                let tower = station("atc-station-tower", b);
                self.pilot(text!("atc-request-weather", station = tower.clone(), callsign = &cs));
                let visibility = if i.vis_km >= 10 {
                    Text::new("atc-visibility-good")
                } else {
                    text!("atc-visibility", km = i.vis_km.max(1))
                };
                let sky = match i.ceiling_ft {
                    Some(c) => text!("atc-ceiling", feet = (c.max(100) + 50) / 100 * 100),
                    None => Text::new("atc-sky-clear"),
                };
                let rules = Text::new(if i.ifr { "atc-field-ifr" } else { "atc-field-vfr" });
                let text = text!(
                    "atc-weather",
                    callsign = cs,
                    wind = self.wind_check(),
                    visibility = visibility,
                    sky = sky,
                    rules = rules,
                );
                self.say(tower, text, false);
            }
            AtcRequest::Approach if i.on_ground => {
                let tower = station("atc-station-tower", b);
                self.pilot(text!("atc-request-approach", station = tower.clone(), callsign = &cs));
                self.say(tower, text!("atc-on-ground", callsign = cs), false);
            }
            AtcRequest::Approach if working => {
                let approach = station("atc-station-approach", b);
                self.pilot(text!(
                    "atc-request-approach",
                    station = approach.clone(),
                    callsign = &cs
                ));
                self.say(approach, text!("atc-radar-contact", callsign = cs), false);
            }
            AtcRequest::Approach if !b.carrier && rel.length() < RECOVERY_RANGE * 1.5 => {
                // Close: the recovery starts now.
                self.inbound(i, b);
            }
            AtcRequest::Approach => {
                let approach = station("atc-station-approach", b);
                self.pilot(text!(
                    "atc-request-vectors",
                    station = approach.clone(),
                    callsign = &cs
                ));
                let to = b.pos - i.pos;
                let text = text!(
                    "atc-vectors",
                    callsign = cs,
                    miles = miles(rel.length()),
                    direction = Text::new(compass(rel)),
                    base = b.name.as_str(),
                    heading = heading_text(heading_of(to)),
                    report = miles(RECOVERY_RANGE),
                );
                self.say(approach, text, false);
                // On the way: the recovery starts once there.
                self.away = true;
                self.field = Some(b.id);
                if self.phase == Phase::Start {
                    self.phase = Phase::Enroute;
                }
            }
        }
    }

    fn start(&mut self, i: &AtcInput) {
        if !i.on_ground || i.has_flown {
            // Started in the air: on the way home.
            self.away = true;
            self.phase = Phase::Enroute;
            return;
        }
        let Some(b) = self.nearest(i).filter(|b| b.pos.distance(i.pos) < 3000.0) else {
            self.phase = Phase::Enroute;
            return;
        };
        if self.wait > 0.0 {
            return;
        }
        self.base = Some(b.id);
        // Off the runway (on the apron): taxi out to the one into the wind first.
        if !i.helicopter && !b.ends.is_empty() && !b.ends.iter().any(|e| lined_up(e, i, START_OFF)) {
            let (from, kt, _) = self.wind;
            let calm = kt < 3.0;
            self.end = b
                .ends
                .iter()
                .min_by(|x, y| {
                    let f = |e: &RunwayEnd| {
                        if calm {
                            e.aim.distance(i.pos)
                        } else {
                            angle_diff(e.heading(), from).abs()
                        }
                    };
                    f(x).total_cmp(&f(y))
                })
                .copied();
            let ground = station("atc-station-ground", b);
            let cs = self.callsign.clone();
            self.pilot(text!("atc-ready-taxi", station = ground.clone(), callsign = &cs));
            let rw = self.runway(b);
            let text = text!("atc-taxi", callsign = cs, runway = rw, wind = self.wind_check());
            self.say(ground, text, false);
            self.phase = Phase::Taxi;
            return;
        }
        // The runway lined up on.
        self.end = b
            .ends
            .iter()
            .min_by(|x, y| {
                let f = |e: &RunwayEnd| angle_diff(e.heading(), i.heading).abs();
                f(x).total_cmp(&f(y))
            })
            .copied();
        self.ready_for_departure(i, b);
    }

    /// Taxiing out: lined up on one of the field's runways, ready for departure.
    fn taxi(&mut self, i: &AtcInput) {
        let Some(b) = self.base(i) else {
            self.phase = Phase::Enroute;
            return;
        };
        if i.has_flown || !i.on_ground {
            // Off without a clearance (from the taxiway): on its way.
            self.phase = Phase::Departing;
            return;
        }
        if self.radio_busy(i) {
            return;
        }
        if let Some(e) = b.ends.iter().find(|e| lined_up(e, i, LINED_UP)) {
            self.end = Some(*e);
            self.ready_for_departure(i, b);
        }
    }

    /// On the runway: the pilot's "ready for departure", the tower's clearance (or "line up
    /// and wait" with traffic on final).
    fn ready_for_departure(&mut self, i: &AtcInput, b: &Base) {
        let tower = station("atc-station-tower", b);
        let cs = self.callsign.clone();
        if i.helicopter {
            self.pilot(text!("atc-ready-pad", station = tower.clone(), callsign = cs));
        } else {
            let rw = self.runway(b);
            self.pilot(text!(
                "atc-ready-runway",
                station = tower.clone(),
                callsign = cs,
                runway = rw
            ));
        }
        if !i.helicopter && traffic_on_final(b, i.traffic) {
            let rw = self.runway(b);
            let cs = self.callsign.clone();
            self.say(tower, text!("atc-line-up", callsign = cs, runway = rw), false);
            self.phase = Phase::Holding;
            self.wait = 1.0;
        } else {
            self.takeoff_clearance(b, i.helicopter);
        }
    }

    fn takeoff_clearance(&mut self, b: &Base, helicopter: bool) {
        let cs = self.callsign.clone();
        let wind = self.wind_check();
        let text = if helicopter {
            text!("atc-takeoff-pad", callsign = cs, wind = wind)
        } else {
            text!("atc-takeoff", callsign = cs, wind = wind, runway = self.runway(b))
        };
        self.say(station("atc-station-tower", b), text, false);
        self.phase = Phase::Departing;
    }

    fn holding(&mut self, i: &AtcInput) {
        let Some(b) = self.base(i) else {
            self.phase = Phase::Enroute;
            return;
        };
        if i.has_flown {
            self.phase = Phase::Departing;
        } else if self.wait <= 0.0 {
            self.wait = 1.0;
            if !traffic_on_final(b, i.traffic) {
                self.takeoff_clearance(b, false);
            }
        }
    }

    fn departing(&mut self, i: &AtcInput) {
        let Some(b) = self.base(i) else {
            self.phase = Phase::Enroute;
            return;
        };
        let range = b.pos.distance(i.pos);
        if i.on_ground || (i.agl_ft < 2000.0 && range < 5000.0) {
            return;
        }
        let cs = self.callsign.clone();
        if i.helicopter {
            let text = text!("atc-frequency-change", callsign = cs);
            self.say(station("atc-station-tower", b), text, false);
        } else {
            let text = text!("atc-departed", callsign = cs);
            self.say(station("atc-station-departure", b), text, false);
        }
        self.base = None;
        self.phase = Phase::Enroute;
    }

    fn enroute(&mut self, i: &AtcInput) {
        let away = if i.helicopter { AWAY_HELI } else { AWAY_JET };
        if self.nearest(i).is_some_and(|b| b.pos.distance(i.pos) > away) {
            self.away = true;
        }
        // Only the planned field (or the one asked for) calls: passing another says nothing.
        let Some(b) = self.destination(i) else {
            self.closing = 0.0;
            return;
        };
        let range = b.pos.distance(i.pos);
        if range < self.last_range - 1.0 {
            self.closing += i.dt;
        } else if range > self.last_range + 1.0 {
            self.closing = 0.0;
        }
        self.last_range = range;
        let homeward = self.away || i.homeward;
        if !homeward || i.on_ground || !i.has_flown || range > RECOVERY_RANGE || self.closing < 4.0
        {
            return;
        }
        self.inbound(i, b);
    }

    /// The call inbound to `b`, and the controller's plan for the approach.
    fn inbound(&mut self, i: &AtcInput, b: &Base) {
        let cs = self.callsign.clone();
        let rel = i.pos - b.pos;
        let (range, dir) = (miles(rel.length()), Text::new(compass(rel)));
        let approach = station("atc-station-approach", b);
        let (called, id) = if i.helicopter {
            (station("atc-station-tower", b), "atc-inbound-land")
        } else {
            (approach.clone(), "atc-inbound")
        };
        self.pilot(text!(
            id,
            station = called,
            callsign = &cs,
            miles = range,
            direction = dir.clone()
        ));
        self.away = false;
        self.closing = 0.0;
        self.field = None;
        if !b.open {
            self.closed.push(b.id);
            match self.nearest(i) {
                Some(d) => {
                    let to = d.pos - i.pos;
                    let text = text!(
                        "atc-closed-divert",
                        callsign = cs,
                        base = b.name.as_str(),
                        divert = d.name.as_str(),
                        heading = heading_text(heading_of(to)),
                        miles = miles(to.length()),
                    );
                    self.say(approach, text, false);
                    self.divert = Some(d.id);
                    self.field = Some(d.id);
                    // On the way to the new field: the next approach there is a recovery.
                    self.away = true;
                }
                None => {
                    let text = text!("atc-closed-no-divert", callsign = cs, base = b.name.as_str());
                    self.say(approach, text, false);
                }
            }
            self.phase = Phase::Enroute;
            return;
        }
        self.base = Some(b.id);
        self.cleared = false;
        self.gear_warned = false;
        self.straight_in = false;
        // The runway end into the wind; in a light wind the one facing the aircraft.
        let (from, kt, _) = i.wind;
        let upwind = DVec2::new(from.to_radians().sin(), from.to_radians().cos());
        self.end = b
            .ends
            .iter()
            .max_by(|x, y| {
                let f = |e: &RunwayEnd| {
                    if kt > 5.0 {
                        // Landing along -toward, into where the wind comes from.
                        -e.toward.dot(upwind)
                    } else {
                        (i.pos - e.aim).normalize_or_zero().dot(e.toward)
                    }
                };
                f(x).total_cmp(&f(y))
            })
            .copied();
        let rw = self.runway(b);
        if i.helicopter {
            let text = text!("atc-cleared-helipad", callsign = cs);
            self.say(station("atc-station-tower", b), text, false);
            self.cleared = true;
            self.phase = Phase::Final;
        } else if i.ifr {
            let Some(e) = self.end else { return };
            let h = self.vector_heading(i, &e);
            let expect = text!(
                "atc-expect-gca",
                callsign = cs,
                miles = range,
                direction = dir,
                runway = rw,
                heading = heading_text(h),
            );
            self.descent_given = i.alt_ft > GCA_ALT + 500.0;
            let descend = self.descent_given.then(|| Text::new("atc-descend"));
            self.say(approach, clauses([expect].into_iter().chain(descend)), false);
            self.last_heading = Some(round5(h));
            self.wait = 8.0;
            self.phase = Phase::Vectors;
        } else {
            let text = text!(
                "atc-expect-overhead",
                callsign = cs,
                miles = range,
                direction = dir,
                runway = rw,
            );
            self.say(approach, text, false);
            self.phase = Phase::ToInitial;
        }
    }

    fn runway(&self, b: &Base) -> String {
        self.runway_end(b).map_or_else(|| "36".to_string(), |e| e.name())
    }

    /// The runway end in use: the field's own (its runways come in with the scenery, in no
    /// fixed order), else the one chosen.
    fn runway_end(&self, b: &Base) -> Option<RunwayEnd> {
        let chosen = self.end?;
        b.ends
            .iter()
            .find(|e| e.toward.dot(chosen.toward) > 0.99 && e.aim.distance(chosen.aim) < 3000.0)
            .copied()
            .or(Some(chosen))
    }

    /// The field being approached, else back to en route (radar service ended, or the field
    /// is gone).
    fn approach_field<'a>(&mut self, i: &AtcInput<'a>) -> Option<(&'a Base, RunwayEnd)> {
        let b = self.base(i);
        let lost = b.is_none_or(|b| !b.open);
        let far = b.is_some_and(|b| b.pos.distance(i.pos) > SERVICE_RANGE);
        if lost || far {
            if far {
                let approach = station("atc-station-approach", b.unwrap());
                let cs = self.callsign.clone();
                self.say(approach, text!("atc-service-terminated", callsign = cs), false);
            }
            self.base = None;
            self.away = true;
            self.closing = 0.0;
            self.phase = Phase::Enroute;
            return None;
        }
        let b = b.unwrap();
        Some((b, self.runway_end(b)?))
    }

    fn toward_initial(&mut self, i: &AtcInput) {
        let Some((b, e)) = self.approach_field(i) else { return };
        let (along, lateral) = e.along_lateral(i.pos);
        let tower = station("atc-station-tower", b);
        let cs = self.callsign.clone();
        if on_final(&e, i) {
            if i.gear_down {
                self.straight_in = true;
                self.pilot(text!(
                    "atc-straight-in",
                    station = tower,
                    callsign = cs,
                    miles = miles(along).max(1),
                ));
                self.landing_clearance(i, b, &e);
                self.phase = Phase::Final;
            } else {
                self.gear_check(i, b, &e, along);
            }
            return;
        }
        let aligned = angle_diff(i.heading, e.heading()).abs() < 45.0;
        if (INITIAL * 0.5..INITIAL * 1.6).contains(&along) && lateral.abs() < 1500.0 && aligned {
            let rw = e.name();
            self.pilot(text!("atc-initial", station = tower.clone(), callsign = &cs, runway = &rw));
            let id =
                if traffic_in_pattern(b, i.traffic) { "atc-break-number-two" } else { "atc-break" };
            self.say(tower, text!(id, callsign = cs, runway = rw), false);
            self.phase = Phase::Pattern;
        }
    }

    fn pattern(&mut self, i: &AtcInput) {
        let Some((b, e)) = self.approach_field(i) else { return };
        let (along, _) = e.along_lateral(i.pos);
        if on_final(&e, i) {
            if i.gear_down {
                let cs = self.callsign.clone();
                self.pilot(text!("atc-base", callsign = cs));
                self.landing_clearance(i, b, &e);
                self.phase = Phase::Final;
            } else {
                self.gear_check(i, b, &e, along);
            }
        }
    }

    /// On final with the gear up: a warning, then a go-around.
    fn gear_check(&mut self, i: &AtcInput, b: &Base, e: &RunwayEnd, along: f64) {
        let cs = self.callsign.clone();
        let tower = station("atc-station-tower", b);
        if along < 1500.0 {
            self.say(tower, text!("atc-go-around-gear", callsign = cs), false);
            self.go_around(i, b, e);
        } else if along < 3500.0 && !self.gear_warned {
            self.gear_warned = true;
            self.say(tower, text!("atc-check-gear", callsign = cs), false);
        }
    }

    /// Back into the pattern (VFR) or to the vectors (IFR).
    fn go_around(&mut self, i: &AtcInput, b: &Base, e: &RunwayEnd) {
        self.cleared = false;
        self.gear_warned = false;
        let cs = self.callsign.clone();
        if i.ifr {
            let text = text!("atc-missed-approach", callsign = cs);
            self.say(station("atc-station-approach", b), text, false);
            self.last_heading = Some(round5(e.heading()));
            self.descent_given = true;
            self.wait = 20.0;
            self.phase = Phase::Vectors;
        } else {
            let text = text!("atc-re-enter", callsign = cs);
            self.say(station("atc-station-tower", b), text, false);
            self.phase = Phase::ToInitial;
        }
    }

    /// Cleared to land, or told to continue while the runway is not free.
    fn landing_clearance(&mut self, i: &AtcInput, b: &Base, e: &RunwayEnd) {
        let cs = self.callsign.clone();
        let tower = station("atc-station-tower", b);
        let (along, _) = e.along_lateral(i.pos);
        if runway_busy(b, e, along, i.traffic) {
            self.say(tower, text!("atc-continue", callsign = cs), false);
            self.cleared = false;
        } else {
            let w = self.wind_check();
            let text = text!("atc-cleared-land", callsign = cs, wind = w, runway = e.name());
            self.say(tower, text, false);
            self.cleared = true;
        }
        self.wait = 1.0;
    }

    fn final_approach(&mut self, i: &AtcInput) {
        let Some(b) = self.base(i) else {
            self.phase = Phase::Enroute;
            return;
        };
        let cs = self.callsign.clone();
        let tower = station("atc-station-tower", b);
        if i.helicopter {
            if i.on_ground && i.knots < 5.0 {
                self.say(tower, text!("atc-welcome", callsign = cs), false);
                self.phase = Phase::Landed;
            }
            return;
        }
        let Some(e) = self.runway_end(b) else { return };
        let (along, lateral) = e.along_lateral(i.pos);
        if i.on_ground {
            if i.knots < 60.0 {
                self.say(tower, text!("atc-welcome-taxi", callsign = cs), false);
                self.phase = Phase::Landed;
            }
            return;
        }
        // Past the runway's far end in the air, or well off the approach: a go-around.
        if along < -1800.0
            || lateral.abs() > 2500.0
            || angle_diff(i.heading, e.heading()).abs() > 90.0
        {
            self.go_around(i, b, &e);
            return;
        }
        if !self.cleared && self.wait <= 0.0 {
            self.wait = 1.0;
            if !runway_busy(b, &e, along, i.traffic) {
                let w = self.wind_check();
                let text = text!("atc-cleared-land", callsign = cs, wind = w, runway = e.name());
                self.say(tower, text, false);
                self.cleared = true;
            } else if along < 800.0 {
                self.say(tower, text!("atc-go-around-traffic", callsign = cs), false);
                self.go_around(i, b, &e);
            }
        }
    }

    /// GCA: the heading towards the final approach course.
    fn vector_heading(&self, i: &AtcInput, e: &RunwayEnd) -> f64 {
        let (along, lateral) = e.along_lateral(i.pos);
        let land = e.heading();
        if along < GCA_FINAL * 0.6 || lateral.abs() > along * 0.7 {
            // Not in front of the runway: out to the start of the final, beside it.
            let side = if lateral >= 0.0 { 1.0 } else { -1.0 };
            let gate = e.aim + e.toward * GCA_FINAL + e.toward.perp() * side * 3000.0;
            heading_of(gate - i.pos)
        } else if lateral.abs() > 600.0 {
            // A 30-degree cut to the centreline.
            land - lateral.signum() * 30.0
        } else {
            land
        }
    }

    fn vectors(&mut self, i: &AtcInput) {
        let Some((b, e)) = self.approach_field(i) else { return };
        let approach = station("atc-station-approach", b);
        let gca = station("atc-station-gca", b);
        let cs = self.callsign.clone();
        let (along, lateral) = e.along_lateral(i.pos);
        let established = along > 4000.0
            && lateral.abs() < 600.0
            && angle_diff(i.heading, e.heading()).abs() < 25.0;
        if established {
            let text = text!("atc-established", callsign = cs, miles = miles(along));
            self.say(gca, text, false);
            self.last_miles = miles(along);
            self.wait = 5.0;
            self.phase = Phase::Talkdown;
            return;
        }
        if self.wait > 0.0 || self.radio_busy(i) {
            return;
        }
        let h = self.vector_heading(i, &e);
        let given = round5(h);
        let off = self.last_heading.map_or(180.0, |l| angle_diff(l as f64, h).abs());
        let flying = angle_diff(h, i.heading);
        if off >= 15.0 || flying.abs() > 20.0 {
            let id = if flying > 0.0 { "atc-turn-right" } else { "atc-turn-left" };
            let turn = text!(id, callsign = cs, heading = heading_text(h));
            let descend = (!self.descent_given && i.alt_ft > GCA_ALT + 500.0)
                .then(|| Text::new("atc-descend"));
            self.descent_given |= descend.is_some();
            self.say(approach, clauses([turn].into_iter().chain(descend)), false);
            self.last_heading = Some(given);
            self.wait = 12.0;
        } else {
            self.wait = 2.0;
        }
    }

    fn talkdown(&mut self, i: &AtcInput) {
        let Some((b, e)) = self.approach_field(i) else { return };
        let gca = station("atc-station-gca", b);
        let cs = self.callsign.clone();
        let (along, lateral) = e.along_lateral(i.pos);
        if i.on_ground {
            self.phase = Phase::Final;
            return;
        }
        let loc = lateral.atan2(along.max(1.0)).to_degrees();
        if along < -200.0 || loc.abs() > 10.0 || along > GCA_FINAL * 1.6 {
            self.say(gca, text!("atc-too-far", callsign = cs), false);
            self.go_around(i, b, &e);
            return;
        }
        if along < 1300.0 || i.agl_ft < 250.0 {
            self.say(gca, text!("atc-decision-height", callsign = &cs), false);
            self.pilot(text!("atc-runway-in-sight", callsign = cs));
            self.phase = Phase::Final;
            self.wait = 1.0;
            return;
        }
        // Fresh numbers when the radio is free, not old ones queued behind a long call.
        if self.wait > 0.0 || self.radio_busy(i) {
            return;
        }
        let m = miles(along);
        self.wait = if m <= 2 { 3.5 } else { 5.0 };
        let gs = i.alt_m.max(0.0).atan2(along).to_degrees() - GLIDE;
        if gs < -1.0 && i.agl_ft < 700.0 {
            self.say(gca, text!("atc-too-low", callsign = cs), false);
            return;
        }
        let course = if loc.abs() < 0.5 {
            Text::new("atc-on-course")
        } else {
            let id = match (loc > 0.0, loc.abs() < 1.5) {
                (true, true) => "atc-slightly-right",
                (true, false) => "atc-right",
                (false, true) => "atc-slightly-left",
                (false, false) => "atc-left",
            };
            let h = e.heading() - (loc * 4.0).clamp(-15.0, 15.0);
            text!(id, heading = heading_text(h))
        };
        let path = Text::new(match gs {
            g if g.abs() < 0.3 => "atc-on-glidepath",
            g if g > 1.0 => "atc-well-above",
            g if g > 0.0 => "atc-slightly-above",
            g if g > -1.0 => "atc-slightly-below",
            _ => "atc-below",
        });
        let mut parts = vec![Text::raw(cs)];
        if m != self.last_miles && m >= 1 {
            self.last_miles = m;
            parts.push(text!("atc-miles-touchdown", miles = m));
        }
        parts.extend([course, path]);
        if !i.gear_down && m <= 4 && !self.gear_warned {
            self.gear_warned = true;
            parts.push(Text::new("atc-check-wheels"));
        }
        if m <= 4 && !self.cleared {
            if runway_busy(b, &e, along, i.traffic) {
                parts.push(Text::new("atc-continue-traffic"));
            } else {
                self.cleared = true;
                let wind = self.wind_check();
                parts.push(text!("atc-cleared-runway", wind = wind, runway = e.name()));
            }
        }
        self.say(gca, clauses(parts), false);
    }
}

/// The aircraft is on final for `e`: in front of it, near the centreline, lined up and low.
/// On runway end `e`'s runway (between its far end and a little past its threshold), within
/// `off` (metres off its centreline, degrees off its heading) of lined up for a takeoff on it.
fn lined_up(e: &RunwayEnd, i: &AtcInput, off: (f64, f64)) -> bool {
    let (along, lateral) = e.along_lateral(i.pos);
    lateral.abs() < off.0
        && (-5000.0..400.0).contains(&along)
        && angle_diff(e.heading(), i.heading).abs() < off.1
}

fn on_final(e: &RunwayEnd, i: &AtcInput) -> bool {
    let (along, lateral) = e.along_lateral(i.pos);
    (200.0..4500.0).contains(&along)
        && lateral.abs() < along * 0.25 + 200.0
        && angle_diff(i.heading, e.heading()).abs() < 30.0
        && i.agl_ft < 1500.0
}

/// Traffic in the air on final to any of `b`'s runway ends.
fn traffic_on_final(b: &Base, traffic: &[Traffic]) -> bool {
    traffic.iter().filter(|t| !t.on_ground && t.alt_ft < 2000.0).any(|t| {
        b.ends.iter().any(|e| {
            let (along, lateral) = e.along_lateral(t.pos);
            (-500.0..8000.0).contains(&along) && lateral.abs() < 700.0
        })
    })
}

/// Traffic low over the field (in the circuit).
fn traffic_in_pattern(b: &Base, traffic: &[Traffic]) -> bool {
    traffic.iter().any(|t| !t.on_ground && t.alt_ft < 3000.0 && t.pos.distance(b.pos) < 8000.0)
}

/// Something on the runway of `e`, or on final ahead of an aircraft `along` metres out.
fn runway_busy(b: &Base, e: &RunwayEnd, along: f64, traffic: &[Traffic]) -> bool {
    let _ = b;
    traffic.iter().any(|t| {
        let (a, l) = e.along_lateral(t.pos);
        if t.on_ground {
            (-1800.0..400.0).contains(&a) && l.abs() < 60.0
        } else {
            (-300.0..along - 500.0).contains(&a) && l.abs() < 500.0 && t.alt_ft < 1500.0
        }
    })
}

/// Degrees from north of a ground direction (x east, y north), 0..360.
fn heading_of(v: DVec2) -> f64 {
    v.x.atan2(v.y).to_degrees().rem_euclid(360.0)
}

/// `a - b`, -180..180 degrees.
fn angle_diff(a: f64, b: f64) -> f64 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}

/// A heading rounded to 5 degrees, 5..360.
fn round5(h: f64) -> i32 {
    let r = ((h.rem_euclid(360.0) / 5.0).round() as i32 * 5) % 360;
    if r == 0 { 360 } else { r }
}

fn heading_text(h: f64) -> String {
    format!("{:03}", round5(h))
}

fn miles(m: f64) -> i32 {
    (m / NM).round() as i32
}

/// A field's controller ("atc-station-tower": "Gutersloh Tower").
fn station(id: &str, b: &Base) -> Text {
    text!(id, base = b.name.as_str())
}

/// Compass point of a direction from the field (its message id).
fn compass(v: DVec2) -> &'static str {
    const POINTS: [&str; 8] = [
        "atc-north",
        "atc-northeast",
        "atc-east",
        "atc-southeast",
        "atc-south",
        "atc-southwest",
        "atc-west",
        "atc-northwest",
    ];
    POINTS[((heading_of(v) + 22.5) / 45.0) as usize % 8]
}

/// The flown aircraft's callsign: its type's, then the flight and the position in it ("1-2").
/// In a campaign the host numbers the sorties: players flying the same mission share a
/// flight, each a position of his own.
pub(crate) fn callsign(
    kind: crate::aircraft::AircraftKind,
    (flight, position): (u8, u8),
) -> String {
    use crate::aircraft::AircraftKind as K;
    let name = match kind {
        K::F117 | K::F117Retro => "Nighthawk",
        K::F16 => "Viper",
        K::UH60 => "Hawk",
        K::AH1Z => "Cobra",
        K::Tornado => "Tornado",
        K::A10 => "Hog",
        K::RAH66 => "Comanche",
        K::AV8B => "Harrier",
        K::OH58 => "Kiowa",
        K::CH47 => "Chinook",
        K::F22 => "Raptor",
        K::FA18E => "Rhino",
        K::EA18G => "Growler",
        K::A6 => "Intruder",
        K::F14 => "Tomcat",
        K::F111 => "Aardvark",
        K::F4E => "Phantom",
        K::F15E => "Dude",
        K::F35C => "Lightning",
        K::Rafale => "Rafale",
        K::Typhoon => "Typhoon",
        K::C5 => "Reach",
        K::AC130 => "Spectre",
        K::AH64 => "Apache",
        K::MH60R => "Seahawk",
        K::Humvee => "Mustang",
    };
    format!("{name} {flight}-{position}")
}

/// The controller of this flight (None until the aircraft is there).
#[derive(Resource, Default)]
pub struct AtcState {
    atc: Option<Atc>,
    /// Air traffic control switched off in the options: nothing goes out over its radio.
    off: bool,
    /// The fields and their runways, rebuilt every second, and the countdown to that.
    bases: Vec<Base>,
    refresh: f32,
}

impl AtcState {
    /// Whether there is a controller to talk to: a sortie, and air traffic control on.
    pub fn is_on_air(&self) -> bool {
        self.atc.is_some() && !self.off
    }

    /// The controller whose radio is on: None with no sortie, or air traffic control off.
    fn on_air(&mut self) -> Option<&mut Atc> {
        self.atc.as_mut().filter(|_| !self.off)
    }

    /// Another station's call over the controller's radio (spoken and logged as the
    /// controller's): false with that radio not on air.
    pub fn radio(&mut self, from: &str, text: Text) -> bool {
        let Some(atc) = self.on_air() else { return false };
        atc.say(Text::raw(from), text, false);
        true
    }

    /// The pilot's own call over that radio (to such a station, or back to it): false with
    /// that radio not on air.
    pub fn pilot(&mut self, text: Text) -> bool {
        let Some(atc) = self.on_air() else { return false };
        atc.pilot(text);
        true
    }

    /// The pilot's callsign on the radio.
    pub fn callsign(&self) -> Option<&str> {
        self.atc.as_ref().map(|a| a.callsign.as_str())
    }

    /// A call to the controllers from the radio menu: false with nobody to answer it.
    pub fn request(&mut self, r: AtcRequest) -> bool {
        let Some(atc) = self.on_air() else { return false };
        atc.request = Some(r);
        true
    }
}

/// Sound id of the radio's click (`sounds/radio_click.flac`, optional).
pub const RADIO_CLICK: u8 = 112;

#[allow(clippy::too_many_arguments)]
fn control(
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    combat: Option<Res<crate::combat::Combat>>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    papi: Option<Res<crate::scenery::PapiSites>>,
    weather: Option<Res<crate::weather::WeatherState>>,
    waypoints: Option<ResMut<crate::hud::Waypoints>>,
    player: Query<(&Aircraft, &WorldPos), With<Player>>,
    mut state: ResMut<AtcState>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    mut sounds: MessageWriter<crate::sound::PlaySound>,
    mut tts: ResMut<crate::tts::Tts>,
) {
    let (Some(combat), Ok((a, pos))) = (combat, player.single()) else { return };
    // (A ground vehicle drives off without a tower: no clearance, no pattern.)
    state.off = !settings.atc || settings.aircraft.spec().vehicle();
    // Switched off: what was still to be said or answered is dropped, not kept for later.
    if state.off
        && let Some(atc) = state.atc.as_mut()
    {
        atc.queue.clear();
        atc.request = None;
    }
    if state.off || a.ended.is_some() || time.delta_secs() <= 0.0 {
        return;
    }
    // In a campaign only a sortie is flown: not the Ops screen (the aircraft parked behind
    // it), nor an air defence console. Each sortie starts afresh.
    if campaign.as_ref().is_some_and(|c| c.phase != crate::campaign::Phase::Sortie) {
        state.atc = None;
        return;
    }
    let sim = &combat.sim;
    let state = &mut *state;
    state.refresh -= time.delta_secs();
    if state.refresh <= 0.0 {
        state.refresh = 1.0;
        state.bases = bases(sim, mission.as_deref(), papi.as_deref());
    }
    let me = sim.active_pilot();
    let atc = state.atc.get_or_insert_with(|| {
        // Numbered by the pilot slot without the host's numbers (an older save).
        let numbers = match &campaign {
            Some(c) => c.callsign.unwrap_or((1, me + 1)),
            None => (1, 1),
        };
        Atc::new(callsign(settings.aircraft, numbers))
    });
    let ground = DVec2::new(pos.0.x, -pos.0.z);
    let traffic = traffic(sim, me, ground);
    let ifr = weather.as_ref().is_some_and(|w| instrument_conditions(&w.weather));
    let land = waypoints.as_ref().map_or(3, |w| w.land_index());
    let homeward = waypoints.as_ref().is_some_and(|w| w.current == land && !w.points.is_empty());
    let landing = waypoints
        .as_ref()
        .and_then(|w| w.points.get(land))
        .map(|p| DVec2::new(p.east * WU, p.north * WU));
    let (h, ..) = a.euler();
    let input = AtcInput {
        dt: time.delta_secs(),
        pos: ground,
        alt_ft: a.altitude,
        alt_m: pos.0.y,
        agl_ft: a.altitude - a.ground_altitude,
        knots: a.knots(),
        heading: (h as f64).to_degrees().rem_euclid(360.0),
        gear_down: a.gear_down,
        on_ground: a.on_ground,
        has_flown: a.has_flown,
        helicopter: settings.aircraft.spec().helicopter,
        ifr,
        wind: weather.as_ref().map_or((0.0, 0.0, 0.0), |w| {
            // At the surface (10 m): the mean wind slowed by the ground.
            let k = crate::wind::height_profile(30.0) as f64;
            (w.wind.from_deg as f64, w.wind.kt as f64 * k, w.wind.gust_kt as f64 * k)
        }),
        vis_km: weather.as_ref().map_or(10, |w| w.weather.vis_km),
        ceiling_ft: weather.as_ref().and_then(|w| ceiling(&w.weather)),
        homeward,
        landing,
        hold: tts.busy(),
        bases: &state.bases,
        traffic: &traffic,
    };
    let calls = atc.step(&input);
    if let Some(id) = atc.divert.take()
        && let (Some(mut w), Some(b)) = (waypoints, state.bases.iter().find(|b| b.id == id))
        && let Some(p) = w.points.get_mut(land)
    {
        p.east = b.pos.x / WU;
        p.north = b.pos.y / WU;
        w.current = land;
    }
    for c in calls {
        info!("ATC {}: {}", english(&c.from), english(&c.text));
        let lang = settings.radio_language();
        notices.chat(&c.from.tr_in(lang), &c.text.tr_in(lang), c.own);
        // Spoken, the radio's loudspeaker clicks by itself.
        if !speak(&mut tts, &settings, &c) {
            sounds
                .write(crate::sound::PlaySound { id: RADIO_CLICK, priority: crate::sound::DIRECT });
        }
    }
}

/// The voices' pace on the radio (the Piper voices read at an audiobook's).
pub const RADIO_TEMPO: f32 = 1.15;

/// Says a call (in English) in the controllers' or the pilot's voice; false without one.
pub(crate) fn speak(tts: &mut crate::tts::Tts, s: &crate::settings::Settings, c: &Call) -> bool {
    let words = english(&c.text);
    let atc = |station: &str| {
        let speakers = tts.speakers(&s.atc_voice);
        if s.atc_vary_station && speakers > 1 {
            station_speaker(station, s.atc_speaker, speakers)
        } else {
            s.atc_speaker
        }
    };
    if c.own {
        // The same voice as the controller's: a quicker pace tells them apart.
        let same = s.pilot_voice == s.atc_voice && s.pilot_speaker == s.atc_speaker;
        let tempo = if same { RADIO_TEMPO * 1.12 } else { RADIO_TEMPO };
        tts.say(crate::tts::PILOT_TALKER, &s.pilot_voice, s.pilot_speaker, tempo, &words)
    } else {
        let speaker = atc(&english(&c.from));
        tts.say(crate::tts::ATC_TALKER, &s.atc_voice, speaker, RADIO_TEMPO, &words)
    }
}

/// The aircrew's pace with a one-speaker pilot's voice: slower than the player's own calls,
/// to tell them apart.
const CREW_TEMPO: f32 = RADIO_TEMPO * 0.93;

/// Says an aircrew's line (a wingman on the radio, the crew on the intercom) in the pilot's
/// voice: another of its speakers than the player's, each crewman his own; false without the
/// voice.
pub(crate) fn speak_aircrew(
    tts: &mut crate::tts::Tts,
    s: &crate::settings::Settings,
    from: &str,
    text: &str,
) -> bool {
    let speakers = tts.speakers(&s.pilot_voice);
    let (speaker, tempo) = if speakers > 1 {
        (crew_speaker(from, s.pilot_speaker, speakers), RADIO_TEMPO)
    } else {
        (s.pilot_speaker, CREW_TEMPO)
    };
    tts.say(crate::tts::CREW_TALKER, &s.pilot_voice, speaker, tempo, text)
}

/// An aircrew's speaker of a multi-speaker pilot's voice: never the player's, the same for the
/// same name each time.
pub(crate) fn crew_speaker(from: &str, player: u32, speakers: u32) -> u32 {
    if speakers < 2 {
        return player;
    }
    let h = from.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    (player + 1 + h % (speakers - 1)) % speakers
}

/// A station's own speaker of a multi-speaker voice: the chosen one for the tower, others for
/// the rest, the same each time.
fn station_speaker(station: &str, chosen: u32, speakers: u32) -> u32 {
    let role = station.rsplit(' ').next().unwrap_or("");
    if role == "Tower" {
        return chosen;
    }
    let h = station.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    (chosen + 1 + h % (speakers - 1)) % speakers
}

/// The lowest cloud base covering half the sky or more (ft).
fn ceiling(w: &stealth_mission::weather::Weather) -> Option<i32> {
    [&w.stratus, &w.cumulus, &w.cumulonimbus]
        .into_iter()
        .filter(|l| l.cover >= 50)
        .map(|l| l.base_ft)
        .min()
}

/// Low cloud or poor visibility: the approaches are flown on instruments.
fn instrument_conditions(w: &stealth_mission::weather::Weather) -> bool {
    let low = |l: &stealth_mission::weather::Layer| l.cover >= 50 && l.base_ft < 3000;
    w.vis_km < 5 || low(&w.stratus) || low(&w.cumulus)
}

/// The friendly (and neutral) airfields and carriers with their runway ends: those of the
/// scenery's runways near each, else the sim's north-south strip.
pub(crate) fn bases(
    sim: &stealth_sim::Sim,
    mission: Option<&crate::mission::ActiveMission>,
    papi: Option<&crate::scenery::PapiSites>,
) -> Vec<Base> {
    let sites = papi.map_or(&[][..], |p| &p.0[..]);
    sim.objects()
        .iter()
        .enumerate()
        .skip(3)
        .filter(|(_, o)| {
            o.flags & (oflags::AIRFIELD | oflags::CARRIER) != 0
                && o.flags & (oflags::FRIENDLY | oflags::NEUTRAL) != 0
        })
        .map(|(id, o)| {
            let p = crate::sim_render::map_point(o.x as f64, o.y as f64, 0.0);
            let pos = DVec2::new(p.x, -p.z);
            let mut ends: Vec<RunwayEnd> = sites
                .iter()
                .filter(|s| s.aim.distance(pos) < 2500.0)
                .map(|s| RunwayEnd { aim: s.aim, toward: s.toward })
                .collect();
            if ends.is_empty() {
                // The sim's strip: about 2 km north-south, the aim points 300 m in.
                ends = [1.0, -1.0]
                    .map(|s| RunwayEnd {
                        aim: pos + DVec2::new(0.0, s * 700.0),
                        toward: DVec2::new(0.0, s),
                    })
                    .to_vec();
            }
            let name = mission
                .map(|m| crate::map_draw::object_name(&m.0, id))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| "Base".to_string());
            Base {
                id,
                name,
                pos,
                open: o.flags & (oflags::DISABLED | oflags::DESTROYED) == 0,
                carrier: o.flags & oflags::CARRIER != 0,
                ends,
            }
        })
        .collect()
}

/// The AI aircraft and the other pilots within 20 km.
fn traffic(sim: &stealth_sim::Sim, me: u8, near: DVec2) -> Vec<Traffic> {
    const RANGE: f64 = 20_000.0;
    let ai = sim.flights().iter().filter(|u| {
        u.flags & fflags::EXISTS != 0
            && u.flags & fflags::DESTROYED == 0
            && (u.flags & fflags::AIRBORNE != 0 || u.speed > 0)
            && (u.wx, u.wy) != (0, 0)
    });
    let ai = ai.map(|u| {
        let p = crate::sim_render::map_point(u.wx as f64 / 32.0, u.wy as f64 / 32.0, 0.0);
        Traffic {
            pos: DVec2::new(p.x, -p.z),
            // As the altimeter reads it (the AI's altitude is a viewZ).
            alt_ft: stealth_sim::math::true_altitude_f(u.alt as f64) as f32,
            on_ground: u.alt < 60 || u.flags & fflags::ROLLOUT != 0,
        }
    });
    let pilots =
        sim.remote_pilots().into_iter().filter(|p| p.id != me && p.chute.is_none()).map(|p| {
            Traffic {
                pos: DVec2::new(p.view.wx as f64 * WU, p.view.wy as f64 * WU),
                alt_ft: p.view.alt as f32,
                on_ground: p.on_ground,
            }
        });
    ai.chain(pilots).filter(|t| t.pos.distance(near) < RANGE).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field at the origin with a north-south runway, its aim points 700 m from the middle.
    fn field(open: bool) -> Base {
        Base {
            id: 5,
            name: "Gutersloh".into(),
            pos: DVec2::ZERO,
            open,
            carrier: false,
            ends: vec![
                RunwayEnd { aim: DVec2::new(0.0, -700.0), toward: DVec2::new(0.0, -1.0) },
                RunwayEnd { aim: DVec2::new(0.0, 700.0), toward: DVec2::new(0.0, 1.0) },
            ],
        }
    }

    fn other() -> Base {
        Base { id: 9, name: "Wildenrath".into(), pos: DVec2::new(60_000.0, 0.0), ..field(true) }
    }

    struct Flight {
        atc: Atc,
        bases: Vec<Base>,
        traffic: Vec<Traffic>,
        calls: Vec<Call>,
        pos: DVec2,
        alt: f32,
        heading: f64,
        gear: bool,
        ground: bool,
        flown: bool,
        ifr: bool,
        knots: f32,
        wind: (f64, f64, f64),
        landing: Option<DVec2>,
    }

    impl Flight {
        fn new(bases: Vec<Base>) -> Self {
            Self {
                atc: Atc::new("Nighthawk 1-1".into()),
                bases,
                traffic: Vec::new(),
                calls: Vec::new(),
                pos: DVec2::new(0.0, -600.0),
                alt: 0.0,
                heading: 0.0,
                gear: true,
                ground: true,
                flown: false,
                ifr: false,
                knots: 0.0,
                wind: (0.0, 0.0, 0.0),
                landing: None,
            }
        }

        /// Runs `secs` seconds in steps of 0.1 s, moving along the heading at `knots`.
        fn run(&mut self, secs: f32) {
            for _ in 0..(secs * 10.0) as usize {
                let r = self.heading.to_radians();
                self.pos += DVec2::new(r.sin(), r.cos()) * self.knots as f64 * 0.5144 * 0.1;
                let input = AtcInput {
                    dt: 0.1,
                    pos: self.pos,
                    alt_ft: self.alt,
                    alt_m: self.alt as f64 * WU,
                    agl_ft: self.alt,
                    knots: self.knots,
                    heading: self.heading,
                    gear_down: self.gear,
                    on_ground: self.ground,
                    has_flown: self.flown,
                    helicopter: false,
                    ifr: self.ifr,
                    wind: self.wind,
                    vis_km: 6,
                    ceiling_ft: Some(2440),
                    homeward: false,
                    landing: self.landing,
                    hold: false,
                    bases: &self.bases,
                    traffic: &self.traffic,
                };
                let calls = self.atc.step(&input);
                self.calls.extend(calls);
            }
        }

        fn said(&self, text: &str) -> bool {
            self.calls.iter().any(|c| english(&c.text).contains(text))
        }

        /// In the air at `pos` heading `heading`.
        fn fly(&mut self, pos: DVec2, alt: f32, heading: f64, knots: f32) {
            self.pos = pos;
            self.alt = alt;
            self.heading = heading;
            self.knots = knots;
            self.ground = false;
            self.flown = true;
        }
    }

    #[test]
    fn departure_is_cleared_and_handed_off() {
        let mut f = Flight::new(vec![field(true)]);
        f.run(5.0);
        assert!(f.said("ready for departure, runway 36"), "{:?}", f.calls);
        assert!(f.said("runway 36, cleared for takeoff"));
        f.fly(DVec2::new(0.0, 6000.0), 2500.0, 0.0, 400.0);
        f.run(3.0);
        assert!(f.said("radar contact, climb as filed"));
        assert_eq!(f.atc.phase, Phase::Enroute);
    }

    #[test]
    fn an_apron_start_taxies_to_the_runway_into_the_wind() {
        let mut f = Flight::new(vec![field(true)]);
        // On the apron east of the runway, facing it; the wind from the south.
        f.pos = DVec2::new(200.0, 0.0);
        f.heading = 270.0;
        f.wind = (180.0, 12.0, 12.0);
        f.run(5.0);
        assert!(f.said("Gutersloh Ground, Nighthawk 1-1, ready to taxi"), "{:?}", f.calls);
        assert!(f.said("taxi to runway 18, wind 180 at 12"), "{:?}", f.calls);
        assert!(!f.said("cleared for takeoff"));
        // Taxiing: nothing more until lined up on the runway.
        f.heading = 0.0;
        f.knots = 10.0;
        f.run(10.0);
        assert!(!f.said("ready for departure"), "{:?}", f.calls);
        f.knots = 0.0;
        f.pos = DVec2::new(2.0, 600.0);
        f.heading = 182.0;
        f.run(5.0);
        assert!(f.said("ready for departure, runway 18"), "{:?}", f.calls);
        assert!(f.said("runway 18, cleared for takeoff"));
    }

    #[test]
    fn departure_waits_for_traffic_on_final() {
        let mut f = Flight::new(vec![field(true)]);
        f.traffic =
            vec![Traffic { pos: DVec2::new(0.0, -5000.0), alt_ft: 900.0, on_ground: false }];
        f.run(5.0);
        assert!(f.said("line up and wait"));
        assert!(!f.said("cleared for takeoff"));
        f.traffic.clear();
        f.run(3.0);
        assert!(f.said("cleared for takeoff"));
    }

    #[test]
    fn overhead_recovery_to_landing() {
        let mut f = Flight::new(vec![field(true)]);
        // 30 km south of the field, heading home.
        f.fly(DVec2::new(0.0, -30_000.0), 2000.0, 0.0, 300.0);
        f.gear = false;
        f.run(9.0);
        assert!(f.said("inbound"), "{:?}", f.calls);
        assert!(f.said("expect overhead runway 36, report initial"));
        // The scenery's runways come in another order.
        f.bases[0].ends.reverse();
        // Fly up to the initial point.
        f.pos = DVec2::new(0.0, -700.0 - INITIAL - 1000.0);
        f.run(3.0);
        assert!(f.said("initial, runway 36"), "{:?}", f.calls);
        assert!(f.said("break at the numbers"));
        // The break and downwind (skipped), then on final with the gear down.
        f.pos = DVec2::new(0.0, -700.0 - 3000.0);
        f.alt = 800.0;
        f.knots = 150.0;
        f.gear = true;
        f.run(3.0);
        assert!(f.said("base, gear down"));
        assert!(f.said("runway 36, cleared to land"));
        f.ground = true;
        f.knots = 30.0;
        f.alt = 0.0;
        f.run(3.0);
        assert!(f.said("welcome home"));
        assert_eq!(f.atc.phase, Phase::Landed);
    }

    /// With a wind the tower picks the runway into it, whichever side the aircraft comes from,
    /// and reads the wind out with the clearance.
    #[test]
    fn runway_into_the_wind() {
        let mut f = Flight::new(vec![field(true)]);
        f.wind = (180.0, 15.0, 24.0);
        // From the south, but the wind is southerly: runway 18.
        f.fly(DVec2::new(0.0, -30_000.0), 2000.0, 0.0, 300.0);
        f.gear = false;
        f.run(9.0);
        assert!(f.said("expect overhead runway 18"), "{:?}", f.calls);
        let mut f = Flight::new(vec![field(true)]);
        f.wind = (10.0, 4.0, 4.0);
        f.fly(DVec2::new(0.0, -30_000.0), 2000.0, 0.0, 300.0);
        f.run(9.0);
        assert!(f.said("expect overhead runway 36"), "{:?}", f.calls);
        assert_eq!(english(&f.atc.wind_check()), "wind 010 at 4");
        f.atc.wind = (180.0, 15.0, 24.0);
        assert_eq!(english(&f.atc.wind_check()), "wind 180 at 15, gusting 24");
        f.atc.wind = (0.0, 1.0, 1.0);
        assert_eq!(english(&f.atc.wind_check()), "wind calm");
    }

    #[test]
    fn gear_up_on_final_is_sent_around() {
        let mut f = Flight::new(vec![field(true)]);
        f.fly(DVec2::new(0.0, -30_000.0), 2000.0, 0.0, 300.0);
        f.run(9.0);
        f.pos = DVec2::new(0.0, -700.0 - INITIAL - 1000.0);
        f.run(3.0);
        f.gear = false;
        f.alt = 800.0;
        f.knots = 160.0;
        f.pos = DVec2::new(0.0, -700.0 - 3400.0);
        f.run(30.0);
        assert!(f.said("check gear down"), "{:?}", f.calls);
        assert!(f.said("go around, go around, your gear is up"));
        assert_eq!(f.atc.phase, Phase::ToInitial);
    }

    #[test]
    fn landing_waits_for_the_runway() {
        let mut f = Flight::new(vec![field(true)]);
        f.fly(DVec2::new(0.0, -700.0 - 4000.0), 900.0, 0.0, 0.0);
        f.atc.phase = Phase::ToInitial;
        f.atc.base = Some(5);
        f.atc.end = Some(f.bases[0].ends[0]);
        f.traffic = vec![Traffic { pos: DVec2::new(0.0, 0.0), alt_ft: 0.0, on_ground: true }];
        f.run(4.0);
        assert!(f.said("continue, traffic on the runway"), "{:?}", f.calls);
        f.traffic.clear();
        f.run(3.0);
        assert!(f.said("cleared to land"));
    }

    #[test]
    fn gca_vectors_and_talkdown() {
        let mut f = Flight::new(vec![field(true)]);
        f.ifr = true;
        // East of the field, heading west.
        f.fly(DVec2::new(30_000.0, -10_000.0), 6000.0, 270.0, 250.0);
        f.run(9.0);
        assert!(f.said("expect GCA runway 36"), "{:?}", f.calls);
        assert!(f.said("descend and maintain 2,000"));
        // Established on the final, drifting left of course, a little high.
        f.alt = 2400.0;
        f.pos = DVec2::new(-300.0, -700.0 - 12_000.0);
        f.heading = 2.0;
        f.knots = 0.0;
        f.run(3.0);
        assert!(f.said("on course"), "{:?}", f.calls);
        assert_eq!(f.atc.phase, Phase::Talkdown);
        f.pos = DVec2::new(-150.0, -700.0 - 9_000.0);
        f.run(6.0);
        assert!(f.said("slightly left of course, turn heading"), "{:?}", f.calls);
        assert!(f.said("5 miles from touchdown"));
        // Down the glidepath to decision height.
        f.pos = DVec2::new(0.0, -700.0 - 7000.0);
        f.alt = ((7000.0 * GLIDE.to_radians().tan()) / WU) as f32;
        f.run(6.0);
        assert!(f.said("on course, on glidepath"), "{:?}", f.calls);
        assert!(f.said("cleared to land runway 36"));
        f.pos = DVec2::new(0.0, -700.0 - 1000.0);
        f.alt = 150.0;
        f.run(3.0);
        assert!(f.said("at decision height"));
        assert_eq!(f.atc.phase, Phase::Final);
    }

    #[test]
    fn closed_field_diverts() {
        let mut f = Flight::new(vec![field(false), other()]);
        f.fly(DVec2::new(0.0, -30_000.0), 3000.0, 0.0, 300.0);
        f.run(9.0);
        assert!(f.said("Gutersloh is closed, divert Wildenrath"), "{:?}", f.calls);
        assert_eq!(f.atc.divert, Some(9));
    }

    #[test]
    fn runway_numbers_and_headings() {
        let f = field(true);
        assert_eq!(f.ends[0].name(), "36");
        assert_eq!(f.ends[1].name(), "18");
        assert_eq!(heading_text(0.0), "360");
        assert_eq!(heading_text(242.0), "240");
        assert_eq!(compass(DVec2::new(1.0, 1.0)), "atc-northeast");
        assert!((angle_diff(10.0, 350.0) - 20.0).abs() < 1e-9);
    }

    /// Far from the field, "request approach" gets vectors; the recovery starts when he gets
    /// there.
    #[test]
    fn approach_request_gives_vectors_from_afar() {
        let mut t = Flight::new(vec![field(true)]);
        t.ground = false;
        t.flown = true;
        t.alt = 15000.0;
        t.knots = 400.0;
        t.pos = DVec2::new(0.0, 80_000.0);
        t.heading = 180.0;
        t.run(3.0);
        t.atc.request = Some(AtcRequest::Approach);
        t.run(5.0);
        assert!(t.said("request vectors"), "{:?}", t.calls);
        assert!(t.said("43 miles north of"), "{:?}", t.calls);
        assert!(t.said("fly heading 180"), "{:?}", t.calls);
        t.run(250.0);
        assert!(t.said("inbound"), "{:?}", t.calls);
    }

    /// Passing another friendly field on the way home says nothing: only the landing
    /// waypoint's field calls the pilot up.
    #[test]
    fn only_the_planned_field_calls() {
        let mut f = Flight::new(vec![field(true), other()]);
        f.landing = Some(other().pos);
        // Coming home from the far side of Gutersloh, towards Wildenrath.
        f.fly(DVec2::new(-30_000.0, 0.0), 3000.0, 90.0, 400.0);
        f.run(100.0);
        assert!(!f.said("inbound"), "{:?}", f.calls);
        // Over Gutersloh and on: still quiet until Wildenrath is near.
        f.run(180.0);
        assert!(f.said("Wildenrath Approach, Nighthawk 1-1"), "{:?}", f.calls);
        assert!(
            !f.calls.iter().any(|c| english(&c.from).starts_with("Gutersloh")),
            "{:?}",
            f.calls
        );
        assert_eq!(f.atc.base, Some(9));
    }

    /// The radio menu's approach request works a nearby field that is not the planned one.
    #[test]
    fn approach_request_works_another_field() {
        let mut f = Flight::new(vec![field(true), other()]);
        f.landing = Some(other().pos);
        f.fly(DVec2::new(0.0, -30_000.0), 2000.0, 0.0, 300.0);
        f.run(20.0);
        assert!(!f.said("inbound"), "{:?}", f.calls);
        f.atc.request = Some(AtcRequest::Approach);
        f.run(5.0);
        assert!(f.said("Gutersloh Approach, Nighthawk 1-1"), "{:?}", f.calls);
        assert!(f.said("expect overhead runway 36"), "{:?}", f.calls);
        // From afar: vectors, then the recovery there once close.
        let mut f = Flight::new(vec![field(true), other()]);
        f.landing = Some(other().pos);
        f.fly(DVec2::new(0.0, -80_000.0), 15000.0, 0.0, 400.0);
        f.run(3.0);
        f.atc.request = Some(AtcRequest::Approach);
        f.run(5.0);
        assert!(f.said("request vectors"), "{:?}", f.calls);
        f.run(250.0);
        assert!(f.said("Gutersloh Approach, Nighthawk 1-1"), "{:?}", f.calls);
        assert_eq!(f.atc.base, Some(5));
    }

    /// The weather check: wind, visibility and ceiling at the field.
    #[test]
    fn weather_request_reads_the_field_weather() {
        let mut t = Flight::new(vec![field(true)]);
        t.wind = (270.0, 15.0, 15.0);
        t.run(1.0);
        t.atc.request = Some(AtcRequest::Weather);
        t.run(5.0);
        assert!(t.said("request weather"), "{:?}", t.calls);
        assert!(
            t.said("wind 270 at 15, visibility 6 kilometres, ceiling 2400, field is VFR"),
            "{:?}",
            t.calls
        );
    }

    #[test]
    fn the_radio_takes_calls_in_order_and_none_with_atc_off() {
        let mut s = AtcState { atc: Some(Atc::new("Viper 1-1".into())), ..default() };
        assert!(s.pilot(Text::raw("request picture")));
        assert!(s.radio("Magic", Text::raw("picture clean")));
        let queued = |s: &AtcState| {
            s.atc.as_ref().unwrap().queue.iter().map(|(_, c)| c.own).collect::<Vec<_>>()
        };
        assert_eq!(queued(&s), [true, false]);
        // Switched off in flight: the caller shows the call itself.
        s.off = true;
        assert!(!s.pilot(Text::raw("request picture")));
        assert!(!s.radio("Magic", Text::raw("picture clean")));
        assert!(!s.request(AtcRequest::Weather) && !s.is_on_air());
        assert_eq!(queued(&s), [true, false]);
        // (And the menu has no tower to call.)
        s.off = false;
        assert!(s.is_on_air() && s.request(AtcRequest::Weather));
    }
}
