//! The F-16's avionics power: the AVIONICS POWER panel (MMC, ST STA, MFD, UFC, MAP, GPS and DL
//! switches, the MIDS LVT and INS knobs) and the SNSR PWR panel (the hardpoints, the fire
//! control radar, the radar altimeter), both on the right console (aft, and ahead of the
//! stick), and the helmet's symbology knob. A system switched on runs its built-in test first
//! (`BIT_*`).
//!
//! What the rest of the game may do under it is `Gates` (all open in every other aircraft).

use bevy::prelude::*;

/// The INS knob's positions, anticlockwise to clockwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InsKnob {
    #[default]
    Off,
    StorHdg,
    Norm,
    Nav,
    Cal,
    InfltAlign,
    Att,
}

impl InsKnob {
    pub const ALL: [InsKnob; 7] = [
        InsKnob::Off,
        InsKnob::StorHdg,
        InsKnob::Norm,
        InsKnob::Nav,
        InsKnob::Cal,
        InsKnob::InfltAlign,
        InsKnob::Att,
    ];

    pub fn index(self) -> u8 {
        InsKnob::ALL.iter().position(|&k| k == self).unwrap_or(0) as u8
    }

    pub fn name(self) -> &'static str {
        match self {
            InsKnob::Off => "OFF",
            InsKnob::StorHdg => "STOR HDG",
            InsKnob::Norm => "NORM",
            InsKnob::Nav => "NAV",
            InsKnob::Cal => "CAL",
            InsKnob::InfltAlign => "INFLT ALIGN",
            InsKnob::Att => "ATT",
        }
    }

    /// A click further round (clockwise) or back, stopping at the ends.
    pub fn turned(self, cw: bool) -> Self {
        let i = self.index() as usize;
        let j = if cw { (i + 1).min(6) } else { i.saturating_sub(1) };
        InsKnob::ALL[j]
    }
}

/// Seconds of built-in test after switching on: the up-front controls' display, the MFDs, the
/// mission computer, the radar altimeter, the fire control radar, the GPS receiver finding
/// itself.
pub const BIT_UFC: f32 = 3.0;
pub const BIT_MFD: f32 = 4.0;
pub const BIT_MMC: f32 = 6.0;
pub const BIT_RDR_ALT: f32 = 5.0;
pub const BIT_FCR: f32 = 60.0;
pub const BIT_GPS: f32 = 60.0;

/// The switches and knobs, and when each system went on (seconds of `t`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Power {
    pub mmc: bool,
    pub st_sta: bool,
    pub mfd: bool,
    pub ufc: bool,
    pub map: bool,
    pub gps: bool,
    pub dl: bool,
    /// MIDS LVT: 0 ZERO, 1 OFF, 2 ON.
    pub mids: u8,
    pub ins: InsKnob,
    pub hdpt_l: bool,
    pub hdpt_r: bool,
    pub fcr: bool,
    /// RDR ALT: 0 OFF, 1 STBY, 2 ON.
    pub rdr_alt: u8,
    /// The helmet's symbology intensity knob: 0 off, 1-5.
    pub hmcs: u8,
    /// Seconds since the flight began, and when each system with a test went on.
    pub t: f32,
    /// The generators (or the EPU) feed the avionics (`super::start`), and since when.
    pub ac: bool,
    pub ac_on: f32,
    pub mmc_on: f32,
    pub mfd_on: f32,
    pub ufc_on: f32,
    pub fcr_on: f32,
    pub rdr_alt_on: f32,
    pub gps_on: f32,
}

/// Long since: a system on at the start has finished its test.
const LONG_AGO: f32 = -1.0e6;

impl Default for Power {
    fn default() -> Self {
        Self::warm()
    }
}

impl Power {
    /// The jet as the ground crew hands it over running: everything on and tested, the INS
    /// aligned in NAV.
    pub fn warm() -> Self {
        Self {
            mmc: true,
            st_sta: true,
            mfd: true,
            ufc: true,
            map: false,
            gps: true,
            dl: false,
            mids: 2,
            ins: InsKnob::Nav,
            hdpt_l: false,
            hdpt_r: true,
            fcr: true,
            rdr_alt: 2,
            hmcs: 4,
            t: 0.0,
            ac: true,
            ac_on: LONG_AGO,
            mmc_on: LONG_AGO,
            mfd_on: LONG_AGO,
            ufc_on: LONG_AGO,
            fcr_on: LONG_AGO,
            rdr_alt_on: LONG_AGO,
            gps_on: LONG_AGO,
        }
    }

    /// The jet on the apron with its avionics off (the cold start).
    pub fn cold() -> Self {
        Self {
            mmc: false,
            st_sta: false,
            mfd: false,
            ufc: false,
            map: false,
            gps: false,
            dl: false,
            mids: 1,
            ins: InsKnob::Off,
            hdpt_l: false,
            hdpt_r: false,
            fcr: false,
            rdr_alt: 0,
            hmcs: 0,
            ..Self::warm()
        }
    }

    fn since(&self, on: bool, at: f32, bit: f32) -> bool {
        on && self.ac && self.t - at.max(self.ac_on) >= bit
    }

    /// The generators on line or gone: what is switched on starts again with its test.
    pub fn feed(&mut self, ac: bool) {
        if ac && !self.ac {
            self.ac_on = self.t;
        }
        self.ac = ac;
    }

    /// The up-front controls work (the DED shows, the keys answer).
    pub fn ufc_ready(&self) -> bool {
        self.since(self.ufc, self.ufc_on, BIT_UFC)
    }

