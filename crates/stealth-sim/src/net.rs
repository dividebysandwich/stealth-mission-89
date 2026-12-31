//! Replication for networked coop: the host's simulation in pieces a client's copy (a
//! *mirror*, never stepped) is kept up to date with.
//!
//! * [`WorldFast`]: what moves, every frame for everybody (aircraft, missiles, enemy rounds,
//!   smoke, busy guns, the pilots' aircraft), complete each time, so a lost one costs nothing.
//! * [`WorldSlow`]: what changes now and then (objects, the air defence units, campaign
//!   flight records, new shells), as changes against what the client has been sent: it goes
//!   on a reliable channel. [`SlowBase`] is the host's record of a client's copy.
//! * [`PilotSnap`]: a pilot's own state for his client (damage, stores, locks, lights,
//!   objectives); the client keeps its own flight model's position, attitude and views. It
//!   only changes now and then, so the server sends it when it does ([`PilotTick`] is the
//!   little of it that changes all the time).
//!
//! A server sends the moving world a few times a second, not every frame; a client shows it a
//! little behind and interpolates. Far away pilots may be left out of a frame
//! ([`WorldFast::present`] lists them all): the mirror keeps them as they were.
//!
//! The shells fly on on the mirror ([`Sim::mirror_frame`]); hits are the host's business,
//! but for the player's own gun rounds: those the mirror flies, and reports their hits
//! (`claims`).

use serde::{Deserialize, Serialize};

use crate::aaa::{Fine, GroundUnit, Shell};
use crate::campaign::{AiMissile, CampaignFlight};
use crate::ground::GroundState;
use crate::station::DefenceState;
use crate::types::*;
use crate::{ENEMY_SLOTS, PILOT_SLOTS, Pilot, PlayerView, Sim};

/// Another pilot's aircraft as everyone sees it (on the wire as a compact [`RemoteWire`]:
/// there may be 64 of them in every frame).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(into = "RemoteWire", from = "RemoteWire")]
pub struct RemotePilot {
    pub id: u8,
    pub view: PlayerView,
    /// When `view` is from on his clock, and its exact position.
    pub mark: ReportMark,
    pub gear_up: bool,
    pub on_ground: bool,
    /// Bay doors 0 (closed) .. 2 (open).
    pub door_anim: i32,
    /// The aircraft type: the real F-117A (no cannon), and weapons outside (F-16).
    pub lockheed: bool,
    pub external_stores: bool,
    /// A helicopter (UH-60A), an attack helicopter (AH-1Z).
    pub helicopter: bool,
    pub gunship: bool,
    /// The Tornado IDS (with `external_stores`).
    pub tornado: bool,
    /// The A-10 (with `external_stores`).
    pub a10: bool,
    /// The RAH-66 (with `helicopter` and `gunship`).
    pub comanche: bool,
    /// The AV-8B (with `external_stores`), and its nozzle angle down from aft (degrees).
    pub harrier: bool,
    pub nozzle: u8,
    /// The OH-58D (with `helicopter` and `external_stores`), and its pylons as its model shows
    /// them (`Sim::pylon_looks`).
    pub kiowa: bool,
    pub pylons: [u8; 2],
    /// A jet's or the AH-64's stores (with `external_stores`, not another helicopter): per station the weapon type
    /// (255 none) and the rounds left on it, as its model hangs them.
    pub stores: Vec<(u8, u8)>,
    /// The CH-47 (with `helicopter`).
    pub chinook: bool,
    /// The F-22A (weapons in bays).
    pub raptor: bool,
    /// The C-5 Galaxy.
    pub galaxy: bool,
    /// The AC-130 gunship.
    pub spectre: bool,
    /// The AH-64 Apache (with `gunship`).
    pub apache: bool,
    /// The MH-60R Seahawk (with `helicopter`).
    pub seahawk: bool,
    /// The F/A-18E.
    pub hornet: bool,
    /// The EA-18G Growler (with `hornet`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub growler: bool,
    /// The A-6 Intruder (with `external_stores`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub intruder: bool,
    /// The F-14B Tomcat (with `external_stores`), and its wings' sweep (0 forward .. 255 back).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tomcat: bool,
    #[serde(default)]
    pub sweep: u8,
    /// The F-111F Aardvark (with `external_stores` and `tornado`, whose low-level flying and
    /// second seat it shares); its wings' sweep in `sweep` too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aardvark: bool,
    /// The F-4E Phantom II (with `external_stores`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub phantom: bool,
    /// The F-15E Strike Eagle (with `external_stores`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strike_eagle: bool,
    /// The F-35C Lightning II (with `external_stores` when its wing pylons are loaded).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lightning: bool,
    /// The Rafale (with `external_stores`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rafale: bool,
    /// The Typhoon (with `external_stores`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub typhoon: bool,
    pub gun_firing: bool,
    /// Where his turret points while it fires (BAM heading, pitch), else along the nose.
    pub gun_aim: Option<(i32, i32)>,
    pub burning: bool,
    /// Damage smoke: 0 none, 1 light, 2 heavy (badly hit), 3 on fire.
    pub smoke: u8,
    /// On a carrier's catapult: the catapult and the launch's phase (`catapult::report`; 0
    /// none).
    pub catapult: u8,
    /// Ejected: the parachute (map x, map y, alt).
    pub chute: Option<(i32, i32, i32)>,
    /// His weapons in flight: slot, projectile record.
    pub missiles: Vec<(u8, Projectile)>,
    /// His countermeasures.
    pub cms: [Countermeasure; 4],
}

