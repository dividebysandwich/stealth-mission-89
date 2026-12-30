//! The scenes behind the main menu take turns: each is shown for `Shot::seconds`, the first the
//! night on Tabor's apron, the others in a shuffled order; every `LOOK_EVERY` scene changes the
//! weather, the time of day and the theater change. A scene that has to be somewhere else (the
//! apron, the sea by a carrier) moves to a theater of its own under the same sky. The scenes
//! play without sound.
//!
//! `SM89_MENU_SHOT=<name>[,<hours>[,<sky>[,<theater>[,<moon phase>]]]]` holds one scene (screenshots; the
//! names are `Shot::name`'s, the sky one of clear, scattered, broken, overcast, storm);
//! `SM89_MENU_SNAP=<seconds>,...` with `SM89_MENU_SNAP_PNG=<path>` saves `<path>_N.png` at those
//! times of the held scene's first run, then quits. `SM89_MENU_ROLL=<n>` fixes its random choices (its aircraft, weapon, place);
//! `SM89_MENU_SHOT_AT=<start>[,<stop>]` starts it that far in and stops its clock at `stop`
//! (else it plays again from the start at its end). In the browser the shot, its start and the
//! roll are the page's URL parameters of these names.

use bevy::prelude::*;
use stealth_mission::weather::{Roll, Sky as SkyKind, climate};

/// How long each scene is shown (seconds).
pub const SHOT_SECONDS: f32 = 5.0;
/// A scene waits this long at most for its things to be spawned (its theater's scenery).
const MAX_WAIT: f32 = 15.0;
/// The world round the next scene's place is made from this long into a scene (s): not on top
/// of the scene's own first frames.
const PREFETCH_FROM: f32 = 0.8;
/// Before the first scene, under the browser's loading screen (`web_loading.rs`), these play
/// through at `WARM_SPEED`: between them they draw with every kind of material the scenes use
/// (cockpits and their glass, consoles, rotors, weapons' trails and blasts, lights), so their
/// render pipelines are built there and not a scene at a time in front of the player, each a
/// stutter of its own (the browser builds them on the page's thread).
/// `SM89_MENU_WARMUP=1` plays them on the desktop too (with `SM89_MENU_ONE_THEATER`).
const WARM_UP: [Shot; 9] = [
    Shot::Rcs,
    Shot::Helmet,
    Shot::Jp233,
    Shot::CarrierApproach,
    Shot::Strike,
    Shot::Sling,
    Shot::Gunship,
    Shot::Patriot,
    Shot::PodGun,
];
/// How fast the warm-up's scenes play, and their longest step of time (s; the scenes' own is
/// 0.1).
const WARM_SPEED: f32 = 10.0;
const WARM_STEP: f32 = 0.25;

/// The clock's speed while the warm-up's scenes play (`combat::apply_time_accel`): their
/// trails, blasts and smoke keep up with them.
#[derive(Resource)]
pub struct WarmSpeed(pub f32);

/// The weather, the time of day and the theater change every so many scenes.
pub const LOOK_EVERY: usize = 4;

