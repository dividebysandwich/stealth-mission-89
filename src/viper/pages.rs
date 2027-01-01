//! The DED's pages: each writes its five lines into a `Ded` from the ICP's state (`Icp`) and
//! what the aircraft knows (`DedData`). The selected field is bracketed by asterisks; while
//! the keypad types into it, the scratchpad shows in it in inverse video (flashing after a
//! refused entry). `^` is the up/down arrow beside a value the rocker steps, `@` a degree.

use super::ded::{COLS, Ded};
use super::icp::{Cruise, Field, Icp, MARKS, Page, hms, mhz};

/// What the DED shows of the aircraft and the world.
#[derive(Debug, Clone, Default)]
pub struct DedData {
    /// The system time (seconds of the day).
    pub time: f32,
    /// The steerpoint flown to (1-based; 0 none) and every steerpoint's position (metres east
    /// and north of the theater's corner).
    pub steer: usize,
    pub steers: Vec<(f64, f64)>,
    /// The landing base's steerpoint (1-based).
    pub landing: usize,
    /// The markpoints taken (26-30; metres east and north).
    pub marks: [Option<(f64, f64)>; MARKS],
    /// The theater's corner (longitude, latitude).
    pub geo: (f64, f64),
    /// The aircraft: position (metres), altitude and the ground's under it (ft), true heading
    /// (deg), ground speed (kt), fuel (lbs) and its flow (lbs/h).
    pub own: Option<(f64, f64)>,
    pub alt_ft: f32,
    pub ground_ft: f32,
    pub heading: f32,
    pub gs: f32,
    pub fuel: f32,
    pub fuel_flow: f32,
    /// The bingo fuel in force (lbs).
    pub bingo: f32,
    /// The ILS is on.
    pub ils: bool,
    /// The date (year, month, day).
    pub date: (i64, i64, i64),
    /// The magnetic variation (deg, east positive).
    pub magvar: f32,
    /// The GPS receiver has its position.
    pub gps: bool,
    /// The INS, its knob, the position it has (`own` is it while it navigates), the
    /// correction a fix would make (nm).
    pub ins: super::ins::Ins,
    pub ins_knob: super::power::InsKnob,
    pub ins_own: Option<(f64, f64)>,
    pub fix_delta: Option<f32>,
    /// The wind (from, deg; kt).
    pub wind: (f32, f32),
    /// Countermeasures left: chaff, flares.
    pub chaff: u32,
    pub flares: u32,
    /// The display flashes this half second.
    pub blink: bool,
}

impl DedData {
    /// Latitude and longitude (degrees) of a point (metres east and north of the corner).
    pub fn latlon(&self, (e, n): (f64, f64)) -> (f64, f64) {
        latlon(self.geo, (e, n))
    }

    /// Metres east and north of a latitude and longitude.
    pub fn metres(&self, lat: f64, lon: f64) -> (f64, f64) {
        ((lon - self.geo.0) * 111_320.0 * lat.to_radians().cos(), (lat - self.geo.1) * 111_200.0)
    }

    /// Steerpoint `n` (1-based; a markpoint's 26-30 from the ICP).
    pub fn point(&self, _icp: &Icp, n: usize) -> Option<(f64, f64)> {
        if (super::icp::FIRST_MARK..super::icp::FIRST_MARK + MARKS).contains(&n) {
            return self.marks[n - super::icp::FIRST_MARK];
        }
        n.checked_sub(1).and_then(|i| self.steers.get(i)).copied()
    }

    /// Range (nm) and true bearing (deg) from the aircraft to a point.
    pub fn leg(&self, p: (f64, f64)) -> Option<(f32, f32)> {
        let (e, n) = self.own?;
        let (de, dn) = (p.0 - e, p.1 - n);
        let brg = de.atan2(dn).to_degrees().rem_euclid(360.0) as f32;
        Some(((de.hypot(dn) / 1852.0) as f32, brg))
    }

    /// Seconds to fly `nm` at the ground speed.
    pub fn time_to(&self, nm: f32) -> Option<f32> {
        (self.gs > 30.0).then(|| nm / self.gs * 3600.0)
    }

    /// Fuel (lbs) left after `s` seconds more at the present flow.
    pub fn fuel_after(&self, s: f32) -> f32 {
        (self.fuel - self.fuel_flow * s / 3600.0).max(0.0)
    }
}

/// Latitude and longitude (degrees) of a point (metres east and north of the corner, which is at
/// `geo`: longitude, latitude).
pub fn latlon(geo: (f64, f64), (e, n): (f64, f64)) -> (f64, f64) {
    let lat = geo.1 + n / 111_200.0;
    let lon = geo.0 + e / (111_320.0 * lat.to_radians().cos());
    (lat, lon)
}

/// A latitude as `N 41@38.941'`.
pub fn fmt_lat(lat: f64) -> String {
    let h = if lat < 0.0 { 'S' } else { 'N' };
    let (d, m) = deg_min(lat.abs());
    format!("{h} {d:02}@{m:06.3}'")
}

