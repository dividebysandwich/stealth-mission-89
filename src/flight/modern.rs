//! Modern flight model: a point-mass aerodynamic model with a fly-by-wire
//! control system. The airframe constants come per aircraft type (`Aero`); the F-117A's are
//! tuned to the classic model's performance (about 560 kt at sea level, 120 kt clean stall, 7 g).
//!
//! - Forces: thrust along the nose (rising steeply over the throttle's travel like a jet
//!   engine's with its rpm, lapsing with air density, the afterburner's gaining more with
//!   speed), lift from the angle of attack
//!   (linear up to the stall, falling off past it), drag (parasite, induced and rising steeply
//!   at high lift, gear, flaps, speed brake, bay doors, transonic rise, the engine's ram drag at
//!   low throttle), side force from
//!   sideslip and gravity, on a mass that lightens as fuel burns.
//! - Control laws (rate command, attitude hold): the stick commands pitch rate (squared stick
//!   shaping), at most what gives 7 g pulling or -3 g pushing, and roll rate about the flight
//!   path. Released, the nose stays where it was left (the angle of attack then settles as the
//!   flight path catches up with it); once the path has settled, it is held, also in banks up
//!   to 60 degrees. The angle of attack and load factor limiters only act near the limits.
//!   Turns are coordinated (sideslip held at 0, or set by the rudder). The pitch rate follows its
//!   command like an airframe (second order, slightly underdamped), roll and yaw with short lags.
//! - Flaps extend over a few seconds and add lift (a steeper lift slope) and stall margin (a
//!   higher angle of attack limit), so the aircraft flies slower with its nose still above the
//!   flight path; they don't move the nose by themselves.
//! - Ground: rolling friction, wheel brakes, nosewheel steering, rotation above about 0.8 of the
//!   stall speed, carrier catapult and arresting wire; ground contact, landing and crash rules
//!   are the classic model's.
//!
//! Units: feet (= world units), seconds; `vel` is in the Bevy frame (x east, y up, -z north).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{
    Aircraft, FlightConstants, FlightControls, Theater, WorldPos, bam, bam_diff, bevy_to_wu,
    engine, ground_contact, stick_released, to_bam, wu_to_bevy,
};

/// The autopilot's hard turns (`Aircraft::ap_bank`): from this heading error (rad), fully this
/// much past it, a load up to this share of the limit; the bank eased off by this much per rad
/// the path sinks more than `HARD_SINK` below the altitude hold's (at most `HARD_EASE_MOST`).
const HARD_TURN_FROM: f32 = 0.15;
const HARD_TURN_FULL: f32 = 0.4;
const HARD_LOAD: f32 = 0.85;
/// ... and no more than this many g of lift straight up at the most bank.
const HARD_LIFT: f32 = 1.3;
const HARD_SINK: f32 = 0.05;
const HARD_EASE: f32 = 3.0;
const HARD_EASE_MOST: f32 = 0.5;
/// The autopilot's turns never stall the aircraft: no more bank (and load) than a level turn
/// takes with the stall speed still this many times under the speed (at least `AP_LEAST_BANK`
/// rad, a slow turn in level flight); and its altitude hold climbs only from `AP_STALL_MARGIN`
/// times the stall speed, fully from `AP_CLIMB_MARGIN` times it (slower it gathers speed level).
const AP_STALL_MARGIN: f32 = 1.2;
const AP_CLIMB_MARGIN: f32 = 1.4;
const AP_LEAST_BANK: f32 = 0.1;
const G: f32 = 32.174;
/// Sea level air density (slug/ft^3).
const RHO0: f32 = 0.002_376_9;
/// Seconds the flaps take to extend or retract.
const FLAP_TIME: f32 = 3.0;
/// Dynamic pressure (psf) below which the full stick roll rate fades.
pub(super) const ROLL_Q_FULL: f32 = 150.0;
/// Dry thrust goes with the throttle setting to this power (a turbofan's thrust rises steeply
/// with its rpm: half throttle gives about a third of full thrust), and with the air density
/// to this power (about a third of it left at 36,000 ft).
pub(super) const THROTTLE_CURVE: f32 = 1.5;
const THRUST_LAPSE: f32 = 0.8;

/// Airframe constants of one aircraft type.
#[derive(Debug, Clone, Copy)]
pub struct Aero {
    /// Wing loading at the reference weight (lb/ft^2).
    pub wing_loading: f32,
    /// Weight without fuel and the reference weight (full internal fuel), lb.
    pub dry_weight: f32,
    pub ref_weight: f32,
    /// Static thrust to reference weight at full throttle (dry: without the afterburner), and
    /// its change per Mach (ram effect; negative where the intake's ram drag wins, as for the
    /// F-117A's engines at low level).
    pub thrust_ratio: f32,
    /// The same with the full afterburner (0: none), and the afterburner's rise per Mach.
    pub ab_thrust_ratio: f32,
    pub ab_thrust_mach: f32,
    pub thrust_mach: f32,
    /// Lift slope (1/rad) and stall angles of attack (rad).
    pub cl_alpha: f32,
    pub alpha_stall: f32,
    pub alpha_stall_neg: f32,
    /// Angle of attack limiter of the control system (rad).
    pub alpha_limit: f32,
    pub alpha_limit_neg: f32,
    /// Lift added by the fully extended flaps at their stall angle, and the stall / limiter
    /// angles they add (rad).
    pub cl_flaps: f32,
    pub alpha_flaps: f32,
    pub cd0: f32,
    /// Induced drag factor, and the drag added on top of it past the lift coefficient
    /// `cl_sep` (times the excess squared: the leading edge suction lost, the flow separating),
    /// which bleeds the energy in hard turns.
    pub cd_k: f32,
    pub cd_sep: f32,
    pub cl_sep: f32,
    pub cd_gear: f32,
    pub cd_flaps: f32,
    pub cd_speed_brake: f32,
    pub cd_bay: f32,
    /// Ram and spillage drag of the engine at idle, fading out as the throttle opens (none at
    /// full throttle), so the speed bleeds off with the throttle back.
    pub cd_idle: f32,
    /// Side force per radian of sideslip.
    pub cy_beta: f32,
    /// Transonic and supersonic drag rise.
    pub drag_rise: DragRise,
    /// Load factor limits (g).
    pub n_max: f32,
    pub n_min: f32,
    /// Full stick roll rate (rad/s).
    pub roll_rate: f32,
    /// Full stick pitch rate (rad/s) where the load factor doesn't limit it, pushing a fraction.
    pub pitch_rate_max: f32,
    pub push_rate: f32,
    /// Yaw rate limit (rad/s).
    pub yaw_rate_max: f32,
    /// Nose-up rotation rate on the take-off roll (rad/s): a heavy rotates slowly.
    pub rotate_rate: f32,
    /// A swing wing (the Tornado's): the values above are with it fully forward.
    pub swing_wing: Option<SwingWing>,
    /// Vectored thrust (the Harrier's): nozzles turning the thrust down, reaction controls.
    pub vtol: Option<Vtol>,
}

/// Vectored thrust: the engine's nozzles turn from aft down to past the vertical
/// (`Aircraft::nozzle`, following the nozzle lever), and reaction control jets at the nose, the
/// tail and the wingtips, fed with bleed air once the nozzles are off aft, fly the aircraft
/// where the wing has too little air to (jet-borne flight: the hover, the transition).
#[derive(Debug, Clone, Copy)]
pub struct Vtol {
    /// The nozzles' angle down from aft at the lever's full travel (the braking stop) and at its
    /// hover stop (rad).
    pub max_nozzle: f32,
    pub hover_stop: f32,
    /// How fast the nozzles turn (rad/s).
    pub nozzle_rate: f32,
    /// Share of the thrust bled to the reaction controls while they are live.
    pub rcs_bleed: f32,
    /// Jet-borne: the full stick roll, pitch and pedal yaw rates (rad/s) of the reaction
    /// controls.
    pub hover_rates: Vec3,
    /// The intake's momentum drag at full thrust (1/s of the airspeed): the big fan swallowing
    /// the air it flies into, which slows a hovering drift.
    pub momentum_drag: f32,
    /// Pitch on the gear at rest (rad, nose up).
    pub ground_pitch: f32,
}

impl Vtol {
    /// The nozzle lever at the hover stop.
    pub fn hover_lever(&self) -> f32 {
        self.hover_stop / self.max_nozzle
    }

    /// The lever one notch (10 degrees of nozzle angle) further `down` or back towards aft: the
    /// hover stop is a notch of its own, and down from it the next is the braking stop.
    pub fn lever_step(&self, lever: f32, down: bool) -> f32 {
        let (max, hover) = (self.max_nozzle.to_degrees(), self.hover_stop.to_degrees());
        let deg = lever.clamp(0.0, 1.0) * max;
        let next = if down {
            if deg >= hover - 0.5 {
                max
            } else {
                (((deg + 0.5) / 10.0).floor() * 10.0 + 10.0).min(hover)
            }
        } else if deg > hover + 0.5 {
            hover
        } else {
            (((deg - 0.5) / 10.0).ceil() * 10.0 - 10.0).max(0.0)
        };
        next / max
    }

    /// How far the reaction controls fly the aircraft (0..1) at nozzle angle `nozzle` and
    /// dynamic pressure `qbar`: once the nozzles are off aft (the bleed valves open), until the
    /// wing has the air to fly on.
    pub fn jet_borne(&self, nozzle: f32, qbar: f32) -> f32 {
        bleed_open(nozzle) * (1.0 - smooth((qbar - JET_Q.0) / (JET_Q.1 - JET_Q.0)))
    }
}

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far the reaction controls' bleed valves are open (0..1) at a nozzle angle.
pub(super) fn bleed_open(nozzle: f32) -> f32 {
    smooth((nozzle - RCS_OPEN.0) / (RCS_OPEN.1 - RCS_OPEN.0))
}

