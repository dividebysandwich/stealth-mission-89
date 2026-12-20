//! The F-16's integrated control panel's logic: which DED page shows, which of its fields is
//! selected (the asterisks either side of it), the scratchpad the keypad types into, and the
//! avionics settings the pages hold.
//!
//! - The override buttons (COM1, COM2, IFF, LIST) call their pages from anywhere; pressed
//!   again they return to the CNI page.
//! - On the CNI page the keypad's 1-9 call the priority pages (T-ILS, ALOW, STPT, CRUS, TIME,
//!   MARK, FIX, A-CAL); on the LIST page and its MISC page the keypad, RCL and ENTR call their
//!   pages; on any other page the keypad types into the selected field.
//! - ENTR enters the scratchpad into the field (a bad entry flashes until the next key); RCL
//!   takes the scratchpad's last character off, pressed again it clears all of it.
//! - 0 is also M-SEL: with the scratchpad empty it switches a mode field (and the fields whose
//!   values never start with a 0).
//! - The data control switch: up and down the fields, RTN back to the CNI page, SEQ the page's
//!   next sub-page. The increment/decrement rocker steps the value marked with an up/down
//!   arrow (mostly the steerpoint).
//!
//! What the ICP asks of the rest of the game (select a steerpoint, move one, take a markpoint)
//! goes out as `Request`s (`Icp::requests`), carried out by `super::apply_requests`.

use super::keys::Key;
use crate::cockpit3d::{PanelKeys, PanelOut};
use crate::input::Action;

/// A DED page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Page {
    /// Communication, navigation and identification: the radios, the steerpoint, the time.
    #[default]
    Cni,
    Com1,
    Com2,
    Iff,
    List,
    Misc,
    // The priority pages (keypad 1-9 from the CNI page).
    Tils,
    Alow,
    Stpt,
    Crus,
    Time,
    Mark,
    Fix,
    Acal,
    // The LIST pages.
    Dest,
    Bingo,
    Vip,
    Nav,
    Man,
    Ins,
    Dlnk,
    Cmds,
    Mode,
    Vrp,
    Intg,
    // The MISC pages.
    Corr,
    Magv,
    Ofp,
    Insm,
    Lasr,
    Gps,
    Drng,
    Bull,
    Hmcs,
    Hts,
    Harm,
}

impl Page {
    /// Every page (tests).
    #[cfg(test)]
    pub const ALL: [Page; 36] = [
        Page::Cni,
        Page::Com1,
        Page::Com2,
        Page::Iff,
        Page::List,
        Page::Misc,
        Page::Tils,
        Page::Alow,
        Page::Stpt,
        Page::Crus,
        Page::Time,
        Page::Mark,
        Page::Fix,
        Page::Acal,
        Page::Dest,
        Page::Bingo,
        Page::Vip,
        Page::Nav,
        Page::Man,
        Page::Ins,
        Page::Dlnk,
        Page::Cmds,
        Page::Mode,
        Page::Vrp,
        Page::Intg,
        Page::Corr,
        Page::Magv,
        Page::Ofp,
        Page::Insm,
        Page::Lasr,
        Page::Gps,
        Page::Drng,
        Page::Bull,
        Page::Hmcs,
        Page::Hts,
        Page::Harm,
    ];

    /// The priority page of keypad figure `d` (on the CNI page).
    fn priority(d: u8) -> Option<Page> {
        Some(match d {
            1 => Page::Tils,
            2 => Page::Alow,
            4 => Page::Stpt,
            5 => Page::Crus,
            6 => Page::Time,
            7 => Page::Mark,
            8 => Page::Fix,
            9 => Page::Acal,
            _ => return None,
        })
    }

    /// The LIST page's page of a key.
    fn list(key: Key) -> Option<Page> {
        Some(match key {
            Key::Digit(1) => Page::Dest,
            Key::Digit(2) => Page::Bingo,
            Key::Digit(3) => Page::Vip,
            Key::Digit(4) => Page::Nav,
            Key::Digit(5) => Page::Man,
            Key::Digit(6) => Page::Ins,
            Key::Digit(7) => Page::Cmds,
            Key::Digit(8) => Page::Mode,
            Key::Digit(9) => Page::Vrp,
            Key::Digit(0) => Page::Misc,
            Key::Rcl => Page::Intg,
            Key::Entr => Page::Dlnk,
            _ => return None,
        })
    }

    /// The MISC page's page of a key.
    fn misc(key: Key) -> Option<Page> {
        Some(match key {
            Key::Digit(1) => Page::Corr,
            Key::Digit(2) => Page::Magv,
            Key::Digit(3) => Page::Ofp,
            Key::Digit(4) => Page::Insm,
            Key::Digit(5) => Page::Lasr,
            Key::Digit(6) => Page::Gps,
            Key::Digit(7) => Page::Drng,
            Key::Digit(8) => Page::Bull,
            Key::Digit(0) => Page::Harm,
            Key::Rcl => Page::Hmcs,
            Key::Entr => Page::Hts,
            _ => return None,
        })
    }

    /// How many sub-pages SEQ steps through.
    pub fn subpages(self) -> u8 {
        match self {
            Page::Crus => 4,
            Page::Hmcs => 2,
            Page::Cmds => 3,
            Page::Dlnk => 3,
            Page::Vip | Page::Vrp => 2,
            _ => 1,
        }
    }
}

/// A selectable field of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    UhfFreq,
    UhfPreset,
    VhfFreq,
    VhfPreset,
    IffMaster,
    IffM1,
    IffM2,
    IffM3,
    TcnMode,
    Ils,
    CmdStrg,
    TcnChan,
    IlsFreq,
    TcnBand,
    IlsCrs,
    CaraAlow,
    MslFloor,
    TfAdv,
    StptNum,
    StptLat,
    StptLng,
    StptElev,
    StptTos,
    CrusTos,
    CrusHome,
    SysTime,
    Hack,
    DeltaTos,
    MarkMode,
    FixMode,
    AcalMode,
    DestNum,
    DestLat,
    DestLng,
    DestElev,
    DestTos,
    Bingo,
    VipNum,
    VipBrg,
    VipRng,
    VipElev,
    VrpNum,
    VrpBrg,
    VrpRng,
    VrpElev,
    ManWspan,
    ManRng,
    InsLat,
    InsLng,
    InsSalt,
    InsThdg,
    ModeSel,
    LasrTgp,
    LasrLst,
    LasrTime,
    BullNum,
    BullOn,
    HudBlnk,
    CkptBlnk,
    Declutter,
    RwrDsply,
    HmcsAlign,
    /// The CMDS BINGO page's: the counts the voice calls low at, feedback, request to
    /// counter, the bingo calls themselves.
    ChBingo,
    FlBingo,
    Fdbk,
    Reqctr,
    CmdsBingo,
    /// The CMDS CHAFF and FLARE pages': the shown program's burst quantity and interval,
    /// salvo quantity and interval.
    Bq,
    Bi,
    Sq,
    Si,
}

/// How a field takes keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    /// Figures into the scratchpad, ENTR enters them.
    Figures,
    /// Figures, and with the scratchpad empty 0 is M-SEL (values never starting with 0).
    FiguresMsel,
    /// M-SEL switches it; figures do nothing.
    Mode,
}

impl Field {
    fn entry(self) -> Entry {
        use Field::*;
        match self {
            IffMaster | TcnMode | Ils | CmdStrg | TcnBand | MarkMode | FixMode | AcalMode
            | ModeSel | BullOn | HudBlnk | CkptBlnk | Declutter | RwrDsply | HmcsAlign | Hack
            | Fdbk | Reqctr | CmdsBingo => Entry::Mode,
            UhfFreq | UhfPreset | VhfFreq | VhfPreset | StptNum | DestNum | TcnChan | IlsFreq
            | VipNum | VrpNum | BullNum => Entry::FiguresMsel,
            _ => Entry::Figures,
        }
    }