/// A longitude as `E044@02.274'`.
pub fn fmt_lon(lon: f64) -> String {
    let h = if lon < 0.0 { 'W' } else { 'E' };
    let (d, m) = deg_min(lon.abs());
    format!("{h}{d:03}@{m:06.3}'")
}

fn deg_min(v: f64) -> (u32, f64) {
    let thousandths = (v * 60_000.0).round() as u64;
    ((thousandths / 60_000) as u32, (thousandths % 60_000) as f64 / 1000.0)
}

/// Writes fields with their asterisks and the scratchpad.
struct W<'a> {
    ded: &'a mut Ded,
    icp: &'a Icp,
    selected: Option<Field>,
    blink: bool,
}

impl W<'_> {
    fn text(&mut self, line: usize, col: usize, s: &str) {
        self.ded.put(line, col, s);
    }

    fn right(&mut self, line: usize, end: usize, s: &str) {
        self.ded.right(line, end, s);
    }

    /// Field `f` showing `value` in `width` columns from `col` (asterisks at `col - 1` and
    /// `col + width` when selected; the scratchpad right-aligned in it while typing).
    fn field(&mut self, line: usize, col: usize, width: usize, f: Field, value: &str) {
        let selected = self.selected == Some(f);
        if selected && !self.icp.scratch.is_empty() {
            if !(self.icp.error && !self.blink) {
                let s = format!("{:>width$}", self.icp.scratch);
                let s = &s[s.len().saturating_sub(width)..];
                self.ded.put_inverse(line, col, s);
            }
        } else {
            self.ded.put(line, col, &format!("{value:>width$}"));
        }
        if selected {
            if col > 0 {
                self.ded.put(line, col - 1, "*");
            }
            self.ded.put(line, col + width, "*");
        }
    }

    /// A field whose value reads from its left (a mode's name).
    fn field_left(&mut self, line: usize, col: usize, width: usize, f: Field, value: &str) {
        self.field(line, col, width, f, &format!("{value:<width$}"));
    }
}

/// The DED's lines for the ICP's page.
pub fn render(icp: &Icp, d: &DedData) -> Ded {
    let mut ded = Ded::default();
    let mut w = W { ded: &mut ded, icp, selected: icp.selected(), blink: d.blink };
    match icp.page {
        Page::Cni => cni(&mut w, d),
        Page::Com1 => com(&mut w, true),
        Page::Com2 => com(&mut w, false),
        Page::Iff => iff(&mut w),
        Page::List => menu(
            &mut w,
            "LIST",
            [
                ["1DEST", "2BNGO", "3VIP", "RINTG"],
                ["4NAV", "5MAN", "6INS", "EDLNK"],
                ["7CMDS", "8MODE", "9VRP", "0MISC"],
            ],
        ),
        Page::Misc => menu(
            &mut w,
            "MISC",
            [
                ["1CORR", "2MAGV", "3OFP", "RHMCS"],
                ["4INSM", "5LASR", "6GPS", "EHTS"],
                ["7DRNG", "8BULL", "9", "0HARM"],
            ],
        ),
        Page::Tils => tils(&mut w, d),
        Page::Alow => alow(&mut w),
        Page::Stpt => stpt(&mut w, d),
        Page::Crus => crus(&mut w, d),
        Page::Time => time(&mut w, d),
        Page::Mark => mark(&mut w, d),
        Page::Fix => fix(&mut w, d),
        Page::Acal => acal(&mut w, d),
        Page::Dest => dest(&mut w, d),
        Page::Bingo => bingo(&mut w, d),
        Page::Vip => vip(&mut w, true),
        Page::Vrp => vip(&mut w, false),
        Page::Nav => nav(&mut w, d),
        Page::Man => man(&mut w),
        Page::Ins => ins(&mut w, d),
        Page::Dlnk => dlnk(&mut w, d),
        Page::Cmds => cmds(&mut w, d),
        Page::Mode => mode(&mut w),
        Page::Intg => intg(&mut w),
        Page::Corr => corr(&mut w),
        Page::Magv => magv(&mut w, d),
        Page::Ofp => ofp(&mut w),
        Page::Insm => insm(&mut w),
        Page::Lasr => lasr(&mut w),
        Page::Gps => gps(&mut w, d),
        Page::Drng => {
            w.ded.centre(0, "DRNG");
            w.ded.centre(2, "NOT AVAILABLE");
        }
        Page::Bull => bull(&mut w, d),
        Page::Hmcs => hmcs(&mut w),
        Page::Hts => {
            w.ded.centre(0, "HTS");
            w.ded.centre(2, "NO POD");
        }
        Page::Harm => {
            w.ded.centre(0, "HARM");
            w.text(2, 4, "TBL1  ALIC");
            w.text(3, 4, "AUTO  RNG");
        }
    }
    ded
}

/// The steerpoint and its arrow at the top right (`STPT^ 12`), in columns `col..`.
fn steer_number(w: &mut W, line: usize, n: usize) {
    w.right(line, COLS, &format!("{n:>2}^"));
}