/// The scenes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Shot {
    /// The F-117A on Tabor's apron at night, the tower beside it (the original menu scene).
    Apron,
    /// The carrier against the sun, aircraft and helicopters taking off and landing.
    Carrier,
    /// A red SAM site, its launchers and radar.
    SamSite,
    /// A blue aircraft firing one of its weapons, seen from outside.
    Strike,
    /// The AC-130 orbiting and firing its side guns.
    Gunship,
    /// The Patriot battery's console engaging a target.
    Patriot,
    /// The Gepard's console engaging a target.
    Gepard,
    /// The MH-60R hovering with its dipping sonar down.
    Dip,
    /// The MH-60R's sonar console, its waterfalls showing buoys' contacts.
    Sonar,
    /// The C-5 dropping cargo.
    Airdrop,
    /// A Black Hawk hooking up a crate on its sling and leaving with it.
    Sling,
    /// An interceptor drone, seen from outside.
    Interceptor,
    /// The drone command center's console: an interceptor chasing a Geran.
    DroneChase,
    /// The drone command center's console: an FP-2 diving at a tank column.
    DroneDive,
    /// The F/A-18E's cockpit, close on the MFD steering a SLAM-ER to its target.
    Slam,
    /// The F-16's cockpit, the pilot's head following an enemy fighter, an AIM-9 off the
    /// helmet sight.
    Helmet,
    /// The Tornado in low level flight, seen from outside.
    Tornado,
    /// The Comanche's cockpit, close on the MFD: the pod's picture aiming the gun at a target.
    PodGun,
    /// The Comanche's cockpit, close on the RCS display, maneuvering through SAM-covered land.
    Rcs,
    /// A random aircraft's forward cockpit view while it maneuvers.
    Cockpit,
    /// A random aircraft flying, the camera orbiting close.
    Orbit,
    /// An aircraft on final to a runway, followed by a chase plane.
    Approach,
    /// A Super Hornet on final to the carrier, followed by a chase plane.
    CarrierApproach,
    /// A Tornado laying the JP233's bomblets along a runway.
    Jp233,
    /// A SLAM-ER or a JSOW in flight, the camera round its nose.
    Standoff,
    /// A carrier launch seen from behind the catapult officer.
    Launch,
    /// The Patriot console, close on the radar signal screen as its missile flies.
    Signal,
    /// A Kiowa, an Apache or a Chinook low over the land, following the ground.
    Nap,
    /// The AC-130 gunner's console: the pod's FLIR picture as the guns strike vehicles.
    GunnerConsole,
    /// The A-6's right seat: the radar's picture, the look going over to the pilot's displays.
    Intruder,
    /// The F-14's back seat: the AWG-9 taking aircraft into single target track.
    RioRadar,
    /// The F-14's back seat: the LANTIRN's picture locked on a vehicle.
    RioLantirn,
    /// The F-22's cockpit, close on the middle display: the radar's SAR picture of vehicles,
    /// closer and closer.
    Sar,
    /// The Tornado's back seat low over the land, the terrain page on the middle display.
    Wso,
    /// The F-35C's cockpit in a fight: the panoramic display, then the helmet on an enemy
    /// fighter and a missile at it.
    Lightning,
    /// The Rafale's cockpit in a fight, the pilot's head moving from side to side: the middle
    /// display's picture stays far beyond its lens.
    Rafale,
}

/// Every scene, the apron first.
pub const SHOTS: [Shot; 36] = [
    Shot::Apron,
    Shot::Carrier,
    Shot::SamSite,
    Shot::Strike,
    Shot::Gunship,
    Shot::Patriot,
    Shot::Gepard,
    Shot::Dip,
    Shot::Sonar,
    Shot::Airdrop,
    Shot::Sling,
    Shot::Interceptor,
    Shot::DroneChase,
    Shot::DroneDive,
    Shot::Slam,
    Shot::Helmet,
    Shot::Tornado,
    Shot::PodGun,
    Shot::Rcs,
    Shot::Cockpit,
    Shot::Orbit,
    Shot::Approach,
    Shot::CarrierApproach,
    Shot::Jp233,
    Shot::Standoff,
    Shot::Launch,
    Shot::Signal,
    Shot::Nap,
    Shot::GunnerConsole,
    Shot::Intruder,
    Shot::RioRadar,
    Shot::RioLantirn,
    Shot::Sar,
    Shot::Wso,
    Shot::Lightning,
    Shot::Rafale,
];

/// Where a scene has to be: on Tabor's apron, at sea by the carrier, anywhere.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Tabor,
    Sea,
    Any,
}

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Apron => "apron",
            Shot::Carrier => "carrier",
            Shot::SamSite => "sam",
            Shot::Strike => "strike",
            Shot::Gunship => "gunship",
            Shot::Patriot => "patriot",
            Shot::Gepard => "gepard",
            Shot::Dip => "dip",
            Shot::Sonar => "sonar",
            Shot::Airdrop => "airdrop",
            Shot::Sling => "sling",
            Shot::Interceptor => "interceptor",
            Shot::DroneChase => "chase",
            Shot::DroneDive => "dive",
            Shot::Slam => "slam",
            Shot::Helmet => "helmet",
            Shot::Tornado => "tornado",
            Shot::PodGun => "podgun",
            Shot::Rcs => "rcs",
            Shot::Cockpit => "cockpit",
            Shot::Orbit => "orbit",
            Shot::Approach => "approach",
            Shot::CarrierApproach => "trap",
            Shot::Jp233 => "jp233",
            Shot::Standoff => "standoff",
            Shot::Launch => "launch",
            Shot::Signal => "signal",
            Shot::Nap => "nap",
            Shot::GunnerConsole => "gunner",
            Shot::Intruder => "intruder",
            Shot::RioRadar => "rio",
            Shot::RioLantirn => "lantirn",
            Shot::Sar => "sar",
            Shot::Wso => "wso",
            Shot::Lightning => "f35",
            Shot::Rafale => "rafale",
        }
    }

    /// How long the scene is shown (s): `SHOT_SECONDS`, longer for a slow one.
    pub fn seconds(self) -> f32 {
        match self {
            // A helicopter settling into a hover and lifting a load takes its time.
            Shot::Sling => 7.5,
            // A look that goes from one display to another, a lock, a picture painted three
            // times: each needs its time.
            Shot::Intruder => 8.5,
            Shot::RioRadar => 9.0,
            Shot::RioLantirn => 8.5,
            Shot::Sar => 9.0,
            Shot::Wso => 7.0,
            Shot::Lightning | Shot::Rafale => 7.5,
            _ => SHOT_SECONDS,
        }
    }

    pub fn place(self) -> Place {
        match self {
            Shot::Apron => Place::Tabor,
            Shot::Carrier | Shot::Dip | Shot::CarrierApproach | Shot::Launch => Place::Sea,
            _ => Place::Any,
        }
    }
}