/// [`RemotePilot`] as a sequence without field names: id, view (wx, wy, mx, my, alt, view_z,
/// heading, pitch, roll, velocity, knots, climb), flags (gear up, on the ground, F-117A as it
/// was, external stores, gun firing, burning, damage smoke in two bits, helicopter, gunship, Tornado,
/// A-10, RAH-66, AV-8B, OH-58D, CH-47),
/// bay doors, parachute, missiles by slot, the live countermeasures by slot, the turret's aim,
/// the nozzle angle, the OH-58D's pylons (left in the low four bits), a jet's stores, more
/// aircraft types (bit 0 the F-22A, bit 1 the C-5, bit 2 the AC-130, bit 3 the AH-64, bit 4
/// the MH-60R, bit 5 the F/A-18E, bit 6 the EA-18G, bit 7 the A-6), the catapult launch, still
/// more aircraft types (bit 0 the F-14B, bit 1 the F-111F, bit 2 the F-4E, bit 3 the F-15E,
/// bit 4 the F-35C), a swing wing's sweep, the report's mark (frame, rest of the position, age).

#[derive(Serialize, Deserialize)]
struct RemoteWire(
    u8,
    [i32; 12],
    u16,
    i32,
    Option<(i32, i32, i32)>,
    Vec<(u8, Projectile)>,
    Vec<(u8, Countermeasure)>,
    #[serde(default)] Option<(i32, i32)>,
    #[serde(default)] u8,
    #[serde(default)] u8,
    #[serde(default)] Vec<(u8, u8)>,
    #[serde(default)] u8,
    #[serde(default)] u8,
    #[serde(default)] u8,
    #[serde(default)] u8,
    #[serde(default)] (u32, [i16; 3], u8),
);

impl From<RemotePilot> for RemoteWire {
    fn from(p: RemotePilot) -> Self {
        let v = p.view;
        let flags =
            [p.gear_up, p.on_ground, p.lockheed, p.external_stores, p.gun_firing, p.burning]
                .iter()
                .enumerate()
                .fold(0u16, |f, (k, &b)| f | (b as u16) << k)
                | (p.smoke.min(3) as u16) << 6
                | (p.helicopter as u16) << 8
                | (p.gunship as u16) << 9
                | (p.tornado as u16) << 10
                | (p.a10 as u16) << 11
                | (p.comanche as u16) << 12
                | (p.harrier as u16) << 13
                | (p.kiowa as u16) << 14
                | (p.chinook as u16) << 15;
        RemoteWire(
            p.id,
            [
                v.wx, v.wy, v.mx, v.my, v.alt, v.view_z, v.heading, v.pitch, v.roll, v.velocity,
                v.knots, v.climb,
            ],
            flags,
            p.door_anim,
            p.chute,
            p.missiles,
            (0..4u8)
                .filter(|&k| p.cms[k as usize].ttl != 0)
                .map(|k| (k, p.cms[k as usize]))
                .collect(),
            p.gun_aim.filter(|_| p.gun_firing),
            p.nozzle,
            p.pylons[0].min(15) | p.pylons[1].min(15) << 4,
            p.stores,
            p.raptor as u8
                | (p.galaxy as u8) << 1
                | (p.spectre as u8) << 2
                | (p.apache as u8) << 3
                | (p.seahawk as u8) << 4
                | (p.hornet as u8) << 5
                | (p.growler as u8) << 6
                | (p.intruder as u8) << 7,
            p.catapult,
            p.tomcat as u8
                | (p.aardvark as u8) << 1
                | (p.phantom as u8) << 2
                | (p.strike_eagle as u8) << 3
                | (p.lightning as u8) << 4
                | (p.rafale as u8) << 5
                | (p.typhoon as u8) << 6,
            p.sweep,
            (p.mark.frame, p.mark.rest, p.mark.age),
        )
    }
}