/// The CNI page: the radios, the steerpoint, the time, the wind or the hack clock, the IFF
/// and the TACAN.
fn cni(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 0, &format!("UHF {}", mhz(icp.uhf.freq)));
    w.right(
        0,
        COLS,
        &format!("STPT ^{:>3}", if d.steer == 0 { "-".into() } else { d.steer.to_string() }),
    );
    w.text(1, 0, &format!("VHF {}", mhz(icp.vhf.freq)));
    w.right(1, COLS, &hms(d.time));
    if icp.cni_wind {
        w.right(2, COLS, &format!("{:03.0}@ {:>3.0}KT", d.wind.0.rem_euclid(360.0), d.wind.1));
    } else if icp.hack_running || icp.hack > 0.0 {
        w.right(2, COLS, &hms(icp.hack));
    }
    let modes: String = ["M1", "M2", "M3", "M4"]
        .iter()
        .zip(icp.iff_modes)
        .filter(|(_, on)| *on)
        .map(|(m, _)| *m)
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    w.text(3, 0, &format!("{modes} {:04}", icp.iff_codes[2]));
    let band = if icp.tacan_x { 'X' } else { 'Y' };
    let t = if icp.tacan_mode == super::icp::TacanMode::Rec { 'R' } else { 'T' };
    w.right(3, COLS, &format!("{t} {:>3}{band}", icp.tacan_chan));
}

/// COM1 (UHF) or COM2 (VHF): the frequency in use, the preset shown and its frequency.
fn com(w: &mut W, uhf: bool) {
    let icp = w.icp;
    let (radio, f, pf, name) = if uhf {
        (&icp.uhf, Field::UhfFreq, Field::UhfPreset, "UHF")
    } else {
        (&icp.vhf, Field::VhfFreq, Field::VhfPreset, "VHF")
    };
    w.centre_title(0, &format!("{name}  ON"));
    w.field(1, 2, 6, f, &mhz(radio.freq));
    w.right(1, COLS, if radio.on_preset { "PRE" } else { "MAN" });
    w.text(3, 2, &format!("PRE {:>2}^", radio.preset));
    w.field(3, 13, 6, pf, &mhz(radio.presets[radio.preset as usize - 1]));
    w.text(4, 2, "NB");
}

impl W<'_> {
    fn centre_title(&mut self, line: usize, s: &str) {
        self.ded.centre(line, s);
    }
}

/// The IFF: on or standby, the codes of modes 1-3 and which modes reply.
fn iff(w: &mut W) {
    let icp = w.icp;
    w.text(0, 1, "IFF");
    w.field_left(0, 6, 4, Field::IffMaster, if icp.iff_on { "ON" } else { "STBY" });
    for (k, (f, code)) in [
        (Field::IffM1, format!("{:02}", icp.iff_codes[0])),
        (Field::IffM2, format!("{:04}", icp.iff_codes[1])),
        (Field::IffM3, format!("{:04}", icp.iff_codes[2])),
    ]
    .into_iter()
    .enumerate()
    {
        let line = k + 1;
        w.text(line, 1, &format!("M{}", k + 1));
        w.field(line, 5, 4, f, &code);
        w.text(line, 11, if icp.iff_modes[k] { "ON" } else { "OFF" });
    }
    w.text(1, 16, "M4");
    w.text(1, 19, if icp.iff_modes[3] { "ON" } else { "OFF" });
    w.text(2, 16, "MC ON");
}

/// LIST and MISC: the pages the keypad calls, its keys' characters in inverse video.
fn menu(w: &mut W, title: &str, rows: [[&str; 4]; 3]) {
    w.ded.centre(0, title);
    for (r, row) in rows.iter().enumerate() {
        for (k, item) in row.iter().enumerate() {
            let col = k * 6;
            if let Some((key, name)) = item.split_at_checked(1) {
                w.ded.put_inverse(r + 1, col, key);
                w.ded.put(r + 1, col + 1, name);
            }
        }
    }
}

/// T-ILS: the TACAN's mode, channel and band; the ILS on or off, its frequency, course and
/// command steering.
fn tils(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 0, "TCN");
    w.field_left(0, 4, 7, Field::TcnMode, icp.tacan_mode.name());
    w.text(0, 14, "ILS");
    w.field_left(0, 18, 3, Field::Ils, if d.ils { "ON" } else { "OFF" });
    w.field_left(1, 13, 8, Field::CmdStrg, if icp.cmd_strg { "CMD STRG" } else { "" });
    w.text(2, 0, "CHAN");
    w.field(2, 6, 3, Field::TcnChan, &icp.tacan_chan.to_string());
    w.text(2, 12, "FRQ");
    w.field(2, 16, 6, Field::IlsFreq, &mhz(icp.ils_freq));
    w.text(3, 0, "BAND");
    w.field_left(3, 6, 4, Field::TcnBand, if icp.tacan_x { "X(0)" } else { "Y(1)" });
    w.text(3, 12, "CRS");
    w.field(3, 16, 4, Field::IlsCrs, &format!("{:03}@", icp.ils_crs));
}