    /// The scratchpad's length at most.
    fn max_len(self) -> usize {
        use Field::*;
        match self {
            StptLat | DestLat | InsLat => 8,
            StptLng | DestLng | InsLng => 9,
            UhfFreq | VhfFreq | IlsFreq | SysTime | StptTos | DestTos | CrusTos | DeltaTos => 6,
            _ => 5,
        }
    }
}

/// The fields of a page's sub-page, top to bottom.
pub fn fields(page: Page, sub: u8) -> &'static [Field] {
    use Field::*;
    match (page, sub) {
        (Page::Com1, _) => &[UhfFreq, UhfPreset],
        (Page::Com2, _) => &[VhfFreq, VhfPreset],
        (Page::Iff, _) => &[IffMaster, IffM1, IffM2, IffM3],
        (Page::Tils, _) => &[TcnMode, Ils, CmdStrg, TcnChan, IlsFreq, TcnBand, IlsCrs],
        (Page::Alow, _) => &[CaraAlow, MslFloor, TfAdv],
        (Page::Stpt, _) => &[StptNum, StptLat, StptLng, StptElev, StptTos],
        (Page::Crus, 0) => &[CrusTos],
        (Page::Crus, 2) => &[CrusHome],
        (Page::Time, _) => &[SysTime, Hack, DeltaTos],
        (Page::Mark, _) => &[MarkMode],
        (Page::Fix, _) => &[FixMode],
        (Page::Acal, _) => &[AcalMode],
        (Page::Dest, _) => &[DestNum, DestLat, DestLng, DestElev, DestTos],
        (Page::Bingo, _) => &[Bingo],
        (Page::Vip, _) => &[VipNum, VipBrg, VipRng, VipElev],
        (Page::Vrp, _) => &[VrpNum, VrpBrg, VrpRng, VrpElev],
        (Page::Man, _) => &[ManWspan, ManRng],
        (Page::Ins, _) => &[InsLat, InsLng, InsSalt, InsThdg],
        (Page::Mode, _) => &[ModeSel],
        (Page::Lasr, _) => &[LasrTgp, LasrLst, LasrTime],
        (Page::Bull, _) => &[BullOn, BullNum],
        (Page::Hmcs, 0) => &[HudBlnk, CkptBlnk, Declutter, RwrDsply],
        (Page::Hmcs, _) => &[HmcsAlign],
        (Page::Cmds, 0) => &[ChBingo, FlBingo, Fdbk, Reqctr, CmdsBingo],
        (Page::Cmds, _) => &[Bq, Bi, Sq, Si],
        _ => &[],
    }
}

/// A radio's settings: its frequency (kHz), its presets and the one last selected.
#[derive(Debug, Clone, PartialEq)]
pub struct Radio {
    pub freq: u32,
    pub preset: u8,
    pub presets: [u32; 20],
    /// The frequency in use is the preset's (else a manual one).
    pub on_preset: bool,
    pub band: (u32, u32),
}

impl Radio {
    fn new(presets: [u32; 20], band: (u32, u32)) -> Self {
        Self { freq: presets[0], preset: 1, presets, on_preset: true, band }
    }

    /// A frequency typed as figures (`30500` 305.00 MHz, `2512` 251.20 MHz): kHz, if in band
    /// on a 5 kHz step.
    fn parse(&self, s: &str) -> Option<u32> {
        if !(3..=6).contains(&s.len()) {
            return None;
        }
        let khz = s.parse::<u32>().ok()? * 10u32.pow(6 - s.len() as u32);
        (khz >= self.band.0 && khz <= self.band.1 && khz % 5 == 0).then_some(khz)
    }

    fn step_preset(&mut self, up: bool) {
        self.preset = if up { self.preset % 20 + 1 } else { (self.preset + 18) % 20 + 1 };
        self.freq = self.presets[self.preset as usize - 1];
        self.on_preset = true;
    }
}

/// `305000` kHz as `305.00`.
pub fn mhz(khz: u32) -> String {
    format!("{}.{:02}", khz / 1000, khz % 1000 / 10)
}

/// The TACAN's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TacanMode {
    #[default]
    Rec,
    Tr,
    AaRec,
    AaTr,
}

impl TacanMode {
    pub fn name(self) -> &'static str {
        match self {
            TacanMode::Rec => "REC",
            TacanMode::Tr => "T/R",
            TacanMode::AaRec => "A/A REC",
            TacanMode::AaTr => "A/A TR",
        }
    }

    fn next(self) -> Self {
        match self {
            TacanMode::Rec => TacanMode::Tr,
            TacanMode::Tr => TacanMode::AaRec,
            TacanMode::AaRec => TacanMode::AaTr,
            TacanMode::AaTr => TacanMode::Rec,
        }
    }
}

/// How a markpoint or a navigation fix is taken: over the aircraft, through the HUD, from the
/// targeting pod's or the radar's point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sensor {
    #[default]
    Ofly,
    Hud,
    Tgp,
    Fcr,
}

impl Sensor {
    pub fn name(self) -> &'static str {
        match self {
            Sensor::Ofly => "OFLY",
            Sensor::Hud => "HUD",
            Sensor::Tgp => "TGP",
            Sensor::Fcr => "FCR",
        }
    }

    fn next(self) -> Self {
        match self {
            Sensor::Ofly => Sensor::Hud,
            Sensor::Hud => Sensor::Tgp,
            Sensor::Tgp => Sensor::Fcr,
            Sensor::Fcr => Sensor::Ofly,
        }
    }
}

/// The CRUS page's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cruise {
    #[default]
    Tos,
    Rng,
    Home,
    Edr,
}

impl Cruise {
    /// The CRUS page's sub-page's mode.
    pub fn of_sub(sub: u8) -> Self {
        [Cruise::Tos, Cruise::Rng, Cruise::Home, Cruise::Edr][sub.min(3) as usize]
    }
}

/// A markpoint (metres east and north of the theater's corner, as `hud::Waypoint` times
/// `world::WU`, and its elevation).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Markpoint {
    pub east: f64,
    pub north: f64,
    pub elev_ft: f32,
    pub sensor: Sensor,
}

/// The first markpoint's number (26-30, as steerpoints).
pub const FIRST_MARK: usize = 26;
pub const MARKS: usize = 5;

/// What the ICP asks of the game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Request {
    /// Make steerpoint `n` (1-based; a markpoint's 26-30) the one flown to.
    SelectSteer(usize),
    /// Move steerpoint `n` (1-based): its latitude or longitude (degrees).
    MoveSteer { n: usize, lat: Option<f64>, lon: Option<f64> },
    /// Take a markpoint with the MARK page's sensor.
    Mark,
    /// Take a navigation fix with the FIX page's sensor, over steerpoint `n`.
    Fix(usize),
    /// Calibrate the altitude (the A-CAL page's way).
    Acal,
    /// Enter the INS page's latitude and longitude (degrees; None: the shown one confirmed).
    InsPosition { lat: Option<f64>, lon: Option<f64> },
    /// Set the system time (seconds of the day).
    SetTime(u32),
}

/// A steerpoint's own data the ICP keeps: its elevation (ft; None: the ground's) and the
/// time over it desired (seconds of the day).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SteerData {
    pub elev_ft: Option<f32>,
    pub tos: Option<u32>,
}