impl From<RemoteWire> for RemotePilot {
    fn from(w: RemoteWire) -> Self {
        let RemoteWire(
            id,
            v,
            flags,
            door_anim,
            chute,
            missiles,
            live,
            gun_aim,
            nozzle,
            pylons,
            stores,
            kinds,
            catapult,
            kinds2,
            sweep,
            (frame, rest, age),
        ) = w;
        let [wx, wy, mx, my, alt, view_z, heading, pitch, roll, velocity, knots, climb] = v;
        let bit = |k: u8| flags & (1 << k) != 0;
        let mut cms = [Countermeasure::default(); 4];
        for (k, c) in live {
            if let Some(slot) = cms.get_mut(k as usize) {
                *slot = c;
            }
        }
        RemotePilot {
            id,
            view: PlayerView {
                wx,
                wy,
                mx,
                my,
                alt,
                view_z,
                heading,
                pitch,
                roll,
                velocity,
                knots,
                climb,
                // Not sent: no low-level cover from the radars.
                height: alt,
            },
            mark: ReportMark { frame, rest, age },
            gear_up: bit(0),
            on_ground: bit(1),
            door_anim,
            lockheed: bit(2),
            external_stores: bit(3),
            gun_firing: bit(4),
            burning: bit(5),
            smoke: (flags >> 6) as u8 & 3,
            helicopter: bit(8),
            gunship: bit(9),
            tornado: bit(10),
            a10: bit(11),
            comanche: bit(12),
            harrier: bit(13),
            nozzle,
            kiowa: bit(14),
            pylons: [pylons & 15, pylons >> 4],
            stores,
            chinook: bit(15),
            raptor: kinds & 1 != 0,
            galaxy: kinds & 2 != 0,
            spectre: kinds & 4 != 0,
            apache: kinds & 8 != 0,
            seahawk: kinds & 16 != 0,
            hornet: kinds & 32 != 0,
            growler: kinds & 64 != 0,
            intruder: kinds & 128 != 0,
            tomcat: kinds2 & 1 != 0,
            aardvark: kinds2 & 2 != 0,
            phantom: kinds2 & 4 != 0,
            strike_eagle: kinds2 & 8 != 0,
            lightning: kinds2 & 16 != 0,
            rafale: kinds2 & 32 != 0,
            typhoon: kinds2 & 64 != 0,
            sweep,
            gun_aim,
            catapult,
            chute,
            missiles,
            cms,
        }
    }
}

/// Pilot `id`'s of a mirror's `drawn_shifts`.
fn shift_of(shifts: &[(u8, (i32, i32, i32))], id: u8) -> (i32, i32, i32) {
    shifts.iter().find(|s| s.0 == id).map_or((0, 0, 0), |s| s.1)
}

impl Sim {
    /// A mirror's: how far (world units: east, north, up) each other pilot's aircraft is drawn
    /// from where the host's frame shown has it (he is drawn where he is by now). His rounds
    /// leave him there, and the player's own hit him there.
    pub fn set_drawn_shifts(&mut self, shifts: Vec<(u8, (i32, i32, i32))>) {
        self.drawn_shifts = shifts;
    }

    pub(crate) fn drawn_shift(&self, id: u8) -> (i32, i32, i32) {
        shift_of(&self.drawn_shifts, id)
    }
}

/// What moves, as of one frame.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldFast {
    pub frame: i32,
    pub mission_tick: i32,
    pub tick_frames: i32,
    pub alarm_timer: i32,
    pub alarm_pilot: u8,
    pub reference: (i32, i32, i32),
    pub flights_len: u16,
    /// Existing flight units with the pilot each goes for.
    pub flights: Vec<(u16, FlightUnit, u8)>,
    /// Live enemy missiles with the pilot each goes for.
    pub enemy: Vec<(u8, Projectile, u8)>,
    pub enemy_rounds: Vec<Bullet>,
    pub smoke: Vec<(u8, Smoke)>,
    pub smoke_src: i32,
    pub wreck: Wreck,
    pub flash: Flash,
    /// Air defence units aiming or firing: index, azimuth, elevation, burst, tracking.
    pub aaa_busy: Vec<(u16, f32, f32, i32, bool)>,
    /// The vehicles of the convoys on the move: index, position.
    #[serde(default)]
    pub moving: Vec<(u16, Fine)>,
    pub ai_missiles: Vec<AiMissile>,
    /// The AI aircraft's flares and chaff in the air: flight unit, slot, cartridge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ai_cms: Vec<(u16, u8, crate::ai_flight::AiCm)>,
    /// The CBU-105s' submunitions and skeets on their way down.
    #[serde(default, skip_serializing_if = "crate::sfw::Sfw::is_empty")]
    pub sfw: crate::sfw::Sfw,
    /// The submarine hunt as the crews see it (no submarines).
    #[serde(default, skip_serializing_if = "crate::asw::Asw::is_empty")]
    pub asw: crate::asw::Asw,
    /// The fleet's close-in defence: its mounts and their tracers.
    #[serde(default, skip_serializing_if = "crate::naval::Naval::is_empty")]
    pub naval: crate::naval::Naval,
    /// The paratroopers in the air and on the ground.
    #[serde(default, skip_serializing_if = "crate::paradrop::Paradrop::is_empty")]
    pub paradrop: crate::paradrop::Paradrop,
    /// The JP233s at work, their submunitions in the air and mines on the ground.
    #[serde(
        default,
        with = "crate::jp233::wire",
        skip_serializing_if = "crate::jp233::Jp233::is_empty"
    )]
    pub jp233: crate::jp233::Jp233,
    /// The 70 mm rockets in flight.
    #[serde(default, skip_serializing_if = "crate::rockets::Rockets::is_empty")]
    pub rockets: crate::rockets::Rockets,
    pub pilots: Vec<RemotePilot>,
    /// Every pilot in the world; those not in `pilots` this time are as they were.
    #[serde(default)]
    pub present: Vec<u8>,
}

