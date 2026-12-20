//! The F-16's HUD control panel, on the right console ahead of the stick: eight switches of three
//! positions each, what the HUD shows by them (`HudView`, drawn by `hud::modern`).

use super::ded::{Ded, LINES};

/// A switch of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    /// VV/VAH (the vertical velocity too), VAH, OFF (figures for the scales).
    Scales,
    /// ATT/FPM (the pitch ladder and the flight path marker), FPM, OFF.
    Fpm,
    /// The DED's lines on the HUD, the pilot fault list's (PFL), OFF.
    Ded,
    /// The depressible reticle: STBY (alone), PRI (with the symbology), OFF.
    Depr,
    /// CAS, TAS, GND SPD.
    Velocity,
    /// ALT RADAR, BARO, AUTO (radar below `AUTO_FT`).
    Altitude,
    /// DAY, AUTO BRT, NIGHT.
    Brightness,
    /// TEST STEP (sprung: the next test picture), ON, OFF.
    Test,
}

pub const FWD: u8 = 0;
pub const MID: u8 = 1;
pub const AFT: u8 = 2;

/// With the altitude switch at AUTO the radar altitude shows below this height (ft).
pub const AUTO_FT: f32 = 1500.0;
/// The HUD's brightness at NIGHT (a share of DAY's).
const NIGHT: f32 = 0.45;
/// The test pictures TEST STEP goes through.
pub const TEST_PICTURES: u8 = 3;
/// Seconds TEST STEP stays held before it springs back to ON.
const SPRING_SECS: f32 = 0.6;

/// The switches' positions (by `Switch`; 0 forward .. 2 aft), and the test picture shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudPanel {
    at: [u8; 8],
    picture: u8,
    spring: f32,
}

impl Default for HudPanel {
    /// As the ground crew leaves it: every scale, true airspeed and barometric altitude (what
    /// the other aircraft's HUDs show), full brightness.
    fn default() -> Self {
        Self { at: [FWD, FWD, AFT, AFT, MID, MID, FWD, AFT], picture: 0, spring: 0.0 }
    }
}

impl HudPanel {
    pub fn at(&self, s: Switch) -> u8 {
        self.at[s as usize]
    }

    /// A step forward (from the forward position round to the aft one), or a step aft.
    pub fn turn(&mut self, s: Switch, forward: bool) {
        let at = &mut self.at[s as usize];
        if s == Switch::Test {
            // (Sprung at STEP: it goes back to ON by itself.)
            if forward && *at != AFT {
                *at = FWD;
                self.spring = SPRING_SECS;
                self.picture = (self.picture + 1) % TEST_PICTURES;
            } else {
                *at = if forward { MID } else { AFT };
                self.picture = 0;
            }
            return;
        }
        *at = match (*at, forward) {
            (FWD, true) => AFT,
            (n, true) => n - 1,
            (n, false) => (n + 1).min(AFT),
        };
    }

    pub fn tick(&mut self, dt: f32) {
        let test = &mut self.at[Switch::Test as usize];
        if *test == FWD {
            self.spring -= dt;
            if self.spring <= 0.0 {
                *test = MID;
            }
        }
    }

    /// The HUD's brightness by the switch, at a `daylight` of 0 (night) to 1.
    pub fn brightness(&self, daylight: f32) -> f32 {
        match self.at(Switch::Brightness) {
            FWD => 1.0,
            MID => NIGHT + (1.0 - NIGHT) * (daylight.clamp(0.0, 1.0) * 16.0).round() / 16.0,
            _ => NIGHT,
        }
    }

    /// The standby reticle alone (STBY).
    pub fn standby(&self) -> bool {
        self.at(Switch::Depr) == FWD
    }

    /// What the HUD shows by it: with the reticle `mils` under the boresight, the DED as it is
    /// and the faults.
    pub fn view(&self, mils: u16, ground_knots: f32, ded: &Ded, faults: &[&str]) -> HudView {
        HudView {
            scales: self.at(Switch::Scales),
            fpm: self.at(Switch::Fpm),
            reticle: (self.at(Switch::Depr) == MID).then_some(mils),
            velocity: self.at(Switch::Velocity),
            ground_knots: ground_knots.round() as i32,
            altitude: self.at(Switch::Altitude),
            lines: match self.at(Switch::Ded) {
                FWD => (0..LINES).map(|i| ded.line(i).replace(['^', '@'], " ")).collect(),
                MID => faults.iter().take(LINES).map(|f| f.to_string()).collect(),
                _ => Vec::new(),
            },
            test: (self.at(Switch::Test) != AFT).then_some(self.picture),
        }
    }
}

/// What the panel makes the HUD show (the switches' positions 0 forward .. 2 aft).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HudView {
    pub scales: u8,
    pub fpm: u8,
    /// The primary reticle, this many mils under the boresight.
    pub reticle: Option<u16>,
    pub velocity: u8,
    pub ground_knots: i32,
    pub altitude: u8,
    /// The DED's or the fault list's lines.
    pub lines: Vec<String>,
    /// The test picture instead of the symbology.
    pub test: Option<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Forward goes round, aft stops; TEST STEP springs back to ON with the next picture.
    #[test]
    fn switches_turn() {
        let mut p = HudPanel::default();
        p.turn(Switch::Scales, true);
        assert_eq!(p.at(Switch::Scales), AFT);
        p.turn(Switch::Scales, false);
        assert_eq!(p.at(Switch::Scales), AFT);
        p.turn(Switch::Scales, true);
        assert_eq!(p.at(Switch::Scales), MID);
        assert_eq!(p.view(0, 0.0, &Ded::default(), &[]).test, None);
        p.turn(Switch::Test, true);
        assert_eq!(p.view(0, 0.0, &Ded::default(), &[]).test, Some(0));
        p.turn(Switch::Test, true);
        assert_eq!((p.at(Switch::Test), p.picture), (FWD, 1));
        p.tick(1.0);
        assert_eq!((p.at(Switch::Test), p.picture), (MID, 1));
        p.turn(Switch::Test, false);
        assert_eq!(p.at(Switch::Test), AFT);
    }

    /// The reticle, the DED's lines and the faults by their switches; the brightness.
    #[test]
    fn views() {
        let mut p = HudPanel::default();
        let mut ded = Ded::default();
        ded.put(1, 2, "STPT^ 4");
        let v = p.view(40, 310.4, &ded, &["SEC"]);
        assert_eq!((v.reticle, v.ground_knots, v.lines.len()), (None, 310, 0));
        p.turn(Switch::Ded, true);
        p.turn(Switch::Depr, true);
        let v = p.view(40, 0.0, &ded, &["SEC"]);
        assert_eq!((v.reticle, v.lines), (Some(40), vec!["SEC".to_string()]));
        p.turn(Switch::Ded, true);
        p.turn(Switch::Depr, true);
        assert!(p.standby());
        assert_eq!(p.view(0, 0.0, &ded, &[]).lines[1].trim(), "STPT  4");
        assert_eq!(p.brightness(0.0), 1.0);
        p.turn(Switch::Brightness, false);
        assert!(p.brightness(0.0) < 0.5 && p.brightness(1.0) == 1.0);
        p.turn(Switch::Brightness, false);
        assert!(p.brightness(1.0) < 0.5);
    }
}