/// The ICP and DED: the page shown, the scratchpad, and the avionics settings the pages hold.
#[derive(bevy::prelude::Resource, Debug, Clone, PartialEq)]
pub struct Icp {
    pub page: Page,
    pub sub: u8,
    /// The selected field's index in `fields(page, sub)`.
    pub field: usize,
    pub scratch: String,
    /// The last entry was refused: the scratchpad flashes until the next key.
    pub error: bool,
    /// The last key was RCL.
    pub(super) last_rcl: bool,
    /// The CNI page shows the wind.
    pub cni_wind: bool,
    pub uhf: Radio,
    pub vhf: Radio,
    pub iff_on: bool,
    /// IFF codes (octal figures as written) and whether each mode replies.
    pub iff_codes: [u16; 3],
    pub iff_modes: [bool; 4],
    pub tacan_chan: u8,
    pub tacan_x: bool,
    pub tacan_mode: TacanMode,
    /// The ILS's frequency (kHz), course (deg) and command steering.
    pub ils_freq: u32,
    pub ils_crs: u16,
    pub cmd_strg: bool,
    /// The altitude advisories: the radar altitude's and the barometric floor (ft), the
    /// terrain following's.
    pub cara_ft: u32,
    pub msl_floor_ft: u32,
    pub tf_adv_ft: u32,
    /// The steerpoints sequence by themselves when reached (AUTO) or not (MAN).
    pub stpt_auto: bool,
    /// The steerpoint flown to (1-based; 0 none; a markpoint's 26-30), as the game has it.
    pub current: usize,
    /// The markpoint flown to (its slot), if one is.
    pub mark_steer: Option<usize>,
    pub steers: Vec<SteerData>,
    pub cruise: Cruise,
    /// The CRUS HOME steerpoint (1-based; None: the landing base).
    pub home: Option<usize>,
    /// The system time's offset from the mission clock (s), the hack clock and whether it
    /// runs, DELTA TOS (s).
    pub time_offset: f32,
    pub hack: f32,
    pub hack_running: bool,
    pub delta_tos: i32,
    pub mark_sensor: Sensor,
    pub marks: [Option<Markpoint>; MARKS],
    /// The next markpoint's slot, and the one the MARK page shows.
    pub next_mark: usize,
    pub shown_mark: usize,
    pub fix_sensor: Sensor,
    pub acal_gps: bool,
    /// The DEST, VIP and VRP pages' steerpoint (1-based).
    pub dest: usize,
    pub vip: usize,
    pub vrp: usize,
    pub vip_brg: f32,
    pub vip_rng_nm: f32,
    pub vip_elev_ft: f32,
    pub vrp_brg: f32,
    pub vrp_rng_nm: f32,
    pub vrp_elev_ft: f32,
    /// Bingo fuel (lbs; None: the aircraft's own).
    pub bingo: Option<f32>,
    /// The manual gunsight's wingspan (ft) and range (ft).
    pub man_wspan: u32,
    pub man_rng: u32,
    /// The MODE page's mode (A-G, else A-A).
    pub mode_ag: bool,
    pub laser_tgp: u16,
    pub laser_lst: u16,
    pub laser_time: u32,
    /// The bullseye's steerpoint (1-based; 0: the landing base) and whether the CNI page shows
    /// the aircraft from it.
    pub bull: usize,
    pub bull_on: bool,
    /// The helmet's display settings: blank over the HUD, over the cockpit, the declutter
    /// level (1-3), the RWR's threats on it.
    pub hud_blnk: bool,
    pub ckpt_blnk: bool,
    pub declutter: u8,
    /// The helmet display's alignment to the aircraft (`HmcsAlign`).
    pub hmcs: HmcsAlign,
    pub rwr_dsply: bool,
    /// The countermeasures' programs, the one the CMDS pages show (1-based), the one the PRGM
    /// knob picks (1-4), the counts called low, feedback, request to counter, the bingo calls.
    pub programs: [super::cmds::Program; super::cmds::PROGRAMS],
    pub cmds_shown: u8,
    pub cmds_prgm: u8,
    pub chaff_bingo: u32,
    pub flare_bingo: u32,
    pub cmds_fdbk: bool,
    pub cmds_reqctr: bool,
    pub cmds_bingo: bool,
    /// The HUD's symbology intensity (0 off .. 1), its raster's brightness and contrast (0..1),
    /// the standby reticle's depression (mils), the drift cut-out, WARN RESETs pressed, the
    /// FLIR's GAIN/LVL/AUTO switch (0..2).
    pub sym: f32,
    pub brt: f32,
    pub cont: f32,
    pub ret_depr: u16,
    pub drift_co: bool,
    pub warn_resets: u32,
    pub flir_gla: u8,
    /// The avionics' and the sensors' power (`super::power`).
    pub power: super::power::Power,
    /// The HUD control panel's switches.
    pub hud_panel: super::hud_panel::HudPanel,
    /// The electrical power and the engine's start (`super::start`).
    pub start: super::start::Start,
    /// The inertial navigation system (`super::ins`).
    pub ins: super::ins::Ins,
    /// The INS page's entries not yet entered (the INS's own fields show otherwise).
    pub ins_salt: Option<f32>,
    pub ins_thdg: Option<f32>,
    /// Asked of the game.
    pub requests: Vec<Request>,
}

impl Default for Icp {
    fn default() -> Self {
        Self {
            page: Page::Cni,
            sub: 0,
            field: 0,
            scratch: String::new(),
            error: false,
            last_rcl: false,
            cni_wind: false,
            uhf: Radio::new(
                [
                    305_000, 264_000, 265_000, 256_000, 254_000, 250_000, 270_000, 257_000,
                    255_000, 262_000, 259_000, 268_000, 269_000, 260_000, 263_000, 261_000,
                    267_000, 251_000, 253_000, 266_000,
                ],
                (225_000, 399_975),
            ),
            vhf: Radio::new(
                [
                    127_000, 135_000, 136_000, 127_500, 125_000, 121_000, 141_000, 128_000,
                    126_000, 133_000, 130_000, 129_000, 123_000, 131_000, 134_000, 138_000,
                    132_000, 124_000, 137_000, 139_000,
                ],
                (116_000, 151_975),
            ),
            iff_on: true,
            iff_codes: [5, 2201, 4000],
            iff_modes: [true, false, true, true],
            tacan_chan: 1,
            tacan_x: true,
            tacan_mode: TacanMode::Rec,
            ils_freq: 108_100,
            ils_crs: 0,
            cmd_strg: true,
            cara_ft: 300,
            msl_floor_ft: 0,
            tf_adv_ft: 400,
            stpt_auto: true,
            current: 0,
            mark_steer: None,
            steers: Vec::new(),
            cruise: Cruise::Tos,
            home: None,
            time_offset: 0.0,
            hack: 0.0,
            hack_running: false,
            delta_tos: 0,
            mark_sensor: Sensor::Ofly,
            marks: [None; MARKS],
            next_mark: 0,
            shown_mark: 0,
            fix_sensor: Sensor::Ofly,
            acal_gps: true,
            dest: 1,
            vip: 1,
            vrp: 1,
            vip_brg: 0.0,
            vip_rng_nm: 0.0,
            vip_elev_ft: 0.0,
            vrp_brg: 0.0,
            vrp_rng_nm: 0.0,
            vrp_elev_ft: 0.0,
            bingo: None,
            man_wspan: 35,
            man_rng: 2000,
            mode_ag: false,
            laser_tgp: 1688,
            laser_lst: 1688,
            laser_time: 16,
            bull: 0,
            bull_on: true,
            hud_blnk: true,
            ckpt_blnk: false,
            declutter: 1,
            hmcs: HmcsAlign::default(),
            rwr_dsply: false,
            programs: super::cmds::defaults(),
            cmds_shown: 1,
            cmds_prgm: 1,
            chaff_bingo: 10,
            flare_bingo: 10,
            cmds_fdbk: true,
            cmds_reqctr: true,
            cmds_bingo: true,
            sym: 1.0,
            brt: 0.5,
            cont: 0.5,
            ret_depr: 0,
            drift_co: false,
            warn_resets: 0,
            flir_gla: 1,
            power: super::power::Power::warm(),
            hud_panel: super::hud_panel::HudPanel::default(),
            start: super::start::Start::warm(),
            ins: super::ins::Ins::aligned(),
            ins_salt: None,
            ins_thdg: None,
            requests: Vec::new(),
        }
    }
}

/// The helmet display's alignment step (the DED's HMCS ALIGN page, 0 M-SEL to step on).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlignStage {
    #[default]
    Idle,
    /// The helmet's cross on the visor's middle: look at the HUD's cross and M-SEL.
    Coarse,
    /// The aircraft's boresight cross on the visor, moved with the cursor slew onto the HUD's.
    AzEl,
    /// Its vertical line turned with the cursor slew (left, right) onto the HUD's.
    Roll,
    Done,
}