    /// The UFC is in its test (the DED shows it).
    pub fn ufc_bit(&self) -> bool {
        self.ufc && self.ac && !self.ufc_ready()
    }

    pub fn mfds_ready(&self) -> bool {
        self.since(self.mfd, self.mfd_on, BIT_MFD)
    }

    pub fn mfd_bit(&self) -> bool {
        self.mfd && self.ac && !self.mfds_ready()
    }

    /// The mission computer: the HUD's symbology, the weapons, the sensors' pictures.
    pub fn mmc_ready(&self) -> bool {
        self.since(self.mmc, self.mmc_on, BIT_MMC)
    }

    /// Stores may go: the mission computer and the stations powered.
    pub fn release(&self) -> bool {
        self.mmc_ready() && self.st_sta
    }

    /// The radar may transmit (its test done).
    pub fn radar_ready(&self) -> bool {
        self.mmc_ready() && self.since(self.fcr, self.fcr_on, BIT_FCR)
    }

    /// The radar altitude is measured.
    pub fn radalt(&self) -> bool {
        self.since(self.rdr_alt == 2, self.rdr_alt_on, BIT_RDR_ALT)
    }

    /// The targeting pod on the right chin hardpoint is powered.
    pub fn tgp(&self) -> bool {
        self.mmc_ready() && self.hdpt_r
    }

    /// The datalink (MIDS) is up.
    pub fn datalink(&self) -> bool {
        self.mmc_ready() && self.mids == 2
    }

    /// The GPS receiver has its position.
    pub fn gps_ready(&self) -> bool {
        self.since(self.gps, self.gps_on, BIT_GPS)
    }

    /// The helmet display's intensity (0 off .. 1).
    pub fn hmcs_intensity(&self) -> f32 {
        if self.mmc_ready() { self.hmcs as f32 / 5.0 } else { 0.0 }
    }

    /// Switches a system, noting when it went on.
    pub fn toggle(&mut self, which: Switch) {
        let t = self.t;
        let flip = |on: &mut bool, at: &mut f32| {
            *on = !*on;
            if *on {
                *at = t;
            }
        };
        match which {
            Switch::Mmc => flip(&mut self.mmc, &mut self.mmc_on),
            Switch::StSta => self.st_sta = !self.st_sta,
            Switch::Mfd => flip(&mut self.mfd, &mut self.mfd_on),
            Switch::Ufc => flip(&mut self.ufc, &mut self.ufc_on),
            Switch::Map => self.map = !self.map,
            Switch::Gps => flip(&mut self.gps, &mut self.gps_on),
            Switch::Dl => self.dl = !self.dl,
            Switch::HdptL => self.hdpt_l = !self.hdpt_l,
            Switch::HdptR => self.hdpt_r = !self.hdpt_r,
            Switch::Fcr => flip(&mut self.fcr, &mut self.fcr_on),
            Switch::RdrAlt => {
                self.rdr_alt = (self.rdr_alt + 1) % 3;
                if self.rdr_alt == 2 {
                    self.rdr_alt_on = t;
                }
            }
        }
    }
}

/// A power switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    Mmc,
    StSta,
    Mfd,
    Ufc,
    Map,
    Gps,
    Dl,
    HdptL,
    HdptR,
    Fcr,
    RdrAlt,
}

/// What the rest of the game may do, as the F-16's power has it (all open in other
/// aircraft): release stores, transmit the radar, measure the radar altitude, use the
/// targeting pod, the datalink.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Gates {
    pub release: bool,
    pub radar: bool,
    pub radalt: bool,
    pub tgp: bool,
    pub datalink: bool,
}

impl Default for Gates {
    fn default() -> Self {
        Self { release: true, radar: true, radalt: true, tgp: true, datalink: true }
    }
}

impl Gates {
    pub fn of(p: &Power) -> Self {
        Self {
            release: p.release(),
            radar: p.radar_ready(),
            radalt: p.radalt(),
            tgp: p.tgp(),
            datalink: p.datalink(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cold, nothing works; switched on, each system after its test.
    #[test]
    fn systems_come_up_after_their_tests() {
        let mut p = Power::cold();
        assert!(!p.ufc_ready() && !p.release() && !p.radalt());
        assert_eq!(
            Gates::of(&p),
            Gates { release: false, radar: false, radalt: false, tgp: false, datalink: false }
        );
        p.t = 10.0;
        for s in
            [Switch::Mmc, Switch::StSta, Switch::Ufc, Switch::Fcr, Switch::RdrAlt, Switch::RdrAlt]
        {
            p.toggle(s);
        }
        assert_eq!(p.rdr_alt, 2);
        assert!(p.ufc_bit());
        p.t = 13.0;
        assert!(p.ufc_ready() && !p.release());
        p.t = 16.5;
        assert!(p.release() && p.radalt() && !p.radar_ready());
        p.t = 70.5;
        assert!(p.radar_ready());
        // Off again.
        p.toggle(Switch::Mmc);
        assert!(!p.release() && !p.radar_ready());
        // The generators lost and back: the tests run again.
        p.feed(false);
        assert!(!p.ufc_ready() && !p.ufc_bit() && !p.radalt());
        p.feed(true);
        assert!(p.ufc_bit());
        p.t += BIT_UFC;
        assert!(p.ufc_ready());
        // The warm jet: all ready at once.
        let w = Power::warm();
        assert_eq!(Gates::of(&w), Gates::default());
        assert_eq!(InsKnob::Nav.turned(true), InsKnob::Cal);
        assert_eq!(InsKnob::Att.turned(true), InsKnob::Att);
        assert_eq!(InsKnob::Off.turned(false), InsKnob::Off);
    }
}