/// ALOW: the radar altitude advisory, the barometric floor and the terrain following's.
fn alow(w: &mut W) {
    let icp = w.icp;
    w.ded.centre(0, "ALOW");
    w.text(1, 1, "CARA ALOW");
    w.field(1, 13, 7, Field::CaraAlow, &format!("{}FT", icp.cara_ft));
    w.text(2, 1, "MSL FLOOR");
    w.field(2, 13, 7, Field::MslFloor, &format!("{}FT", icp.msl_floor_ft));
    w.text(3, 0, "TF ADV (MSL)");
    w.field(3, 13, 7, Field::TfAdv, &format!("{}FT", icp.tf_adv_ft));
}

/// A steerpoint's coordinates, elevation and time over it on lines 1-4 (`fields`: its
/// latitude, longitude, elevation and TOS fields).
fn steer_lines(w: &mut W, d: &DedData, n: usize, f: [Field; 4]) {
    let icp = w.icp;
    let p = d.point(icp, n);
    let (lat, lon) =
        p.map(|p| d.latlon(p)).map_or(("-".into(), "-".into()), |(a, o)| (fmt_lat(a), fmt_lon(o)));
    w.text(1, 3, "LAT");
    w.field(1, 8, 12, f[0], &lat);
    w.text(2, 3, "LNG");
    w.field(2, 8, 12, f[1], &lon);
    let data = icp.steer(n);
    let elev = data.elev_ft.map_or("0FT".to_string(), |e| format!("{e:.0}FT"));
    w.text(3, 2, "ELEV");
    w.field(3, 8, 8, f[2], &elev);
    w.text(4, 3, "TOS");
    w.field(4, 8, 8, f[3], &data.tos.map_or("00:00:00".into(), |t| hms(t as f32)));
}

/// STPT: the steerpoint flown to (AUTO or MAN sequencing), its coordinates, elevation, TOS.
fn stpt(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 4, "STPT");
    w.field(0, 10, 2, Field::StptNum, &d.steer.to_string());
    w.text(0, 13, "^");
    w.right(0, COLS, if icp.stpt_auto { "AUTO" } else { "MAN" });
    steer_lines(w, d, d.steer, [Field::StptLat, Field::StptLng, Field::StptElev, Field::StptTos]);
}

/// CRUS: TOS (the desired time over the steerpoint, its ETA, the ground speed needed), RNG
/// (the fuel left there), HOME (the fuel left at the home steerpoint), EDR (the time to
/// bingo).
fn crus(w: &mut W, d: &DedData) {
    let icp = w.icp;
    let cruise = Cruise::of_sub(icp.sub);
    let mode = match cruise {
        Cruise::Tos => "TOS",
        Cruise::Rng => "RNG",
        Cruise::Home => "HOME",
        Cruise::Edr => "EDR",
    };
    w.text(0, 3, "CRUS");
    w.ded.put_inverse(0, 9, mode);
    let leg = d.point(icp, d.steer).and_then(|p| d.leg(p));
    match cruise {
        Cruise::Tos => {
            steer_number(w, 0, d.steer);
            w.right(1, 9, "SYSTEM");
            w.text(1, 11, &hms(d.time));
            w.right(2, 9, "DES TOS");
            let tos = icp.steer(d.steer).tos.map(|t| t as f32 + icp.delta_tos as f32);
            w.field(2, 11, 8, Field::CrusTos, &tos.map_or("--:--:--".into(), hms));
            w.right(3, 9, "ETA");
            let eta = leg.and_then(|(nm, _)| d.time_to(nm)).map(|s| d.time + s);
            w.text(3, 11, &eta.map_or("--:--:--".into(), hms));
            w.right(4, 9, "REQ G/S");
            let req = leg.zip(tos).and_then(|((nm, _), tos)| {
                let left = (tos - d.time).rem_euclid(86_400.0);
                (left > 1.0).then(|| nm / left * 3600.0)
            });
            w.text(4, 11, &req.map_or("---KTS".into(), |k| format!("{:>3.0}KTS", k.min(999.0))));
        }
        Cruise::Rng => {
            steer_number(w, 0, d.steer);
            w.right(1, 9, "FUEL");
            let fuel = leg.and_then(|(nm, _)| d.time_to(nm)).map(|s| d.fuel_after(s));
            w.text(1, 11, &fuel.map_or("----LBS".into(), |f| format!("{f:.0}LBS")));
            w.right(2, 9, "WIND");
            w.text(2, 11, &format!("{:03.0}@ {:.0}KTS", d.wind.0.rem_euclid(360.0), d.wind.1));
        }
        Cruise::Home => {
            let home = icp.home.unwrap_or(d.landing);
            w.field(0, 20, 2, Field::CrusHome, &home.to_string());
            w.text(0, 23, "^");
            let leg = d.point(icp, home).and_then(|p| d.leg(p));
            w.right(1, 9, "FUEL");
            let fuel = leg.and_then(|(nm, _)| d.time_to(nm)).map(|s| d.fuel_after(s));
            w.text(1, 11, &fuel.map_or("----LBS".into(), |f| format!("{f:.0}LBS")));
            w.right(2, 9, "RNG");
            w.text(2, 11, &leg.map_or("---NM".into(), |(nm, _)| format!("{nm:.0}NM")));
            w.right(3, 9, "OPT ALT");
            w.text(3, 11, "25000FT");
        }
        Cruise::Edr => {
            steer_number(w, 0, d.steer);
            w.right(1, 9, "TO BNGO");
            let left = (d.fuel - d.bingo).max(0.0);
            let s = (d.fuel_flow > 1.0).then(|| left / d.fuel_flow * 3600.0);
            w.text(1, 11, &s.map_or("--:--:--".into(), hms));
            w.right(2, 9, "OPT MACH");
            w.text(2, 11, ".82");
            w.right(3, 9, "WIND");
            w.text(3, 11, &format!("{:03.0}@ {:.0}KTS", d.wind.0.rem_euclid(360.0), d.wind.1));
        }
    }
}

