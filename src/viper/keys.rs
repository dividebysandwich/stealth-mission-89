//! The F-16's integrated control panel's controls (`Key`): the override buttons across its
//! top, the keypad with its priority functions, RCL and ENTR, the data control switch (the
//! "dobber": RTN, SEQ, up, down) and the increment/decrement rocker.

use crate::cockpit3d::PanelKey;
use serde::{Deserialize, Serialize};

/// An ICP control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Key {
    /// The override buttons: the radios' pages, the IFF's, the LIST of pages and the master
    /// modes.
    Com1,
    Com2,
    Iff,
    List,
    AA,
    AG,
    /// The keypad's figures (1-9 also call the priority pages from the CNI page, 0 is M-SEL).
    Digit(u8),
    /// Recall: the scratchpad's last character off, then all of it.
    Rcl,
    /// Enter the scratchpad into the selected field.
    Entr,
    /// The FLIR's polarity (WX).
    Wx,
    /// The data control switch: up and down the page's fields, back to the CNI page (RTN), the
    /// page's next sub-page (SEQ).
    DcsUp,
    DcsDn,
    DcsRtn,
    DcsSeq,
    /// The increment/decrement rocker: steps the value marked with an up/down arrow.
    IncUp,
    IncDn,
    /// The thumbwheels, rolled up (true) or down: the HUD's symbology intensity (fully down:
    /// off), its raster's brightness and contrast, the standby reticle's depression.
    Sym(bool),
    Brt(bool),
    Cont(bool),
    RetDepr(bool),
    /// The drift cut-out switch: the flight path marker held in the HUD's middle across
    /// (DRIFT C/O) or free (NORM); pushed down it resets the HUD's warnings (WARN RESET).
    DriftCo,
    WarnReset,
    /// The FLIR's increment/decrement rocker and its GAIN/LVL/AUTO switch.
    FlirUp,
    FlirDn,
    FlirGla,
    /// The countermeasures panel's PRGM knob turned clockwise (true) or back: the program the
    /// CMS switch runs (1-4).
    CmdsPrgm(bool),
    /// The AVIONICS POWER panel's toggle switches and knobs (the knobs turned clockwise, or
    /// back: a right click on the knob), the SNSR PWR panel's switches, the helmet's symbology
    /// knob.
    Mmc,
    StSta,
    Mfd,
    Ufc,
    Map,
    Gps,
    Dl,
    Mids(bool),
    Ins(bool),
    HdptL,
    HdptR,
    Fcr,
    RdrAlt,
    HmcsInt(bool),
    /// The HUD control panel's switches (`hud_panel`), a step forward (true: from the forward
    /// position round to the aft one) or aft: the scales, the flight path marker, the DED's data,
    /// the depressible reticle, the velocity, the altitude, the brightness, the test.
    HudScales(bool),
    HudFpm(bool),
    HudDed(bool),
    HudDepr(bool),
    HudVel(bool),
    HudAlt(bool),
    HudBrt(bool),
    HudTest(bool),
    /// The ELEC panel's MAIN PWR switch a step forward (true) or aft, its CAUTION RESET button.
    MainPwr(bool),
    CautionReset,
    /// The ENG & JET START panel: the JFS switch a step aft (true: to START 2) or forward, the
    /// ENG CONT switch and its guard, the AB RESET switch held forward or aft, MAX POWER.
    Jfs(bool),
    EngCont,
    EngContGuard,
    AbReset(bool),
    MaxPower,
    /// The throttle's cut-off release: between OFF and idle.
    CutOff,
}

/// Presses an F-16 ICP control (scripts: `press=Viper(Digit(4))`, `press=Viper(Entr)`).
#[derive(bevy::prelude::Message, Debug, Clone, Copy)]
pub struct PressKey(pub Key);

impl Key {
    /// A key by its name as written (`Entr`, `Digit(3)`).
    pub fn parse(s: &str) -> Option<Key> {
        let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        Key::ALL.into_iter().find(|k| format!("{k:?}") == s)
    }