/// Moves the nozzle lever: to an analog control's setting, or while the nozzle keys are held
/// (stopping at the hover stop until pushed against it for a moment); the nozzles follow it.
pub(super) fn move_nozzles(a: &mut Aircraft, v: &Vtol, controls: &FlightControls, dt: f32) {
    if let Some(t) = controls.nozzle {
        a.nozzle_lever = t.clamp(0.0, 1.0);
        a.modern.stop_push = 0.0;
    } else if controls.nozzle_rate != 0.0 {
        let hover = v.hover_lever();
        let mut l = a.nozzle_lever + controls.nozzle_rate * NOZZLE_KEY_RATE * dt;
        if controls.nozzle_rate > 0.0 && a.nozzle_lever <= hover + 1e-4 && l > hover {
            a.modern.stop_push += dt;
            if a.modern.stop_push < NOZZLE_STOP_PUSH {
                l = hover;
            }
        } else {
            a.modern.stop_push = 0.0;
        }
        a.nozzle_lever = l.clamp(0.0, 1.0);
    } else {
        a.modern.stop_push = 0.0;
    }
    let step = v.nozzle_rate * dt;
    a.nozzle += (a.nozzle_lever * v.max_nozzle - a.nozzle).clamp(-step, step);
}

/// A swing wing swept back automatically with the Mach number (`Aircraft::wing_sweep`): it
/// loses lift slope and gains induced drag as it goes back, and its drag rise comes later.
#[derive(Debug, Clone, Copy)]
pub struct SwingWing {
    /// Leading edge sweep fully forward and fully back (rad).
    pub forward: f32,
    pub back: f32,
    /// It starts back at the first Mach number, and is fully back at the second.
    pub mach: (f32, f32),
    /// Seconds from fully forward to fully back.
    pub travel: f32,
    /// Fully back: the lift slope, the induced drag factor, how much later (Mach) the drag
    /// rise starts and peaks, and the share of the wave drag left.
    pub cl_alpha: f32,
    pub cd_k: f32,
    pub drag_rise_later: f32,
    pub wave_drag: f32,
}