/// TIME: the system time, the hack clock, DELTA TOS, the date.
fn time(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.ded.centre(0, "TIME");
    w.right(1, 9, if d.gps { "GPS SYSTEM" } else { "SYSTEM" });
    w.field(1, 11, 8, Field::SysTime, &hms(d.time));
    w.right(2, 9, "HACK");
    w.field(2, 11, 8, Field::Hack, &hms(icp.hack));
    w.right(3, 9, "DELTA TOS");
    let sign = if icp.delta_tos < 0 { '-' } else { '+' };
    w.field(
        3,
        11,
        9,
        Field::DeltaTos,
        &format!("{sign}{}", hms(icp.delta_tos.unsigned_abs() as f32)),
    );
    w.right(4, 9, "MM/DD/YY");
    let (y, m, day) = d.date;
    w.text(4, 11, &format!("{m:02}/{day:02}/{:02}", y.rem_euclid(100)));
}

/// MARK: the sensor the next markpoint is taken with, and the markpoint shown.
fn mark(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 3, "MARK");
    w.field_left(0, 9, 4, Field::MarkMode, icp.mark_sensor.name());
    let n = super::icp::FIRST_MARK + icp.shown_mark;
    w.right(0, COLS, &format!("{n}^"));
    let m = icp.marks[icp.shown_mark];
    let (lat, lon) = m
        .map(|m| d.latlon((m.east, m.north)))
        .map_or(("-".into(), "-".into()), |(a, o)| (fmt_lat(a), fmt_lon(o)));
    w.text(1, 3, "LAT");
    w.text(1, 8, &lat);
    w.text(2, 3, "LNG");
    w.text(2, 8, &lon);
    w.text(3, 2, "ELEV");
    w.text(3, 8, &m.map_or("0FT".into(), |m| format!("{:.0}FT", m.elev_ft)));
    w.text(4, 2, "SNSR");
    w.text(4, 8, m.map_or("", |m| m.sensor.name()));
}

/// FIX: the sensor the fix is taken with, over the steerpoint; the correction it would make
/// (nm), the accuracies. ENTR takes it.
fn fix(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 4, "FIX");
    w.field_left(0, 9, 4, Field::FixMode, icp.fix_sensor.name());
    steer_number(w, 0, d.steer);
    w.right(1, 9, "STPT");
    w.text(1, 11, &d.steer.to_string());
    w.right(2, 9, "DELTA");
    w.text(2, 11, &d.fix_delta.map_or("---".into(), |nm| format!("{nm:.2}")));
    w.right(3, 9, "SYS ACCUR");
    w.text(3, 11, accuracy(d));
    w.right(4, 9, "GPS ACCUR");
    w.text(4, 11, if d.gps { "HIGH" } else { "N/A" });
}

/// A-CAL: the altitude calibration's way (GPS or the radar altimeter) and the system
/// altitude's error it would take out (ENTR).
fn acal(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 0, "AUTO ACAL");
    w.field_left(0, 11, 3, Field::AcalMode, if icp.acal_gps { "GPS" } else { "RDR" });
    steer_number(w, 0, d.steer);
    w.right(1, 12, "NAV FILTER");
    w.text(1, 13, "AUTO");
    w.right(2, 12, "SYS ACCUR");
    w.text(2, 13, accuracy(d));
    w.right(3, 12, "ALT");
    w.text(3, 13, &format!("{:+.0}FT", d.ins.alt_error));
}

/// The fields a page shows are the ones it has (tests).
#[cfg(test)]
pub fn shows_all_fields(icp: &Icp, d: &DedData) -> bool {
    let n = super::icp::fields(icp.page, icp.sub).len();
    (0..n).all(|k| {
        let mut i = icp.clone();
        i.field = k;
        render(&i, d).text().contains('*')
    })
}

/// DEST: any steerpoint's coordinates, elevation and time over it (DIR), to look at or change.
fn dest(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.text(0, 3, "DEST  DIR");
    w.field(0, 15, 2, Field::DestNum, &icp.dest.to_string());
    w.text(0, 18, "^");
    steer_lines(w, d, icp.dest, [Field::DestLat, Field::DestLng, Field::DestElev, Field::DestTos]);
}