    /// Every key: the override buttons, the keypad row by row (RCL and ENTR at the ends of
    /// the first two rows), the switches.
    pub const ALL: [Key; 84] = [
        Key::Com1,
        Key::Com2,
        Key::Iff,
        Key::List,
        Key::AA,
        Key::AG,
        Key::Digit(1),
        Key::Digit(2),
        Key::Digit(3),
        Key::Rcl,
        Key::Digit(4),
        Key::Digit(5),
        Key::Digit(6),
        Key::Entr,
        Key::Digit(7),
        Key::Digit(8),
        Key::Digit(9),
        Key::Digit(0),
        Key::Wx,
        Key::DcsUp,
        Key::DcsDn,
        Key::DcsRtn,
        Key::DcsSeq,
        Key::IncUp,
        Key::IncDn,
        Key::Sym(true),
        Key::Sym(false),
        Key::Brt(true),
        Key::Brt(false),
        Key::Cont(true),
        Key::Cont(false),
        Key::RetDepr(true),
        Key::RetDepr(false),
        Key::DriftCo,
        Key::WarnReset,
        Key::FlirUp,
        Key::FlirDn,
        Key::FlirGla,
        Key::CmdsPrgm(true),
        Key::CmdsPrgm(false),
        Key::Mmc,
        Key::StSta,
        Key::Mfd,
        Key::Ufc,
        Key::Map,
        Key::Gps,
        Key::Dl,
        Key::Mids(true),
        Key::Mids(false),
        Key::Ins(true),
        Key::Ins(false),
        Key::HdptL,
        Key::HdptR,
        Key::Fcr,
        Key::RdrAlt,
        Key::HmcsInt(true),
        Key::HmcsInt(false),
        Key::HudScales(true),
        Key::HudScales(false),
        Key::HudFpm(true),
        Key::HudFpm(false),
        Key::HudDed(true),
        Key::HudDed(false),
        Key::HudDepr(true),
        Key::HudDepr(false),
        Key::HudVel(true),
        Key::HudVel(false),
        Key::HudAlt(true),
        Key::HudAlt(false),
        Key::HudBrt(true),
        Key::HudBrt(false),
        Key::HudTest(true),
        Key::HudTest(false),
        Key::MainPwr(true),
        Key::MainPwr(false),
        Key::CautionReset,
        Key::Jfs(true),
        Key::Jfs(false),
        Key::EngCont,
        Key::EngContGuard,
        Key::AbReset(true),
        Key::AbReset(false),
        Key::MaxPower,
        Key::CutOff,
    ];

    /// Its name as a binding's ("ICP 4 STPT", "ICP DCS UP", "PWR MMC", "INS KNOB CW").
    pub fn binding_name(self) -> String {
        let legend = || crate::cockpit3d::PanelKey::label(self).replace('\n', " ");
        let wheel = |name: &str, up: bool| format!("ICP {name} {}", if up { "UP" } else { "DOWN" });
        let turn = |cw: bool| if cw { "CW" } else { "CCW" };
        match self {
            Key::DcsUp => "ICP DCS UP".into(),
            Key::DcsDn => "ICP DCS DOWN".into(),
            Key::DcsRtn => "ICP DCS RTN".into(),
            Key::DcsSeq => "ICP DCS SEQ".into(),
            Key::IncUp => "ICP INC".into(),
            Key::IncDn => "ICP DEC".into(),
            Key::FlirUp => "ICP FLIR UP".into(),
            Key::FlirDn => "ICP FLIR DOWN".into(),
            Key::Sym(up) => wheel("SYM", up),
            Key::Brt(up) => wheel("BRT", up),
            Key::Cont(up) => wheel("CONT", up),
            Key::RetDepr(up) => wheel("RET DEPR", up),
            Key::Ins(cw) => format!("PWR INS KNOB {}", turn(cw)),
            Key::Mids(cw) => format!("PWR MIDS KNOB {}", turn(cw)),
            Key::HmcsInt(cw) => format!("HMCS KNOB {}", turn(cw)),
            Key::CmdsPrgm(cw) => format!("CMDS PRGM {}", turn(cw)),
            Key::MainPwr(fwd) => format!("ELEC MAIN PWR {}", if fwd { "UP" } else { "DOWN" }),
            Key::CautionReset => "ELEC CAUTION RESET".into(),
            Key::Jfs(true) => "JFS START 2".into(),
            Key::Jfs(false) => "JFS START 1".into(),
            Key::EngCont => "ENG CONT PRI/SEC".into(),
            Key::EngContGuard => "ENG CONT GUARD".into(),
            Key::AbReset(true) => "AB RESET".into(),
            Key::AbReset(false) => "ENG DATA".into(),
            Key::MaxPower => "MAX POWER".into(),
            Key::CutOff => "THROTTLE OFF/IDLE".into(),
            _ if self.hud_switch().is_some() => {
                let forward = self.hud_switch().is_some_and(|(_, forward)| forward);
                format!("{} {}", legend(), if forward { "FWD" } else { "AFT" })
            }
            _ if self.switch().is_some() => format!("PWR {}", legend()),
            _ => format!("ICP {}", legend()),
        }
    }

