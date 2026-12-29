//! The property tree, flattened: every property an aircraft file names is a slot in an array,
//! those the port itself reads and writes at fixed places ([`P`]).

use std::collections::HashMap;

macro_rules! properties {
    ($($id:ident $name:literal),* $(,)?) => {
        /// The properties the model fills in (or takes from the controls), by JSBSim's names.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(usize)]
        pub enum P { $($id),* }
        const NAMES: &[&str] = &[$($name),*];
    };
}

properties! {
    Qbar "aero/qbar-psf",
    QbarUw "aero/qbarUW-psf",
    QbarUv "aero/qbarUV-psf",
    Alpha "aero/alpha-rad",
    AlphaDeg "aero/alpha-deg",
    Beta "aero/beta-rad",
    BetaDeg "aero/beta-deg",
    MagBeta "aero/mag-beta-rad",
    AlphaDot "aero/alphadot-rad_sec",
    BetaDot "aero/betadot-rad_sec",
    Bi2Vel "aero/bi2vel",
    Ci2Vel "aero/ci2vel",
    ClSquared "aero/cl-squared",
    HbMac "aero/h_b-mac-ft",
    HbCg "aero/h_b-cg-ft",
    StallHyst "aero/stall-hyst-norm",
    WingArea "metrics/Sw-sqft",
    Span "metrics/bw-ft",
    Chord "metrics/cbarw-ft",
    WingIncidence "metrics/iw-rad",
    TailArea "metrics/Sh-sqft",
    TailArm "metrics/lh-ft",
    FinArea "metrics/Sv-sqft",
    FinArm "metrics/lv-ft",
    Mach "velocities/mach",
    Vt "velocities/vt-fps",
    UAero "velocities/u-aero-fps",
    VAero "velocities/v-aero-fps",
    WAero "velocities/w-aero-fps",
    PAero "velocities/p-aero-rad_sec",
    QAero "velocities/q-aero-rad_sec",
    RAero "velocities/r-aero-rad_sec",
    Rho "atmosphere/rho-slugs_ft3",
    DensityAltitude "atmosphere/density-altitude",
    Pressure "atmosphere/P-psf",
    Temperature "atmosphere/T-R",
    HAgl "position/h-agl-ft",
    Hsl "position/h-sl-ft",
    Weight "inertia/weight-lbs",
    CgX "inertia/cg-x-in",
    Elevator "fcs/elevator-pos-rad",
    MagElevator "fcs/mag-elevator-pos-rad",
    Aileron "fcs/aileron-pos-rad",
    LeftAileron "fcs/left-aileron-pos-rad",
    RightAileron "fcs/right-aileron-pos-rad",
    Rudder "fcs/rudder-pos-rad",
    Lef "fcs/lef-pos-rad",
    FlapDeg "fcs/flap-pos-deg",
    FlapNorm "fcs/flap-pos-norm",
    Flaperon "fcs/flaperon-mix-rad",
    SpeedbrakeRad "fcs/speedbrake-pos-rad",
    SpeedbrakeNorm "fcs/speedbrake-pos-norm",
    Tvc "fcs/tvc-pos-rad",
    ThrustNorm "fcs/thrust-norm",
    WingSweep "fcs/wing-sweep-norm",
    BayDoor "fcs/bay-door-pos-norm",
    IdleDrag "fcs/idle-drag-norm",
    GearNorm "gear/gear-pos-norm",
    RotorMu "propulsion/engine/advance-ratio",
    RotorInduced "propulsion/engine/vi-fps",
    RotorWashForward "propulsion/engine/theta-downwash-rad",
    RotorWashLeft "propulsion/engine/phi-downwash-rad",
    RotorCyclic "propulsion/engine/longitudinal-ctrl-rad",
}

/// The names while an aircraft is read.
pub(crate) struct Names {
    index: HashMap<String, usize>,
    /// What each starts at.
    pub defaults: Vec<f64>,
}

impl Names {
    pub fn new() -> Self {
        let index = NAMES.iter().enumerate().map(|(i, n)| (n.to_string(), i)).collect();
        Self { index, defaults: vec![0.0; NAMES.len()] }
    }

    /// The slot of a property, a new one for a name not seen before.
    pub fn slot(&mut self, name: &str) -> usize {
        let name = name.trim().trim_start_matches('/');
        // The first of an indexed property is the property without its index.
        let name = name.replace("[0]", "");
        if let Some(&i) = self.index.get(&name) {
            return i;
        }
        let i = self.defaults.len();
        self.defaults.push(0.0);
        self.index.insert(name, i);
        i
    }

    pub fn into_index(self) -> (HashMap<String, usize>, Vec<f64>) {
        (self.index, self.defaults)
    }
}