/// BINGO: the bingo fuel set, the fuel now.
fn bingo(w: &mut W, d: &DedData) {
    w.ded.centre(0, "BINGO");
    w.right(2, 9, "SET");
    w.field(2, 11, 8, Field::Bingo, &format!("{:.0}LBS", d.bingo));
    w.right(3, 9, "TOTAL");
    w.text(3, 11, &format!("{:.0}LBS", d.fuel));
}

/// VIP (to the target, and on SEQ to the pop-up point) and VRP (the target to the reference
/// point, and to the pop-up point): the reference's steerpoint, its true bearing, range and
/// elevation.
fn vip(w: &mut W, vip: bool) {
    let icp = w.icp;
    let title = match (vip, icp.sub) {
        (true, 0) => "VIP-TO-TGT",
        (true, _) => "VIP-TO-PUP",
        (false, 0) => "TGT-TO-VRP",
        (false, _) => "TGT-TO-PUP",
    };
    w.ded.put_inverse(0, 7, title);
    let (n, brg, rng, elev) = if vip {
        (icp.vip, icp.vip_brg, icp.vip_rng_nm, icp.vip_elev_ft)
    } else {
        (icp.vrp, icp.vrp_brg, icp.vrp_rng_nm, icp.vrp_elev_ft)
    };
    let f = if vip {
        [Field::VipNum, Field::VipBrg, Field::VipRng, Field::VipElev]
    } else {
        [Field::VrpNum, Field::VrpBrg, Field::VrpRng, Field::VrpElev]
    };
    w.right(1, 9, if vip { "VIP" } else { "TGT" });
    w.field(1, 11, 2, f[0], &n.to_string());
    w.text(1, 14, "^");
    w.right(2, 9, "TBRG");
    w.field(2, 11, 6, f[1], &format!("{brg:.1}@"));
    w.right(3, 9, "RNG");
    w.field(3, 11, 8, f[2], &format!("{rng:.1}NM"));
    w.right(4, 9, "ELEV");
    w.field(4, 11, 8, f[3], &format!("{elev:.0}FT"));
}

/// The system's accuracy as the pages show it: HIGH within 300 m, MED within 1 km, LOW beyond,
/// NO NAV without it.
fn accuracy(d: &DedData) -> &'static str {
    match d.ins.nav {
        None => "NO NAV",
        Some(_) => match d.ins.error.length() {
            e if e < 300.0 => "HIGH",
            e if e < 1000.0 => "MED",
            _ => "LOW",
        },
    }
}

/// NAV: the navigation system's accuracy, the GPS's.
fn nav(w: &mut W, d: &DedData) {
    w.ded.centre(0, "NAV STATUS");
    w.right(1, 11, "SYS ACCUR");
    w.text(1, 13, accuracy(d));
    w.right(2, 11, "GPS ACCUR");
    w.text(2, 13, if d.gps { "HIGH" } else { "N/A" });
    w.right(3, 11, "MSN DUR");
    w.text(3, 13, "14 DAYS");
    w.right(4, 11, "KEY");
    w.text(4, 13, if d.gps { "VALID" } else { "-" });
}

/// MAN: the manual gunsight's target wingspan and range.
fn man(w: &mut W) {
    let icp = w.icp;
    w.ded.centre(0, "MAN");
    w.right(1, 9, "WSPAN");
    w.field(1, 11, 5, Field::ManWspan, &format!("{}FT", icp.man_wspan));
    w.right(2, 9, "RNG");
    w.field(2, 11, 7, Field::ManRng, &format!("{}FT", icp.man_rng));
}

/// INS: the alignment's minutes and status number (RDY steady from 70, flashing at 10), the
/// position it aligns from (to enter or confirm), its altitude and true heading, the ground
/// speed.
fn ins(w: &mut W, d: &DedData) {
    let icp = w.icp;
    let ins = &d.ins;
    w.text(0, 0, "INS");
    if d.ins_knob == super::power::InsKnob::Off {
        w.text(0, 5, "OFF");
    } else {
        w.text(0, 5, &format!("{:04.1}/{:02}", ins.elapsed / 60.0, ins.status.min(99)));
        if ins.interrupted {
            w.text(0, 15, "INTRP");
        } else if let Some(flash) = ins.ready()
            && (!flash || d.blink)
        {
            w.text(0, 15, "RDY");
        }
    }
    w.right(0, COLS, "^");
    let (lat, lon) = d
        .ins_own
        .map(|p| d.latlon(p))
        .map_or(("-".into(), "-".into()), |(a, o)| (fmt_lat(a), fmt_lon(o)));
    w.text(1, 0, "LAT");
    w.field(1, 5, 12, Field::InsLat, &lat);
    w.text(2, 0, "LNG");
    w.field(2, 5, 12, Field::InsLng, &lon);
    w.text(3, 0, "SALT");
    w.field(3, 5, 8, Field::InsSalt, &format!("{:.0}FT", icp.ins_salt.unwrap_or(d.alt_ft)));
    w.text(4, 0, "THDG");
    w.field(
        4,
        5,
        6,
        Field::InsThdg,
        &format!("{:.1}@", icp.ins_thdg.unwrap_or(d.heading).rem_euclid(360.0)),
    );
    w.right(4, COLS, &format!("G/S{:>4.0}", d.gs));
}