/// The theater on which the apron stands.
pub const TABOR_THEATER: &str = "central_europe";
/// The theaters with a carrier.
pub const SEA_THEATERS: [&str; 8] = [
    "libya",
    "persian_gulf",
    "north_cape",
    "vietnam",
    "middle_east",
    "desert_storm",
    "cuba",
    "korea",
];

impl Look {
    /// A night without the moon, all but black: the scenes are seen through night vision
    /// goggles.
    pub fn dark(&self) -> bool {
        let night = !(5.0..19.5).contains(&self.hours.rem_euclid(24.0));
        !self.classic && night && crate::sky::illumination(self.phase) < 0.1
    }
}

/// What a block of scenes shares: the theater, the local time and the moon's phase, the
/// weather. `classic` is the original night on the apron (the classic palette, held still).
#[derive(Clone, Debug)]
pub struct Look {
    pub theater: &'static str,
    pub hours: f64,
    pub phase: f64,
    pub weather: stealth_mission::Weather,
    pub classic: bool,
}

impl Look {
    /// The original scene's: a clear night with a full moon on Tabor's apron.
    fn classic() -> Self {
        Look {
            theater: TABOR_THEATER,
            hours: 23.0,
            phase: 0.5,
            weather: stealth_mission::Weather::default(),
            classic: true,
        }
    }

    /// A random time of day and weather on `theater`: mostly by day, now and then at dawn or
    /// dusk or by night (under a moon at least half full, so the scene shows).
    fn roll(
        theater: &'static str,
        sky: Option<SkyKind>,
        hours: Option<f64>,
        phase: Option<f64>,
    ) -> Self {
        let hours = hours.unwrap_or_else(|| match rand::random_range(0..10) {
            0..5 => rand::random_range(8.0..16.5),
            5 => rand::random_range(6.2..7.2),
            6 | 7 => rand::random_range(17.0..18.3),
            _ => rand::random_range(20.5..27.0) % 24.0,
        });
        // A bright moon mostly; now and then a new moon's dark night (seen through the
        // goggles, `dark`).
        let phase = phase.unwrap_or_else(|| {
            if rand::random_range(0..4) == 0 {
                rand::random_range(-0.04..0.04f64).rem_euclid(1.0)
            } else {
                rand::random_range(0.3..0.7)
            }
        });
        let index = stealth_formats::ALL_THEATERS.iter().position(|&t| t == theater).unwrap_or(0);
        // The rolled weather, less often the storms and overcasts that hide the scene.
        let sky = sky.unwrap_or_else(|| {
            [SkyKind::Clear, SkyKind::Clear, SkyKind::Scattered, SkyKind::Scattered]
                .into_iter()
                .chain(SkyKind::ALL)
                .nth(rand::random_range(0..4 + SkyKind::ALL.len()))
                .unwrap_or(SkyKind::Clear)
        });
        let (weather, _) = stealth_mission::Weather::roll(
            rand::random(),
            &Roll {
                theater: index,
                month: climate::month(index, stealth_mission::Era::default()),
                hour: hours as f32,
                sky: Some(sky),
                ..Default::default()
            },
        );
        Look { theater, hours, phase, weather, classic: false }
    }
}