/// What changed now and then.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldSlow {
    /// Changed objects: index, record, shape drawn, pilot it is bound to, recon intelligence,
    /// engaging AI aircraft.
    pub objects: Vec<(u16, GroundObject, i32, u8, bool, bool)>,
    /// The air defence list's length (units come and go with captures).
    pub aaa_len: u32,
    /// Changed units (without their aim): index, record, friendly.
    pub aaa: Vec<(u16, GroundUnit, bool)>,
    /// Campaign flight records that changed: unit, record (None: freed).
    pub campaign_flights: Vec<(u16, Option<CampaignFlight>)>,
    /// The tile damage list (only when a client joins; the events keep it after that).
    pub tiles: Option<Vec<TileDamage>>,
    /// Shells fired since the last message (air defences at the pilots, the AI at the AI).
    pub shells: Vec<Shell>,
    pub ai_shells: Vec<Shell>,
    /// The manned consoles and the defence's stocks, and every air defence unit's rounds
    /// ready (when they changed; refills in whole seconds).
    #[serde(default)]
    pub defence: Option<(DefenceState, Vec<i32>)>,
    /// The ground war without the convoys' driving (when it changed).
    #[serde(default)]
    pub ground: Option<GroundState>,
    /// The friendly side's air picture (when it changed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air: Option<crate::air_picture::AirPicture>,
}

/// The host's record of what a client has been sent of the slow state.
#[derive(Debug, Clone, Default)]
pub struct SlowBase {
    objects: Vec<(GroundObject, i32, u8, bool, bool)>,
    aaa: Vec<(GroundUnit, bool)>,
    campaign_flights: Vec<Option<CampaignFlight>>,
    defence: Option<(DefenceState, Vec<i32>)>,
    ground: Option<GroundState>,
    air: Option<crate::air_picture::AirPicture>,
    joined: bool,
}

/// A pilot's own state for his client, without what changes every frame (the same as long as
/// nothing happens).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PilotSnap {
    pub pilot: Pilot,
    /// The aircraft he is crew in (another's at its gunner's console, or his own with a
    /// gunner or flown by the AI).
    #[serde(default)]
    pub crew: Option<crate::crew::CrewView>,
}

/// What of a pilot's own state changes every frame: the radar sweep, the distance to the
/// nearest base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PilotTick {
    pub sweep_anim: i32,
    pub nearest_base_dist: i32,
}

