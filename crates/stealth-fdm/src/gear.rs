//! Contact points with the ground: wheels on struts and bits of structure (FGLGear).

use anyhow::{Context, Result};
use glam::{DMat3, DVec3};
use roxmltree::Node;
use serde::{Deserialize, Serialize};

use crate::xml::{location, number, text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brake {
    None,
    Left,
    Right,
    Center,
}

/// A contact point as the aircraft file describes it.
#[derive(Debug, Clone)]
pub struct Contact {
    pub name: String,
    /// A wheel on a strut (`BOGEY`), not a piece of structure.
    pub wheel: bool,
    /// Where it touches, uncompressed: structural, inches.
    pub at: DVec3,
    /// lbs/ft, lbs/(ft/s).
    pub spring: f64,
    pub damping: f64,
    pub rebound: f64,
    pub static_friction: f64,
    pub dynamic_friction: f64,
    pub rolling_friction: f64,
    /// Radians either way.
    pub max_steer: f64,
    pub castered: bool,
    pub retractable: bool,
    pub brake: Brake,
}

/// A contact point's state from one step to the next.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ContactState {
    /// On the ground.
    pub touching: bool,
    /// How far the strut (or structure) is pressed in (ft), and how fast (ft/s).
    pub compression: f64,
    pub speed: f64,
    /// The strut's force along its axis (lbs, positive pushing up).
    pub force: f64,
    /// The wheel's angle (rad) and its tyre's slip angle (deg).
    pub steer: f64,
    pub slip: f64,
    /// Friction last step (lbs): rolling and sideways, or against the motion.
    pub(crate) lambda: [f64; 3],
}

/// One friction force the solver works out: its direction, where it acts from the centre of
/// gravity (body axes, ft) and its limits.
#[derive(Clone, Copy)]
pub(crate) struct Friction {
    pub dir: DVec3,
    pub arm: DVec3,
    pub min: f64,
    pub max: f64,
    /// The contact and which of its forces this is.
    pub of: (usize, usize),
}

/// What a contact point needs to know about the aircraft and the ground this step.
pub(crate) struct Situation {
    /// The point from the centre of gravity (body axes, ft).
    pub arm: DVec3,
    /// The aircraft's velocity over the ground there is, and its turn rate (body axes).
    pub uvw: DVec3,
    pub pqr: DVec3,
    /// Height over the ground (ft), the ground's normal in local and body axes.
    pub height: f64,
    pub normal: DVec3,
    pub normal_body: DVec3,
    /// 0..1 up to down, each brake 0..1, -1..1 nose wheel to the right.
    pub gear: f64,
    pub brakes: [f64; 3],
    pub steer: f64,
    pub dt: f64,
}

impl Contact {
    pub(crate) fn read(n: Node, empty_weight: f64) -> Result<Self> {
        let name = n.attribute("name").unwrap_or("").to_string();
        let wheel = n.attribute("type") == Some("BOGEY");
        let get = |tag: &str, unit: &str| -> Result<Option<f64>> { number(n, tag, unit) };
        // Structure without figures of its own is as stiff as the aircraft is heavy.
        let (k, f) = if wheel { (0.0, 0.0) } else { (empty_weight, 1.0) };
        let damping = get("damping_coeff", "LBS/FT/SEC")?;
        let max_steer = get("max_steer", "DEG")?.unwrap_or(0.0);
        let castered = match get("castered", "")? {
            Some(c) => c != 0.0,
            None => max_steer == 360.0,
        };
        let brake = crate::xml::child(n, "brake_group").map_or("NONE", text);
        Ok(Self {
            at: location(n, None)?.with_context(|| format!("contact {name} without a location"))?,
            name,
            wheel,
            spring: get("spring_coeff", "LBS/FT")?.unwrap_or(k),
            damping: damping.unwrap_or(k),
            rebound: get("damping_coeff_rebound", "LBS/FT/SEC")?.or(damping).unwrap_or(k),
            static_friction: get("static_friction", "")?.unwrap_or(f),
            dynamic_friction: get("dynamic_friction", "")?.unwrap_or(f),
            rolling_friction: get("rolling_friction", "")?.unwrap_or(0.0),
            max_steer: max_steer.to_radians(),
            castered,
            retractable: get("retractable", "")?.unwrap_or(0.0) > 0.0,
            brake: match brake {
                "LEFT" => Brake::Left,
                "RIGHT" => Brake::Right,
                "CENTER" | "NOSE" | "TAIL" => Brake::Center,
                _ => Brake::None,
            },
        })
    }