/// Which scene is on, for how long, what comes next and the block's look.
#[derive(Resource)]
pub struct Director {
    pub shot: Shot,
    /// Seconds into the scene.
    pub t: f32,
    /// The scene's things are spawned (its systems spawn them while this is false).
    pub spawned: bool,
    /// A random number for the scene's choices (aircraft, weapon, side).
    pub roll: u32,
    pub look: Look,
    /// The look changed: the theater, the palette and the sky follow it.
    pub look_changed: bool,
    order: Vec<Shot>,
    next: usize,
    /// The next scene, its look and its random number, decided ahead (`next_scene`).
    ahead: Option<(Shot, Option<(Look, bool)>, u32)>,
    /// Scene changes so far, and the looks rolled.
    changes: usize,
    pub looks: usize,
    /// One scene held (`SM89_MENU_SHOT`, played again and again; in the headset the apron).
    held: bool,
    /// The held scene's start and where its clock stops (`SM89_MENU_SHOT_AT`).
    from: f32,
    stop: Option<f32>,
    /// The warm-up's scenes are playing (`WARM_UP`); those still to come, the last first, and
    /// the scene that comes after them, the first one shown.
    warming: bool,
    warm: Vec<Shot>,
    first: Shot,
}

impl Director {
    /// The desktop's scenes, in turn; in the headset only the apron.
    pub fn new(vr: bool) -> Self {
        if let Some(d) = Self::held() {
            return d;
        }
        let mut d = Director {
            shot: Shot::Apron,
            t: 0.0,
            spawned: false,
            roll: rand::random(),
            look: Look::classic(),
            look_changed: true,
            order: Vec::new(),
            next: 1,
            ahead: None,
            changes: 0,
            looks: 0,
            held: vr,
            from: 0.0,
            stop: None,
            warming: false,
            warm: Vec::new(),
            first: Shot::Apron,
        };
        d.order = cycle();
        // On one theater the apron isn't there: the cycle's first scene, under a look of its
        // own.
        if let Some(t) = one_theater() {
            d.shot = d.order[0];
            d.look = Look::roll(t, None, None, None);
            // The warm-up's scenes before it.
            if !vr && warm_up() {
                d.first = d.shot;
                d.warm = WARM_UP.iter().rev().copied().filter(|s| fits(s.place(), t)).collect();
                if let Some(s) = d.warm.pop() {
                    d.shot = s;
                    d.warming = true;
                }
            }
        }
        d.ahead = Some(d.next_scene());
        d
    }

    fn held() -> Option<Self> {
        let v = test_var("SM89_MENU_SHOT")?;
        let mut it = v.split(',');
        let name = it.next()?.trim();
        let shot = SHOTS.into_iter().find(|s| s.name() == name)?;
        let hours = it.next().and_then(|h| h.trim().parse().ok());
        let sky = it.next().and_then(|s| {
            SkyKind::ALL.into_iter().find(|k| format!("{k:?}").eq_ignore_ascii_case(s.trim()))
        });
        let theater = it
            .next()
            .and_then(|t| stealth_formats::ALL_THEATERS.into_iter().find(|&x| x == t.trim()));
        let phase = it.next().and_then(|p| p.trim().parse().ok());
        let look = if shot == Shot::Apron && hours.is_none() {
            Look::classic()
        } else {
            let theater = theater.unwrap_or_else(|| theater_for(shot.place()));
            Look::roll(theater, sky, hours, phase)
        };
        let at = test_var("SM89_MENU_SHOT_AT").unwrap_or_default();
        let mut at = at.split(',').map(|t| t.trim().parse::<f32>().ok());
        let from = at.next().flatten().unwrap_or(0.0);
        let stop = at.next().flatten();
        // `SM89_MENU_ROLL=<n>`: the scene's random choices.
        let roll = test_var("SM89_MENU_ROLL").and_then(|r| r.parse().ok());
        Some(Director {
            shot,
            t: from,
            spawned: false,
            roll: roll.unwrap_or_else(rand::random),
            look,
            look_changed: true,
            order: vec![shot],
            next: 0,
            ahead: None,
            changes: 0,
            looks: 0,
            held: true,
            from,
            stop,
            warming: false,
            warm: Vec::new(),
            first: shot,
        })
    }

    /// The scene's clock back to its start (`SM89_MENU_SHOT_AT`'s for a held one).
    pub fn restart(&mut self) {
        self.t = self.from;
    }

    /// The scene `shot` is on.
    pub fn on(&self, shot: Shot) -> bool {
        self.shot == shot
    }