    /// The power switch it is.
    pub fn switch(self) -> Option<super::power::Switch> {
        use super::power::Switch as S;
        Some(match self {
            Key::Mmc => S::Mmc,
            Key::StSta => S::StSta,
            Key::Mfd => S::Mfd,
            Key::Ufc => S::Ufc,
            Key::Map => S::Map,
            Key::Gps => S::Gps,
            Key::Dl => S::Dl,
            Key::HdptL => S::HdptL,
            Key::HdptR => S::HdptR,
            Key::Fcr => S::Fcr,
            Key::RdrAlt => S::RdrAlt,
            _ => return None,
        })
    }

    /// The HUD control panel's switch it moves, and whether forward.
    pub fn hud_switch(self) -> Option<(super::hud_panel::Switch, bool)> {
        use super::hud_panel::Switch as S;
        Some(match self {
            Key::HudScales(f) => (S::Scales, f),
            Key::HudFpm(f) => (S::Fpm, f),
            Key::HudDed(f) => (S::Ded, f),
            Key::HudDepr(f) => (S::Depr, f),
            Key::HudVel(f) => (S::Velocity, f),
            Key::HudAlt(f) => (S::Altitude, f),
            Key::HudBrt(f) => (S::Brightness, f),
            Key::HudTest(f) => (S::Test, f),
            _ => return None,
        })
    }

    /// The control turning this knob back (anticlockwise), or moving this switch of three
    /// positions the other way: a right click on it, or a VR thumbstick pushed left while the
    /// fingertip touches it.
    pub fn back(self) -> Option<Key> {
        match self {
            Key::Ins(true) => Some(Key::Ins(false)),
            Key::Mids(true) => Some(Key::Mids(false)),
            Key::HmcsInt(true) => Some(Key::HmcsInt(false)),
            Key::CmdsPrgm(true) => Some(Key::CmdsPrgm(false)),
            Key::MainPwr(true) => Some(Key::MainPwr(false)),
            Key::Jfs(true) => Some(Key::Jfs(false)),
            Key::AbReset(true) => Some(Key::AbReset(false)),
            Key::HudScales(true) => Some(Key::HudScales(false)),
            Key::HudFpm(true) => Some(Key::HudFpm(false)),
            Key::HudDed(true) => Some(Key::HudDed(false)),
            Key::HudDepr(true) => Some(Key::HudDepr(false)),
            Key::HudVel(true) => Some(Key::HudVel(false)),
            Key::HudAlt(true) => Some(Key::HudAlt(false)),
            Key::HudBrt(true) => Some(Key::HudBrt(false)),
            Key::HudTest(true) => Some(Key::HudTest(false)),
            _ => None,
        }
    }

    /// A knob's turn from its first position to its last, and its middle position's angle
    /// (rad clockwise from up), where they are not the cockpit's usual (the AVIONICS POWER
    /// panel's knobs, as engraved round them: `plates`).
    pub fn sweep(self) -> Option<f32> {
        match self {
            Key::Ins(true) => Some(super::plates::INS.sweep()),
            Key::Mids(true) => Some(super::plates::MIDS.sweep()),
            _ => None,
        }
    }

    pub fn mount(self) -> Option<f32> {
        match self {
            Key::Ins(true) => Some(super::plates::INS.mount),
            Key::Mids(true) => Some(super::plates::MIDS.mount),
            _ => None,
        }
    }

    /// It is on the ELEC or the ENG & JET START panel, or the throttle (not the ICP's).
    pub fn left_console(self) -> bool {
        matches!(
            self,
            Key::MainPwr(_)
                | Key::CautionReset
                | Key::Jfs(_)
                | Key::EngCont
                | Key::EngContGuard
                | Key::AbReset(_)
                | Key::MaxPower
                | Key::CutOff
        )
    }

    /// It is on the right console: the SNSR PWR, HUD and AVIONICS POWER panels, the HMCS knob.
    pub fn right_console(self) -> bool {
        self.switch().is_some()
            || self.hud_switch().is_some()
            || matches!(self, Key::Mids(_) | Key::Ins(_) | Key::HmcsInt(_))
    }