    /// The strut's force on the aircraft (body axes) and where it acts; the friction forces it
    /// allows go to `friction`.
    pub(crate) fn run(
        &self,
        i: usize,
        st: &mut ContactState,
        s: &Situation,
        friction: &mut Vec<Friction>,
    ) -> (DVec3, DVec3) {
        // A wheel's strut points down the body's z axis.
        let projection = -s.normal_body.z;
        let stowed = self.retractable && s.gear <= 0.99;
        if stowed || s.height >= 0.0 || (self.wheel && projection <= 0.0) {
            let steer = if stowed { 0.0 } else { st.steer };
            *st = ContactState { steer, ..Default::default() };
            return (DVec3::ZERO, s.arm);
        }
        st.touching = true;
        // The normal's z is negative: up.
        let pressed = s.height * s.normal.z;
        let displaced = if self.wheel {
            st.compression = pressed / projection;
            DVec3::new(0.0, 0.0, -st.compression)
        } else {
            st.compression = pressed;
            pressed * s.normal_body
        };
        let arm = s.arm + displaced;
        let v = s.pqr.cross(arm) + s.uvw;
        if self.castered {
            if v.truncate().length() > 0.1 {
                st.steer = v.y.atan2(v.x.abs());
            }
        } else {
            st.steer = s.steer * self.max_steer;
        }

        // The wheel's own frame on the ground: rolling, sideways, up.
        let n = s.normal_body;
        let ahead = DVec3::new(st.steer.cos(), st.steer.sin(), 0.0);
        let side = n.cross(ahead).normalize_or_zero();
        let roll = (ahead - ahead.dot(n) * n).normalize_or_zero();
        let ground = DMat3::from_cols(roll, side, n);
        let vg = ground.transpose() * v;

        st.speed = 0.0;
        if s.dt > 0.0 {
            let max = st.compression / s.dt;
            let speed = if self.wheel { -vg.z / projection } else { -vg.z };
            st.speed = speed.clamp(-max, max);
        }
        let b = if st.speed >= 0.0 { self.damping } else { self.rebound };
        st.force = (st.compression * self.spring + st.speed * b).max(0.0);
        let normal_force = if self.wheel { st.force / projection } else { st.force };

        let sliding = vg.truncate().length();
        let mut add = |st: &mut ContactState, k: usize, dir: DVec3, min: f64, max: f64| {
            st.lambda[k] = st.lambda[k].clamp(min, max);
            friction.push(Friction { dir, arm, min, max, of: (i, k) });
        };
        if self.wheel {
            if sliding > 1e-3 {
                st.slip = -vg.y.atan2(vg.x.abs()).to_degrees();
            }
            let pedal = match self.brake {
                Brake::None => 0.0,
                Brake::Left => s.brakes[0],
                Brake::Right => s.brakes[1],
                Brake::Center => s.brakes[2],
            };
            let rolling =
                self.rolling_friction + pedal * (self.static_friction - self.rolling_friction);
            // Pacejka's tyre: stiffness, shape, peak, curvature.
            let x = 0.06 * st.slip;
            let sideways = self.static_friction * (2.8 * (x - 1.03 * (x - x.atan())).atan()).sin();
            let (r, y) = ((rolling * normal_force).abs(), (sideways * normal_force).abs());
            add(st, 0, roll, -r, r);
            add(st, 1, side, -y, y);
        } else if sliding > 1e-3 {
            let dir = ground * DVec3::new(vg.x, vg.y, 0.0) / sliding;
            add(st, 2, dir, -(self.dynamic_friction * normal_force).abs(), 0.0);
        } else {
            let r = (self.static_friction * normal_force).abs();
            add(st, 0, roll, -r, r);
            add(st, 1, side, -r, r);
        }
        (n * normal_force, arm)
    }
}

/// Works out the friction forces that hold the contacts still over the ground as far as their
/// limits allow (projected Gauss-Seidel, FGAccelerations::CalculateFrictionForces): `accel` and
/// `turn` are the aircraft's accelerations without them, with what it takes to stop its motion
/// within the step added. Returns the friction's force and moment.
pub(crate) fn solve(
    friction: &[Friction],
    contacts: &mut [ContactState],
    mass: f64,
    inverse_inertia: DMat3,
    accel: DVec3,
    turn: DVec3,
) -> (DVec3, DVec3) {
    let n = friction.len();
    let mut a = vec![0.0; n * n];
    let mut rhs = vec![0.0; n];
    for (i, f) in friction.iter().enumerate() {
        let v1 = f.dir / mass;
        let v2 = inverse_inertia * f.arm.cross(f.dir);
        for (j, g) in friction.iter().enumerate() {
            a[i * n + j] = g.dir.dot(v1 + v2.cross(g.arm));
        }
        let d = a[i * n + i];
        rhs[i] = -f.dir.dot(accel + turn.cross(f.arm)) / d;
        a[i * n..(i + 1) * n].iter_mut().for_each(|x| *x /= d);
    }
    let mut x: Vec<f64> = friction.iter().map(|f| contacts[f.of.0].lambda[f.of.1]).collect();
    for _ in 0..50 {
        let mut change = 0.0;
        for i in 0..n {
            let row = &a[i * n..(i + 1) * n];
            let error: f64 = rhs[i] - row.iter().zip(&x).map(|(a, x)| a * x).sum::<f64>();
            let new = (x[i] + error).clamp(friction[i].min, friction[i].max);
            change += (new - x[i]).abs();
            x[i] = new;
        }
        if change < 1e-5 {
            break;
        }
    }
    let (mut force, mut moment) = (DVec3::ZERO, DVec3::ZERO);
    for (f, x) in friction.iter().zip(&x) {
        contacts[f.of.0].lambda[f.of.1] = *x;
        force += *x * f.dir;
        moment += f.arm.cross(*x * f.dir);
    }
    (force, moment)
}