    /// A random choice among `n`, the scene's own.
    pub fn pick(&self, n: usize) -> usize {
        (self.roll as usize) % n.max(1)
    }

    /// While the warm-up's scenes play (`WARM_UP`): how many are done, of how many.
    /// (The browser's loading screen and `--menu-video`.)
    pub fn warming(&self) -> Option<(usize, usize)> {
        let all = WARM_UP.len();
        self.warming.then(|| (all.saturating_sub(self.warm.len() + 1), all))
    }

    /// Steps the clock; at a scene's end the next one comes (and every `LOOK_EVERY` a new look).
    /// True when the scene changed.
    fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        if let Some(stop) = self.stop {
            self.t = self.t.min(stop);
        }
        // A scene waiting for its ground (`Stage::ready`) gets its time once it is there.
        let waiting = !self.spawned && self.t < MAX_WAIT;
        if self.t < self.shot.seconds() || waiting {
            return false;
        }
        if self.held && self.shot == Shot::Apron {
            // The apron's things live on (in the headset it is the only scene).
            return false;
        }
        if self.warming {
            // The warm-up's next scene, after its last the first one shown.
            self.t = 0.0;
            self.spawned = false;
            self.roll = rand::random();
            match self.warm.pop() {
                Some(s) => self.shot = s,
                None => {
                    self.shot = self.first;
                    self.warming = false;
                }
            }
            return true;
        }
        if self.held {
            // Again from the start.
            self.t = self.from;
            self.spawned = false;
            if test_var("SM89_MENU_ROLL").is_none() {
                self.roll = rand::random();
            }
            return true;
        }
        self.t = 0.0;
        self.spawned = false;
        let (shot, look, roll) = self.ahead.take().unwrap_or_else(|| self.next_scene());
        self.shot = shot;
        self.roll = roll;
        self.next += 1;
        self.changes += 1;
        if let Some((look, new)) = look {
            self.look = look;
            self.looks += new as usize;
            self.look_changed = true;
        }
        self.ahead = Some(self.next_scene());
        true
    }

    /// The scene after this one, if it changes its look (and whether it is a new one, not
    /// only another theater) and its random number: decided a scene ahead, so its theater's
    /// scenery and the world round its place can be made meanwhile.
    fn next_scene(&mut self) -> (Shot, Option<(Look, bool)>, u32) {
        if self.next >= self.order.len() {
            self.order = cycle();
            self.next = 0;
        }
        let shot = self.order[self.next];
        let place = shot.place();
        let look = if (self.changes + 1).is_multiple_of(LOOK_EVERY) {
            Some((Look::roll(theater_for(place), None, None, None), true))
        } else if !fits(place, self.look.theater) {
            let mut l = self.look.clone();
            l.theater = theater_for(place);
            l.classic = false;
            Some((l, false))
        } else {
            None
        };
        (shot, look, rand::random())
    }

    /// The theater the next scene will be on.
    pub fn upcoming_theater(&self) -> &'static str {
        match &self.ahead {
            Some((_, Some((l, _)), _)) => l.theater,
            _ => self.look.theater,
        }
    }

    /// The next scene and its random number, once this one has played for `PREFETCH_FROM`
    /// and if the next is on this theater: the world round its place is made ahead.
    fn upcoming(&self) -> Option<(Shot, u32)> {
        let &(shot, ref look, roll) = self.ahead.as_ref()?;
        let here = look.as_ref().is_none_or(|(l, _)| l.theater == self.look.theater);
        (here && !self.warming && self.spawned && self.t >= PREFETCH_FROM).then_some((shot, roll))
    }
}

/// One turn of every scene: the apron first, the others shuffled; on one theater
/// (`one_theater`) those that can be there, all shuffled.
fn cycle() -> Vec<Shot> {
    if let Some(t) = one_theater() {
        let mut order: Vec<Shot> = SHOTS.into_iter().filter(|s| fits(s.place(), t)).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, rand::random_range(0..=i));
        }
        return order;
    }
    let mut order: Vec<Shot> = SHOTS.to_vec();
    for i in (2..order.len()).rev() {
        order.swap(i, rand::random_range(1..=i));
    }
    order
}