impl Sim {
    /// The moving world as of now.
    pub fn world_fast(&self) -> WorldFast {
        let nb = self.n_bullets;
        WorldFast {
            frame: self.frame,
            mission_tick: self.mission_tick,
            tick_frames: self.tick_frames,
            alarm_timer: self.alarm_timer,
            alarm_pilot: self.alarm_pilot,
            reference: (self.ref_x, self.ref_y, self.ref_alt),
            flights_len: self.flights.len() as u16,
            flights: self
                .flights
                .iter()
                .enumerate()
                .filter(|(_, u)| u.flags != 0)
                .map(|(i, u)| (i as u16, *u, self.flight_pilot.get(i).copied().unwrap_or(0)))
                .collect(),
            enemy: (0..ENEMY_SLOTS)
                .filter(|&s| self.proj[s].ttl != 0)
                .map(|s| (s as u8, self.proj[s], self.proj_pilot[s]))
                .collect(),
            enemy_rounds: self.bullets.get(nb..).map_or_else(Vec::new, <[Bullet]>::to_vec),
            smoke: self
                .smoke
                .iter()
                .enumerate()
                .filter(|(_, s)| *s != &Smoke::default())
                .map(|(i, s)| (i as u8, *s))
                .collect(),
            smoke_src: self.smoke_src,
            wreck: self.wreck,
            flash: self.flash,
            aaa_busy: self
                .units
                .iter()
                .enumerate()
                // A manned one too: its turret slewed by hand; a missile launcher's erector.
                .filter(|&(i, u)| {
                    !u.destroyed
                        && (u.tracking
                            || u.kind.missile_launcher()
                            || u.burst > 0
                            || self.manned_by(i).is_some()
                            || u.kind.mobile() && self.ground_busy(i)
                            // A Chaparral's launch station on its way to the target or back.
                            || self.sam_vehicle_busy(i))
                })
                .map(|(i, u)| (i as u16, u.aim_az, u.aim_el, u.burst, u.tracking))
                .collect(),
            moving: (0..self.units.len())
                .filter(|&i| !self.units[i].destroyed && self.unit_moving(i))
                .filter_map(|i| Some((i as u16, self.units[i].fine?)))
                .collect(),
            ai_missiles: self.ai_missiles().to_vec(),
            ai_cms: self.ai_countermeasures().map(|(i, k, c)| (i as u16, k as u8, c)).collect(),
            sfw: self.sfw.for_clients(),
            asw: self.asw.for_clients(),
            naval: self.naval.clone(),
            paradrop: self.paradrop.clone(),
            jp233: self.jp233.for_clients(),
            rockets: self.rockets.clone(),
            pilots: self.remote_pilots(),
            present: Vec::new(),
        }
    }

    /// The pilots in the world as everyone sees them.
    pub fn remote_pilots(&self) -> Vec<RemotePilot> {
        if self.mirror {
            return self.remote.clone();
        }
        self.present()
            .into_iter()
            .map(|k| {
                let p = self.pilot_ref(k);
                let missiles = if k == self.pl.id as usize {
                    self.proj[ENEMY_SLOTS..].to_vec()
                } else {
                    p.missiles.to_vec()
                };
                RemotePilot {
                    id: k as u8,
                    view: p.p,
                    mark: p.last_input.mark,
                    gear_up: p.pflags & pflags::GEAR_UP != 0,
                    on_ground: p.on_ground,
                    door_anim: p.door_anim,
                    lockheed: p.lockheed,
                    external_stores: p.external_stores,
                    helicopter: p.helicopter,
                    gunship: p.gunship,
                    tornado: p.tornado,
                    a10: p.a10,
                    comanche: p.comanche,
                    harrier: p.harrier,
                    nozzle: if p.harrier { p.last_input.nozzle } else { 0 },
                    catapult: p.last_input.catapult,
                    kiowa: p.kiowa,
                    pylons: if p.kiowa { self.pylon_looks(&p.bays) } else { [0; 2] },
                    stores: if p.external_stores && (!p.helicopter || p.apache || p.seahawk) {
                        p.bays
                            .iter()
                            .map(|&(w, n)| (u8::try_from(w).unwrap_or(255), n.clamp(0, 255) as u8))
                            .collect()
                    } else {
                        Vec::new()
                    },
                    chinook: p.chinook,
                    raptor: p.raptor,
                    galaxy: p.galaxy,
                    spectre: p.spectre,
                    apache: p.apache,
                    seahawk: p.seahawk,
                    hornet: p.hornet,
                    growler: p.growler,
                    intruder: p.intruder,
                    tomcat: p.tomcat,
                    aardvark: p.aardvark,
                    phantom: p.phantom,
                    strike_eagle: p.strike_eagle,
                    lightning: p.lightning,
                    rafale: p.rafale,
                    typhoon: p.typhoon,
                    sweep: if p.tomcat || p.aardvark { p.last_input.sweep } else { 0 },
                    gun_firing: p.gun_firing,
                    gun_aim: p.gun_aim,
                    burning: p.fire_frames > 0 || p.breakup_frames > 0,
                    smoke: if p.damage & dmg::FIRE != 0 {
                        3
                    } else if p.hits >= 6 {
                        2
                    } else {
                        (p.damage != 0) as u8
                    },
                    chute: (p.eject != 0).then_some(p.chute),
                    missiles: missiles
                        .into_iter()
                        .enumerate()
                        .filter(|(_, m)| m.ttl != 0)
                        .map(|(s, m)| (s as u8, m))
                        .collect(),
                    cms: p.cms,
                }
            })
            .collect()
    }

