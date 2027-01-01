//! Test automation: `--script "0:ThrottleMax,14:pitch=0.5,18:pitch=0,22:Gear"` replays actions
//! and stick inputs at the given seconds; `--log-flight` prints the flight state every second
//! (and the combat simulation's events).
//!
//! Conditional steps fire once when their condition first holds (after the time steps before
//! them in the list): `wp<1.5:FireWeapon` = within 1.5 km of the current INS waypoint
//! (`wp1<1.5`: of waypoint 1, the primary target),
//! `alt<300:pitch=0.3` / `alt>8000:Autopilot` = below / above an altitude in feet,
//! `msl<2:ViewChase` / `air<2:HudMode` = an enemy missile / an airborne aircraft within 2 km. The step `Screenshot` takes the
//! `--screenshot` picture at that moment. `yaw=0.5` sets the rudder, `throttle=0.8` holds an
//! absolute throttle (`collective=0.6`: a helicopter's collective), `lift=1` / `lift=0` / `lift=-1`
//! holds the collective keys up / neither / down and from then on flies a helicopter as the keyboard does, `trigger=1` / `trigger=0` holds / releases the fire button (`gun=1` / `gun=0` the gun trigger), `mark=1` / `mark=0` the lock cursor
//! target button, `zoom=4` magnifies the cockpit view four times (1: as normal), `talk=1` / `talk=0` the coop radio's push-to-talk, `order=1` / `order=0` the voice order key, `SaveMission` saves the flight (as the in-flight menu's SAVE MISSION), `LoadMission` opens the list of saves over the menu (as its LOAD MISSION; `Menu` first opens the menu),
//! `lockpilot=1` locks another player's aircraft (pilot id 1, as a display
//! lock does), `lock=primary` / `lock=secondary` the mission's target object, `press=Gear` pushes the 3D-cockpit control bound to that action
//! (`press=Intruder(Vdi(Off))` an A-6 control, `intruder::Key`; `press=Tomcat(Wcs(Rws))` an
//! F-14 control, `tomcat::Key`; `press=Seat` a ground vehicle's control to its other seat,
//! `press=Dve` its driver's vision enhancer) and
//! `osb=r2`
//! pushes an MFD bezel button (`l` / `r` / `t`: the left, right or third MFD; 0..4 along the
//! top, 5..9 along the bottom, 10..14 down the left edge, 15..19 down the right); `posb=1:6`
//! pushes button 6 of the player's MFD1 panel, as a bound button does (`cockpit3d::physical`);
//! `touch=0.5/0.2` taps the F-35C's panoramic display there (across / down, 0..1), `touch=l:0.5/0.95`
//! the Rafale's left lateral display (`r:` the right one, `m:` its touch menu). In a coop game `say=Hello there` sends a chat message and
//! `type=Hello` opens the chat field with that text (no commas in either).

use bevy::prelude::*;

use crate::flight::{Aircraft, FlightSystems, Player};
use crate::input::{ActionEvent, FlightControls};

pub struct ScriptPlugin;