/// The warm-up's scenes are played (`WARM_UP`): in the browser, for a menu video
/// (`--menu-video`, not recorded), and with `SM89_MENU_WARMUP`.
/// Once a run: back from a flight the pipelines are there, and no loading screen hides the
/// scenes racing through.
fn warm_up() -> bool {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    (cfg!(target_arch = "wasm32")
        || crate::menu_video::asked()
        || std::env::var_os("SM89_MENU_WARMUP").is_some())
        && !DONE.swap(true, std::sync::atomic::Ordering::Relaxed)
}

/// In the browser the scenes stay on one theater, a carrier's picked at random: its scenery
/// is laid out once (on the main thread there, which takes seconds). `SM89_MENU_ONE_THEATER=1`
/// does the same elsewhere.
pub fn one_theater() -> Option<&'static str> {
    static ONE: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    *ONE.get_or_init(|| {
        let one =
            cfg!(target_arch = "wasm32") || std::env::var_os("SM89_MENU_ONE_THEATER").is_some();
        // A held scene's theater (`SM89_MENU_SHOT`'s fourth field), else a random one.
        let held = test_var("SM89_MENU_SHOT").and_then(|v| {
            let t = v.split(',').nth(3)?.trim().to_string();
            SEA_THEATERS.into_iter().find(|&x| x == t)
        });
        one.then(|| held.unwrap_or_else(|| SEA_THEATERS[rand::random_range(0..SEA_THEATERS.len())]))
    })
}

/// A test aid's setting: the environment variable, in the browser the page's URL parameter of
/// that name (`?SM89_MENU_SHOT=dip,13,clear,libya`).
fn test_var(name: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return crate::multiplayer_menu::page_parameter(name);
    #[cfg(not(target_arch = "wasm32"))]
    std::env::var(name).ok()
}

/// A scene `place`d so can be shown on `theater`.
fn fits(place: Place, theater: &str) -> bool {
    match place {
        Place::Tabor => theater == TABOR_THEATER,
        Place::Sea => SEA_THEATERS.contains(&theater),
        Place::Any => true,
    }
}

/// A theater for a scene: Tabor's for the apron, one with a carrier for a scene at sea, else
/// any.
fn theater_for(place: Place) -> &'static str {
    if let Some(t) = one_theater() {
        return t;
    }
    match place {
        Place::Tabor => TABOR_THEATER,
        Place::Sea => SEA_THEATERS[rand::random_range(0..SEA_THEATERS.len())],
        Place::Any => {
            let all = stealth_formats::ALL_THEATERS;
            all[rand::random_range(0..all.len())]
        }
    }
}

/// Steps the director; at a change the last scene's things go.
pub fn direct(
    mut commands: Commands,
    time: Res<Time>,
    mut director: ResMut<Director>,
    things: Query<Entity, With<super::ShotEntity>>,
    mut trails: ResMut<crate::trails::Trails>,
    mut blasts: ResMut<crate::explosions::Explosions>,
    speed: Option<Res<WarmSpeed>>,
) {
    // The warm-up's scenes play fast (the clock runs at `WarmSpeed`); one waiting for its
    // things waits as long as any.
    let dt = match (director.warming, &speed) {
        (true, Some(_)) if director.spawned => time.delta_secs().min(WARM_STEP),
        (_, Some(s)) => (time.delta_secs() / s.0).min(0.1),
        _ => time.delta_secs().min(0.1),
    };
    if director.warming != speed.is_some() {
        if director.warming {
            commands.insert_resource(WarmSpeed(WARM_SPEED));
        } else {
            commands.remove_resource::<WarmSpeed>();
        }
    }
    if director.step(dt) {
        let l = &director.look;
        let scene = format!(
            "menu scene: {} on {} at {:.1} h, {:?}",
            director.shot.name(),
            l.theater,
            l.hours,
            l.weather.sky
        );
        // In the log when profiling (the browser's has no debug level): whose hitch it is.
        if crate::profile::config().is_some() {
            info!("{scene}");
        } else {
            debug!("{scene}");
        }
        // (Some hang under others and go with them.)
        for e in &things {
            commands.entity(e).try_despawn();
        }
        trails.clear(&mut commands);
        blasts.clear = true;
    }
}