impl SwingWing {
    /// Where the schedule puts the wing (0 fully forward .. 1 fully back): fully forward with
    /// the flaps out.
    pub fn scheduled(&self, mach: f32, flaps: bool) -> f32 {
        if flaps {
            return 0.0;
        }
        let t = ((mach - self.mach.0) / (self.mach.1 - self.mach.0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// Drag added near and above the speed of sound.
#[derive(Debug, Clone, Copy)]
pub enum DragRise {
    /// Subsonic airframe: a steep rise from Mach 0.85 (the F-117A's limit).
    Subsonic,
    /// Supersonic airframe: the rise from `start` peaks by `peak_mach` and eases off above it.
    Supersonic { start: f32, peak_mach: f32, peak: f32, supersonic: f32 },
}

impl DragRise {
    fn cd(self, mach: f32) -> f32 {
        match self {
            DragRise::Subsonic => {
                if mach > 0.85 {
                    0.6 * (mach - 0.85).powi(2) + 4.0 * (mach - 0.95).max(0.0).powi(2)
                } else {
                    0.0
                }
            }
            DragRise::Supersonic { start, peak_mach, peak, supersonic } => {
                let smooth = |t: f32| {
                    let t = t.clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                if mach <= peak_mach {
                    peak * smooth((mach - start) / (peak_mach - start))
                } else {
                    peak + (supersonic - peak) * smooth((mach - peak_mach) / 0.5)
                }
            }
        }
    }
}

impl Aero {
    /// F-117A: about 560 kt at sea level, 120 kt clean stall, 7 g.
    pub const F117: Aero = Aero {
        wing_loading: 58.5,
        dry_weight: 37_000.0,
        ref_weight: 47_000.0,
        thrust_ratio: 0.8,
        ab_thrust_ratio: 0.0,
        ab_thrust_mach: 0.0,
        // Full take-off thrust that falls off with the speed.
        thrust_mach: -0.4,
        cl_alpha: 3.0,
        alpha_stall: 0.40,
        alpha_stall_neg: -0.28,
        alpha_limit: 0.36,
        alpha_limit_neg: -0.22,
        cl_flaps: 0.45,
        alpha_flaps: 0.05,
        cd0: 0.030,
        cd_k: 0.16,
        cd_sep: 0.5,
        cl_sep: 0.6,
        cd_gear: 0.025,
        cd_flaps: 0.05,
        cd_speed_brake: 0.12,
        cd_bay: 0.008,
        cd_idle: 0.035,
        cy_beta: 0.8,
        drag_rise: DragRise::Subsonic,
        n_max: 7.0,
        n_min: -3.0,
        roll_rate: 1.75,
        pitch_rate_max: 0.5,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// F-16C: Mach 1.2 at sea level, about Mach 1.9 at altitude with the afterburner (subsonic
    /// without: the F110's 17,000 lb of dry thrust against 29,000), 9 g, a 240 deg/s roll rate.
    pub const F16: Aero = Aero {
        wing_loading: 90.0,
        dry_weight: 19_000.0,
        ref_weight: 29_000.0,
        thrust_ratio: 0.56,
        ab_thrust_ratio: 0.84,
        ab_thrust_mach: 1.15,
        thrust_mach: 0.0,
        cl_alpha: 4.3,
        alpha_stall: 0.50,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.44,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.35,
        alpha_flaps: 0.04,
        cd0: 0.019,
        cd_k: 0.12,
        cd_sep: 0.55,
        cl_sep: 1.1,
        cd_gear: 0.02,
        cd_flaps: 0.04,
        cd_speed_brake: 0.10,
        cd_bay: 0.0,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.85,
            peak_mach: 1.1,
            peak: 0.036,
            supersonic: 0.0235,
        },
        n_max: 9.0,
        n_min: -3.0,
        roll_rate: 4.2,
        pitch_rate_max: 0.6,
        push_rate: 0.6,
        yaw_rate_max: 0.6,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// Tornado IDS: two RB199s (18,200 lb dry, 33,800 lb with the afterburners) against 42,000
    /// lb with full internal fuel, a heavily loaded wing (about 150 lb/ft^2) that needs its
    /// full-span slats and flaps for a 130 kt approach. About Mach 1.2 low down and past Mach 1.6
    /// high with the wings fully back, 7.5 g.
    /// The F-22A: two F119s (about 52,000 lbf dry, 70,000 lbf with the afterburners) on 61,000 lb
    /// with full internal fuel, 840 ft^2 of wing; little supersonic drag (it cruises past Mach 1.5
    /// without the afterburners), its weapons in bays, its thrust vectoring pulling to higher
    /// angles of attack than the F-16's.
    pub const F22: Aero = Aero {
        wing_loading: 73.0,
        dry_weight: 43_000.0,
        ref_weight: 61_000.0,
        thrust_ratio: 0.85,
        ab_thrust_ratio: 1.14,
        ab_thrust_mach: 0.4,
        thrust_mach: 0.15,
        cl_alpha: 4.0,
        alpha_stall: 0.50,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.46,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.10,
        alpha_flaps: 0.04,
        cd0: 0.017,
        cd_k: 0.14,
        cd_sep: 0.45,
        cl_sep: 1.2,
        cd_gear: 0.02,
        cd_flaps: 0.04,
        cd_speed_brake: 0.10,
        cd_bay: 0.006,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.9,
            peak_mach: 1.1,
            peak: 0.030,
            supersonic: 0.018,
        },
        n_max: 9.0,
        n_min: -3.0,
        roll_rate: 4.0,
        pitch_rate_max: 0.75,
        push_rate: 0.6,
        yaw_rate_max: 0.7,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// F-35C Lightning II: one F135 (28,000 lb dry, 43,000 lb in afterburner) against
    /// 55,000 lb with its internal fuel (19,750 lb), the carrier variant's big wing (668 ft^2,
    /// 82 lb/ft^2) and its high angle of attack: a slow approach, Mach 1.6 high up, 7.5 g. Its
    /// stores ride in the bays, so they add no drag (`cd_bay` while the doors are open).
    pub const F35C: Aero = Aero {
        wing_loading: 82.0,
        dry_weight: 34_800.0,
        ref_weight: 55_000.0,
        thrust_ratio: 0.51,
        ab_thrust_ratio: 0.78,
        ab_thrust_mach: 0.7,
        thrust_mach: 0.0,
        cl_alpha: 4.3,
        alpha_stall: 0.50,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.45,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.38,
        alpha_flaps: 0.04,
        cd0: 0.021,
        cd_k: 0.13,
        cd_sep: 0.45,
        cl_sep: 1.3,
        cd_gear: 0.02,
        cd_flaps: 0.05,
        cd_speed_brake: 0.08,
        cd_bay: 0.012,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.88,
            peak_mach: 1.1,
            peak: 0.030,
            supersonic: 0.019,
        },
        n_max: 7.5,
        n_min: -3.0,
        roll_rate: 3.3,
        pitch_rate_max: 0.8,
        push_rate: 0.6,
        yaw_rate_max: 0.7,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// The Rafale C: two M88-2s (22,500 lbf dry, 33,700 lbf with the afterburners) on 33,000 lb
    /// with its internal fuel (10,400 lb), 492 ft^2 of close-coupled canard delta (67 lb/ft^2):
    /// a low lift slope and a high stalling angle, more drag in a hard turn; it supercruises
    /// high up, reaches Mach 1.8 with the afterburners, pulls 9 g.
    pub const RAFALE: Aero = Aero {
        wing_loading: 67.0,
        dry_weight: 22_700.0,
        ref_weight: 33_000.0,
        thrust_ratio: 0.68,
        ab_thrust_ratio: 0.95,
        ab_thrust_mach: 0.2,
        thrust_mach: 0.3,
        cl_alpha: 3.7,
        alpha_stall: 0.56,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.50,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.20,
        alpha_flaps: 0.04,
        cd0: 0.019,
        cd_k: 0.17,
        cd_sep: 0.45,
        cl_sep: 1.3,
        cd_gear: 0.02,
        cd_flaps: 0.03,
        cd_speed_brake: 0.08,
        cd_bay: 0.0,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.9,
            peak_mach: 1.1,
            peak: 0.024,
            supersonic: 0.015,
        },
        n_max: 9.0,
        n_min: -3.2,
        roll_rate: 4.4,
        pitch_rate_max: 0.8,
        push_rate: 0.6,
        yaw_rate_max: 0.7,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// The Eurofighter Typhoon: two EJ200s (27,000 lbf dry, 40,500 lbf with the afterburners)
    /// on 36,000 lb with its internal fuel (11,000 lb), 551 ft^2 of canard delta (65 lb/ft^2),
    /// unstable and clean: it supercruises high up, nearly reaches Mach 2 with the afterburners, pulls
    /// 9 g.
    pub const TYPHOON: Aero = Aero {
        wing_loading: 65.0,
        dry_weight: 24_300.0,
        ref_weight: 36_000.0,
        thrust_ratio: 0.75,
        ab_thrust_ratio: 1.0,
        ab_thrust_mach: 0.6,
        thrust_mach: 0.3,
        cl_alpha: 3.7,
        alpha_stall: 0.56,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.50,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.20,
        alpha_flaps: 0.04,
        cd0: 0.018,
        cd_k: 0.17,
        cd_sep: 0.45,
        cl_sep: 1.3,
        cd_gear: 0.02,
        cd_flaps: 0.03,
        cd_speed_brake: 0.08,
        cd_bay: 0.0,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.9,
            peak_mach: 1.1,
            peak: 0.022,
            supersonic: 0.0165,
        },
        n_max: 9.0,
        n_min: -3.0,
        roll_rate: 4.6,
        pitch_rate_max: 0.8,
        push_rate: 0.6,
        yaw_rate_max: 0.7,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// The F/A-18E: two F414s (about 26,000 lbf dry, 44,000 lbf with the afterburners) on
    /// 47,000 lb, 500 ft^2 of wing with big leading edge extensions, so it flies to a high angle
    /// of attack and comes aboard slowly with its flaps down; draggy through the transonic
    /// (its stores hang canted), Mach 1.6 at most, 7.5 g.
    pub const FA18E: Aero = Aero {
        wing_loading: 100.0,
        dry_weight: 32_000.0,
        ref_weight: 47_000.0,
        thrust_ratio: 0.55,
        ab_thrust_ratio: 0.94,
        ab_thrust_mach: 0.5,
        thrust_mach: 0.0,
        cl_alpha: 4.4,
        alpha_stall: 0.62,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.55,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.38,
        alpha_flaps: 0.04,
        cd0: 0.024,
        cd_k: 0.12,
        cd_sep: 0.45,
        cl_sep: 1.3,
        cd_gear: 0.02,
        cd_flaps: 0.05,
        cd_speed_brake: 0.10,
        cd_bay: 0.0,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.82,
            peak_mach: 1.1,
            peak: 0.048,
            supersonic: 0.027,
        },
        n_max: 7.5,
        n_min: -3.0,
        roll_rate: 3.5,
        pitch_rate_max: 0.8,
        push_rate: 0.6,
        yaw_rate_max: 0.7,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// F-14B Tomcat: two F110-GE-400s (16,600 lb dry, 27,000 lb in afterburner each) against
    /// 56,000 lb with full internal fuel (16,200 lb), a big high aspect ratio wing forward
    /// (565 ft^2, 99 lb/ft^2) with slats and full-span flaps: slow on the approach, Mach 1.2 low
    /// down and about Mach 1.9 high up; swept back the wing loses lift slope and its wave drag
    /// comes later and lower. The sweep's angles are the model's leading edge's (21.6 to 70.5,
    /// in line with the glove's: tools/models/aircraft.py `F14_PIVOT`), the real wing's 20 to 68.
    pub const F14B: Aero = Aero {
        wing_loading: 99.0,
        dry_weight: 43_700.0,
        ref_weight: 56_000.0,
        thrust_ratio: 0.56,
        ab_thrust_ratio: 0.96,
        ab_thrust_mach: 0.6,
        thrust_mach: 0.0,
        cl_alpha: 4.8,
        alpha_stall: 0.58,
        alpha_stall_neg: -0.28,
        alpha_limit: 0.52,
        alpha_limit_neg: -0.22,
        cl_flaps: 0.45,
        alpha_flaps: 0.04,
        cd0: 0.023,
        cd_k: 0.085,
        cd_sep: 0.5,
        cl_sep: 1.1,
        cd_gear: 0.025,
        cd_flaps: 0.06,
        cd_speed_brake: 0.12,
        cd_bay: 0.0,
        cd_idle: 0.024,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.78,
            peak_mach: 1.05,
            peak: 0.06,
            supersonic: 0.04,
        },
        // The design limit; flown it reaches about 6.5-7 g (it bleeds speed in a full pull).
        n_max: 7.5,
        n_min: -3.0,
        roll_rate: 2.8,
        pitch_rate_max: 0.75,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: Some(SwingWing {
            forward: 21.6 * std::f32::consts::PI / 180.0,
            back: 70.5 * std::f32::consts::PI / 180.0,
            mach: (0.6, 0.95),
            travel: 7.0,
            cl_alpha: 3.0,
            cd_k: 0.22,
            drag_rise_later: 0.10,
            wave_drag: 0.55,
        }),
        vtol: None,
    };

    /// F-111F Aardvark: two TF30-P-100s (14,560 lb dry, 25,100 lb in afterburner each) against
    /// 80,000 lb with full internal fuel (32,000 lb), a long slender wing forward (525 ft^2)
    /// with slats and double-slotted flaps; swept back to 72.5 degrees it is a dart: Mach 1.2
    /// on the deck, about Mach 2 high up, and a smooth ride through the low-level
    /// turbulence. The sweep's angles are the leading edge's (16 to 72.5).
    /// F-4E Phantom II: two J79-GE-17s (23,800 lb dry, 35,700 lb with the afterburners)
    /// against 41,500 lb with full internal fuel on 530 ft^2 of wing (78 lb/ft^2). About Mach
    /// 1.2 on the deck and Mach 2.2 high up, 7.33 g; it bleeds speed in a hard turn and lands
    /// fast (its boundary layer control flaps for a 140 kt approach).
    pub const F4E: Aero = Aero {
        wing_loading: 78.0,
        dry_weight: 30_300.0,
        ref_weight: 41_500.0,
        thrust_ratio: 0.57,
        ab_thrust_ratio: 0.86,
        ab_thrust_mach: 1.4,
        thrust_mach: 0.05,
        cl_alpha: 4.0,
        alpha_stall: 0.37,
        alpha_stall_neg: -0.26,
        alpha_limit: 0.34,
        alpha_limit_neg: -0.22,
        cl_flaps: 0.18,
        alpha_flaps: 0.04,
        cd0: 0.020,
        cd_k: 0.12,
        cd_sep: 0.55,
        cl_sep: 1.0,
        cd_gear: 0.025,
        cd_flaps: 0.06,
        cd_speed_brake: 0.10,
        cd_bay: 0.0,
        cd_idle: 0.024,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.8,
            peak_mach: 1.05,
            peak: 0.036,
            supersonic: 0.019,
        },
        n_max: 7.33,
        n_min: -3.0,
        roll_rate: 2.6,
        pitch_rate_max: 0.70,
        push_rate: 0.55,
        yaw_rate_max: 0.45,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// F-15E Strike Eagle: two F100-PW-229s (17,800 lb dry, 29,100 lb with the afterburners
    /// each) against 54,600 lb with full internal and conformal fuel on 608 ft^2 of wing (90
    /// lb/ft^2). About Mach 1.2 on the deck and past Mach 2 high up even with its conformal
    /// tanks, 9 g (it bleeds speed when heavy), a big wing for a 130 kt approach.
    pub const F15E: Aero = Aero {
        wing_loading: 90.0,
        dry_weight: 31_700.0,
        ref_weight: 54_600.0,
        thrust_ratio: 0.55,
        ab_thrust_ratio: 0.88,
        ab_thrust_mach: 1.2,
        thrust_mach: 0.05,
        cl_alpha: 3.9,
        alpha_stall: 0.40,
        alpha_stall_neg: -0.30,
        alpha_limit: 0.36,
        alpha_limit_neg: -0.25,
        cl_flaps: 0.15,
        alpha_flaps: 0.04,
        cd0: 0.022,
        cd_k: 0.12,
        cd_sep: 0.55,
        cl_sep: 1.1,
        cd_gear: 0.022,
        cd_flaps: 0.05,
        cd_speed_brake: 0.14,
        cd_bay: 0.0,
        cd_idle: 0.024,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.82,
            peak_mach: 1.08,
            peak: 0.040,
            supersonic: 0.022,
        },
        n_max: 9.0,
        n_min: -3.0,
        roll_rate: 3.2,
        pitch_rate_max: 0.65,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    pub const F111: Aero = Aero {
        wing_loading: 152.0,
        dry_weight: 47_500.0,
        ref_weight: 80_000.0,
        thrust_ratio: 0.36,
        ab_thrust_ratio: 0.63,
        ab_thrust_mach: 1.0,
        thrust_mach: -0.1,
        cl_alpha: 5.0,
        alpha_stall: 0.36,
        alpha_stall_neg: -0.24,
        alpha_limit: 0.31,
        alpha_limit_neg: -0.20,
        cl_flaps: 1.1,
        alpha_flaps: 0.04,
        cd0: 0.024,
        cd_k: 0.075,
        cd_sep: 0.5,
        cl_sep: 1.0,
        cd_gear: 0.025,
        cd_flaps: 0.07,
        cd_speed_brake: 0.10,
        cd_bay: 0.0,
        cd_idle: 0.022,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.78,
            peak_mach: 1.05,
            peak: 0.070,
            supersonic: 0.038,
        },
        n_max: 7.33,
        n_min: -3.0,
        roll_rate: 2.4,
        pitch_rate_max: 0.42,
        push_rate: 0.5,
        yaw_rate_max: 0.4,
        rotate_rate: ROTATE_RATE,
        swing_wing: Some(SwingWing {
            forward: 16.0 * std::f32::consts::PI / 180.0,
            back: 72.5 * std::f32::consts::PI / 180.0,
            mach: (0.55, 0.92),
            travel: 8.0,
            cl_alpha: 2.6,
            cd_k: 0.26,
            drag_rise_later: 0.10,
            wave_drag: 0.60,
        }),
        vtol: None,
    };

    pub const TORNADO: Aero = Aero {
        wing_loading: 147.0,
        dry_weight: 31_000.0,
        ref_weight: 42_000.0,
        thrust_ratio: 0.43,
        ab_thrust_ratio: 0.81,
        ab_thrust_mach: 0.6,
        // Turbofans with a high bypass for a fighter: ram drag low down.
        thrust_mach: -0.2,
        cl_alpha: 4.6,
        alpha_stall: 0.38,
        alpha_stall_neg: -0.26,
        alpha_limit: 0.33,
        alpha_limit_neg: -0.22,
        cl_flaps: 0.9,
        alpha_flaps: 0.04,
        cd0: 0.028,
        cd_k: 0.10,
        cd_sep: 0.5,
        cl_sep: 1.0,
        cd_gear: 0.025,
        cd_flaps: 0.06,
        cd_speed_brake: 0.10,
        cd_bay: 0.0,
        cd_idle: 0.025,
        cy_beta: 0.8,
        drag_rise: DragRise::Supersonic {
            start: 0.8,
            peak_mach: 1.05,
            peak: 0.06,
            supersonic: 0.045,
        },
        n_max: 7.5,
        n_min: -3.0,
        roll_rate: 3.0,
        pitch_rate_max: 0.5,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: Some(SwingWing {
            forward: 25.0 * std::f32::consts::PI / 180.0,
            back: 67.0 * std::f32::consts::PI / 180.0,
            mach: (0.6, 0.9),
            travel: 6.0,
            cl_alpha: 3.2,
            cd_k: 0.24,
            drag_rise_later: 0.08,
            wave_drag: 0.65,
        }),
        vtol: None,
    };

    /// A-10C: two TF34 turbofans (18,000 lb static, falling off steeply with speed) against
    /// 38,000 lb with full internal fuel and the cannon's ammunition, a long straight wing (75
    /// lb/ft^2) and a draggy airframe: about 380 kt low down, a 120 kt clean stall, 7.3 g, no
    /// afterburner.
    pub const A10: Aero = Aero {
        wing_loading: 75.0,
        dry_weight: 27_500.0,
        ref_weight: 38_000.0,
        thrust_ratio: 0.48,
        ab_thrust_ratio: 0.0,
        ab_thrust_mach: 0.0,
        // High bypass turbofans: much of the static thrust is gone at speed.
        thrust_mach: -0.6,
        cl_alpha: 5.0,
        alpha_stall: 0.30,
        alpha_stall_neg: -0.22,
        alpha_limit: 0.27,
        alpha_limit_neg: -0.20,
        cl_flaps: 0.5,
        alpha_flaps: 0.03,
        cd0: 0.046,
        cd_k: 0.062,
        cd_sep: 0.5,
        cl_sep: 1.1,
        cd_gear: 0.02,
        cd_flaps: 0.05,
        // The split ailerons (decelerons) open as speed brakes.
        cd_speed_brake: 0.15,
        cd_bay: 0.0,
        cd_idle: 0.02,
        cy_beta: 0.8,
        drag_rise: DragRise::Subsonic,
        n_max: 7.3,
        n_min: -3.0,
        roll_rate: 1.9,
        pitch_rate_max: 0.5,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// A-6C Intruder: two J52-P-8 turbojets (17,400 lb static) against 43,000 lb with full
    /// internal fuel (15,800 lb), a big moderately swept wing (529 ft^2, 81 lb/ft^2) with
    /// full-span slats and flaps, draggy under load with its pylons: about 560 kt low down,
    /// Mach 0.9 at altitude, a slow approach, 6.5 g, no afterburner.
    pub const A6: Aero = Aero {
        wing_loading: 81.0,
        dry_weight: 27_200.0,
        ref_weight: 43_000.0,
        thrust_ratio: 0.405,
        ab_thrust_ratio: 0.0,
        ab_thrust_mach: 0.0,
        // Turbojets, but in a blunt airframe: the installed thrust falls off with speed (it
        // stands for the drag rise of the thick wing and the stores at high subsonic speed).
        thrust_mach: -0.5,
        cl_alpha: 4.5,
        alpha_stall: 0.30,
        alpha_stall_neg: -0.20,
        alpha_limit: 0.27,
        alpha_limit_neg: -0.18,
        cl_flaps: 0.8,
        alpha_flaps: 0.04,
        cd0: 0.0168,
        cd_k: 0.13,
        cd_sep: 0.5,
        cl_sep: 1.0,
        cd_gear: 0.02,
        cd_flaps: 0.06,
        // The wingtips split open as speed brakes.
        cd_speed_brake: 0.12,
        cd_bay: 0.0,
        cd_idle: 0.02,
        cy_beta: 0.8,
        drag_rise: DragRise::Subsonic,
        n_max: 6.5,
        n_min: -2.4,
        roll_rate: 2.2,
        pitch_rate_max: 0.5,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: None,
    };

    /// AV-8B Harrier II: one Pegasus 11-61 (23,800 lb) against 21,750 lb with full internal
    /// fuel, a little less with the bleed to the reaction controls: it hovers at about 90% with
    /// the 6,000 lb of fuel it starts with. A thick supercritical wing (89
    /// lb/ft^2) with big slotted flaps, a large fan losing much of its thrust to ram drag with
    /// speed: about 570 kt low down, subsonic, 8 g. The nozzles turn 98.5 degrees in about a
    /// second, their hover stop at 84; it sits 5.5 degrees nose up on its short main gear.
    pub const AV8B: Aero = Aero {
        wing_loading: 89.0,
        dry_weight: 14_000.0,
        ref_weight: 21_750.0,
        thrust_ratio: 1.10,
        ab_thrust_ratio: 0.0,
        ab_thrust_mach: 0.0,
        thrust_mach: -0.62,
        cl_alpha: 4.6,
        alpha_stall: 0.40,
        alpha_stall_neg: -0.26,
        alpha_limit: 0.35,
        alpha_limit_neg: -0.22,
        cl_flaps: 0.6,
        alpha_flaps: 0.04,
        cd0: 0.030,
        cd_k: 0.11,
        cd_sep: 0.5,
        cl_sep: 1.1,
        cd_gear: 0.022,
        cd_flaps: 0.05,
        cd_speed_brake: 0.10,
        cd_bay: 0.0,
        cd_idle: 0.03,
        cy_beta: 0.8,
        drag_rise: DragRise::Subsonic,
        n_max: 8.0,
        n_min: -3.0,
        roll_rate: 2.8,
        pitch_rate_max: 0.5,
        push_rate: 0.6,
        yaw_rate_max: 0.5,
        rotate_rate: ROTATE_RATE,
        swing_wing: None,
        vtol: Some(Vtol {
            max_nozzle: 98.5 * std::f32::consts::PI / 180.0,
            // At the ground attitude the thrust points straight down.
            hover_stop: 84.0 * std::f32::consts::PI / 180.0,
            nozzle_rate: 1.7,
            rcs_bleed: 0.04,
            hover_rates: Vec3::new(0.8, 0.45, 0.5),
            momentum_drag: 0.08,
            ground_pitch: 5.5 * std::f32::consts::PI / 180.0,
        }),
    };

    /// C-5M Super Galaxy: four F138 high bypass turbofans (205,000 lbf static, falling off steeply
    /// with speed) on 6,200 ft^2 of swept wing. The empty airframe and a typical cargo weigh about
    /// 480,000 lb; it starts with 150,000 lb of its 332,000 lb of fuel. Big slotted flaps and
    /// slats for a 130-140 kt approach, about Mach 0.77 cruise, its limit Mach 0.85 or so; 2.5 g,
    /// slow to roll and pitch, slow to rotate.
    pub const C5: Aero = Aero {
        wing_loading: 131.0,
        dry_weight: 480_000.0,
        ref_weight: 812_000.0,
        thrust_ratio: 0.252,
        ab_thrust_ratio: 0.0,
        ab_thrust_mach: 0.0,
        thrust_mach: -0.68,
        cl_alpha: 5.2,
        alpha_stall: 0.25,
        alpha_stall_neg: -0.18,
        alpha_limit: 0.22,
        alpha_limit_neg: -0.12,
        cl_flaps: 1.3,
        alpha_flaps: 0.02,
        cd0: 0.018,
        cd_k: 0.048,
        cd_sep: 0.5,
        // The slotted flaps and slats keep the flow attached to a high CL (the clean wing never
        // gets near it within its 2.5 g).
        cl_sep: 2.0,
        cd_gear: 0.015,
        cd_flaps: 0.06,
        // The spoilers.
        cd_speed_brake: 0.05,
        cd_bay: 0.0,
        cd_idle: 0.010,
        cy_beta: 0.6,
        drag_rise: DragRise::Subsonic,
        n_max: 2.5,
        n_min: -1.0,
        roll_rate: 0.35,
        pitch_rate_max: 0.14,
        push_rate: 0.6,
        yaw_rate_max: 0.15,
        rotate_rate: 0.05,
        swing_wing: None,
        vtol: None,
    };

    /// AC-130 gunship (a C-130H): four T56 turboprops of 4,590 shp (about 43,000 lbf static
    /// between them, the thrust falling off with speed as a propeller's does) on 1,745 ft^2 of
    /// straight wing. The airframe with its guns, ammunition and crew weighs about 100,000 lb;
    /// it starts with 30,000 lb of fuel. Flaps for a 100-110 kt approach, about 300 kt flat out,
    /// 3 g; it rolls into its orbit quicker than a jet transport.
    pub const C130: Aero = Aero {
        wing_loading: 89.0,
        dry_weight: 100_000.0,
        ref_weight: 155_000.0,
        thrust_ratio: 0.28,
        ab_thrust_ratio: 0.0,
        ab_thrust_mach: 0.0,
        thrust_mach: -1.4,
        cl_alpha: 5.0,
        alpha_stall: 0.35,
        alpha_stall_neg: -0.2,
        alpha_limit: 0.32,
        alpha_limit_neg: -0.14,
        cl_flaps: 1.1,
        alpha_flaps: 0.02,
        cd0: 0.026,
        cd_k: 0.045,
        cd_sep: 0.5,
        cl_sep: 2.4,
        cd_gear: 0.02,
        cd_flaps: 0.05,
        cd_speed_brake: 0.0,
        cd_bay: 0.0,
        cd_idle: 0.02,
        cy_beta: 0.7,
        drag_rise: DragRise::Subsonic,
        n_max: 3.0,
        n_min: -1.0,
        roll_rate: 0.6,
        pitch_rate_max: 0.2,
        push_rate: 0.7,
        yaw_rate_max: 0.2,
        rotate_rate: 0.12,
        swing_wing: None,
        vtol: None,
    };

    /// The airframe with its swing wing (if it has one) at `at` (0 fully forward .. 1 fully
    /// back).
    pub fn swept(&self, at: f32) -> Aero {
        let Some(w) = self.swing_wing else { return *self };
        let lerp = |a: f32, b: f32| a + (b - a) * at;
        let drag_rise = match self.drag_rise {
            DragRise::Supersonic { start, peak_mach, peak, supersonic } => DragRise::Supersonic {
                start: start + w.drag_rise_later * at,
                peak_mach: peak_mach + w.drag_rise_later * at,
                peak: peak * lerp(1.0, w.wave_drag),
                supersonic: supersonic * lerp(1.0, w.wave_drag),
            },
            d => d,
        };
        Aero {
            cl_alpha: lerp(self.cl_alpha, w.cl_alpha),
            cd_k: lerp(self.cd_k, w.cd_k),
            drag_rise,
            ..*self
        }
    }
}

/// Full rudder sideslip (rad).
const BETA_RUDDER: f32 = 0.1;
/// Lags (s): roll rate, yaw rate, sideslip correction, the limiters' angle of attack correction.
pub(super) const TAU_ROLL: f32 = 0.12;
pub(super) const TAU_RATE: f32 = 0.05;
const TAU_BETA: f32 = 0.3;
const TAU_LIMIT: f32 = 0.25;
/// How much more pitch rate than the load limit's a full pull asks for where the load is
/// measured.
const LOAD_LEAD: f32 = 1.25;
/// Pitch rate response: natural frequency (rad/s) and damping.
pub(super) const PITCH_OMEGA: f32 = 5.0;
pub(super) const PITCH_ZETA: f32 = 0.7;
/// Stick deflection (after shaping) below which the stick counts as released.
pub(super) const STICK_FREE: f32 = 0.003;
/// Flight path hold: earliest and latest seconds after the release it starts, the path rate
/// (rad/s) below which it may start, and its gain (1/s).
const HOLD_AFTER: f32 = 1.5;
pub(super) const HOLD_LATEST: f32 = 4.0;
const HOLD_SETTLED: f32 = 0.02;
const HOLD_GAIN: f32 = 0.5;
/// Near level flight (flight path within `HOLD_STEEPEST`, rad) the stick released holds the
/// path; in a dive, from there to `ONE_G_FROM` the fly-by-wire's neutral load goes over to 1 g, as a
/// g-command system's: a dive rounds out by itself. (Held at any angle, a dive went on
/// straight down as if on rails, ever faster.)
pub(super) const HOLD_STEEPEST: f32 = 0.26;
pub(super) const ONE_G_FROM: f32 = 0.52;
/// With the stick released the fly-by-wire flies at most this angle of attack (rad, ~12
/// degrees): slow, after a zoom climb or high up, the nose goes down and the speed comes back.
/// (It asked for what the path hold or 1 g wanted up to the limiter, and the aircraft sank on
/// nose up at 30 degrees as if gliding.)
pub(super) const ALPHA_FREE: f32 = 0.21;
/// Terrain following: pitch rate per radian of flight path error, the flight path angle led by
/// its rate over `TF_LEAD` seconds (damping the bobbing the path's lag behind the nose gives).
const TF_GAIN: f32 = 3.0;
const TF_LEAD: f32 = 0.5;
/// Auto trim: trim (stick) per second per radian of flight path error held, and the share of
/// the roll bias trimmed out per second with the stick released.
const TRIM_PATH_GAIN: f32 = 0.5;
const TRIM_ROLL_GAIN: f32 = 2.0;
/// The path trim integrates at most this share of the rate the path hold's gain allows against
/// the flight path's lag behind the nose (long high up and slow): faster, the two fought each
/// other into a growing porpoise (stick released at 35,000 ft, 3 g either way within a minute).
const TRIM_STABLE: f32 = 0.6;

/// Jet-borne flight: the dynamic pressures (psf) where the wing's control laws start taking
/// over from the reaction controls and have taken over, the nozzle angles (rad) where the
/// reaction controls' bleed valves start opening and are open, the raw stick deflection below
/// which the attitude is held and the hold's gain (1/s).
const JET_Q: (f32, f32) = (20.0, 70.0);
const RCS_OPEN: (f32, f32) = (0.10, 0.25);
const HOVER_STICK_FREE: f32 = 0.05;
const HOVER_HOLD_GAIN: f32 = 2.0;
/// Nozzle keys held: the lever's travel per second (45 degrees of the Harrier's 98.5), and how
/// long they push against the hover stop before the lever goes on to the braking stop (s).
const NOZZLE_KEY_RATE: f32 = 45.0 / 98.5;
const NOZZLE_STOP_PUSH: f32 = 0.5;

/// Ground: rolling friction, wheel brakes (g), the usual nose-up rotation rate (rad/s,
/// `Aero::rotate_rate`), tail strike pitch.
const ROLL_FRICTION: f32 = 0.02;
const WHEEL_BRAKES: f32 = 1.0;
const ROTATE_RATE: f32 = 0.15;
pub(super) const MAX_GROUND_PITCH: f32 = 0.22;

#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct State {
    /// Velocity (ft/s, Bevy frame).
    pub(super) vel: Vec3,
    /// Roll rate about the flight path, body pitch rate, body yaw rate (right), rad/s.
    pub(super) rates: Vec3,
    /// `vel` has been set up from the scalar speed.
    pub(super) init: bool,
    /// Pitch acceleration of the second-order pitch rate response (rad/s^2).
    pub(super) q_dot: f32,
    /// Flap extension 0..1.
    pub(super) flap_pos: f32,
    /// Seconds since the stick was released (0 while it is moved).
    pub(super) released: f32,
    /// Flight path angle held with the stick released (rad).
    pub(super) hold: Option<f32>,
    /// Jet-borne: the pitch and roll held with the stick released (rad).
    #[serde(default)]
    attitude: Option<(f32, f32)>,
    /// Seconds a held nozzle key has pushed the lever against the hover stop.
    #[serde(default)]
    stop_push: f32,
}

impl State {
    /// Flap extension 0..1.
    pub(super) fn flap_pos(&self) -> f32 {
        self.flap_pos
    }

    /// Direction of the velocity once the model runs and the aircraft moves.
    pub(super) fn velocity(&self) -> Option<Vec3> {
        (self.init && self.vel.length_squared() > 1.0).then(|| self.vel.normalize())
    }
}

/// (density ratio, speed of sound ft/s) at an altitude in feet.
pub(crate) fn atmosphere(h: f32) -> (f32, f32) {
    let h = h.clamp(0.0, 60000.0);
    if h < 36089.0 {
        let theta = 1.0 - 6.875_6e-6 * h;
        (theta.powf(4.2559), 1116.4 * theta.sqrt())
    } else {
        (0.2971 * (-(h - 36089.0) / 20806.0).exp(), 1116.4 * 0.7519f32.sqrt())
    }
}

/// The pitch and roll (rad) of a carrier's deck under the aircraft along its heading (none on
/// land, where the modern model rolls level).
fn deck_slope(a: &Aircraft) -> (f32, f32) {
    if a.over_deck { a.ground_slope } else { (0.0, 0.0) }
}

/// Pitch at rest on the gear (rad): level, or a V/STOL type's nose up on its short main gear.
fn ground_pitch(ae: &Aero) -> f32 {
    ae.vtol.map_or(0.0, |v| v.ground_pitch)
}

/// Lift slope (1/rad): the flaps steepen it, adding `cl_flaps` at their stall angle, so the
/// lift still starts from 0 at 0 angle of attack (level flight with them out needs some, the
/// nose above the flight path, not below it).
fn cl_slope(ae: &Aero, a: &Aircraft) -> f32 {
    ae.cl_alpha + ae.cl_flaps / (ae.alpha_stall + ae.alpha_flaps) * a.modern.flap_pos
}

fn alpha_stall(ae: &Aero, a: &Aircraft) -> f32 {
    let s = ae.alpha_stall + ae.alpha_flaps * a.modern.flap_pos;
    if a.damage.heavy_stall { s - 0.06 } else { s }
}

pub(super) fn alpha_limit(ae: &Aero, a: &Aircraft) -> f32 {
    let l = ae.alpha_limit + ae.alpha_flaps * a.modern.flap_pos;
    if a.damage.heavy_stall { l - 0.06 } else { l }
}

/// Lift coefficient: linear to the stall, then falling off to 60% of the peak.
fn lift_coefficient(ae: &Aero, a: &Aircraft, alpha: f32) -> f32 {
    let slope = cl_slope(ae, a);
    let (hi, lo) = (alpha_stall(ae, a), ae.alpha_stall_neg);
    let peak = |s: f32| slope * s;
    if alpha > hi {
        let p = peak(hi);
        (p - (alpha - hi) * 2.0).max(0.6 * p)
    } else if alpha < lo {
        let p = peak(lo);
        (p - (alpha - lo) * 2.0).min(0.6 * p)
    } else {
        peak(alpha)
    }
}

/// The load the wing gives per radian (g) at dynamic pressure `qbar`, and the 1 g stall speed
/// (ft/s) in air of density ratio `sigma`, at the weight now.
pub(super) fn wing(ae: &Aero, a: &Aircraft, qbar: f32, sigma: f32) -> (f32, f32) {
    let loading = ae.wing_loading * (ae.dry_weight + a.fuel) / ae.ref_weight;
    let cl = (cl_slope(ae, a) * alpha_limit(ae, a)).max(1e-3);
    (qbar / loading * cl_slope(ae, a), (2.0 * loading / (RHO0 * sigma * cl)).sqrt())
}

/// Load factor that holds the flight path: up to 60 degrees of bank, fading to 0 at 90 degrees,
/// -1 g inverted.
pub(super) fn neutral_load(gamma: f32, roll: f32) -> f32 {
    let c = roll.cos();
    let f = if c >= 0.5 {
        1.0 / c
    } else if c >= 0.0 {
        4.0 * c
    } else {
        c
    };
    gamma.cos() * f
}

/// The air an aircraft flies through and what it does to it, for the control laws: speeds in
/// ft/s, angles in rad, directions in the Bevy frame.
pub(super) struct AirData {
    pub speed: f32,
    /// Direction through the air.
    pub vhat: Vec3,
    pub alpha: f32,
    pub beta: f32,
    pub qbar: f32,
    /// The velocity's change (ft/s^2), and its rise over the ground.
    pub accel: Vec3,
    pub climb: f32,
    /// Load (g) per radian of angle of attack.
    pub per_alpha: f32,
    /// The load now, where it is measured; else it goes by the angle of attack.
    pub load: Option<f32>,
    /// The pitch acceleration (rad/s^2) its surfaces can count on: how fast a pitch rate can be
    /// stopped at the limiter.
    pub pitch_power: f32,
    /// How far reaction controls fly it (`Vtol::jet_borne`).
    pub jet: f32,
    /// The stall speed at 1 g as it is.
    pub stall_1g: f32,
}

/// What the control laws want: the roll rate about `roll_axis` (Bevy frame, unit), the body's
/// pitch and yaw rate (nose up, right), rad/s.
pub(super) struct RateCommand {
    pub p: f32,
    pub q: f32,
    pub r: f32,
    pub roll_axis: Vec3,
    /// The autopilot or the crash protection asks for them, not the pilot.
    pub automatic: bool,
}

/// The fly-by-wire control laws in the air (see the module's comment): the rates for the
/// pilot's shaped `sticks` (roll, pitch, rudder), the autopilot or the crash protection.
pub(super) fn control_laws(
    a: &mut Aircraft,
    controls: &FlightControls,
    k: &FlightConstants,
    ae: &Aero,
    d: &AirData,
    sticks: Vec3,
    dt: f32,
) -> RateCommand {
    let Vec3 { x: roll_stick, y: pitch_stick, z: rudder } = sticks;
    let &AirData { speed, vhat, alpha, beta, qbar, accel, jet, .. } = d;
    let (heading, pitch, roll) = a.euler();
    let vz = a.view_z();
    let fwd = a.orientation * Vec3::NEG_Z;
    let up = a.orientation * Vec3::Y;
    let right = a.orientation * Vec3::X;
    let gamma = vhat.y.clamp(-1.0, 1.0).asin();
    let roll_b = to_bam(roll);
    // Rates that keep the nose with the turning flight path (the angle of attack constant).
    let a_perp = accel - vhat * accel.dot(vhat);
    let path_rate = if speed > 1.0 { vhat.cross(a_perp) / speed } else { Vec3::ZERO };
    let q_path = path_rate.dot(right);
    let n0 = neutral_load(gamma, roll);
    let v = speed.max(50.0);
    // Turn compensation: the body pitch rate of a level turn at this bank (nose held up in
    // banks to 60 degrees, fading out towards 90); in a steep dive that of 1 g. (Not in a climb:
    // there 1 g is more than holds it, and the nose went on up by itself, over the top.)
    let steep = smooth((-gamma - HOLD_STEEPEST) / (ONE_G_FROM - HOLD_STEEPEST));
    let n_free = n0 + (neutral_load(0.0, roll) - n0) * steep;
    let q_turn = (n_free - gamma.cos() * roll.cos()).max(0.0) * G / v;
    // Pilot: pitch rate, at most what gives the load factor limits.
    // (A little past them where the load is measured: the limiter below holds it there, and
    // without it the angle of attack lags too far behind for a full pull ever to get there.)
    let past = if d.load.is_some() { LOAD_LEAD } else { 1.0 };
    let q_stick = if pitch_stick >= 0.0 {
        pitch_stick * ae.pitch_rate_max.min((ae.n_max - n0).max(0.0) * G / v * past)
    } else {
        pitch_stick * (ae.pitch_rate_max * ae.push_rate).min((n0 - ae.n_min).max(0.0) * G / v)
    };
    let free = pitch_stick.abs() < STICK_FREE && !a.autopilot();
    let st = &mut a.modern;
    st.released = if free { st.released + dt } else { 0.0 };
    // Flight path hold once the path has caught up with the nose (wings within 60 degrees,
    // near level flight).
    let gamma_rate = path_rate.dot(right) * roll.cos();
    if !free || roll.cos() < 0.5 {
        st.hold = None;
    } else if st.hold.is_none()
        && st.released > HOLD_AFTER
        && (gamma_rate.abs() < HOLD_SETTLED || st.released > HOLD_LATEST)
        && gamma.abs() < HOLD_STEEPEST
    {
        st.hold = Some(gamma);
    }
    let mut q_cmd =
        q_turn + q_stick + st.hold.map_or(0.0, |g0| (g0 - gamma) * HOLD_GAIN * roll.cos());
    let mut p_cmd = roll_stick * ae.roll_rate * (qbar / ROLL_Q_FULL).clamp(0.25, 1.0);
    // Damaged control surfaces: out of trim or flapping, whatever the fly-by-wire wants;
    // the trim adds to them.
    let (roll_fault, pitch_fault) = a.damage.control_bias(a.time);
    let (roll_fault, pitch_fault) = (roll_fault + a.stick_trim.x, pitch_fault + a.stick_trim.y);
    // Auto trim: the held flight path's error is trimmed out (what the path hold alone
    // leaves against a pitch bias), and with the stick released the roll bias. Not while
    // jet-borne: the reaction controls hold the attitude there and the path follows the
    // nozzles, so the trim would run to its stop and pitch the nose up once on the wing.
    if a.auto_trim && !a.autopilot() {
        let lag = v / (G * d.per_alpha.max(1e-3));
        let gain = TRIM_PATH_GAIN.min(TRIM_STABLE * HOLD_GAIN / (lag * ae.pitch_rate_max));
        let pitch_trim = a.modern.hold.map_or(0.0, |g0| (g0 - gamma) * gain);
        let roll_free = stick_released(controls).0;
        let roll_trim = if roll_free { -roll_fault * TRIM_ROLL_GAIN } else { 0.0 };
        a.move_trim(Vec2::new(roll_trim, pitch_trim) * (1.0 - jet) * dt);
    }
    let mut automatic = a.autopilot();
    if a.autopilot() {
        // Bank toward the waypoint bearing (at most 30 degrees, more in the AI pilot's hard
        // turns), hold the altitude.
        let (most, rate) = a.ap_bank.map_or((0.52, 0.5), |b| (b, ae.roll_rate.min(2.0)));
        // The stall margin: the bank and load it may take, the climb it may ask for.
        let margin = speed / d.stall_1g.max(1.0);
        let n_safe = (margin / AP_STALL_MARGIN).powi(2);
        let safe_bank = if n_safe > 1.0 { (1.0 / n_safe).acos() } else { 0.0 };
        let most = if jet > 0.0 { most } else { most.min(safe_bank.max(AP_LEAST_BANK)) };
        let e = bam(bam_diff(a.waypoint_bearing, to_bam(heading)));
        let mut bank = (e * 1.5).clamp(-most, most);
        let climb_room =
            ((margin - AP_STALL_MARGIN) / (AP_CLIMB_MARGIN - AP_STALL_MARGIN)).clamp(0.0, 1.0);
        let gamma_cmd = ((a.autopilot_alt - vz) * 0.0005).clamp(-0.17, 0.17 * climb_room);
        // A hard turn while the heading is well off: a load towards the limit at the bank
        // that keeps it level (eased off as the path sinks below the altitude hold's),
        // pulled as the bank comes in.
        let hard = match a.ap_bank {
            Some(_) if a.tf_gamma.is_none() => {
                ((e.abs() - HARD_TURN_FROM) / HARD_TURN_FULL).clamp(0.0, 1.0)
            }
            _ => 0.0,
        };
        let mut pull = 0.0;
        if hard > 0.0 {
            // (No more load than the most bank keeps about level: a gentler hard turn, the
            // AI pilot's bombing run's, would climb away under the full one.)
            let n_hard = (1.0 + (ae.n_max * HARD_LOAD - 1.0).max(0.0) * hard)
                .min(HARD_LIFT / most.cos().max(0.05))
                .min(n_safe.max(1.0));
            let level = (1.0 / n_hard).acos().min(most);
            let sink = ((gamma_cmd - gamma - HARD_SINK).max(0.0) * HARD_EASE).min(HARD_EASE_MOST);
            let b = bank.abs().max(level);
            bank = e.signum() * (b - sink).max(b.min(0.52));
            let k = (roll * e.signum() / bank.abs().max(0.1)).clamp(0.0, 1.0);
            pull = (n_hard - n0).max(0.0) * k * k * G / v;
        }
        p_cmd = ((bank - roll) * 2.0).clamp(-rate, rate);
        q_cmd = match a.tf_gamma {
            // Terrain following: the radar's flight path, pulling up to 4 g more and pushing
            // over to -0.5 g.
            Some(gamma_cmd) => {
                let gamma_dot = a_perp.y / (v * gamma.cos().max(0.1));
                let led = gamma + gamma_dot * TF_LEAD;
                q_turn + ((gamma_cmd - led) * TF_GAIN).clamp(-1.5 * G / v, 4.0 * G / v)
            }
            None => q_turn + ((gamma_cmd - gamma) * 0.8).clamp(-0.5 * G / v, 2.0 * G / v) + pull,
        };
    }
    // Crash protection: wings level and pull when the ground is less than 3 s away (not
    // while terrain following, which flies lower and clears the ground itself).
    if k.landing == 0
        && jet < 0.5
        && !a.terrain_following()
        && !a.gear_down
        && d.climb < 0.0
        && a.altitude - a.ground_altitude + d.climb * 3.0 < 150.0
        && roll_b.abs() < 24576.0
    {
        p_cmd = (-roll * 3.0).clamp(-ae.roll_rate, ae.roll_rate);
        q_cmd = q_cmd.max(q_path + (4.0 - n0).max(0.0) * G / v);
        a.modern.hold = None;
        automatic = true;
    }
    q_cmd += pitch_fault * ae.pitch_rate_max;
    // Stick released: no more than a moderate angle of attack, and no path hold that would
    // take more (not jet-borne, where the reaction controls hold the attitude).
    if free && jet < 0.5 {
        let most = q_path + (ALPHA_FREE - alpha) / TAU_LIMIT;
        if q_cmd > most {
            q_cmd = most;
            if alpha > ALPHA_FREE {
                a.modern.hold = None;
            }
        }
    }
    // Limiters: the angle of attack stays within the limiter angles and the angles that give
    // the load factor limits (corrected towards them near the limits only).
    // The angle of attack that gives load `n`, and `or` without the air for it: from the load
    // measured where there is one.
    let at_load = |n: f32, or: f32| match d.load {
        _ if d.per_alpha <= 1e-3 * cl_slope(ae, a) => or,
        Some(now) => alpha + (n - now) / d.per_alpha,
        None => n / d.per_alpha,
    };
    let lo_n = at_load(ae.n_min, ae.alpha_limit_neg);
    let hi_n = at_load(ae.n_max, alpha_limit(ae, a));
    let hi = alpha_limit(ae, a).min(hi_n);
    let lo = ae.alpha_limit_neg.max(lo_n).min(hi);
    let room = |to: f32| {
        let e = to - alpha;
        (e / TAU_LIMIT).abs().min((2.0 * d.pitch_power * e.abs()).sqrt()) * e.signum()
    };
    q_cmd = q_cmd.min(q_path + room(hi)).max(q_path + room(lo));
    // Past the stall the nose drops.
    if alpha > alpha_stall(ae, a) {
        q_cmd -= (alpha - alpha_stall(ae, a)) * 4.0;
    }
    p_cmd += roll_fault * ae.roll_rate * (qbar / ROLL_Q_FULL).clamp(0.25, 1.0);
    let mut r_cmd = (-path_rate.dot(up) + (beta + rudder * BETA_RUDDER) / TAU_BETA)
        .clamp(-ae.yaw_rate_max, ae.yaw_rate_max);
    // Jet-borne: the reaction controls fly body rates, the attitude held with the stick
    // released, the pedals yawing; blended into the wing's control laws as the air builds
    // up, the roll moving from the body axis to the flight path.
    let mut roll_axis = vhat;
    match &ae.vtol {
        Some(v) if jet > 0.0 => {
            let hr = v.hover_rates;
            let hold = a.modern.attitude.get_or_insert((pitch, roll));
            let pitch_free = controls.pitch.abs() < HOVER_STICK_FREE;
            let roll_free = controls.roll.abs() < HOVER_STICK_FREE;
            if !pitch_free {
                hold.0 = pitch;
            }
            if !roll_free {
                hold.1 = roll;
            }
            let q_h =
                if pitch_free { (hold.0 - pitch) * HOVER_HOLD_GAIN } else { pitch_stick * hr.y };
            let roll_err = (hold.1 - roll + PI).rem_euclid(TAU) - PI;
            let p_h = if roll_free { roll_err * HOVER_HOLD_GAIN } else { roll_stick * hr.x };
            let r_h = rudder * hr.z;
            let mix = |c: f32, h: f32| c + (h - c) * jet;
            p_cmd = mix(p_cmd.clamp(-ae.roll_rate, ae.roll_rate), p_h.clamp(-hr.x, hr.x));
            q_cmd = mix(q_cmd.clamp(-2.0, 2.0), q_h.clamp(-hr.y, hr.y));
            r_cmd = mix(r_cmd, r_h);
            roll_axis = (vhat * (1.0 - jet) + fwd * jet).normalize_or(fwd);
        }
        _ => a.modern.attitude = None,
    }
    RateCommand { p: p_cmd, q: q_cmd, r: r_cmd, roll_axis, automatic }
}

/// Moves the flaps towards where their lever has them.
pub(super) fn move_flaps(a: &mut Aircraft, dt: f32) {
    let to = if a.flaps { 1.0 } else { 0.0 };
    let step = dt / FLAP_TIME;
    a.modern.flap_pos += (to - a.modern.flap_pos).clamp(-step, step);
}

/// The pilot's stick (roll, pitch) and rudder as the control laws take them: shaped, shaken by
/// turbulence and damage. A hand on the stick takes the autopilot out.
pub(super) fn shaped_sticks(
    a: &mut Aircraft,
    controls: &FlightControls,
    k: &FlightConstants,
) -> Vec3 {
    let roll_stick = controls.roll.clamp(-1.0, 1.0);
    let pitch_stick = controls.pitch.clamp(-1.0, 1.0);
    let rudder = controls.yaw.clamp(-1.0, 1.0);
    if roll_stick.abs() > 0.06 || pitch_stick.abs() > 0.06 || a.damage.autopilot_failed {
        a.autopilot_alt = 0.0;
    }
    // Squared stick shaping: fine control around the centre, full authority at the stops.
    let mut roll_stick = roll_stick * roll_stick.abs();
    let mut pitch_stick = pitch_stick * pitch_stick.abs();

    // Turbulence (the classic model's strength, in stick units): low level, gear down, damage.
    let vz = a.view_z();
    let mut turb =
        if k.landing > 0 { ((500.0 - vz) * a.knots() / 8192.0).floor().max(0.0) } else { 0.0 };
    if a.gear_down {
        turb += ((a.knots() - 200.0) / 16.0).clamp(0.0, 32.0);
    }
    if a.flaps {
        turb = (turb / 2.0).floor();
    }
    turb += a.damage.stick_jitter;
    if turb > 0.0 && !a.on_ground {
        roll_stick += (rand::random_range(0.0..turb) - turb / 2.0) / 126.0;
        pitch_stick += (rand::random_range(0.0..turb) - turb / 2.0) / 2.0 / 42.0;
    }
    Vec3::new(roll_stick, pitch_stick, rudder)
}

pub(super) fn step(
    a: &mut Aircraft,
    pos: &mut WorldPos,
    tf: &mut Transform,
    dt: f32,
    controls: &FlightControls,
    k: &FlightConstants,
    theater: Option<&Theater>,
) {
    // A swing wing as it is swept now.
    let swept = k.aero.swept(a.wing_sweep);
    let ae = &swept;
    a.time += dt;
    if a.ended.is_some() {
        return;
    }
    if !a.modern.init {
        a.modern.init = true;
        a.modern.flap_pos = if a.flaps { 1.0 } else { 0.0 };
        let speed = a.velocity / 16.0;
        a.modern.vel = a.orientation * Vec3::NEG_Z * speed;
        if a.on_ground {
            a.modern.vel.y = 0.0;
        } else {
            // Airborne start: trimmed, the nose raised above the flight path by the 1 g angle of
            // attack, and the path held.
            let (sigma, _) = atmosphere(a.altitude);
            let per_cl = 0.5 * RHO0 * sigma * speed * speed
                / (ae.wing_loading * (ae.dry_weight + a.fuel) / ae.ref_weight);
            if per_cl > 1e-3 {
                let (_, _, roll) = a.euler();
                let n0 =
                    neutral_load(a.modern.vel.normalize_or_zero().y.clamp(-1.0, 1.0).asin(), roll)
                        .max(0.0);
                let alpha = (n0 / per_cl / cl_slope(ae, a)).clamp(0.0, alpha_limit(ae, a));
                a.orientation = (a.orientation * Quat::from_rotation_x(alpha)).normalize();
            }
            a.modern.hold = Some(a.modern.vel.normalize_or_zero().y.clamp(-1.0, 1.0).asin());
            a.modern.released = HOLD_LATEST;
        }
    }
    let (heading, pitch, _) = a.euler();
    let air = !a.on_ground;
    move_flaps(a, dt);
    if let Some(v) = &ae.vtol {
        move_nozzles(a, v, controls, dt);
    }

    let sticks = shaped_sticks(a, controls, k);
    let Vec3 { x: roll_stick, y: pitch_stick, z: rudder } = sticks;
    engine(a, controls, k, dt);

    // --- air data: the aircraft flies through the moving air (`vel` is over the ground).
    let mut vel = a.modern.vel;
    let mut rates = a.modern.rates;
    let wind = if air { a.wind } else { Vec3::new(a.wind.x, 0.0, a.wind.z) };
    let v_air = vel - wind;
    let speed = v_air.length();
    let vhat = if speed > 1.0 { v_air / speed } else { a.orientation * Vec3::NEG_Z };
    let (sigma, sound) = atmosphere(a.altitude);
    let qbar = 0.5 * RHO0 * sigma * speed * speed;
    let mass = (ae.dry_weight + a.fuel) / ae.ref_weight;
    let fwd = a.orientation * Vec3::NEG_Z;
    let up = a.orientation * Vec3::Y;
    let right = a.orientation * Vec3::X;
    let vb = a.orientation.inverse() * v_air;
    let (alpha, beta) =
        if speed > 1.0 { ((-vb.y).atan2(-vb.z), vb.x.atan2(-vb.z)) } else { (pitch, 0.0) };
    let mach = speed / sound;

    // --- aerodynamic and thrust accelerations (g per unit of q * CL / wing loading)
    let per_cl = qbar / (ae.wing_loading * mass);
    let cl = lift_coefficient(ae, a, alpha);
    let mut cd = ae.cd0 + ae.cd_k * cl * cl + ae.cd_sep * (cl.abs() - ae.cl_sep).max(0.0).powi(2);
    if a.gear_down {
        cd += ae.cd_gear;
    }
    cd += ae.cd_flaps * a.modern.flap_pos;
    if a.brakes && air {
        cd += ae.cd_speed_brake;
    }
    if a.bay_open {
        cd += ae.cd_bay;
    }
    if alpha > alpha_stall(ae, a) {
        cd += (alpha - alpha_stall(ae, a)) * 1.5;
    }
    cd += ae.drag_rise.cd(mach);
    cd += ae.cd_idle * (1.0 - a.thrust / 100.0).clamp(0.0, 1.0).powi(2);
    let dry = ae.thrust_ratio
        * (a.thrust / 100.0).clamp(0.0, 1.0).powf(THROTTLE_CURVE)
        * (1.0 + ae.thrust_mach * mach.min(2.0));
    let ab = (ae.ab_thrust_ratio - ae.thrust_ratio).max(0.0)
        * a.afterburner
        * (1.0 + ae.ab_thrust_mach * mach.min(2.0));
    let mut thrust = (dry + ab) * sigma.powf(THRUST_LAPSE) / mass;
    // Vectored thrust: the nozzles turn it down from along the nose; the reaction controls bleed
    // some off while they are live.
    let (thrust_dir, jet) = match &ae.vtol {
        Some(v) => {
            thrust *= 1.0 - v.rcs_bleed * bleed_open(a.nozzle);
            (fwd * a.nozzle.cos() + up * a.nozzle.sin(), v.jet_borne(a.nozzle, qbar))
        }
        None => (fwd, 0.0),
    };
    if jet > 0.5 {
        a.autopilot_alt = 0.0;
    }
    let lift_dir = (up - vhat * up.dot(vhat)).normalize_or(up);
    let side_dir = (right - vhat * right.dot(vhat)).normalize_or(right);
    let n_lift = per_cl * cl;
    let mut accel = (thrust_dir * thrust + lift_dir * n_lift
        - vhat * per_cl * cd
        - side_dir * per_cl * ae.cy_beta * beta)
        * G;
    accel.y -= G;
    if let Some(v) = &ae.vtol {
        accel -= v_air * v.momentum_drag * (a.thrust / 100.0).clamp(0.0, 1.0) * jet;
    }

    // Stall speed at the current load (velocity units) for the warnings.
    let cl_avail = cl_slope(ae, a) * alpha_limit(ae, a);
    let load = (a.gees / 16.0).max(1.0);
    a.stall_speed = (2.0 * load * ae.wing_loading * mass / (RHO0 * sigma * cl_avail)).sqrt() * 16.0;
    // Jet-borne the engine holds it up: no stall warnings.
    if jet > 0.0 {
        a.stall_speed *= (1.0 - 2.0 * jet).max(0.0);
    }

    if air {
        // --- control laws
        let d = AirData {
            speed,
            vhat,
            alpha,
            beta,
            qbar,
            accel,
            climb: vel.y,
            per_alpha: per_cl * cl_slope(ae, a),
            load: None,
            pitch_power: f32::INFINITY,
            jet,
            stall_1g: (2.0 * ae.wing_loading * mass / (RHO0 * sigma * cl_avail.max(1e-3))).sqrt(),
        };
        let RateCommand { p: p_cmd, q: q_cmd, r: r_cmd, roll_axis, .. } =
            control_laws(a, controls, k, ae, &d, sticks, dt);
        // Pitch rate: second-order response to its command.
        let st = &mut a.modern;
        st.q_dot += (PITCH_OMEGA * PITCH_OMEGA * (q_cmd - rates.y)
            - 2.0 * PITCH_ZETA * PITCH_OMEGA * st.q_dot)
            * dt;
        rates.y += st.q_dot * dt;
        let r = &mut rates;
        r.x += (p_cmd - r.x) * (dt / TAU_ROLL).min(1.0);
        r.z += (r_cmd - r.z) * (dt / TAU_RATE).min(1.0);
        let omega = roll_axis * r.x + right * r.y - up * r.z;
        a.orientation = (Quat::from_scaled_axis(omega * dt) * a.orientation).normalize();
        vel += accel * dt;
        a.gees = ((accel + Vec3::Y * G).dot(up) / G * 16.0).clamp(-k.max_gees, k.max_gees);
        a.roll_input = r.x / ae.roll_rate * 126.0;
        a.pitch_input = pitch_stick * 42.0;
    } else {
        // --- ground roll along the nose, lift unloading the wheels
        let flat = Vec3::new(heading.sin(), 0.0, -heading.cos());
        let mut along = vel.dot(flat);
        // The headwind along the nose: the air the wings meet on the roll.
        let headwind = -wind.dot(flat);
        // Lift and the nozzles' thrust unload the wheels.
        let weight_on_wheels = (1.0 - n_lift * pitch.cos() - thrust * thrust_dir.y).max(0.0);
        let mut decel = ROLL_FRICTION * weight_on_wheels;
        if a.brakes {
            decel += WHEEL_BRAKES * weight_on_wheels;
        }
        let drive = thrust * thrust_dir.dot(flat) - per_cl * cd;
        along += (drive * G - decel * G * along.signum()) * dt;
        if along < 0.5 && drive <= decel {
            along = along.max(0.0) * 0.5;
        }
        along = along.max(0.0);
        // On a carrier's catapult: held back, then thrown down the track (`catapult`).
        let launch = if ae.vtol.is_none() { a.catapult_speed(dt) } else { None };
        if let Some(v) = launch {
            along = v / 16.0;
        }
        // Landed on one: the wire pulls it to a stop, whatever the throttle.
        if let Some(v) = a.wire_speed(dt) {
            along = v / 16.0;
        }
        // Rotation above 0.8 of the 1 g stall speed, nose down again when released.
        let vs = a.stall_speed / 16.0 / load.sqrt();
        let mut new_pitch = pitch;
        let pull = controls.pitch.clamp(-1.0, 1.0);
        if along + headwind > 0.8 * vs && pull > 0.05 && launch.is_none() {
            new_pitch += pull * ae.rotate_rate * dt;
        } else {
            new_pitch -= ae.rotate_rate * 0.7 * dt;
        }
        // A carrier's deck tilts with the sea, the aircraft with it.
        let (sp, sr) = deck_slope(a);
        let new_pitch = new_pitch.clamp(ground_pitch(ae) + sp, MAX_GROUND_PITCH + sp);
        // Nosewheel steering by the rudder, else the stick; less authority with speed, and
        // none standing still (it turns only as it rolls).
        let steer = if launch.is_some() {
            0.0
        } else if rudder != 0.0 {
            rudder
        } else {
            roll_stick
        };
        let yaw_rate = steer
            * (0.6 * (1.0 - along / 250.0)).clamp(0.06, 0.6).min(super::taxi_yaw_limit(along));
        a.orientation = Aircraft::from_euler(heading + yaw_rate * dt, new_pitch, sr);
        // Lift off once the lift and the nozzles' thrust exceed the weight.
        let climb = ((n_lift * new_pitch.cos() + thrust * thrust_dir.y - 1.0) * G).max(0.0) * dt;
        vel = flat * along + Vec3::Y * climb;
        rates = Vec3::ZERO;
        a.modern.q_dot = 0.0;
        a.modern.released = 0.0;
        a.modern.hold = None;
        a.gees = 16.0;
        a.roll_input = 0.0;
        a.pitch_input = 0.0;
    }

    // --- integration
    let prev_alt = a.altitude;
    a.altitude += vel.y * dt;
    a.climb_rate = vel.y;
    let (mut east, mut north, _) = bevy_to_wu(pos.0);
    east += (vel.x * dt) as f64;
    north += (-vel.z * dt) as f64;
    let (_, _, roll_now) = a.euler();
    ground_contact(a, k, false, roll_now, prev_alt, east, north, theater, dt);
    if a.on_ground {
        vel.y = 0.0;
        if air && prev_alt > a.ground_altitude {
            // Touchdown: wings level (with a moving deck), the nose stays up until the speed
            // drops.
            let (h, p, _) = a.euler();
            let (sp, sr) = deck_slope(a);
            a.orientation =
                Aircraft::from_euler(h, p.clamp(ground_pitch(ae) + sp, MAX_GROUND_PITCH + sp), sr);
            let flat = Vec3::new(h.sin(), 0.0, -h.cos());
            vel = flat * vel.dot(flat).max(0.0);
        }
    }
    a.modern.vel = vel;
    a.modern.rates = rates;
    a.ground_vel = vel;
    // Speed through the air (on the ground, along the nose: the wheels hold it sideways).
    let v_air = if a.on_ground {
        let flat = (a.orientation * Vec3::NEG_Z).with_y(0.0).normalize_or_zero();
        flat * (vel - wind).dot(flat).max(0.0)
    } else {
        vel - wind
    };
    let speed = v_air.length();
    a.velocity = speed * 16.0;
    // Angle of attack as the flight path marker offset, the classic trim and lift.
    let vb = a.orientation.inverse() * v_air;
    let alpha = if speed > 1.0 && !a.on_ground { (-vb.y).atan2(-vb.z) } else { 0.0 };
    a.fpm = to_bam(alpha);
    a.trim = a.fpm * roll_now.cos();
    a.lift = a.fpm + 512.0;
    pos.0 = wu_to_bevy(east, north, a.view_z() as f64);
    tf.rotation = a.orientation;
}