/// The helmet display's misalignment to the aircraft (azimuth right, elevation up, roll right;
/// rad), the step under way, and a coarse alignment to take where the head looks.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HmcsAlign {
    pub error: bevy::math::Vec3,
    pub stage: AlignStage,
    pub capture: bool,
}

impl HmcsAlign {
    /// A helmet put on cold: some degrees off.
    pub fn unaligned() -> Self {
        let e = |deg: f32| deg.to_radians();
        Self { error: bevy::math::Vec3::new(e(1.8), e(-1.3), e(2.5)), ..Default::default() }
    }

    /// The rotation from the head's frame to the visor's: what the misalignment does to every
    /// symbol.
    pub fn rotation(&self) -> bevy::math::Quat {
        bevy::math::Quat::from_euler(
            bevy::math::EulerRot::YXZ,
            -self.error.x,
            self.error.y,
            -self.error.z,
        )
    }
}

/// The standby reticle's depression at most (mils).
pub const RET_DEPR_MAX: u16 = 260;

/// A thumbwheel's setting (0..1) a click up or down.
fn wheel(v: f32, up: bool) -> f32 {
    ((v + if up { 0.1 } else { -0.1 }) * 10.0).round().clamp(0.0, 10.0) / 10.0
}

/// `hh:mm:ss` of seconds of the day.
pub fn hms(t: f32) -> String {
    let (h, m, s) = crate::mfd::hms(t);
    format!("{h:02}:{m:02}:{s:02}")
}

/// A time typed as up to six figures, `hhmmss` right-aligned (`1234` 00:12:34): seconds.
fn parse_time(s: &str) -> Option<u32> {
    let v = s.parse::<u32>().ok()?;
    let (h, m, sec) = (v / 10_000, v / 100 % 100, v % 100);
    (h < 24 && m < 60 && sec < 60).then_some(h * 3600 + m * 60 + sec)
}

/// A latitude or longitude typed as its hemisphere's key (2 N, 8 S; 4 W, 6 E) and figures
/// (`dd mm mmm`, `ddd mm mmm`; missing figures 0): degrees.
fn parse_coord(s: &str, lat: bool) -> Option<f64> {
    let mut chars = s.chars();
    let sign = match (lat, chars.next()?) {
        (true, 'N') | (false, 'E') => 1.0,
        (true, 'S') | (false, 'W') => -1.0,
        _ => return None,
    };
    let digits: String = chars.collect();
    let width = if lat { 7 } else { 8 };
    if digits.is_empty() || digits.len() > width || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let padded = format!("{digits:0<width$}");
    let deg_len = width - 5;
    let deg: f64 = padded[..deg_len].parse().ok()?;
    let min: f64 = padded[deg_len..deg_len + 2].parse().ok()?;
    let thousandths: f64 = padded[deg_len + 2..].parse().ok()?;
    let min = min + thousandths / 1000.0;
    (min < 60.0 && deg <= if lat { 90.0 } else { 180.0 }).then_some(sign * (deg + min / 60.0))
}

/// Octal figures of at most `n` (`IFF` codes).
fn parse_octal(s: &str, n: usize) -> Option<u16> {
    (s.len() <= n && s.bytes().all(|b| (b'0'..=b'7').contains(&b))).then(|| s.parse().ok())?
}

/// A laser code: four figures, the first 1 or 2, the others 1-8.
fn parse_laser(s: &str) -> Option<u16> {
    let b = s.as_bytes();
    (b.len() == 4
        && (b'1'..=b'2').contains(&b[0])
        && b[1..].iter().all(|c| (b'1'..=b'8').contains(c)))
    .then(|| s.parse().ok())?
}

impl Icp {
    /// The selected field.
    pub fn selected(&self) -> Option<Field> {
        fields(self.page, self.sub).get(self.field).copied()
    }

    /// Shows a page (the INS page as an alignment starts).
    pub fn show(&mut self, page: Page) {
        if self.page != page {
            self.go(page);
        }
    }

    fn go(&mut self, page: Page) {
        // MARK in OFLY takes the markpoint as the page comes up (over the aircraft).
        if page == Page::Mark && self.page != Page::Mark && self.mark_sensor == Sensor::Ofly {
            self.requests.push(Request::Mark);
        }
        self.page = page;
        // The CRUS page comes back in its mode.
        self.sub = if page == Page::Crus { self.cruise as u8 } else { 0 };
        self.field = 0;
        self.scratch.clear();
        self.error = false;
    }

    /// The steerpoint data the ICP keeps for steerpoint `n` (1-based).
    pub fn steer(&self, n: usize) -> SteerData {
        n.checked_sub(1).and_then(|i| self.steers.get(i)).copied().unwrap_or_default()
    }

    fn steer_mut(&mut self, n: usize) -> Option<&mut SteerData> {
        let i = n.checked_sub(1)?;
        if i >= 99 {
            return None;
        }
        if self.steers.len() <= i {
            self.steers.resize(i + 1, SteerData::default());
        }
        self.steers.get_mut(i)
    }

