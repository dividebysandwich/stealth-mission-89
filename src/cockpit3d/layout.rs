//! Instrument panel layouts: the faces drawn into the instrument atlas (lamps, readouts,
//! labels, bezel buttons), which of them are buttons, and the displays.
//!
//! The cockpit model (`model`, the Blender files) places the faces; their rectangles here set
//! each face's size in the atlas. The classic panel's (`classic`, the DOS-era arrangement
//! with the 77x60 MFDs) are in 320x200 screen pixels, where the faces were in its picture.
//!
//! The F-117A's modern panel (`modern`) and the F-16's (`f16`) are not on that plane: their
//! rectangles are millimetres on their own panels (x right, y down from the panel's centre).
//! Nor are the helicopters' (`uh60_panel`, the modern faces rearranged). Their models are generated from
//! these layouts (`tools/models/build_cockpit_f117.py`, `build_cockpit_f16.py`,
//! `build_cockpit_ah1z.py`, `build_cockpit_tornado.py`,
//! `build_cockpit_a10.py`, `build_cockpit_rah66.py`, `build_cockpit_av8b.py`, `build_cockpit_oh58.py`, `build_cockpit_ch47.py`, `build_cockpit_f22.py`, `build_cockpit_c5.py`, `build_cockpit_c130.py`, `build_cockpit_ah64.py`, `build_cockpit_ah64_cpg.py`, `build_cockpit_mh60r.py`, `build_cockpit_fa18e.py`, `build_cockpit_ea18g_ewo.py`, `build_cockpit_a6.py` (the A-6's two cockpits, `a6_layout`), `build_cockpit_f111.py` (the F-111F's two, `f111_layout`), `build_cockpit_f4e.py` (the F-4E's two, `f4e_layout`) and `build_cockpit_f14.py` (the F-14's two, `f14_layout`) read `assets-src/blend/cockpit_<name>_layout.json`, which a test keeps
//! in step with the layouts).

use crate::input::Action;
use crate::mfd::{LeftMfd, MfdSide, OSB_COUNT};
use crate::panel::{LampId, LedId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelStyle {
    Classic,
    Modern,
    F16,
    /// The AH-1Z's: the helicopters' panel narrowed to a tandem cockpit.
    Ah1z,
    /// The Tornado GR4's front cockpit after the ASSTA display upgrade: round instruments
    /// round the pilot's one head-down display (the left MFD), the terrain following radar's
    /// E-scope top left, the square radar warning display top right.
    Tornado,
    /// The A-10C's: two MFDs either side of the large attitude indicator.
    A10,
    /// The RAH-66's glass cockpit: two large MFDs side by side, a portrait multipurpose display
    /// outboard of each (warnings left, engines right), the keyboard under them.
    Rah66,
    /// The AV-8B Night Attack's: two MFDs either side of the up-front controller.
    Av8b,
    /// The OH-58D's pilot's (right) seat: side by side, one wide panel with a pair of MFDs in
    /// front of each seat either side of the standby instruments (the pilot's the left and
    /// right MFDs, the gunner's the third and fourth), the CDU down the pedestal; no HUD.
    Oh58,
    /// The CH-47F's: side by side, one wide panel with two MFDs in front of each pilot (the
    /// copilot's dark) and a large engine display between them.
    Ch47,
    /// The F-22A's glass cockpit: the large centre MFD with a smaller one either side and one
    /// under it, the up-front controller under the HUD between its two up-front displays.
    F22,
    /// The C-5M's flight deck: side by side, the pilot's two MFDs and two more between the
    /// pilots (the engines and the HSI) on one wide panel, the copilot's dark; a yoke.
    C5,
    /// The AC-130's flight deck (a C-130J's): side by side, each pilot's outboard attitude
    /// display (the copilot's dark) and the two MFDs between them on one narrow panel; a yoke.
    C130,
    /// The AH-64D's pilot's (rear) cockpit: two MFDs side by side under the up-front display
    /// and the warning lights, a centre cyclic.
    Ah64,
    /// The AH-64D's copilot/gunner's (front) cockpit: a low panel with the TEDAC's display
    /// (the third MFD) between the two MFDs, its hand grips under it; a side-stick cyclic.
    Ah64Cpg,
    /// The OH-58D's copilot/gunner's (left) seat: the pilot's panel, the gunner's pair of MFDs
    /// his left and right ones, the pilot's his third and fourth.
    Oh58Cpg,
    /// The RAH-66's copilot/gunner's (rear) cockpit: the pilot's panel with two enlarged MFDs
    /// (no TEDAC), the multipurpose displays outboard of them.
    Rah66Cpg,
    /// The MH-60R's pilot's (right) seat: side by side, four MFDs across the panel, a pair in
    /// front of each seat (the pilot's the left and right MFDs, the copilot's the third and
    /// fourth), the caution/advisory panel and standby instruments between them; the two
    /// flight management keyboards and the AFCS panel on the centre console.
    Mh60r,
    /// The F/A-18E's: the two DDIs high either side of the up-front controller (one glass
    /// touchscreen) under the HUD, the large centre display under it with the integrated
    /// fuel/engine indicator (panel windows, not an MFD) lower left of it and the standby
    /// instruments right; a centre stick.
    Fa18e,
    /// The EA-18G's electronic warfare officer's (rear) cockpit: the up-front controller's
    /// touchscreen high on the centre line, the large centre display (the third MFD) under it,
    /// the two DDIs lower either side of it; no HUD, a centre stick and throttles (unused).
    Ea18gEwo,
    /// The A-6's pilot's (left) seat: side by side, one wide panel across both seats. No MFDs:
    /// the vertical display indicator (VDI) over the horizontal display's round scope (PHD),
    /// round instruments and the engines' vertical tapes round them, the pilot's control box
    /// with its square pushbuttons; the armament and mode panels between the seats
    /// (`a6_layout`).
    A6,
    /// The A-6's bombardier/navigator's (right) seat: the same panel from his side, the direct
    /// view radar indicator (DVRI) in front of him with the sensor scope beside it, the radar
    /// controls under it and the computer keyboard on the pedestal between his knees.
    A6Bn,
    /// The F-14B's pilot's (front) cockpit: no MFDs: the vertical display indicator (VDI) over
    /// the horizontal situation display (HSD) in the middle of the panel, the round flight
    /// instruments either side, the ACM panel over them, the engine tapes under them and the
    /// DISPLAYS panel with its steering pushbuttons low on the right; a centre stick
    /// (`f14_layout`).
    F14,
    /// The F-14B's radar intercept officer's (rear) cockpit: the detail data display (DDD) with
    /// the radar's controls round it high on the panel, the large round tactical information
    /// display (TID) under it, the armament, ECM and LANTIRN panels either side; no flight
    /// controls, the hand controller on the right console.
    F14Rio,
    /// The Tornado GR4's weapon systems officer's (rear) cockpit after the ASSTA display
    /// upgrade: three large MFDs across the panel (the third between the left and right ones)
    /// and a smaller one (the fourth) under it; no HUD, no flight controls, his hand
    /// controller on a centre pedestal.
    TornadoWso,
    /// The F-111F's pilot's (left) seat after the avionics upgrade: side by side, one wide panel
    /// across both seats. The ball attitude indicator between the two vertical tape
    /// instruments with the engines' round instruments right of them, the terrain following
    /// radar's round scope and the radar warning scope top centre, an F-16 display under them
    /// (the left MFD), the large attack radar / targeting display (the third MFD) before the
    /// right seat with the other F-16 display (the right MFD) under it (`f111_layout`).
    F111,
    /// The F-111F's weapon systems officer's (right) seat: the same panel from his side; no HUD,
    /// his own centre stick slews the sensor of interest.
    F111Wso,
    /// The F-4E Phantom II's pilot's (front) cockpit: analog, the radar scope (the left MFD)
    /// top centre under the gunsight's combiner, the round flight and engine instruments round
    /// it (`f4e_layout`).
    F4e,
    /// The F-4E's weapon systems officer's (rear) cockpit: his large radar scope (the left MFD,
    /// also the Pave Spike's picture), his smaller flight instruments; no HUD, the antenna hand
    /// controller on the right console slews the sensor of interest.
    F4eWso,
    /// The F-15E Strike Eagle's pilot's (front) cockpit: the up-front control (the DED) top
    /// centre under the HUD between the two green MPDs (the left and right MFDs), the colour
    /// MPCD (the third) under it, the standby instruments, the engine monitor display and the
    /// fuel quantity round them (`f15e_layout`).
    F15e,
    /// The F-15E's weapon systems officer's (rear) cockpit: four displays across the panel, the
    /// colour MPCDs outboard (the third left, the fourth right) of the green MPDs (the left and
    /// right MFDs), the standby instruments under them, his up-front control low on the right
    /// (`f15e_wso_layout`); a stick and throttles, his hand controllers on the consoles.
    F15eWso,
    /// The F-35C Lightning II's: the panoramic cockpit display (one touchscreen across the
    /// panel, its portals, `crate::f35`), the square standby flight display under it in
    /// the centre column, no HUD (the helmet draws its symbols), a side stick (`f35c_layout`).
    F35c,
    /// The Rafale C's: the head-level display under the HUD between the two lateral touch
    /// displays, the small touch menu and fuel screens left, the standby attitude display
    /// right; a side stick (`rafale_layout`).
    Rafale,
    /// The Eurofighter Typhoon's: three MHDDs whose bezel keys carry the pages' legends on
    /// their dot-matrix displays, the up-front display and the engine and fuel panel under the
    /// HUD, the glare shield's and the keypad's keys; a centre stick (`typhoon_layout`).
    Typhoon,
    /// The HMMWV M1151's driver's seat: a truck's dashboard, its gauges, switches and levers
    /// modelled (`tools/models/build_cockpit_humvee.py`) and moved by `cockpit3d::vehicle`; one
    /// display with its buttons, no HUD.
    Humvee,
}

/// The colour of a cockpit's instrument and flood lighting at night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightLight {
    /// Red: the cockpits from before night vision goggles (the instruments backlit red, red
    /// floods).
    Red,
    /// Night vision imaging system green (NVIS Green A): the goggle-compatible cockpits.
    NvisGreen,
}

impl PanelStyle {
    /// The colour the cockpit is lit in at night (an air defence console's room has its own
    /// lamp, see `super::choice`).
    pub fn night_light(self) -> NightLight {
        use PanelStyle::*;
        match self {
            // The F-117A, the A-6, the F-111F, the F-14B (red instrument and console lights)
            // and the F-4E.
            Classic | Modern | A6 | A6Bn | F111 | F111Wso | F14 | F14Rio | F4e | F4eWso => {
                NightLight::Red
            }
            // Goggle-compatible: the F-16, the F/A-18E and EA-18G, the F-22A, the A-10C, the
            // AV-8B Night Attack, the Tornado GR4, the helicopters, the C-5M and the C-130J.
            F16 | Fa18e | Ea18gEwo | F22 | A10 | Av8b | Tornado | TornadoWso | Ah1z | Ah64
            | Ah64Cpg | Rah66 | Rah66Cpg | Oh58 | Oh58Cpg | Ch47 | Mh60r | C5 | C130 | F15e
            | F15eWso | F35c | Rafale | Typhoon => NightLight::NvisGreen,
            // The HMMWV's dashboard: its gauges lit green as its NVG-compatible lighting.
            Humvee => NightLight::NvisGreen,
        }
    }
}

/// The Tornado pilot's knee panels' parts of his layout (built sloping down from the panel's
/// foot, tools/models/build_cockpit_tornado.py): the left one's and the right one's.
pub const TORNADO_LEFT_KNEE: PxRect = rect(-1000.0, 0.0, 120.0, 200.0);
pub const TORNADO_RIGHT_KNEE: PxRect = rect(880.0, 0.0, 120.0, 200.0);

/// A rectangle in panel pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PxRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> PxRect {
    PxRect { x, y, w, h }
}

impl PxRect {
    #[cfg(test)]
    fn overlaps(&self, o: &PxRect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

/// What a pushable control does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Action(Action),
    /// Select a HUD mode (0 NAV, 1 AIR, 2 GND) by cycling.
    HudMode(u8),
    /// Select a left MFD page.
    LeftPage(LeftMfd),
    /// Next tracking camera direction.
    CamCycle,
    /// Time acceleration on / off.
    TimeToggle,
    /// An MFD bezel button (its function depends on the page, `mfd::osb`).
    Osb(MfdSide, u8),
    /// A button of an air defence console (`station`).
    Console(ConsoleKey),
    /// A control of the A-6's cockpits (`intruder`): a square pushbutton that latches in turned
    /// 45 degrees, a switch, a knob or a key.
    Intruder(crate::intruder::Key),
    /// A control of the F-14's cockpits (`tomcat`): the A-6's pushbuttons, a lit pushbutton, a
    /// switch, a knob, a key or a thumbwheel.
    Tomcat(crate::tomcat::Key),
    /// A control of the F-4E's cockpits (`phantom`): a knob, a switch, a lit pushbutton, a
    /// station select button or a key.
    Phantom(crate::phantom::Key),
    /// An F-15E up-front control's key (`strike_eagle::ufc`).
    StrikeEagle(crate::strike_eagle::ufc::Key),
    /// A display command from a panel cap instead of a bezel button (the F-4E's radar scopes:
    /// their mode buttons, the radar's standby).
    Mfd(crate::mfd::MfdCmd),
    /// A button of the A-10C's digital clock (`warthog::Clock`).
    A10Clock(crate::warthog::ClockKey),
    /// A key of the F/A-18E's and EA-18G's integrated fuel/engine indicator (`ifei`).
    Ifei(crate::ifei::Key),
    /// A key of the Typhoon's cockpit (`typhoon::keys`): an MHDD's or one round the panel.
    Typhoon(crate::typhoon::Key),
    /// A control of the F-16's integrated control panel (`viper`).
    Viper(crate::viper::Key),
    /// A cold start switch of another type (`cold`: the A-10C's power and start panels).
    Cold(crate::cold::Key),
}

/// The buttons of an air defence console or the drone command center's (`Console(Fire)`,
/// `Console(Launcher, 2)` in the model).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleKey {
    /// The board's tabs: the track list, the site's status.
    Tracks,
    Site,
    /// Lock the selected track, drop the lock.
    Lock,
    Drop,
    /// Missile guidance for the next shots.
    Guided,
    Semi,
    /// A missile (Patriot) or a burst (Gepard) at the lock.
    Fire,
    /// Fire from this launcher next (1..3; again: the readiest).
    Launcher(u8),
    /// Refill this launcher (1..3; the Gepard: 1).
    Refill(u8),
    /// The camera: thermal / colour, zoom.
    Flir,
    ZoomIn,
    ZoomOut,
    /// The scope's range.
    RangeIn,
    RangeOut,
    /// Leave the console (back to the Ops screen).
    Leave,
    /// To the other seat: a ground vehicle's driver's and gunner's (`gunner`).
    Seat,
    /// A ground vehicle's driver's vision enhancer let down before him, or folded up (`gunner`).
    Dve,
    /// The radar on / off (off: silent against anti-radiation missiles, no lock).
    Radar,
    /// Drone command center: the drone on its route again, flown by hand; its camera held on
    /// the ground point at its crosshair, back ahead and down.
    Auto,
    Manual,
    Track,
    Slave,
    /// Drone command center: the camera between the TGP and the forward-looking FLIR.
    View,
    /// Gunner's console: the gun laid next (1 the 40 mm, 2 the 105 mm).
    Gun(u8),
    /// The MH-60R sensor operator's console (`asw`): its page (0 sonar, 1 weapons, 2 map).
    AswPage(u8),
    /// Drop a sonobuoy (1 DIFAR, 2 DICASS, 3 BT).
    Buoy(u8),
    /// The selected sensor pings / goes active or passive.
    Ping,
    /// Lower or raise the dipping sonar, its depth (1 shallower, 2 deeper).
    Dip,
    Depth(u8),
    /// The selected sensor's sound in the headset.
    Audio,
    /// The MAD towed body out or in; a mark where the aircraft is.
    Mad,
    Mark,
    /// The torpedo release armed; the torpedo away.
    Arm,
    Release,
}

/// A face drawn into the instrument atlas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Elem {
    /// A lamp, with an optional label replacing the standard one.
    Lamp(LampId, Option<&'static str>),
    Led(LedId),
    /// EMV / EGR / EAR gauge.
    Gauge,
    /// Text (lines separated by '\n'), foreground and background colour.
    Label(&'static str, u8, u8),
    /// A soft key drawn on a touchscreen (the F/A-18E's up-front controller): its legend in a
    /// green outline on the dark glass, glowing as the screen does.
    SoftKey(&'static str),
    /// An arrow glyph, foreground and background colour.
    Arrow(Arrow, u8, u8),
    /// Yellow and black warning stripes.
    Hazard,
    /// Landing gear lights: an aircraft outline with a green lamp at each wheel, lit with the
    /// gear down.
    GearLights,
    /// A round needle instrument (F-16).
    Dial(Dial),
    /// An A-6 control's face (`intruder::draw_control`): a pushbutton's cap, a switch's plate,
    /// a knob's top, a key with its legend.
    Control(crate::intruder::Key),
    /// An A-6 advisory light and counter (`intruder`).
    Light(crate::intruder::Light),
    Readout(crate::intruder::Readout),
    /// An F-14 control's face (`tomcat::draw_control`), its lights and readouts.
    Tomcat(crate::tomcat::Key),
    TomcatLight(crate::tomcat::Light),
    TomcatReadout(crate::tomcat::Readout),
    /// An F-4E control's face (`phantom::draw_control`), a knob's legend plate round it, its
    /// lights and counters.
    Phantom(crate::phantom::Key),
    PhantomPlate(crate::phantom::Key),
    PhantomLight(crate::phantom::Light),
    PhantomReadout(crate::phantom::Readout),
    /// An A-10C face (`warthog`): the digital clock, the countermeasures set control's windows,
    /// the UHF repeater.
    A10(crate::warthog::Face),
    /// An F-15E face drawn live (the engine monitor display).
    StrikeEagle(crate::strike_eagle::Face),
    /// A window of the F/A-18E's and EA-18G's integrated fuel/engine indicator (`ifei`).
    Ifei(crate::ifei::Face),
    /// A Typhoon key's dot-matrix face (`typhoon::keys`).
    Typhoon(crate::typhoon::Key),
    /// An F-16 panel's whole plate with its engraved legends (`viper::plates`), its switches
    /// and knobs standing on it.
    ViperPlate(crate::viper::plates::Plate),
    /// An F-16 light of its electrics and engine start (`viper::start`).
    ViperLight(crate::viper::start::Light),
    /// A cold start panel's whole plate with its engraved legends (`cold::plates`), its
    /// switches standing on it.
    ColdPlate(crate::cold::plates::Plate),
    /// A cold start panel's light (`cold::Light`).
    ColdLight(crate::cold::Light),
    /// The HMMWV's GPS receiver's screen (AN/PSN-13 DAGR, `vehicle::draw_dagr`).
    Dagr,
}

/// The glyphs of `Elem::Arrow`: the four directions and the arrow back (reset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Up,
    Down,
    Left,
    Right,
    Return,
}

/// The F-16's needle instruments: flight instruments round the attitude indicator and HSI (the
/// AOA and vertical velocity indicators are vertical tapes), engine instruments and fuel on
/// the right, the clock on the right console.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dial {
    Airspeed,
    Altimeter,
    Aoa,
    Vvi,
    Rpm,
    Ftit,
    Oil,
    Nozzle,
    Fuel,
    /// Local time, 12-hour face.
    Clock,
    /// A V/STOL type's nozzle angle down from aft (degrees, `Aircraft::nozzle`; the AV-8B's).
    NozzleAngle,
    /// The A-6's: the Mach / airspeed indicator (knots round the face, the Mach number in its
    /// window), the radar altimeter (0 to 5000 ft, spread out low down), the accelerometer, the
    /// turn and slip indicator, the rate of climb indicator and the angle of attack indicator
    /// (units), all round; the slip ball under the vertical display.
    Mach,
    RadarAlt,
    GMeter,
    TurnSlip,
    Climb,
    AoaUnits,
    Slip,
    /// The A-6's engine instruments: a pair of vertical tapes each, the left engine's and the
    /// right one's (RPM %, exhaust gas temperature, fuel flow, oil pressure).
    TapeRpm,
    TapeEgt,
    TapeFlow,
    TapeOil,
    /// The F-117A's engine instruments (`panel::draw_engine_counters`): both engines' core
    /// speed, exhaust gas temperature, fuel flow, fan speed and oil pressure in counters.
    Engines,
    /// The F-117A's fuel quantity indicator: the total on a needle and a counter, the bingo
    /// fuel in a counter.
    FuelQuantity,
    /// The F-14's wing sweep indicator: a vertical scale of 20 to 68 degrees, the wing's sweep
    /// on a pointer, the sweep commanded (the schedule's, or the handle's) on a second one.
    Sweep,
    /// The F-14's angle of attack indicator: a vertical scale of 0 to 30 units, 30 at the top.
    AoaTape,
    /// The F-14 RIO's antenna elevation indicator: a vertical scale of -60 to +60 degrees, the
    /// antenna's elevation set (the keys and the thumbwheel's) and where it scans (the bars kept
    /// inside the gimbals).
    AntennaEl,
    /// The Tornado's engine instruments, a round one for each engine (0 the left, 1 the right):
    /// the high pressure spool's speed (%), the turbine blade temperature (degrees C) and the
    /// nozzle's opening (%).
    EngRpm(u8),
    EngTbt(u8),
    EngNozzle(u8),
    /// The F-111's airspeed / Mach indicator: vertical tapes moving behind a fixed index line
    /// (angle of attack, Mach number, airspeed) over the Mach and knots counters
    /// (`panel::draw_speed_tapes`).
    SpeedTapes,
    /// The F-111's altitude / vertical velocity indicator: the vertical velocity's tape and the
    /// altitude's fine and coarse ones behind the index line, over the altitude's counter
    /// (`panel::draw_alt_tapes`).
    AltTapes,
    /// The F-4E's engine instruments, a round one for each engine (0 the left, 1 the right):
    /// the exhaust gas temperature (degrees C) and the fuel flow (lb/h).
    EngEgt(u8),
    EngFlow(u8),
    /// The A-10C's engine monitoring instruments besides the core speed (`EngRpm`), the
    /// interstage turbine temperature (`EngTbt`) and the fuel flow (`EngFlow`): each engine's
    /// fan speed (%) and oil pressure (psi), the APU's speed (%) and exhaust gas temperature
    /// (degrees C).
    EngFan(u8),
    EngOil(u8),
    ApuRpm,
    ApuEgt,
    /// The F-4E pilot's standby attitude indicator: a small ball (pitch, roll in degrees).
    StbyAttitude,
    /// The attitude indicator and the horizontal situation indicator where they are 3D
    /// instruments (`instruments::model_for`) in the layout's `adi` and `hsi` places: the
    /// aircraft's pitch and heading (degrees).
    Adi,
    Hsi,
    /// The F-15E's hydraulic pressure indicators (psi): the utility system's (0) and the power
    /// control systems' (1 PC1 on the left engine, 2 PC2 on the right one).
    Hydraulic(u8),
    /// The F-15E's cabin pressure altimeter: the cabin's pressure altitude (feet).
    CabinAlt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub elem: Elem,
    pub rect: PxRect,
    /// Pushable: the face is a button cap.
    pub cap: Option<Effect>,
    /// Modelled round (the rectangle's inscribed circle shows): dials, round buttons.
    pub round: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MfdUnit {
    pub side: MfdSide,
    pub screen: PxRect,
    /// Labelled bezel buttons around the screen.
    pub osbs: bool,
}

pub struct PanelLayout {
    pub style: PanelStyle,
    pub items: Vec<Placed>,
    /// Attitude ball (square around the disc).
    pub adi: PxRect,
    /// The MFDs: left and right, the third (F-117A, Tornado).
    pub mfds: Vec<MfdUnit>,
    /// Radar warning receiver scope and horizontal situation indicator (F-16, A-10).
    pub rwr: Option<PxRect>,
    pub hsi: Option<PxRect>,
    /// Terrain following radar display (Tornado).
    pub tfr: Option<PxRect>,
    /// Data entry display: the up-front controls' readout (none on the classic panel).
    pub ded: Option<PxRect>,
    /// The portrait multipurpose displays: the left one (warnings; the RAH-66's) and the right
    /// one (engines; the RAH-66's, the CH-47F's centre display).
    pub lmpd: Option<PxRect>,
    pub rmpd: Option<PxRect>,
    /// The A-6's displays (`a6_layout`).
    pub a6: Option<A6Screens>,
    /// The F-14's displays (`f14_layout`).
    pub f14: Option<F14Screens>,
    /// The F-35C's panoramic cockpit display (`crate::f35`).
    pub pcd: Option<PxRect>,
    /// A small display of its own: the Rafale's fuel display under its standby display.
    pub aux: Option<PxRect>,
}

/// The F-14's displays: the pilot's vertical display indicator (VDI, a square tube) and his
/// horizontal situation display (HSD, round), the radar intercept officer's detail data
/// display (DDD, a square tube), tactical information display (TID, large and round) and
/// electronic countermeasures display (ECMD, small and round). The round ones' rectangles are
/// the tube's square.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct F14Screens {
    pub vdi: Option<PxRect>,
    pub hsd: Option<PxRect>,
    pub ddd: Option<PxRect>,
    pub tid: Option<PxRect>,
    pub ecmd: Option<PxRect>,
}

/// The A-6's displays: the pilot's vertical display (the tube's face) and his horizontal
/// display, the bombardier/navigator's direct view radar indicator (both the square round the
/// heading ring, the scope inside it) and his sensor scope.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct A6Screens {
    pub vdi: Option<PxRect>,
    pub phd: Option<PxRect>,
    pub dvri: Option<PxRect>,
    pub sensor: Option<PxRect>,
}

/// Bezel button cap size (millimetres; turned on end down the sides).
const OSB_W: f32 = 12.0;
const OSB_H: f32 = 10.0;
/// The side buttons' centres off the screen's edges.
const OSB_SIDE: f32 = 9.0;

/// The TEDAC's screen's top, a little under the MFDs'.
const TEDAC_Y: f32 = -50.0;
/// The gunner's standby attitude indicator, on the console beside the cautions (under the
/// TEDAC, which hides the panel there).
const TEDAC_ADI: PxRect = rect(1870.0, 40.0, 60.0, 60.0);
/// The TEDAC's side columns' centres off the screen's edges.
const TEDAC_COLUMN: f32 = 24.0;