/// DLNK: the datalink's network status (P1), its own flight (P2), its participants (P3).
fn dlnk(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.right(0, COLS, &format!("P{}", icp.sub + 1));
    match icp.sub {
        0 => {
            w.text(0, 5, "NET STATUS");
            w.right(1, 11, "GPS TIME");
            w.text(1, 13, "ON");
            w.right(2, 11, "TIME");
            w.text(2, 13, &hms(d.time));
            w.right(3, 11, "NTR");
            w.text(3, 13, "OFF");
            w.right(4, 11, "SYNC");
            w.text(4, 13, "FINE");
        }
        1 => {
            w.text(0, 5, "INTRAFLIGHT");
            w.text(1, 1, "OWN  #1  TDOA");
            w.text(2, 1, "#2 00202  #3 00203");
            w.text(3, 1, "#4 00204  COMM VHF");
            w.text(4, 1, "XMT 00201  DATA 16K");
        }
        _ => {
            w.text(0, 5, "TEAM");
            w.text(1, 1, "#5 00205  #6 00206");
            w.text(2, 1, "#7 00207  #8 00208");
            w.text(4, 1, "FILL  DEFAULT");
        }
    }
}

/// CMDS: the bingo counts and calls (BINGO), the shown program's chaff (CHAFF) and flares
/// (FLARE) on SEQ.
fn cmds(w: &mut W, d: &DedData) {
    let icp = w.icp;
    let on = |b: bool| if b { "ON" } else { "OFF" };
    w.text(0, 3, "CMDS");
    if icp.sub == 0 {
        w.text(0, 9, "BINGO");
        w.text(1, 1, "CH");
        w.field(1, 5, 2, Field::ChBingo, &icp.chaff_bingo.to_string());
        w.text(1, 9, &format!("({:>3})", d.chaff));
        w.text(2, 1, "FL");
        w.field(2, 5, 2, Field::FlBingo, &icp.flare_bingo.to_string());
        w.text(2, 9, &format!("({:>3})", d.flares));
        w.right(1, 20, "FDBK");
        w.field_left(1, 21, 3, Field::Fdbk, on(icp.cmds_fdbk));
        w.right(2, 20, "REQCTR");
        w.field_left(2, 21, 3, Field::Reqctr, on(icp.cmds_reqctr));
        w.right(3, 20, "BINGO");
        w.field_left(3, 21, 3, Field::CmdsBingo, on(icp.cmds_bingo));
        return;
    }
    let flare = icp.sub == 2;
    w.text(0, 9, if flare { "FLARE" } else { "CHAFF" });
    w.right(0, COLS, &format!("PRGM{:>2}^", icp.cmds_shown));
    let p = icp.programs[(icp.cmds_shown.clamp(1, 6) - 1) as usize];
    let b = if flare { p.flare } else { p.chaff };
    w.right(1, 9, "BQ");
    w.field(1, 11, 5, Field::Bq, &b.bq.to_string());
    w.right(2, 9, "BI");
    w.field(2, 11, 6, Field::Bi, &format!("{:.3}", b.bi));
    w.right(3, 9, "SQ");
    w.field(3, 11, 5, Field::Sq, &b.sq.to_string());
    w.right(4, 9, "SI");
    w.field(4, 11, 6, Field::Si, &format!("{:.2}", b.si));
    w.right(4, COLS, &format!("KNOB {}", icp.cmds_prgm));
}

/// MODE: the master mode to go to with ENTR.
fn mode(w: &mut W) {
    let icp = w.icp;
    w.text(1, 6, "MODE");
    w.field_left(1, 12, 3, Field::ModeSel, if icp.mode_ag { "A-G" } else { "A-A" });
}

/// INTG: the interrogator's modes and codes.
fn intg(w: &mut W) {
    let icp = w.icp;
    w.ded.centre(0, "SCAN INTG");
    w.text(1, 1, &format!("M1 :{:02}", icp.iff_codes[0]));
    w.text(2, 1, &format!("M2 :{:04}", icp.iff_codes[1]));
    w.text(3, 1, &format!("M3 :{:04}", icp.iff_codes[2]));
    w.text(1, 13, "M4 :(6)");
    w.text(2, 13, "TMAN (7)");
    w.text(3, 13, "DCPL (9)");
}

/// CORR: the HUD's and the sensors' corrections (none).
fn corr(w: &mut W) {
    w.ded.centre(0, "CORR");
    w.right(1, 11, "HUD");
    w.text(1, 13, "0.0  0.0");
    w.right(2, 11, "LEFT HDPT");
    w.text(2, 13, "0.0  0.0");
    w.right(3, 11, "RIGHT HDPT");
    w.text(3, 13, "0.0  0.0");
}

/// MAGV: the magnetic variation, found by the system (AUTO).
fn magv(w: &mut W, d: &DedData) {
    w.ded.centre(0, "MAGV  AUTO");
    let h = if d.magvar < 0.0 { 'W' } else { 'E' };
    w.ded.centre(2, &format!("{h} {:.1}@", d.magvar.abs()));
}