impl Plugin for ScriptPlugin {
    fn build(&self, app: &mut App) {
        let args: Vec<String> = std::env::args().collect();
        let get = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
        let (steps, conditional) = get("--script").map(|s| parse(&s)).unwrap_or_default();
        app.insert_resource(Script { steps, conditional, next: 0, axes: Axes::default() })
            .add_systems(
                Update,
                run_script
                    .in_set(ScriptSet)
                    .before(FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
        if args.iter().any(|a| a == "--log-flight") {
            app.add_systems(Update, log_flight.after(FlightSystems));
        }
    }
}

/// The script's controls are set in this set (before the flight).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScriptSet;

enum Step {
    Action(String),
    Roll(f32),
    Pitch(f32),
    Yaw(f32),
    /// Absolute throttle 0..1 (like the VR throttle lever).
    Throttle(f32),
    /// Sensor/cursor slew right and up (`slewx=`, `slewy=`).
    SlewX(f32),
    SlewY(f32),
    /// The radar antenna elevation axis moved to -1..1 (`antenna=`).
    Antenna(f32),
    /// The collective keys held (`lift=`), the stick as the keyboard's from here on.
    Lift(f32),
    /// Presses a 3D-cockpit control bound to this action (`press=Gear`).
    Press(String),
    /// Holds (true) or releases the fire button (`trigger=1`, `trigger=0`).
    Trigger(bool),
    /// Holds or releases the gun trigger (`gun=1`, `gun=0`).
    Gun(bool),
    /// Holds or releases "lock cursor target" (`mark=1`, `mark=0`).
    Mark(bool),
    /// Magnifies the cockpit view (`zoom=4`; 1 as normal).
    ViewZoom(f32),
    /// Holds or releases the radio's push-to-talk (`talk=1`, `talk=0`).
    Talk(bool),
    /// Holds or releases the voice order key (`order=1`, `order=0`).
    Order(bool),
    /// Locks another player's aircraft by pilot id (`lockpilot=1`).
    LockPilot(u8),
    /// Locks the mission's primary (0) or secondary (1) target object (`lock=primary`,
    /// `lock=secondary`), as a display lock does.
    LockTarget(u8),
    /// Pushes an MFD bezel button (`osb=r2`).
    Osb(crate::mfd::MfdSide, u8),
    /// Pushes a bezel button of the player's MFD panel (`posb=1:6`: MFD1's button 6, numbered
    /// like a real one), as a bound button does (`cockpit3d::physical`).
    PanelOsb(u8, u8),
    /// Taps the F-35C's panoramic display (`touch=0.5/0.2`: across, down, 0..1).
    Touch(Vec2),
    /// Taps one of the Rafale's touchscreens (`touch=l:0.5/0.95`: the left lateral display,
    /// `r:` the right one, `m:` the touch menu).
    RafaleTouch(crate::rafale::Screen, Vec2),
    /// Sends a chat message (`say=`), opens the chat field with this text (`type=`).
    Say(String),
    Type(String),
    /// Makes a radio menu call: wingman 0..9 (0 the tenth), AWACS 11..19, ATC 21..29, the ground crew 41..49
    /// (`radio=1`, `radio=a2`, `radio=t1`, `radio=g2`).
    Radio(u8),
    /// Makes a crew station call (`crew=noe`, `crew=attack-primary`: `crew_orders::CrewCall`).
    Crew(crate::crew_orders::CrewCall),
}

#[derive(Clone, Copy)]
enum Cond {
    /// Distance to the current waypoint (None) or waypoint n below this many km.
    WaypointBelow(Option<usize>, f64),
    /// Altitude below / above this many feet.
    AltBelow(f32),
    AltAbove(f32),
    /// An enemy missile within this many km.
    MissileBelow(f64),
    /// An airborne aircraft within this many km.
    AircraftBelow(f64),
}

#[derive(Resource)]
struct Script {
    steps: Vec<(f32, Step)>,
    /// (earliest time, condition, step, fired)
    conditional: Vec<(f32, Cond, Step, bool)>,
    next: usize,
    axes: Axes,
}

/// Continuous controls held by the script.
#[derive(Default)]
struct Axes {
    roll: f32,
    pitch: f32,
    yaw: f32,
    throttle: Option<f32>,
    slew: Vec2,
    antenna: Option<f32>,
    lift: Option<f32>,
    trigger: bool,
    gun: bool,
    mark: bool,
    magnify: Option<f32>,
    talk: bool,
    order: bool,
    lock_pilot: Option<u8>,
    /// The mission target to lock, and when (the HUD's GND mode first: entering it drops the
    /// ground lock).
    lock_target: Option<(u8, f32)>,
    osb: Option<(crate::mfd::MfdSide, u8)>,
    panel_osb: Option<(u8, u8)>,
    touch: Option<Vec2>,
    rafale_touch: Option<(crate::rafale::Screen, Vec2)>,
    radio: Option<u8>,
    crew: Option<crate::crew_orders::CrewCall>,
}

fn parse_step(what: &str) -> Option<Step> {
    Some(if let Some(x) = what.strip_prefix("roll=") {
        Step::Roll(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("pitch=") {
        Step::Pitch(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("yaw=") {
        Step::Yaw(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("slewx=") {
        Step::SlewX(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("slewy=") {
        Step::SlewY(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("antenna=") {
        Step::Antenna(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("lift=") {
        Step::Lift(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("throttle=").or(what.strip_prefix("collective=")) {
        Step::Throttle(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("trigger=") {
        Step::Trigger(x.parse::<u8>().ok()? != 0)
    } else if let Some(x) = what.strip_prefix("gun=") {
        Step::Gun(x.parse::<u8>().ok()? != 0)
    } else if let Some(x) = what.strip_prefix("mark=") {
        Step::Mark(x.parse::<u8>().ok()? != 0)
    } else if let Some(x) = what.strip_prefix("zoom=") {
        Step::ViewZoom(x.parse::<f32>().ok()?.max(1.0))
    } else if let Some(x) = what.strip_prefix("talk=") {
        Step::Talk(x.parse::<u8>().ok()? != 0)
    } else if let Some(x) = what.strip_prefix("order=") {
        Step::Order(x.parse::<u8>().ok()? != 0)
    } else if let Some(x) = what.strip_prefix("lockpilot=") {
        Step::LockPilot(x.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("lock=") {
        Step::LockTarget(match x {
            "primary" => 0,
            "secondary" => 1,
            _ => return None,
        })
    } else if let Some(x) = what.strip_prefix("osb=") {
        let side = match x.get(..1)? {
            "l" => crate::mfd::MfdSide::Left,
            "r" => crate::mfd::MfdSide::Right,
            "t" => crate::mfd::MfdSide::Third,
            "f" => crate::mfd::MfdSide::Fourth,
            _ => return None,
        };
        Step::Osb(side, x[1..].parse().ok()?)
    } else if let Some(x) = what.strip_prefix("posb=") {
        let (panel, n) = x.split_once(':')?;
        let panel: u8 = panel.parse().ok()?;
        Step::PanelOsb(panel.checked_sub(1)?, n.parse().ok()?)
    } else if let Some(x) = what.strip_prefix("touch=") {
        use crate::rafale::Screen;
        let screen = match x.get(..2) {
            Some("l:") => Some(Screen::Left),
            Some("r:") => Some(Screen::Right),
            Some("m:") => Some(Screen::Menu),
            Some("a:") => Some(Screen::Autopilot),
            _ => None,
        };
        let (u, v) = x.get(if screen.is_some() { 2 } else { 0 }..)?.split_once('/')?;
        let uv = Vec2::new(u.parse().ok()?, v.parse().ok()?);
        match screen {
            Some(s) => Step::RafaleTouch(s, uv),
            None => Step::Touch(uv),
        }
    } else if let Some(x) = what.strip_prefix("radio=") {
        // `radio=n` the wingman's call on key n, `radio=an` the AWACS's, `radio=tn` the ATC's.
        let (base, n) = match x.as_bytes().first()? {
            b'a' => (10, &x[1..]),
            b't' => (20, &x[1..]),
            b'g' => (40, &x[1..]),
            _ => (0, x),
        };
        let n: u8 = n.parse().ok()?;
        Step::Radio(base + n.min(9))
    } else if let Some(x) = what.strip_prefix("crew=") {
        Step::Crew(crate::crew_orders::CrewCall::from_name(x)?)
    } else if let Some(x) = what.strip_prefix("say=") {
        Step::Say(x.to_string())
    } else if let Some(x) = what.strip_prefix("type=") {
        Step::Type(x.to_string())
    } else if let Some(x) = what.strip_prefix("press=") {
        Step::Press(x.to_string())
    } else {
        Step::Action(what.to_string())
    })
}

#[allow(clippy::type_complexity)]
fn parse(s: &str) -> (Vec<(f32, Step)>, Vec<(f32, Cond, Step, bool)>) {
    let mut v = Vec::new();
    let mut conds = Vec::new();
    let mut last_t = 0.0f32;
    for item in s.split(',') {
        let Some((t, what)) = item.trim().split_once(':') else { continue };
        let Some(step) = parse_step(what) else {
            warn!("script: bad step {item}");
            continue;
        };
        if let Ok(t) = t.parse::<f32>() {
            last_t = t;
            v.push((t, step));
        } else if let Some((n, km)) = t.strip_prefix("wp").and_then(|x| x.split_once('<')) {
            let (Ok(km), n) = (km.parse(), n.parse().ok()) else {
                warn!("script: bad condition {t}");
                continue;
            };
            conds.push((last_t, Cond::WaypointBelow(n, km), step, false));
        } else if let Some(ft) = t.strip_prefix("alt<").and_then(|x| x.parse().ok()) {
            conds.push((last_t, Cond::AltBelow(ft), step, false));
        } else if let Some(km) = t.strip_prefix("air<").and_then(|x| x.parse().ok()) {
            conds.push((last_t, Cond::AircraftBelow(km), step, false));
        } else if let Some(km) = t.strip_prefix("msl<").and_then(|x| x.parse().ok()) {
            conds.push((last_t, Cond::MissileBelow(km), step, false));
        } else if let Some(ft) = t.strip_prefix("alt>").and_then(|x| x.parse().ok()) {
            conds.push((last_t, Cond::AltAbove(ft), step, false));
        } else {
            warn!("script: bad time {t}");
        }
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    (v, conds)
}

/// The 3D-cockpit presses a script makes: a control by its action, an A-6 or an F-14 control by
/// its key.
type Presses<'w> = (
    MessageWriter<'w, crate::cockpit3d::PressControl>,
    MessageWriter<'w, crate::intruder::PressKey>,
    MessageWriter<'w, crate::tomcat::PressKey>,
    MessageWriter<'w, crate::phantom::PressKey>,
    MessageWriter<'w, crate::strike_eagle::ufc::PressKey>,
    MessageWriter<'w, crate::ifei::PressKey>,
    MessageWriter<'w, crate::typhoon::PressKey>,
    MessageWriter<'w, crate::viper::PressKey>,
    MessageWriter<'w, crate::cold::PressKey>,
    MessageWriter<'w, crate::cockpit3d::ConsoleButton>,
);

fn apply(
    step: &Step,
    axes: &mut Axes,
    actions: &mut MessageWriter<ActionEvent>,
    presses: &mut Presses,
    shot: &mut Option<ResMut<crate::autoshot::ShotRequest>>,
    notices: &mut crate::player_notices::PlayerNotices,
    menu: &mut crate::flight_menu::FlightMenu,
) {
    match step {
        Step::Action(name) if name == "Screenshot" => {
            if let Some(s) = shot {
                s.0 = true;
            }
        }
        Step::Action(name) if name == "SaveMission" => menu.save_request = true,
        Step::Action(name) if name == "LoadMission" => menu.load_request = true,
        Step::Roll(r) => axes.roll = *r,
        Step::Pitch(p) => axes.pitch = *p,
        Step::Yaw(y) => axes.yaw = *y,
        Step::Throttle(t) => axes.throttle = Some(*t),
        Step::SlewX(x) => axes.slew.x = *x,
        Step::SlewY(y) => axes.slew.y = *y,
        Step::Antenna(a) => axes.antenna = Some(*a),
        Step::Lift(l) => axes.lift = Some(*l),
        Step::Trigger(t) => axes.trigger = *t,
        Step::Gun(t) => axes.gun = *t,
        Step::Mark(t) => axes.mark = *t,
        Step::ViewZoom(z) => axes.magnify = Some(*z),
        Step::Talk(t) => axes.talk = *t,
        Step::Order(t) => axes.order = *t,
        Step::LockPilot(k) => axes.lock_pilot = Some(*k),
        Step::LockTarget(k) => axes.lock_target = Some((*k, f32::NAN)),
        Step::Osb(side, slot) => axes.osb = Some((*side, *slot)),
        Step::PanelOsb(panel, n) => axes.panel_osb = Some((*panel, *n)),
        Step::Touch(uv) => axes.touch = Some(*uv),
        Step::RafaleTouch(s, uv) => axes.rafale_touch = Some((*s, *uv)),
        Step::Radio(k) => axes.radio = Some(*k),
        Step::Crew(c) => axes.crew = Some(*c),
        Step::Say(text) => notices.outbox.push(text.clone()),
        Step::Type(text) => notices.typing = Some(text.clone()),
        Step::Press(name) => {
            if let Some(act) = crate::input::action_by_name(name) {
                presses.0.write(crate::cockpit3d::PressControl(act));
            } else if let Some(key) = name
                .strip_prefix("Intruder(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::intruder::Key::parse)
            {
                // An A-6 control (`press=Intruder(Flight(Land))`).
                presses.1.write(crate::intruder::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("Tomcat(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::tomcat::Key::parse)
            {
                // An F-14 control (`press=Tomcat(Wcs(TwsAuto))`).
                presses.2.write(crate::tomcat::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("Phantom(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::phantom::Key::parse)
            {
                // An F-4E control (`press=Phantom(Station(Li))`).
                presses.3.write(crate::phantom::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("StrikeEagle(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::strike_eagle::ufc::Key::parse)
            {
                // An F-15E up-front control's key (`press=StrikeEagle(Menu)`).
                presses.4.write(crate::strike_eagle::ufc::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("Ifei(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::ifei::Key::parse)
            {
                // An F/A-18E IFEI key (`press=Ifei(Up)`).
                presses.5.write(crate::ifei::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("Typhoon(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::typhoon::Key::parse)
            {
                // A Typhoon key (`press=Typhoon(ApAt)`, `press=Typhoon(Mhdd(Left:13))`).
                presses.6.write(crate::typhoon::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("Viper(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::viper::Key::parse)
            {
                // An F-16 ICP control (`press=Viper(Digit(4))`, `press=Viper(Entr)`).
                presses.7.write(crate::viper::PressKey(key));
            } else if let Some(key) = name
                .strip_prefix("Cold(")
                .and_then(|k| k.strip_suffix(')'))
                .and_then(crate::cold::Key::parse)
            {
                // A cold start switch (`press=Cold(A10(Battery))`).
                presses.8.write(crate::cold::PressKey(key));
            } else if name == "Seat" || name == "Dve" {
                // A ground vehicle's way to its other seat (`press=Seat`), its driver's vision
                // enhancer (`press=Dve`).
                use crate::cockpit3d::ConsoleKey;
                let key = if name == "Seat" { ConsoleKey::Seat } else { ConsoleKey::Dve };
                presses.9.write(crate::cockpit3d::ConsoleButton(key));
            } else {
                warn!("script: unknown action {name}");
            }
        }
        Step::Action(name) => {
            if let Some(act) = crate::input::action_by_name(name) {
                actions.write(ActionEvent(act));
            } else {
                warn!("script: unknown action {name}");
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_script(
    mut script: ResMut<Script>,
    aircraft: Query<(&Aircraft, &crate::world::WorldPos), With<Player>>,
    waypoints: Res<crate::hud::Waypoints>,
    combat: Option<Res<crate::combat::Combat>>,
    mut shot: Option<ResMut<crate::autoshot::ShotRequest>>,
    mut controls: ResMut<FlightControls>,
    mut actions: MessageWriter<ActionEvent>,
    mut presses: Presses,
    mut locks: MessageWriter<crate::avionics::LockRequest>,
    mut hud: ResMut<crate::hud::HudState>,
    mfd: Res<crate::mfd::MfdState>,
    (mut mfd_cmds, mut panel_osbs, mut pcd_taps, mut rafale_taps): (
        MessageWriter<crate::mfd::MfdCommand>,
        MessageWriter<crate::cockpit3d::physical::PanelOsb>,
        MessageWriter<crate::f35::pcd::PcdTouch>,
        MessageWriter<crate::rafale::RafaleTouch>,
    ),
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    mut menu: ResMut<crate::flight_menu::FlightMenu>,
    mut radio: ResMut<crate::radio_menu::RadioMenu>,
    mut view: Option<ResMut<crate::camera::ViewState>>,
) {
    if script.steps.is_empty() && script.conditional.is_empty() {
        return;
    }
    let Ok((a, pos)) = aircraft.single() else { return };
    let script = &mut *script;
    while script.next < script.steps.len() && script.steps[script.next].0 <= a.time {
        let i = script.next;
        script.next += 1;
        apply(
            &script.steps[i].1,
            &mut script.axes,
            &mut actions,
            &mut presses,
            &mut shot,
            &mut notices,
            &mut menu,
        );
    }
    let (e, n, _) = crate::world::bevy_to_wu(pos.0);
    let wp_km = |i: Option<usize>| {
        i.map_or(waypoints.target(), |i| waypoints.points.get(i).copied())
            .map(|w| (w.east - e).hypot(w.north - n) * crate::world::WU / 1000.0)
    };
    for (t, cond, step, fired) in script.conditional.iter_mut() {
        if *fired || a.time < *t {
            continue;
        }
        let hit = match *cond {
            Cond::WaypointBelow(i, km) => wp_km(i).is_some_and(|d| d < km),
            Cond::AltBelow(ft) => a.altitude < ft,
            Cond::AltAbove(ft) => a.altitude > ft,
            Cond::MissileBelow(km) => combat.as_ref().is_some_and(|c| {
                c.sim.projectiles()[..8].iter().any(|m| {
                    let (me, mn) = crate::combat::map_wu(m.x, m.y);
                    m.ttl != 0 && (me - e).hypot(mn - n) * crate::world::WU / 1000.0 < km
                })
            }),
            Cond::AircraftBelow(km) => combat.as_ref().is_some_and(|c| {
                c.sim.active_aircraft().iter().any(|(_, u, _)| {
                    u.flags & stealth_sim::fflags::AIRBORNE != 0
                        && (u.wx as f64 - e).hypot((0x100000 - u.wy) as f64 - n) * crate::world::WU
                            / 1000.0
                            < km
                })
            }),
        };
        if hit {
            *fired = true;
            println!("script t={:.1}: condition met, {}", a.time, step_name(step));
            apply(
                step,
                &mut script.axes,
                &mut actions,
                &mut presses,
                &mut shot,
                &mut notices,
                &mut menu,
            );
        }
    }
    if let Some(k) = script.axes.radio.take() {
        radio.script_pick = Some(k);
    }
    if let Some(c) = script.axes.crew.take() {
        radio.crew_pick = Some(c);
    }
    if let Some(k) = script.axes.lock_pilot.take() {
        hud.mode = crate::hud::HudMode::Air;
        locks.write(crate::avionics::LockRequest(crate::mfd::ContactRef::Pilot(k)));
    }
    if let Some((k, at)) = script.axes.lock_target {
        if at.is_nan() {
            hud.mode = crate::hud::HudMode::Gnd;
            script.axes.lock_target = Some((k, a.time + 0.5));
        } else if a.time >= at {
            script.axes.lock_target = None;
            let object = combat.as_ref().map(|c| c.sim.target_slots()[k as usize].object);
            if let Some(o) = object.and_then(|o| usize::try_from(o).ok()) {
                locks.write(crate::avionics::LockRequest(crate::mfd::ContactRef::Object(o)));
            }
        }
    }
    if let Some(uv) = script.axes.touch.take() {
        pcd_taps.write(crate::f35::pcd::PcdTouch { uv });
    }
    if let Some((screen, uv)) = script.axes.rafale_touch.take() {
        rafale_taps.write(crate::rafale::RafaleTouch { screen, uv });
    }
    if let Some((panel, n)) = script.axes.panel_osb.take() {
        panel_osbs.write(crate::cockpit3d::physical::PanelOsb(panel, n));
    }
    if let Some((side, slot)) = script.axes.osb.take() {
        match crate::mfd::osb(side, slot, &mfd).map(|o| o.1) {
            Some(crate::mfd::OsbFn::Cmd(c)) => {
                mfd_cmds.write(crate::mfd::MfdCommand(c));
            }
            Some(crate::mfd::OsbFn::Action(a)) => {
                actions.write(ActionEvent(a));
            }
            _ => warn!("script: no function on bezel button {side:?} {slot}"),
        }
    }
    controls.roll = script.axes.roll;
    controls.pitch = script.axes.pitch;
    controls.yaw = script.axes.yaw;
    // A script holds the stick as an analog stick does (not the keyboard's way of flying).
    controls.keys_fly = script.axes.lift.is_some();
    if let Some(lift) = script.axes.lift {
        controls.collective_rate = lift;
    }
    controls.slew = script.axes.slew;
    controls.console_slew = script.axes.slew;
    if script.axes.antenna.is_some() {
        controls.antenna = script.axes.antenna;
    }
    controls.fire |= script.axes.trigger;
    controls.gun |= script.axes.gun;
    controls.mark |= script.axes.mark;
    if let (Some(m), Some(view)) = (script.axes.magnify.take(), view.as_mut()) {
        view.magnify = m;
    }
    controls.talk |= script.axes.talk;
    controls.voice_command |= script.axes.order;
    if script.axes.throttle.is_some() {
        controls.throttle = script.axes.throttle;
    }
}

fn step_name(s: &Step) -> String {
    match s {
        Step::Action(a) => a.clone(),
        Step::Roll(r) => format!("roll={r}"),
        Step::Pitch(p) => format!("pitch={p}"),
        Step::Yaw(y) => format!("yaw={y}"),
        Step::Throttle(t) => format!("throttle={t}"),
        Step::SlewX(x) => format!("slewx={x}"),
        Step::SlewY(y) => format!("slewy={y}"),
        Step::Antenna(a) => format!("antenna={a}"),
        Step::Lift(l) => format!("lift={l}"),
        Step::Press(a) => format!("press={a}"),
        Step::Trigger(t) => format!("trigger={}", *t as u8),
        Step::Gun(t) => format!("gun={}", *t as u8),
        Step::Mark(t) => format!("mark={}", *t as u8),
        Step::ViewZoom(z) => format!("zoom={z}"),
        Step::Talk(t) => format!("talk={}", *t as u8),
        Step::Order(t) => format!("order={}", *t as u8),
        Step::LockPilot(k) => format!("lockpilot={k}"),
        Step::LockTarget(k) => format!("lock={}", if *k == 0 { "primary" } else { "secondary" }),
        Step::Osb(side, slot) => format!("osb={side:?} {slot}"),
        Step::PanelOsb(panel, n) => format!("posb={}:{n}", panel + 1),
        Step::Touch(uv) => format!("touch={}/{}", uv.x, uv.y),
        Step::RafaleTouch(s, uv) => format!("touch={s:?}:{}/{}", uv.x, uv.y),
        Step::Say(t) => format!("say={t}"),
        Step::Radio(k) => match k / 10 {
            1 => format!("radio=a{}", k % 10),
            2 => format!("radio=t{}", k % 10),
            4 => format!("radio=g{}", k % 10),
            _ => format!("radio={k}"),
        },
        Step::Type(t) => format!("type={t}"),
        Step::Crew(c) => format!("crew={}", c.name()),
    }
}

fn log_flight(q: Query<(&Aircraft, &crate::world::WorldPos), With<Player>>, mut last: Local<i32>) {
    let Ok((a, pos)) = q.single() else { return };
    let t = a.time.floor() as i32;
    if t != *last {
        *last = t;
        let (h, p, r) = a.euler();
        println!(
            "t={t:3} kts={:5.1} alt={:6.0} hdg={:5.1} pitch={:+5.1} roll={:+6.1} g={:.2} thr={:3.0} climb={:+6.0} stall={:5.1} ground={} map={:?} ended={:?}{}{}",
            a.knots(),
            a.altitude,
            h.to_degrees(),
            p.to_degrees(),
            r.to_degrees(),
            a.gees / 16.0,
            a.thrust,
            a.climb_rate,
            a.stall_speed / 27.0,
            a.on_ground as u8,
            crate::hud::map_units(pos),
            a.ended,
            // The engine being started or shut down.
            a.cores.iter().enumerate().fold(String::new(), |s, (i, c)| match c {
                Some(c) => {
                    s + &format!(
                        " e{i}: rpm={:.0} temp={:.0} lit={} fault={:?}",
                        c.rpm, c.temp, c.lit, c.fault
                    )
                }
                None => s,
            }) + &a.rotor_drive.map_or(String::new(), |d| {
                format!(" nr={:.0} drive={:.0}", a.rotor_speed() * 100.0, d * 100.0)
            }),
            // The terrain following radar: the height of what lies below, the command.
            a.radar_ground.map_or(String::new(), |g| format!(" radar_ground={g:.0}"))
                + &a.tf_gamma.map_or(String::new(), |g| format!(" tf={:+.1}", g.to_degrees()))
                // The gunner's seat's autopilot: the ground under it, the terrain ahead, the
                // altitude held.
                + &a.terrain_ahead.map_or(String::new(), |t| {
                    format!(
                        " hills={:.0} ahead={:.0}/{:.0} ap={:.0}",
                        a.ground_altitude, t.ground, t.top, a.autopilot_alt
                    )
                })
        );
    }
}