    /// The slow state's changes since `base` (everything the first time), and `base` brought
    /// up to date. The caller adds the new shells ([`Sim::take_new_shells`]).
    pub fn world_slow(&self, base: &mut SlowBase) -> WorldSlow {
        let mut out = WorldSlow::default();
        let c = self.campaign.as_deref();
        let objects = self.objects.iter().enumerate().map(|(i, o)| {
            (
                *o,
                self.display_shape.get(i).copied().unwrap_or(0),
                self.site_pilot.get(i).copied().unwrap_or(0),
                c.is_some_and(|c| c.intel.get(i).copied().unwrap_or(false)),
                self.site_engaging(i),
            )
        });
        base.objects.resize(self.objects.len(), Default::default());
        for (i, now) in objects.enumerate() {
            // Object 0 is each pilot's scratch tile object.
            if i > 0 && (!base.joined || base.objects[i] != now) {
                base.objects[i] = now;
                out.objects.push((i as u16, now.0, now.1, now.2, now.3, now.4));
            }
        }
        out.aaa_len = self.units.len() as u32;
        base.aaa.truncate(self.units.len());
        for (i, u) in self.units.iter().enumerate() {
            // The aim, the burst and the tracking go with the fast state.
            let still = GroundUnit {
                aim_az: 0.0,
                aim_el: 0.0,
                burst: 0,
                cooldown: 0,
                tracking: false,
                rounds: 0,
                ..*u
            };
            // A convoy's vehicles drive with the fast state (sent in full when they join, and
            // where they are now when something else changed: a wreck stays where it was hit).
            let mut now = (still, self.aaa_blue(i));
            if let Some(b) = base.aaa.get(i).filter(|b| self.unit_moving(i) && b.0.kind == u.kind) {
                let driven = GroundUnit { x: b.0.x, y: b.0.y, fine: b.0.fine, ..still };
                if (driven, now.1) == *b {
                    now.0 = driven;
                }
            }
            if base.aaa.get(i) != Some(&now) {
                if i < base.aaa.len() {
                    base.aaa[i] = now;
                } else {
                    base.aaa.push(now);
                }
                out.aaa.push((i as u16, now.0, now.1));
            }
        }
        let flights: Vec<Option<CampaignFlight>> = c.map_or_else(Vec::new, |c| c.flights.clone());
        base.campaign_flights.resize(flights.len(), None);
        for (i, f) in flights.iter().enumerate() {
            if base.campaign_flights[i] != *f || (!base.joined && f.is_some()) {
                base.campaign_flights[i] = *f;
                out.campaign_flights.push((i as u16, *f));
            }
        }
        if let Some(c) = c {
            let mut d = c.defence.clone();
            for r in &mut d.refill {
                *r = r.ceil();
            }
            for s in &mut d.stations {
                s.due = 0.0;
            }
            let now = Some((d, self.units.iter().map(|u| u.rounds).collect()));
            if base.defence != now {
                base.defence.clone_from(&now);
                out.defence = now;
            }
            let now = Some(c.ground.for_clients());
            if base.ground != now {
                base.ground.clone_from(&now);
                out.ground = now;
            }
            let now = Some(c.air.for_clients());
            if base.air != now {
                base.air.clone_from(&now);
                out.air = now;
            }
        }
        if !base.joined {
            out.tiles = Some(self.tile_damage.clone());
            out.shells = self.aaa_shells.clone();
            out.ai_shells = self.ai_shells().copied().collect();
        }
        base.joined = true;
        out
    }

    /// Records the shells fired from now on for [`Sim::take_new_shells`] (a host's simulation).
    pub fn record_shells(&mut self, on: bool) {
        self.record_shells = on;
        self.new_shells.clear();
        self.new_ai_shells.clear();
    }

    /// The shells fired since the last call: air defences', the AI's.
    pub fn take_new_shells(&mut self) -> (Vec<Shell>, Vec<Shell>) {
        (std::mem::take(&mut self.new_shells), std::mem::take(&mut self.new_ai_shells))
    }

    /// Pilot `id`'s own state for his client.
    pub fn pilot_snap(&self, id: u8) -> PilotSnap {
        let k = id as usize;
        let mut pilot = self.pilot_ref(k).clone();
        if k == self.pl.id as usize {
            pilot.missiles.copy_from_slice(&self.proj[ENEMY_SLOTS..]);
            if let Some(o) = self.objects.first() {
                pilot.scratch0 = *o;
            }
        }
        pilot.log.clear();
        pilot.last_input = PlayerState::default();
        // His gun rounds fly on his client (`claims`).
        pilot.rounds.clear();
        // His own flight model's, the host's own tracking, and the ticking part.
        pilot.p = PlayerView::default();
        pilot.aaa_track = None;
        pilot.sweep_anim = 0;
        pilot.nearest_base_dist = 0;
        PilotSnap { pilot, crew: self.crew_view(id) }
    }

    /// Pilot `id`'s state that changes every frame.
    pub fn pilot_tick(&self, id: u8) -> PilotTick {
        let p = self.pilot_ref(id as usize);
        PilotTick { sweep_anim: p.sweep_anim, nearest_base_dist: p.nearest_base_dist }
    }

    // ------------------------------------------------------------------ the mirror