/// Run condition: the scene `shot` is on.
pub fn shot_on(shot: Shot) -> impl Fn(Option<Res<Director>>) -> bool + Clone {
    move |d: Option<Res<Director>>| d.is_some_and(|d| d.on(shot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_comes_once_a_cycle_the_apron_first() {
        for _ in 0..200 {
            let order = cycle();
            assert_eq!(order.len(), SHOTS.len());
            assert_eq!(order[0], Shot::Apron);
            for s in SHOTS {
                assert_eq!(order.iter().filter(|&&o| o == s).count(), 1);
            }
        }
    }

    #[test]
    fn a_scene_waits_for_its_things_but_not_for_ever() {
        let mut d = Director::new(false);
        d.held = false;
        let first = d.shot;
        assert!(!d.step(SHOT_SECONDS));
        assert_eq!(d.shot, first);
        assert!(d.step(MAX_WAIT));
        assert_ne!(d.shot, first);
    }

    #[test]
    fn the_next_scene_and_its_roll_are_decided_a_scene_ahead() {
        let mut d = Director::new(false);
        d.held = false;
        for _ in 0..50 {
            d.spawned = true;
            // Nothing is made ahead in a scene's first moments, nor before it is spawned.
            assert_eq!(d.upcoming(), None);
            d.t = PREFETCH_FROM;
            let (shot, _, roll) = d.ahead.clone().expect("decided ahead");
            let same_theater = d.upcoming_theater() == d.look.theater;
            assert_eq!(d.upcoming(), same_theater.then_some((shot, roll)));
            assert!(d.step(d.shot.seconds()));
            assert_eq!((d.shot, d.roll), (shot, roll));
        }
    }

    #[test]
    fn the_weather_changes_every_four_scenes_and_each_scene_is_in_its_place() {
        let mut d = Director::new(false);
        d.held = false;
        for n in 1..=100 {
            let looks = d.looks;
            // The scene's things are there (else it waits for them).
            d.spawned = true;
            assert!(d.step(d.shot.seconds()));
            assert_eq!(d.looks - looks, (n % LOOK_EVERY == 0) as usize, "scene {n}");
            assert!(fits(d.shot.place(), d.look.theater), "{:?} on {}", d.shot, d.look.theater);
        }
    }
}

/// The test aid's screenshots (`SM89_MENU_SNAP`): the times left and the next number.
pub fn snap(
    mut commands: Commands,
    director: Res<Director>,
    mut left: Local<Option<(Vec<f32>, usize, f32)>>,
    mut exit: MessageWriter<AppExit>,
) {
    let (times, n, wait) = left.get_or_insert_with(|| {
        let v = std::env::var("SM89_MENU_SNAP").unwrap_or_default();
        (v.split(',').filter_map(|t| t.trim().parse().ok()).collect(), 0, 0.0)
    });
    let Ok(path) = std::env::var("SM89_MENU_SNAP_PNG") else { return };
    if times.is_empty() {
        // A moment for the last one to be written.
        if *n > 0 {
            *wait += 1.0;
            if *wait > 30.0 {
                exit.write(AppExit::Success);
            }
        }
        return;
    }
    if director.t >= times[0] {
        times.remove(0);
        *n += 1;
        let file = format!("{}_{:02}.png", path.trim_end_matches(".png"), *n);
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(file));
    }
}

/// The next scene's theater's scenery is made ahead.
pub fn prefetch(
    mut commands: Commands,
    director: Res<Director>,
    want: Option<Res<crate::scenery::SceneryPrefetch>>,
) {
    let next = director.upcoming_theater();
    if want.is_none_or(|w| w.0 != next) {
        commands.insert_resource(crate::scenery::SceneryPrefetch(next.to_string()));
    }
}

/// The world round the next scene's place (its tile objects, the scenery's buildings and
/// trees) is made ahead, a little a frame (`StreamSites::ahead`): the cut finds it there
/// instead of making it all in its first frames, which stuttered (in the browser above all,
/// where it is all one thread's work).
pub fn prefetch_site(
    director: Res<Director>,
    theater: Option<Res<crate::world::Theater>>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    papi: Option<Res<crate::scenery::PapiSites>>,
    mut sites: ResMut<crate::world::StreamSites>,
    mut found: Local<Option<(Shot, u32)>>,
) {
    // (Kept after the cut until the scene after is looked at: the place is the view's then.)
    let Some(next) = director.upcoming() else { return };
    if *found == Some(next) || theater.as_ref().is_none_or(|t| t.id != director.look.theater) {
        return;
    }
    // The clearings are the scenery's: the scenes wait for it too.
    if scenery.is_none() {
        return;
    }
    *found = Some(next);
    let at =
        super::stage::site(next.0, next.1, theater.as_deref(), scenery.as_deref(), papi.as_deref());
    sites.ahead = Some(at);
}