/// OFP: the computers' programs.
fn ofp(w: &mut W) {
    w.ded.centre(0, "OFP");
    for (k, (a, b)) in
        [("UFC  P07A", "MFDS P07A"), ("SMS  P07B", "FCR  6K1A"), ("FCC  P07A", "INS  0400")]
            .into_iter()
            .enumerate()
    {
        w.text(k + 1, 1, a);
        w.text(k + 1, 13, b);
    }
}

/// INSM: the inertial system's memory (its last alignment stored).
fn insm(w: &mut W) {
    w.ded.centre(0, "INSM");
    w.text(1, 1, "STORED HDG");
    w.right(1, COLS - 1, "VALID");
    w.text(2, 1, "LAST ALIGN");
    w.right(2, COLS - 1, "NORM");
}

/// LASR: the targeting pod's laser code, the laser spot tracker's, the lasing time.
fn lasr(w: &mut W) {
    let icp = w.icp;
    w.ded.centre(0, "LASR");
    w.right(1, 11, "TGP CODE");
    w.field(1, 13, 4, Field::LasrTgp, &icp.laser_tgp.to_string());
    w.right(2, 11, "LST CODE");
    w.field(2, 13, 4, Field::LasrLst, &icp.laser_lst.to_string());
    w.text(3, 1, "A-G: CMBT  A-A: TRNG");
    w.right(4, 11, "LASER ST");
    w.field(4, 13, 3, Field::LasrTime, &icp.laser_time.to_string());
    w.text(4, 17, "SEC");
}

/// GPS: the receiver's state.
fn gps(w: &mut W, d: &DedData) {
    w.ded.centre(0, "GPS");
    w.right(1, 11, "STATUS");
    w.text(1, 13, if d.gps { "NAV" } else { "INIT" });
    w.right(2, 11, "KEYS");
    w.text(2, 13, "VALID");
    w.right(3, 11, "SATS");
    w.text(3, 13, "8");
}

/// BULL: the bullseye's steerpoint, whether it is shown, the aircraft from it.
fn bull(w: &mut W, d: &DedData) {
    let icp = w.icp;
    w.ded.centre(0, "BULLSEYE");
    w.field_left(1, 2, 4, Field::BullOn, "BULL");
    w.text(1, 8, if icp.bull_on { "ON" } else { "OFF" });
    let n = if icp.bull == 0 { d.landing } else { icp.bull };
    w.right(2, 9, "STPT");
    w.field(2, 11, 2, Field::BullNum, &n.to_string());
    w.text(2, 14, "^");
    // The aircraft's bearing and range from the bullseye.
    let from = d.point(icp, n).zip(d.own).map(|(b, o)| {
        let (de, dn) = (o.0 - b.0, o.1 - b.1);
        (de.atan2(dn).to_degrees().rem_euclid(360.0), de.hypot(dn) / 1852.0)
    });
    w.right(3, 9, "OWN");
    w.text(3, 11, &from.map_or("---@  --NM".into(), |(b, r)| format!("{b:03.0}@ {r:>3.0}NM")));
}

/// HMCS: its display settings (DISPLAY) and its alignment (ALIGN, on SEQ).
fn hmcs(w: &mut W) {
    let icp = w.icp;
    w.right(0, COLS, "^");
    let on = |b: bool| if b { "ON" } else { "OFF" };
    if icp.sub == 0 {
        w.text(0, 2, "HMCS DISPLAY");
        w.text(1, 1, "HUD BLNK");
        w.field_left(1, 12, 4, Field::HudBlnk, on(icp.hud_blnk));
        w.text(2, 1, "CKPT BLNK");
        w.field_left(2, 12, 4, Field::CkptBlnk, on(icp.ckpt_blnk));
        w.text(3, 1, "DECLUTTER");
        w.field_left(3, 12, 4, Field::Declutter, &format!("LVL{}", icp.declutter));
        w.text(4, 1, "RWR DSPLY");
        w.field_left(4, 12, 4, Field::RwrDsply, on(icp.rwr_dsply));
    } else {
        use super::icp::AlignStage as S;
        w.text(0, 2, "HMCS ALIGN");
        let stage = icp.hmcs.stage;
        // Each step on its line: the one under way selected (M-SEL steps on), the done ones OK.
        let steps = [(S::Coarse, "COARSE"), (S::AzEl, "AZ/EL"), (S::Roll, "ROLL")];
        let at = steps.iter().position(|s| s.0 == stage);
        for (k, (_, name)) in steps.iter().enumerate() {
            let line = k + 1;
            if at == Some(k) || (at.is_none() && k == 0) {
                w.field_left(line, 2, 6, Field::HmcsAlign, name);
            } else {
                w.text(line, 2, name);
            }
            let done = stage == S::Done || at.is_some_and(|a| k < a);
            let state = if done {
                "OK"
            } else if at == Some(k) {
                if k == 0 { "LOOK AT HUD" } else { "SLEW" }
            } else {
                ""
            };
            w.text(line, 11, state);
        }
    }
}