    /// Makes this simulation a client's mirror of a host's, for pilot `me`: it is never
    /// stepped, only fed with the host's state.
    pub fn make_mirror(&mut self, me: u8) {
        self.mirror = true;
        self.parked = vec![Pilot::default(); me as usize + 1];
        self.pl.id = me;
        self.pl.absent = true;
        self.events.clear();
        self.event_pilot.clear();
        self.event_credit.clear();
    }

    pub fn is_mirror(&self) -> bool {
        self.mirror
    }

    /// The client's own flight model this frame (position, attitude, views) without any of
    /// the simulation's consequences.
    pub fn set_local_player(&mut self, ps: &PlayerState) {
        self.ingest(ps);
    }

    pub fn apply_world_fast(&mut self, w: &WorldFast) {
        self.frame = w.frame;
        self.mission_tick = w.mission_tick;
        self.tick_frames = w.tick_frames;
        self.alarm_timer = w.alarm_timer;
        self.alarm_pilot = w.alarm_pilot;
        (self.ref_x, self.ref_y, self.ref_alt) = w.reference;
        let n = w.flights_len as usize;
        self.flights.clear();
        self.flights.resize(n, FlightUnit::default());
        self.flight_pilot.clear();
        self.flight_pilot.resize(n, 0);
        for &(i, u, k) in &w.flights {
            if let Some(f) = self.flights.get_mut(i as usize) {
                *f = u;
                self.flight_pilot[i as usize] = k;
            }
        }
        self.proj[..ENEMY_SLOTS].fill(Projectile::default());
        for &(s, m, k) in &w.enemy {
            if (s as usize) < ENEMY_SLOTS {
                self.proj[s as usize] = m;
                self.proj_pilot[s as usize] = k;
            }
        }
        let nb = self.n_bullets;
        for (i, b) in w.enemy_rounds.iter().enumerate() {
            if let Some(slot) = self.bullets.get_mut(nb + i) {
                *slot = *b;
            }
        }
        self.smoke = Default::default();
        for &(i, s) in &w.smoke {
            if let Some(slot) = self.smoke.get_mut(i as usize) {
                *slot = s;
            }
        }
        self.smoke_src = w.smoke_src;
        self.wreck = w.wreck;
        self.flash = w.flash;
        for u in self.units.iter_mut() {
            u.tracking = false;
            u.burst = 0;
        }
        for &(i, az, el, burst, tracking) in &w.aaa_busy {
            if let Some(u) = self.units.get_mut(i as usize) {
                u.aim_az = az;
                u.aim_el = el;
                u.burst = burst;
                u.tracking = tracking;
            }
        }
        for &(i, f) in &w.moving {
            if let Some(u) = self.units.get_mut(i as usize) {
                u.fine = Some(f);
                u.x = (f.e as f64 / crate::aaa::M_PER_MAP).round() as i32;
                u.y = 0x8000 - (f.n as f64 / crate::aaa::M_PER_MAP).round() as i32;
            }
        }
        self.sfw = w.sfw.clone();
        self.asw = w.asw.clone();
        self.naval = w.naval.clone();
        self.paradrop = w.paradrop.clone();
        self.jp233 = w.jp233.clone();
        self.rockets = w.rockets.clone();
        for a in &mut self.ai_flight {
            a.cms = Default::default();
        }
        for &(i, k, c) in &w.ai_cms {
            if self.ai_flight.len() <= i as usize {
                self.ai_flight.resize(i as usize + 1, Default::default());
            }
            if let Some(slot) = self.ai_flight[i as usize].cms.get_mut(k as usize) {
                *slot = c;
            }
        }
        if let Some(c) = self.campaign.as_mut() {
            c.missiles = w.ai_missiles.clone();
        }
        let me = self.pl.id;
        let mut remote: Vec<RemotePilot> =
            w.pilots.iter().filter(|p| p.id != me).cloned().collect();
        // Those left out this time (far away) stay as they were.
        for p in std::mem::take(&mut self.remote) {
            if w.present.contains(&p.id) && remote.iter().all(|q| q.id != p.id) {
                remote.push(p);
            }
        }
        remote.sort_by_key(|p| p.id);
        self.remote = remote;
    }