    /// Stops or advances the hack clock by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.power.t += dt;
        self.hud_panel.tick(dt);
        if self.hack_running {
            self.hack = (self.hack + dt) % 86_400.0;
        }
    }

    /// M-SEL (0 with an empty scratchpad) on a mode field.
    fn mode_select(&mut self, f: Field) -> Option<PanelOut> {
        use Field::*;
        match f {
            IffMaster => self.iff_on = !self.iff_on,
            TcnMode => self.tacan_mode = self.tacan_mode.next(),
            Ils => return Some(PanelOut::Action(Action::Ils)),
            CmdStrg => self.cmd_strg = !self.cmd_strg,
            TcnBand => self.tacan_x = !self.tacan_x,
            StptNum => self.stpt_auto = !self.stpt_auto,
            Hack => {
                if self.hack_running {
                    self.hack_running = false;
                } else if self.hack > 0.0 {
                    self.hack = 0.0;
                } else {
                    self.hack_running = true;
                }
            }
            MarkMode => self.mark_sensor = self.mark_sensor.next(),
            FixMode => self.fix_sensor = self.fix_sensor.next(),
            AcalMode => self.acal_gps = !self.acal_gps,
            ModeSel => self.mode_ag = !self.mode_ag,
            BullOn => self.bull_on = !self.bull_on,
            HudBlnk => self.hud_blnk = !self.hud_blnk,
            CkptBlnk => self.ckpt_blnk = !self.ckpt_blnk,
            Declutter => self.declutter = self.declutter % 3 + 1,
            // The alignment's next step: start, take the coarse alignment (the helmet's
            // tracker reads where the head looks: `capture`), keep the fine azimuth and
            // elevation, keep the roll.
            HmcsAlign => {
                use AlignStage::*;
                self.hmcs.stage = match self.hmcs.stage {
                    Idle | Done => Coarse,
                    Coarse => {
                        self.hmcs.capture = true;
                        AzEl
                    }
                    AzEl => Roll,
                    Roll => Done,
                };
            }
            RwrDsply => self.rwr_dsply = !self.rwr_dsply,
            Fdbk => self.cmds_fdbk = !self.cmds_fdbk,
            Reqctr => self.cmds_reqctr = !self.cmds_reqctr,
            CmdsBingo => self.cmds_bingo = !self.cmds_bingo,
            UhfPreset | UhfFreq => {
                self.uhf.on_preset = true;
                self.uhf.freq = self.uhf.presets[self.uhf.preset as usize - 1];
            }
            VhfPreset | VhfFreq => {
                self.vhf.on_preset = true;
                self.vhf.freq = self.vhf.presets[self.vhf.preset as usize - 1];
            }
            _ => {}
        }
        None
    }

    /// ENTR with the scratchpad empty: confirms the field's value or acts.
    fn confirm(&mut self, f: Field) -> Option<PanelOut> {
        use Field::*;
        match f {
            MarkMode => self.requests.push(Request::Mark),
            FixMode => self.requests.push(Request::Fix(self.current)),
            AcalMode => self.requests.push(Request::Acal),
            InsLat | InsLng => self.requests.push(Request::InsPosition { lat: None, lon: None }),
            ModeSel => return Some(PanelOut::HudMode(if self.mode_ag { 2 } else { 1 })),
            _ => {}
        }
        None
    }

    /// Enters the scratchpad `s` into field `f`: whether it was good.
    fn enter(&mut self, f: Field, s: &str) -> Result<Option<PanelOut>, ()> {
        use Field::*;
        let num = || s.parse::<u32>().map_err(|_| ());
        let in_range =
            |v: u32, lo: u32, hi: u32| if (lo..=hi).contains(&v) { Ok(v) } else { Err(()) };
        match f {
            UhfFreq | UhfPreset | VhfFreq | VhfPreset => {
                let radio =
                    if matches!(f, UhfFreq | UhfPreset) { &mut self.uhf } else { &mut self.vhf };
                if s.len() <= 2 {
                    // A preset's number.
                    let n = in_range(num()?, 1, 20)? as u8;
                    radio.preset = n;
                    radio.freq = radio.presets[n as usize - 1];
                    radio.on_preset = true;
                } else {
                    let khz = radio.parse(s).ok_or(())?;
                    if matches!(f, UhfPreset | VhfPreset) {
                        // The preset's frequency.
                        radio.presets[radio.preset as usize - 1] = khz;
                        if radio.on_preset {
                            radio.freq = khz;
                        }
                    } else {
                        radio.freq = khz;
                        radio.on_preset = false;
                    }
                }
            }
            IffM1 => self.iff_codes[0] = parse_octal(s, 2).ok_or(())?,
            IffM2 => self.iff_codes[1] = parse_octal(s, 4).ok_or(())?,
            IffM3 => self.iff_codes[2] = parse_octal(s, 4).ok_or(())?,
            TcnChan => self.tacan_chan = in_range(num()?, 1, 126)? as u8,
            IlsFreq => {
                let khz = num()? * 10u32.pow(6u32.saturating_sub(s.len() as u32));
                self.ils_freq = in_range(khz, 108_100, 111_950)?;
            }
            IlsCrs => self.ils_crs = in_range(num()?, 0, 359)? as u16,
            CaraAlow => self.cara_ft = in_range(num()?, 0, 50_000)?,
            MslFloor => self.msl_floor_ft = in_range(num()?, 0, 50_000)?,
            TfAdv => self.tf_adv_ft = in_range(num()?, 0, 9_999)?,
            StptNum | DestNum | VipNum | VrpNum | BullNum => {
                let n = in_range(num()?, 1, 99)? as usize;
                match f {
                    StptNum => self.requests.push(Request::SelectSteer(n)),
                    DestNum => self.dest = n,
                    VipNum => self.vip = n,
                    VrpNum => self.vrp = n,
                    _ => self.bull = n,
                }
            }
            StptLat | StptLng | DestLat | DestLng => {
                let lat = matches!(f, StptLat | DestLat);
                let v = parse_coord(s, lat).ok_or(())?;
                let n = if matches!(f, StptLat | StptLng) { self.current } else { self.dest };
                let (lat, lon) = if lat { (Some(v), None) } else { (None, Some(v)) };
                self.requests.push(Request::MoveSteer { n, lat, lon });
            }
            StptElev | DestElev => {
                let ft = in_range(num()?, 0, 99_999)? as f32;
                let n = if f == StptElev { self.current } else { self.dest };
                self.steer_mut(n).ok_or(())?.elev_ft = Some(ft);
            }
            StptTos | DestTos | CrusTos => {
                let t = parse_time(s).ok_or(())?;
                let n = if f == DestTos { self.dest } else { self.current };
                self.steer_mut(n).ok_or(())?.tos = Some(t);
            }
            CrusHome => self.home = Some(in_range(num()?, 1, 99)? as usize),
            SysTime => self.requests.push(Request::SetTime(parse_time(s).ok_or(())?)),
            DeltaTos => self.delta_tos = parse_time(s).ok_or(())? as i32,
            Bingo => self.bingo = Some(in_range(num()?, 0, 99_999)? as f32),
            VipBrg | VrpBrg => {
                let deg = in_range(num()?, 0, 3599)? as f32 / 10.0;
                if f == VipBrg { self.vip_brg = deg } else { self.vrp_brg = deg }
            }
            VipRng | VrpRng => {
                let nm = in_range(num()?, 0, 99_999)? as f32 / 10.0;
                if f == VipRng { self.vip_rng_nm = nm } else { self.vrp_rng_nm = nm }
            }
            VipElev | VrpElev => {
                let ft = in_range(num()?, 0, 99_999)? as f32;
                if f == VipElev { self.vip_elev_ft = ft } else { self.vrp_elev_ft = ft }
            }
            ManWspan => self.man_wspan = in_range(num()?, 1, 999)?,
            ManRng => self.man_rng = in_range(num()?, 0, 99_999)?,
            InsLat | InsLng => {
                let lat = f == InsLat;
                let v = parse_coord(s, lat).ok_or(())?;
                let (lat, lon) = if lat { (Some(v), None) } else { (None, Some(v)) };
                self.requests.push(Request::InsPosition { lat, lon });
            }
            InsSalt => self.ins_salt = Some(in_range(num()?, 0, 99_999)? as f32),
            InsThdg => self.ins_thdg = Some(in_range(num()?, 0, 3599)? as f32 / 10.0),
            LasrTgp => self.laser_tgp = parse_laser(s).ok_or(())?,
            LasrLst => self.laser_lst = parse_laser(s).ok_or(())?,
            LasrTime => self.laser_time = in_range(num()?, 0, 176)?,
            ChBingo => self.chaff_bingo = in_range(num()?, 0, 99)?,
            FlBingo => self.flare_bingo = in_range(num()?, 0, 99)?,
            Bq | Bi | Sq | Si => {
                let v = num()?;
                let burst = self.shown_burst();
                match f {
                    Bq => burst.bq = in_range(v, 0, 99)? as u8,
                    // Thousandths of a second (`250` 0.250 s).
                    Bi => burst.bi = in_range(v, 20, 10_000)? as f32 / 1000.0,
                    Sq => burst.sq = in_range(v, 1, 99)? as u8,
                    // Hundredths of a second (`150` 1.50 s).
                    _ => burst.si = in_range(v, 50, 15_000)? as f32 / 100.0,
                }
            }
            _ => return Err(()),
        }
        Ok(None)
    }

    /// The CMDS CHAFF or FLARE page's program's part.
    fn shown_burst(&mut self) -> &mut super::cmds::Burst {
        let p = &mut self.programs
            [(self.cmds_shown.clamp(1, super::cmds::PROGRAMS as u8) - 1) as usize];
        if self.sub == 2 { &mut p.flare } else { &mut p.chaff }
    }

    /// The increment/decrement rocker on the page shown.
    fn step(&mut self, up: bool) -> Option<PanelOut> {
        let d: isize = if up { 1 } else { -1 };
        let wrap = |n: usize, d: isize| ((n as isize - 1 + d).rem_euclid(99) + 1) as usize;
        match (self.page, self.selected()) {
            (Page::Com1, _) => self.uhf.step_preset(up),
            (Page::Com2, _) => self.vhf.step_preset(up),
            (Page::Iff, Some(Field::IffM1)) => self.iff_modes[0] = !self.iff_modes[0],
            (Page::Iff, Some(Field::IffM2)) => self.iff_modes[1] = !self.iff_modes[1],
            (Page::Iff, Some(Field::IffM3)) => self.iff_modes[2] = !self.iff_modes[2],
            (Page::Iff, _) => self.iff_modes[3] = !self.iff_modes[3],
            (Page::Tils, _) => {
                self.tacan_chan = ((self.tacan_chan as isize - 1 + d).rem_euclid(126) + 1) as u8
            }
            (Page::Time, Some(Field::DeltaTos)) => self.delta_tos += 60 * d as i32,
            (Page::Mark, _) => {
                self.shown_mark = (self.shown_mark as isize + d).rem_euclid(MARKS as isize) as usize
            }
            (Page::Dest, _) => self.dest = wrap(self.dest, d),
            (Page::Vip, _) => self.vip = wrap(self.vip, d),
            (Page::Vrp, _) => self.vrp = wrap(self.vrp, d),
            (Page::Bull, _) => self.bull = wrap(self.bull, d),
            (Page::Cmds, _) => {
                let n = super::cmds::PROGRAMS as isize;
                self.cmds_shown = ((self.cmds_shown as isize - 1 + d).rem_euclid(n) + 1) as u8;
            }
            (Page::Crus, _) if self.sub == 2 => {
                self.home = Some(wrap(self.home.unwrap_or(1), d));
            }
            (Page::Cni | Page::Stpt | Page::Crus | Page::Fix | Page::Acal, _) => {
                return Some(PanelOut::Action(if up {
                    Action::NextWaypoint
                } else {
                    Action::LastWaypoint
                }));
            }
            _ => {}
        }
        None
    }
}