    /// It works with the up-front controls unpowered (the power panels, the thumbwheels, the
    /// switches round the ICP).
    pub fn unpowered(self) -> bool {
        !matches!(
            self,
            Key::Com1
                | Key::Com2
                | Key::Iff
                | Key::List
                | Key::AA
                | Key::AG
                | Key::Digit(_)
                | Key::Rcl
                | Key::Entr
                | Key::DcsUp
                | Key::DcsDn
                | Key::DcsRtn
                | Key::DcsSeq
                | Key::IncUp
                | Key::IncDn
        )
    }
}

impl PanelKey for Key {
    fn kind(self) -> &'static str {
        match self {
            // A thumbwheel's half: a place to press, no face of its own.
            Key::Sym(_) | Key::Brt(_) | Key::Cont(_) | Key::RetDepr(_) => "wheel",
            Key::DriftCo | Key::FlirGla => "switch",
            Key::CmdsPrgm(true) | Key::HmcsInt(true) => "knob",
            // The AVIONICS POWER panel's: their legends on its plate (`plates`), none of
            // their own.
            Key::Mids(true) | Key::Ins(true) => "pointer",
            Key::Mmc | Key::StSta | Key::Mfd | Key::Ufc | Key::Map | Key::Gps | Key::Dl => "toggle",
            // The SNSR PWR panel's tall steel levers, the HUD panel's: two with a square tip, a
            // tall one, small toggle switches.
            Key::HdptL | Key::HdptR | Key::Fcr | Key::RdrAlt | Key::HudDepr(true) => "bat",
            Key::HudScales(true) | Key::HudFpm(true) => "paddle",
            Key::HudDed(true)
            | Key::HudVel(true)
            | Key::HudAlt(true)
            | Key::HudBrt(true)
            | Key::HudTest(true) => "toggle",
            // The ELEC and ENG & JET START panels': a long lever with a flat tip, levers with a
            // ball, a guard over a toggle switch, a round push button; the cut-off release is
            // a place on the throttle.
            Key::MainPwr(true) => "lever",
            Key::Jfs(true) | Key::AbReset(true) | Key::MaxPower => "ball",
            Key::EngCont => "toggle",
            Key::EngContGuard => "guard",
            Key::CautionReset => "button",
            Key::CutOff => "wheel",
            _ => "cap",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Key::Com1 => "COM\n1",
            Key::Com2 => "COM\n2",
            Key::Iff => "IFF",
            Key::List => "LIST",
            Key::AA => "A-A",
            Key::AG => "A-G",
            Key::Digit(d) => [
                "0\nM-SEL", "1\nT-ILS", "2\nALOW", "3", "4\nSTPT", "5\nCRUS", "6\nTIME", "7\nMARK",
                "8\nFIX", "9\nA-CAL",
            ][d.min(9) as usize],
            Key::Rcl => "RCL",
            Key::Entr => "ENTR",
            Key::Wx => "WX",
            Key::DcsUp => "^",
            Key::DcsDn => "v",
            Key::DcsRtn => "RTN",
            Key::DcsSeq => "SEQ",
            Key::IncUp => "+",
            Key::IncDn => "-",
            Key::Sym(_) => "SYM",
            Key::Brt(_) => "BRT",
            Key::Cont(_) => "CONT",
            Key::RetDepr(_) => "RET DEPR",
            Key::DriftCo => "DRIFT C/O",
            Key::WarnReset => "WARN RESET",
            Key::FlirUp | Key::FlirDn => "FLIR",
            Key::FlirGla => "GAIN\nLVL\nAUTO",
            Key::CmdsPrgm(_) => "PRGM",
            Key::Mmc => "MMC",
            Key::StSta => "ST\nSTA",
            Key::Mfd => "MFD",
            Key::Ufc => "UFC",
            Key::Map => "MAP",
            Key::Gps => "GPS",
            Key::Dl => "DL",
            Key::Mids(_) => "MIDS\nLVT",
            Key::Ins(_) => "INS",
            Key::HdptL => "LEFT\nHDPT",
            Key::HdptR => "RIGHT\nHDPT",
            Key::Fcr => "FCR",
            Key::RdrAlt => "RDR\nALT",
            Key::HmcsInt(_) => "HMCS",
            Key::HudScales(_) => "HUD SCALES",
            Key::HudFpm(_) => "HUD ATT/FPM",
            Key::HudDed(_) => "HUD DED DATA",
            Key::HudDepr(_) => "HUD DEPR RET",
            Key::HudVel(_) => "HUD VELOCITY",
            Key::HudAlt(_) => "HUD ALTITUDE",
            Key::HudBrt(_) => "HUD BRIGHTNESS",
            Key::HudTest(_) => "HUD TEST",
            Key::MainPwr(_) => "MAIN PWR",
            Key::CautionReset => "CAUTION\nRESET",
            Key::Jfs(_) => "JET FUEL\nSTART",
            Key::EngCont => "ENG CONT",
            Key::EngContGuard => "ENG CONT\nGUARD",
            Key::AbReset(_) => "AB RESET\nENG DATA",
            Key::MaxPower => "MAX POWER",
            Key::CutOff => "THROTTLE\nOFF",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Key::Com1 | Key::Com2 => "tip-f16-icp-com",
            Key::Iff => "tip-f16-icp-iff",
            Key::List => "tip-f16-icp-list",
            Key::AA | Key::AG => "tip-f16-icp-master",
            Key::Digit(_) => "tip-f16-icp-digit",
            Key::Rcl => "tip-f16-icp-rcl",
            Key::Entr => "tip-f16-icp-entr",
            Key::Wx => "tip-f16-icp-wx",
            Key::DcsUp | Key::DcsDn | Key::DcsRtn | Key::DcsSeq => "tip-f16-icp-dcs",
            Key::IncUp | Key::IncDn => "tip-f16-icp-inc",
            Key::Sym(_) => "tip-f16-icp-sym",
            Key::Brt(_) | Key::Cont(_) => "tip-f16-icp-raster",
            Key::RetDepr(_) => "tip-f16-icp-ret",
            Key::DriftCo => "tip-f16-icp-drift",
            Key::WarnReset => "tip-f16-icp-warn",
            Key::FlirUp | Key::FlirDn | Key::FlirGla => "tip-f16-icp-flir",
            Key::CmdsPrgm(_) => "tip-f16-cmds-prgm",
            Key::Mmc => "tip-f16-pwr-mmc",
            Key::StSta => "tip-f16-pwr-ststa",
            Key::Mfd => "tip-f16-pwr-mfd",
            Key::Ufc => "tip-f16-pwr-ufc",
            Key::Map | Key::Dl => "tip-f16-pwr-unused",
            Key::Gps => "tip-f16-pwr-gps",
            Key::Mids(_) => "tip-f16-pwr-mids",
            Key::Ins(_) => "tip-f16-pwr-ins",
            Key::HdptL | Key::HdptR => "tip-f16-pwr-hdpt",
            Key::Fcr => "tip-f16-pwr-fcr",
            Key::RdrAlt => "tip-f16-pwr-rdralt",
            Key::HmcsInt(_) => "tip-f16-pwr-hmcs",
            Key::HudScales(_) => "tip-f16-hud-scales",
            Key::HudFpm(_) => "tip-f16-hud-fpm",
            Key::HudDed(_) => "tip-f16-hud-ded",
            Key::HudDepr(_) => "tip-f16-hud-depr",
            Key::HudVel(_) => "tip-f16-hud-vel",
            Key::HudAlt(_) => "tip-f16-hud-alt",
            Key::HudBrt(_) => "tip-f16-hud-brt",
            Key::HudTest(_) => "tip-f16-hud-test",
            Key::MainPwr(_) => "tip-f16-main-pwr",
            Key::CautionReset => "tip-f16-caution-reset",
            Key::Jfs(_) => "tip-f16-jfs",
            Key::EngCont => "tip-f16-eng-cont",
            Key::EngContGuard => "tip-f16-eng-cont-guard",
            Key::AbReset(_) | Key::MaxPower => "tip-f16-pwr-unused",
            Key::CutOff => "tip-f16-cut-off",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control has a binding name of its own, and its name as a bound target.
    #[test]
    fn binding_names_are_distinct() {
        let names: Vec<String> = Key::ALL.iter().map(|k| k.binding_name()).collect();
        for (i, n) in names.iter().enumerate() {
            assert!(!names[..i].contains(n), "{n} twice");
        }
        assert_eq!(Key::Digit(4).binding_name(), "ICP 4 STPT");
        assert_eq!(Key::Mmc.binding_name(), "PWR MMC");
        assert_eq!(Key::HudVel(false).binding_name(), "HUD VELOCITY AFT");
        assert_eq!(
            crate::hotas::target_name(crate::hotas::ButtonTarget::Viper(Key::DcsSeq)),
            "ICP DCS SEQ"
        );
    }
}