    pub fn apply_world_slow(&mut self, w: &WorldSlow) {
        let n = self.objects.len();
        self.site_pilot.resize(n, 0);
        for &(i, o, shape, k, intel, engaging) in &w.objects {
            let i = i as usize;
            if i >= n {
                continue;
            }
            self.objects[i] = o;
            if let Some(s) = self.display_shape.get_mut(i) {
                *s = shape;
            }
            if let Some(s) = self.site_pilot.get_mut(i) {
                *s = k;
            }
            if let Some(c) = self.campaign.as_mut() {
                if let Some(v) = c.intel.get_mut(i) {
                    *v = intel;
                }
                if let Some(v) = c.site_cool.get_mut(i) {
                    *v = engaging as i32;
                }
            }
        }
        let len = w.aaa_len as usize;
        self.units.resize(len, GroundUnit::default());
        if let Some(c) = self.campaign.as_mut() {
            c.aaa_blue.resize(len, false);
            c.aaa_target.resize(len, None);
        }
        for &(i, u, blue) in &w.aaa {
            let i = i as usize;
            if i < len {
                let old = self.units[i];
                self.units[i] = GroundUnit {
                    aim_az: old.aim_az,
                    aim_el: old.aim_el,
                    burst: old.burst,
                    tracking: old.tracking,
                    rounds: old.rounds,
                    ..u
                };
                if let Some(c) = self.campaign.as_mut() {
                    c.aaa_blue[i] = blue;
                }
            }
        }
        if let Some(c) = self.campaign.as_mut() {
            for &(i, f) in &w.campaign_flights {
                let i = i as usize;
                if c.flights.len() <= i {
                    c.flights.resize(i + 1, None);
                }
                c.flights[i] = f;
            }
            for s in &w.ai_shells {
                let shell =
                    crate::campaign::AiShell { shell: *s, target: 0, ahead: false, gun: None };
                c.shells.push(shell);
            }
            if let Some((d, rounds)) = &w.defence {
                c.defence = d.clone();
                for (u, &r) in self.units.iter_mut().zip(rounds) {
                    u.rounds = r;
                }
            }
            if let Some(g) = &w.ground {
                c.ground = g.clone();
            }
            if let Some(a) = &w.air {
                c.air = a.clone();
            }
        }
        if let Some(t) = &w.tiles {
            self.tile_damage = t.clone();
        }
        self.aaa_shells.extend_from_slice(&w.shells);
        self.level_structures();
    }

    /// The pilot's own state from the host; his flight model's part stays the client's.
    pub fn apply_pilot_snap(&mut self, s: &PilotSnap) {
        let me = self.pl.id;
        let mut p = s.pilot.clone();
        let own = &self.pl;
        p.id = me;
        p.p = own.p;
        p.hud_mode = own.hud_mode;
        p.prev_hud_mode = own.prev_hud_mode;
        p.camera_mfd = own.camera_mfd;
        p.external_view = own.external_view;
        p.on_ground = own.on_ground;
        p.prev_on_ground = own.prev_on_ground;
        p.sweep_anim = own.sweep_anim;
        p.nearest_base_dist = own.nearest_base_dist;
        p.log = std::mem::take(&mut self.pl.log);
        self.proj[ENEMY_SLOTS..].copy_from_slice(&p.missiles[..PILOT_SLOTS]);
        if let Some(o) = self.objects.first_mut() {
            *o = p.scratch0;
        }
        self.pl = p;
        self.crew_view = s.crew;
    }

    pub fn apply_pilot_tick(&mut self, t: &PilotTick) {
        self.pl.sweep_anim = t.sweep_anim;
        self.pl.nearest_base_dist = t.nearest_base_dist;
    }

    /// One frame of the mirror between the host's: the shells fly on, and the other pilots'
    /// rounds from their trigger (only the trigger crosses the network).
    pub fn mirror_frame(&mut self) {
        let fs = self.fs.max(1);
        let nb = self.n_bullets as u16;
        let g = Self::gun_round_gravity(fs);
        self.remote_rounds.retain_mut(|(b, age)| {
            b.x += b.vx;
            b.y += b.vy;
            b.alt += b.vz;
            b.vz -= g;
            *age += 1;
            *age < nb && b.alt > 0
        });
        for p in self.remote.iter().filter(|p| p.gun_firing && !p.lockheed && p.chute.is_none()) {
            let b = Self::gun_round(&p.view, p.gun_aim, fs);
            self.remote_rounds.push((b.moved(shift_of(&self.drawn_shifts, p.id), 1), 0));
        }
        let dt = 1.0 / fs as f64;
        let mut down = Vec::new();
        let terrain = self.terrain();
        let mut fly = |s: &mut Shell| {
            let from = s.pos;
            s.pos = [s.pos[0] + s.vel[0] * dt, s.pos[1] + s.vel[1] * dt, s.pos[2] + s.vel[2] * dt];
            s.vel[2] -= 9.81 * dt;
            s.ttl -= 1;
            let down_here = s.pos[2] < 0.0 || terrain.struck(from, s.pos);
            if down_here {
                down.push(([s.pos[0], s.pos[1]], s.flak));
            }
            !down_here && s.ttl > 0
        };
        self.aaa_shells.retain_mut(&mut fly);
        if let Some(c) = self.campaign.as_mut() {
            c.shells.retain_mut(|s| fly(&mut s.shell));
        }
        self.shells_down(down);
    }
}