impl PanelKeys for Icp {
    type Key = Key;

    fn press(&mut self, key: Key) -> Option<PanelOut> {
        // The power panels.
        if let Some(s) = key.switch() {
            self.power.toggle(s);
            return None;
        }
        if let Some((switch, forward)) = key.hud_switch() {
            self.hud_panel.turn(switch, forward);
            return None;
        }
        match key {
            Key::Ins(cw) => {
                self.power.ins = self.power.ins.turned(cw);
                return None;
            }
            Key::Mids(cw) => {
                self.power.mids = if cw {
                    (self.power.mids + 1).min(2)
                } else {
                    self.power.mids.saturating_sub(1)
                };
                return None;
            }
            Key::HmcsInt(cw) => {
                self.power.hmcs = if cw {
                    (self.power.hmcs + 1).min(5)
                } else {
                    self.power.hmcs.saturating_sub(1)
                };
                return None;
            }
            // The ELEC and the ENG & JET START panels, the throttle's cut-off.
            Key::MainPwr(forward) => {
                self.start.turn_main_pwr(forward);
                return None;
            }
            Key::Jfs(aft) => {
                self.start.turn_jfs(aft);
                return None;
            }
            Key::CautionReset => {
                self.start.reset_caution();
                return None;
            }
            Key::EngCont => {
                self.start.turn_eng_cont();
                return None;
            }
            Key::EngContGuard => {
                self.start.turn_guard();
                return None;
            }
            Key::AbReset(forward) => {
                self.start.hold_ab_reset(forward);
                return None;
            }
            Key::MaxPower => {
                self.start.max_power = !self.start.max_power;
                return None;
            }
            Key::CutOff => return Some(PanelOut::Action(Action::ThrottleCutOff)),
            // The up-front controls unpowered (or in their test): dead.
            _ if !key.unpowered() && !self.power.ufc_ready() => return None,
            _ => {}
        }
        let rcl = key == Key::Rcl;
        let was_rcl = std::mem::replace(&mut self.last_rcl, rcl);
        self.error = false;
        // The override buttons: their page, or back to the CNI page.
        let over = match key {
            Key::Com1 => Some(Page::Com1),
            Key::Com2 => Some(Page::Com2),
            Key::Iff => Some(Page::Iff),
            Key::List => Some(Page::List),
            _ => None,
        };
        if let Some(p) = over {
            self.go(if self.page == p { Page::Cni } else { p });
            return None;
        }
        match key {
            Key::DcsRtn => {
                self.go(Page::Cni);
                return None;
            }
            Key::DcsSeq => {
                if self.page == Page::Cni {
                    self.cni_wind = !self.cni_wind;
                } else {
                    let n = self.page.subpages();
                    self.sub = (self.sub + 1) % n;
                    self.field = 0;
                    self.scratch.clear();
                    if self.page == Page::Crus {
                        self.cruise = Cruise::of_sub(self.sub);
                    }
                }
                return None;
            }
            Key::DcsUp | Key::DcsDn => {
                let n = fields(self.page, self.sub).len();
                if n > 0 {
                    self.field = if key == Key::DcsDn {
                        (self.field + 1) % n
                    } else {
                        (self.field + n - 1) % n
                    };
                }
                self.scratch.clear();
                return None;
            }
            Key::IncUp | Key::IncDn => return self.step(key == Key::IncUp),
            Key::Sym(up) => self.sym = wheel(self.sym, up),
            Key::Brt(up) => self.brt = wheel(self.brt, up),
            Key::Cont(up) => self.cont = wheel(self.cont, up),
            Key::RetDepr(up) => {
                self.ret_depr = if up {
                    (self.ret_depr + 5).min(RET_DEPR_MAX)
                } else {
                    self.ret_depr.saturating_sub(5)
                }
            }
            Key::DriftCo => self.drift_co = !self.drift_co,
            Key::WarnReset => self.warn_resets += 1,
            Key::FlirGla => self.flir_gla = (self.flir_gla + 1) % 3,
            // (Round and round, as the real one does not: BIT and 1-4 on it.)
            Key::CmdsPrgm(true) => self.cmds_prgm = self.cmds_prgm % super::cmds::KNOB_PROGRAMS + 1,
            Key::CmdsPrgm(false) => {
                let n = super::cmds::KNOB_PROGRAMS;
                self.cmds_prgm = (self.cmds_prgm + n - 2) % n + 1;
            }
            Key::AA | Key::AG | Key::Wx | Key::FlirUp | Key::FlirDn => {}
            Key::Digit(_) | Key::Rcl | Key::Entr => {}
            Key::Com1 | Key::Com2 | Key::Iff | Key::List => {}
            // (The power panels', taken above.)
            Key::Mmc
            | Key::StSta
            | Key::Mfd
            | Key::Ufc
            | Key::Map
            | Key::Gps
            | Key::Dl
            | Key::Mids(_)
            | Key::Ins(_)
            | Key::HdptL
            | Key::HdptR
            | Key::Fcr
            | Key::RdrAlt
            | Key::HmcsInt(_)
            | Key::HudScales(_)
            | Key::HudFpm(_)
            | Key::HudDed(_)
            | Key::HudDepr(_)
            | Key::HudVel(_)
            | Key::HudAlt(_)
            | Key::HudBrt(_)
            | Key::HudTest(_)
            | Key::MainPwr(_)
            | Key::Jfs(_)
            | Key::CautionReset
            | Key::EngCont
            | Key::EngContGuard
            | Key::AbReset(_)
            | Key::MaxPower
            | Key::CutOff => {}
        }
        if !matches!(key, Key::Digit(_) | Key::Rcl | Key::Entr) {
            return None;
        }
        // The menus: the keypad calls pages.
        match self.page {
            Page::Cni => {
                if let Key::Digit(d) = key
                    && let Some(p) = Page::priority(d)
                {
                    self.go(p);
                }
                return None;
            }
            Page::List => {
                if let Some(p) = Page::list(key) {
                    self.go(p);
                }
                return None;
            }
            Page::Misc => {
                if let Some(p) = Page::misc(key) {
                    self.go(p);
                }
                return None;
            }
            _ => {}
        }
        // Data entry into the selected field.
        let Some(f) = self.selected() else { return None };
        match key {
            Key::Digit(d) => {
                let entry = f.entry();
                if d == 0 && self.scratch.is_empty() && entry != Entry::Figures {
                    return self.mode_select(f);
                }
                if entry == Entry::Mode {
                    return None;
                }
                // A coordinate starts with its hemisphere's key.
                let ch = match (self.scratch.is_empty(), f, d) {
                    (true, Field::StptLat | Field::DestLat | Field::InsLat, 2) => 'N',
                    (true, Field::StptLat | Field::DestLat | Field::InsLat, 8) => 'S',
                    (true, Field::StptLng | Field::DestLng | Field::InsLng, 4) => 'W',
                    (true, Field::StptLng | Field::DestLng | Field::InsLng, 6) => 'E',
                    _ => (b'0' + d.min(9)) as char,
                };
                if self.scratch.len() < f.max_len() {
                    self.scratch.push(ch);
                }
                None
            }
            Key::Rcl => {
                if was_rcl || self.scratch.len() <= 1 {
                    self.scratch.clear();
                } else {
                    self.scratch.pop();
                }
                None
            }
            Key::Entr => {
                if self.scratch.is_empty() {
                    return self.confirm(f);
                }
                let s = std::mem::take(&mut self.scratch);
                match self.enter(f, &s) {
                    Ok(out) => out,
                    Err(()) => {
                        self.scratch = s;
                        self.error = true;
                        None
                    }
                }
            }
            _ => None,
        }
    }