/// The AH-64D gunner's TEDAC's buttons, at the standard places along each edge (so the page
/// labels sit by them): five wide keys along the top, the azimuth rocker and four square keys
/// along the bottom, down each side the halves of two rockers (R/F, EL; SYM, BRT) and a key
/// under them (the right one the `*` key).
fn tedac_osbs(s: PxRect) -> Vec<(u8, PxRect)> {
    use crate::mfd::OsbEdge;
    (0..OSB_COUNT)
        .map(|slot| {
            let (edge, k) = crate::mfd::osb_edge(slot);
            let f = (k as f32 + 0.5) / 5.0;
            let (cx, cy) = (s.x + s.w * f, s.y + s.h * f);
            let column =
                |sx: f32| if sx < 0.0 { s.x - TEDAC_COLUMN } else { s.x + s.w + TEDAC_COLUMN };
            let r = match edge {
                OsbEdge::Top => rect(cx - 11.0, s.y - 30.0, 22.0, 11.0),
                OsbEdge::Bottom if k == 0 => rect(cx - 13.0, s.y + s.h + 17.0, 26.0, 11.0),
                OsbEdge::Bottom => rect(cx - 7.0, s.y + s.h + 16.0, 14.0, 13.0),
                OsbEdge::Left | OsbEdge::Right => {
                    let x = column(if edge == OsbEdge::Left { -1.0 } else { 1.0 });
                    if k == 4 {
                        rect(x - 6.0, cy - 6.0, 12.0, 12.0)
                    } else {
                        rect(x - 5.0, cy - 5.0, 10.0, 10.0)
                    }
                }
            };
            (slot, r)
        })
        .collect()
}

/// The keys round the HMMWV's display, large enough to read from the driver's seat (the display
/// is as wide as a chart): wide ones over and under it, five down each side.
fn humvee_osbs(s: PxRect) -> Vec<(u8, PxRect)> {
    use crate::mfd::OsbEdge;
    const GAP: f32 = 3.0;
    let ((w, h), (side_w, side_h)) = ((40.0, 14.5), (27.0, 16.0));
    (0..OSB_COUNT)
        .map(|slot| {
            let (edge, k) = crate::mfd::osb_edge(slot);
            let f = (k as f32 + 0.5) / 5.0;
            let (cx, cy) = (s.x + s.w * f, s.y + s.h * f);
            let r = match edge {
                OsbEdge::Top => rect(cx - w / 2.0, s.y - GAP - h, w, h),
                OsbEdge::Bottom => rect(cx - w / 2.0, s.y + s.h + GAP, w, h),
                OsbEdge::Left => rect(s.x - GAP - side_w, cy - side_h / 2.0, side_w, side_h),
                OsbEdge::Right => rect(s.x + s.w + GAP, cy - side_h / 2.0, side_w, side_h),
            };
            (slot, r)
        })
        .collect()
}

/// The TEDAC's printed labels round its screen `s`: the knobs' (LEV, GAIN, DAY / NT / OFF), the
/// rockers' between their halves, AZ by the azimuth rocker.
fn tedac_labels(s: PxRect) -> Vec<Placed> {
    let (l, r) = (s.x - TEDAC_COLUMN, s.x + s.w + TEDAC_COLUMN);
    let mid = |k: f32| s.y + s.h * k - 4.0;
    let label =
        |text, rect| Placed { elem: Elem::Label(text, 47, 33), rect, cap: None, round: false };
    vec![
        label("LEV", rect(l - 11.0, s.y - 44.0, 22.0, 7.5)),
        label("GAIN", rect(l - 13.0, s.y - 20.5, 26.0, 7.5)),
        label("R/F", rect(l - 11.0, mid(0.2), 22.0, 8.0)),
        label("EL", rect(l - 11.0, mid(0.6), 22.0, 8.0)),
        label("SYM", rect(r - 11.0, mid(0.2), 22.0, 8.0)),
        label("BRT", rect(r - 11.0, mid(0.6), 22.0, 8.0)),
        label("DAY", rect(r + 3.0, s.y - 38.0, 13.0, 5.5)),
        label("NT", rect(r + 3.0, s.y - 31.5, 13.0, 5.5)),
        label("OFF", rect(r + 3.0, s.y - 25.0, 13.0, 5.5)),
        label("AZ", rect(s.x - 22.0, s.y + s.h + 18.5, 16.0, 8.0)),
    ]
}

/// The F-117A's modern panel is the contributed cockpit model's (`tools/models/f117_source.py`):
/// its side MFDs' middles (mm, x either side of the centre line, y under the panel's origin).
const MODERN_MFD_X: f32 = 231.5;
const MODERN_MFD_Y: f32 = 29.0;

/// The bezel buttons of the F-117A's modern panel. A side MFD's stand in rows over and under the
/// glass and in columns either side of it (the model's buttons, which
/// `tools/models/build_cockpit_f117.py` spreads to match), as far apart as the labels the
/// screen shows beside them (a fifth of its width and height: `avionics::label_boxes`); the
/// centre display has none in the model: its buttons are on its case's frame round the picture,
/// the columns as far from its edges as the rows.
fn modern_osbs(unit: &MfdUnit) -> Vec<(u8, PxRect)> {
    use crate::mfd::OsbEdge;
    let s = unit.screen;
    let (cx, cy) = (s.x + s.w / 2.0, s.y + s.h / 2.0);
    // (rows' and columns' distance from the middle, the buttons' pitch along and down.)
    let (top, bottom, side, px, py) = if unit.side == MfdSide::Right {
        let (top, bottom) = (83.5, 85.5);
        let gap = (top + bottom) / 2.0 - s.h / 2.0;
        (top, bottom, s.w / 2.0 + gap, 41.6, 29.8)
    } else {
        (85.0, 84.0, 84.5, s.w / 5.0, s.h / 5.0)
    };
    (0..OSB_COUNT)
        .map(|slot| {
            let (edge, k) = crate::mfd::osb_edge(slot);
            let k = k as f32 - 2.0;
            let (x, y, w, h) = match edge {
                OsbEdge::Top => (cx + k * px, cy - top, 13.0, OSB_H),
                OsbEdge::Bottom => (cx + k * px, cy + bottom, 13.0, OSB_H),
                OsbEdge::Left => (cx - side, cy + k * py, OSB_H, 13.0),
                OsbEdge::Right => (cx + side, cy + k * py, OSB_H, 13.0),
            };
            (slot, rect(x - w / 2.0, y - h / 2.0, w, h))
        })
        .collect()
}

impl PanelStyle {
    /// A helicopter's cockpit: no approach indexer (no angle of attack to fly the approach by).
    #[cfg(test)]
    pub fn helicopter(self) -> bool {
        matches!(
            self,
            PanelStyle::Ah1z
                | PanelStyle::Rah66
                | PanelStyle::Rah66Cpg
                | PanelStyle::Oh58
                | PanelStyle::Oh58Cpg
                | PanelStyle::Ch47
                | PanelStyle::Ah64
                | PanelStyle::Ah64Cpg
                | PanelStyle::Mh60r
        )
    }

    /// The radar scopes without bezel buttons or their legends (the F-4E's): the formats drawn
    /// bare, switched by the panel's caps (`Effect::Mfd`).
    pub fn bare_scopes(self) -> bool {
        matches!(self, PanelStyle::F4e | PanelStyle::F4eWso)
    }

    /// The pod's picture on its screens is black and white (the F-14's and the F-15E's
    /// LANTIRN, the F-4E's Pave Spike's television camera).
    pub fn mono_pod(self) -> bool {
        matches!(
            self,
            PanelStyle::F14
                | PanelStyle::F14Rio
                | PanelStyle::F4e
                | PanelStyle::F4eWso
                | PanelStyle::F15e
                | PanelStyle::F15eWso
        )
    }

    /// The cockpit's MFDs: 3 with a third (`MfdSide::Third`), 4 with a fourth too
    /// (`MfdSide::Fourth`), 1 with the left one only (the Tornado pilot's), none in the A-6
    /// and the F-14.
    pub fn mfd_count(self) -> usize {
        match self {
            PanelStyle::F22
            | PanelStyle::C5
            | PanelStyle::Oh58
            | PanelStyle::Oh58Cpg
            | PanelStyle::Mh60r
            | PanelStyle::TornadoWso
            | PanelStyle::F15eWso
            | PanelStyle::F35c => 4,
            PanelStyle::Modern
            | PanelStyle::Ah64Cpg
            | PanelStyle::Fa18e
            | PanelStyle::Ea18gEwo
            | PanelStyle::F111
            | PanelStyle::F111Wso
            | PanelStyle::F15e
            | PanelStyle::Rafale
            | PanelStyle::Typhoon => 3,
            // The Tornado pilot's one head-down display, the F-4E's radar scopes.
            PanelStyle::Tornado | PanelStyle::F4e | PanelStyle::F4eWso => 1,
            // The A-6 and the F-14 have none. The Humvee's one is no avionics MFD: it shows the
            // driver's pages (`mfd::CarPage`), and its gunner aims with the pod's page.
            PanelStyle::A6
            | PanelStyle::A6Bn
            | PanelStyle::F14
            | PanelStyle::F14Rio
            | PanelStyle::Humvee => 0,
            _ => 2,
        }
    }
}

impl PanelLayout {
    pub fn for_style(style: PanelStyle) -> Self {
        match style {
            PanelStyle::Classic => Self::classic(),
            PanelStyle::Modern => Self::modern(),
            PanelStyle::F16 => Self::f16(),
            PanelStyle::Ah1z => Self::ah1z(),
            PanelStyle::Tornado => Self::tornado(),
            PanelStyle::A10 => Self::a10(),
            PanelStyle::Rah66 => Self::rah66(),
            PanelStyle::Rah66Cpg => Self::rah66_cpg(),
            PanelStyle::Av8b => Self::av8b(),
            PanelStyle::Oh58 => Self::oh58(),
            PanelStyle::Oh58Cpg => Self::oh58_cpg(),
            PanelStyle::Ch47 => Self::ch47(),
            PanelStyle::F22 => Self::f22(),
            PanelStyle::C5 => Self::c5(),
            PanelStyle::C130 => Self::c130(),
            PanelStyle::Ah64 => Self::ah64(),
            PanelStyle::Ah64Cpg => Self::ah64_cpg(),
            PanelStyle::Mh60r => Self::mh60r(),
            PanelStyle::Fa18e => Self::fa18e(),
            PanelStyle::Ea18gEwo => Self::ea18g_ewo(),
            PanelStyle::A6 => Self::a6(),
            PanelStyle::A6Bn => Self::a6_bn(),
            PanelStyle::F14 => Self::f14(),
            PanelStyle::F14Rio => Self::f14_rio(),
            PanelStyle::TornadoWso => Self::tornado_wso(),
            PanelStyle::F111 => Self::f111(),
            PanelStyle::F111Wso => Self::f111_wso(),
            PanelStyle::F4e => Self::f4e(),
            PanelStyle::F4eWso => Self::f4e_wso(),
            PanelStyle::F15e => Self::f15e(),
            PanelStyle::F15eWso => Self::f15e_wso(),
            PanelStyle::F35c => Self::f35c(),
            PanelStyle::Rafale => Self::rafale(),
            PanelStyle::Typhoon => Self::typhoon(),
            PanelStyle::Humvee => Self::humvee(),
        }
    }

    /// Bezel buttons of an MFD: (slot, cap rectangle); 0..5 above the screen, 5..10 below,
    /// 10..15 down its left edge and 15..20 down its right one (`mfd::osb_edge`).
    pub fn osbs(&self, unit: &MfdUnit) -> Vec<(u8, PxRect)> {
        use crate::mfd::OsbEdge;
        if !unit.osbs {
            return Vec::new();
        }
        let s = unit.screen;
        if self.style == PanelStyle::Ah64Cpg && unit.side == MfdSide::Third {
            return tedac_osbs(s);
        }
        if self.style == PanelStyle::Modern {
            return modern_osbs(unit);
        }
        if self.style == PanelStyle::F15e {
            return super::f15e_layout::f15e_osbs(s);
        }
        if self.style == PanelStyle::Humvee {
            return humvee_osbs(s);
        }
        (0..OSB_COUNT)
            .map(|slot| {
                let (edge, k) = crate::mfd::osb_edge(slot);
                let k = k as f32 + 0.5;
                let (cx, cy) = (s.x + s.w * k / 5.0, s.y + s.h * k / 5.0);
                let r = match edge {
                    OsbEdge::Top => rect(cx - OSB_W / 2.0, s.y - OSB_H - 1.5, OSB_W, OSB_H),
                    OsbEdge::Bottom => rect(cx - OSB_W / 2.0, s.y + s.h + 1.5, OSB_W, OSB_H),
                    OsbEdge::Left => {
                        rect(s.x - OSB_SIDE - OSB_H / 2.0, cy - OSB_W / 2.0, OSB_H, OSB_W)
                    }
                    OsbEdge::Right => {
                        rect(s.x + s.w + OSB_SIDE - OSB_H / 2.0, cy - OSB_W / 2.0, OSB_H, OSB_W)
                    }
                };
                (slot, r)
            })
            .collect()
    }