    fn latched(&self, _key: Key) -> bool {
        false
    }

    /// The switches: DRIFT C/O up, NORM in the middle (of three: WARN RESET below springs
    /// back); GAIN, LVL, AUTO.
    fn position(&self, key: Key) -> Option<(u8, u8)> {
        match key {
            Key::DriftCo => Some((if self.drift_co { 0 } else { 1 }, 3)),
            Key::FlirGla => Some((self.flir_gla, 3)),
            Key::CmdsPrgm(true) => Some((self.cmds_prgm - 1, super::cmds::KNOB_PROGRAMS)),
            // The power switches: forward on (RDR ALT: ON, STBY, OFF).
            Key::RdrAlt => Some((2 - self.power.rdr_alt.min(2), 3)),
            Key::Mids(true) => Some((self.power.mids, 3)),
            Key::Ins(true) => Some((self.power.ins.index(), 7)),
            Key::HmcsInt(true) => Some((self.power.hmcs, 6)),
            // Forward MAIN PWR, START 1, PRI, AB RESET and MAX POWER; the guard down first.
            Key::MainPwr(true) => Some((2 - self.start.main_pwr as u8, 3)),
            Key::Jfs(true) => Some((self.start.jfs as u8, 3)),
            Key::EngCont => Some((self.start.sec as u8, 2)),
            Key::EngContGuard => Some((self.start.guard_up as u8, 2)),
            Key::AbReset(true) => Some(((self.start.ab_reset + 1) as u8, 3)),
            Key::MaxPower => Some((!self.start.max_power as u8, 2)),
            _ if key.hud_switch().is_some() => {
                let (switch, forward) = key.hud_switch()?;
                forward.then(|| (self.hud_panel.at(switch), 3))
            }
            _ if key.switch().is_some() => {
                let p = &self.power;
                let on = match key {
                    Key::Mmc => p.mmc,
                    Key::StSta => p.st_sta,
                    Key::Mfd => p.mfd,
                    Key::Ufc => p.ufc,
                    Key::Map => p.map,
                    Key::Gps => p.gps,
                    Key::Dl => p.dl,
                    Key::HdptL => p.hdpt_l,
                    Key::HdptR => p.hdpt_r,
                    _ => p.fcr,
                };
                Some((!on as u8, 2))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viper::pages::{DedData, render, shows_all_fields};

    fn press(icp: &mut Icp, keys: &[Key]) -> Option<PanelOut> {
        let mut out = None;
        for &k in keys {
            out = icp.press(k);
        }
        out
    }

    /// The pages the override buttons, the keypad and the dobber reach.
    #[test]
    fn pages_and_menus() {
        let mut i = Icp::default();
        press(&mut i, &[Key::Digit(4)]);
        assert_eq!(i.page, Page::Stpt);
        // On a page the keypad types; RTN goes back to the CNI page.
        press(&mut i, &[Key::Digit(5)]);
        assert_eq!((i.page, i.scratch.as_str()), (Page::Stpt, "5"));
        press(&mut i, &[Key::DcsRtn, Key::Digit(5)]);
        assert_eq!(i.page, Page::Crus);
        // LIST, then MISC, then RCL: the HMCS page; SEQ its alignment.
        press(&mut i, &[Key::List, Key::Digit(0), Key::Rcl]);
        assert_eq!(i.page, Page::Hmcs);
        press(&mut i, &[Key::DcsSeq]);
        assert_eq!((i.page, i.sub), (Page::Hmcs, 1));
        // An override button again: the CNI page.
        press(&mut i, &[Key::Com1]);
        assert_eq!(i.page, Page::Com1);
        press(&mut i, &[Key::Com1]);
        assert_eq!(i.page, Page::Cni);
        press(&mut i, &[Key::List, Key::Entr]);
        assert_eq!(i.page, Page::Dlnk);
        // The CRUS page's modes in turn with SEQ.
        press(&mut i, &[Key::DcsRtn, Key::Digit(5), Key::DcsSeq, Key::DcsSeq]);
        assert_eq!(i.cruise, Cruise::Home);
    }

    /// The scratchpad: RCL takes a character off, again all of it; ENTR enters, a bad entry
    /// stays and flashes.
    #[test]
    fn scratchpad() {
        let mut i = Icp::default();
        press(&mut i, &[Key::Digit(2)]);
        assert_eq!(i.page, Page::Alow);
        press(&mut i, &[Key::Digit(4), Key::Digit(5), Key::Digit(9), Key::Rcl]);
        assert_eq!(i.scratch, "45");
        press(&mut i, &[Key::Digit(0), Key::Entr]);
        assert_eq!((i.cara_ft, i.scratch.as_str(), i.error), (450, "", false));
        press(&mut i, &[Key::Digit(1), Key::Rcl, Key::Rcl]);
        assert_eq!(i.scratch, "");
        // The MSL floor: out of range is refused.
        press(
            &mut i,
            &[
                Key::DcsDn,
                Key::Digit(9),
                Key::Digit(9),
                Key::Digit(9),
                Key::Digit(9),
                Key::Digit(9),
                Key::Entr,
            ],
        );
        assert!(i.error);
        assert_eq!((i.msl_floor_ft, i.scratch.as_str()), (0, "99999"));
        press(
            &mut i,
            &[
                Key::Rcl,
                Key::Rcl,
                Key::Digit(5),
                Key::Digit(0),
                Key::Digit(0),
                Key::Digit(0),
                Key::Entr,
            ],
        );
        assert_eq!(i.msl_floor_ft, 5000);
    }

    /// The radios: a preset by its number, a frequency by its figures, the presets stepped.
    #[test]
    fn radios() {
        let mut i = Icp::default();
        press(&mut i, &[Key::Com1, Key::Digit(2), Key::Entr]);
        assert_eq!((i.uhf.freq, i.uhf.preset, i.uhf.on_preset), (264_000, 2, true));
        press(
            &mut i,
            &[Key::Digit(2), Key::Digit(5), Key::Digit(1), Key::Digit(2), Key::Digit(5), Key::Entr],
        );
        assert_eq!((i.uhf.freq, i.uhf.on_preset), (251_250, false));
        // Out of the UHF band.
        press(&mut i, &[Key::Digit(1), Key::Digit(2), Key::Digit(1), Key::Entr]);
        assert!(i.error);
        press(&mut i, &[Key::Rcl, Key::Rcl, Key::IncUp]);
        assert_eq!((i.uhf.preset, i.uhf.freq), (3, 265_000));
        // The VHF.
        press(
            &mut i,
            &[Key::Com2, Key::Digit(1), Key::Digit(2), Key::Digit(1), Key::Digit(5), Key::Entr],
        );
        assert_eq!(i.vhf.freq, 121_500);
        assert_eq!(mhz(i.vhf.freq), "121.50");
    }

    /// The steerpoint by its number, coordinates with their hemisphere's key, the asks of the
    /// game; M-SEL switches AUTO and MAN.
    #[test]
    fn steerpoints() {
        let mut i = Icp { current: 1, ..Default::default() };
        press(&mut i, &[Key::Digit(4), Key::Digit(3), Key::Entr]);
        assert_eq!(i.requests, vec![Request::SelectSteer(3)]);
        press(&mut i, &[Key::Digit(0)]);
        assert!(!i.stpt_auto);
        i.requests.clear();
        // N 41 38.941
        let keys = [2, 4, 1, 3, 8, 9, 4, 1].map(Key::Digit);
        press(&mut i, &[Key::DcsDn]);
        press(&mut i, &keys);
        assert_eq!(i.scratch, "N4138941");
        press(&mut i, &[Key::Entr]);
        let Request::MoveSteer { n: 1, lat: Some(lat), lon: None } = i.requests[0] else {
            panic!("{:?}", i.requests)
        };
        assert!((lat - (41.0 + 38.941 / 60.0)).abs() < 1e-9);
        // A longitude needs W or E first.
        press(&mut i, &[Key::DcsDn, Key::Digit(3), Key::Entr]);
        assert!(i.error);
        assert_eq!(parse_coord("W0440227", false).map(|v| (v * 1e6).round()), Some(-44_037_833.0));
        assert_eq!(parse_coord("N95", true), None);
        assert_eq!(parse_time("123456"), Some(12 * 3600 + 34 * 60 + 56));
        assert_eq!(parse_time("7960"), None);
        assert_eq!(parse_laser("1688"), Some(1688));
        assert_eq!(parse_laser("1698"), None);
    }

    /// The increment/decrement rocker steps the steerpoint on the CNI page; the T-ILS page's
    /// ILS field switches the ILS (the game's action).
    #[test]
    fn rocker_and_actions() {
        let mut i = Icp::default();
        assert_eq!(i.press(Key::IncUp), Some(PanelOut::Action(Action::NextWaypoint)));
        assert_eq!(i.press(Key::IncDn), Some(PanelOut::Action(Action::LastWaypoint)));
        press(&mut i, &[Key::Digit(1), Key::DcsDn]);
        assert_eq!(i.selected(), Some(Field::Ils));
        assert_eq!(i.press(Key::Digit(0)), Some(PanelOut::Action(Action::Ils)));
        // The MODE page's ENTR: the master mode.
        press(&mut i, &[Key::List, Key::Digit(8), Key::Digit(0)]);
        assert_eq!(i.press(Key::Entr), Some(PanelOut::HudMode(2)));
    }

    /// The thumbwheels step and stop at their ends; the drift cut-out switch stands at its
    /// position; WARN RESET is counted.
    #[test]
    fn wheels_and_switches() {
        let mut i = Icp::default();
        assert_eq!(i.sym, 1.0);
        press(&mut i, &[Key::Sym(true)]);
        assert_eq!(i.sym, 1.0);
        for _ in 0..12 {
            i.press(Key::Sym(false));
        }
        assert_eq!(i.sym, 0.0);
        press(&mut i, &[Key::Sym(true), Key::Sym(true), Key::Sym(true)]);
        assert!((i.sym - 0.3).abs() < 1e-6);
        press(&mut i, &[Key::RetDepr(true), Key::RetDepr(true)]);
        assert_eq!(i.ret_depr, 10);
        assert_eq!(i.position(Key::DriftCo), Some((1, 3)));
        press(&mut i, &[Key::DriftCo]);
        assert!(i.drift_co);
        assert_eq!(i.position(Key::DriftCo), Some((0, 3)));
        press(&mut i, &[Key::WarnReset, Key::WarnReset]);
        assert_eq!(i.warn_resets, 2);
        // None of them changes the page or the scratchpad.
        press(&mut i, &[Key::Digit(2), Key::Digit(3), Key::Brt(true), Key::FlirGla]);
        assert_eq!((i.page, i.scratch.as_str()), (Page::Alow, "3"));
        for k in Key::ALL {
            assert_eq!(Key::parse(&format!("{k:?}")), Some(k));
            assert!(!crate::cockpit3d::PanelKey::tip(k).is_empty());
        }
    }

    /// The knobs turn back (a right click on them) as they turned on: the INS and MIDS knobs
    /// stop at their ends (MIDS down to ZERO), the CMDS PRGM knob goes round.
    #[test]
    fn knobs_turn_back() {
        use super::super::power::InsKnob;
        let mut i = Icp::default();
        i.power.ins = InsKnob::ALL[0];
        i.power.mids = 1;
        for k in [Key::Ins(true), Key::Mids(true), Key::CmdsPrgm(true)] {
            let back = k.back().expect("turns back");
            assert_ne!(back, k);
            assert_eq!(back.back(), None);
        }
        press(&mut i, &[Key::Ins(true), Key::Ins(true), Key::Ins(false)]);
        assert_eq!(i.position(Key::Ins(true)), Some((1, 7)));
        press(&mut i, &[Key::Ins(false), Key::Ins(false)]);
        assert_eq!(i.power.ins, InsKnob::ALL[0]);
        press(&mut i, &[Key::Mids(true), Key::Mids(true)]);
        assert_eq!(i.position(Key::Mids(true)), Some((2, 3)));
        press(&mut i, &[Key::Mids(false), Key::Mids(false), Key::Mids(false)]);
        assert_eq!(i.power.mids, 0);
        let first = i.cmds_prgm;
        press(&mut i, &[Key::CmdsPrgm(false)]);
        assert_ne!(i.cmds_prgm, first);
        press(&mut i, &[Key::CmdsPrgm(true)]);
        assert_eq!(i.cmds_prgm, first);
        // Only the knobs: a switch has no way back.
        assert_eq!(Key::Mmc.back(), None);
    }

    /// Every page draws its fields (with the asterisks when selected), and the CNI page its
    /// radios and steerpoint.
    #[test]
    fn pages_draw_their_fields() {
        let d =
            DedData { steer: 2, steers: vec![(0.0, 0.0); 4], time: 3600.0, ..Default::default() };
        let mut i = Icp::default();
        let cni = render(&i, &d).text();
        assert!(cni.starts_with("UHF 305.00"), "{cni}");
        assert!(cni.contains("STPT ^  2"), "{cni}");
        assert!(cni.contains("01:00:00"), "{cni}");
        for page in Page::ALL {
            i.page = page;
            for sub in 0..page.subpages() {
                i.sub = sub;
                assert!(shows_all_fields(&i, &d), "{page:?} {sub}\n{}", render(&i, &d).text());
            }
        }
        // The scratchpad in the field, inverse.
        i.page = Page::Alow;
        i.sub = 0;
        i.field = 0;
        i.scratch = "450".into();
        let ded = render(&i, &d);
        let line = ded.line(1);
        let at = line.find("450").unwrap();
        assert!(ded.0[1][at].inverse, "{line}");
    }

    /// Preview aid: `SM89_A6_PNG=<dir> cargo test --lib viper::icp::tests::preview -- --ignored`
    /// (one PNG a page).
    #[test]
    #[ignore]
    fn preview() {
        use crate::canvas::Canvas;
        use crate::cockpit3d::layout::{DED_CANVAS, DED_SCALE};
        let fonts = crate::font::Fonts::builtin();
        let d = DedData {
            steer: 2,
            steers: vec![(10_000.0, 20_000.0), (60_000.0, 80_000.0), (90_000.0, 30_000.0)],
            own: Some((20_000.0, 30_000.0)),
            geo: (44.5, 41.2),
            time: 13.0 * 3600.0 + 20.0 * 60.0 + 5.0,
            gs: 450.0,
            fuel: 6200.0,
            fuel_flow: 4000.0,
            bingo: 2000.0,
            date: (1991, 6, 21),
            wind: (270.0, 12.0),
            landing: 3,
            ..Default::default()
        };
        let mut lut = [u32::from_le_bytes([0, 0, 0, 255]); 256];
        lut[5] = u32::from_le_bytes([10, 10, 6, 255]);
        lut[18] = u32::from_le_bytes([120, 255, 90, 255]);
        let mut i = Icp::default();
        for page in Page::ALL {
            i.page = page;
            i.field = 0;
            let mut c = Canvas::new(DED_CANVAS.0, DED_CANVAS.1);
            crate::viper::ded::draw(&mut c, &fonts, &render(&i, &d), 4, 4, DED_SCALE, 18, 5);
            let name: &'static str = format!("ded_{page:?}").to_lowercase().leak();
            crate::intruder::dump_png(&c, &lut, name);
        }
    }
}