    /// The classic arrangement.
    pub fn classic() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        // Lamps at the classic light rectangles ; rect = (x,y)-(x+w,y+h).
        const LIGHTS: [(f32, f32, f32, f32); 37] = [
            (119.0, 94.0, 18.0, 8.0),
            (139.0, 94.0, 18.0, 8.0),
            (159.0, 94.0, 18.0, 8.0),
            (184.0, 94.0, 21.0, 8.0),
            (38.0, 105.0, 24.0, 8.0),
            (4.0, 117.0, 18.0, 8.0),
            (24.0, 117.0, 18.0, 8.0),
            (44.0, 117.0, 18.0, 8.0),
            (4.0, 127.0, 18.0, 8.0),
            (24.0, 127.0, 18.0, 8.0),
            (44.0, 127.0, 18.0, 8.0),
            (4.0, 137.0, 18.0, 8.0),
            (24.0, 137.0, 18.0, 8.0),
            (44.0, 137.0, 18.0, 8.0),
            (51.0, 149.0, 11.0, 6.0),
            (51.0, 159.0, 11.0, 6.0),
            (51.0, 169.0, 11.0, 6.0),
            (4.0, 179.0, 28.0, 8.0),
            (36.0, 179.0, 26.0, 8.0),
            (4.0, 191.0, 18.0, 8.0),
            (24.0, 191.0, 18.0, 8.0),
            (44.0, 191.0, 18.0, 8.0),
            (80.0, 173.0, 18.0, 8.0),
            (100.0, 173.0, 18.0, 8.0),
            (142.0, 193.0, 14.0, 5.0),
            (232.0, 184.0, 17.0, 8.0),
            (190.0, 181.0, 18.0, 8.0),
            (190.0, 191.0, 38.0, 8.0),
            (170.0, 181.0, 18.0, 8.0),
            (210.0, 181.0, 18.0, 8.0),
            (170.0, 191.0, 18.0, 8.0),
            (257.0, 103.0, 25.0, 8.0),
            (257.0, 113.0, 25.0, 8.0),
            (284.0, 113.0, 25.0, 8.0),
            (257.0, 123.0, 25.0, 8.0),
            (284.0, 123.0, 25.0, 8.0),
            (302.0, 179.0, 13.0, 7.0),
        ];
        let caps: [(LampId, Effect); 20] = [
            (Mw, E::Action(Action::MasterCaution)),
            (Nav, E::HudMode(0)),
            (Air, E::HudMode(1)),
            (Gnd, E::HudMode(2)),
            (Lock, E::Action(Action::DesignateTarget)),
            (Ecm, E::Action(Action::Ecm)),
            (Irj, E::Action(Action::IrJammer)),
            (Map, E::LeftPage(LeftMfd::Map)),
            (Tac, E::LeftPage(LeftMfd::Tac)),
            (Flir, E::Action(Action::Flir)),
            (Wpn, E::Action(Action::Ordnance)),
            (CamDir, E::CamCycle),
            (Way, E::Action(Action::SelectWaypoint)),
            (Ord, E::Action(Action::MissionOrders)),
            (Tc, E::Action(Action::CamAhead)),
            (Bay, E::Action(Action::BayDoors)),
            (Auto, E::Action(Action::Autopilot)),
            (Flaps, E::Action(Action::Flaps)),
            (Gear, E::Action(Action::Gear)),
            (Brake, E::Action(Action::Brakes)),
        ];
        for (i, &(x, y, w, h)) in LIGHTS.iter().enumerate() {
            let id = crate::panel::LAMPS[i].0;
            let cap = caps.iter().find(|(l, _)| *l == id).map(|&(_, e)| e);
            items.push(Placed {
                elem: Elem::Lamp(id, None),
                rect: rect(x, y, w + 1.0, h + 1.0),
                cap,
                round: false,
            });
        }
        // Countermeasure release buttons with their labels, LED readouts and the other texts
        // that were part of the picture.
        for (k, (label, action, led)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff),
            ("FLARE", Action::Flare, LedId::Flares),
            ("DECOY", Action::Decoy, LedId::Decoys),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 147.0 + 10.0 * k as f32;
            items.push(Placed {
                elem: Elem::Label(label, 47, 38),
                rect: rect(4.0, y, 25.0, 9.0),
                cap: Some(E::Action(action)),
                round: false,
            });
            items.push(Placed {
                elem: Elem::Led(led),
                rect: rect(33.0, y, 14.0, 10.0),
                cap: None,
                round: false,
            });
        }
        let fixed = [
            (Elem::Led(LedId::Fuel), rect(259.0, 178.0, 18.0, 9.0)),
            (Elem::Led(LedId::Thrust), rect(259.0, 190.0, 18.0, 9.0)),
            (Elem::Gauge, rect(86.0, 187.0, 51.0, 11.0)),
            (Elem::Label("EGR\nEAR", 47, 33), rect(67.0, 187.0, 16.0, 12.0)),
            (Elem::Label("EMV", 47, 33), rect(141.0, 185.0, 17.0, 7.0)),
            (Elem::Label("FUEL", 47, 79), rect(279.0, 178.0, 20.0, 9.0)),
            (Elem::Label("THRUST", 47, 79), rect(279.0, 190.0, 30.0, 9.0)),
            (Elem::Hazard, rect(307.0, 136.0, 12.0, 40.0)),
        ];
        items.extend(fixed.into_iter().map(|(elem, rect)| Placed {
            elem,
            rect,
            cap: None,
            round: false,
        }));

        let screens = [rect(74.0, 110.0, 77.0, 60.0), rect(169.0, 110.0, 77.0, 60.0)];
        // The top two squares outside each screen are buttons: map zoom on the left MFD,
        // waypoint selection on the right one.
        for (x, y, label, action) in [
            (65.0, 110.0, "+", Action::MapZoomIn),
            (65.0, 123.0, "-", Action::MapZoomOut),
            (249.0, 112.0, "+", Action::NextWaypoint),
            (249.0, 123.0, "-", Action::LastWaypoint),
        ] {
            items.push(Placed {
                elem: Elem::Label(label, 47, 22),
                rect: rect(x, y, 6.0, 6.0),
                cap: Some(E::Action(action)),
                round: false,
            });
        }
        // The WAY page's waypoint editing buttons (up, down, left, right and return arrows down
        // the left edge of the right MFD, MOV at the bottom of its right edge): their faces only, the
        // controls are in the model. Their rectangles stand clear of the others.
        for (k, arrow) in [Arrow::Up, Arrow::Down, Arrow::Left, Arrow::Right, Arrow::Return]
            .into_iter()
            .enumerate()
        {
            items.push(Placed {
                elem: Elem::Arrow(arrow, 47, 22),
                rect: rect(155.0, 104.0 + 15.0 * k as f32, 12.0, 14.0),
                cap: None,
                round: false,
            });
        }
        items.push(Placed {
            elem: Elem::Label("MOV", 47, 22),
            rect: rect(249.0, 150.0, 12.0, 14.0),
            cap: None,
            round: false,
        });
        Self {
            style: PanelStyle::Classic,
            items,
            adi: rect(265.0, 139.0, 32.0, 32.0),
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: screens[0], osbs: false },
                MfdUnit { side: MfdSide::Right, screen: screens[1], osbs: false },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The F-117A's panel (millimetres as the F-16's, x right and y down, unfolded; the model
    /// is built at the F-117A cockpit's larger scale), after the real one's:
    /// - The centre column (|x| <= 100): the up-front display under the HUD, a data entry
    ///   display between two rows of seven caps (top: the HUD modes, LOCK, DCLT, NVG, ILS;
    ///   bottom: MENU, VOL, TIME, STPT, ORD and two blank ones), then the large centre display
    ///   (the right MFD: where the real one shows the infrared picture).
    /// - The wings (100 < |x| <= 358), their upper edges falling steeply outwards as the
    ///   canopy's (`tools/models/build_cockpit_f117.py`): the left MFD and the third one (the
    ///   HSI at first), the warning lights over their inner corners; the F-16's round
    ///   instruments down the outer edges (airspeed, altimeter, the AOA and vertical velocity
    ///   tapes and the clock left; RPM, FTIT, oil pressure and nozzle position right), the
    ///   attitude indicator and the BAY cap under the left MFD, the EMV gauge, fuel quantity
    ///   and oil pressure under the right one.
    /// - As in the F-16 the sloped panels from the consoles up to the main panel: the gear
    ///   lights with FLAPS, BRAKE and AUTO left (x <= -600, centred on -700; the gear handle and
    ///   the target buttons are modelled), the caution lights and the countermeasures right
    ///   (x >= 1100, centred on 1200).
    /// The F-117A's modern panel: the faces where the contributed cockpit model has their
    /// places (millimetres, x right and y down, life size; `tools/models/build_cockpit_f117.py`
    /// stands them on the model's surfaces):
    /// - The middle of the panel (|x| < 1000), its origin on the centre line level with the eye
    ///   less 0.45 m: the up-front controls with the data entry display over the large centre
    ///   display, the side MFDs either side in the model's bezels, the warning lights over
    ///   them, the caps and the engine readouts under them.
    /// - The panel's wings, which stand at an angle to it: the left one's faces at x - 1000
    ///   (the flight instruments), the right one's at x + 1000 (the engine instruments and
    ///   the caution lights), x from the wing's inner edge outwards.
    /// - The right console's top at x + 3000 (the countermeasures), x from its inner edge
    ///   outwards, y aft from its front end.
    pub fn modern() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Up-front display caps (black on grey as the F-16's keys) on the model's keys: a row
        // of seven over the data entry display and one under it.
        const KEY: (u8, u8) = (5, 14);
        let ufc = |k: usize, y: f32| rect(-68.9 + 20.3 * k as f32, y, 16.0, 7.0);
        for (k, (elem, cap)) in [
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (Elem::Lamp(Air, None), Some(E::HudMode(1))),
            (Elem::Lamp(Gnd, None), Some(E::HudMode(2))),
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (Elem::Label("DCLT", KEY.0, KEY.1), Some(E::Action(Action::HudDeclutter))),
            (Elem::Label("NVG", KEY.0, KEY.1), Some(E::Action(Action::Nvg))),
            (Elem::Label("ILS", KEY.0, KEY.1), Some(E::Action(Action::Ils))),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, ufc(k, -125.0), cap, false);
        }
        for (k, (label, cap)) in [
            ("MENU", Some(E::Action(Action::Menu))),
            ("VOL", Some(E::Action(Action::Volume))),
            ("TIME", Some(E::TimeToggle)),
            ("STPT", Some(E::Action(Action::SelectWaypoint))),
            ("ORD", Some(E::Action(Action::MissionOrders))),
            ("COM", None),
            ("IFF", None),
        ]
        .into_iter()
        .enumerate()
        {
            put(Elem::Label(label, KEY.0, KEY.1), ufc(k, -82.0), cap, false);
        }
        // The warning and caution lights in the model's light panel low on the right wing:
        // the first four of its eleven rows of four (its cells lie turned 6.3 degrees, each
        // row and column a little offset from the last).
        let mc = Some(E::Action(Action::MasterCaution));
        const CAUTION: (u8, u8) = (16, 43);
        let cell = |col: usize, row: usize| {
            let (c, r) = (col as f32, row as f32);
            let (x, y) = (1306.9 + 27.85 * c + 1.29 * r, 286.75 - 3.07 * c + 11.36 * r);
            rect(x - 13.0, y - 4.75, 26.0, 9.5)
        };
        for (k, (elem, cap)) in [
            (Elem::Lamp(Mw, Some("MASTER\nCAUTION")), mc),
            (Elem::Lamp(Stall, None), None),
            (Elem::Lamp(Fire, Some("ENG\nFIRE")), None),
            (Elem::Lamp(Eng, Some("ENGINE")), None),
            (Elem::Lamp(Trak, Some("TRACK")), None),
            (Elem::Lamp(Ir, None), None),
            (Elem::Lamp(Rad, Some("LAUNCH")), None),
            (Elem::Lamp(Fc, Some("FLCS")), None),
            (Elem::Lamp(Jam, None), None),
            (Elem::Lamp(Av, None), None),
            (Elem::Lamp(Fuel, None), None),
            (Elem::Lamp(Bd, None), None),
            (Elem::Lamp(Blank, None), None),
            (Elem::Label("ELEC\nSYS", CAUTION.0, CAUTION.1), None),
            (Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1), None),
            (Elem::Label("OXY\nLOW", CAUTION.0, CAUTION.1), None),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, cell(k % 4, k / 4), cap, false);
        }
        // On the panel under the left MFD: flaps, brakes, autopilot and the bay doors.
        for (k, (id, action)) in [
            (Flaps, Action::Flaps),
            (Brake, Action::Brakes),
            (Auto, Action::Autopilot),
            (Bay, Action::BayDoors),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(-306.0 + 80.0 * (k % 2) as f32, 196.0 + 32.0 * (k / 2) as f32, 66.0, 20.0),
                Some(E::Action(action)),
                false,
            );
        }
        // Under the right MFD, on the panel and centred under its glass as the model has it: the EMV gauge (the radar
        // cross section's bars); the fuel quantity and oil pressure in the two instruments
        // under it.
        put(Elem::Label("EGR\nEAR", 47, 33), rect(160.0, 142.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(182.0, 142.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(268.0, 142.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(290.0, 142.0, 18.0, 13.0), None, false);
        put(Elem::Dial(Dial::Fuel), rect(164.0, 182.0, 56.0, 56.0), None, true);
        put(Elem::Dial(Dial::Oil), rect(262.0, 209.0, 46.0, 46.0), None, true);
        // The left wing: the flight instruments round the attitude indicator, the gear lights
        // low beside the gear handle.
        put(Elem::GearLights, rect(-1395.0, 321.0, 40.0, 32.0), None, false);
        put(Elem::Dial(Dial::Airspeed), rect(-1440.0, 82.0, 46.0, 46.0), None, true);
        put(Elem::Dial(Dial::Clock), rect(-1526.0, 114.0, 60.0, 60.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(-1447.0, 156.0, 60.0, 60.0), None, true);
        put(Elem::Dial(Dial::Aoa), rect(-1350.0, 160.0, 18.0, 52.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(-1328.0, 160.0, 18.0, 52.0), None, false);
        // The right wing: the engine instruments and the fuel.
        put(Elem::Dial(Dial::Rpm), rect(1296.0, -24.0, 48.0, 48.0), None, true);
        put(Elem::Dial(Dial::Ftit), rect(1391.0, 18.0, 48.0, 48.0), None, true);
        // The engine counters in the model's tall plate under them (the nozzle position
        // indicator's), the fuel quantity indicator on the plate outboard of it (both plates
        // lie turned 6 degrees: the rectangles are their middles and sizes).
        put(Elem::Dial(Dial::Engines), rect(1284.0, 94.0, 94.0, 142.0), None, false);
        put(Elem::Dial(Dial::FuelQuantity), rect(1398.5, 106.5, 88.0, 105.0), None, false);
        // The countermeasures (release caps, counts, released lights; the jammers) on a plate
        // at the front of the right console, under the light panel (x from 3000 at its inner
        // edge, y aft from its front end).
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 31.0 + 18.0 * k as f32;
            put(
                Elem::Label(label, 47, 38),
                rect(3039.0, y, 44.0, 15.0),
                Some(E::Action(action)),
                false,
            );
            put(Elem::Led(led), rect(3087.0, y, 28.0, 15.0), None, false);
            put(Elem::Lamp(act, None), rect(3119.0, y, 22.0, 15.0), None, false);
        }
        put(
            Elem::Lamp(Ecm, None),
            rect(3039.0, 85.0, 49.0, 15.0),
            Some(E::Action(Action::Ecm)),
            false,
        );
        put(
            Elem::Lamp(Irj, None),
            rect(3092.0, 85.0, 49.0, 15.0),
            Some(E::Action(Action::IrJammer)),
            false,
        );

        // The side MFDs fill the model's square glass (a taller canvas, the page in its middle
        // and the labels along its edges: `avionics::tall_offset`); the centre display the
        // height of its glass, at the HIRES canvas' shape.
        let side = |cx: f32| rect(cx - 74.0, MODERN_MFD_Y - 74.0, 148.0, 148.0);
        let centre_w = 149.0 * crate::mfd::HIRES.0 as f32 / crate::mfd::HIRES.1 as f32;
        let centre = rect(-centre_w / 2.0, 14.0, centre_w, 149.0);
        Self {
            style: PanelStyle::Modern,
            items,
            adi: rect(-1361.0, 74.0, 62.0, 62.0),
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: side(-MODERN_MFD_X), osbs: true },
                MfdUnit { side: MfdSide::Right, screen: centre, osbs: true },
                MfdUnit { side: MfdSide::Third, screen: side(MODERN_MFD_X), osbs: true },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            // The four-line display in the up-front controls' glass.
            ded: Some(rect(
                -70.0,
                -118.0,
                140.0,
                140.0 * DED4_CANVAS.1 as f32 / DED4_CANVAS.0 as f32,
            )),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The faces of the F-117A's first modern panel (its sizes and what they are: the
    /// arrangement itself is no longer built), which the UH-60A's, the Tornado's and the
    /// OH-58D's panels rearrange.
    fn modern_faces() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Up-front display caps (black on grey as the F-16's keys).
        const KEY: (u8, u8) = (5, 14);
        let ufc = |k: usize, y: f32| rect(-69.0 + 20.0 * k as f32, y, 18.0, 12.0);
        for (k, (elem, cap)) in [
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (Elem::Lamp(Air, None), Some(E::HudMode(1))),
            (Elem::Lamp(Gnd, None), Some(E::HudMode(2))),
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (Elem::Label("DCLT", KEY.0, KEY.1), Some(E::Action(Action::HudDeclutter))),
            (Elem::Label("NVG", KEY.0, KEY.1), Some(E::Action(Action::Nvg))),
            (Elem::Label("ILS", KEY.0, KEY.1), Some(E::Action(Action::Ils))),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, ufc(k, -135.0), cap, false);
        }
        for (k, (label, cap)) in [
            ("MENU", Some(E::Action(Action::Menu))),
            ("VOL", Some(E::Action(Action::Volume))),
            ("TIME", Some(E::TimeToggle)),
            ("STPT", Some(E::Action(Action::SelectWaypoint))),
            ("ORD", Some(E::Action(Action::MissionOrders))),
            ("COM", None),
            ("IFF", None),
        ]
        .into_iter()
        .enumerate()
        {
            put(Elem::Label(label, KEY.0, KEY.1), ufc(k, -69.0), cap, false);
        }
        // Warning lights over the side MFDs' inner corners: master caution, stall and the
        // threat lights left; fire, engine, flight controls and jammer / avionics damage right.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-168.0, -96.0, 40.0, 14.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-126.0, -96.0, 24.0, 14.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-168.0, -80.0, 20.0, 11.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-146.0, -80.0, 20.0, 11.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-124.0, -80.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Fire, Some("ENG\nFIRE")), rect(102.0, -96.0, 24.0, 14.0), None, false);
        put(Elem::Lamp(Eng, Some("ENGINE")), rect(128.0, -96.0, 40.0, 14.0), None, false);
        put(Elem::Lamp(Fc, Some("FLCS")), rect(102.0, -80.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Jam, None), rect(126.0, -80.0, 20.0, 11.0), None, false);
        put(Elem::Lamp(Av, None), rect(148.0, -80.0, 20.0, 11.0), None, false);
        // Flight instruments down the left edge, engine instruments down the right one.
        for (k, dial) in [Dial::Airspeed, Dial::Altimeter].into_iter().enumerate() {
            put(Elem::Dial(dial), rect(-321.0, -36.0 + 46.0 * k as f32, 42.0, 42.0), None, true);
        }
        put(Elem::Dial(Dial::Aoa), rect(-320.0, 56.0, 18.0, 52.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(-298.0, 56.0, 18.0, 52.0), None, false);
        put(Elem::Dial(Dial::Clock), rect(-321.0, 114.0, 42.0, 42.0), None, true);
        for (k, dial) in [Dial::Rpm, Dial::Ftit, Dial::Oil, Dial::Nozzle].into_iter().enumerate() {
            put(Elem::Dial(dial), rect(279.0, -36.0 + 46.0 * k as f32, 42.0, 42.0), None, true);
        }
        // Under the left MFD right of the attitude indicator: the bay doors (the master arm
        // panel, its switches modelled).
        put(
            Elem::Lamp(Bay, None),
            rect(-160.0, 92.0, 38.0, 14.0),
            Some(E::Action(Action::BayDoors)),
            false,
        );
        // Under the right MFD: fuel quantity with the fuel and thrust readouts, the EMV gauge.
        put(Elem::Dial(Dial::Fuel), rect(110.0, 86.0, 42.0, 42.0), None, true);
        put(Elem::Led(LedId::Fuel), rect(158.0, 90.0, 30.0, 13.0), None, false);
        put(Elem::Label("FUEL", 47, 79), rect(190.0, 90.0, 34.0, 13.0), None, false);
        put(Elem::Lamp(LowFuel, Some("LOW\nFUEL")), rect(226.0, 90.0, 30.0, 13.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(158.0, 108.0, 30.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(190.0, 108.0, 34.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(110.0, 138.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(132.0, 138.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(218.0, 138.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(240.0, 138.0, 18.0, 13.0), None, false);
        // Left slope: the gear lights and under them FLAPS, BRAKE and AUTO, a column clear of
        // the slope's outer edge (it comes in towards the top) and of the gear handle right of it.
        put(Elem::GearLights, rect(-732.0, -110.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes), (Auto, Action::Autopilot)]
                .into_iter()
                .enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(-731.0, -68.0 + 18.0 * k as f32, 38.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        // Right slope: the caution lights, then the countermeasures (release caps, counts,
        // released lights; the jammers).
        const CAUTION: (u8, u8) = (16, 43);
        for (k, elem) in [
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Bd, None),
            Elem::Lamp(Blank, None),
            Elem::Label("ELEC\nSYS", CAUTION.0, CAUTION.1),
            Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("OXY\nLOW", CAUTION.0, CAUTION.1),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                elem,
                rect(1132.0 + 35.0 * (k % 3) as f32, -118.0 + 17.0 * (k / 3) as f32, 32.0, 14.0),
                None,
                false,
            );
        }
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = -70.0 + 17.0 * k as f32;
            put(
                Elem::Label(label, 47, 38),
                rect(1150.0, y, 30.0, 13.0),
                Some(E::Action(action)),
                false,
            );
            put(Elem::Led(led), rect(1183.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(1206.0, y, 16.0, 13.0), None, false);
        }
        put(
            Elem::Lamp(Ecm, None),
            rect(1150.0, -16.0, 34.0, 13.0),
            Some(E::Action(Action::Ecm)),
            false,
        );
        put(
            Elem::Lamp(Irj, None),
            rect(1188.0, -16.0, 34.0, 13.0),
            Some(E::Action(Action::IrJammer)),
            false,
        );

        // The HIRES canvas' shape: the side MFDs 120 mm wide, the centre display 160 (its side
        // buttons inside the centre column).
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let left = rect(-245.0, -38.0, 120.0, 120.0 * hires);
        let centre = rect(-80.0, -12.0, 160.0, 160.0 * hires);
        let third = rect(125.0, -38.0, 120.0, 120.0 * hires);
        Self {
            style: PanelStyle::Modern,
            items,
            adi: rect(-250.0, 92.0, 68.0, 68.0),
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: left, osbs: true },
                MfdUnit { side: MfdSide::Right, screen: centre, osbs: true },
                MfdUnit { side: MfdSide::Third, screen: third, osbs: true },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(rect(
                -60.0,
                -121.5,
                DED_W,
                DED_W * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32,
            )),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The F-117A's faces rearranged for a helicopter's cabin, the base of the helicopters'
    /// panels (millimetres, x right and y down, life size):
    /// - The main panel, its origin in front of the pilot (in the right seat): two large MFDs
    ///   side by side, the warning lights over them; under the left one the gear lights with
    ///   FLAPS, BAY, BRAKE and AUTO, under the right one fuel quantity, the engine readouts and
    ///   the EMV gauge. Between the seats (x about -520, the cabin's centre line) the standby
    ///   attitude indicator over the airspeed indicator and the altimeter, the clock and the
    ///   AOA and vertical velocity tapes; the engine gauges between them and the left MFD.
    /// - The centre console between the seats (x >= 1500, centred on x 2000, y growing aft down
    ///   the console): the up-front display with its two rows of caps as the CDU, the caution
    ///   lights and the countermeasures behind it.
    fn uh60_panel() -> Self {
        let m = Self::modern_faces();
        // A face's new place: alone, or moved with its group of the F-117A's panel.
        let place = |p: &Placed| {
            let r = p.rect;
            let at = |x: f32, y: f32| rect(x, y, r.w, r.h);
            let by = |dx: f32, dy: f32| rect(r.x + dx, r.y + dy, r.w, r.h);
            let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            match p.elem {
                Elem::Dial(Dial::Airspeed) => at(-567.0, -45.0),
                Elem::Dial(Dial::Altimeter) => at(-515.0, -45.0),
                Elem::Dial(Dial::Clock) => at(-567.0, 5.0),
                Elem::Dial(Dial::Aoa) => at(-515.0, 0.0),
                Elem::Dial(Dial::Vvi) => at(-493.0, 0.0),
                Elem::Dial(Dial::Rpm) => at(-415.0, -45.0),
                Elem::Dial(Dial::Ftit) => at(-365.0, -45.0),
                Elem::Dial(Dial::Oil) => at(-415.0, 5.0),
                Elem::Dial(Dial::Nozzle) => at(-365.0, 5.0),
                Elem::Lamp(LampId::Bay, _) => at(-180.0, 110.0),
                // The caution lights and countermeasures to the console, behind the CDU.
                _ if cx >= 1100.0 => by(818.0, 150.0),
                // The gear lights, FLAPS, BRAKE and AUTO under the left MFD.
                _ if cx <= -600.0 => by(492.0, 210.0),
                // The up-front display's caps to the console.
                _ if cx.abs() < 80.0 && cy < -50.0 => by(2000.0, 0.0),
                // The warning lights over the MFDs.
                _ if cy < -60.0 => by(10f32.copysign(cx), -29.0),
                // Fuel, the engine readouts and the EMV gauge under the right MFD.
                _ => by(-40.0, 20.0),
            }
        };
        let mut items: Vec<Placed> =
            m.items.iter().map(|p| Placed { rect: place(p), ..*p }).collect();
        // HOVER right of AUTO.
        items.push(Placed {
            elem: Elem::Lamp(LampId::Hover, None),
            rect: rect(-197.0, 178.0, 38.0, 14.0),
            cap: Some(Effect::Action(Action::Hover)),
            round: false,
        });
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let ded = m.ded.map(|r| rect(r.x + 2000.0, r.y, r.w, r.h));
        Self {
            style: PanelStyle::Mh60r,
            items,
            adi: rect(-554.0, -125.0, 68.0, 68.0),
            mfds: vec![
                MfdUnit {
                    side: MfdSide::Left,
                    screen: rect(-240.0, -70.0, 190.0, 190.0 * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Right,
                    screen: rect(50.0, -70.0, 190.0, 190.0 * hires),
                    osbs: true,
                },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The CH-47F's panel: the UH-60A's (millimetres, x right and y down, life size;
    /// `tools/models/build_cockpit_ch47.py`) on one wide panel across the cockpit after the
    /// CH-47F's, its origin in front of the pilot (in the right seat; the cabin's centre line is
    /// at x -620, the copilot's dark MFDs are only modelled): the pilot's two MFDs side by side
    /// under the warning lights, the large centre display on the centre line showing the engines
    /// (`rmpd`, the RAH-66's engine page), the standby instruments and the engine gauges between
    /// it and the pilot's MFDs, the F-16's RWR scope over the engine gauges left of the left MFD
    /// (as far from them as they are apart), the flight control caps and the fuel readouts under
    /// them (the panel reaches down only between the pilots: the chin windows show under it in
    /// front of each). Fixed wheels and no weapons: no gear lights, gear handle, FLAPS or BAY; no
    /// EMV bar graph. The CDU, the cautions and the countermeasures on the centre
    /// console between the seats, as the UH-60A's.
    pub fn ch47() -> Self {
        let u = Self::uh60_panel();
        // The standby and engine instruments closer to the pilot's MFDs, clear of the centre
        // display.
        const DX: f32 = 45.0;
        let items = u
            .items
            .iter()
            .filter(|p| {
                !matches!(
                    p.elem,
                    Elem::GearLights
                        | Elem::Lamp(LampId::Flaps | LampId::Bay | LampId::EmvWarn, _)
                        | Elem::Gauge
                        | Elem::Label("EGR\nEAR" | "EMV", ..)
                )
            })
            .map(|p| {
                let r = p.rect;
                let by = |dx: f32| rect(r.x + dx, r.y, r.w, r.h);
                let at = |x: f32, y: f32| rect(x, y, r.w, r.h);
                let rect = match p.elem {
                    // BRAKE, AUTO and HOVER in a column left of the fuel readouts, on their plate.
                    Elem::Lamp(LampId::Brake, _) => at(-466.0, 103.0),
                    Elem::Lamp(LampId::Auto, _) => at(-466.0, 119.0),
                    Elem::Lamp(LampId::Hover, _) => at(-466.0, 135.0),
                    // Fuel, the engine readouts and the EMV gauge under the engine gauges.
                    _ if r.x < 1000.0 && r.x >= 60.0 && r.y >= 100.0 => by(-482.0),
                    Elem::Dial(
                        Dial::Airspeed
                        | Dial::Altimeter
                        | Dial::Clock
                        | Dial::Aoa
                        | Dial::Vvi
                        | Dial::Rpm
                        | Dial::Ftit
                        | Dial::Oil
                        | Dial::Nozzle,
                    ) => rect(r.x + DX, r.y, r.w, r.h),
                    _ => r,
                };
                Placed { rect, ..*p }
            })
            .chain(
                // The RWR's priority mode and target separate keys left of its scope (the MFD's
                // raised bezel is right of it), as the F-16's, on its plate widened for them
                // (`build_cockpit_ch47.py`).
                [(LampId::RwrPri, Action::RwrPriority), (LampId::RwrSep, Action::RwrSeparate)]
                    .into_iter()
                    .enumerate()
                    .map(|(k, (id, action))| Placed {
                        elem: Elem::Lamp(id, None),
                        rect: rect(-402.0, -120.0 + 18.0 * k as f32, 20.0, 14.0),
                        cap: Some(Effect::Action(action)),
                        round: false,
                    }),
            )
            .collect();
        Self {
            style: PanelStyle::Ch47,
            items,
            adi: rect(u.adi.x + DX, u.adi.y, u.adi.w, u.adi.h),
            rmpd: Some(rect(-685.0, -95.0, 130.0, 182.0)),
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
            // Centred over the engine gauges (x -370..-278), its top level with the attitude
            // indicator's and the warning lights', 8 mm above them as they are apart.
            rwr: Some(rect(-360.0, -125.0, 72.0, 72.0)),
            ..u
        }
    }

    /// The HMMWV M1151's driver's seat (millimetres, life size;
    /// `tools/models/build_cockpit_humvee.py`): its display in the middle of the cab with the
    /// buttons round it (`mfd::CarPage`), the switch box on the dashboard's top (the autopilot,
    /// the gunner's seat, the driver's vision enhancer), the GPS receiver's screen. Its gauges
    /// are the model's own (`cockpit3d::vehicle`).
    pub fn humvee() -> Self {
        let key = |k: f32, elem, effect| Placed {
            elem,
            rect: rect(-400.0 + 70.0 * k, 0.0, 60.0, 24.0),
            cap: Some(effect),
            round: false,
        };
        Self {
            style: PanelStyle::Humvee,
            items: vec![
                key(0.0, Elem::Lamp(LampId::Auto, Some("AUTO")), Effect::Action(Action::Autopilot)),
                key(1.0, Elem::Label("GUNNER", 47, 33), Effect::Console(ConsoleKey::Seat)),
                key(2.0, Elem::Label("DVE", 47, 33), Effect::Console(ConsoleKey::Dve)),
                Placed {
                    elem: Elem::Dagr,
                    rect: rect(-400.0, 40.0, 60.0, 46.0),
                    cap: None,
                    round: false,
                },
            ],
            adi: rect(0.0, 0.0, 0.0, 0.0),
            mfds: vec![MfdUnit {
                side: MfdSide::Left,
                screen: rect(-125.0, -97.5, 250.0, 195.0),
                osbs: true,
            }],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The AH-1Z's panel: the UH-60A's (millimetres, life size; `tools/models/build_cockpit_ah1z.py`)
    /// narrowed to the pilot's cockpit, after the AH-1Z's: the two MFDs side by side under the
    /// warning lights, the standby airspeed indicator, altimeter and clock with the AOA and
    /// vertical velocity tapes left of them, the engine gauges right of them, the standby
    /// attitude indicator between the groups under them. The CDU, the cautions and the
    /// countermeasures stay on the console (here the pedestal between the knees). No gear
    /// lights (skids); the AUTO cap under BAY.
    pub fn ah1z() -> Self {
        let u = Self::uh60_panel();
        let items = u
            .items
            .iter()
            .filter(|p| !matches!(p.elem, Elem::GearLights))
            .map(|p| {
                let r = p.rect;
                let at = |x: f32, y: f32| rect(x, y, r.w, r.h);
                let rect = match p.elem {
                    Elem::Dial(Dial::Aoa) => at(-372.0, -60.0),
                    Elem::Dial(Dial::Vvi) => at(-372.0, -2.0),
                    Elem::Dial(Dial::Airspeed) => at(-322.0, -60.0),
                    Elem::Dial(Dial::Altimeter) => at(-322.0, -10.0),
                    Elem::Dial(Dial::Clock) => at(-322.0, 40.0),
                    Elem::Dial(Dial::Rpm) => at(280.0, -60.0),
                    Elem::Dial(Dial::Ftit) => at(280.0, -10.0),
                    Elem::Dial(Dial::Oil) => at(330.0, -60.0),
                    Elem::Dial(Dial::Nozzle) => at(330.0, -10.0),
                    Elem::Lamp(LampId::Auto, _) => at(-180.0, 128.0),
                    Elem::Lamp(LampId::Hover, _) => at(-139.0, 128.0),
                    _ => r,
                };
                Placed { rect, ..*p }
            })
            // The helmet display's mode right of HOVER.
            .chain([Placed {
                elem: Elem::Lamp(LampId::Hmd, None),
                rect: rect(-98.0, 128.0, 38.0, 14.0),
                cap: Some(Effect::Action(Action::HmdMode)),
                round: false,
            }])
            .collect();
        Self { style: PanelStyle::Ah1z, items, adi: rect(-34.0, 110.0, 68.0, 68.0), ..u }
    }

    /// The AH-64D pilot's (rear seat) panel: the AH-1Z's (millimetres, life size;
    /// `tools/models/build_cockpit_ah64.py`) after the AH-64D's: the two MFDs side by side, the
    /// up-front display (the `ded` with its two rows of caps) over the left one, the warning
    /// lights in two rows over the right one, the standby instruments left and the engine
    /// gauges right of the MFDs, the standby attitude indicator between them under them. The
    /// cautions and the countermeasures on the short pedestal under the panel, ahead of the
    /// centre cyclic.
    pub fn ah64() -> Self {
        let a = Self::ah1z();
        let items = a
            .items
            .iter()
            .map(|p| {
                let r = p.rect;
                let by = |dx: f32, dy: f32| rect(r.x + dx, r.y + dy, r.w, r.h);
                let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
                let rect = match p.elem {
                    // The up-front display's caps from the console over the left MFD.
                    _ if cx >= 1500.0 && cy < -40.0 => by(-2190.0, -60.0),
                    // The left MFD's warning lights over the right MFD's.
                    _ if cx > -200.0 && cx < -100.0 && cy < -90.0 => by(290.0, -40.0),
                    _ => r,
                };
                Placed { rect, ..*p }
            })
            .collect();
        let mut items: Vec<Placed> = items;
        ah64_engine_panel(&mut items);
        let ded = a.ded.map(|r| rect(r.x - 2190.0, r.y - 60.0, r.w, r.h));
        Self { style: PanelStyle::Ah64, items, ded, ..a }
    }

    /// The AH-64D copilot/gunner's (front seat) panel (millimetres, life size;
    /// `tools/models/build_cockpit_ah64_cpg.py`): low, three displays across it, the TEDAC's
    /// in the middle (the third MFD, `MfdSide::Third`) between the two MFDs, the up-front
    /// display over the TEDAC, the warning lights over the MFDs; under the left MFD the flight
    /// control caps, under the right one the fuel, engine readouts and EMV gauge, the small
    /// standby attitude indicator under the TEDAC. No standby or engine dials. The cautions and
    /// the countermeasures on the TEDAC's console between its hand grips under the panel.
    pub fn ah64_cpg() -> Self {
        use LampId::*;
        let a = Self::ah1z();
        let items = a
            .items
            .iter()
            .filter(|p| {
                !matches!(
                    p.elem,
                    Elem::Dial(
                        Dial::Airspeed
                            | Dial::Altimeter
                            | Dial::Aoa
                            | Dial::Vvi
                            | Dial::Clock
                            | Dial::Rpm
                            | Dial::Ftit
                            | Dial::Oil
                            | Dial::Nozzle
                    )
                )
            })
            .map(|p| {
                let r = p.rect;
                let by = |dx: f32, dy: f32| rect(r.x + dx, r.y + dy, r.w, r.h);
                let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
                let rect = match p.elem {
                    // The up-front display's caps from the console over the TEDAC.
                    _ if cx >= 1500.0 && cy < -40.0 => by(-2000.0, -38.0),
                    _ if cx >= 1500.0 => r,
                    // The warning lights over the MFDs, at the panel's outer edges.
                    _ if cy < -90.0 => by(180f32.copysign(cx), 0.0),
                    // The flight control caps over the left MFD, inboard of its warning
                    // lights (the TEDAC's grips hang under the MFDs): two rows of three.
                    Elem::Lamp(id, _) if cy > 90.0 && cx < 0.0 => {
                        let k = [Flaps, Brake, Bay, Auto, Hover, Hmd]
                            .iter()
                            .position(|&l| l == id)
                            .unwrap_or(0) as f32;
                        let (col, row) = (k % 3.0, (k / 3.0).floor());
                        rect(-208.0 + 41.0 * col, -146.0 + 18.0 * row, r.w, r.h)
                    }
                    // The fuel, engine readouts and EMV gauge over the right one.
                    _ if cy > 90.0 => by(20.0, -271.0),
                    _ => r,
                };
                Placed { rect, ..*p }
            })
            .collect();
        let ded = a.ded.map(|r| rect(r.x - 2000.0, r.y - 38.0, r.w, r.h));
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let (w, h) = (170.0, 170.0 * hires);
        let unit =
            |side: MfdSide, x: f32, y: f32| MfdUnit { side, screen: rect(x, y, w, h), osbs: true };
        let tedac = unit(MfdSide::Third, -w / 2.0, TEDAC_Y);
        let mut items: Vec<Placed> = items;
        items.extend(tedac_labels(tedac.screen));
        Self {
            style: PanelStyle::Ah64Cpg,
            items,
            adi: TEDAC_ADI,
            mfds: vec![
                unit(MfdSide::Left, -340.0, -h / 2.0),
                unit(MfdSide::Right, 170.0, -h / 2.0),
                tedac,
            ],
            ded,
            ..a
        }
    }

    /// The Tornado GR4's front panel after the ASSTA display upgrade (millimetres, x right and
    /// y down, life size, the origin on the centre line; `tools/models/build_cockpit_tornado.py`):
    /// mostly round instruments round one large display.
    /// - The centre: under the HUD the up-front controls (the data entry display between two
    ///   blocks of six caps: the HUD modes, LOCK, DCLT, NVG left; ILS, MENU, VOL, TIME, STPT, ORD
    ///   right; a row of eight keys under them), under them the pilot's head-down display (the
    ///   cockpit's one MFD, the left MFD), then the fuel quantity with the thrust
    ///   readout and the EMV gauge.
    /// - Left of it, top to bottom: the terrain following radar's E-scope (`tfr`) with the
    ///   master caution and the threat lights beside it, the attitude indicator (`adi`) with the
    ///   AOA and vertical velocity tapes, the airspeed indicator and the altimeter side by side,
    ///   the HSI (`hsi`) and the clock.
    /// - Right of it: the square radar warning display (`rwr`) with the fire, engine, flight
    ///   control and jammer / avionics damage lights beside it, the engine instruments (a
    ///   column for each engine, the left engine's on the left: RPM, turbine blade temperature
    ///   and nozzle from the top), the caution lights.
    /// - The knee panels (their own parts of the layout, built sloping down from the panel's
    ///   foot against the side walls): left (`TORNADO_LEFT_KNEE`) the gear lights with FLAPS,
    ///   BRAKE and AUTO (the gear handle and the target buttons are modelled), right
    ///   (`TORNADO_RIGHT_KNEE`) the countermeasures.
    ///
    /// No BAY cap: the stores hang under the fuselage and the wings.
    pub fn tornado() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Up-front controls (black on grey as the F-16's keys): two columns of three caps either
        // side of the data entry display, a row of eight keys under them.
        const KEY: (u8, u8) = (5, 14);
        const UFC: f32 = -268.0;
        let caps = [
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (Elem::Lamp(Air, None), Some(E::HudMode(1))),
            (Elem::Lamp(Gnd, None), Some(E::HudMode(2))),
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (Elem::Label("DCLT", KEY.0, KEY.1), Some(E::Action(Action::HudDeclutter))),
            (Elem::Label("NVG", KEY.0, KEY.1), Some(E::Action(Action::Nvg))),
            (Elem::Label("ILS", KEY.0, KEY.1), Some(E::Action(Action::Ils))),
            (Elem::Label("MENU", KEY.0, KEY.1), Some(E::Action(Action::Menu))),
            (Elem::Label("VOL", KEY.0, KEY.1), Some(E::Action(Action::Volume))),
            (Elem::Label("TIME", KEY.0, KEY.1), Some(E::TimeToggle)),
            (Elem::Label("STPT", KEY.0, KEY.1), Some(E::Action(Action::SelectWaypoint))),
            (Elem::Label("ORD", KEY.0, KEY.1), Some(E::Action(Action::MissionOrders))),
        ];
        for (k, (elem, cap)) in caps.into_iter().enumerate() {
            let (block, i) = (k / 6, k % 6);
            let x = [-98.0, 54.0][block] + 24.0 * (i % 2) as f32;
            put(elem, rect(x, UFC + 14.0 * (i / 2) as f32, 20.0, 12.0), cap, false);
        }
        for (k, label) in
            ["COM1", "COM2", "IFF", "TCN", "IDM", "RCL", "ENTR", "CLR"].into_iter().enumerate()
        {
            put(
                Elem::Label(label, KEY.0, KEY.1),
                rect(-98.0 + 25.0 * k as f32, UFC + 46.0, 21.0, 12.0),
                None,
                false,
            );
        }
        // Under the display: the fuel quantity, thrust and the EMV gauge.
        put(Elem::Dial(Dial::Fuel), rect(-74.0, -30.0, 42.0, 42.0), None, true);
        put(Elem::Lamp(LowFuel, Some("LOW\nFUEL")), rect(-26.0, -26.0, 30.0, 13.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(-26.0, -8.0, 30.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(6.0, -8.0, 34.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(-74.0, 20.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(-52.0, 20.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(34.0, 20.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(56.0, 20.0, 18.0, 13.0), None, false);
        // Left: the master caution and the threat lights beside the E-scope, the tapes beside
        // the attitude indicator, the round flight instruments under it.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-262.0, -254.0, 40.0, 14.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-220.0, -254.0, 24.0, 14.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-262.0, -237.0, 20.0, 11.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-240.0, -237.0, 20.0, 11.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-218.0, -237.0, 22.0, 11.0), None, false);
        put(Elem::Dial(Dial::Aoa), rect(-234.0, -180.0, 16.0, 52.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(-212.0, -180.0, 16.0, 52.0), None, false);
        put(Elem::Dial(Dial::Airspeed), rect(-238.0, -106.0, 54.0, 54.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(-176.0, -106.0, 54.0, 54.0), None, true);
        put(Elem::Dial(Dial::Clock), rect(-234.0, -40.0, 44.0, 44.0), None, true);
        // Right: the warning lights beside the radar warning display, the engine instruments
        // and the caution lights under it.
        put(Elem::Lamp(Fire, Some("ENG\nFIRE")), rect(196.0, -254.0, 24.0, 14.0), None, false);
        put(Elem::Lamp(Eng, Some("ENGINE")), rect(222.0, -254.0, 40.0, 14.0), None, false);
        put(Elem::Lamp(Fc, Some("FLCS")), rect(196.0, -237.0, 22.0, 11.0), None, false);
        put(Elem::Lamp(Jam, None), rect(220.0, -237.0, 20.0, 11.0), None, false);
        put(Elem::Lamp(Av, None), rect(242.0, -237.0, 20.0, 11.0), None, false);
        for engine in 0..2u8 {
            for (row, dial) in [Dial::EngRpm(engine), Dial::EngTbt(engine), Dial::EngNozzle(engine)]
                .into_iter()
                .enumerate()
            {
                let r = rect(120.0 + 56.0 * engine as f32, -180.0 + 56.0 * row as f32, 50.0, 50.0);
                put(Elem::Dial(dial), r, None, true);
            }
        }
        for (k, elem) in [
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Bd, None),
            Elem::Lamp(Blank, None),
            Elem::Label("ELEC\nSYS", 16, 43),
            Elem::Label("HYD\nPRESS", 16, 43),
            Elem::Label("OXY\nLOW", 16, 43),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(120.0 + 35.0 * (k % 3) as f32, -2.0 + 17.0 * (k / 3) as f32, 32.0, 14.0);
            put(elem, r, None, false);
        }
        // The left knee panel: the gear lights over FLAPS, BRAKE and AUTO (the gear handle and
        // the target buttons beside and under them are the model's).
        let (lx, ly) = (TORNADO_LEFT_KNEE.x, TORNADO_LEFT_KNEE.y);
        put(Elem::GearLights, rect(lx + 10.0, ly + 10.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes), (Auto, Action::Autopilot)]
                .into_iter()
                .enumerate()
        {
            let r = rect(lx + 11.0, ly + 52.0 + 18.0 * k as f32, 38.0, 14.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        // The right knee panel: the countermeasures.
        let (rx, ry) = (TORNADO_RIGHT_KNEE.x, TORNADO_RIGHT_KNEE.y);
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = ry + 14.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(rx + 22.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(rx + 55.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(rx + 78.0, y, 16.0, 13.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(rx + 22.0 + 38.0 * k as f32, ry + 70.0, 34.0, 13.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }

        // The head-down display: the HIRES canvas' shape, 150 mm wide.
        let (w, h) = (150.0, 150.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        Self {
            style: PanelStyle::Tornado,
            items,
            adi: rect(-184.0, -190.0, 72.0, 72.0),
            mfds: vec![MfdUnit {
                side: MfdSide::Left,
                screen: rect(-w / 2.0, -182.0, w, h),
                osbs: true,
            }],
            rwr: Some(rect(112.0, -262.0, 72.0, 72.0)),
            hsi: Some(rect(-176.0, -44.0, 58.0, 58.0)),
            tfr: Some(rect(-180.0, -264.0, 64.0, 64.0)),
            ded: Some(rect(-46.0, UFC, 92.0, 92.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32)),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The Tornado GR4's rear cockpit after the ASSTA display upgrade (millimetres, x right and
    /// y down, life size, the origin on the centre line; `tools/models/build_cockpit_tornado.py
    /// --seat wso`): the weapon systems officer's three large displays across the top of the
    /// panel (the left and right MFDs either side of the third, which stands a little higher)
    /// and a smaller one (the fourth) low in the middle. No HUD and no flight controls: his
    /// hand controller on the pedestal under the small display slews the sensor of interest.
    /// - Left of the small display: the standby airspeed indicator, attitude indicator (`adi`)
    ///   and altimeter, under them the master caution and the threat lights, the clock.
    /// - Right of it: the weapon keys (WPN SEL, the red REL, LOCK, UNLK), the countermeasures
    ///   and the jammers' keys, MENU and VOL.
    pub fn tornado_wso() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        const KEY: (u8, u8) = (5, 14);
        // Left: the standby instruments, the master caution and threat lights, the clock.
        put(Elem::Dial(Dial::Airspeed), rect(-300.0, -62.0, 50.0, 50.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(-170.0, -62.0, 50.0, 50.0), None, true);
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-300.0, 8.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-252.0, 8.0, 40.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-300.0, 28.0, 44.0, 14.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-252.0, 28.0, 40.0, 14.0), None, false);
        put(Elem::Lamp(Lock, None), rect(-300.0, 46.0, 44.0, 14.0), None, false);
        put(Elem::Lamp(Stall, None), rect(-252.0, 46.0, 40.0, 14.0), None, false);
        put(Elem::Dial(Dial::Clock), rect(-200.0, 10.0, 48.0, 48.0), None, true);
        // Right: the weapon keys in a row, the release under a red legend.
        let keys = [
            ("WPN\nSEL", KEY, Action::SelectWeapon),
            ("REL", (15, 54), Action::FireWeapon),
            ("LOCK", KEY, Action::LockCursor),
            ("UNLK", KEY, Action::ClearTarget),
            ("NEAR", KEY, Action::NearestTarget),
        ];
        for (k, (label, colours, action)) in keys.into_iter().enumerate() {
            let r = rect(104.0 + 40.0 * k as f32, -62.0, 36.0, 22.0);
            put(Elem::Label(label, colours.0, colours.1), r, Some(E::Action(action)), false);
        }
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = -30.0 + 18.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(104.0, y, 36.0, 14.0), cap, false);
            put(Elem::Led(led), rect(144.0, y, 22.0, 14.0), None, false);
            put(Elem::Lamp(act, None), rect(170.0, y, 16.0, 14.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(200.0 + 44.0 * k as f32, -30.0, 40.0, 14.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        put(Elem::Lamp(Jam, None), rect(200.0, -12.0, 40.0, 14.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(244.0, -12.0, 40.0, 14.0), None, false);
        put(
            Elem::Label("MENU", KEY.0, KEY.1),
            rect(200.0, 8.0, 40.0, 16.0),
            Some(E::Action(Action::Menu)),
            false,
        );
        put(
            Elem::Label("VOL", KEY.0, KEY.1),
            rect(244.0, 8.0, 40.0, 16.0),
            Some(E::Action(Action::Volume)),
            false,
        );
        put(
            Elem::Label("FLIR", KEY.0, KEY.1),
            rect(200.0, 28.0, 40.0, 16.0),
            Some(E::Action(Action::Flir)),
            false,
        );
        put(
            Elem::Label("STPT", KEY.0, KEY.1),
            rect(244.0, 28.0, 40.0, 16.0),
            Some(E::Action(Action::SelectWaypoint)),
            false,
        );

        // The HIRES canvas' shape: the large displays 160 mm wide, the small one 112.
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let (w, small) = (160.0, 112.0);
        let unit = |side, screen| MfdUnit { side, screen, osbs: true };
        Self {
            style: PanelStyle::TornadoWso,
            items,
            adi: rect(-240.0, -68.0, 60.0, 60.0),
            mfds: vec![
                unit(MfdSide::Left, rect(-130.0 - w, -226.0, w, w * hires)),
                unit(MfdSide::Right, rect(130.0, -226.0, w, w * hires)),
                unit(MfdSide::Third, rect(-w / 2.0, -252.0, w, w * hires)),
                unit(MfdSide::Fourth, rect(-small / 2.0, -64.0, small, small * hires)),
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: None,
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The A-10C's panel (millimetres, x right and y down, life size, the origin at the attitude
    /// indicator's centre; `tools/models/build_cockpit_a10.py`), after the A-10C's front dash
    /// (the DCS A-10C II manual's figures 73, 87, 93, 101 and the Air Force museum's cockpit):
    /// - The up-front controller under the HUD (y < -205, on the HUD's body above the glare
    ///   shield): the keypad left (T-ILS, STPT, TIME and MARK work), the data entry display in
    ///   the middle with DCLT, NVG, MENU and COM1 (volume) under it, the master caution and the
    ///   HUD mode lamps (NAV, A-A, A-G) right among the function keys (modelled blank).
    /// - Under the glare shield: the left engine's, the APU's and the right engine's fire
    ///   handles' lights.
    /// - The centre stack (|x| <= 75): the countermeasures set control (the jammer and missile
    ///   warning windows with their buttons, the chaff and flare window, the RWR's PRI, SEP and
    ///   UNK buttons), the large attitude indicator, the HSI, under it the navigation mode
    ///   select panel's place (the target buttons, modelled) and the game's own caps and lights
    ///   (chaff, flare, decoy, IR jammer; the jammer, emission and caution lights).
    /// - Left of it (|x| 80..165): the gun ready and nose wheel steering lights, the RWR scope,
    ///   the airspeed indicator; right of it the marker and canopy lights, the vertical velocity
    ///   indicator and the altimeter.
    /// - The wings (172 < |x| <= 395): the two MFCDs, 150 mm screens.
    /// - The lower panel, wider (|x| <= 400, y > 60): left the landing gear and flap panel (the
    ///   gear lights, the flap, brake and autopilot caps, the downlock override; the handle
    ///   modelled), the armament HUD control panel (modelled), the standby attitude indicator
    ///   and the UHF repeater over the digital clock and the AOA indicator; right the engine
    ///   monitoring instruments (twelve: each engine's ITT and fan speed, core speed and fuel
    ///   flow, oil pressure; the APU's speed and EGT) and the fuel quantity indicator.
    pub fn a10() -> Self {
        use crate::warthog::{ClockKey, Face as W};
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Black on grey keys, white on black legends; unlit legends of the lights the game
        // doesn't drive (red, amber, green).
        const KEY: (u8, u8) = (5, 14);
        const LEGEND: (u8, u8) = (15, 5);
        const WARN: (u8, u8) = (54, 55);
        const CAUTION: (u8, u8) = (16, 43);
        const ADVISORY: (u8, u8) = (45, 44);
        let legend = |label| Elem::Label(label, LEGEND.0, LEGEND.1);
        // Up-front controller: the keypad (as the F-16's), the keys under the data entry
        // display, the master caution and the HUD modes right (the function keys round them are
        // modelled blank).
        const KEYS: [(&str, Option<Effect>); 12] = [
            ("1\nT-ILS", Some(E::Action(Action::Ils))),
            ("2", None),
            ("3", None),
            ("4\nSTPT", Some(E::Action(Action::SelectWaypoint))),
            ("5", None),
            ("6\nTIME", Some(E::TimeToggle)),
            ("7\nMARK", Some(E::Action(Action::DesignateTarget))),
            ("8", None),
            ("9", None),
            ("RCL", None),
            ("0", None),
            ("ENT", None),
        ];
        for (k, (label, cap)) in KEYS.into_iter().enumerate() {
            put(
                Elem::Label(label, KEY.0, KEY.1),
                rect(-126.0 + 18.0 * (k % 3) as f32, -306.0 + 15.0 * (k / 3) as f32, 16.0, 13.0),
                cap,
                false,
            );
        }
        for (k, (label, cap)) in [
            ("DCLT", E::Action(Action::HudDeclutter)),
            ("NVG", E::Action(Action::Nvg)),
            ("MENU", E::Action(Action::Menu)),
            ("COM1", E::Action(Action::Volume)),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                Elem::Label(label, KEY.0, KEY.1),
                rect(-68.0 + 22.0 * k as f32, -261.0, 20.0, 13.0),
                Some(cap),
                false,
            );
        }
        let mc = Some(E::Action(Action::MasterCaution));
        for (k, (elem, cap)) in [
            (Elem::Lamp(Mw, Some("MASTER\nCAUTION")), mc),
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (Elem::Lamp(Air, Some("A-A")), Some(E::HudMode(1))),
            (Elem::Lamp(Gnd, Some("A-G")), Some(E::HudMode(2))),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(24.0 + 34.0 * (k % 2) as f32, -306.0 + 15.0 * (k / 2) as f32, 30.0, 13.0);
            put(elem, r, cap, false);
        }
        // The fire handles' lights under the glare shield (both engines' light with an engine
        // fire): the left engine's over the RWR, the APU's over the CMSC, the right engine's
        // over the vertical velocity indicator.
        put(Elem::Lamp(Fire, Some("FIRE\nL ENG")), rect(-163.0, -198.0, 82.0, 13.0), None, false);
        put(Elem::Label("FIRE\nAPU", WARN.0, WARN.1), rect(-41.0, -198.0, 82.0, 13.0), None, false);
        put(Elem::Lamp(Fire, Some("FIRE\nR ENG")), rect(81.0, -198.0, 82.0, 13.0), None, false);
        // The gun ready and nose wheel steering lights over the RWR scope, the marker beacon
        // and canopy lights over the vertical velocity indicator.
        for (k, (label, (fg, bg))) in [
            ("GUN\nREADY", ADVISORY),
            ("NWS", ADVISORY),
            ("MARKER\nBEACON", ADVISORY),
            ("CANOPY", CAUTION),
        ]
        .into_iter()
        .enumerate()
        {
            let x = [-163.0, -121.0, 81.0, 123.0][k];
            put(Elem::Label(label, fg, bg), rect(x, -137.0, 40.0, 12.0), None, false);
        }
        // The countermeasures set control over the attitude indicator: the jammer's window with
        // its button (the jammer on and off) over the missile warning system's, the chaff and
        // flare window right over the RWR's priority, separate and unknown buttons.
        put(legend("JMR"), rect(-45.0, -158.0, 34.0, 6.0), None, false);
        put(
            Elem::Arrow(Arrow::Right, KEY.0, KEY.1),
            rect(-71.0, -150.0, 11.0, 11.0),
            Some(E::Action(Action::Ecm)),
            false,
        );
        put(Elem::A10(W::Jmr), rect(-57.0, -151.0, 60.0, 13.0), None, false);
        put(legend("MWS"), rect(-45.0, -137.0, 34.0, 6.0), None, false);
        put(Elem::Arrow(Arrow::Right, KEY.0, KEY.1), rect(-71.0, -129.0, 11.0, 11.0), None, false);
        put(Elem::A10(W::Mws), rect(-57.0, -130.0, 60.0, 13.0), None, false);
        put(legend("CHAFF - FLARE"), rect(6.0, -158.0, 64.0, 6.0), None, false);
        put(Elem::A10(W::ChaffFlare), rect(6.0, -151.0, 64.0, 13.0), None, false);
        put(legend("RWR"), rect(22.0, -137.0, 32.0, 6.0), None, false);
        for (k, (id, label, action)) in
            [(RwrPri, "PRI", Action::RwrPriority), (RwrSep, "SEP", Action::RwrSeparate)]
                .into_iter()
                .enumerate()
        {
            let r = rect(8.0 + 22.0 * k as f32, -129.0, 19.0, 12.0);
            put(Elem::Lamp(id, Some(label)), r, Some(E::Action(action)), false);
        }
        put(Elem::Label("UNK", 47, 44), rect(52.0, -129.0, 19.0, 12.0), None, false);
        // Flight instruments: the RWR scope (the layout's `rwr`) over the airspeed indicator
        // left of the attitude indicator, the vertical velocity indicator over the altimeter
        // right of it (3 inch instruments).
        put(Elem::Dial(Dial::Airspeed), rect(-158.5, -28.5, 73.0, 73.0), None, true);
        put(Elem::Dial(Dial::Climb), rect(85.5, -114.5, 73.0, 73.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(85.5, -28.5, 73.0, 73.0), None, true);
        // Under the left MFCD: the standby attitude indicator and the UHF repeater over the
        // digital clock (its SEL and CTRL buttons under the display) and the AOA indicator.
        put(Elem::Dial(Dial::StbyAttitude), rect(-208.0, 74.0, 52.0, 52.0), None, true);
        put(Elem::A10(W::Uhf), rect(-137.0, 92.0, 44.0, 12.0), None, false);
        put(legend("UHF"), rect(-125.0, 107.0, 20.0, 6.0), None, false);
        put(Elem::A10(W::Clock), rect(-205.0, 136.0, 46.0, 46.0), None, true);
        for (k, key) in [ClockKey::Sel, ClockKey::Ctrl].into_iter().enumerate() {
            let r = rect(-209.0 + 36.0 * k as f32, 186.0, 18.0, 8.0);
            put(Elem::Label(key.label(), LEGEND.0, LEGEND.1), r, Some(E::A10Clock(key)), false);
        }
        put(Elem::Dial(Dial::AoaUnits), rect(-142.0, 139.0, 54.0, 54.0), None, true);
        // The landing gear and flap panel: the gear lights over the flap, brake and autopilot
        // caps, the downlock override right of them (the handle modelled under it).
        put(Elem::GearLights, rect(-394.0, 112.0, 36.0, 30.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes), (Auto, Action::Autopilot)]
                .into_iter()
                .enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(-394.0, 150.0 + 17.0 * k as f32, 36.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        put(Elem::Hazard, rect(-353.0, 120.0, 30.0, 20.0), None, false);
        // The engine monitoring instruments under the altimeter and the right MFCD (2 inch
        // instruments, three rows of four): the engines' interstage turbine temperatures and
        // fan speeds, core speeds and fuel flows, oil pressures and the APU's speed and EGT.
        for (k, dial) in [
            Dial::EngTbt(0),
            Dial::EngTbt(1),
            Dial::EngFan(0),
            Dial::EngFan(1),
            Dial::EngRpm(0),
            Dial::EngRpm(1),
            Dial::EngFlow(0),
            Dial::EngFlow(1),
            Dial::EngOil(0),
            Dial::EngOil(1),
            Dial::ApuRpm,
            Dial::ApuEgt,
        ]
        .into_iter()
        .enumerate()
        {
            let (col, row) = ((k % 4) as f32, (k / 4) as f32);
            put(
                Elem::Dial(dial),
                rect(80.5 + 55.0 * col, 56.5 + 55.0 * row, 47.0, 47.0),
                None,
                true,
            );
        }
        // The fuel quantity indicator right of them.
        put(Elem::Dial(Dial::Fuel), rect(312.0, 87.0, 66.0, 66.0), None, true);
        // Down the centre stack under the navigation mode select panel's target buttons: the
        // game's countermeasure caps (chaff, flare, decoy, IR jammer), the decoys left and the
        // lights (jammer, avionics; fuel, low fuel, engine, flight controls; stall, emission).
        for (k, (label, action)) in
            [("CHAFF", Action::Chaff), ("FLARE", Action::Flare), ("DECOY", Action::Decoy)]
                .into_iter()
                .enumerate()
        {
            let r = rect(-74.0 + 37.0 * k as f32, 248.0, 35.0, 13.0);
            put(Elem::Label(label, 47, 38), r, Some(E::Action(action)), false);
        }
        put(
            Elem::Lamp(Irj, None),
            rect(37.0, 248.0, 35.0, 13.0),
            Some(E::Action(Action::IrJammer)),
            false,
        );
        put(Elem::Led(LedId::Decoys), rect(-74.0, 264.0, 35.0, 13.0), None, false);
        for (k, elem) in [
            Elem::Lamp(DecoyAct, None),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(Fuel, None),
            Elem::Lamp(LowFuel, Some("LOW\nFUEL")),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::Lamp(Fc, Some("FLT\nCTL")),
            Elem::Lamp(Stall, None),
            Elem::Lamp(EmvWarn, Some("EMV")),
        ]
        .into_iter()
        .enumerate()
        {
            let i = k + 1;
            let r = rect(-74.0 + 37.0 * (i % 4) as f32, 264.0 + 16.0 * (i / 4) as f32, 35.0, 13.0);
            put(elem, r, None, false);
        }

        // The cold start panels (`cold::a10`): their plates, the switches standing on them.
        // ENGINE START on the left console's top and ELECTRICAL POWER and the AAP on the
        // right one's (layout x across a console from its middle at -/+ CONSOLE_MID, y aft
        // from the consoles' front; read looking forward), the AHCP on the front panel.
        {
            use crate::cold::Key::A10 as C;
            use crate::cold::a10::{self as hog, Key as H};
            use crate::cold::plates::Plate;
            for (plate, at) in A10_PLATES {
                let size = plate.size();
                put(Elem::ColdPlate(plate), rect(at.0, at.1, size.0, size.1), None, false);
            }
            let switches = [
                (Plate::A10Elec, hog::APU_GEN, H::ApuGen),
                (Plate::A10Elec, hog::INVERTER, H::Inverter),
                (Plate::A10Elec, hog::BATTERY, H::Battery),
                (Plate::A10Elec, hog::AC_GEN[0], H::AcGenL),
                (Plate::A10Elec, hog::AC_GEN[1], H::AcGenR),
                (Plate::A10EngStart, hog::APU, H::Apu),
                (Plate::A10Aap, hog::CDU, H::Cdu),
                (Plate::A10Aap, hog::EGI, H::Egi),
                (Plate::A10Ahcp, hog::ahcp_switch(3, 0), H::Cicu),
                (Plate::A10Ahcp, hog::ahcp_switch(3, 1), H::Jtrs),
                (Plate::A10Ahcp, hog::ahcp_switch(3, 2), H::Iffcc(true)),
            ];
            for (plate, at, key) in switches {
                let (x, y) = a10_plate(plate);
                let r = rect(x + at.0 - 7.0, y + at.1 - 9.0, 14.0, 18.0);
                let label = crate::cockpit3d::PanelKey::label(C(key));
                put(Elem::Label(label, LEGEND.0, LEGEND.1), r, Some(E::Cold(C(key))), false);
            }
        }

        // The MFCDs' screens: the HIRES canvas' shape, 150 mm wide.
        let (w, h) = (150.0, 150.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        Self {
            style: PanelStyle::A10,
            items,
            adi: rect(-68.0, -68.0, 136.0, 136.0),
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: rect(-347.0, -88.5, w, h), osbs: true },
                MfdUnit { side: MfdSide::Right, screen: rect(197.0, -88.5, w, h), osbs: true },
            ],
            rwr: Some(rect(-157.0, -113.0, 70.0, 70.0)),
            hsi: Some(rect(-56.5, 98.5, 113.0, 113.0)),
            tfr: None,
            ded: Some(rect(-68.0, -306.0, 86.0, 86.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32)),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The AV-8B Night Attack's panel (millimetres, x right and y down, life size, the origin at
    /// the panel's centre under the up-front controller; `tools/models/build_cockpit_av8b.py`):
    /// - The up-front controller under the HUD (|x| <= 100, y < -10, raised off the panel): the
    ///   scratchpad (the `ded`) between the COMM 1 / COMM 2 channel windows, two rows of function
    ///   keys (TMR = time, TCN = steerpoint, AWL = ILS, ALT = autopilot), the keypad (as the
    ///   A-10's) with ON/OFF and I/P left of it and CLR / SVE right; the option display unit's
    ///   five windows down its right edge (DCLT, NVG, MENU, VOL, A/A), one more left.
    /// - The two MFDs either side (128 mm screens in square bezels, the right one 14 mm lower).
    /// - Left of the left MFD: the master mode buttons (NAV, VSTOL, A/G), the striped master arm
    ///   and the launch flare switch, the RWR scope under them. Right of the right MFD: the engine display panel (the
    ///   nozzle angle needle, RPM) and the RWR / ECM lights and switches with the countermeasure
    ///   counts.
    /// - Under the controller: the master caution and warning lights, the standby attitude
    ///   indicator with the airspeed indicator and altimeter either side, the AOA and vertical
    ///   velocity tapes and the clock under them; the target buttons (modelled) below.
    /// - The lower panel: left the gear lights (the handle modelled), the flaps panel (CRUISE /
    ///   AUTO / STOL) and the armament panel (MODE, FUZ, QTY, MULT, INTV, the stations 1-7, JETT);
    ///   right the fuel panel (BINGO) and the caution lights.
    pub fn av8b() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Black on grey keys, white on black legends, amber windows; unlit legends of the
        // lights the game doesn't drive (red, amber, green).
        const KEY: (u8, u8) = (5, 14);
        const LEGEND: (u8, u8) = (15, 5);
        const WINDOW: (u8, u8) = (40, 5);
        const WARN: (u8, u8) = (54, 55);
        const CAUTION: (u8, u8) = (16, 43);
        const ADVISORY: (u8, u8) = (45, 44);
        let key = |label| Elem::Label(label, KEY.0, KEY.1);
        let legend = |label| Elem::Label(label, LEGEND.0, LEGEND.1);
        // Up-front controller: the channel windows either side of the scratchpad.
        let ded = rect(-44.0, -146.0, 88.0, 88.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        let window = |label| Elem::Label(label, WINDOW.0, WINDOW.1);
        put(window("COMM 1\n12"), rect(-72.0, -144.0, 24.0, 14.0), None, false);
        put(window("COMM 2\n3"), rect(48.0, -144.0, 24.0, 14.0), None, false);
        // The function keys in two rows under it.
        for (k, (label, cap)) in [
            ("TMR", Some(E::TimeToggle)),
            ("TOO", None),
            ("IFF", None),
            ("TCN", Some(E::Action(Action::SelectWaypoint))),
            ("AWL", Some(E::Action(Action::Ils))),
            ("WPN", None),
            ("WOF", None),
            ("BCN", None),
            ("ALT", Some(E::Action(Action::Autopilot))),
            ("EMCON", None),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(-63.0 + 26.0 * (k % 5) as f32, -104.0 + 15.0 * (k / 5) as f32, 22.0, 12.0);
            put(key(label), r, cap, false);
        }
        // The keypad (the A-10's working keys), ON/OFF and I/P left of it, CLR and SVE right.
        const KEYS: [(&str, Option<Effect>); 12] = [
            ("1\nT-ILS", Some(E::Action(Action::Ils))),
            ("2", None),
            ("3", None),
            ("4\nSTPT", Some(E::Action(Action::SelectWaypoint))),
            ("5", None),
            ("6\nTIME", Some(E::TimeToggle)),
            ("7\nMARK", Some(E::Action(Action::DesignateTarget))),
            ("8", None),
            ("9", None),
            ("-", None),
            ("0", None),
            ("ENT", None),
        ];
        for (k, (label, cap)) in KEYS.into_iter().enumerate() {
            put(
                key(label),
                rect(-28.0 + 20.0 * (k % 3) as f32, -72.0 + 15.0 * (k / 3) as f32, 18.0, 13.0),
                cap,
                false,
            );
        }
        for (k, label) in ["ON/OFF", "I/P", "CLR", "SVE"].into_iter().enumerate() {
            let x = if k < 2 { -60.0 } else { 36.0 };
            put(key(label), rect(x, -72.0 + 15.0 * (k % 2) as f32, 24.0, 12.0), None, false);
        }
        // The option display unit: five windows down the controller's right edge, one left.
        for (k, (label, cap)) in [
            (":DCLT", E::Action(Action::HudDeclutter)),
            (":NVG", E::Action(Action::Nvg)),
            (":MENU", E::Action(Action::Menu)),
            (":VOL", E::Action(Action::Volume)),
            (":A/A", E::HudMode(1)),
        ]
        .into_iter()
        .enumerate()
        {
            put(window(label), rect(76.0, -142.0 + 22.0 * k as f32, 22.0, 14.0), Some(cap), false);
        }
        put(window(":ODU"), rect(-98.0, -98.0, 22.0, 14.0), None, false);
        // Under the controller: the master caution and the warning lights.
        for (k, (elem, cap)) in [
            (Elem::Lamp(Mw, Some("MASTER\nCAUTION")), Some(E::Action(Action::MasterCaution))),
            (Elem::Label("MASTER\nWARNING", WARN.0, WARN.1), None),
            (Elem::Lamp(Fire, None), None),
            (Elem::Lamp(Stall, None), None),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(-74.0 + 38.0 * k as f32, -3.0, 34.0, 14.0), cap, false);
        }
        // The standby flight instruments round the standby attitude indicator, full size (the
        // airspeed indicator's and the altimeter's cases nearly touch it), the AOA and
        // vertical velocity tapes and the clock under them.
        put(Elem::Dial(Dial::Airspeed), rect(-107.5, 16.0, 68.0, 68.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(39.5, 16.0, 68.0, 68.0), None, true);
        put(Elem::Dial(Dial::Aoa), rect(-82.0, 94.0, 16.0, 46.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(66.0, 94.0, 16.0, 46.0), None, false);
        put(Elem::Dial(Dial::Clock), rect(-20.0, 97.0, 40.0, 40.0), None, true);

        // Left of the left MFD: the master modes, the master arm on its stripes, the launch
        // flare switch.
        for (k, (elem, cap)) in [
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (legend("VSTOL"), None),
            (Elem::Lamp(Gnd, Some("A/G")), Some(E::HudMode(2))),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(-356.0, -136.0 + 20.0 * k as f32, 44.0, 13.0), cap, false);
        }
        put(Elem::Hazard, rect(-362.0, -70.0, 26.0, 30.0), None, false);
        put(legend("MASTER\nARM"), rect(-362.0, -36.0, 26.0, 12.0), None, false);
        put(
            Elem::Label("LAUNCH\nFLARE", 17, 5),
            rect(-332.0, -70.0, 26.0, 18.0),
            Some(E::Action(Action::Flare)),
            false,
        );
        // Lower left: the gear lights over the brake cap, the flaps panel, the armament panel.
        put(Elem::GearLights, rect(-412.0, 52.0, 40.0, 32.0), None, false);
        put(
            Elem::Lamp(Brake, None),
            rect(-412.0, 170.0, 40.0, 13.0),
            Some(E::Action(Action::Brakes)),
            false,
        );
        put(legend("CRUISE"), rect(-356.0, 56.0, 44.0, 12.0), None, false);
        put(legend("AUTO"), rect(-356.0, 74.0, 44.0, 12.0), None, false);
        put(
            Elem::Lamp(Flaps, Some("STOL")),
            rect(-356.0, 92.0, 44.0, 12.0),
            Some(E::Action(Action::Flaps)),
            false,
        );
        for (k, label) in ["MODE", "FUZ", "QTY", "MULT", "INTV"].into_iter().enumerate() {
            put(legend(label), rect(-280.0 + 35.0 * k as f32, 51.0, 28.0, 10.0), None, false);
        }
        put(
            Elem::Label("JETT", WARN.0, WARN.1),
            rect(-170.0, 150.0, 34.0, 13.0),
            Some(E::Action(Action::EmergencyJettison)),
            false,
        );

        // Right of the right MFD: the engine display panel (the nozzle angle needle over the
        // windows), the RWR and ECM lights and switches outboard of it, the countermeasures
        // under it.
        put(Elem::Dial(Dial::NozzleAngle), rect(312.0, -144.0, 46.0, 46.0), None, true);
        put(legend("RPM"), rect(300.0, -86.0, 20.0, 10.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(324.0, -87.0, 40.0, 12.0), None, false);
        for (k, label) in ["JPT", "STAB", "FLOW", "H2O"].into_iter().enumerate() {
            put(legend(label), rect(300.0, -70.0 + 14.0 * k as f32, 20.0, 10.0), None, false);
        }
        for (k, (elem, cap)) in [
            (Elem::Lamp(Rad, Some("LAUNCH")), None),
            (Elem::Lamp(Trak, Some("TRACK")), None),
            (Elem::Lamp(Ir, None), None),
            (Elem::Lamp(Jam, None), None),
            (Elem::Lamp(Ecm, None), Some(E::Action(Action::Ecm))),
            (Elem::Lamp(Irj, None), Some(E::Action(Action::IrJammer))),
            (Elem::Lamp(Av, None), None),
            (Elem::Lamp(EmvWarn, Some("EMV")), None),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(372.0, -104.0 + 16.0 * k as f32, 48.0, 13.0), cap, false);
        }
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 16.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(294.0, y, 28.0, 13.0), cap, false);
            put(Elem::Led(led), rect(325.0, y, 22.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(350.0, y, 16.0, 13.0), None, false);
        }
        // Lower right: the fuel panel under the right MFD, the caution lights outboard.
        put(Elem::Led(LedId::Fuel), rect(128.0, 62.0, 52.0, 14.0), None, false);
        put(Elem::Lamp(Fuel, None), rect(188.0, 62.0, 34.0, 14.0), None, false);
        put(Elem::Lamp(LowFuel, Some("BINGO")), rect(228.0, 62.0, 34.0, 14.0), None, false);
        for (k, elem) in [
            Elem::Lamp(Eng, Some("ENG")),
            Elem::Lamp(Fc, Some("FLT CTL")),
            Elem::Label("H2O", CAUTION.0, CAUTION.1),
            Elem::Label("L PUMP", CAUTION.0, CAUTION.1),
            Elem::Label("R PUMP", CAUTION.0, CAUTION.1),
            Elem::Label("APU\nGEN", ADVISORY.0, ADVISORY.1),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                elem,
                rect(290.0 + 42.0 * (k % 3) as f32, 58.0 + 18.0 * (k / 3) as f32, 38.0, 13.0),
                None,
                false,
            );
        }

        // The cold start panels (`cold::av8b`): ENGINE on the left console ahead of the
        // throttle and nozzle quadrant, ELECTRICAL aft and the INS mode knob's panel on the right
        // one (layout x across a console from its middle at -/+ 3500, y aft from the consoles'
        // front; read looking forward).
        {
            use crate::cold::Key::Av8b as C;
            use crate::cold::av8b::{self as harrier, Key as H};
            use crate::cold::plates::Plate;
            for (plate, at) in AV8B_PLATES {
                let size = plate.size();
                put(Elem::ColdPlate(plate), rect(at.0, at.1, size.0, size.1), None, false);
            }
            let plate_at = |plate| AV8B_PLATES.iter().find(|(p, _)| *p == plate).map(|p| p.1);
            let switches = [
                (Plate::Av8bEngine, harrier::ENG_ST, H::EngSt),
                (Plate::Av8bEngine, harrier::DECS, H::Decs),
                (Plate::Av8bEngine, harrier::FUEL_SHUTOFF, H::FuelShutoff),
                (Plate::Av8bElec, harrier::BATTERY, H::Battery),
                (Plate::Av8bElec, harrier::GEN, H::Gen),
            ];
            for (plate, at, key) in switches {
                let (x, y) = plate_at(plate).unwrap_or_default();
                let r = rect(x + at.0 - 7.0, y + at.1 - 9.0, 14.0, 18.0);
                let label = crate::cockpit3d::PanelKey::label(C(key));
                put(Elem::Label(label, LEGEND.0, LEGEND.1), r, Some(E::Cold(C(key))), false);
            }
            let (x, y) = plate_at(Plate::Av8bIns).unwrap_or_default();
            let (at, d) = (harrier::INS_KNOB, harrier::INS_KNOB_SIZE);
            let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
            let key = C(H::Ins(true));
            put(
                Elem::Label(crate::cockpit3d::PanelKey::label(key), LEGEND.0, LEGEND.1),
                r,
                Some(E::Cold(key)),
                true,
            );
        }

        // The HIRES canvas' shape, 144 mm wide, in square bezels level with each other either
        // side of the controller.
        let (w, h) = (144.0, 144.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        Self {
            style: PanelStyle::Av8b,
            items,
            adi: rect(-30.0, 20.0, 60.0, 60.0),
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: rect(-126.0 - w, -124.0, w, h), osbs: true },
                MfdUnit { side: MfdSide::Right, screen: rect(126.0, -124.0, w, h), osbs: true },
            ],
            rwr: Some(rect(-362.0, -12.0, 56.0, 56.0)),
            hsi: None,
            tfr: None,
            ded: Some(ded),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The F-22A's panel (millimetres, x right and y down, life size, the origin on the centre
    /// line 180 mm under the panel's top edge; `tools/models/build_cockpit_f22.py`), after the
    /// F-22A's:
    /// - The up-front controller under the HUD (|x| <= 172, y < -80, raised off the panel): the
    ///   integrated control panel's scratchpad (the `ded`) over three rows of six keys (the HUD
    ///   modes, LOCK, DCLT, NVG; ILS, MENU, VOL, TIME, STPT, ORD; COM1, COM2, IFF, LIST, the
    ///   autopilot, ENTR), the up-front display left of it (`lmpd`: the warnings), the square
    ///   standby flight display (`adi`) right of it.
    /// - Under it the large primary MFD (the right MFD), with the smaller left MFD and the third
    ///   one (the HSI at first) either side, a little lower; the fourth display under the centre
    ///   one, between the knees, is the fourth MFD (the engines at first).
    /// - Over the left MFD: the master caution, stall and threat lights, the master arm and the
    ///   bay doors; over the right one the fire, engine, flight control and caution lights.
    /// - Under the left MFD: the gear lights (the handle modelled under them), FLAPS and BRAKE,
    ///   the standby airspeed indicator and altimeter between the AOA and vertical velocity
    ///   tapes; under the right one the fuel and thrust
    ///   readouts, the EMV gauge, the countermeasures and the jammers, fuel quantity.
    pub fn f22() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Black on grey keys; unlit legends of the lights the game doesn't drive (amber).
        const KEY: (u8, u8) = (5, 14);
        const CAUTION: (u8, u8) = (16, 43);
        let key = |label| Elem::Label(label, KEY.0, KEY.1);
        // The integrated control panel: the scratchpad over three rows of keys.
        let ded = rect(-50.0, -174.0, 100.0, 100.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        for (k, (elem, cap)) in [
            (Elem::Lamp(Nav, None), Some(E::HudMode(0))),
            (Elem::Lamp(Air, Some("A-A")), Some(E::HudMode(1))),
            (Elem::Lamp(Gnd, Some("A-G")), Some(E::HudMode(2))),
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (key("DCLT"), Some(E::Action(Action::HudDeclutter))),
            (key("NVG"), Some(E::Action(Action::Nvg))),
            (key("ILS"), Some(E::Action(Action::Ils))),
            (key("MENU"), Some(E::Action(Action::Menu))),
            (key("VOL"), Some(E::Action(Action::Volume))),
            (key("TIME"), Some(E::TimeToggle)),
            (key("STPT"), Some(E::Action(Action::SelectWaypoint))),
            (key("ORD"), Some(E::Action(Action::MissionOrders))),
            (key("COM1"), None),
            (key("COM2"), None),
            (key("IFF"), None),
            (key("LIST"), None),
            (Elem::Lamp(Auto, Some("AP")), Some(E::Action(Action::Autopilot))),
            (key("ENTR"), None),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(-71.0 + 24.0 * (k % 6) as f32, -126.0 + 14.0 * (k / 6) as f32, 20.0, 12.0);
            put(elem, r, cap, false);
        }
        // Over the left MFD: the master caution and stall lights, the threat lights, the master
        // arm on its stripes and the bay doors.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-282.0, -172.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-234.0, -172.0, 30.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-282.0, -150.0, 28.0, 13.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-250.0, -150.0, 24.0, 13.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-222.0, -150.0, 34.0, 13.0), None, false);
        put(Elem::Hazard, rect(-282.0, -128.0, 26.0, 30.0), None, false);
        put(Elem::Label("MASTER\nARM", 15, 5), rect(-282.0, -94.0, 26.0, 12.0), None, false);
        put(
            Elem::Lamp(Bay, None),
            rect(-248.0, -126.0, 40.0, 14.0),
            Some(E::Action(Action::BayDoors)),
            false,
        );
        // Over the right MFD: the warning and caution lights, three across.
        for (k, elem) in [
            Elem::Lamp(Fire, Some("ENG\nFIRE")),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::Lamp(Fc, Some("FLCS")),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Bd, None),
            Elem::Label("ELEC\nSYS", CAUTION.0, CAUTION.1),
            Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("OXY\nLOW", CAUTION.0, CAUTION.1),
            Elem::Label("OIL\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("CANOPY", CAUTION.0, CAUTION.1),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(184.0 + 36.0 * (k % 3) as f32, -172.0 + 17.0 * (k / 3) as f32, 34.0, 14.0);
            put(elem, r, None, false);
        }
        // Under the left MFD: the gear lights (the handle under them), FLAPS and BRAKE; the
        // standby airspeed indicator and altimeter between the AOA and vertical velocity tapes.
        // The square standby flight display right of the controller.
        put(Elem::GearLights, rect(-318.0, 124.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes)].into_iter().enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(-266.0, 124.0 + 18.0 * k as f32, 38.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        let adi = rect(98.0, -163.0, 64.0, 64.0);
        put(Elem::Dial(Dial::Aoa), rect(-224.0, 126.0, 14.0, 60.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(-128.0, 126.0, 14.0, 60.0), None, false);
        put(Elem::Dial(Dial::Airspeed), rect(-208.0, 137.0, 38.0, 38.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(-168.0, 137.0, 38.0, 38.0), None, true);
        // Under the right MFD: the fuel and thrust readouts, the EMV gauge, the countermeasures
        // (release caps, counts, released lights) with the jammers, fuel quantity.
        put(Elem::Led(LedId::Fuel), rect(124.0, 124.0, 40.0, 13.0), None, false);
        put(Elem::Label("FUEL", 47, 79), rect(166.0, 124.0, 30.0, 13.0), None, false);
        put(Elem::Lamp(LowFuel, Some("LOW\nFUEL")), rect(198.0, 124.0, 34.0, 13.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(124.0, 141.0, 40.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(166.0, 141.0, 36.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(124.0, 158.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(146.0, 158.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(232.0, 158.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(254.0, 158.0, 18.0, 13.0), None, false);
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 180.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(124.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(157.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(180.0, y, 16.0, 13.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(204.0, 180.0 + 17.0 * k as f32, 34.0, 13.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        put(Elem::Dial(Dial::Fuel), rect(246.0, 182.0, 42.0, 42.0), None, true);

        // The HIRES canvas' shape: the centre MFD 184 mm wide, the side ones 150, 20 mm lower,
        // the fourth 120 between the knees.
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let (pw, sw, fw) = (184.0, 150.0, 120.0);
        Self {
            style: PanelStyle::F22,
            items,
            adi,
            mfds: vec![
                MfdUnit {
                    side: MfdSide::Left,
                    screen: rect(-134.0 - sw, -30.0, sw, sw * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Right,
                    screen: rect(-pw / 2.0, -50.0, pw, pw * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Third,
                    screen: rect(134.0, -30.0, sw, sw * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Fourth,
                    screen: rect(-fw / 2.0, 146.0, fw, fw * hires),
                    osbs: true,
                },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(ded),
            // The up-front display left of the controller, portrait (the canvas' shape).
            lmpd: Some(rect(-162.0, -176.0, 64.0, 90.0)),
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The F/A-18E Super Hornet's panel (millimetres, x right and y down, life size, the origin
    /// on the centre line 180 mm under the panel's top edge; `tools/models/build_cockpit_fa18e.py`),
    /// after the Block II's:
    /// - The up-front controller under the HUD (|x| <= 86, y < -14, raised off the panel): one
    ///   glass touchscreen, the scratchpad (the `ded`) at its top left over the keypad's soft
    ///   keys (1-9, CLR 0 ENT, not wired), two columns of option keys right of them (D/L ILS,
    ///   the channel windows, AP MODE lit with the autopilot, HUD DCLT, TCN = steerpoint, MARK,
    ///   IFF, HMD lit while the helmet display is on, MENU) and a row along its foot (NVG, VOL,
    ///   TIME, ORD, EMCON).
    /// - The left and right DDIs (the left and right MFDs) high either side of it; the large
    ///   centre display (the third MFD, the HSI at first) under it, between the knees, and the
    ///   integrated fuel/engine indicator (`ifei`: the engine window, its keys, the fuel and
    ///   time windows) lower left of that.
    /// - Outboard of the left DDI: the fire light and the master caution, the stall and lock
    ///   lights, the master mode keys (A/A, A/G, NAV), the master arm on its stripes. Outboard
    ///   of the right DDI: the RWR scope with its keys, the warning and caution lights.
    /// - Under the left DDI: the gear lights (the handle modelled under them), FLAPS and BRAKE,
    ///   the target buttons (modelled) at the panel's foot. Right of the centre display: the
    ///   standby attitude indicator and clock over the airspeed indicator and altimeter, the
    ///   vertical velocity and AOA tapes beside them; outboard of them the fuel and thrust readouts, the EMV
    ///   gauge, the countermeasures and the jammers, fuel quantity.
    pub fn fa18e() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Unlit legends of the lights the game doesn't drive (amber).
        const CAUTION: (u8, u8) = (16, 43);
        let soft = |label| Elem::SoftKey(label);
        // The up-front controller's glass: the scratchpad over the keypad, the option keys
        // right of them, a row of keys along its foot.
        let ded = rect(-82.0, -175.0, 97.0, 97.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        for (k, label) in
            ["1", "2", "3", "4", "5", "6", "7", "8", "9", "CLR", "0", "ENT"].into_iter().enumerate()
        {
            let r = rect(-82.0 + 33.0 * (k % 3) as f32, -130.0 + 23.0 * (k / 3) as f32, 31.0, 20.0);
            put(soft(label), r, None, false);
        }
        for (k, (elem, cap)) in [
            (soft("D/L\nILS"), Some(E::Action(Action::Ils))),
            (soft("CH 1\n305.0"), None),
            (Elem::Lamp(Auto, Some("AP\nMODE")), Some(E::Action(Action::Autopilot))),
            (soft("HUD\nDCLT"), Some(E::Action(Action::HudDeclutter))),
            (soft("TCN"), Some(E::Action(Action::SelectWaypoint))),
            (soft("MARK"), Some(E::Action(Action::DesignateTarget))),
            (soft("IFF"), None),
            (Elem::Lamp(Hmd, None), Some(E::Action(Action::HmdMode))),
            (soft("MENU"), Some(E::Action(Action::Menu))),
            (soft("CH 2\n245.0"), None),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(19.0 + 33.0 * (k % 2) as f32, -175.0 + 27.0 * (k / 2) as f32, 31.0, 24.0);
            put(elem, r, cap, false);
        }
        for (k, (label, cap)) in [
            ("NVG", Some(E::Action(Action::Nvg))),
            ("VOL", Some(E::Action(Action::Volume))),
            ("TIME", Some(E::TimeToggle)),
            ("ORD", Some(E::Action(Action::MissionOrders))),
            ("EMCON", None),
        ]
        .into_iter()
        .enumerate()
        {
            put(soft(label), rect(-82.0 + 33.0 * k as f32, -36.0, 31.0, 18.0), cap, false);
        }
        // Outboard of the left DDI: the fire light and the master caution, the stall and lock
        // lights, the master mode keys, the master arm on its stripes.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Fire, Some("L ENG\nFIRE")), rect(-366.0, -174.0, 34.0, 16.0), None, false);
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-326.0, -174.0, 40.0, 16.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-366.0, -152.0, 34.0, 13.0), None, false);
        put(Elem::Lamp(Lock, None), rect(-326.0, -152.0, 34.0, 13.0), None, false);
        for (k, (id, label, mode)) in
            [(Air, "A/A", 1), (Gnd, "A/G", 2), (Nav, "NAV", 0)].into_iter().enumerate()
        {
            let r = rect(-344.0, -132.0 + 18.0 * k as f32, 32.0, 14.0);
            put(Elem::Lamp(id, Some(label)), r, Some(E::HudMode(mode)), false);
        }
        put(Elem::Hazard, rect(-360.0, -72.0, 26.0, 30.0), None, false);
        put(Elem::Label("MASTER\nARM", 15, 5), rect(-360.0, -38.0, 26.0, 12.0), None, false);
        put(
            Elem::Label("EMERG\nJETT", 17, 5),
            rect(-326.0, -70.0, 30.0, 14.0),
            Some(E::Action(Action::EmergencyJettison)),
            false,
        );
        // Outboard of the right DDI: the RWR scope, its keys under it, the warning and caution
        // lights two across under them.
        let rwr = rect(290.0, -176.0, 70.0, 70.0);
        for (k, (id, action)) in
            [(RwrPri, Action::RwrPriority), (RwrSep, Action::RwrSeparate)].into_iter().enumerate()
        {
            let r = rect(298.0 + 30.0 * k as f32, -100.0, 24.0, 14.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        for (k, elem) in [
            Elem::Lamp(Fire, Some("R ENG\nFIRE")),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::Lamp(Fc, Some("FCS")),
            Elem::Lamp(Rad, Some("LAUNCH")),
            Elem::Lamp(Ir, None),
            Elem::Lamp(Trak, Some("TRACK")),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Bd, None),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(288.0 + 38.0 * (k % 2) as f32, -80.0 + 17.0 * (k / 2) as f32, 34.0, 14.0);
            put(elem, r, None, false);
        }
        // Under the left DDI: the gear lights (the handle under them), FLAPS and BRAKE.
        put(Elem::GearLights, rect(-372.0, 22.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes)].into_iter().enumerate()
        {
            let r = rect(-324.0, 22.0 + 18.0 * k as f32, 38.0, 14.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        put(Elem::Label("HOOK", 15, 5), rect(-324.0, 62.0, 38.0, 10.0), None, false);
        // Right of the centre display: the standby attitude indicator and the clock over the
        // airspeed indicator and the altimeter, the vertical velocity and AOA tapes beside them.
        let adi = rect(110.0, 18.0, 62.0, 62.0);
        put(Elem::Dial(Dial::Clock), rect(184.0, 26.0, 46.0, 46.0), None, true);
        put(Elem::Dial(Dial::Airspeed), rect(108.0, 90.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(156.0, 90.0, 44.0, 44.0), None, true);
        put(Elem::Dial(Dial::Vvi), rect(208.0, 88.0, 14.0, 48.0), None, false);
        put(Elem::Dial(Dial::Aoa), rect(228.0, 88.0, 14.0, 48.0), None, false);
        // Outboard of them: the fuel and thrust readouts, the EMV gauge, the countermeasures
        // (release caps, counts, released lights) with the jammers, fuel quantity.
        put(Elem::Led(LedId::Fuel), rect(258.0, 10.0, 40.0, 13.0), None, false);
        put(Elem::Label("FUEL", 47, 79), rect(300.0, 10.0, 30.0, 13.0), None, false);
        put(Elem::Lamp(LowFuel, Some("BINGO")), rect(332.0, 10.0, 34.0, 13.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(258.0, 27.0, 40.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(300.0, 27.0, 36.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(258.0, 44.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(280.0, 44.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(258.0, 61.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(280.0, 61.0, 18.0, 13.0), None, false);
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 82.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(258.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(291.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(314.0, y, 16.0, 13.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(334.0, 82.0 + 17.0 * k as f32, 34.0, 13.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        put(Elem::Dial(Dial::Fuel), rect(300.0, 136.0, 44.0, 44.0), None, true);
        put(
            Elem::Label("CAUTION\nLT TEST", CAUTION.0, CAUTION.1),
            rect(258.0, 146.0, 36.0, 14.0),
            None,
            false,
        );
        // Lower left of the centre display: the integrated fuel/engine indicator, its engine
        // window, the column of keys (the bingo arrows and ET wired), the fuel window over the
        // time window.
        put(Elem::Ifei(crate::ifei::Face::Engine), rect(-272.0, 38.0, 76.0, 80.0), None, false);
        for (k, (elem, key)) in [
            (Elem::Label("MODE", 15, 5), None),
            (Elem::Label("QTY", 15, 5), None),
            (Elem::Arrow(Arrow::Up, 15, 5), Some(crate::ifei::Key::Up)),
            (Elem::Arrow(Arrow::Down, 15, 5), Some(crate::ifei::Key::Down)),
            (Elem::Label("ZONE", 15, 5), None),
            (Elem::Label("ET", 15, 5), Some(crate::ifei::Key::Et)),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(-190.0, 38.5 + 13.8 * k as f32, 22.0, 11.0);
            put(elem, r, key.map(E::Ifei), false);
        }
        put(Elem::Ifei(crate::ifei::Face::Fuel), rect(-162.0, 38.0, 52.0, 46.0), None, false);
        put(Elem::Ifei(crate::ifei::Face::Time), rect(-162.0, 90.0, 52.0, 28.0), None, false);

        // The cold start panels on the right console (`cold::hornet`; layout x across it from
        // its middle at 3500, y aft from its front, read looking forward): ELEC aft, the APU
        // panel and the INS knob's ahead.
        {
            use crate::cold::Key::Hornet as C;
            use crate::cold::hornet::{self as bug, Key as H};
            use crate::cold::plates::Plate;
            const LEGEND: (u8, u8) = (15, 5);
            for (plate, at) in FA18_PLATES {
                let size = plate.size();
                put(Elem::ColdPlate(plate), rect(at.0, at.1, size.0, size.1), None, false);
            }
            let plate_at = |plate| FA18_PLATES.iter().find(|(p, _)| *p == plate).map(|p| p.1);
            let label = |k| crate::cockpit3d::PanelKey::label(C(k));
            for (plate, at, key) in [
                (Plate::Fa18Elec, bug::BATT, H::Batt),
                (Plate::Fa18Apu, bug::APU_SWITCH, H::Apu),
                (Plate::Fa18Apu, bug::CRANK, H::Crank(true)),
            ] {
                let (x, y) = plate_at(plate).unwrap_or_default();
                let r = rect(x + at.0 - 7.0, y + at.1 - 9.0, 14.0, 18.0);
                put(Elem::Label(label(key), LEGEND.0, LEGEND.1), r, Some(E::Cold(C(key))), false);
            }
            let (x, y) = plate_at(Plate::Fa18Apu).unwrap_or_default();
            let (at, d) = (bug::READY, bug::READY_SIZE);
            let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
            put(Elem::ColdLight(crate::cold::Light::HornetApuReady), r, None, true);
            let (x, y) = plate_at(Plate::Fa18Ins).unwrap_or_default();
            let (at, d) = (bug::INS_KNOB, bug::INS_KNOB_SIZE);
            let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
            let key = H::Ins(true);
            put(Elem::Label(label(key), LEGEND.0, LEGEND.1), r, Some(E::Cold(C(key))), true);
        }

        // The HIRES canvas' shape: the DDIs 140 mm wide high either side of the controller,
        // the centre display 170 under it.
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let (dw, cw) = (140.0, 170.0);
        let unit = |side, screen| MfdUnit { side, screen, osbs: true };
        Self {
            style: PanelStyle::Fa18e,
            items,
            adi,
            mfds: vec![
                unit(MfdSide::Left, rect(-118.0 - dw, -150.0, dw, dw * hires)),
                unit(MfdSide::Right, rect(118.0, -150.0, dw, dw * hires)),
                unit(MfdSide::Third, rect(-cw / 2.0, 22.0, cw, cw * hires)),
            ],
            rwr: Some(rwr),
            hsi: None,
            tfr: None,
            ded: Some(ded),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The EA-18G's electronic warfare officer's (rear) panel (millimetres, x right and y down,
    /// life size; `tools/models/build_cockpit_ea18g_ewo.py`), after the Growler's rear cockpit,
    /// under a hood:
    /// - High on the centre line, in its own housing standing off the panel (|x| <= 90,
    ///   y < -134): the up-front controller's glass touchscreen, the scratchpad (the `ded`) over
    ///   the keypad's soft keys (not wired), MENU and VOL right of the scratchpad.
    /// - Under it the large centre display (the third MFD, the jammers' page best); the left and
    ///   right DDIs (the left and right MFDs) lower either side of its lower half.
    /// - Beside the controller over the DDIs: left the master caution with the threat lights,
    ///   right the jammers' keys and lights with the EMV gauge.
    /// - Along the foot: the countermeasures (release caps, counts, released lights) and fuel
    ///   left of the standby attitude indicator, the caution lights and the clock right of it
    ///   (the target buttons modelled under the left ones).
    pub fn ea18g_ewo() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        let soft = |label| Elem::SoftKey(label);
        // The up-front controller's glass: the scratchpad, MENU and VOL beside it, the keypad.
        let ded = rect(-74.0, -236.0, 100.0, 100.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        put(soft("MENU"), rect(32.0, -236.0, 42.0, 19.0), Some(E::Action(Action::Menu)), false);
        put(soft("VOL"), rect(32.0, -214.0, 42.0, 19.0), Some(E::Action(Action::Volume)), false);
        for (k, label) in
            ["1", "2", "3", "4", "5", "6", "7", "8", "9", "CLR", "0", "ENT"].into_iter().enumerate()
        {
            let r = rect(-74.0 + 25.0 * (k % 6) as f32, -187.0 + 21.0 * (k / 6) as f32, 23.0, 18.0);
            put(soft(label), r, None, false);
        }
        // Left of the controller: the master caution and the threat lights.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-250.0, -222.0, 44.0, 18.0), mc, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-200.0, -222.0, 44.0, 18.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-250.0, -200.0, 44.0, 18.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-200.0, -200.0, 44.0, 18.0), None, false);
        put(Elem::Lamp(Lock, None), rect(-250.0, -178.0, 44.0, 18.0), None, false);
        put(Elem::Lamp(Stall, None), rect(-200.0, -178.0, 44.0, 18.0), None, false);
        // Right of it: the jammers' keys and lights, the EMV gauge.
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(156.0 + 50.0 * k as f32, -222.0, 44.0, 18.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        put(Elem::Lamp(Jam, None), rect(156.0, -200.0, 44.0, 18.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(206.0, -200.0, 44.0, 18.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(156.0, -176.0, 22.0, 13.0), None, false);
        put(Elem::Gauge, rect(180.0, -176.0, 70.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(156.0, -159.0, 22.0, 13.0), None, false);
        // Along the foot, left: the countermeasures, fuel.
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let x = -250.0 + 70.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(x, 110.0, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(x + 32.0, 110.0, 18.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(x + 52.0, 110.0, 14.0, 13.0), None, false);
        }
        put(Elem::Led(LedId::Fuel), rect(-250.0, 128.0, 40.0, 13.0), None, false);
        put(Elem::Label("FUEL", 47, 79), rect(-208.0, 128.0, 30.0, 13.0), None, false);
        put(Elem::Lamp(LowFuel, Some("BINGO")), rect(-176.0, 128.0, 34.0, 13.0), None, false);
        // Right: the caution lights, the clock.
        for (k, id) in [Av, Bd, Fc, Eng, Fuel, Fire].into_iter().enumerate() {
            let r = rect(44.0 + 48.0 * (k % 3) as f32, 110.0 + 18.0 * (k / 3) as f32, 44.0, 14.0);
            put(Elem::Lamp(id, None), r, None, false);
        }
        put(Elem::Dial(Dial::Clock), rect(200.0, 104.0, 44.0, 44.0), None, true);

        // The HIRES canvas' shape: the centre display 220 mm wide under the controller, the
        // DDIs 140 either side of its lower half.
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let (cw, dw) = (220.0, 140.0);
        let unit = |side, screen| MfdUnit { side, screen, osbs: true };
        Self {
            style: PanelStyle::Ea18gEwo,
            items,
            adi: rect(-30.0, 98.0, 60.0, 60.0),
            mfds: vec![
                unit(MfdSide::Left, rect(-148.0 - dw, -40.0, dw, dw * hires)),
                unit(MfdSide::Right, rect(148.0, -40.0, dw, dw * hires)),
                unit(MfdSide::Third, rect(-cw / 2.0, -112.0, cw, cw * hires)),
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(ded),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The C-5M's flight deck (millimetres, x right and y down, life size;
    /// `tools/models/build_cockpit_c5.py`), after the C-5M's: one wide main panel across both
    /// seats under a deep glare shield, its origin in front of the pilot (in the left seat; the
    /// cabin's centre line is at x 620, the copilot's displays are dark models only), and two
    /// more surfaces laid out beside it in the same units:
    /// - The main panel (x < 2400): the pilot's two MFDs side by side (outer: the left MFD, inner:
    ///   the right one), the master caution, stall and threat lights over them; between the
    ///   pilots the two centre MFDs side by side (the fourth MFD, the engines, left; the third,
    ///   the HSI at first, right) under the warning and caution lights and the fuel, thrust and
    ///   EMV readouts, the warnings display (`lmpd`) left of them; right of them the square
    ///   standby flight display, the standby airspeed indicator, altimeter and
    ///   fuel gauge with the AOA and vertical velocity tapes, and a column with the gear lights
    ///   (the gear handle modelled under them), FLAPS and BRAKE.
    /// - The autopilot panel on the glare shield's edge on the centre line (x >= 4500, centred
    ///   on x 5000): the HUD modes, ILS, the autopilot and the declutter keys.
    /// - The pedestal between the seats (2500 <= x < 4000, centred on x 3000, y growing aft
    ///   along it from its front): the throttles at its front (modelled), the pilot's CDU behind
    ///   them (the `ded` over its keys), the copilot's dark one beside it, the countermeasures and
    ///   the jammers behind the pilot's.
    pub fn c5() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        const KEY: (u8, u8) = (5, 14);
        const CAUTION: (u8, u8) = (16, 43);
        let key = |label| Elem::Label(label, KEY.0, KEY.1);
        // Over the pilot's MFDs: the master caution and stall lights, the threat lights.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-205.0, -192.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-157.0, -192.0, 30.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-110.0, -190.0, 28.0, 13.0), None, false);
        put(Elem::Lamp(Ir, None), rect(-78.0, -190.0, 24.0, 13.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(-50.0, -190.0, 34.0, 13.0), None, false);
        // Over the fourth MFD: the warning and caution lights, four across.
        for (k, elem) in [
            Elem::Lamp(Fire, Some("ENG\nFIRE")),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::Lamp(Fc, Some("FLT\nCTRL")),
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(Bd, None),
            Elem::Label("ELEC\nSYS", CAUTION.0, CAUTION.1),
            Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("BLEED\nAIR", CAUTION.0, CAUTION.1),
            Elem::Label("OIL\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("DOOR", CAUTION.0, CAUTION.1),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(438.0 + 37.0 * (k % 4) as f32, -197.0 + 17.0 * (k / 4) as f32, 34.0, 14.0);
            put(elem, r, None, false);
        }
        // Over the third MFD: the fuel and thrust readouts, the EMV gauge.
        put(Elem::Led(LedId::Fuel), rect(658.0, -195.0, 40.0, 13.0), None, false);
        put(Elem::Label("FUEL", 47, 79), rect(700.0, -195.0, 30.0, 13.0), None, false);
        put(Elem::Lamp(LowFuel, Some("LOW\nFUEL")), rect(732.0, -195.0, 34.0, 13.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(658.0, -178.0, 40.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(700.0, -178.0, 36.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(658.0, -161.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(680.0, -161.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(766.0, -161.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(788.0, -161.0, 18.0, 13.0), None, false);
        // On the pedestal behind the CDU: the countermeasures (release caps, counts, released
        // lights) and the jammers.
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 490.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(2836.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(2869.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(2892.0, y, 16.0, 13.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(2918.0, 490.0 + 17.0 * k as f32, 34.0, 13.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        // Right of the centre MFDs: the standby instruments under the square standby flight
        // display, the AOA and vertical velocity tapes beside it, fuel quantity; the gear
        // lights (the handle under them), FLAPS and BRAKE in a column.
        let adi = rect(836.0, -112.0, 64.0, 64.0);
        put(Elem::Dial(Dial::Aoa), rect(906.0, -112.0, 14.0, 60.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(926.0, -112.0, 14.0, 60.0), None, false);
        put(Elem::Dial(Dial::Airspeed), rect(830.0, -40.0, 38.0, 38.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(872.0, -40.0, 38.0, 38.0), None, true);
        put(Elem::Dial(Dial::Fuel), rect(914.0, -40.0, 38.0, 38.0), None, true);
        put(Elem::GearLights, rect(952.0, -112.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes)].into_iter().enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(954.0, -74.0 + 18.0 * k as f32, 38.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        // Over the warnings display: the cargo RAMP (lit while it is down) and DROP, which
        // releases the pallets (the weapon release).
        put(
            Elem::Lamp(Bay, Some("RAMP")),
            rect(287.0, -158.0, 56.0, 18.0),
            Some(E::Action(Action::BayDoors)),
            false,
        );
        put(
            Elem::Label("DROP", 47, 38),
            rect(287.0, -134.0, 56.0, 18.0),
            Some(E::Action(Action::FireWeapon)),
            false,
        );
        // The autopilot panel on the glare shield: the HUD modes, ILS, the autopilot, declutter.
        for (k, (elem, cap)) in [
            (Elem::Lamp(Nav, None), E::HudMode(0)),
            (Elem::Lamp(Air, Some("A-A")), E::HudMode(1)),
            (Elem::Lamp(Gnd, Some("A-G")), E::HudMode(2)),
            (key("ILS"), E::Action(Action::Ils)),
            (Elem::Lamp(Auto, Some("AP")), E::Action(Action::Autopilot)),
            (key("DCLT"), E::Action(Action::HudDeclutter)),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(4930.0 + 24.0 * k as f32, -6.0, 20.0, 12.0), Some(cap), false);
        }
        // The pilot's CDU on the pedestal: its display (the `ded`) over three rows of keys.
        let ded = rect(2840.0, 360.0, 120.0, 120.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        for (k, (elem, cap)) in [
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (key("NVG"), Some(E::Action(Action::Nvg))),
            (key("MENU"), Some(E::Action(Action::Menu))),
            (key("VOL"), Some(E::Action(Action::Volume))),
            (key("TIME"), Some(E::TimeToggle)),
            (key("STPT"), Some(E::Action(Action::SelectWaypoint))),
            (key("ORD"), Some(E::Action(Action::MissionOrders))),
            (key("COM1"), None),
            (key("COM2"), None),
            (key("IFF"), None),
            (key("LIST"), None),
            (key("NAV"), None),
            (key("PERF"), None),
            (key("CLR"), None),
            (key("ENTR"), None),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(2842.0 + 24.0 * (k % 5) as f32, 420.0 + 15.0 * (k / 5) as f32, 20.0, 12.0);
            put(elem, r, cap, false);
        }

        // The HIRES canvas' shape: the pilot's MFDs 170 mm wide, the centre ones 160.
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let (pw, cw) = (170.0, 160.0);
        Self {
            style: PanelStyle::C5,
            items,
            adi,
            mfds: vec![
                MfdUnit {
                    side: MfdSide::Left,
                    screen: rect(-205.0, -110.0, pw, pw * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Right,
                    screen: rect(25.0, -110.0, pw, pw * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Third,
                    screen: rect(650.0, -110.0, cw, cw * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Fourth,
                    screen: rect(430.0, -110.0, cw, cw * hires),
                    osbs: true,
                },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(ded),
            // The warnings display between the pilot's MFDs and the fourth, portrait (the
            // canvas' shape).
            lmpd: Some(rect(279.0, -105.0, 72.0, 101.0)),
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The AC-130's flight deck (millimetres, x right and y down, life size;
    /// `tools/models/build_cockpit_c130.py`), after the C-130J's: one narrow main panel across
    /// both seats under the glare shield, its origin in front of the pilot (in the left seat; the
    /// cabin's centre line is at x 620, the copilot's display is a dark model only), and two
    /// more surfaces laid out beside it in the same units, as the C-5M's:
    /// - The main panel (x < 2400): the pilot's attitude display (`adi`, his primary flight
    ///   display) in front of him under the master caution, stall and threat lights; inboard of
    ///   it the standby airspeed indicator, altimeter and fuel gauge with the AOA and vertical
    ///   velocity tapes and the warnings display (`lmpd`); between the pilots the two MFDs side
    ///   by side (the left one, the right one) under the warning and caution lights and the fuel,
    ///   thrust and EMV readouts; right of them the gear lights (the gear handle modelled under
    ///   them), FLAPS and BRAKE.
    /// - The autopilot panel on the glare shield's edge on the centre line (x >= 4500, centred
    ///   on x 5000): the gun select buttons (40MM, 105MM), the HUD modes, ILS, the autopilot and
    ///   the declutter keys.
    /// - The pedestal between the seats (2500 <= x < 4000, centred on x 3000, y growing aft
    ///   along it from its front): the throttles in the middle (modelled) between the two CDUs
    ///   (the pilot's left, the `ded` over its keys; the copilot's dark), the countermeasures and
    ///   the jammers behind the pilot's.
    pub fn c130() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        const KEY: (u8, u8) = (5, 14);
        const CAUTION: (u8, u8) = (16, 43);
        let key = |label| Elem::Label(label, KEY.0, KEY.1);
        // Over the pilot's attitude display: the master caution and stall lights, the threat
        // lights.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-96.0, -146.0, 44.0, 16.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-48.0, -146.0, 30.0, 16.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-14.0, -144.0, 28.0, 13.0), None, false);
        put(Elem::Lamp(Ir, None), rect(18.0, -144.0, 24.0, 13.0), None, false);
        put(Elem::Lamp(Rad, Some("LAUNCH")), rect(46.0, -144.0, 34.0, 13.0), None, false);
        // Over the left MFD: the warning and caution lights, four across.
        for (k, elem) in [
            Elem::Lamp(Fire, Some("ENG\nFIRE")),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::Lamp(Fc, Some("FLT\nCTRL")),
            Elem::Lamp(Fuel, None),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(Bd, None),
            Elem::Label("ELEC\nSYS", CAUTION.0, CAUTION.1),
            Elem::Label("HYD\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("BLEED\nAIR", CAUTION.0, CAUTION.1),
            Elem::Label("OIL\nPRESS", CAUTION.0, CAUTION.1),
            Elem::Label("DOOR", CAUTION.0, CAUTION.1),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(440.0 + 37.0 * (k % 4) as f32, -197.0 + 17.0 * (k / 4) as f32, 34.0, 14.0);
            put(elem, r, None, false);
        }
        // Over the right MFD: the fuel and thrust readouts, the EMV gauge.
        put(Elem::Led(LedId::Fuel), rect(658.0, -195.0, 40.0, 13.0), None, false);
        put(Elem::Label("FUEL", 47, 79), rect(700.0, -195.0, 30.0, 13.0), None, false);
        put(Elem::Lamp(LowFuel, Some("LOW\nFUEL")), rect(732.0, -195.0, 34.0, 13.0), None, false);
        put(Elem::Led(LedId::Thrust), rect(658.0, -178.0, 40.0, 13.0), None, false);
        put(Elem::Label("THRUST", 47, 79), rect(700.0, -178.0, 36.0, 13.0), None, false);
        put(Elem::Label("EGR\nEAR", 47, 33), rect(658.0, -161.0, 20.0, 13.0), None, false);
        put(Elem::Gauge, rect(680.0, -161.0, 84.0, 13.0), None, false);
        put(Elem::Label("EMV", 47, 33), rect(766.0, -161.0, 20.0, 13.0), None, false);
        put(Elem::Lamp(EmvWarn, None), rect(788.0, -161.0, 18.0, 13.0), None, false);
        // On the pedestal behind the pilot's CDU: the countermeasures (release caps, counts,
        // released lights) and the jammers.
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 236.0 + 17.0 * k as f32;
            let cap = Some(E::Action(action));
            put(Elem::Label(label, 47, 38), rect(2790.0, y, 30.0, 13.0), cap, false);
            put(Elem::Led(led), rect(2823.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(2846.0, y, 16.0, 13.0), None, false);
        }
        for (k, (id, action)) in
            [(Ecm, Action::Ecm), (Irj, Action::IrJammer)].into_iter().enumerate()
        {
            let r = rect(2870.0, 236.0 + 17.0 * k as f32, 34.0, 13.0);
            put(Elem::Lamp(id, None), r, Some(E::Action(action)), false);
        }
        // Inboard of the attitude display, full size (3" cases): the standby airspeed indicator
        // and altimeter side by side, the fuel gauge under the airspeed indicator, the AOA and
        // vertical velocity tapes beside it.
        put(Elem::Dial(Dial::Airspeed), rect(98.0, -136.0, 66.0, 66.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(176.0, -136.0, 66.0, 66.0), None, true);
        put(Elem::Dial(Dial::Fuel), rect(98.0, -58.0, 66.0, 66.0), None, true);
        put(Elem::Dial(Dial::Aoa), rect(184.0, -58.0, 18.0, 62.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(214.0, -58.0, 18.0, 62.0), None, false);
        // Right of the MFDs: the gear lights (the handle under them), FLAPS and BRAKE.
        put(Elem::GearLights, rect(880.0, -112.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes)].into_iter().enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(882.0, -74.0 + 18.0 * k as f32, 38.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        // The autopilot panel on the glare shield: the gun select buttons, the HUD modes, ILS,
        // the autopilot, declutter.
        // TODO(ac130): dedicated gun select (both step the weapon for now).
        for (label, r) in
            [("40MM", rect(4636.0, -8.0, 40.0, 16.0)), ("105MM", rect(4684.0, -8.0, 44.0, 16.0))]
        {
            put(Elem::Label(label, 47, 38), r, Some(E::Action(Action::SelectWeapon)), false);
        }
        for (k, (elem, cap)) in [
            (Elem::Lamp(Nav, None), E::HudMode(0)),
            (Elem::Lamp(Air, Some("A-A")), E::HudMode(1)),
            (Elem::Lamp(Gnd, Some("A-G")), E::HudMode(2)),
            (key("ILS"), E::Action(Action::Ils)),
            (Elem::Lamp(Auto, Some("AP")), E::Action(Action::Autopilot)),
            (key("DCLT"), E::Action(Action::HudDeclutter)),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(4930.0 + 24.0 * k as f32, -6.0, 20.0, 12.0), Some(cap), false);
        }
        // The pilot's CDU on the pedestal left of the throttles: its display (the `ded`) over
        // three rows of keys.
        let ded = rect(2790.0, 90.0, 120.0, 120.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        for (k, (elem, cap)) in [
            (Elem::Lamp(Lock, None), Some(E::Action(Action::DesignateTarget))),
            (key("NVG"), Some(E::Action(Action::Nvg))),
            (key("MENU"), Some(E::Action(Action::Menu))),
            (key("VOL"), Some(E::Action(Action::Volume))),
            (key("TIME"), Some(E::TimeToggle)),
            (key("STPT"), Some(E::Action(Action::SelectWaypoint))),
            (key("ORD"), Some(E::Action(Action::MissionOrders))),
            (key("COM1"), None),
            (key("COM2"), None),
            (key("IFF"), None),
            (key("LIST"), None),
            (key("NAV"), None),
            (key("PERF"), None),
            (key("CLR"), None),
            (key("ENTR"), None),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(2792.0 + 24.0 * (k % 5) as f32, 150.0 + 15.0 * (k / 5) as f32, 20.0, 12.0);
            put(elem, r, cap, false);
        }

        // The HIRES canvas' shape: the MFDs 150 mm wide.
        let hires = crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32;
        let w = 150.0;
        Self {
            style: PanelStyle::C130,
            items,
            // The pilot's attitude display in front of him, square.
            adi: rect(-58.0, -114.0, 136.0, 136.0),
            mfds: vec![
                MfdUnit {
                    side: MfdSide::Left,
                    screen: rect(434.0, -110.0, w, w * hires),
                    osbs: true,
                },
                MfdUnit {
                    side: MfdSide::Right,
                    screen: rect(656.0, -110.0, w, w * hires),
                    osbs: true,
                },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(ded),
            // The warnings display inboard of the standby instruments, portrait (the canvas'
            // shape).
            lmpd: Some(rect(258.0, -108.0, 72.0, 101.0)),
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The RAH-66's panel (millimetres, x right and y down from the centre), after the
    /// mock-up's: the two large MFDs side by side in the middle (the monochrome one left, the
    /// colour one right), a portrait multipurpose display outboard of each, centred between the
    /// MFD bezels and the panel's ends at +-420 mm (`lmpd`, `rmpd`: the threats and warnings left, the
    /// engines right), the keyboard with its scratchpad (the `ded`) under them. No dials and no
    /// warning lights but the master caution: the landing gear and parking brake keys top left,
    /// the HUD modes and the master caution top centre, the jammers, the laser and the emergency
    /// panel top right; on the pedestal the standby attitude display (a screen) with the
    /// countermeasures under it, and the flight control keys in a column between it and the
    /// keyboard.
    pub fn rah66() -> Self {
        use Effect as E;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>| {
            items.push(Placed { elem, rect, cap, round: false })
        };
        // Black on grey keys.
        const KEY: (u8, u8) = (5, 14);
        let key = |label| Elem::Label(label, KEY.0, KEY.1);
        // Top left: the landing gear panel.
        put(key("LDG\nGEAR"), rect(-212.0, -132.0, 40.0, 24.0), Some(E::Action(Action::Gear)));
        put(key("PARK\nBRAKE"), rect(-166.0, -132.0, 40.0, 24.0), Some(E::Action(Action::Brakes)));
        // Top centre: the HUD modes, the master caution.
        for (k, label) in ["NAV", "A-A", "A-G"].into_iter().enumerate() {
            put(
                key(label),
                rect(-104.0 + 32.0 * k as f32, -128.0, 28.0, 16.0),
                Some(E::HudMode(k as u8)),
            );
        }
        put(
            Elem::Lamp(LampId::Mw, Some("MASTER\nCAUTION")),
            rect(16.0, -134.0, 56.0, 28.0),
            Some(E::Action(Action::MasterCaution)),
        );
        // Top right: the jammers and the laser, the emergency panel's stripes.
        for (k, (label, action)) in
            [("ECM", Action::Ecm), ("IRJ", Action::IrJammer), ("LASE", Action::DesignateTarget)]
                .into_iter()
                .enumerate()
        {
            put(
                key(label),
                rect(84.0 + 32.0 * k as f32, -128.0, 28.0, 16.0),
                Some(E::Action(action)),
            );
        }
        put(Elem::Hazard, rect(182.0, -134.0, 30.0, 28.0), None);
        // On the pedestal, between the standby attitude display and the keyboard: the flight
        // control keys in a column, the autopilot's (lit while engaged) at its foot.
        for (k, (label, cap)) in [
            ("DCLT", E::Action(Action::HudDeclutter)),
            ("NVG", E::Action(Action::Nvg)),
            ("MENU", E::Action(Action::Menu)),
            ("VOL", E::Action(Action::Volume)),
            ("TIME", E::TimeToggle),
        ]
        .into_iter()
        .enumerate()
        {
            put(key(label), rect(-121.0, 128.0 + 18.0 * k as f32, 40.0, 16.0), Some(cap));
        }
        put(
            Elem::Lamp(LampId::Auto, None),
            rect(-121.0, 218.0, 40.0, 16.0),
            Some(E::Action(Action::Autopilot)),
        );
        put(
            Elem::Lamp(LampId::Hover, None),
            rect(-164.0, 218.0, 40.0, 16.0),
            Some(E::Action(Action::Hover)),
        );
        put(
            Elem::Lamp(LampId::Hmd, None),
            rect(-207.0, 218.0, 40.0, 16.0),
            Some(E::Action(Action::HmdMode)),
        );
        // Under the standby attitude display: the countermeasures.
        let adi = rect(-206.0, 120.0, 64.0, 64.0);
        for (k, (label, action)) in
            [("CHAFF", Action::Chaff), ("FLARE", Action::Flare), ("DECOY", Action::Decoy)]
                .into_iter()
                .enumerate()
        {
            put(
                key(label),
                rect(adi.x + adi.w / 2.0 - 46.0 + 32.0 * k as f32, 196.0, 28.0, 16.0),
                Some(E::Action(action)),
            );
        }
        // The keyboard under the scratchpad (the A-10's and the F-16's keys that work).
        let ded = rect(-60.0, 122.0, 120.0, 120.0 * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32);
        const KEYS: [(&str, Option<Effect>); 12] = [
            ("1\nT-ILS", Some(E::Action(Action::Ils))),
            ("2", None),
            ("3", None),
            ("4\nSTPT", Some(E::Action(Action::SelectWaypoint))),
            ("5", None),
            ("6", None),
            ("7\nMARK", Some(E::Action(Action::DesignateTarget))),
            ("8", None),
            ("9", None),
            ("CLR", None),
            ("0", None),
            ("ENT", None),
        ];
        for (k, (label, cap)) in KEYS.into_iter().enumerate() {
            put(
                key(label),
                rect(
                    -56.0 + 38.0 * (k % 3) as f32,
                    ded.y + ded.h + 6.0 + 16.0 * (k / 3) as f32,
                    34.0,
                    13.0,
                ),
                cap,
            );
        }
        // The HIRES canvas' shape, 200 mm wide (8 inches); the displays 100 by 140 mm.
        let (w, h) = (200.0, 200.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        Self {
            style: PanelStyle::Rah66,
            items,
            adi,
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: rect(-218.0, -76.0, w, h), osbs: true },
                MfdUnit { side: MfdSide::Right, screen: rect(18.0, -76.0, w, h), osbs: true },
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(ded),
            lmpd: Some(rect(-378.0, -44.0, 100.0, 140.0)),
            rmpd: Some(rect(278.0, -44.0, 100.0, 140.0)),
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The RAH-66's copilot/gunner's (rear) cockpit: [`Self::rah66`]'s panel and pedestal, the
    /// two MFDs enlarged (240 mm wide instead of 200: the gunner's sensor and weapon pages,
    /// in place of the AH-64's TEDAC) and the multipurpose displays moved out beside them.
    pub fn rah66_cpg() -> Self {
        let mut p = Self::rah66();
        p.style = PanelStyle::Rah66Cpg;
        let (w, h) = (240.0, 240.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        p.mfds = vec![
            MfdUnit { side: MfdSide::Left, screen: rect(-258.0, -90.0, w, h), osbs: true },
            MfdUnit { side: MfdSide::Right, screen: rect(18.0, -90.0, w, h), osbs: true },
        ];
        p.lmpd = Some(rect(-388.0, -44.0, 100.0, 140.0));
        p.rmpd = Some(rect(288.0, -44.0, 100.0, 140.0));
        p
    }

    /// The OH-58D's panel (millimetres, x right and y down, life size;
    /// `tools/models/build_cockpit_oh58.py`), the F-117A's faces rearranged after the OH-58D's
    /// one wide panel under a deep glareshield, spanning both seats, its origin on the cabin's
    /// centre line (the pilot sits in the right seat, about x 360, the gunner in the left):
    /// - A pair of MFDs (170 mm, as the AH-64 gunner's) in front of each seat: the pilot's left
    ///   and right MFDs right of the centre column, the gunner's (the third and fourth) mirrored
    ///   left of it.
    /// - The centre column (|x| < 172): the data entry display on top with FLAPS, BRAKE, AUTO and
    ///   BAY left of it; under it the standby airspeed indicator, attitude indicator and altimeter,
    ///   the AOA and vertical velocity tapes and the clock; right of them a vertical strip of the
    ///   warning lights over the engine instruments; at its foot (y > 70) fuel quantity, the fuel
    ///   and thrust readouts and the EMV gauge.
    /// - The console down the pedestal between the seats (x >= 1500, centred on x 2000, y growing
    ///   aft down it): the up-front display's two rows of caps over the CDU's keyboard, the
    ///   caution lights, the countermeasures (the target buttons, modelled, behind them).
    ///
    /// No gear lights (skids), no HUD (the helmet display only).
    pub fn oh58() -> Self {
        let m = Self::modern_faces();
        let items = m.items.iter().filter(|p| !matches!(p.elem, Elem::GearLights)).map(|p| {
            let r = p.rect;
            let at = |x: f32, y: f32| rect(x, y, r.w, r.h);
            let by = |dx: f32, dy: f32| rect(r.x + dx, r.y + dy, r.w, r.h);
            let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            use LampId::*;
            let rect = match p.elem {
                // The standby instruments under the data entry display.
                Elem::Dial(Dial::Airspeed) => at(-110.0, -40.0),
                Elem::Dial(Dial::Altimeter) => at(16.0, -40.0),
                Elem::Dial(Dial::Aoa) => at(-110.0, 12.0),
                Elem::Dial(Dial::Vvi) => at(-88.0, 12.0),
                Elem::Dial(Dial::Clock) => at(16.0, 12.0),
                // The engine instruments under the warning strip.
                Elem::Dial(Dial::Rpm) => at(68.0, -22.0),
                Elem::Dial(Dial::Ftit) => at(116.0, -22.0),
                Elem::Dial(Dial::Oil) => at(68.0, 26.0),
                Elem::Dial(Dial::Nozzle) => at(116.0, 26.0),
                // The warning strip: two columns right of the data entry display.
                Elem::Lamp(Mw, _) => at(68.0, -104.0),
                Elem::Lamp(Stall, _) => at(68.0, -88.0),
                Elem::Lamp(Trak, _) => at(68.0, -72.0),
                Elem::Lamp(Ir, _) => at(68.0, -59.0),
                Elem::Lamp(Rad, _) => at(68.0, -46.0),
                Elem::Lamp(Fire, _) => at(114.0, -104.0),
                Elem::Lamp(Eng, _) => at(114.0, -88.0),
                Elem::Lamp(Fc, _) => at(114.0, -72.0),
                Elem::Lamp(Jam, _) => at(114.0, -59.0),
                Elem::Lamp(Av, _) => at(114.0, -46.0),
                // FLAPS, BRAKE, AUTO and BAY left of the data entry display.
                Elem::Lamp(Flaps, _) => at(-168.0, -104.0),
                Elem::Lamp(Brake, _) => at(-126.0, -104.0),
                Elem::Lamp(Auto, _) => at(-168.0, -86.0),
                Elem::Lamp(Bay, _) => at(-126.0, -86.0),
                // Fuel, the engine readouts and the EMV gauge at the centre column's foot.
                Elem::Dial(Dial::Fuel) => at(-160.0, 74.0),
                Elem::Lamp(LowFuel, _) => at(-114.0, 74.0),
                Elem::Led(LedId::Thrust) => at(-44.0, 74.0),
                Elem::Label("THRUST", ..) => at(-12.0, 74.0),
                Elem::Led(LedId::Fuel) => at(-44.0, 90.0),
                Elem::Label("FUEL", ..) => at(-12.0, 90.0),
                Elem::Label("EGR\nEAR", ..) => at(30.0, 74.0),
                Elem::Gauge => at(54.0, 74.0),
                Elem::Label("EMV", ..) => at(30.0, 90.0),
                Elem::Lamp(EmvWarn, _) => at(54.0, 90.0),
                // The caution lights and countermeasures down the console, behind the CDU.
                _ if cx >= 1100.0 => by(818.0, 110.0),
                // The up-front display's caps to the console's top, two rows.
                _ if cx.abs() < 80.0 && cy < -100.0 => by(2000.0, -5.0),
                _ if cx.abs() < 80.0 && cy < -50.0 => by(2000.0, -55.0),
                _ => r,
            };
            Placed { rect, ..*p }
        });
        // The CDU's keyboard under the caps (its letters and digits; the caps above work).
        let keys = [
            "1", "2", "3", "A", "B", "C", "4", "5", "6", "D", "E", "F", "7", "8", "9", "CLR", "0",
            "ENT",
        ];
        let keyboard = keys.into_iter().enumerate().map(|(k, label)| Placed {
            elem: Elem::Label(label, 5, 14),
            rect: rect(1931.0 + 24.0 * (k % 6) as f32, -102.0 + 16.0 * (k / 6) as f32, 20.0, 13.0),
            cap: None,
            round: false,
        });
        // HOVER under AUTO.
        let hover = Placed {
            elem: Elem::Lamp(LampId::Hover, None),
            rect: rect(-168.0, -68.0, 38.0, 14.0),
            cap: Some(Effect::Action(Action::Hover)),
            round: false,
        };
        // The helmet display's mode beside it, under BAY.
        let hmd = Placed {
            elem: Elem::Lamp(LampId::Hmd, None),
            rect: rect(-126.0, -68.0, 38.0, 14.0),
            cap: Some(Effect::Action(Action::HmdMode)),
            round: false,
        };
        let items = items.chain(keyboard).chain([hover, hmd]).collect();
        let (w, h) = (170.0, 170.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        let unit = |side, x: f32| MfdUnit { side, screen: rect(x, -80.0, w, h), osbs: true };
        Self {
            style: PanelStyle::Oh58,
            items,
            adi: rect(-60.0, -40.0, 68.0, 68.0),
            mfds: vec![
                unit(MfdSide::Left, 194.0),
                unit(MfdSide::Right, 414.0),
                unit(MfdSide::Third, -584.0),
                unit(MfdSide::Fourth, -364.0),
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(rect(
                -60.0,
                -104.0,
                DED_W,
                DED_W * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32,
            )),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }

    /// The OH-58D's gunner's (left) seat: [`Self::oh58`]'s panel with the pairs of MFDs swapped,
    /// the gunner's own the left and right ones.
    pub fn oh58_cpg() -> Self {
        let mut p = Self::oh58();
        p.style = PanelStyle::Oh58Cpg;
        for u in &mut p.mfds {
            u.side = match u.side {
                MfdSide::Left => MfdSide::Third,
                MfdSide::Right => MfdSide::Fourth,
                MfdSide::Third => MfdSide::Left,
                MfdSide::Fourth => MfdSide::Right,
            };
        }
        p
    }

    /// The MH-60R's panel, the UH-60's too: the helicopters' (millimetres, x right and y down,
    /// life size; `tools/models/build_cockpit_mh60r.py`) rearranged after the MH-60R's glass
    /// cockpit, its origin in front of the pilot (in the right seat; the cabin's centre line is
    /// at x -520):
    /// - Four large MFDs across the panel, a pair in front of each seat, their bezels side by
    ///   side: the pilot's left (inboard) and right (outboard) ones, the copilot's (the fourth
    ///   inboard, the third outboard) mirrored about the centre line.
    /// - The centre column between the pairs: the caution/advisory panel on top (the warning
    ///   lights in two rows under the glareshield), under it the standby instruments (the
    ///   attitude indicator between the airspeed indicator and the altimeter, the AOA and
    ///   vertical velocity tapes outboard of them), the engine gauges either side of the clock,
    ///   fuel quantity, the fuel and thrust readouts and the EMV gauge at its foot.
    /// - BRAKE and the helmet display's mode (no HUD) under the pilot's MFDs, where they meet.
    /// - The centre console between the seats (x >= 1500, centred on x 2000, y growing aft down
    ///   it): the two flight management keyboards side by side, the pilot's (right) the up-front
    ///   display's caps round the data entry display over its keyboard (the copilot's dark, only
    ///   modelled); the AFCS panel (AUTO, HOVER) under them; the caution lights and the
    ///   countermeasures side by side behind it (the target buttons, modelled, behind them).
    ///
    /// Fixed wheels and no flaps or weapons bay: no gear lights, FLAPS or BAY.
    pub fn mh60r() -> Self {
        let u = Self::uh60_panel();
        let items = u
            .items
            .iter()
            .filter(|p| {
                !matches!(p.elem, Elem::GearLights | Elem::Lamp(LampId::Flaps | LampId::Bay, _))
            })
            .map(|p| {
                let r = p.rect;
                let at = |x: f32, y: f32| rect(x, y, r.w, r.h);
                let by = |dx: f32, dy: f32| rect(r.x + dx, r.y + dy, r.w, r.h);
                let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
                use LampId::*;
                let rect = match p.elem {
                    // The caution/advisory panel: the warning lights in two rows.
                    Elem::Lamp(Mw, _) => at(-587.0, -128.0),
                    Elem::Lamp(Stall, _) => at(-545.0, -128.0),
                    Elem::Lamp(Fire, _) => at(-519.0, -128.0),
                    Elem::Lamp(Eng, _) => at(-493.0, -128.0),
                    Elem::Lamp(Trak, _) => at(-587.0, -112.0),
                    Elem::Lamp(Ir, _) => at(-565.0, -112.0),
                    Elem::Lamp(Rad, _) => at(-543.0, -112.0),
                    Elem::Lamp(Fc, _) => at(-519.0, -112.0),
                    Elem::Lamp(Jam, _) => at(-495.0, -112.0),
                    Elem::Lamp(Av, _) => at(-473.0, -112.0),
                    // The standby instruments.
                    Elem::Dial(Dial::Aoa) => at(-650.0, -92.0),
                    Elem::Dial(Dial::Airspeed) => at(-604.0, -92.0),
                    Elem::Dial(Dial::Altimeter) => at(-478.0, -92.0),
                    Elem::Dial(Dial::Vvi) => at(-428.0, -92.0),
                    // The engine gauges either side of the clock.
                    Elem::Dial(Dial::Rpm) => at(-647.0, -16.0),
                    Elem::Dial(Dial::Ftit) => at(-597.0, -16.0),
                    Elem::Dial(Dial::Clock) => at(-541.0, -16.0),
                    Elem::Dial(Dial::Oil) => at(-487.0, -16.0),
                    Elem::Dial(Dial::Nozzle) => at(-437.0, -16.0),
                    Elem::Lamp(Brake, _) => at(-93.0, 143.0),
                    Elem::Lamp(Auto, _) => at(1940.0, 12.0),
                    Elem::Lamp(Hover, _) => at(1982.0, 12.0),
                    // The up-front display's caps round the pilot's data entry display.
                    _ if cx >= 1900.0 && cy < -100.0 => by(80.0, -5.0),
                    _ if cx >= 1900.0 && cy < -50.0 => by(80.0, -1.0),
                    // The caution lights left, the countermeasures right, behind the AFCS panel.
                    _ if cx >= 1100.0 && cy < 70.0 => by(-95.0, 45.0),
                    _ if cx >= 1100.0 => by(85.0, -3.0),
                    // Fuel, the engine readouts and the EMV gauge at the centre column's foot.
                    _ => by(-664.0, -66.0),
                };
                Placed { rect, ..*p }
            });
        // The pilot's keyboard under the caps (its letters and digits; the caps above work).
        let keys = [
            "1", "2", "3", "A", "B", "C", "4", "5", "6", "D", "E", "F", "7", "8", "9", "CLR", "0",
            "ENT",
        ];
        let keyboard = keys.into_iter().enumerate().map(|(k, label)| Placed {
            elem: Elem::Label(label, 5, 14),
            rect: rect(2011.0 + 24.0 * (k % 6) as f32, -54.0 + 16.0 * (k / 6) as f32, 20.0, 13.0),
            cap: None,
            round: false,
        });
        let afcs = Placed {
            elem: Elem::Label("AFCS", 47, 33),
            rect: rect(1898.0, 12.5, 34.0, 13.0),
            cap: None,
            round: false,
        };
        // The helmet display's mode beside BRAKE.
        let hmd = Placed {
            elem: Elem::Lamp(LampId::Hmd, None),
            rect: rect(-47.0, 143.0, 38.0, 14.0),
            cap: Some(Effect::Action(Action::HmdMode)),
            round: false,
        };
        let items = items.chain(keyboard).chain([afcs, hmd]).collect();
        let (w, h) = (270.0, 270.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        let unit = |side, x: f32| MfdUnit { side, screen: rect(x, -105.0, w, h), osbs: true };
        Self {
            style: PanelStyle::Mh60r,
            items,
            adi: rect(-554.0, -92.0, 68.0, 68.0),
            mfds: vec![
                unit(MfdSide::Left, -343.0),
                unit(MfdSide::Right, -29.0),
                unit(MfdSide::Third, -1281.0),
                unit(MfdSide::Fourth, -967.0),
            ],
            ded: u.ded.map(|r| rect(r.x + 80.0, -124.0, r.w, r.h)),
            ..u
        }
    }

    /// The F-16C's panel (millimetres, x right and y down, unfolded), after the Block 50's:
    /// - The centre column (|x| <= 85): the up-front controls on a pedestal under the HUD
    ///   (y < -46): the integrated control panel (`viper`): the round override buttons on top
    ///   (COM1, COM2, IFF, LIST, A-A, A-G), the keypad with its priority functions, RCL and
    ///   ENTR, WX and the FLIR's controls right of it, the increment/decrement rocker, the data
    ///   control switch and the drift cut-out switch under it, the four thumbwheels at its
    ///   edges; under it the airspeed indicator, attitude indicator and altimeter, then
    ///   the AOA indicator, HSI and vertical velocity indicator, and the clock under the HSI.
    /// - The wings (85 < |x| <= 335): the MFDs in wells; top left the flap, brake and
    ///   autopilot caps, the threat lights with the master caution and stall light, and the
    ///   RWR scope next to the centre; top right the data entry display (the game's declutter,
    ///   NVG, helmet and menu keys under it) with the oil and nozzle gauges right of it; RPM,
    ///   FTIT and fuel down the right edge.
    /// - The SNSR PWR and the HUD control panel by the pilot's right knee, on the right console
    ///   ahead of the stick (600 <= x < 1100, centred on x 700, y 0); ahead of them, on the
    ///   right slope from the console up to the panel (x >= 1100, centred on x 1200; y grows
    ///   down the slope), the clock, the countermeasures and the caution lights. The left slope
    ///   (x <= -600, centred on x -700) holds the gear lights left of the gear handle, and the
    ///   target buttons (modelled, not faces) below them.
    ///
    /// No EMV gauge: the RWR shows the radars.
    pub fn f16() -> Self {
        use Effect as E;
        use LampId::*;
        let mut items = Vec::new();
        let mut put = |elem: Elem, rect: PxRect, cap: Option<Effect>, round: bool| {
            items.push(Placed { elem, rect, cap, round })
        };
        // Up-front controls: the override buttons (round, black on light grey), the keypad and
        // the keys right of it (black on grey).
        const OVERRIDE: (u8, u8) = (5, 7);
        const KEY: (u8, u8) = (5, 14);
        use crate::viper::Key as V;
        use crate::viper::start::Light;
        for (k, (label, cap)) in [
            ("COM1", Some(E::Viper(V::Com1))),
            ("COM2", Some(E::Viper(V::Com2))),
            ("IFF", Some(E::Viper(V::Iff))),
            ("LIST", Some(E::Viper(V::List))),
            ("A-A", Some(E::Viper(V::AA))),
            ("A-G", Some(E::Viper(V::AG))),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(-69.0 + 24.0 * k as f32, -157.0, 18.0, 18.0);
            match label {
                "A-A" => put(Elem::Lamp(Air, Some("A-A")), r, cap, true),
                "A-G" => put(Elem::Lamp(Gnd, Some("A-G")), r, cap, true),
                _ => put(Elem::Label(label, OVERRIDE.0, OVERRIDE.1), r, cap, true),
            }
        }
        // The keypad as on the ICP: three columns of figures, RCL and ENTR at the ends of the
        // first two rows and 0 (M-SEL) at the end of the third.
        const KEYS: [(&str, V); 12] = [
            ("1\nT-ILS", V::Digit(1)),
            ("2\nALOW", V::Digit(2)),
            ("3", V::Digit(3)),
            ("RCL", V::Rcl),
            ("4\nSTPT", V::Digit(4)),
            ("5\nCRUS", V::Digit(5)),
            ("6\nTIME", V::Digit(6)),
            ("ENTR", V::Entr),
            ("7\nMARK", V::Digit(7)),
            ("8\nFIX", V::Digit(8)),
            ("9\nA-CAL", V::Digit(9)),
            ("0\nM-SEL", V::Digit(0)),
        ];
        for (k, (label, key)) in KEYS.into_iter().enumerate() {
            put(
                Elem::Label(label, KEY.0, KEY.1),
                rect(-62.0 + 24.0 * (k % 4) as f32, -134.0 + 18.0 * (k / 4) as f32, 22.0, 16.0),
                Some(E::Viper(key)),
                false,
            );
        }
        // Right of it: WX, the FLIR's rocker and its GAIN/LVL/AUTO switch.
        put(
            Elem::Label("WX", KEY.0, KEY.1),
            rect(40.0, -134.0, 16.0, 14.0),
            Some(E::Viper(V::Wx)),
            true,
        );
        for (arrow, y, key) in [(Arrow::Up, -114.0, V::FlirUp), (Arrow::Down, -104.0, V::FlirDn)] {
            put(
                Elem::Arrow(arrow, KEY.0, KEY.1),
                rect(41.0, y, 14.0, 9.0),
                Some(E::Viper(key)),
                false,
            );
        }
        put(
            Elem::Label("GAIN\nLVL\nAUTO", 47, 38),
            rect(40.0, -90.0, 16.0, 22.0),
            Some(E::Viper(V::FlirGla)),
            false,
        );
        // Under it: the increment/decrement rocker, the data control switch (RTN left, SEQ
        // right, up and down round its stem) and the drift cut-out switch (WARN RESET below its
        // lever).
        for (arrow, y, key) in [(Arrow::Up, -80.0, V::IncUp), (Arrow::Down, -68.0, V::IncDn)] {
            put(
                Elem::Arrow(arrow, KEY.0, KEY.1),
                rect(-62.0, y, 16.0, 10.0),
                Some(E::Viper(key)),
                false,
            );
        }
        for (label, x, key) in [("RTN", -38.0, V::DcsRtn), ("SEQ", -6.0, V::DcsSeq)] {
            put(
                Elem::Label(label, KEY.0, KEY.1),
                rect(x, -69.0, 14.0, 9.0),
                Some(E::Viper(key)),
                false,
            );
        }
        for (arrow, y, key) in [(Arrow::Up, -81.0, V::DcsUp), (Arrow::Down, -57.0, V::DcsDn)] {
            put(
                Elem::Arrow(arrow, KEY.0, KEY.1),
                rect(-20.0, y, 10.0, 9.0),
                Some(E::Viper(key)),
                false,
            );
        }
        put(
            Elem::Label("DRIFT C/O\n\nNORM", 47, 38),
            rect(14.0, -80.0, 22.0, 16.0),
            Some(E::Viper(V::DriftCo)),
            false,
        );
        put(
            Elem::Label("WARN\nRESET", KEY.0, KEY.1),
            rect(15.0, -62.0, 20.0, 12.0),
            Some(E::Viper(V::WarnReset)),
            false,
        );
        // The thumbwheels at the edges (SYM and BRT left, RET DEPR and CONT right): rolled up
        // by their upper halves, down by their lower ones.
        for (u, v, up, down) in [
            (-77.0, -118.0, V::Sym(true), V::Sym(false)),
            (-77.0, -84.0, V::Brt(true), V::Brt(false)),
            (77.0, -118.0, V::RetDepr(true), V::RetDepr(false)),
            (77.0, -84.0, V::Cont(true), V::Cont(false)),
        ] {
            put(
                Elem::Label("", 0, 0),
                rect(u - 5.0, v - 10.0, 10.0, 10.0),
                Some(E::Viper(up)),
                false,
            );
            put(Elem::Label("", 0, 0), rect(u - 5.0, v, 10.0, 10.0), Some(E::Viper(down)), false);
        }
        // The game's own keys under the data entry display: the HUD's declutter, the night
        // vision goggles, the helmet display's mode (`hmd::HmdMode`) and the menu.
        for (k, (elem, action)) in [
            (Elem::Label("DCLT", KEY.0, KEY.1), Action::HudDeclutter),
            (Elem::Label("NVG", KEY.0, KEY.1), Action::Nvg),
            (Elem::Lamp(Hmd, Some("HMCS")), Action::HmdMode),
            (Elem::Label("MENU", KEY.0, KEY.1), Action::Menu),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                elem,
                rect(96.0 + 30.0 * k as f32, -92.0, 26.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        // Flight instruments as in the F-16C: the airspeed indicator and the altimeter side by
        // side under the up-front controls, full size (3"), the attitude indicator under them
        // with the AOA and vertical velocity tapes either side of it, the HSI under it.
        put(Elem::Dial(Dial::Airspeed), rect(-80.0, -40.0, 70.0, 70.0), None, true);
        put(Elem::Dial(Dial::Altimeter), rect(10.0, -40.0, 70.0, 70.0), None, true);
        put(Elem::Dial(Dial::Aoa), rect(-58.0, 48.0, 18.0, 52.0), None, false);
        put(Elem::Dial(Dial::Vvi), rect(40.0, 48.0, 18.0, 52.0), None, false);
        // Unlit legends of the warning lights the game doesn't drive (red and amber).
        const WARN: (u8, u8) = (54, 55);
        const CAUTION: (u8, u8) = (16, 43);
        // Left eyebrow under the glare shield: master caution, the stall warning and the
        // game's radar track and IR launch warnings.
        let mc = Some(E::Action(Action::MasterCaution));
        put(Elem::Lamp(Mw, Some("MASTER\nCAUTION")), rect(-262.0, -154.0, 50.0, 20.0), mc, false);
        put(Elem::Lamp(Stall, None), rect(-262.0, -131.0, 50.0, 11.0), None, false);
        put(Elem::Lamp(Trak, Some("TRACK")), rect(-262.0, -117.0, 24.0, 11.0), None, false);
        put(Elem::Lamp(Ir, Some("IR")), rect(-236.0, -117.0, 24.0, 11.0), None, false);
        // Threat warning prime: a column of six push-lights left of the RWR, dark keys with
        // light grey legends (LAUNCH lights with a radar missile launch; MODE switches the
        // priority mode, T target separate).
        const PRIME: (u8, u8) = (7, 38);
        for (k, (elem, cap)) in [
            (Elem::Label("HAND\nOFF", PRIME.0, PRIME.1), None),
            (Elem::Lamp(Rad, Some("LAUNCH")), None),
            (Elem::Lamp(RwrPri, None), Some(E::Action(Action::RwrPriority))),
            (Elem::Label("UNK", PRIME.0, PRIME.1), None),
            (Elem::Label("SYS\nTEST", PRIME.0, PRIME.1), None),
            (Elem::Lamp(RwrSep, None), Some(E::Action(Action::RwrSeparate))),
        ]
        .into_iter()
        .enumerate()
        {
            put(elem, rect(-206.0, -154.0 + 12.8 * k as f32, 22.0, 11.0), cap, false);
        }
        // Gear lights left of the gear handle on the left slope (the landing gear panel), the
        // flaps, brakes and autopilot under them.
        put(Elem::GearLights, rect(-746.0, -104.0, 40.0, 32.0), None, false);
        for (k, (id, action)) in
            [(Flaps, Action::Flaps), (Brake, Action::Brakes), (Auto, Action::Autopilot)]
                .into_iter()
                .enumerate()
        {
            put(
                Elem::Lamp(id, None),
                rect(-764.0, -62.0 + 18.0 * k as f32, 38.0, 14.0),
                Some(E::Action(action)),
                false,
            );
        }
        // Clock at the top of the right slope (the right auxiliary console).
        put(Elem::Dial(Dial::Clock), rect(1150.0, -136.0, 44.0, 44.0), None, true);
        // Right eyebrow under the glare shield: the engine fire, engine and flight control
        // warnings among the F-16's others.
        for (k, elem) in [
            Elem::Lamp(Fire, Some("ENG\nFIRE")),
            Elem::Lamp(Eng, Some("ENGINE")),
            Elem::ViperLight(Light::HydOil),
            Elem::Lamp(Fc, Some("FLCS")),
            Elem::Label("DBU\nON", WARN.0, WARN.1),
            Elem::Label("TO/LDG\nCONFIG", WARN.0, WARN.1),
            Elem::Label("CANOPY", WARN.0, WARN.1),
            Elem::Label("OXY\nLOW", WARN.0, WARN.1),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                elem,
                rect(220.0 + 25.0 * (k % 2) as f32, -154.0 + 13.0 * (k / 2) as f32, 23.0, 11.5),
                None,
                false,
            );
        }
        // Engine instruments down the right edge (oil pressure, nozzle position, RPM, FTIT),
        // fuel quantity under them.
        for (k, dial) in
            [Dial::Oil, Dial::Nozzle, Dial::Rpm, Dial::Ftit, Dial::Fuel].into_iter().enumerate()
        {
            put(Elem::Dial(dial), rect(273.0, -127.0 + 45.0 * k as f32, 42.0, 42.0), None, true);
        }
        // The caution light panel low on the right slope, over the console.
        for (k, elem) in [
            Elem::ViperLight(Light::ElecSys),
            Elem::ViperLight(Light::Sec),
            Elem::Label("SEAT NOT\nARMED", CAUTION.0, CAUTION.1),
            Elem::Lamp(Fuel, None),
            Elem::Lamp(LowFuel, Some("LOW\nFUEL")),
            Elem::Lamp(Jam, None),
            Elem::Lamp(Av, None),
            Elem::Lamp(EmvWarn, Some("EMV")),
            Elem::Lamp(Blank, None),
        ]
        .into_iter()
        .enumerate()
        {
            put(
                elem,
                rect(1140.0 + 42.0 * (k % 3) as f32, 26.0 + 19.0 * (k / 3) as f32, 36.0, 14.0),
                None,
                false,
            );
        }
        // Countermeasures on the right slope: release caps, counts, released lights; jammers.
        for (k, (label, action, led, act)) in [
            ("CHAFF", Action::Chaff, LedId::Chaff, ChaffAct),
            ("FLARE", Action::Flare, LedId::Flares, FlareAct),
            ("DECOY", Action::Decoy, LedId::Decoys, DecoyAct),
        ]
        .into_iter()
        .enumerate()
        {
            let y = -70.0 + 17.0 * k as f32;
            put(
                Elem::Label(label, 47, 38),
                rect(1150.0, y, 30.0, 13.0),
                Some(E::Action(action)),
                false,
            );
            put(Elem::Led(led), rect(1183.0, y, 20.0, 13.0), None, false);
            put(Elem::Lamp(act, None), rect(1206.0, y, 16.0, 13.0), None, false);
        }
        put(
            Elem::Lamp(Ecm, None),
            rect(1150.0, -16.0, 34.0, 13.0),
            Some(E::Action(Action::Ecm)),
            false,
        );
        put(
            Elem::Lamp(Irj, None),
            rect(1188.0, -16.0, 34.0, 13.0),
            Some(E::Action(Action::IrJammer)),
            false,
        );
        // The PRGM knob beside them: the program the CMS switch runs (`viper::cmds`).
        put(
            Elem::Label("PRGM", 47, 38),
            rect(1232.0, -66.0, 20.0, 20.0),
            Some(E::Viper(V::CmdsPrgm(true))),
            true,
        );

        // By the pilot's right knee, on the right console ahead of the stick, read looking
        // forward: the SNSR PWR panel (the chin hardpoints, the fire control radar, the radar
        // altimeter) and aft of it the HUD control panel, as built (`viper::plates`: their
        // legends on the plates, the switches on them).
        use crate::cockpit3d::PanelKey;
        use crate::viper::plates::{self, Plate};
        const LEGEND: (u8, u8) = (47, 38);
        for plate in [Plate::SnsrPwr, Plate::Hud] {
            let ((x, y), size) = (knee_plate(plate), plate.size());
            put(Elem::ViperPlate(plate), rect(x, y, size.0, size.1), None, false);
        }
        let snsr = [V::HdptL, V::HdptR, V::Fcr, V::RdrAlt];
        let top = [V::HudScales(true), V::HudFpm(true), V::HudDed(true), V::HudDepr(true)];
        let low = [V::HudVel(true), V::HudAlt(true), V::HudBrt(true), V::HudTest(true)];
        for (plate, keys, row, v) in [
            (Plate::SnsrPwr, snsr, plates::SNSR_ROW, plates::SNSR_Y),
            (Plate::Hud, top, plates::HUD_TOP_ROW, plates::HUD_TOP_Y),
            (Plate::Hud, low, plates::HUD_LOW_ROW, plates::HUD_LOW_Y),
        ] {
            let (x, y) = knee_plate(plate);
            for (key, u) in keys.into_iter().zip(row) {
                put(
                    Elem::Label(PanelKey::label(key), LEGEND.0, LEGEND.1),
                    rect(x + u - 7.0, y + v - 9.0, 14.0, 18.0),
                    Some(E::Viper(key)),
                    false,
                );
            }
        }

        // The right console's flat top aft of the stick, read looking down at it (layout x
        // >= 2000 grows aft from 2280, layout y inboard from the console's middle; the
        // panels' tops outboard): the helmet's symbology knob, and aft of it the AVIONICS
        // POWER panel as built (`viper::plates`: its legends on the plate, toggle switches and
        // pointer knobs on it). The knobs turn clockwise, back with a right click.
        put(
            Elem::Label("HMCS", LEGEND.0, LEGEND.1),
            rect(2219.0, -6.0, 26.0, 26.0),
            Some(E::Viper(V::HmcsInt(true))),
            true,
        );
        let (px, py) = (AVIONICS_POWER.0, AVIONICS_POWER.1);
        put(
            Elem::ViperPlate(Plate::AvionicsPower),
            rect(px, py, plates::SIZE.0, plates::SIZE.1),
            None,
            false,
        );
        // A toggle's place round its bushing, a knob's round its skirt.
        let toggle = |x: f32, y: f32| rect(px + x - 6.0, py + y - 8.0, 12.0, 16.0);
        let toggles = [V::Mmc, V::StSta, V::Mfd, V::Ufc, V::Map]
            .into_iter()
            .zip(plates::TOP_ROW.map(|x| (x, plates::TOP_Y)))
            .chain([V::Gps, V::Dl].into_iter().zip(plates::LOW_ROW.map(|x| (x, plates::LOW_Y))));
        for (key, (x, y)) in toggles {
            put(
                Elem::Label(PanelKey::label(key), LEGEND.0, LEGEND.1),
                toggle(x, y),
                Some(E::Viper(key)),
                false,
            );
        }
        for (key, knob) in [(V::Ins(true), &plates::INS), (V::Mids(true), &plates::MIDS)] {
            let d = knob.size;
            let r = rect(px + knob.at.0 - d / 2.0, py + knob.at.1 - d / 2.0, d, d);
            put(
                Elem::Label(PanelKey::label(key), LEGEND.0, LEGEND.1),
                r,
                Some(E::Viper(key)),
                true,
            );
        }

        // The left console's flat top, read looking forward (layout x <= -3000 across the
        // console from its middle at -3500, y aft): the ENG & JET START panel behind the
        // throttle inboard and the ELEC panel aft of it (`viper::plates`), the throttle's
        // cut-off release on its grip at idle.
        for plate in [Plate::EngStart, Plate::Elec] {
            let ((x, y), size) = (left_plate(plate), plate.size());
            put(Elem::ViperPlate(plate), rect(x, y, size.0, size.1), None, false);
        }
        let mut on = |plate: Plate, at: (f32, f32), w: f32, h: f32, key: V, round: bool| {
            let (x, y) = left_plate(plate);
            put(
                Elem::Label(PanelKey::label(key), LEGEND.0, LEGEND.1),
                rect(x + at.0 - w / 2.0, y + at.1 - h / 2.0, w, h),
                Some(E::Viper(key)),
                round,
            );
        };
        let reset = plates::RESET_SIZE;
        on(Plate::Elec, plates::MAIN_PWR, 14.0, 18.0, V::MainPwr(true), false);
        on(Plate::Elec, plates::CAUTION_RESET, reset, reset, V::CautionReset, true);
        on(Plate::EngStart, plates::JFS, 14.0, 18.0, V::Jfs(true), false);
        on(Plate::EngStart, plates::ENG_CONT, 12.0, 14.0, V::EngCont, false);
        on(Plate::EngStart, plates::GUARD, 24.0, 16.0, V::EngContGuard, false);
        on(Plate::EngStart, plates::AB_RESET, 14.0, 18.0, V::AbReset(true), false);
        on(Plate::EngStart, plates::MAX_POWER, 14.0, 18.0, V::MaxPower, false);
        let (w, h) = (THROTTLE_GRIP.2, THROTTLE_GRIP.3);
        put(
            Elem::Label(PanelKey::label(V::CutOff), LEGEND.0, LEGEND.1),
            rect(THROTTLE_GRIP.0 - w / 2.0, THROTTLE_GRIP.1 - h / 2.0, w, h),
            Some(E::Viper(V::CutOff)),
            false,
        );
        let (x, y) = left_plate(Plate::Elec);
        for (light, at) in plates::ELEC_LIGHTS {
            let d = plates::LIGHT_SIZE;
            let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
            put(Elem::ViperLight(light), r, None, false);
        }
        let ((x, y), d) = (left_plate(Plate::EngStart), plates::RUN_SIZE);
        let r = rect(x + plates::RUN.0 - d / 2.0, y + plates::RUN.1 - d / 2.0, d, d);
        put(Elem::ViperLight(Light::JfsRun), r, None, true);

        // The HIRES canvas' shape (231x180), 130 mm wide.
        let (w, h) = (130.0, 130.0 * crate::mfd::HIRES.1 as f32 / crate::mfd::HIRES.0 as f32);
        let screens = [rect(-240.0, -10.0, w, h), rect(110.0, -10.0, w, h)];
        Self {
            style: PanelStyle::F16,
            items,
            adi: rect(-34.0, 40.0, 68.0, 68.0),
            mfds: vec![
                MfdUnit { side: MfdSide::Left, screen: screens[0], osbs: true },
                MfdUnit { side: MfdSide::Right, screen: screens[1], osbs: true },
            ],
            rwr: Some(rect(-176.0, -154.0, 76.0, 76.0)),
            hsi: Some(rect(-34.0, 118.0, 68.0, 68.0)),
            tfr: None,
            ded: Some(rect(95.0, -152.0, DED_W, DED_W * DED_CANVAS.1 as f32 / DED_CANVAS.0 as f32)),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: None,
        }
    }
}

/// The A-10C's cold start plates' top left (`cold::a10`; on the consoles layout x across a
/// console from its middle at -/+ 3500, y aft from the consoles' front): ENGINE START ahead of the throttle on the left console, ELECTRICAL POWER aft
/// and the AAP ahead of the CDU on the right one, the AHCP on the front panel.
const A10_PLATES: [(crate::cold::plates::Plate, (f32, f32)); 4] = [
    (crate::cold::plates::Plate::A10EngStart, (-3595.0, 10.0)),
    (crate::cold::plates::Plate::A10Elec, (3405.0, 590.0)),
    (crate::cold::plates::Plate::A10Aap, (3515.0, 220.0)),
    (crate::cold::plates::Plate::A10Ahcp, (-319.0, 66.0)),
];

/// The AV-8B's cold start plates' top left (`cold::av8b`; on its consoles as the A-10C's).
const AV8B_PLATES: [(crate::cold::plates::Plate, (f32, f32)); 3] = [
    (crate::cold::plates::Plate::Av8bEngine, (-3595.0, 10.0)),
    (crate::cold::plates::Plate::Av8bElec, (3405.0, 610.0)),
    (crate::cold::plates::Plate::Av8bIns, (3510.0, 220.0)),
];

/// The F/A-18E's cold start plates' top left (`cold::hornet`; its consoles' middles at
/// +/- 3500, their front at y 0).
const FA18_PLATES: [(crate::cold::plates::Plate, (f32, f32)); 3] = [
    (crate::cold::plates::Plate::Fa18Elec, (3405.0, 772.0)),
    (crate::cold::plates::Plate::Fa18Apu, (3405.0, 241.0)),
    (crate::cold::plates::Plate::Fa18Ins, (3522.0, 122.0)),
];

/// The AH-64D's cold start ENGINE panel's top left on the pilot's left console (`cold::apache`;
/// layout x across the console from its middle at -3500, y aft from its front).
const AH64_ENGINE: (f32, f32) = (-3575.0, 20.0);

/// The AH-64D's cold start panel: its plate, MSTR IGN, the APU's button and ON light, the rotor
/// brake, ENG START 1 and 2, the power levers.
fn ah64_engine_panel(items: &mut Vec<Placed>) {
    use crate::cold::Key::Ah64 as C;
    use crate::cold::apache::{self as ah, Key as K};
    use crate::cold::plates::Plate;
    let (x, y) = AH64_ENGINE;
    let mut put = |elem, rect, cap, round| items.push(Placed { elem, rect, cap, round });
    let size = Plate::Ah64Engine.size();
    put(Elem::ColdPlate(Plate::Ah64Engine), rect(x, y, size.0, size.1), None, false);
    let label = |k| Elem::Label(crate::cockpit3d::PanelKey::label(C(k)), 15, 5);
    for (at, key) in [
        (ah::BATT, K::Batt),
        (ah::ROTOR_BRAKE, K::RotorBrake),
        (ah::LEVERS[0], K::Lever1(true)),
        (ah::LEVERS[1], K::Lever2(true)),
    ] {
        let r = rect(x + at.0 - 7.0, y + at.1 - 9.0, 14.0, 18.0);
        put(label(key), r, Some(Effect::Cold(C(key))), false);
    }
    let d = ah::BUTTON_SIZE;
    for (at, key) in
        [(ah::APU_BUTTON, K::Apu), (ah::START[0], K::Start(false)), (ah::START[1], K::Start(true))]
    {
        let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
        put(label(key), r, Some(Effect::Cold(C(key))), true);
    }
    let (at, d) = (ah::APU_LIGHT, ah::LIGHT_SIZE);
    let r = rect(x + at.0 - d / 2.0, y + at.1 - d / 2.0, d, d);
    put(Elem::ColdLight(crate::cold::Light::Ah64ApuOn), r, None, true);
}

/// A cold start plate's top left on the A-10C's panels.
fn a10_plate(plate: crate::cold::plates::Plate) -> (f32, f32) {
    A10_PLATES.iter().find(|(p, _)| *p == plate).map_or((0.0, 0.0), |(_, at)| *at)
}

/// Width of the data entry display on the F-16 and F-117A panels (mm); its height keeps its canvas' shape.
const DED_W: f32 = 120.0;
/// The F-16's AVIONICS POWER plate's top left on the right console (`viper::plates::SIZE`
/// across; layout x aft, y inboard).
const AVIONICS_POWER: (f32, f32) = (2280.0, -57.5);

/// The SNSR PWR and HUD plates' top left on the right console ahead of the stick (layout x
/// across it from its middle at 700, y aft from the two plates' middle).
fn knee_plate(plate: crate::viper::plates::Plate) -> (f32, f32) {
    let y = if plate == crate::viper::plates::Plate::Hud { -18.8 } else { -57.4 };
    (627.0, y)
}

/// The ELEC and ENG & JET START plates' top left on the left console (layout x across it from
/// its middle at -3500, y aft from where the ENG & JET START plate begins).
fn left_plate(plate: crate::viper::plates::Plate) -> (f32, f32) {
    let y = if plate == crate::viper::plates::Plate::Elec { 214.0 } else { 0.0 };
    (-3508.0, y)
}

/// The throttle's grip at idle on the left console (its middle and size; above the console).
const THROTTLE_GRIP: (f32, f32, f32, f32) = (-3500.0, -65.0, 60.0, 44.0);
/// The data entry display's canvas: 24 columns of 5 lines of the flight font at
/// `DED_SCALE`, with margins.
pub const DED_COLS: i32 = 24;
pub const DED_LINES: i32 = 5;
pub const DED_SCALE: i32 = 3;
pub const DED_CANVAS: (usize, usize) =
    ((DED_COLS * 4 * DED_SCALE + 8) as usize, (DED_LINES * 8 * DED_SCALE + 3) as usize);
/// The F-117A's modern panel's data entry display: four lines of 38 columns, the shape of the
/// cockpit model's glass.
pub const DED4_COLS: i32 = 38;
pub const DED4_LINES: i32 = 4;
pub const DED4_CANVAS: (usize, usize) =
    ((DED4_COLS * 4 * DED_SCALE + 8) as usize, (DED4_LINES * 8 * DED_SCALE + 3) as usize);

/// The data entry display's canvas in a panel style.
pub fn ded_canvas(style: PanelStyle) -> (usize, usize) {
    match style {
        PanelStyle::Modern => DED4_CANVAS,
        PanelStyle::F15e | PanelStyle::F15eWso | PanelStyle::Typhoon => UFC_CANVAS,
        _ => DED_CANVAS,
    }
}

/// The F-15E's up-front control's display (`strike_eagle::ufc`): six lines.
pub const UFC_CANVAS: (usize, usize) = (360, 264);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mfd::{MfdState, RightMfd, osb};

    /// The night lighting's colour: red in the cockpits from before night vision goggles,
    /// NVIS green in the goggle-compatible ones, both seats alike.
    #[test]
    fn night_light_colours() {
        use NightLight::*;
        for (style, light) in [
            (PanelStyle::Classic, Red),
            (PanelStyle::Modern, Red),
            (PanelStyle::A6Bn, Red),
            (PanelStyle::F111Wso, Red),
            (PanelStyle::F14Rio, Red),
            (PanelStyle::F4e, Red),
            (PanelStyle::F16, NvisGreen),
            (PanelStyle::TornadoWso, NvisGreen),
            (PanelStyle::Ah64Cpg, NvisGreen),
            (PanelStyle::C130, NvisGreen),
        ] {
            assert_eq!(style.night_light(), light, "{style:?}");
        }
    }

    fn all() -> [PanelLayout; 31] {
        [
            PanelLayout::classic(),
            PanelLayout::modern(),
            PanelLayout::f16(),
            PanelLayout::ah1z(),
            PanelLayout::tornado(),
            PanelLayout::a10(),
            PanelLayout::rah66(),
            PanelLayout::av8b(),
            PanelLayout::oh58(),
            PanelLayout::ch47(),
            PanelLayout::f22(),
            PanelLayout::c5(),
            PanelLayout::c130(),
            PanelLayout::ah64(),
            PanelLayout::ah64_cpg(),
            PanelLayout::rah66_cpg(),
            PanelLayout::mh60r(),
            PanelLayout::fa18e(),
            PanelLayout::ea18g_ewo(),
            PanelLayout::a6(),
            PanelLayout::a6_bn(),
            PanelLayout::f14(),
            PanelLayout::f14_rio(),
            PanelLayout::tornado_wso(),
            PanelLayout::f111(),
            PanelLayout::f111_wso(),
            PanelLayout::f4e(),
            PanelLayout::f4e_wso(),
            PanelLayout::f15e(),
            PanelLayout::rafale(),
            PanelLayout::typhoon(),
        ]
    }

    /// Faces and caps do not overlap each other or the screens (an F-4E knob stands on its own
    /// legend plate, the F-16's AVIONICS POWER switches and knobs on theirs).
    #[test]
    fn no_overlaps() {
        for l in all() {
            let mut rects: Vec<PxRect> = l
                .items
                .iter()
                .filter(|p| {
                    !matches!(
                        p.elem,
                        Elem::PhantomPlate(_) | Elem::ViperPlate(_) | Elem::ColdPlate(_)
                    )
                })
                .map(|p| p.rect)
                .collect();
            rects.push(l.adi);
            rects.extend(l.rwr.iter().chain(&l.hsi).chain(&l.tfr).chain(&l.ded));
            rects.extend(l.lmpd.iter().chain(&l.rmpd).chain(&l.aux));
            let f14 = l.f14.unwrap_or_default();
            rects.extend([f14.vdi, f14.hsd, f14.ddd, f14.tid, f14.ecmd].into_iter().flatten());
            for m in &l.mfds {
                rects.push(m.screen);
                rects.extend(l.osbs(m).into_iter().map(|(_, r)| r));
            }
            for (i, a) in rects.iter().enumerate() {
                for b in &rects[i + 1..] {
                    assert!(!a.overlaps(b), "{:?}: {a:?} overlaps {b:?}", l.style);
                }
            }
        }
    }

    #[test]
    fn lamps() {
        let lamps = |l: &PanelLayout| -> Vec<LampId> {
            l.items
                .iter()
                .filter_map(|p| if let Elem::Lamp(id, _) = p.elem { Some(id) } else { None })
                .collect()
        };
        // Every lamp but the helicopters' HOVER, the RWR scope's keys and the helmet display's.
        assert_eq!(lamps(&PanelLayout::classic()).len(), crate::panel::LAMP_COUNT - 4);
        let modern = lamps(&PanelLayout::modern());
        for id in [
            LampId::Map,
            LampId::Tac,
            LampId::Flir,
            LampId::Wpn,
            LampId::CamDir,
            LampId::Way,
            LampId::Ord,
            LampId::Tc,
        ] {
            assert!(!modern.contains(&id), "{id:?} is a bezel button in the modern panel");
        }
    }

    /// The modern panels' MFDs have all twenty bezel buttons, the side ones outside the
    /// screen's left and right edges, top to bottom.
    #[test]
    fn side_bezel_buttons() {
        for l in all().into_iter().filter(|l| l.style != PanelStyle::Classic) {
            // (The F-4E's scopes have none.)
            for m in l.mfds.iter().filter(|m| m.osbs) {
                let caps = l.osbs(m);
                assert_eq!(caps.len(), OSB_COUNT as usize, "{:?}", l.style);
                let s = m.screen;
                for (edge, range) in [(-1.0, 10..15), (1.0, 15..20)] {
                    let side = &caps[range];
                    for (a, b) in side.iter().zip(&side[1..]) {
                        assert!(a.1.y + a.1.h <= b.1.y);
                    }
                    for (_, r) in side {
                        assert!(if edge < 0.0 { r.x + r.w < s.x } else { r.x > s.x + s.w });
                        assert!(r.y >= s.y && r.y + r.h <= s.y + s.h);
                    }
                }
            }
        }
    }

    /// Every bezel function of every page has a button.
    #[test]
    fn bezel_buttons() {
        for l in [
            PanelLayout::modern(),
            PanelLayout::f16(),
            PanelLayout::ah1z(),
            PanelLayout::tornado(),
            PanelLayout::a10(),
            PanelLayout::rah66(),
            PanelLayout::av8b(),
            PanelLayout::oh58(),
            PanelLayout::ch47(),
            PanelLayout::f22(),
            PanelLayout::c5(),
            PanelLayout::c130(),
            PanelLayout::ah64(),
            PanelLayout::ah64_cpg(),
            PanelLayout::rah66_cpg(),
            PanelLayout::mh60r(),
            PanelLayout::fa18e(),
            PanelLayout::ea18g_ewo(),
            PanelLayout::f111(),
            PanelLayout::f111_wso(),
        ] {
            bezel_buttons_of(&l);
        }
    }

    fn bezel_buttons_of(l: &PanelLayout) {
        for right in [RightMfd::Camera, RightMfd::Way, RightMfd::Wpn, RightMfd::Ord] {
            for left in [LeftMfd::Map, LeftMfd::Tac] {
                let s = MfdState { left, right, ..Default::default() };
                for m in &l.mfds {
                    let slots: Vec<u8> = l.osbs(m).into_iter().map(|(s, _)| s).collect();
                    for slot in 0..OSB_COUNT {
                        if osb(m.side, slot, &s).is_some() {
                            assert!(slots.contains(&slot));
                        }
                    }
                }
            }
        }
    }
}
