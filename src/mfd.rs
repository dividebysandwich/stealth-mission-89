//! Multi-function displays. Each MFD draws into its own canvas:
//! 77x60 with the classic cockpit panel, 231x180 (`HIRES`) with the modern one.
//!
//! Left MFD, F3 toggles:
//! - MAP: top-down render of the theater tile models through the 16-colour map remap table,
//!   CPU-rasterised straight into palette indices from the theater model meshes. Classic: north
//!   up, centred ahead of the aircraft, re-rendered on zoom or mode changes and when the aircraft
//!   leaves the display. Modern: a larger north-up buffer resampled every
//!   frame into a north-up or heading-up view, with the route, airbases and a heading-true
//!   aircraft symbol.
//! - TAC: heading-up tactical display with a 1024-map-unit grid.
//!
//! Right MFD: tracking camera (TC), WAY, WPN, ORD pages.
//! Z/X zoom the map (2..9, 2..10 modern) or the TAC display (0..7); the modern cockpit's bezel
//! buttons (`osb`) select pages and zoom too.
//!
//! With the modern avionics (`MfdState::modern`) the MFDs show the F-16 style formats of
//! `avionics` instead.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode};
use bevy::math::DVec2;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use stealth_formats::terrain::LEVEL_UNIT;

use crate::canvas::Canvas;
use crate::cockpit::CockpitArt;
use crate::cockpit::sprites::{self, Sprite};
use crate::flight::{Aircraft, Player, to_bam};
use crate::font::{Fonts, ink, upper};
use crate::hud::{Stores, Waypoints, map_units};
use crate::input::{Action, ActionEvent};
use crate::models::ModelLibrary;
use crate::palette::{Palette, index_from_name};
use crate::world::{Theater, WU, WorldPos, bevy_to_wu};

pub struct MfdPlugin;

impl Plugin for MfdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MfdState>()
            .init_resource::<MissionOrders>()
            .init_resource::<TrackCam>()
            .init_resource::<Contacts>()
            .init_resource::<crate::rwr::Emitters>()
            .init_resource::<crate::rwr::RwrMode>()
            .init_resource::<MissionClock>()
            .init_resource::<MapRaster>()
            .add_message::<MfdCommand>()
            .add_systems(
                OnEnter(crate::settings::AppState::Flight),
                (reset_mfd, |mut m: ResMut<crate::rwr::RwrMode>| *m = default()),
            )
            .add_systems(
                Update,
                (
                    mfd_keys,
                    crate::rwr::rwr_keys,
                    edit_waypoints,
                    show_way_editing,
                    (build_map_geometry, render_map).chain(),
                )
                    .chain()
                    .after(crate::flight::FlightSystems)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// MFD canvas size: the classic screen, and the modern cockpit's (3x).
pub const CLASSIC: (usize, usize) = (77, 60);
pub const HIRES: (usize, usize) = (231, 180);
/// Texels per `HIRES` pixel on the modern screens: the layout stays 231x180, lines, rings and
/// the map are drawn this much finer.
pub const HIRES_SCALE: usize = 2;
/// Texels per `CLASSIC` pixel on the 3D cockpit's classic screens: each pixel is a block, so
/// the filtering of the magnified screen only softens the block edges instead of blurring the
/// whole picture.
pub const CLASSIC_SCALE: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MfdSide {
    Left,
    Right,
    /// The F-117A's and the Tornado's third MFD, right of the centre display (which is the right
    /// MFD): the HSI page (`avionics::Format::Hsi`).
    Third,
    /// The F-22A's fourth MFD, under the centre display between the knees: the engine page
    /// (`avionics::Format::Eng`).
    Fourth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LeftMfd {
    #[default]
    Map,
    Tac,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RightMfd {
    /// Tracking camera (TC).
    Camera,
    Way,
    Wpn,
    #[default]
    Ord,
}

/// The pages of a ground vehicle's one display (`MfdState::car`): the classic MFDs' pages, the
/// left one's and the right one's, and the third's and the fourth's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CarPage {
    #[default]
    Map,
    Tac,
    Way,
    Ord,
    Cam,
    /// The HSI page: the heading and the way to the waypoint.
    Nav,
    Wpn,
    Eng,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CamDir {
    #[default]
    Ahead,
    Right,
    Rear,
    Left,
}

#[derive(Resource, Debug, Clone)]
pub struct MfdState {
    pub left: LeftMfd,
    pub right: RightMfd,
    /// Map zoom 2 (whole theater) ..= 9.
    pub map_zoom: i32,
    /// TAC zoom 0..=7.
    pub tac_zoom: i32,
    pub cam_dir: CamDir,
    /// F6: FLIR on the camera page.
    pub flir: bool,
    /// Modern map: heading up instead of north up.
    pub map_heading_up: bool,
    /// Modern (high-resolution) displays; classic cockpit = the 77x60 ones.
    pub hires: bool,
    /// F9: ILS on. The camera page then shows the runway with its PAPI on an approach.
    pub ils: bool,
    /// Right page before ILS was switched on (restored when it goes off).
    pub page_before_ils: Option<RightMfd>,
    /// Tracking camera / targeting pod zoom step (0 = 1X .. 5); None: by range.
    pub cam_zoom: Option<u8>,
    /// Modern avionics: the MFDs show `av`'s formats.
    pub modern: bool,
    pub av: crate::avionics::AvionicsState,
    /// The F-14's LANTIRN picture is up on a display of this cockpit (None: not an F-14).
    pub tomcat_tv: Option<bool>,
    /// The weapon just selected, named on the Tornado's displays for a moment (`tornado`).
    pub weapon_notice: Option<String>,
    /// The F-14's TCS (the television camera under its nose) is the picture: where it is on
    /// the aircraft (aircraft frame), where it looks (world) and its zoom step.
    pub tcs: Option<(Vec3, Vec3, u8)>,
    /// The F-14's FLIR picture is shown black hot (the cockpit's screens invert it).
    pub black_hot: bool,
    /// The A-6's armament panel (`intruder::computer`): its release switch and interval
    /// counter set the stick of bombs (bombs a release, feet between them) instead of the
    /// weapons page, and its master arm switch holds the trigger while it is off.
    pub panel_ripple: Option<(u8, u16)>,
    pub master_safe: bool,
    /// Bombing mode CCRP (else CCIP), mirrored from the HUD for the weapons page's button.
    pub ccrp: bool,
    /// The HUD is in A-A, mirrored from the HUD (the targeting pod's CZ is off).
    pub air: bool,
    /// The HUD is in A-G, mirrored from the HUD (the SMS page's master mode).
    pub ground: bool,
    /// The selected store is a CBU-105, mirrored from the stores (the SMS page sets its burst
    /// altitude).
    pub sfw: bool,
    /// Per station whether it carries a store to jettison, mirrored from the stores (the SMS
    /// page's S-J).
    pub jett_stations: Vec<bool>,
    /// The IFF has just interrogated (its button lit; `crate::iff`).
    pub iff_asking: bool,
    /// The countermeasures' state for their keys on the threat page: the radar jammer and the
    /// infrared jammer on, decoys aboard (mirrored from `panel::Countermeasures`).
    pub cm_keys: (bool, bool, bool),
    /// The WAY page is in edit mode (F8), mirrored from the waypoints for the editing buttons.
    pub way_editing: bool,
    /// A ground vehicle's driver (the HMMWV's): his one display, the left MFD, shows `car_page`
    /// with either avionics.
    pub car: bool,
    pub car_page: CarPage,
    /// His vision enhancer (the AN/VAS-5) is let down before him: the camera on the roof looks
    /// ahead in infrared, on its screen (and the display's CAM page).
    pub dve: bool,
}

impl Default for MfdState {
    fn default() -> Self {
        Self {
            panel_ripple: None,
            master_safe: false,
            left: LeftMfd::Map,
            right: RightMfd::Ord,
            map_zoom: 2,
            tac_zoom: 1,
            cam_dir: CamDir::Ahead,
            flir: false,
            map_heading_up: false,
            hires: true,
            ils: false,
            page_before_ils: None,
            cam_zoom: None,
            modern: false,
            av: default(),
            tomcat_tv: None,
            weapon_notice: None,
            tcs: None,
            black_hot: false,
            ccrp: false,
            air: false,
            ground: false,
            sfw: false,
            jett_stations: Vec::new(),
            iff_asking: false,
            cm_keys: (false, false, false),
            way_editing: false,
            car: false,
            car_page: CarPage::Map,
            dve: false,
        }
    }
}

impl MfdState {
    /// The page up on a ground vehicle's one display (None: not in its driver's seat).
    pub fn page(&self) -> Option<CarPage> {
        self.car.then_some(self.car_page)
    }

    /// A command on a ground vehicle's display: puts its page up. Whether the classic MFDs'
    /// command (`apply`) goes on from there.
    fn car_command(&mut self, cmd: MfdCmd) -> bool {
        use crate::avionics::{Format, TgpMode};
        let page = match cmd {
            MfdCmd::LeftPage(LeftMfd::Map) => CarPage::Map,
            MfdCmd::LeftPage(LeftMfd::Tac) => CarPage::Tac,
            MfdCmd::RightPage(RightMfd::Way) => CarPage::Way,
            MfdCmd::RightPage(RightMfd::Ord) => CarPage::Ord,
            MfdCmd::RightPage(RightMfd::Wpn) => CarPage::Wpn,
            MfdCmd::RightPage(RightMfd::Camera) | MfdCmd::Flir => CarPage::Cam,
            // The camera along the vehicle again, off what it was slewed to.
            MfdCmd::Cam(_) => {
                self.av.tgp.mode = TgpMode::Slaved;
                self.av.tgp.track = None;
                CarPage::Cam
            }
            MfdCmd::Format(_, Format::Hsi) => CarPage::Nav,
            MfdCmd::Format(_, Format::Eng) => CarPage::Eng,
            MfdCmd::TgpSlave => {
                self.av.tgp.mode = TgpMode::Slaved;
                self.av.tgp.track = None;
                return false;
            }
            MfdCmd::ZoomIn | MfdCmd::ZoomOut => {
                return matches!(self.car_page, CarPage::Map | CarPage::Tac);
            }
            MfdCmd::ToggleOrient => return true,
            _ => return false,
        };
        self.car_page = page;
        !matches!(page, CarPage::Nav | CarPage::Eng)
    }

    pub fn max_map_zoom(&self) -> i32 {
        if self.hires { 10 } else { 9 }
    }

    /// The tracking camera page is up (classic: the right MFD's camera page; modern: the
    /// targeting pod on either MFD).
    pub fn camera_shown(&self) -> bool {
        // The F-14's: while its TID or VDI shows the LANTIRN's picture (`tomcat::avionics`).
        if let Some(tv) = self.tomcat_tv {
            return tv;
        }
        if let Some(page) = self.page() {
            return page == CarPage::Cam || self.dve;
        }
        if self.modern {
            self.slam_picture()
                || self.av.shown(crate::avionics::Format::Tgp).is_some()
                || self.av.shown(crate::avionics::Format::Mav).is_some()
        } else {
            self.right == RightMfd::Camera
        }
    }

    /// A SLAM-ER's seeker picture is up: the SLAM page shown, the selected missile's seeker on.
    pub fn slam_picture(&self) -> bool {
        self.modern
            && self.av.shown(crate::avionics::Format::Slam).is_some()
            && self.av.slam.picture().is_some()
    }

    /// The Maverick's seeker picture is up: its page shown, and the SOI or without the pod's
    /// page beside it (which keeps the camera otherwise); a SLAM-ER's seeker takes it first.
    pub fn mav_picture(&self) -> bool {
        use crate::avionics::Format;
        self.modern
            && self.tomcat_tv.is_none()
            && !self.slam_picture()
            && self.av.shown(Format::Mav).is_some()
            && (self.av.soi_format() == Some(Format::Mav) || self.av.shown(Format::Tgp).is_none())
    }

    /// The tracking camera's zoom as set (None: AUTO): the Maverick's field of view while its
    /// picture is up.
    pub fn zoom_setting(&self) -> Option<u8> {
        if self.mav_picture() {
            let narrow = self.av.mav_narrow;
            Some(if narrow { crate::mav_page::ZOOM_NARROW } else { crate::mav_page::ZOOM_WIDE })
        } else {
            self.cam_zoom
        }
    }

    /// The driver's vision enhancer shows its picture.
    pub fn dve_on(&self) -> bool {
        self.car && self.dve
    }

    /// The tracking camera's picture is FLIR: switched on, or a SLAM-ER's or a Maverick's
    /// seeker (always).
    pub fn flir_on(&self) -> bool {
        // (The F-14's TCS is a television camera.)
        (self.modern && self.av.irads())
            || (self.flir && self.tcs.is_none())
            || self.dve_on()
            || self.slam_picture()
            || self.mav_picture()
    }

    /// The SLAM-ER page's report to the simulation (the F/A-18E with the modern avionics).
    pub fn slam_input(&self) -> Option<stealth_sim::slam::SlamInput> {
        (self.modern && self.av.offered(crate::avionics::Format::Slam))
            .then(|| self.av.slam.input())
    }

    /// The JAM page's report to the simulation (the EA-18G with the modern avionics), the
    /// aircraft heading `heading` (BAM).
    pub fn jam_input(&self, heading: u16) -> Option<stealth_sim::jamming::JamInput> {
        (self.modern && self.av.offered(crate::avionics::Format::Jam))
            .then(|| self.av.jam.input(heading))
    }

    /// The moving map is up (classic: the left MFD's map; modern: the MAP format).
    pub fn map_shown(&self) -> bool {
        if let Some(page) = self.page() {
            // (A waypoint is moved over the map.)
            page == CarPage::Map || page == CarPage::Way && self.way_editing
        } else if self.modern {
            self.av.shown(crate::avionics::Format::Map).is_some() && !self.av.map_way
                || self.tsd_shown()
                || self.rafale_tac_shown()
        } else {
            self.left == LeftMfd::Map
        }
    }

    /// The F-15E's TSD is up (its moving map from the map's raster, at the HSD's scale).
    pub fn tsd_shown(&self) -> bool {
        self.modern
            && self.av.f15e()
            && !self.av.declutter
            && self.av.shown(crate::avionics::Format::Hsd).is_some()
    }

    /// The Rafale's tactical situation is up on its head-level display, over the moving map
    /// (`rafale::pages::tac`).
    pub fn rafale_tac_shown(&self) -> bool {
        self.modern
            && self.av.rafale()
            && !self.av.declutter
            && self.av.format(MfdSide::Third) == crate::avionics::Format::Hsd
    }

    /// The map raster's zoom: the F-15E's TSD's for its range (the one whose scale is the
    /// nearest), the Rafale's tactical situation's (the finest no finer than it), else the
    /// MAP's.
    pub fn raster_zoom(&self) -> i32 {
        if self.rafale_tac_shown() && self.av.shown(crate::avionics::Format::Map).is_none() {
            let (want, _, _) = crate::rafale::pages::tac_map_area();
            return (0..=10).rev().find(|&z| hires_scale(z) >= want * 0.999).unwrap_or(0);
        }
        if self.tsd_shown() && self.av.shown(crate::avionics::Format::Map).is_none() {
            let size = Vec2::new(HIRES.0 as f32, HIRES.1 as f32);
            let view = crate::avionics::HsdView::new(
                DVec2::ZERO,
                0.0,
                crate::avionics::HSD_RANGES[self.av.hsd_range],
                self.av.hsd_centred,
                size,
            );
            // Map units (32 wu) per display pixel.
            let want = 1.0 / view.scale / 32.0;
            return (0..=10)
                .min_by(|&a, &b| {
                    (hires_scale(a).ln() - want.ln())
                        .abs()
                        .total_cmp(&(hires_scale(b).ln() - want.ln()).abs())
                })
                .unwrap_or(self.map_zoom);
        }
        self.map_zoom
    }

    /// The SMS page's ripple for the simulation: bombs per release and their spacing (ft);
    /// (0, 0) for single bombs and with the classic avionics.
    pub fn ripple(&self) -> (u8, u16) {
        if let Some(r) = self.panel_ripple {
            r
        } else if self.modern && self.av.ripple > 1 {
            (self.av.ripple, self.av.ripple_ft())
        } else {
            (0, 0)
        }
    }

    /// The SMS page's burst altitude for the simulation (ft above the ground); 0 (the
    /// simulation's default) with the classic avionics.
    pub fn burst_ft(&self) -> u16 {
        if self.modern { self.av.burst_ft() } else { 0 }
    }

    /// The tracking camera page is on this MFD (not covered by its format menu).
    pub fn camera_on(&self, side: MfdSide) -> bool {
        if let Some(page) = self.page() {
            side == MfdSide::Left && page == CarPage::Cam
        } else if self.modern {
            // A SLAM-ER's seeker picture takes the camera from the pod, a Maverick's too.
            let page = if self.slam_picture() {
                crate::avionics::Format::Slam
            } else if self.mav_picture() {
                crate::avionics::Format::Mav
            } else {
                crate::avionics::Format::Tgp
            };
            self.av.shown(page) == Some(side) && self.av.menu(side).is_none()
        } else {
            side == MfdSide::Right && self.right == RightMfd::Camera
        }
    }
}

/// A display command (keys, panel caps and bezel buttons).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MfdCmd {
    LeftPage(LeftMfd),
    RightPage(RightMfd),
    ZoomIn,
    ZoomOut,
    ToggleOrient,
    Flir,
    /// Aircraft-specific controls for the realistic F-117.
    F117(crate::f117::Command),
    Cam(CamDir),
    Ils,
    /// Modern avionics: a format on an MFD (swapping with the other MFD if it shows it).
    Format(MfdSide, crate::avionics::Format),
    /// Modern avionics: an MFD's bottom bezel button (0..5): its format, or the format menu
    /// when that format is up already.
    Row(MfdSide, u8),
    /// Modern avionics: a format picked in an MFD's format menu, for the bottom button the
    /// menu was opened from.
    Assign(MfdSide, crate::avionics::Format),
    /// Modern avionics: this MFD's format becomes the sensor of interest.
    Soi(MfdSide),
    /// Modern avionics: the sensor of interest moves to the other MFD.
    SwapSoi,
    HsdRange(i8),
    HsdCentre,
    /// The ground map's range a step out (+) or in (-).
    GmRange(i8),
    /// The radar to standby and back.
    RadarStandby,
    /// The ground map's SAR mode: on at the cursor, its next zoom level, off after the third.
    GmSar,
    /// The ground map's moving target mode (GMT) on or off.
    GmMoving,
    /// The A-A radar's range a step out (+) or in (-).
    FcrRange(i8),
    /// The RCS page's range a step out (+) or in (-), from AUTO.
    RcsRange(i8),
    /// The A-A radar's scan width (A6, A3, A1) and bars (4, 2, 1), each the next one round.
    FcrAz,
    FcrBars,
    /// The A-A radar's antenna a step up (+) or down (-).
    FcrElevation(i8),
    MapZoom(i8),
    MapWay,
    /// SMS page: the ORD (true) or WPN page.
    Sms(bool),
    /// SMS page: bombs per release up / down.
    Ripple(i8),
    /// SMS page: the ripple's spacing up / down.
    RippleSpacing(i8),
    /// SMS page: the CBU-105's burst altitude up / down.
    Burst(i8),
    /// SMS page: S-J (selective jettison) on or off.
    Jett,
    /// SMS page's S-J: this station (`bays` index) chosen to jettison with the trigger, or
    /// not any more.
    JettStation(u8),
    /// The A/A radar page's IFF: an interrogation (`crate::iff`).
    Iff,
    /// The F-35's RCS globe: its next view, its radars all or the tracking ones.
    RcsView,
    RcsFilter,
    HarmFilter,
    /// Tracking camera zoom step in / out, the next step round (auto, 1X..6X).
    CamZoom(i8),
    CamZoomCycle,
    /// The Maverick page's field of view: 0 the other one, above the narrow, below the wide.
    MavFov(i8),
    /// Targeting pod snowplow (with the pod the SOI): locks dropped, fixed ahead.
    TgpSp,
    /// Targeting pod back to slaved (a target key).
    TgpSlave,
    /// Targeting pod cursor zero: point track on the current steerpoint.
    TgpCz,
    /// The MAD page's buttons (the MH-60R).
    Asw(crate::avionics::AswOsb),
    /// The SLAM page's buttons (the F/A-18E).
    Slam(crate::slam_page::SlamOsb),
    /// The JAM page's buttons (the EA-18G).
    Jam(crate::jam_page::JamOsb),
    /// WAY page: nudges the selected waypoint one step over the map (screen x right, y up), as
    /// the keypad does (`edit_waypoints`).
    WaypointNudge(i8, i8),
    /// The F-15E's M button: MENU 1 on a display, or shut again.
    Menu(MfdSide),
    /// The F-15E's MENU 1 PROG: programming the display's sequence of three pages on or off.
    Prog(MfdSide),
    /// The F-15E's MENU 1: a page picked (up on the display, or into its sequence with PROG).
    Page(MfdSide, crate::avionics::Format),
    /// The F-15E's DCL: its pages decluttered or not.
    Declutter,
}

/// Sent by the cockpit's bezel buttons.
#[derive(Message, Debug, Clone, Copy)]
pub struct MfdCommand(pub MfdCmd);

/// What a bezel button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsbFn {
    Cmd(MfdCmd),
    Action(Action),
    /// A readout next to the button (it does nothing).
    Readout,
}

/// Bezel buttons per MFD: 0..5 along the top, 5..10 along the bottom (left to right), 10..15
/// down the left edge and 15..20 down the right one (top to bottom).
pub const OSB_COUNT: u8 = 20;

/// The edge of the display a bezel button is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsbEdge {
    Top,
    Bottom,
    Left,
    Right,
}

/// A bezel button's edge and its place along it (0..5, left to right or top to bottom).
pub fn osb_edge(slot: u8) -> (OsbEdge, u8) {
    let edge = [OsbEdge::Top, OsbEdge::Bottom, OsbEdge::Left, OsbEdge::Right][slot as usize / 5];
    (edge, slot % 5)
}

/// The slot of a real MFD's bezel button `n` (1..=20), numbered clockwise from the top left
/// one: 1..=5 along the top, 6..=10 down the right edge, 11..=15 along the bottom from the right,
/// 16..=20 up the left edge (the F-16's, a Cougar or Winwing MFD panel's). None past 20.
pub fn real_osb_slot(n: u8) -> Option<u8> {
    Some(match n {
        1..=5 => n - 1,
        6..=10 => 15 + (n - 6),
        11..=15 => 9 - (n - 11),
        16..=20 => 14 - (n - 16),
        _ => return None,
    })
}

/// Label, function and lit state of a bezel button on the current page (None = blank).
pub fn osb(side: MfdSide, slot: u8, s: &MfdState) -> Option<(&'static str, OsbFn, bool)> {
    use OsbFn::*;
    if let Some(page) = s.page() {
        return car_osb(side, slot, s, page);
    }
    if s.modern {
        return crate::avionics::osb(side, slot, s);
    }
    let cmd = |c| Cmd(c);
    Some(match (side, slot) {
        (MfdSide::Left, 0) => ("MAP", cmd(MfdCmd::LeftPage(LeftMfd::Map)), s.left == LeftMfd::Map),
        (MfdSide::Left, 1) => ("TAC", cmd(MfdCmd::LeftPage(LeftMfd::Tac)), s.left == LeftMfd::Tac),
        (MfdSide::Left, 4) if s.left == LeftMfd::Map => {
            (if s.map_heading_up { "HUP" } else { "NUP" }, cmd(MfdCmd::ToggleOrient), false)
        }
        (MfdSide::Left, 5) => ("ZM-", cmd(MfdCmd::ZoomOut), false),
        (MfdSide::Left, 6) => ("ZM+", cmd(MfdCmd::ZoomIn), false),
        (MfdSide::Right, 0) => {
            ("TC", cmd(MfdCmd::RightPage(RightMfd::Camera)), s.right == RightMfd::Camera)
        }
        (MfdSide::Right, 1) => {
            ("WAY", cmd(MfdCmd::RightPage(RightMfd::Way)), s.right == RightMfd::Way)
        }
        (MfdSide::Right, 2) => {
            ("WPN", cmd(MfdCmd::RightPage(RightMfd::Wpn)), s.right == RightMfd::Wpn)
        }
        (MfdSide::Right, 3) => {
            ("ORD", cmd(MfdCmd::RightPage(RightMfd::Ord)), s.right == RightMfd::Ord)
        }
        (MfdSide::Right, 4) => ("FLIR", cmd(MfdCmd::Flir), s.flir),
        (MfdSide::Right, 5..=8) if s.right == RightMfd::Camera => {
            let (label, dir) = [
                ("AHD", CamDir::Ahead),
                ("RGT", CamDir::Right),
                ("REAR", CamDir::Rear),
                ("LFT", CamDir::Left),
            ][slot as usize - 5];
            (label, cmd(MfdCmd::Cam(dir)), s.cam_dir == dir)
        }
        (MfdSide::Right, 10..=16 | 19) if s.right == RightMfd::Way => return way_osb(slot, s),
        (MfdSide::Right, 5) if s.right == RightMfd::Wpn => {
            ("SEL", Action(crate::input::Action::SelectWeapon), false)
        }
        (MfdSide::Right, 6) if s.right == RightMfd::Wpn => {
            (bomb_mode_label(s.ccrp), Action(crate::input::Action::BombMode), false)
        }
        (MfdSide::Right, 9) if s.right == RightMfd::Camera => {
            (cam_zoom_label(s.cam_zoom), cmd(MfdCmd::CamZoomCycle), s.cam_zoom.is_some())
        }
        // The third MFD's HSI page: the steerpoint.
        (MfdSide::Third, 0) => ("WP-", Action(crate::input::Action::LastWaypoint), false),
        (MfdSide::Third, 1) => ("WP+", Action(crate::input::Action::NextWaypoint), false),
        _ => return None,
    })
}

/// The buttons round a ground vehicle's display: its pages along the top and the bottom, the
/// page's own down the sides (the zoom or the waypoint at the top of the right edge).
fn car_osb(
    side: MfdSide,
    slot: u8,
    s: &MfdState,
    page: CarPage,
) -> Option<(&'static str, OsbFn, bool)> {
    use crate::avionics::Format;
    use OsbFn::*;
    if side != MfdSide::Left {
        return None;
    }
    let up = |label, cmd, p| (label, Cmd(cmd), page == p);
    let format = |f| MfdCmd::Format(MfdSide::Left, f);
    Some(match (page, slot) {
        (_, 0) => up("MAP", MfdCmd::LeftPage(LeftMfd::Map), CarPage::Map),
        (_, 1) => up("TAC", MfdCmd::LeftPage(LeftMfd::Tac), CarPage::Tac),
        (_, 2) => up("WAY", MfdCmd::RightPage(RightMfd::Way), CarPage::Way),
        (_, 3) => up("ORD", MfdCmd::RightPage(RightMfd::Ord), CarPage::Ord),
        (_, 4) => up("CAM", MfdCmd::RightPage(RightMfd::Camera), CarPage::Cam),
        (_, 5) => up("NAV", format(Format::Hsi), CarPage::Nav),
        (_, 6) => up("WPN", MfdCmd::RightPage(RightMfd::Wpn), CarPage::Wpn),
        (_, 7) => up("ENG", format(Format::Eng), CarPage::Eng),
        (CarPage::Way, 10..=16 | 19) => return way_osb(slot, s),
        (CarPage::Map | CarPage::Tac, 15) => ("ZM+", Cmd(MfdCmd::ZoomIn), false),
        (CarPage::Map | CarPage::Tac, 16) => ("ZM-", Cmd(MfdCmd::ZoomOut), false),
        (CarPage::Map, 17) => {
            (if s.map_heading_up { "HUP" } else { "NUP" }, Cmd(MfdCmd::ToggleOrient), false)
        }
        (CarPage::Map, 18) | (CarPage::Nav, 15) => {
            ("WP+", Action(crate::input::Action::NextWaypoint), false)
        }
        (CarPage::Map, 19) | (CarPage::Nav, 16) => {
            ("WP-", Action(crate::input::Action::LastWaypoint), false)
        }
        (CarPage::Cam, 10..=13) => {
            let (label, dir) = [
                ("AHD", CamDir::Ahead),
                ("RGT", CamDir::Right),
                ("REAR", CamDir::Rear),
                ("LFT", CamDir::Left),
            ][slot as usize - 10];
            (label, Cmd(MfdCmd::Cam(dir)), s.cam_dir == dir)
        }
        (CarPage::Cam, 15) => {
            (cam_zoom_label(s.cam_zoom), Cmd(MfdCmd::CamZoomCycle), s.cam_zoom.is_some())
        }
        (CarPage::Cam, 16) => ("FLIR", Cmd(MfdCmd::Flir), s.flir),
        _ => return None,
    })
}

/// The WAY page's side buttons: the left edge slews the selected waypoint (up, down, left,
/// right) and resets the waypoints; the top of the right edge selects the next and the previous
/// one, the bottom of it is F8 (edit mode, lit while it is on). The slew and reset buttons work
/// in edit mode only.
pub fn way_osb(slot: u8, s: &MfdState) -> Option<(&'static str, OsbFn, bool)> {
    use OsbFn::*;
    Some(match slot {
        10..=14 if !s.way_editing => return None,
        10 => ("UP", Cmd(MfdCmd::WaypointNudge(0, 1)), false),
        11 => ("DN", Cmd(MfdCmd::WaypointNudge(0, -1)), false),
        12 => ("LFT", Cmd(MfdCmd::WaypointNudge(-1, 0)), false),
        13 => ("RGT", Cmd(MfdCmd::WaypointNudge(1, 0)), false),
        14 => ("RST", Action(crate::input::Action::ResetWaypoint), false),
        15 => ("WP+", Action(crate::input::Action::NextWaypoint), false),
        16 => ("WP-", Action(crate::input::Action::LastWaypoint), false),
        19 => ("MOV", Action(crate::input::Action::ChangeWaypoint), s.way_editing),
        _ => return None,
    })
}

/// The weapons page's bombing mode button.
pub fn bomb_mode_label(ccrp: bool) -> &'static str {
    if ccrp { "CCRP" } else { "CCIP" }
}

/// Targeting pod / tracking camera magnification of each zoom step (air defence cameras too).
pub const CAM_ZOOMS: [u8; 7] = [1, 2, 4, 6, 10, 15, 20];
const CAM_ZOOM_LABELS: [&str; 7] = ["1X", "2X", "4X", "6X", "10X", "15X", "20X"];
/// The highest zoom step.
pub const CAM_ZOOM_MAX: u8 = CAM_ZOOMS.len() as u8 - 1;
/// The zoom step AUTO holds with nothing locked (4X).
pub const CAM_ZOOM_DEFAULT: u8 = 2;

/// Magnification of a zoom step.
pub fn cam_magnification(z: u8) -> f32 {
    CAM_ZOOMS[z.min(CAM_ZOOM_MAX) as usize] as f32
}

/// The highest zoom step magnifying at most `m` times (1X below).
pub fn cam_zoom_for(m: f32) -> u8 {
    CAM_ZOOMS.iter().rposition(|&z| z as f32 <= m).unwrap_or(0) as u8
}

/// Label of a camera zoom setting.
pub fn cam_zoom_label(z: Option<u8>) -> &'static str {
    z.and_then(|z| CAM_ZOOM_LABELS.get(z as usize).copied()).unwrap_or("AUTO")
}

/// Applies a camera zoom command (`auto`: the zoom step the range gives now).
pub fn cam_zoom(state: &mut MfdState, cmd: MfdCmd, auto: u8) {
    state.cam_zoom = match cmd {
        MfdCmd::CamZoom(d) => {
            Some((state.cam_zoom.unwrap_or(auto) as i32 + d as i32).clamp(0, CAM_ZOOM_MAX as i32)
                as u8)
        }
        MfdCmd::CamZoomCycle => match state.cam_zoom {
            None => Some(0),
            Some(z) if z < CAM_ZOOM_MAX => Some(z + 1),
            _ => None,
        },
        _ => state.cam_zoom,
    };
}

/// The key action that does the same as a display command (script `press=` lookups).
pub fn cmd_action(cmd: MfdCmd) -> Action {
    match cmd {
        MfdCmd::LeftPage(_) | MfdCmd::Asw(_) => Action::Maps,
        MfdCmd::RightPage(RightMfd::Camera) | MfdCmd::Cam(CamDir::Ahead) => Action::CamAhead,
        MfdCmd::Cam(CamDir::Right) => Action::CamRight,
        MfdCmd::Cam(CamDir::Rear) => Action::CamRear,
        MfdCmd::Cam(CamDir::Left) => Action::CamLeft,
        MfdCmd::RightPage(RightMfd::Way) => Action::SelectWaypoint,
        MfdCmd::RightPage(RightMfd::Wpn) => Action::Ordnance,
        MfdCmd::RightPage(RightMfd::Ord) => Action::MissionOrders,
        MfdCmd::ZoomIn => Action::MapZoomIn,
        MfdCmd::ZoomOut => Action::MapZoomOut,
        MfdCmd::ToggleOrient => Action::MapOrientation,
        MfdCmd::Flir => Action::Flir,
        MfdCmd::F117(c) => c.action(),
        MfdCmd::Ils => Action::Ils,
        MfdCmd::Format(_, f) | MfdCmd::Assign(_, f) | MfdCmd::Page(_, f) => f.action(),
        MfdCmd::Menu(_) | MfdCmd::Prog(_) | MfdCmd::Declutter => Action::Maps,
        MfdCmd::Row(..) => Action::Maps,
        MfdCmd::Soi(_) | MfdCmd::SwapSoi => Action::SwapSoi,
        MfdCmd::HsdRange(d)
        | MfdCmd::GmRange(d)
        | MfdCmd::FcrRange(d)
        | MfdCmd::RcsRange(d)
        | MfdCmd::MapZoom(d) => {
            if d > 0 {
                Action::MapZoomIn
            } else {
                Action::MapZoomOut
            }
        }
        MfdCmd::HsdCentre
        | MfdCmd::HarmFilter
        | MfdCmd::RadarStandby
        | MfdCmd::GmSar
        | MfdCmd::GmMoving
        | MfdCmd::FcrAz
        | MfdCmd::FcrBars
        | MfdCmd::FcrElevation(_) => Action::Maps,
        MfdCmd::CamZoom(d) => {
            if d > 0 {
                Action::CameraZoomIn
            } else {
                Action::CameraZoomOut
            }
        }
        MfdCmd::CamZoomCycle => Action::CameraZoomIn,
        MfdCmd::MavFov(d) => {
            if d >= 0 {
                Action::CameraZoomIn
            } else {
                Action::CameraZoomOut
            }
        }
        MfdCmd::TgpSp => Action::ClearTarget,
        MfdCmd::TgpSlave => Action::SelectTarget,
        MfdCmd::TgpCz => Action::SelectWaypoint,
        MfdCmd::MapWay => Action::SelectWaypoint,
        // The keypad slew is no action: the mode it works in.
        MfdCmd::WaypointNudge(..) => Action::ChangeWaypoint,
        MfdCmd::Sms(true) => Action::MissionOrders,
        MfdCmd::Jett | MfdCmd::JettStation(_) => Action::JettisonSelect,
        MfdCmd::Iff => Action::Iff,
        MfdCmd::RcsView | MfdCmd::RcsFilter => Action::Maps,
        MfdCmd::Sms(false) | MfdCmd::Ripple(_) | MfdCmd::RippleSpacing(_) | MfdCmd::Burst(_) => {
            Action::Ordnance
        }
        MfdCmd::Slam(_) | MfdCmd::Jam(_) => Action::Ordnance,
    }
}

pub fn apply(state: &mut MfdState, raster: &mut MapRaster, cmd: MfdCmd) {
    if state.car {
        if !state.car_command(cmd) {
            return;
        }
    } else if state.modern {
        crate::avionics::apply(state, raster, cmd);
        return;
    }
    match cmd {
        MfdCmd::LeftPage(p) => {
            state.left = p;
            raster.invalidate();
        }
        MfdCmd::RightPage(p) => state.right = p,
        MfdCmd::ZoomIn => match state.left {
            LeftMfd::Map if state.map_zoom < state.max_map_zoom() => {
                state.map_zoom += 1;
                raster.invalidate();
            }
            LeftMfd::Tac if state.tac_zoom < 7 => state.tac_zoom += 1,
            _ => {}
        },
        MfdCmd::ZoomOut => match state.left {
            LeftMfd::Map if state.map_zoom > 2 => {
                state.map_zoom -= 1;
                raster.invalidate();
            }
            LeftMfd::Tac if state.tac_zoom > 0 => state.tac_zoom -= 1,
            _ => {}
        },
        MfdCmd::ToggleOrient => {
            if state.hires {
                state.map_heading_up = !state.map_heading_up;
            }
        }
        MfdCmd::Flir => {
            state.flir = !state.flir;
            state.right = RightMfd::Camera;
        }
        MfdCmd::Cam(d) => {
            state.right = RightMfd::Camera;
            state.cam_dir = d;
        }
        MfdCmd::Ils => {
            state.ils = !state.ils;
            if state.ils {
                state.page_before_ils = Some(state.right);
                state.right = RightMfd::Camera;
            } else if let Some(p) = state.page_before_ils.take() {
                state.right = p;
            }
        }
        // Modern avionics only.
        _ => {}
    }
}

/// Mission orders shown on the ORD page: (colour, text) lines, upper-cased when drawn.
/// Colours: primary target 17, secondary 41, return-to-base 10. Set from the mission.
#[derive(Resource, Debug, Clone)]
pub struct MissionOrders {
    pub lines: Vec<(u8, String)>,
    /// The primary and the secondary objective achieved (ticked on the ORD page and the
    /// kneeboard).
    pub done: [bool; 2],
}

impl Default for MissionOrders {
    fn default() -> Self {
        Self { lines: vec![(10, "RETURN TO BASE".into())], done: [false; 2] }
    }
}

impl MissionOrders {
    /// The orders for a new mission, nothing achieved yet.
    pub fn set(&mut self, lines: Vec<(u8, String)>) {
        *self = Self { lines, done: [false; 2] };
    }

    /// The lines word-wrapped to `width` characters: (colour, text, ticked) rows, `ticked` on
    /// the first row of each achieved objective's first line.
    fn rows(&self, width: usize) -> Vec<(u8, String, bool)> {
        let ticked: Vec<usize> = [(17, self.done[0]), (41, self.done[1])]
            .into_iter()
            .filter(|o| o.1)
            .filter_map(|(c, _)| self.lines.iter().position(|l| l.0 == c))
            .collect();
        let mut rows = Vec::new();
        for (i, (colour, line)) in self.lines.iter().enumerate() {
            for (k, row) in wrap(line, width).into_iter().enumerate() {
                rows.push((*colour, row, k == 0 && ticked.contains(&i)));
            }
        }
        rows
    }
}

/// `s` broken at spaces into rows of at most `width` characters (longer words split).
fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut row = String::new();
    for word in s.split_whitespace() {
        let mut word: Vec<char> = word.chars().collect();
        let n = row.chars().count();
        if n > 0 && n + 1 + word.len() > width {
            rows.push(std::mem::take(&mut row));
        }
        while word.len() > width {
            rows.push(word.drain(..width).collect());
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.extend(word);
    }
    if !row.is_empty() || rows.is_empty() {
        rows.push(row);
    }
    rows
}

/// Tracking camera information (right MFD TC page), filled from the combat simulation's
/// target selection. The picture itself is rendered by a second camera (`trackcam.rs`) into a
/// texture shown behind the MFD hole; `live` = that picture is up, so the page background is
/// left see-through.
#[derive(Resource, Debug, Clone, Default)]
pub struct TrackCam {
    pub live: bool,
    /// Target name, two centred lines.
    pub name: [String; 2],
    /// The target is the mission's primary or secondary one: said under its name.
    pub mission_target: Option<MissionTarget>,
    /// What the picture is centred on (wu east, north): the target it follows, or the runway
    /// on an ILS approach. None when it only shows terrain.
    pub focus: Option<(f64, f64)>,
    pub range_km: Option<f32>,
    pub bearing: Option<i32>,
    /// Zoom step + 1, shown as "4X" (0 = hidden).
    pub zoom: u8,
    /// The target it holds is destroyed: said under its name.
    pub destroyed: bool,
}

/// Which of the mission's two targets the tracking camera looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionTarget {
    Primary,
    Secondary,
}

impl MissionTarget {
    /// What the camera page says of the target.
    fn label(self) -> &'static str {
        match self {
            MissionTarget::Primary => "PRIMARY TARGET",
            MissionTarget::Secondary => "SECONDARY TARGET",
        }
    }
}

impl TrackCam {
    /// The centred lines over the picture: the name, then which mission target it is.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        let name = self.name.iter().map(String::as_str).filter(|l| !l.is_empty());
        name.chain(self.mission_target.map(MissionTarget::label))
            .chain(self.destroyed.then_some("DESTROYED"))
    }
}

/// Other objects for the map and TAC displays (filled by the combat simulation).
#[derive(Resource, Debug, Clone, Default)]
pub struct Contacts {
    pub list: Vec<Contact>,
    /// The simulation's air lock, else its ground lock.
    pub locked: Option<ContactRef>,
    /// Where the simulation's ground lock is (wu east, north): an object, a designated point or
    /// the vehicle the point follows.
    pub ground_lock: Option<(f64, f64)>,
    /// Radar coverage arc of the sweep being displayed (MAP display).
    pub radar_arc: Option<MapArc>,
}

impl Contacts {
    /// The contacts the displays show (`Contact::seen`).
    pub fn shown(&self) -> impl Iterator<Item = &Contact> {
        self.list.iter().filter(|k| k.seen)
    }
}

/// A radar's coverage on the MAP display: radius `range * (EMV + score) / 100`, a full circle
/// while the site is searching, +-45 degrees towards the player once alerted.
#[derive(Debug, Clone, Copy)]
pub struct MapArc {
    /// Centre in map units.
    pub x: f64,
    pub y: f64,
    /// Radius in map units.
    pub radius: f64,
    /// Start/end bearing (BAM high byte, clockwise from north); None = full circle.
    pub arc: Option<(u8, u8)>,
    pub colour: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactKind {
    Aircraft,
    /// Attack drone (always shown: early warning datalink).
    Drone,
    Missile,
    GroundRadar,
    /// A ship (armed ones with their threat ring).
    Ship,
    Target,
}

#[derive(Debug, Clone, Copy)]
pub struct Contact {
    pub kind: ContactKind,
    /// World units east / north / altitude.
    pub east: f64,
    pub north: f64,
    pub alt: f32,
    /// Binary angle.
    pub heading: u16,
    /// Friendly (a lock prefers hostile contacts under the cursor).
    pub friendly: bool,
    /// What the displays show it as: friendly, hostile, None unknown (an aircraft not yet
    /// asked by IFF, `crate::iff`).
    pub identity: Option<bool>,
    /// What a lock on it locks (aircraft: flight unit; sites and targets: world object).
    pub target: Option<ContactRef>,
    /// Ground radar or armed ship: its threat ring.
    pub threat: Option<Threat>,
    /// On the displays: an aircraft the player's radar, or with it in standby another
    /// friendly radar, sees (everything else always).
    pub seen: bool,
    /// The player's own weapon in flight (blue on the HSD).
    pub own: bool,
    /// An enemy aircraft with a self-protection jammer (`stealth_sim::radar::jammer_type`).
    pub jammer: bool,
    /// An aircraft's or a drone's speed (m/s; 0 for the others).
    pub speed: f32,
}

/// A radar's threat ring on the HSD.
#[derive(Debug, Clone, Copy)]
pub struct Threat {
    /// Its missile's lock range (km).
    pub km: f32,
    /// RWR symbol (NUL padded; none for ships).
    pub label: [u8; 3],
    /// Doppler radar (solid ring; pulse radars dotted).
    pub doppler: bool,
    /// The ring is drawn (a campaign's enemy site: once friendly aircraft have detected it).
    pub ring: bool,
}

/// A lockable simulation object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContactRef {
    /// Flight unit index.
    Unit(usize),
    /// Another player's aircraft (pilot id).
    Pilot(u8),
    /// World object index.
    Object(usize),
    /// What is at this map point (a ship among the theater's tile objects): the simulation
    /// locks the tile object there.
    Point(i32, i32),
}

/// Mission clock for the WAY page ("TIME hh:mm:ss"): seconds of the day at take-off (from the
/// mission) and the elapsed mission time (the simulation's mission ticks; None = flight time).
#[derive(Resource, Debug, Clone, Copy)]
pub struct MissionClock {
    pub start_seconds: f32,
    pub elapsed: Option<f32>,
    /// Clock seconds per second flown (a campaign's sky runs faster): for the ETAs.
    pub rate: f32,
}

impl Default for MissionClock {
    fn default() -> Self {
        Self { start_seconds: 18.0 * 3600.0, elapsed: None, rate: 1.0 }
    }
}

/// The player drives a ground vehicle: its one display is his (`MfdState::car`).
fn driving(settings: &crate::settings::Settings) -> bool {
    settings.aircraft.spec().vehicle() && settings.gunner_seat().is_none()
}

/// A ground vehicle's map (7 km across) and TAC display (9 km) come up at this zoom.
const CAR_MAP_ZOOM: i32 = 7;
const CAR_TAC_ZOOM: i32 = 4;
/// The least speed the WAY page's times go by in a ground vehicle (the AI driver's).
const CAR_KMH: f32 = 45.0;

pub(crate) fn reset_mfd(
    mut state: ResMut<MfdState>,
    mut raster: ResMut<MapRaster>,
    settings: Res<crate::settings::Settings>,
) {
    let mut av = crate::avionics::AvionicsState::default();
    av.radar = settings.aircraft.spec().ground_radar;
    av.rcs = settings.aircraft.rcs_page();
    av.cargo = settings.aircraft.airlifter();
    av.aircraft = settings.aircraft;
    // The bottom rows the pilot set up stay from flight to flight (the cargo jet keeps its own).
    if av.cargo == state.av.cargo {
        av.keep_rows(&state.av);
    }
    av.set_mfds(settings.cockpit().0.mfd_count());
    av.bare = settings.cockpit().0.bare_scopes();
    if settings.aircraft == crate::aircraft::AircraftKind::F4E {
        av.phantom_start();
    }
    if av.cargo {
        av.cargo_start();
    }
    if settings.aircraft.spectre() {
        av.gunship_start();
    }
    if settings.aircraft.seahawk() {
        av.seahawk_start();
    }
    if settings.aircraft.strike_systems() {
        av.tornado_start();
    }
    crate::f117::configure(&mut av, crate::f117::active(&settings));
    if settings.aircraft == crate::aircraft::AircraftKind::F15E {
        av.f15e_start();
    }
    if settings.aircraft == crate::aircraft::AircraftKind::F35C {
        av.f35_start();
    }
    if settings.aircraft == crate::aircraft::AircraftKind::Rafale {
        av.rafale_start();
    }
    if settings.aircraft == crate::aircraft::AircraftKind::Typhoon {
        av.typhoon_start();
    }
    *state = MfdState {
        hires: settings.hires_displays(),
        modern: !settings.classic_avionics,
        // The targeting pod starts at 1X; the classic tracking camera zooms by range.
        cam_zoom: (!settings.classic_avionics).then_some(0),
        av,
        car: driving(&settings),
        ..default()
    };
    if settings.aircraft.spec().vehicle() {
        state.map_zoom = CAR_MAP_ZOOM;
        state.tac_zoom = CAR_TAC_ZOOM;
    }
    raster.invalidate();
    raster.geometry_theater.clear();
}

/// The weapons that bring the HARM display: the HARM, the Sidearm and the ALARM, which home on
/// the radars it shows (and lock them from it).
const HARM_PAGE_WEAPONS: [i32; 3] =
    [stealth_sim::HARM_WEAPON, stealth_sim::SIDEARM_WEAPON, stealth_sim::ALARM_WEAPON];

#[allow(clippy::too_many_arguments)]
pub(crate) fn mfd_keys(
    mut actions: MessageReader<ActionEvent>,
    mut commands: MessageReader<MfdCommand>,
    mut state: ResMut<MfdState>,
    mut raster: ResMut<MapRaster>,
    settings: Res<crate::settings::Settings>,
    cam: Res<TrackCam>,
    hud: Res<crate::hud::HudState>,
    stores: Res<crate::hud::Stores>,
    mut zoom_axis: MessageReader<crate::hotas::TgpZoomAxis>,
    combat: Option<Res<crate::combat::Combat>>,
    cm: Option<Res<crate::panel::Countermeasures>>,
) {
    let auto_zoom = cam.zoom.saturating_sub(1);
    let cm_keys = cm.map_or((false, false, false), |cm| (cm.ecm, cm.ir_jammer, cm.decoys > 0));
    if state.cm_keys != cm_keys {
        state.cm_keys = cm_keys;
    }
    // The TGP zoom axis sets the zoom step outright.
    if let Some(crate::hotas::TgpZoomAxis(z)) = zoom_axis.read().last() {
        state.cam_zoom = Some(*z);
    }
    let sfw = !stores.gun_selected && stores.bays.get(stores.selected).is_some_and(|b| b.sfw);
    if state.sfw != sfw {
        state.sfw = sfw;
    }
    let jett: Vec<bool> = stores.stations.iter().map(|&(g, n)| g.is_some() && n > 0).collect();
    if state.jett_stations != jett {
        // A station chosen to jettison that has nothing left is chosen no more.
        if let Some(k) = state.av.jett_station
            && !jett.get(k as usize).copied().unwrap_or(false)
        {
            state.av.jett_station = None;
        }
        state.jett_stations = jett;
    }
    if state.ccrp != hud.ccrp {
        state.ccrp = hud.ccrp;
    }
    let air = hud.mode == crate::hud::HudMode::Air;
    if state.air != air {
        state.air = air;
    }
    let ground = hud.mode == crate::hud::HudMode::Gnd;
    if state.ground != ground {
        state.ground = ground;
    }
    if state.hires != settings.hires_displays() || state.modern == settings.classic_avionics {
        state.hires = settings.hires_displays();
        state.modern = !settings.classic_avionics;
        state.map_zoom = state.map_zoom.min(state.max_map_zoom());
        raster.invalidate();
    }
    let car = driving(&settings);
    if state.car != car {
        state.car = car;
        raster.invalidate();
    }
    let radar = settings.aircraft.spec().ground_radar;
    if state.av.radar != radar {
        state.av.set_radar(radar);
    }
    let rcs = settings.aircraft.rcs_page();
    if state.av.rcs != rcs {
        state.av.set_rcs(rcs);
    }
    let cargo = settings.aircraft.airlifter();
    if state.av.cargo != cargo {
        state.av.set_cargo(cargo);
    }
    // The weapons' pages come with those weapons loaded (fired or not); in another's aircraft
    // (his crew member), with his.
    let aboard = crate::jam_page::aboard(&stores, combat.as_deref());
    let loaded = |w| aboard.iter().any(|&(k, _)| k == w);
    let harm = HARM_PAGE_WEAPONS.into_iter().any(loaded);
    let slam = loaded(stealth_sim::SLAMER_WEAPON);
    let jam = crate::jam_page::pods_aboard(&stores, combat.as_deref()) > 0;
    let mav = loaded(crate::mav_page::MAVERICK_WEAPON);
    let av = &state.av;
    if (av.harm_loaded, av.slam_loaded, av.jam_loaded, av.mav_loaded) != (harm, slam, jam, mav) {
        state.av.set_stores(harm, slam, jam, mav);
    }
    if state.av.aircraft != settings.aircraft {
        state.av.aircraft = settings.aircraft;
        // Retire the F-117's dedicated sensor before the new aircraft installs its pages.
        crate::f117::configure(&mut state.av, false);
        if settings.aircraft.seahawk() {
            state.av.seahawk_start();
        }
        if settings.aircraft.strike_systems() {
            state.av.tornado_start();
        }
        if settings.aircraft == crate::aircraft::AircraftKind::F4E {
            state.av.phantom_start();
        }
        if settings.aircraft == crate::aircraft::AircraftKind::F15E {
            state.av.f15e_start();
        }
        if settings.aircraft == crate::aircraft::AircraftKind::F35C {
            state.av.f35_start();
        }
        if settings.aircraft == crate::aircraft::AircraftKind::Rafale {
            state.av.rafale_start();
        }
        if settings.aircraft == crate::aircraft::AircraftKind::Typhoon {
            state.av.typhoon_start();
        }
    }
    let mfds = settings.cockpit().0.mfd_count();
    if state.av.mfds != mfds {
        state.av.set_mfds(mfds);
    }
    crate::f117::configure(&mut state.av, crate::f117::active(&settings));
    crate::f117::pages::sync_stores(&mut state.av, &stores);
    let bare = settings.cockpit().0.bare_scopes();
    if state.av.bare != bare {
        state.av.bare = bare;
    }
    // Each master mode keeps its own formats.
    if state.modern && state.av.set_master(hud.mode) {
        raster.invalidate();
    }
    for ActionEvent(a) in actions.read() {
        let cmd = match a {
            Action::Maps if let Some(page) = state.page() => {
                MfdCmd::LeftPage(if page == CarPage::Map { LeftMfd::Tac } else { LeftMfd::Map })
            }
            // (The driver's page stays up.)
            Action::NearestTarget if state.car => MfdCmd::TgpSlave,
            Action::Zoom | Action::MapZoomIn if state.page() == Some(CarPage::Cam) => {
                MfdCmd::CamZoom(1)
            }
            Action::Unzoom | Action::MapZoomOut if state.page() == Some(CarPage::Cam) => {
                MfdCmd::CamZoom(-1)
            }
            Action::Maps if state.modern => match state.av.next_left_format() {
                Some(f) => MfdCmd::Format(MfdSide::Left, f),
                None => continue,
            },
            // (Without MFDs, the F-14's and the A-6's, the aircraft's own scopes take it.)
            Action::SwapSoi if state.av.mfds > 0 => MfdCmd::SwapSoi,
            // Every zoom key pair (Z / X, the camera's and the map's) zooms the sensor of
            // interest: the targeting pod, or the HSD's range.
            Action::Zoom
            | Action::Unzoom
            | Action::CameraZoomIn
            | Action::CameraZoomOut
            | Action::MapZoomIn
            | Action::MapZoomOut
                if let Some(cmd) = soi_zoom(&state, *a) =>
            {
                cmd
            }
            Action::CameraZoomIn => MfdCmd::CamZoom(1),
            Action::CameraZoomOut => MfdCmd::CamZoom(-1),
            Action::Maps => MfdCmd::LeftPage(if state.left == LeftMfd::Map {
                LeftMfd::Tac
            } else {
                LeftMfd::Map
            }),
            Action::Zoom | Action::MapZoomIn => MfdCmd::ZoomIn,
            Action::Unzoom | Action::MapZoomOut => MfdCmd::ZoomOut,
            Action::MapOrientation => MfdCmd::ToggleOrient,
            Action::Ordnance => MfdCmd::RightPage(RightMfd::Wpn),
            Action::MissionOrders => MfdCmd::RightPage(RightMfd::Ord),
            // Cycling the waypoints (WP- / WP+) leaves the pages as they are.
            Action::SelectWaypoint | Action::ChangeWaypoint => MfdCmd::RightPage(RightMfd::Way),
            Action::Flir => MfdCmd::Flir,
            Action::CamAhead | Action::NearestTarget => MfdCmd::Cam(CamDir::Ahead),
            Action::SelectTarget if state.modern => MfdCmd::TgpSlave,
            Action::CamRear => MfdCmd::Cam(CamDir::Rear),
            Action::CamRight => MfdCmd::Cam(CamDir::Right),
            Action::CamLeft => MfdCmd::Cam(CamDir::Left),
            Action::Ils => MfdCmd::Ils,
            _ => continue,
        };
        apply_with_zoom(&mut state, &mut raster, cmd, auto_zoom);
    }
    for MfdCommand(cmd) in commands.read() {
        apply_with_zoom(&mut state, &mut raster, *cmd, auto_zoom);
    }
}

/// A zoom key's command while the sensor of interest zooms (modern avionics: the targeting pod
/// zooms, the HSD changes its range); None otherwise.
fn soi_zoom(state: &MfdState, a: Action) -> Option<MfdCmd> {
    use crate::avionics::Format;
    let d = match a {
        Action::Zoom | Action::CameraZoomIn | Action::MapZoomIn => 1,
        Action::Unzoom | Action::CameraZoomOut | Action::MapZoomOut => -1,
        _ => return None,
    };
    match state.av.soi_format().filter(|_| state.modern && !state.car)? {
        Format::Tgp => Some(MfdCmd::CamZoom(d)),
        Format::Mav => Some(MfdCmd::MavFov(d)),
        Format::Hsd | Format::Gm | Format::Fcr if d > 0 => Some(MfdCmd::ZoomIn),
        Format::Hsd | Format::Gm | Format::Fcr => Some(MfdCmd::ZoomOut),
        _ => None,
    }
}

/// Keypad slew speed of a waypoint being edited, in map pixels per second.
const WAYPOINT_SLEW_PX: f64 = 30.0;
/// A click on a bezel slew button moves the waypoint this far, in map pixels.
const WAYPOINT_NUDGE_PX: f64 = 5.0;
/// The theater's side, in map units (a waypoint stays on the map).
/// Map y (south) of the theater's south edge: north = `MAP_SIZE` - y in every theater.
const MAP_SIZE: f64 = 0x8000 as f64;

/// The WAY page is up (with the modern avionics: the MAP showing the waypoint table).
fn way_shown(state: &MfdState) -> bool {
    if let Some(page) = state.page() {
        page == CarPage::Way
    } else if state.modern {
        state.av.map_way && state.av.shown(crate::avionics::Format::Map).is_some()
    } else {
        state.right == RightMfd::Way
    }
}

/// The slew keys move the selected waypoint: the WAY page is in edit mode and, with the modern
/// avionics, the sensor of interest (else the keys would also move the SOI's cursor or pod).
pub(crate) fn editing_waypoints(state: &MfdState, wps: &Waypoints) -> bool {
    wps.editing
        && if state.modern && !state.car {
            state.av.soi_format() == Some(crate::avionics::Format::Map)
        } else {
            way_shown(state)
        }
}

/// Moves the selected waypoint by `d` map pixels (x right, y up on the screen); `heading` turns
/// the screen direction on a heading-up map.
fn move_waypoint(wps: &mut Waypoints, state: &MfdState, heading: f64, d: Vec2, px: f64) {
    let Some(wp) = wps.points.get(wps.current).copied() else { return };
    let rot = if state.map_heading_up { heading } else { 0.0 };
    // Screen direction (x right, y down) to map units (x east, y south), as `MapView` does.
    let step = px * hires_scale(state.map_zoom);
    let (sx, sy) = (d.x as f64, -d.y as f64);
    let (s, c) = rot.sin_cos();
    let (dx, dy) = ((sx * c - sy * s) * step, (sx * s + sy * c) * step);
    let span = crate::world::span();
    let x = (wp.east / 32.0 + dx).clamp(0.0, span.side() as f64);
    let y = (MAP_SIZE - wp.north / 32.0 + dy).clamp(span.top() as f64, MAP_SIZE);
    let i = wps.current;
    wps.points[i] = crate::hud::Waypoint { east: x * 32.0, north: (MAP_SIZE - y) * 32.0 };
}

/// F8, the WAY page in edit mode: the keypad moves the selected waypoint over the map (the
/// course line follows it); the mode ends when the page is left. With the modern avionics F8
/// makes the page the SOI, and the keys move the waypoint only while it is.
#[allow(clippy::too_many_arguments)]
fn edit_waypoints(
    mut actions: MessageReader<ActionEvent>,
    mut commands: MessageReader<MfdCommand>,
    mut state: ResMut<MfdState>,
    controls: Res<crate::input::FlightControls>,
    block: Res<crate::input::InputBlock>,
    (keys, config): (Res<ButtonInput<KeyCode>>, Res<crate::hotas::InputConfig>),
    time: Res<Time>,
    aircraft: Query<&Aircraft, With<Player>>,
    mut wps: ResMut<Waypoints>,
) {
    // The page switches on the key press itself; give it this frame to show.
    let pressed = actions.read().any(|a| a.0 == Action::ChangeWaypoint);
    if pressed && state.modern && !state.car && way_shown(&state) {
        state.av.soi = Some(crate::avionics::Format::Map);
    }
    if wps.editing && !way_shown(&state) && !pressed {
        wps.editing = false;
    }
    // The bezel slew buttons (in edit mode only): one step a click.
    let heading = aircraft.single().map_or(0.0, |a| a.euler().0 as f64);
    for MfdCommand(cmd) in commands.read() {
        let MfdCmd::WaypointNudge(x, y) = *cmd else { continue };
        if !wps.editing || !way_shown(&state) || block.0 {
            continue;
        }
        move_waypoint(&mut wps, &state, heading, Vec2::new(x as f32, y as f32), WAYPOINT_NUDGE_PX);
    }
    // The menu reads the keys while it is open.
    if !editing_waypoints(&state, &wps) || block.0 {
        return;
    }
    // As in the original, keypad 9 and 3 select the last and next waypoint, and only 8, 2, 4
    // and 6 move it: the diagonals do not.
    let n = wps.points.len();
    if n > 0 {
        if keys.just_pressed(KeyCode::Numpad9) {
            wps.current = (wps.current + n - 1) % n;
        }
        if keys.just_pressed(KeyCode::Numpad3) {
            wps.current = (wps.current + 1) % n;
        }
    }
    if controls.slew == Vec2::ZERO {
        return;
    }
    let keypad = |diagonals| crate::input::key_slew(&config, &keys, diagonals);
    let slew = controls.slew - keypad(true) + keypad(false);
    if slew == Vec2::ZERO {
        return;
    }
    let px = WAYPOINT_SLEW_PX * time.delta_secs() as f64;
    move_waypoint(&mut wps, &state, heading, slew, px);
}

/// Tells the displays whether the waypoints are being edited (their buttons' state).
fn show_way_editing(wps: Res<Waypoints>, mut state: ResMut<MfdState>) {
    if state.way_editing != wps.editing {
        state.way_editing = wps.editing;
    }
}

fn apply_with_zoom(state: &mut MfdState, raster: &mut MapRaster, cmd: MfdCmd, auto_zoom: u8) {
    if matches!(cmd, MfdCmd::CamZoom(_) | MfdCmd::CamZoomCycle) {
        cam_zoom(state, cmd, auto_zoom);
    } else {
        apply(state, raster, cmd);
    }
}

// ------------------------------------------------------------------------------------------
// Map: geometry and rasteriser

/// Flat geometry of one theater model for the map, in model units (x east, y north).
#[derive(Default, Clone)]
pub(crate) struct MapModel {
    attr: u8,
    /// Triangles in painter's order (by height).
    tris: Vec<([Vec2; 3], u8)>,
    lines: Vec<(Vec2, Vec2, u8)>,
}

/// The rendered map and the view it was rendered for. Classic: the MFD interior (77x60) and
/// its centre. Modern: a north-up buffer larger than the display's diagonal, resampled into
/// the display every frame.
#[derive(Resource)]
pub struct MapRaster {
    pub canvas: Canvas,
    /// Map centre in map units.
    pub centre: (i32, i32),
    pub zoom: i32,
    pub valid: bool,
    buffer: Canvas,
    buf_view: MapView,
    buf_valid: bool,
    models: HashMap<u8, MapModel>,
    geometry_theater: String,
}

/// Side of the modern map buffer (pixels).
const BUFFER: usize = 384;
/// The buffer is re-rendered when the display comes this close to its edge (pixels).
const BUFFER_MARGIN: f32 = 8.0;

impl Default for MapRaster {
    fn default() -> Self {
        Self {
            canvas: Canvas::new(CLASSIC.0, CLASSIC.1),
            centre: (0, 0),
            zoom: 2,
            valid: false,
            buffer: Canvas::new(BUFFER, BUFFER),
            buf_view: MapView::default(),
            buf_valid: false,
            models: HashMap::new(),
            geometry_theater: String::new(),
        }
    }
}

impl MapRaster {
    /// The theater's map geometry (empty until its models are loaded).
    pub fn models(&self) -> &HashMap<u8, MapModel> {
        &self.models
    }

    pub fn invalidate(&mut self) {
        self.valid = false;
        self.buf_valid = false;
    }
}

/// A modern map view: map units (x east, y south) to display pixels, square pixels, rotated so
/// that `rot` (radians clockwise from north) points up.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MapView {
    pub centre: DVec2,
    /// Map units per pixel.
    pub scale: f64,
    pub rot: f64,
    pub size: Vec2,
}

impl MapView {
    pub fn to_screen(self, x: f64, y: f64) -> Vec2 {
        let (dx, dy) = ((x - self.centre.x) / self.scale, (y - self.centre.y) / self.scale);
        let (s, c) = self.rot.sin_cos();
        Vec2::new(
            (dx * c + dy * s) as f32 + self.size.x / 2.0,
            (-dx * s + dy * c) as f32 + self.size.y / 2.0,
        )
    }

    pub fn to_map(self, p: Vec2) -> DVec2 {
        let (sx, sy) = ((p.x - self.size.x / 2.0) as f64, (p.y - self.size.y / 2.0) as f64);
        let (s, c) = self.rot.sin_cos();
        self.centre + DVec2::new(sx * c - sy * s, sx * s + sy * c) * self.scale
    }

    /// Screen direction of a map direction (x east, y south).
    pub fn dir(self, d: DVec2) -> Vec2 {
        let (s, c) = self.rot.sin_cos();
        Vec2::new((d.x * c + d.y * s) as f32, (-d.x * s + d.y * c) as f32)
    }
}

/// Map units per pixel of the modern map at a zoom level (same ground as the classic
/// display at each level, over three times the pixels).
fn hires_scale(zoom: i32) -> f64 {
    (1i32 << (10 - zoom)) as f64 / 3.0
}

/// The modern map view for an aircraft at map position `p` with heading `h` (radians clockwise
/// from north). North up: centred ahead of the aircraft, clamped to the theater. Heading up:
/// the aircraft sits at 70 % of the height.
pub fn hires_view(p: DVec2, h: f64, zoom: i32, heading_up: bool, size: Vec2) -> MapView {
    let scale = hires_scale(zoom);
    let ahead = DVec2::new(h.sin(), -h.cos());
    if heading_up {
        return MapView { centre: p + ahead * (0.2 * size.y as f64 * scale), scale, rot: h, size };
    }
    let mut centre = p + ahead * (0.2 * size.y.min(size.x) as f64 * scale);
    let half = DVec2::new(size.x as f64, size.y as f64) / 2.0 * scale;
    // Kept on the theater while the view is smaller than it.
    let span = crate::world::span();
    let (side, top) = (span.side() as f64, span.top() as f64);
    for (c, hf, lo) in [(&mut centre.x, half.x, 0.0), (&mut centre.y, half.y, top)] {
        if hf < side / 2.0 {
            *c = c.clamp(lo + hf, lo + side - hf);
        }
    }
    MapView { centre, scale, rot: 0.0, size }
}

/// Parses `_s<slot>v<value>` conditions of a node name.
fn conditions(name: &str) -> Vec<(usize, i16)> {
    let mut out = Vec::new();
    for part in name.split("_s").skip(1) {
        let Some((slot, rest)) = part.split_once('v') else { continue };
        let value: String = rest.chars().take_while(|c| *c == '-' || c.is_ascii_digit()).collect();
        if let (Ok(s), Ok(v)) = (slot.parse::<usize>(), value.parse::<i16>()) {
            out.push((s, v));
        }
    }
    out
}

struct GeometrySource<'a> {
    nodes: &'a Assets<GltfNode>,
    meshes: &'a Assets<GltfMesh>,
    mesh_data: &'a Assets<Mesh>,
    material_names: HashMap<AssetId<GltfMaterial>, String>,
}

impl GeometrySource<'_> {
    /// Collects the most detailed level of a model (intact, lights off).
    fn collect(
        &self,
        handle: &Handle<GltfNode>,
        parent: Mat4,
        out: &mut Vec<(Vec<Vec3>, u8)>,
        lines: &mut Vec<(Vec3, Vec3, u8)>,
    ) {
        let Some(node) = self.nodes.get(handle) else { return };
        let name = node.name.as_str();
        if name.contains("_dots_") || conditions(name).iter().any(|&(_, v)| v != 0) {
            return;
        }
        // Only level 0 below the model root.
        if let Some(i) = name.rfind("_lod") {
            let digits: String = name[i + 4..].chars().take_while(char::is_ascii_digit).collect();
            if digits.parse::<u32>().is_ok_and(|k| k != 0) {
                return;
            }
        }
        let t = node.transform;
        let m = parent * Mat4::from_scale_rotation_translation(t.scale, t.rotation, t.translation);
        if let Some(mesh) = node.mesh.as_ref().and_then(|h| self.meshes.get(h)) {
            let node_colour = index_from_name(name);
            for prim in &mesh.primitives {
                let colour = node_colour
                    .or_else(|| {
                        prim.material
                            .as_ref()
                            .and_then(|h| self.material_names.get(&h.id()))
                            .and_then(|n| index_from_name(n))
                    })
                    .unwrap_or(15);
                let Some(data) = self.mesh_data.get(&prim.mesh) else { continue };
                let Some(VertexAttributeValues::Float32x3(pos)) =
                    data.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    continue;
                };
                let pos: Vec<Vec3> =
                    pos.iter().map(|&p| m.transform_point3(Vec3::from(p))).collect();
                let idx: Vec<usize> = match data.indices() {
                    Some(Indices::U16(v)) => v.iter().map(|&i| i as usize).collect(),
                    Some(Indices::U32(v)) => v.iter().map(|&i| i as usize).collect(),
                    None => (0..pos.len()).collect(),
                };
                match data.primitive_topology() {
                    PrimitiveTopology::TriangleList => {
                        for t in idx.as_chunks::<3>().0 {
                            out.push((vec![pos[t[0]], pos[t[1]], pos[t[2]]], colour));
                        }
                    }
                    PrimitiveTopology::LineList => {
                        for l in idx.as_chunks::<2>().0 {
                            lines.push((pos[l[0]], pos[l[1]], colour));
                        }
                    }
                    _ => {}
                }
            }
        }
        for c in &node.children {
            self.collect(c, m, out, lines);
        }
    }
}

/// Flat map geometry of a theater's models (`<id>_NNN` nodes of its glTF file, or the models they
/// refer to: `models::model_ref`), once the files are loaded (`ModelLibrary::load_with_refs`).
pub(crate) fn map_models(
    id: &str,
    files: &HashMap<String, Handle<Gltf>>,
    gltfs: &Assets<Gltf>,
    nodes: &Assets<GltfNode>,
    meshes: &Assets<GltfMesh>,
    mesh_data: &Assets<Mesh>,
) -> Option<HashMap<u8, MapModel>> {
    let g = gltfs.get(files.get(id)?)?;
    let mut material_names: HashMap<AssetId<GltfMaterial>, String> =
        g.named_materials.iter().map(|(n, h)| (h.id(), n.to_string())).collect();
    let mut shapes = Vec::new();
    for shape in 0..=255u8 {
        let name = format!("{}_{:03}", id, shape);
        let Some(handle) = g.named_nodes.get(name.as_str()) else { continue };
        let node = nodes.get(handle);
        let attr = node
            .and_then(|n| n.extras.as_ref())
            .and_then(|x| serde_json::from_str::<serde_json::Value>(&x.value).ok())
            .and_then(|v| v["attr"].as_u64())
            .unwrap_or(0) as u8;
        let handle = match node.and_then(crate::models::model_ref) {
            Some((file, number)) => {
                let r = gltfs.get(files.get(&file)?)?;
                material_names
                    .extend(r.named_materials.iter().map(|(n, h)| (h.id(), n.to_string())));
                r.named_nodes.get(format!("{file}_{number:03}").as_str())?.clone()
            }
            None => handle.clone(),
        };
        shapes.push((shape, attr, handle));
    }
    let src = GeometrySource { nodes, meshes, mesh_data, material_names };
    let mut models = HashMap::new();
    for (shape, attr, handle) in shapes {
        let (mut tris, mut lines) = (Vec::new(), Vec::new());
        src.collect(&handle, Mat4::IDENTITY, &mut tris, &mut lines);
        // Painter's order: coplanar primitives were lifted along their normal by list position.
        tris.sort_by(|a, b| {
            let h = |t: &Vec<Vec3>| t.iter().map(|p| p.y).sum::<f32>();
            h(&a.0).total_cmp(&h(&b.0))
        });
        let flat = |p: Vec3| Vec2::new(p.x, -p.z);
        models.insert(
            shape,
            MapModel {
                attr,
                tris: tris
                    .into_iter()
                    .map(|(p, c)| ([flat(p[0]), flat(p[1]), flat(p[2])], c))
                    .collect(),
                lines: lines.into_iter().map(|(a, b, c)| (flat(a), flat(b), c)).collect(),
            },
        );
    }
    Some(models)
}

/// Extracts the map geometry of the theater models once they are loaded.
#[allow(clippy::too_many_arguments)]
fn build_map_geometry(
    theater: Option<Res<Theater>>,
    library: Res<ModelLibrary>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    meshes: Res<Assets<GltfMesh>>,
    mesh_data: Res<Assets<Mesh>>,
    mut raster: ResMut<MapRaster>,
    terrain: Res<crate::terrain::RefinedTerrain>,
) {
    let Some(theater) = theater else { return };
    if raster.geometry_theater == theater.id || !terrain.ready(&theater.id) {
        return;
    }
    let Some(models) = map_models(&theater.id, &library.files, &gltfs, &nodes, &meshes, &mesh_data)
        .filter(|m| !m.is_empty())
    else {
        return;
    };
    raster.models = models;
    raster.geometry_theater = theater.id.clone();
    raster.valid = false;
}

/// Classic map projection: map units -> MFD pixels (the centre (112, 139) on the
/// 320x200 screen is (38, 29) in the display).
pub fn map_to_screen(centre: (i32, i32), zoom: i32, x: f64, y: f64) -> Vec2 {
    let s = (1i32 << (10 - zoom)) as f64;
    Vec2::new(
        (38.0 + (x - centre.0 as f64) / s) as f32,
        (29.0 + (y - centre.1 as f64) * 0.75 / s) as f32,
    )
}

/// Map centre for an aircraft position: ahead along the heading, clamped to the theater.
fn map_centre(x: i32, y: i32, heading: u16, zoom: i32) -> (i32, i32) {
    let r = (0x8000u32 >> zoom) as f32;
    let a = heading as f32 / 65536.0 * std::f32::consts::TAU;
    let lo_x = 0x4D << (9 - zoom);
    let lo_y = (60 << (9 - zoom)) / 3 * 4;
    let cx = (x + (a.sin() * r) as i32).clamp(lo_x, 0x7FFF - lo_x);
    let cy = (y - (a.cos() * r) as i32).clamp(lo_y, 0x7FFF - lo_y);
    (cx, cy)
}

fn render_map(
    q: Query<(&Aircraft, &WorldPos), With<Player>>,
    state: Res<MfdState>,
    theater: Option<Res<Theater>>,
    palette: Option<Res<Palette>>,
    mut raster: ResMut<MapRaster>,
) {
    let (Some(theater), Some(palette)) = (theater, palette) else { return };
    let Ok((a, pos)) = q.single() else { return };
    if !state.map_shown() || raster.models.is_empty() {
        return;
    }
    let (x, y) = map_units(pos);
    let (h, _, _) = a.euler();
    let zoom = state.raster_zoom();
    let map16 = palette
        .remaps
        .iter()
        .find(|t| t.name == "map16")
        .map(|t| t.entries.clone())
        .unwrap_or_default();
    let remap = |c: u8| map16.get(c as usize).map_or(c, |w| (*w & 0xFF) as u8);
    let raster = raster.as_mut();

    if state.hires {
        let (bx, by) = bevy_to_map(pos);
        let view =
            if state.rafale_tac_shown() && state.av.shown(crate::avionics::Format::Map).is_none() {
                // The ground under the Rafale's plan view, heading up (at the raster's scale).
                let (per_unit, size, ahead) = crate::rafale::pages::tac_map_area();
                let scale = hires_scale(zoom);
                let dir = DVec2::new((h as f64).sin(), -(h as f64).cos());
                MapView {
                    centre: DVec2::new(bx, by) + dir * (ahead as f64 * per_unit),
                    scale,
                    rot: h as f64,
                    size: size * (per_unit / scale) as f32,
                }
            } else {
                hires_view(
                    DVec2::new(bx, by),
                    h as f64,
                    zoom,
                    state.map_heading_up || state.tsd_shown(),
                    Vec2::new(HIRES.0 as f32, HIRES.1 as f32),
                )
            };
        if raster.buf_valid && raster.buf_view.scale == view.scale {
            // Re-render when the display gets near the buffer's edge.
            let corners =
                [Vec2::ZERO, Vec2::new(view.size.x, 0.0), view.size, Vec2::new(0.0, view.size.y)];
            let lim = BUFFER as f32 - BUFFER_MARGIN;
            let inside = corners.iter().all(|&c| {
                let m = view.to_map(c);
                let b = raster.buf_view.to_screen(m.x, m.y);
                b.x >= BUFFER_MARGIN && b.y >= BUFFER_MARGIN && b.x <= lim && b.y <= lim
            });
            if inside {
                return;
            }
        }
        let bv = MapView {
            centre: view.centre,
            scale: view.scale,
            rot: 0.0,
            size: Vec2::splat(BUFFER as f32),
        };
        raster.buf_view = bv;
        raster.buf_valid = true;
        let half = bv.size.x as f64 / 2.0 * bv.scale * 32.0;
        let visible = (bv.centre.x * 32.0, (0x8000 as f64 - bv.centre.y) * 32.0, half, half);
        let to_px = |east: f64, north: f64| bv.to_screen(east / 32.0, 0x8000 as f64 - north / 32.0);
        rasterise_map(&mut raster.buffer, &raster.models, &theater, &to_px, visible, zoom, &remap);
        return;
    }

    if raster.valid {
        // Re-render when the aircraft leaves the display.
        let p = map_to_screen(raster.centre, raster.zoom, x as f64, y as f64);
        if p.x >= 0.0
            && p.x <= (CLASSIC.0 - 1) as f32
            && p.y >= 0.0
            && p.y <= (CLASSIC.1 - 1) as f32
        {
            return;
        }
    }
    let centre = map_centre(x, y, to_bam(h) as i32 as u16, zoom);
    raster.centre = centre;
    raster.zoom = zoom;
    raster.valid = true;
    // Visible world rectangle (with margin).
    let s = (1i32 << (10 - zoom)) as f64 * 32.0;
    let visible =
        (centre.0 as f64 * 32.0, (0x8000 - centre.1) as f64 * 32.0, 40.0 * s, 32.0 * s / 0.75);
    let to_px = |east: f64, north: f64| {
        map_to_screen(centre, zoom, east / 32.0, 0x8000 as f64 - north / 32.0)
    };
    rasterise_map(&mut raster.canvas, &raster.models, &theater, &to_px, visible, zoom, &remap);
}

/// Exact map units (x east, y south) of a position.
fn bevy_to_map(pos: &WorldPos) -> (f64, f64) {
    let (e, n, _) = bevy_to_wu(pos.0);
    (e / 32.0, 0x8000 as f64 - n / 32.0)
}

/// Renders the theater top-down: LOD4, LOD3, LOD2 tiles (a level only if
/// its tiles are larger than 16 units on screen at the classic scale), then LOD4 and LOD3
/// again for the models flagged 0x80 (drawn on top). Only ground-level objects (z = 0) are
/// drawn. `to_px` maps world units (east, north) to canvas pixels; `visible` is the world
/// rectangle to cover (centre east, centre north, half width, half height).
pub(crate) fn rasterise_map(
    c: &mut Canvas,
    models: &HashMap<u8, MapModel>,
    theater: &Theater,
    to_px: &dyn Fn(f64, f64) -> Vec2,
    visible: (f64, f64, f64, f64),
    zoom: i32,
    remap: &dyn Fn(u8) -> u8,
) {
    c.clear(6);
    let (cx, cn, half_w, half_h) = visible;
    for (level, flagged) in [(4usize, false), (3, false), (2, false), (4, true), (3, true)] {
        if (4 - level as i32) * 2 + (9 - zoom) >= 8 {
            continue;
        }
        let unit = LEVEL_UNIT[level];
        let tile = 4096.0 * unit;
        let lo = if level == 4 { -2 } else { 0 };
        let range = |a: f64, b: f64| ((a / tile).floor() as i32 - 1, (b / tile).floor() as i32 + 1);
        let (c0, c1) = range(cx - half_w, cx + half_w);
        let (r0, r1) = range(cn - half_h, cn + half_h);
        for row in r0.max(lo)..=r1.min(theater.grid.dim(level) + lo - 1) {
            for col in c0.max(lo)..=c1.min(theater.grid.dim(level) + lo - 1) {
                let tile_type = theater.grid.tile(level, col, row) as usize;
                let Some(objects) = theater.tiles.tiles.get(level).and_then(|t| t.get(tile_type))
                else {
                    continue;
                };
                let (tx, ty) =
                    ((col as f64 * 4096.0 + 2048.0) * unit, (row as f64 * 4096.0 + 2048.0) * unit);
                for o in objects.iter().filter(|o| o.z == 0) {
                    let Some(m) = models.get(&o.shape) else { continue };
                    if level >= 3 && (m.attr & 0x80 != 0) != flagged {
                        continue;
                    }
                    let place = |p: Vec2| {
                        to_px(
                            tx + (o.x as f64 + p.x as f64) * unit,
                            ty + (o.y as f64 + p.y as f64) * unit,
                        )
                    };
                    for (t, colour) in &m.tris {
                        fill_triangle(c, [place(t[0]), place(t[1]), place(t[2])], remap(*colour));
                    }
                    for (a, b, colour) in &m.lines {
                        let (a, b) = (place(*a), place(*b));
                        c.line(
                            a.x.floor() as i32,
                            a.y.floor() as i32,
                            b.x.floor() as i32,
                            b.y.floor() as i32,
                            remap(*colour),
                        );
                    }
                }
            }
        }
    }
}

/// Fills a triangle (pixel centres inside, top-left fill rule).
fn fill_triangle(c: &mut Canvas, v: [Vec2; 3], colour: u8) {
    let area = (v[1] - v[0]).perp_dot(v[2] - v[0]);
    if area.abs() < 1e-6 {
        return;
    }
    let v = if area < 0.0 { [v[0], v[2], v[1]] } else { v };
    let min = v[0].min(v[1]).min(v[2]);
    let max = v[0].max(v[1]).max(v[2]);
    let (x0, x1) = ((min.x.floor() as i32).max(0), (max.x.ceil() as i32).min(c.w as i32 - 1));
    let (y0, y1) = ((min.y.floor() as i32).max(0), (max.y.ceil() as i32).min(c.h as i32 - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let inside = (0..3).all(|i| {
                let (a, b) = (v[i], v[(i + 1) % 3]);
                let e = (b - a).perp_dot(p - a);
                let top_left = (a.y == b.y && b.x < a.x) || b.y < a.y;
                e > 0.0 || (e == 0.0 && top_left)
            });
            if inside {
                c.set(x, y, colour);
            }
        }
    }
}

// ------------------------------------------------------------------------------------------
// Drawing

#[derive(SystemParam)]
pub struct MfdParams<'w, 's> {
    pub aircraft: Query<'w, 's, (&'static Aircraft, &'static WorldPos), With<Player>>,
    pub state: Res<'w, MfdState>,
    pub raster: Res<'w, MapRaster>,
    pub orders: Res<'w, MissionOrders>,
    pub cam: Res<'w, TrackCam>,
    pub contacts: Res<'w, Contacts>,
    pub clock: Res<'w, MissionClock>,
    pub stores: Res<'w, Stores>,
    pub waypoints: Res<'w, Waypoints>,
    pub theater: Option<Res<'w, Theater>>,
    pub time: Res<'w, Time>,
    pub palette: Option<Res<'w, Palette>>,
    pub emitters: Res<'w, crate::rwr::Emitters>,
    pub constants: Option<Res<'w, crate::flight::FlightConstants>>,
    pub radar: Option<Res<'w, crate::ground_radar::GroundRadar>>,
    pub aa_radar: Option<Res<'w, crate::aa_radar::AaRadar>>,
    pub cm: Res<'w, crate::panel::Countermeasures>,
    /// Our signature and the radar signals at us, and their history (the RCS page).
    pub emv: Res<'w, crate::panel::Emv>,
    /// The cargo jet's hold, ramp and airdrop (the CGO page).
    pub cues: Res<'w, crate::hud::HudCues>,
    pub threats: Res<'w, crate::mpd::ThreatHistory>,
    /// The wind (the HSI page's readout).
    pub weather: Option<Res<'w, crate::weather::WeatherState>>,
    /// The MAD's trace (the MH-60R's MAD page).
    pub mad: Res<'w, crate::asw::mad::MadTrace>,
    /// The F-4E's panel: its back seat's scope's mode knob (`phantom::dscg`).
    pub phantom: Res<'w, crate::phantom::PhantomPanel>,
    /// The warning lights and those the master caution acknowledged (the F-35C's ICAWS).
    pub warnings: Res<'w, crate::panel::Warnings>,
    pub wca_ack: Res<'w, crate::mpd::WcaAck>,
}

/// MFD text helper: x = 4*col, y = 6*row in the display.
fn mfd_text(c: &mut Canvas, fonts: &Fonts, col: i32, row: i32, s: &str, colour: u8) {
    fonts.text(c, 4 * col, 6 * row, &upper(s), colour);
}

/// Modern display text: the flight font at twice the size (8 px advance, 10 px high).
fn text2(c: &mut Canvas, fonts: &Fonts, x: i32, y: i32, s: &str, colour: u8) -> i32 {
    fonts.text_scaled(c, x, y, &upper(s), colour, 2)
}

pub(crate) fn hms(seconds: f32) -> (u32, u32, u32) {
    let s = seconds.max(0.0) as u32 % 86400;
    (s / 3600, s / 60 % 60, s % 60)
}

/// Pixels of a modern TAC display per classic one.
const K: i32 = 3;

impl MfdParams<'_, '_> {
    /// Whether the right display should let the tracking camera picture through (index 0).
    pub fn camera_see_through(&self, side: MfdSide) -> bool {
        self.cam.live && self.state.camera_on(side)
    }

    pub fn draw_left(&self, c: &mut Canvas, art: &CockpitArt, fonts: &Fonts) {
        let ac = self.aircraft.single().ok();
        c.reset_clip();
        if let Some(page) = self.state.page() {
            match page {
                CarPage::Map => self.draw_map_hires(c, art, fonts, ac, false),
                CarPage::Way if self.state.way_editing => {
                    self.draw_map_hires(c, art, fonts, ac, false)
                }
                CarPage::Tac => self.draw_tac_hires(c, art, fonts, ac),
                CarPage::Way => self.draw_way_hires(c, fonts, ac),
                CarPage::Ord => self.draw_ord_hires(c, fonts),
                CarPage::Cam => self.draw_camera_hires(c, fonts),
                CarPage::Nav => crate::avionics::draw_hsi_page(self, c, fonts),
                CarPage::Wpn => self.draw_car_weapons(c, fonts),
                CarPage::Eng => self.draw_car_engine(c, fonts, ac.map(|a| a.0)),
            }
            return;
        }
        if self.state.modern {
            crate::avionics::draw(self, MfdSide::Left, c, art, fonts);
            return;
        }
        match (self.state.left, self.state.hires) {
            (LeftMfd::Map, false) => self.draw_map(c, ac),
            (LeftMfd::Tac, false) => self.draw_tac(c, art, ac),
            (LeftMfd::Map, true) => self.draw_map_hires(c, art, fonts, ac, false),
            (LeftMfd::Tac, true) => self.draw_tac_hires(c, art, fonts, ac),
        }
    }

    /// The third MFD: the HSI page with the classic avionics, any format with the modern
    /// avionics.
    pub fn draw_third(&self, c: &mut Canvas, art: &CockpitArt, fonts: &Fonts) {
        c.reset_clip();
        if self.state.modern {
            crate::avionics::draw(self, MfdSide::Third, c, art, fonts);
        } else {
            crate::avionics::draw_hsi_page(self, c, fonts);
        }
    }

    /// The fourth MFD: the engine page with the classic avionics, any format with the modern
    /// avionics.
    pub fn draw_fourth(&self, c: &mut Canvas, art: &CockpitArt, fonts: &Fonts) {
        c.reset_clip();
        if self.state.modern {
            crate::avionics::draw(self, MfdSide::Fourth, c, art, fonts);
        } else {
            crate::avionics::draw_eng_page(self, c, fonts);
        }
    }

    pub fn draw_right(&self, c: &mut Canvas, art: &CockpitArt, fonts: &Fonts) {
        let ac = self.aircraft.single().ok();
        c.reset_clip();
        if self.state.modern {
            crate::avionics::draw(self, MfdSide::Right, c, art, fonts);
            return;
        }
        match (self.state.right, self.state.hires) {
            (RightMfd::Camera, false) => self.draw_camera_page(c, fonts),
            (RightMfd::Way, false) => self.draw_way(c, fonts, ac),
            (RightMfd::Wpn, false) => self.draw_wpn(c, art, fonts),
            (RightMfd::Ord, false) => self.draw_ord(c, fonts),
            (RightMfd::Camera, true) => self.draw_camera_hires(c, fonts),
            (RightMfd::Way, true) => self.draw_way_hires(c, fonts, ac),
            (RightMfd::Wpn, true) => self.draw_wpn_hires(c, art, fonts),
            (RightMfd::Ord, true) => self.draw_ord_hires(c, fonts),
        }
    }

    // --- Classic (77x60) pages ----------------------------------------------------------------

    fn draw_map(&self, c: &mut Canvas, ac: Option<(&Aircraft, &WorldPos)>) {
        if !self.raster.valid {
            c.clear(6);
            return;
        }
        c.copy_rect(&self.raster.canvas, 0, 0, 77, 60, 0, 0);
        let (centre, zoom) = (self.raster.centre, self.raster.zoom);
        let blink = crate::hud::blink(&self.time);
        for k in self.contacts.shown() {
            let p = map_to_screen(centre, zoom, k.east / 32.0, 0x8000 as f64 - k.north / 32.0);
            let (x, y) = (p.x as i32, p.y as i32);
            match k.kind {
                ContactKind::Aircraft => c.fill_rect(x, y, 2, 2, if k.friendly { 10 } else { 41 }),
                ContactKind::Drone => c.fill_rect(x, y, 2, 1, 13),
                ContactKind::Missile => c.set(x, y, 17),
                ContactKind::GroundRadar => {
                    c.fill_rect(x, y, 2, 2, if k.friendly { 10 } else { 0 })
                }
                ContactKind::Ship => c.fill_rect(x, y, 3, 1, if k.friendly { 10 } else { 13 }),
                ContactKind::Target if blink => c.fill_rect(x - 1, y - 1, 3, 3, 15),
                ContactKind::Target => {}
            }
        }
        // Radar coverage arc of the current sweep.
        if let Some(arc) = &self.contacts.radar_arc {
            let o = map_to_screen(centre, zoom, arc.x, arc.y);
            let r = arc.radius / (1i32 << (10 - zoom)) as f64;
            let (a0, a1) = arc_range(arc);
            let steps = ((a1 - a0) * r / 16.0).clamp(16.0, 512.0) as i32;
            let mut prev: Option<(i32, i32)> = None;
            for i in 0..=steps {
                let t = (a0 + (a1 - a0) * i as f64 / steps as f64) / 256.0 * std::f64::consts::TAU;
                let p = (o.x as f64 + r * t.sin(), o.y as f64 - r * 0.75 * t.cos());
                let p = (p.0 as i32, p.1 as i32);
                if let Some(q) = prev {
                    c.line(q.0, q.1, p.0, p.1, arc.colour);
                }
                prev = Some(p);
            }
        }
        // With the WAY page up (F7, F8): the flight plan, green from waypoint to waypoint and
        // white from the aircraft to the selected one; it follows a waypoint being moved.
        if self.state.right == RightMfd::Way {
            let pts: Vec<(i32, i32)> = self
                .waypoints
                .points
                .iter()
                .map(|w| {
                    let p = map_to_screen(centre, zoom, w.east / 32.0, MAP_SIZE - w.north / 32.0);
                    (p.x as i32, p.y as i32)
                })
                .collect();
            for pair in pts.windows(2) {
                c.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 10);
            }
            if let (Some((_, pos)), Some(&(wx, wy))) = (ac, pts.get(self.waypoints.current)) {
                let (x, y) = map_units(pos);
                let p = map_to_screen(centre, zoom, x as f64, y as f64);
                c.line(p.x as i32, p.y as i32, wx, wy, 15);
            }
            for (i, &(x, y)) in pts.iter().enumerate() {
                let colour = if i == self.waypoints.current { 15 } else { 19 };
                c.fill_rect(x - 1, y - 1, 3, 3, colour);
            }
        }
        // Own aircraft: white chevron.
        if let Some((_, pos)) = ac {
            let (x, y) = map_units(pos);
            let p = map_to_screen(centre, zoom, x as f64, y as f64);
            let (x, y) = (p.x as i32 - 1, p.y as i32);
            c.set(x, y - 2, 15);
            c.set(x, y - 1, 15);
            c.set(x - 1, y, 15);
            c.set(x + 1, y, 15);
        }
    }

    /// TAC display.
    fn draw_tac(&self, c: &mut Canvas, art: &CockpitArt, ac: Option<(&Aircraft, &WorldPos)>) {
        self.tac(c, art, ac, 1);
    }

    /// The TAC display at `k` display pixels per classic pixel.
    fn tac(&self, c: &mut Canvas, art: &CockpitArt, ac: Option<(&Aircraft, &WorldPos)>, k: i32) {
        c.clear(0);
        let Some((a, pos)) = ac else { return };
        let (ax, ay) = map_units(pos);
        let (h, _, _) = a.euler();
        let (sh, ch) = h.sin_cos();
        let zoom = self.state.tac_zoom;
        let shift = 7 - zoom;
        let kf = k as f32;
        // Heading-up projection (own aircraft at (38, 42) of the classic display);
        // also returns whether an icon is inside the display.
        let proj = |x: i32, y: i32| -> (i32, i32, bool) {
            let (dx, dy) = if k == 1 {
                (((x - ax) >> shift) as f32, ((ay - y) >> shift) as f32)
            } else {
                ((x - ax) as f32 / (1 << shift) as f32, (ay - y) as f32 / (1 << shift) as f32)
            };
            let sx = ((ch * dx - sh * dy) * kf) as i32 + 38 * k;
            let sy = 42 * k - ((sh * dx + ch * dy) * kf) as i32;
            (sx, sy, (4 * k..=73 * k).contains(&sx) && (3 * k..=56 * k).contains(&sy))
        };
        // Grid every 1024 map units, colour 8.
        let n = if zoom < 2 { (1 << (2 - zoom)) + 1 } else { 1 };
        let (bx, by) = (ax & !0x3FF, ay & !0x3FF);
        for j in (1 - n)..=n {
            let x = bx + (j << 10);
            let (p, q) = (proj(x, by + 0x1400), proj(x, by - 0x1000));
            c.line(p.0, p.1, q.0, q.1, 8);
            let y = by + (j << 10);
            let (p, q) = (proj(bx + 0x1400, y), proj(bx - 0x1000, y));
            c.line(p.0, p.1, q.0, q.1, 8);
        }
        let s = if k == 1 { 1 } else { 2 };
        let icon = |c: &mut Canvas, sp: Sprite, x: i32, y: i32| {
            c.blit_scaled(
                &art.sprites,
                sp.x,
                sp.y,
                sp.w,
                sp.h,
                x - 3 * s - s / 2,
                y - 3 * s - s / 2,
                s,
                Some(0),
                None,
            );
        };
        // Aircraft: a triangle pointing along `rel` (radians clockwise from display up).
        let plane = |c: &mut Canvas, rel: f32, x: i32, y: i32, colour: u8| {
            let centre =
                Vec2::new(x as f32, y as f32) + if s == 1 { Vec2::splat(0.5) } else { Vec2::ZERO };
            let (sr, cr) = rel.sin_cos();
            let (fwd, side) = (Vec2::new(sr, -cr) * s as f32, Vec2::new(cr, sr) * s as f32);
            c.triangle(
                [
                    centre + fwd * 4.0,
                    centre - fwd * 3.0 - side * 2.3,
                    centre - fwd * 3.0 + side * 2.3,
                ],
                colour,
            );
        };
        // Attack drone: a small open delta.
        let drone = |c: &mut Canvas, rel: f32, x: i32, y: i32, colour: u8| {
            let centre =
                Vec2::new(x as f32, y as f32) + if s == 1 { Vec2::splat(0.5) } else { Vec2::ZERO };
            let (sr, cr) = rel.sin_cos();
            let (fwd, side) = (Vec2::new(sr, -cr) * s as f32, Vec2::new(cr, sr) * s as f32);
            let p = [
                centre + fwd * 3.0,
                centre - fwd * 2.0 - side * 2.5,
                centre - fwd * 2.0 + side * 2.5,
            ];
            for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                c.line(a.x as i32, a.y as i32, b.x as i32, b.y as i32, colour);
            }
        };
        // Airbases (runway in a ring).
        if let Some(t) = &self.theater {
            for o in t.world.objects.iter().filter(|o| o.target_flags & 0x100 != 0) {
                let (x, y, vis) = proj(o.x as i32, o.y as i32);
                if vis {
                    tac_icon(c, TacIcon::Airfield, x, y, k > 1);
                }
            }
        }
        // Other aircraft by relative heading and altitude band; missiles as short lines.
        for ct in self.contacts.shown() {
            let mx = (ct.east / 32.0) as i32;
            let my = 0x8000 - (ct.north / 32.0) as i32;
            let (x, y, vis) = proj(mx, my);
            if !vis {
                continue;
            }
            match ct.kind {
                ContactKind::Aircraft => {
                    let rel = ct.heading.wrapping_sub(to_bam(h) as i32 as u16) as f32 / 65536.0
                        * std::f32::consts::TAU;
                    // Friendly green; hostile red level with us, dark red below, yellow above.
                    let dalt = ct.alt - a.altitude;
                    let colour = if ct.friendly {
                        10
                    } else if dalt < -1000.0 {
                        40
                    } else if dalt > 1000.0 {
                        17
                    } else {
                        41
                    };
                    plane(c, rel, x, y, colour);
                }
                ContactKind::Drone => {
                    let rel = ct.heading.wrapping_sub(to_bam(h) as i32 as u16) as f32 / 65536.0
                        * std::f32::consts::TAU;
                    drone(c, rel, x, y, 13);
                }
                ContactKind::Missile => {
                    let rel = (ct.heading as f32 / 65536.0) * std::f32::consts::TAU - h;
                    let len = (zoom + 1) as f32 * kf;
                    c.line(x, y, x + (rel.sin() * len) as i32, y - (rel.cos() * len) as i32, 41);
                }
                ContactKind::GroundRadar => tac_icon(c, TacIcon::Radar, x, y, k > 1),
                ContactKind::Ship => {
                    let colour = if ct.friendly { 9 } else { 41 };
                    c.hline(x - 2 * k, x + 2 * k, y, colour);
                    c.hline(x - k, x + k, y - 1, colour);
                }
                ContactKind::Target => icon(c, sprites::TARGET, x, y),
            }
        }
        // The mission's own targets in light grey squares, as the original TAC shows them.
        let at =
            |(east, north): (f64, f64)| proj((east / 32.0) as i32, 0x8000 - (north / 32.0) as i32);
        let targets = self.mission_targets();
        for &spot in &targets {
            let (x, y, vis) = at(spot);
            if vis {
                tac_square(c, x, y, 0, k, TAC_MISSION_TARGET);
            }
        }
        // What the tracking camera shows, in the green of the TC button; just outside the grey
        // squares, touching them, when it is one of the mission's targets.
        if let Some(focus) = self.camera_focus() {
            let (x, y, vis) = at(focus);
            if vis {
                let same = targets.iter().any(|&spot| {
                    let (sx, sy, _) = at(spot);
                    (sx - x).abs() <= 2 * k && (sy - y).abs() <= 2 * k
                });
                tac_square(c, x, y, if same { square_width(k) } else { 0 }, k, TAC_CAMERA);
            }
        }
        // Own aircraft, blue.
        plane(c, 0.0, 38 * k, 42 * k, 9);
    }

    /// What the right MFD's tracking camera looks at, while its page is up.
    fn camera_focus(&self) -> Option<(f64, f64)> {
        self.cam.focus.filter(|_| self.cam.live && self.state.camera_shown())
    }

    /// Where the mission's own targets are (wu east, north): every objective still to do (each
    /// has a `ContactKind::Target` contact, however many the mission has), and the landing base,
    /// wherever the lock or the camera is.
    fn mission_targets(&self) -> Vec<(f64, f64)> {
        let mut at: Vec<(f64, f64)> = self
            .contacts
            .shown()
            .filter(|k| k.kind == ContactKind::Target)
            .map(|k| (k.east, k.north))
            .collect();
        // The landing base: the airbase within 64 map units of the route's landing point.
        let wps = &self.waypoints;
        let route = if wps.initial.is_empty() { &wps.points } else { &wps.initial };
        if let Some(w) = route.get(wps.land_index()) {
            let airbases = self.theater.iter().flat_map(|t| &t.world.objects);
            let near = airbases
                .filter(|o| o.target_flags & 0x100 != 0)
                .map(|o| (o.x as f64 * 32.0, (0x8000 as f64 - o.y as f64) * 32.0))
                .map(|p| (p, (p.0 - w.east).hypot(p.1 - w.north)))
                .filter(|&(_, d)| d < 64.0 * 32.0)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            at.extend(near.map(|(p, _)| p));
        }
        at
    }

    /// Tracking camera page. With the camera picture live the background stays
    /// see-through (index 0) and the 3D picture shows behind the MFD; otherwise a placeholder
    /// (the level "ahead" view's sky bands and ground).
    fn draw_camera_page(&self, c: &mut Canvas, fonts: &Fonts) {
        self.camera_background(c, 1);
        let text = self.camera_text_colour();
        for (k, line) in self.cam.lines().enumerate() {
            let s = upper(line);
            fonts.text(c, 39 - 2 * s.len() as i32, 2 + 6 * k as i32, &s, text);
        }
        if let Some(r) = self.cam.range_km {
            fonts.text(c, 12, 45, format!("RANGE {r:.1} KM").as_bytes(), text);
        }
        if let Some(b) = self.cam.bearing {
            fonts.text(c, 16, 51, format!("BRG {b}").as_bytes(), text);
        }
        if self.cam.zoom > 0 {
            // Right aligned where "2X" ends.
            let s = cam_zoom_label(Some(self.cam.zoom - 1)).as_bytes();
            fonts.text(c, 67 + fonts.width(b"2X") - fonts.width(s), 53, s, text);
        }
    }

    fn camera_background(&self, c: &mut Canvas, k: i32) {
        const SKY: [(i32, u8); 11] = [
            (3, 138),
            (6, 137),
            (6, 136),
            (3, 135),
            (3, 134),
            (3, 133),
            (1, 132),
            (2, 131),
            (1, 129),
            (1, 128),
            (31, 238),
        ];
        if self.cam.live {
            c.clear(0);
            return;
        }
        let flir = self.state.flir;
        let mut y = 0;
        for (rows, colour) in SKY {
            // FLIR: black and white, dark sky over grey ground (the grey ramp 0xE0..0xEF).
            let colour = if !flir {
                colour
            } else if colour == 238 {
                0xEB
            } else {
                0xEF
            };
            c.fill_rect(0, y, c.w as i32, rows * k, colour);
            y += rows * k;
        }
    }

    /// Black text with FLIR (colour 5: black in every flight palette, 0 is see-through).
    pub(crate) fn camera_text_colour(&self) -> u8 {
        if self.state.flir_on() { 5 } else { crate::hud::HUD_COLOURS.0 }
    }

    /// Clock time shown on the WAY page.
    fn way_time(&self, ac: Option<(&Aircraft, &WorldPos)>) -> f32 {
        self.clock.start_seconds
            + self.clock.elapsed.unwrap_or_else(|| ac.map_or(0.0, |(a, _)| a.time))
    }

    /// Waypoint legs from the aircraft: (km, minutes, ETA seconds) at the current speed (at
    /// least 360 kt), ETA accumulated. The legs run through the waypoints not yet passed; the
    /// passed ones show 0.
    fn legs(&self, t: f32, a: &Aircraft, pos: &WorldPos) -> Vec<(f64, f64, f64)> {
        let (mut e, mut n, _) = bevy_to_wu(pos.0);
        // (At least a jet's cruise, or a ground vehicle's pace.)
        let kmh = if self.state.car {
            (a.knots() * 1.852).max(CAR_KMH) as f64
        } else {
            (a.knots().max(360.0) * 1.852) as f64
        };
        let mut eta = t as f64;
        let mut out = Vec::new();
        for (i, wp) in self.waypoints.points.iter().take(4).enumerate() {
            if self.waypoints.passed.get(i).copied().unwrap_or(false) {
                out.push((0.0, 0.0, t as f64));
                continue;
            }
            let km = ((wp.east - e).hypot(wp.north - n) * WU / 1000.0).round();
            let minutes = (km / kmh * 60.0).round();
            eta += minutes * 60.0 * self.clock.rate as f64;
            out.push((km, minutes, eta));
            (e, n) = (wp.east, wp.north);
        }
        out
    }

    /// The WAY page's fuel bar, as (left, right, colour) spans of the bar (0..1): reserve in
    /// green at the left, then the fuel each waypoint still needs at the current throttle (the
    /// selected one white, the others blue; the farthest at the left), and the fuel already
    /// consumed in black at the right.
    fn fuel_spans(&self, a: &Aircraft, legs: &[(f64, f64, f64)]) -> Vec<(f32, f32, u8)> {
        let fuel_div = self.constants.as_ref().map_or(1000.0, |k| k.fuel_div);
        // Burn every 2 s: set^2 / fuel_div + 2.
        let per_minute = ((a.set_thrust * a.set_thrust / fuel_div).floor() + 2.0) * 30.0;
        // A ground vehicle: its own tank, at a steady drive's burn (half its full power's).
        let car = self.constants.as_ref().and_then(|k| Some((k.ground?, k.fuel)));
        let (per_minute, full) =
            car.map_or((per_minute, FULL_FUEL), |(v, fuel)| (v.fuel_burn * 30.0, fuel.max(1.0)));
        let left = (a.fuel / full).clamp(0.0, 1.0);
        let mut spans = vec![(left, 1.0, 5)];
        let mut x = left;
        for (i, &(_, minutes, _)) in legs.iter().enumerate() {
            if self.waypoints.passed.get(i).copied().unwrap_or(false) || x <= 0.0 {
                continue;
            }
            let l = (x - minutes as f32 * per_minute / full).max(0.0);
            let colour = if i == self.waypoints.current { 15 } else { self.way_colour(i) };
            spans.push((l, x, colour));
            x = l;
        }
        if x > 0.0 {
            spans.push((0.0, x, 47));
        }
        spans
    }

    /// Passed waypoints in black (colour 5, as in the original), the unpassed current waypoint
    /// in white, and the others in alternating cyans.
    fn way_colour(&self, i: usize) -> u8 {
        if self.waypoints.passed.get(i).copied().unwrap_or(false) {
            5
        } else if i == self.waypoints.current {
            15
        } else if i % 2 == 1 {
            3
        } else {
            11
        }
    }

    /// WAY page background: red while the waypoints are being edited (F8). Colour 42 is the
    /// original's dark red (the classic HUD's night bars use it); 41 is its bright red.
    fn way_background(&self) -> u8 {
        if self.waypoints.editing { 42 } else { 1 }
    }

    /// WAY page.
    fn draw_way(&self, c: &mut Canvas, fonts: &Fonts, ac: Option<(&Aircraft, &WorldPos)>) {
        c.clear(self.way_background());
        let t = self.way_time(ac);
        let (hh, mm, ss) = hms(t);
        mfd_text(c, fonts, 2, 0, &format!("TIME  {hh:02}:{mm:02}:{ss:02}"), 15);
        if let Some((a, pos)) = ac {
            let legs = self.legs(t, a, pos);
            for (i, &(km, minutes, eta)) in legs.iter().enumerate() {
                let (eh, em, _) = hms(eta as f32);
                let colour = self.way_colour(i);
                mfd_text(
                    c,
                    fonts,
                    1,
                    1 + 2 * i as i32,
                    &format!("WAYPOINT {}-{} KM", i + 1, km as i64),
                    colour,
                );
                mfd_text(
                    c,
                    fonts,
                    1,
                    2 + 2 * i as i32,
                    &format!("{} MIN. ETA {eh:02}:{em:02}", minutes as i64),
                    colour,
                );
            }
            // Fuel bar (y 54..57).
            for (l, r, colour) in self.fuel_spans(a, &legs) {
                let (x0, x1) = (1 + (l * 75.0).round() as i32, 1 + (r * 75.0).round() as i32);
                c.fill_rect(x0, 54, x1 - x0, 4, colour);
            }
        }
    }

    /// WPN page: backdrop (frame and weapon side views) with counts and names.
    fn draw_wpn(&self, c: &mut Canvas, art: &CockpitArt, fonts: &Fonts) {
        c.clear(0);
        for (i, bay) in self.stores.bays.iter().enumerate().take(4) {
            if let Some(sp) = sprites::ordnance(bay.picture) {
                c.copy_rect(&art.sprites, sp.x, sp.y, sp.w, sp.h, 0, 15 * i as i32);
            }
        }
        c.rect(0, 0, 77, 60, 47);
        for y in [14, 29, 44] {
            c.hline(0, 76, y, 47);
        }
        for (i, bay) in self.stores.bays.iter().enumerate().take(4) {
            let y = 2 + 15 * i as i32;
            fonts.text(c, 3, y + 6, format!("0{}", bay.count).as_bytes(), 47);
            fonts.text(c, 3, y, &upper(&bay.name), 47);
        }
    }

    /// ORD page.
    fn draw_ord(&self, c: &mut Canvas, fonts: &Fonts) {
        c.clear(0);
        // 18 characters of 4 px after the 4 px tick margin.
        let rows = self.orders.rows((c.w - 4) / 4);
        for (row, (colour, line, ticked)) in rows.iter().enumerate().take(c.h / 6) {
            let y = 6 * row as i32;
            // Colour-change byte + text.
            let mut s = vec![ink(*colour)];
            s.extend(upper(line));
            fonts.text(c, 4, y, &s, 15);
            // Achieved objectives: a tick in the margin.
            if *ticked {
                c.line(0, y + 2, 1, y + 3, 15);
                c.line(1, y + 3, 3, y, 15);
            }
        }
    }

    // --- Modern (231x180) pages ---------------------------------------------------------------

    /// The F-15E's TSD's moving map: the map's raster under the HSD's `view` (its own colours;
    /// black where the raster has nothing).
    pub(crate) fn draw_tsd_map(
        &self,
        c: &mut Canvas,
        view: &crate::avionics::HsdView,
        muted: bool,
    ) {
        let r = &self.raster;
        // (The green MPD's: the MAP format's muted terrain, dark under the symbols.)
        let tones = if muted {
            // Water navy, the land dark: dim green through the phosphor.
            self.modern_tones().map(|t| if t == 2 { 2 } else { 8 })
        } else {
            std::array::from_fn(|i| i as u8)
        };
        if !r.buf_valid {
            c.clear(5);
            return;
        }
        let (w, ht, s) = (c.pw(), c.ph(), c.scale as f32);
        let (sin, cos) = view.heading.sin_cos();
        for y in 0..ht {
            for x in 0..w {
                // Display pixel -> world units (east, north) -> map units -> the buffer.
                let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / s - view.origin;
                let (right, ahead) = (q.x as f64 / view.scale, -q.y as f64 / view.scale);
                let east = view.own.x + right * cos + ahead * sin;
                let north = view.own.y - right * sin + ahead * cos;
                let b = r.buf_view.to_screen(east / 32.0, 0x8000 as f64 - north / 32.0);
                let (bx, by) = (b.x.floor() as i32, b.y.floor() as i32);
                c.px[y * w + x] =
                    if bx >= 0 && by >= 0 && (bx as usize) < BUFFER && (by as usize) < BUFFER {
                        tones[r.buffer.px[by as usize * BUFFER + bx as usize] as usize]
                    } else {
                        5
                    };
            }
        }
    }

    /// The modern map; `modern`: the modern avionics' MAP format (muted terrain, no orientation
    /// tag: it is on a bezel button).
    pub(crate) fn draw_map_hires(
        &self,
        c: &mut Canvas,
        art: &CockpitArt,
        fonts: &Fonts,
        ac: Option<(&Aircraft, &WorldPos)>,
        modern: bool,
    ) {
        let r = &self.raster;
        let Some((a, pos)) = ac.filter(|_| r.buf_valid) else {
            c.clear(6);
            return;
        };
        let (px, py) = bevy_to_map(pos);
        let (h, _, _) = a.euler();
        let view = hires_view(
            DVec2::new(px, py),
            h as f64,
            self.state.map_zoom,
            self.state.map_heading_up,
            Vec2::new(c.w as f32, c.h as f32),
        );
        // Resample the north-up buffer (nearest pixel); the modern format mutes the terrain.
        let tones = if modern { self.modern_tones() } else { std::array::from_fn(|i| i as u8) };
        let (w, ht, s) = (c.pw(), c.ph(), c.scale as f32);
        for y in 0..ht {
            for x in 0..w {
                let m = view.to_map(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / s);
                let b = r.buf_view.to_screen(m.x, m.y);
                let (bx, by) = (b.x.floor() as i32, b.y.floor() as i32);
                let v = if bx >= 0 && by >= 0 && (bx as usize) < BUFFER && (by as usize) < BUFFER {
                    r.buffer.px[by as usize * BUFFER + bx as usize]
                } else {
                    6
                };
                c.px[y * w + x] = tones[v as usize];
            }
        }
        let to = |e: f64, n: f64| view.to_screen(e / 32.0, 0x8000 as f64 - n / 32.0);

        // Radar coverage arc of the current sweep.
        if let Some(arc) = &self.contacts.radar_arc {
            let (a0, a1) = arc_range(arc);
            let steps = ((a1 - a0) * arc.radius / view.scale / 8.0).clamp(24.0, 512.0) as i32;
            let mut prev: Option<Vec2> = None;
            for i in 0..=steps {
                let t = (a0 + (a1 - a0) * i as f64 / steps as f64) / 256.0 * std::f64::consts::TAU;
                let p = view.to_screen(arc.x + arc.radius * t.sin(), arc.y - arc.radius * t.cos());
                if let Some(q) = prev {
                    c.line(q.x as i32, q.y as i32, p.x as i32, p.y as i32, arc.colour);
                }
                prev = Some(p);
            }
        }
        // Route: green from waypoint to waypoint, white from the aircraft to the selected one;
        // waypoints ringed, the selected one larger.
        let wps: Vec<Vec2> = self.waypoints.points.iter().map(|w| to(w.east, w.north)).collect();
        let me = view.to_screen(px, py);
        for pair in wps.windows(2) {
            c.line(pair[0].x as i32, pair[0].y as i32, pair[1].x as i32, pair[1].y as i32, 10);
        }
        if let Some(&first) = wps.get(self.waypoints.current) {
            c.line(me.x as i32, me.y as i32, first.x as i32, first.y as i32, 15);
        }
        for (i, p) in wps.iter().enumerate() {
            let current = i == self.waypoints.current;
            c.circle(p.x, p.y, if current { 5.0 } else { 3.0 }, if current { 15 } else { 19 });
        }
        // Airbases.
        if let Some(t) = &self.theater {
            for o in t.world.objects.iter().filter(|o| o.target_flags & 0x100 != 0) {
                let p = view.to_screen(o.x as f64, o.y as f64);
                let sp = sprites::AIRBASE;
                c.blit_scaled(
                    &art.sprites,
                    sp.x,
                    sp.y,
                    sp.w,
                    sp.h,
                    p.x as i32 - 7,
                    p.y as i32 - 7,
                    2,
                    Some(0),
                    None,
                );
            }
        }
        let blink = crate::hud::blink(&self.time);
        for k in self.contacts.shown() {
            let p = to(k.east, k.north);
            let (x, y) = (p.x as i32, p.y as i32);
            match k.kind {
                ContactKind::Aircraft => {
                    c.fill_rect(x - 2, y - 2, 4, 4, if k.friendly { 10 } else { 41 })
                }
                ContactKind::Drone => {
                    c.line(x - 2, y - 2, x + 2, y + 2, 13);
                    c.line(x - 2, y + 2, x + 2, y - 2, 13);
                }
                ContactKind::Missile => c.fill_rect(x - 1, y - 1, 2, 2, 17),
                ContactKind::GroundRadar => {
                    c.fill_rect(x - 2, y - 2, 4, 4, if k.friendly { 10 } else { 0 })
                }
                ContactKind::Ship => {
                    let colour = if k.friendly { 10 } else { 13 };
                    c.fill_rect(x - 4, y, 9, 2, colour);
                    c.fill_rect(x - 2, y - 2, 5, 2, colour);
                }
                ContactKind::Target if blink => c.rect(x - 4, y - 4, 9, 9, 15),
                ContactKind::Target => {}
            }
        }
        // Own aircraft: a triangle along the true heading.
        let d = view.dir(DVec2::new((h as f64).sin(), -(h as f64).cos()));
        let side = Vec2::new(-d.y, d.x);
        let tri = [me + d * 7.0, me - d * 4.0 + side * 5.0, me - d * 4.0 - side * 5.0];
        fill_triangle(c, tri, 15);
        for i in 0..3 {
            let (p, q) = (tri[i], tri[(i + 1) % 3]);
            c.line(p.x as i32, p.y as i32, q.x as i32, q.y as i32, 0);
        }

        // North arrow (heading up), orientation tag, scale bar.
        let w = c.w as i32;
        let ht = c.h as i32;
        if self.state.map_heading_up {
            let n = view.dir(DVec2::new(0.0, -1.0));
            let o = Vec2::new(w as f32 - 16.0, 18.0);
            let (p, q) = (o - n * 8.0, o + n * 8.0);
            c.line(p.x as i32, p.y as i32, q.x as i32, q.y as i32, 15);
            let tip = [
                q,
                q - n * 4.0 + Vec2::new(-n.y, n.x) * 3.0,
                q - n * 4.0 - Vec2::new(-n.y, n.x) * 3.0,
            ];
            fill_triangle(c, tip, 15);
            let l = o - n * 14.0;
            fonts.text_scaled(c, l.x as i32 - 3, l.y as i32 - 5, b"N", 15, 2);
        }
        if !modern {
            text2(c, fonts, 10, 6, if self.state.map_heading_up { "HUP" } else { "NUP" }, 15);
        }
        let px_per_km = 1000.0 / (WU * 32.0 * view.scale);
        let km = [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0]
            .into_iter()
            .rev()
            .find(|k| k * px_per_km <= 60.0)
            .unwrap_or(0.5);
        let len = (km * px_per_km) as i32;
        let (x0, y0) = (10, ht - 6);
        c.hline(x0, x0 + len, y0, 15);
        c.line(x0, y0 - 3, x0, y0, 15);
        c.line(x0 + len, y0 - 3, x0 + len, y0, 15);
        let label = if km < 1.0 { format!("{km} KM") } else { format!("{} KM", km as i32) };
        text2(c, fonts, x0, y0 - 15, &label, 15);
    }

    /// Map colours of the modern MAP format: water dark blue, vegetation dark green, the rest in
    /// greys by brightness (judged in the theater's day palette; the result uses the colours
    /// 0..15, the same at every time of day).
    fn modern_tones(&self) -> [u8; 256] {
        let mut t: [u8; 256] = std::array::from_fn(|i| i as u8);
        let Some(p) = &self.palette else { return t };
        for (i, &[r, g, b]) in p.theater.day.colors.iter().enumerate().take(256) {
            let (r, g, b) = (r as i32, g as i32, b as i32);
            let lum = (r + g + b) / 3;
            t[i] = if b > r + 6 && b > g + 4 {
                2
            } else if g > r + 4 && g > b + 2 {
                4
            } else if lum < 16 {
                8
            } else if lum < 34 {
                14
            } else {
                7
            };
        }
        t[6] = 5;
        t
    }

    fn draw_tac_hires(
        &self,
        c: &mut Canvas,
        art: &CockpitArt,
        fonts: &Fonts,
        ac: Option<(&Aircraft, &WorldPos)>,
    ) {
        self.tac(c, art, ac, K);
        // Grid spacing readout.
        let km = 1024.0 * 32.0 * WU / 1000.0;
        text2(c, fonts, 10, 6, &format!("TAC {}", self.state.tac_zoom), 8);
        text2(c, fonts, 10, c.h as i32 - 16, &format!("GRID {km:.0} KM"), 8);
    }

    pub(crate) fn draw_camera_hires(&self, c: &mut Canvas, fonts: &Fonts) {
        self.camera_background(c, K);
        let text = self.camera_text_colour();
        let w = c.w as i32;
        for (k, line) in self.cam.lines().enumerate() {
            let s = upper(line);
            fonts.text_scaled(c, (w - 2 * fonts.width(&s)) / 2, 4 + 12 * k as i32, &s, text, 2);
        }
        if let Some(r) = self.cam.range_km {
            text2(c, fonts, 6, c.h as i32 - 28, &format!("RANGE {r:.1} KM"), text);
        }
        if let Some(b) = self.cam.bearing {
            text2(c, fonts, 6, c.h as i32 - 14, &format!("BRG {b}"), text);
        }
        if self.cam.zoom > 0 {
            let s = cam_zoom_label(Some(self.cam.zoom - 1));
            text2(c, fonts, w - 6 - 2 * fonts.width(s.as_bytes()), c.h as i32 - 14, s, text);
            if self.state.cam_zoom.is_none() {
                text2(c, fonts, w - 6 - 2 * fonts.width(b"AUTO"), c.h as i32 - 28, "AUTO", text);
            }
        }
    }

    pub(crate) fn draw_way_hires(
        &self,
        c: &mut Canvas,
        fonts: &Fonts,
        ac: Option<(&Aircraft, &WorldPos)>,
    ) {
        c.clear(self.way_background());
        let t = self.way_time(ac);
        let (hh, mm, ss) = hms(t);
        text2(c, fonts, 6, 4, &format!("TIME  {hh:02}:{mm:02}:{ss:02}"), 15);
        text2(c, fonts, 6, 26, "WP    KM   MIN   ETA", 7);
        c.hline(4, c.w as i32 - 5, 38, 7);
        let Some((a, pos)) = ac else { return };
        let legs = self.legs(t, a, pos);
        for (i, &(km, minutes, eta)) in legs.iter().enumerate() {
            let (eh, em, _) = hms(eta as f32);
            let y = 44 + 16 * i as i32;
            if i == self.waypoints.current {
                c.fill_rect(2, y - 3, c.w as i32 - 4, 16, 8);
            }
            text2(
                c,
                fonts,
                6,
                y,
                &format!("{}  {:>5} {:>5}  {eh:02}:{em:02}", i + 1, km as i64, minutes as i64),
                self.way_colour(i),
            );
        }
        // Fuel bar.
        text2(c, fonts, 6, 156, "FUEL", 15);
        let (x0, w) = (46, c.w as i32 - 52);
        for (l, r, colour) in self.fuel_spans(a, &legs) {
            let (a0, a1) = ((l * w as f32).round() as i32, (r * w as f32).round() as i32);
            c.fill_rect(x0 + a0, 155, a1 - a0, 12, colour);
        }
        c.rect(x0 - 1, 154, w + 2, 14, 7);
    }

    pub(crate) fn draw_wpn_hires(&self, c: &mut Canvas, art: &CockpitArt, fonts: &Fonts) {
        c.clear(0);
        let (w, ht) = (c.w as i32, c.h as i32);
        let rows = self.stores.bays.len().clamp(4, 6);
        let row = ht / rows as i32;
        for (i, bay) in self.stores.bays.iter().enumerate().take(rows) {
            let y = row * i as i32;
            if i == self.stores.selected && !self.stores.gun_selected {
                c.fill_rect(1, y + 1, w - 2, row - 1, 8);
            }
            if let Some(sp) = sprites::ordnance(bay.picture) {
                // The side view without the picture's frame lines.
                c.blit_scaled(
                    &art.sprites,
                    sp.x + 1,
                    sp.y + 1,
                    sp.w - 2,
                    sp.h - 2,
                    w - 152,
                    y + (row - 26) / 2,
                    2,
                    Some(0),
                    None,
                );
            }
            text2(c, fonts, 6, y + 6, &bay.name, 47);
            text2(c, fonts, 6, y + 22, &format!("X{}", bay.count), 47);
        }
        c.rect(0, 0, w, ht, 47);
        for i in 1..rows as i32 {
            c.hline(0, w - 1, row * i, 47);
        }
    }

    /// A ground vehicle's weapons page: its turret's gun and the rounds left.
    fn draw_car_weapons(&self, c: &mut Canvas, fonts: &Fonts) {
        c.clear(0);
        let (w, h) = (c.w as i32, c.h as i32);
        text2(c, fonts, 8, 8, "TURRET", 7);
        c.hline(4, w - 5, 22, 7);
        match self.stores.gun_rounds {
            Some(n) => {
                text2(c, fonts, 8, 32, "M2 .50 CAL", 47);
                text2(c, fonts, 8, 50, &format!("ROUNDS {n}"), if n > 0 { 47 } else { 17 });
            }
            None => {
                text2(c, fonts, 8, 32, "NO GUN", 17);
            }
        }
        c.rect(0, 0, w, h, 47);
    }

    /// A ground vehicle's engine page: what its dashboard's gauges read.
    fn draw_car_engine(&self, c: &mut Canvas, fonts: &Fonts, a: Option<&Aircraft>) {
        c.clear(0);
        let (Some(a), Some(k)) = (a, self.constants.as_deref()) else { return };
        let r = crate::cockpit3d::vehicle::Readings::of(a, k, false);
        let kmh = r.mph * 1.609;
        for (i, (label, fraction, value)) in [
            ("SPEED", kmh / 120.0, format!("{kmh:.0} KM/H")),
            ("FUEL", r.fuel, format!("{:.0} %", r.fuel * 100.0)),
            // The dashboard's scales: 100 to 250 F, 0 to 80 psi, 18 to 32 V.
            ("TEMP", r.temp, format!("{:.0} F", 100.0 + 150.0 * r.temp)),
            ("OIL", r.oil, format!("{:.0} PSI", 80.0 * r.oil)),
            ("VOLT", r.volt, format!("{:.1} V", 18.0 + 14.0 * r.volt)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 14 + 32 * i as i32;
            text2(c, fonts, 8, y, label, 15);
            let (x0, w) = (62, 88);
            // The last of the fuel in red.
            let colour = if label == "FUEL" && fraction < 0.15 { 17 } else { 47 };
            c.fill_rect(x0, y, (fraction.clamp(0.0, 1.0) * w as f32) as i32, 10, colour);
            c.rect(x0 - 1, y - 1, w + 2, 12, 7);
            text2(c, fonts, x0 + w + 8, y, &value, 15);
        }
    }

    /// The modern ORD page; the modern avionics draw it with the stroke font at full texel
    /// resolution.
    pub(crate) fn draw_ord_hires(&self, c: &mut Canvas, fonts: &Fonts) {
        c.clear(0);
        let (x0, w) = (8.0, c.w as f32 - 10.0);
        let (glyph, advance, pitch) =
            if self.state.modern { (9.0, 9.0, 13.0) } else { (10.0, 8.0, 13.0) };
        let width = ((w + 2.0) / advance) as usize;
        let rows = self.orders.rows(width);
        for (row, (colour, line, ticked)) in
            rows.iter().enumerate().take(((c.h as f32 - 6.0) / pitch) as usize)
        {
            let y = 6.0 + pitch * row as f32;
            if self.state.modern {
                crate::font::stroke_text(c, x0, y, line, glyph, 1.0, *colour);
            } else {
                let mut s = vec![ink(*colour)];
                s.extend(upper(line));
                fonts.text_scaled(c, x0 as i32, y as i32, &s, 15, 2);
            }
            if *ticked {
                let d = glyph / 10.0;
                c.stroke(Vec2::new(0.5, y + 5.0 * d), Vec2::new(2.5, y + 8.0 * d), 1.2, 15);
                c.stroke(Vec2::new(2.5, y + 8.0 * d), Vec2::new(6.0, y + d), 1.2, 15);
            }
        }
    }
}

/// Fuel load shown as a full bar (lbs).
pub(crate) const FULL_FUEL: f32 = 10000.0;

/// Start/end bearing of a radar arc in BAM high-byte units (end > start).
fn arc_range(arc: &MapArc) -> (f64, f64) {
    arc.arc.map_or((0.0, 256.0), |(a, b)| {
        let (a, b) = (a as f64, b as f64);
        (a, if b < a { b + 256.0 } else { b })
    })
}

#[derive(Clone, Copy)]
enum TacIcon {
    Airfield,
    Radar,
}

/// The TAC's squares round the mission's targets: light grey (palette colour 7).
const TAC_MISSION_TARGET: u8 = 7;
/// Those round what the tracking camera shows: the lit TC button's green.
const TAC_CAMERA: u8 = crate::panel::GREEN.on.0;

/// How thick the squares' lines are on a TAC display drawn at `k` pixels per classic one: as the
/// icons.
fn square_width(k: i32) -> i32 {
    if k == 1 { 1 } else { 2 }
}

/// A square round (x, y) on a TAC display drawn at `k` pixels per classic one: `grow` display
/// pixels beyond the 5 classic ones of the symbols' margin.
fn tac_square(c: &mut Canvas, x: i32, y: i32, grow: i32, k: i32, colour: u8) {
    let (half, t) = (5 * k + grow, square_width(k));
    let (left, top, side) = (x - half, y - half, 2 * half + 1);
    c.fill_rect(left, top, side, t, colour);
    c.fill_rect(left, top + side - t, side, t, colour);
    c.fill_rect(left, top, t, side, colour);
    c.fill_rect(left + side - t, top, t, side, colour);
}

/// Classic TAC icons, 7x7 around the middle pixel: `g` light green, `w` white, `r` red,
/// `p` light red, `.` clear.
const AIRFIELD_PIXELS: [&[u8; 7]; 7] =
    [b"..ggg..", b".g.w.g.", b"g.www.g", b"g..w..g", b"g.www.g", b".g.w.g.", b"..ggg.."];
const RADAR_PIXELS: [&[u8; 7]; 7] =
    [b".p...p.", b"p.rrr.p", b"p..r..p", b".p.r.p.", b"...r...", b"..rrr..", b"......."];

/// A TAC icon centred on (x, y): pixel art on the classic display, drawn at the modern
/// display's resolution otherwise.
fn tac_icon(c: &mut Canvas, icon: TacIcon, x: i32, y: i32, hires: bool) {
    if !hires {
        let rows = match icon {
            TacIcon::Airfield => AIRFIELD_PIXELS,
            TacIcon::Radar => RADAR_PIXELS,
        };
        for (j, row) in rows.iter().enumerate() {
            for (i, &p) in row.iter().enumerate() {
                let colour = match p {
                    b'g' => 10,
                    b'w' => 15,
                    b'r' => 41,
                    b'p' => 13,
                    _ => continue,
                };
                c.set(x - 3 + i as i32, y - 3 + j as i32, colour);
            }
        }
        return;
    }
    // Pixels whose centres are within `r0..r1` of (cx, cy), between angles `a0..a1` (radians
    // counter-clockwise from screen right).
    let ring =
        |c: &mut Canvas, cx: f32, cy: f32, r0: f32, r1: f32, a0: f32, a1: f32, colour: u8| {
            let n = r1.ceil() as i32 + 1;
            for j in -n..=n {
                for i in -n..=n {
                    let (px, py) = (cx.floor() as i32 + i, cy.floor() as i32 + j);
                    let d = Vec2::new(px as f32 + 0.5 - cx, cy - (py as f32 + 0.5));
                    let t = d.y.atan2(d.x);
                    if (r0..=r1).contains(&d.length()) && (a0..=a1).contains(&t) {
                        c.set(px, py, colour);
                    }
                }
            }
        };
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    let pi = std::f32::consts::PI;
    match icon {
        TacIcon::Airfield => {
            // Ring around a runway with threshold bars and a dashed centre line.
            ring(c, fx, fy, 8.6, 10.2, -pi, pi, 10);
            c.fill_rect(x - 2, y - 6, 5, 13, 7);
            c.fill_rect(x - 3, y - 6, 7, 1, 15);
            c.fill_rect(x - 3, y + 6, 7, 1, 15);
            for d in [-3, 1] {
                c.fill_rect(x, y + d, 1, 2, 15);
            }
        }
        TacIcon::Radar => {
            // Dish on a tapered mast, waves rising from the feed.
            ring(c, fx, fy - 1.0, 0.0, 5.8, -pi, 0.0, 41);
            c.fill_rect(x - 6, y - 1, 13, 1, 13);
            c.fill_rect(x, y - 4, 1, 3, 41);
            c.line(x - 1, y + 4, x - 4, y + 9, 41);
            c.line(x + 1, y + 4, x + 4, y + 9, 41);
            c.hline(x - 5, x + 5, y + 9, 41);
            for r in [3.5, 6.5] {
                ring(c, fx, fy - 4.0, r, r + 1.2, 0.5, pi - 0.5, 13);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A real MFD's buttons run clockwise from the top left one onto every slot once.
    #[test]
    fn real_osb_numbering() {
        let edge = |n| osb_edge(real_osb_slot(n).unwrap());
        assert_eq!(edge(1), (OsbEdge::Top, 0));
        assert_eq!(edge(5), (OsbEdge::Top, 4));
        assert_eq!(edge(6), (OsbEdge::Right, 0));
        assert_eq!(edge(10), (OsbEdge::Right, 4));
        assert_eq!(edge(11), (OsbEdge::Bottom, 4));
        assert_eq!(edge(15), (OsbEdge::Bottom, 0));
        assert_eq!(edge(16), (OsbEdge::Left, 4));
        assert_eq!(edge(20), (OsbEdge::Left, 0));
        let mut slots: Vec<u8> = (1..=20).map(|n| real_osb_slot(n).unwrap()).collect();
        slots.sort();
        assert_eq!(slots, (0..OSB_COUNT).collect::<Vec<_>>());
        assert_eq!(real_osb_slot(0), None);
        assert_eq!(real_osb_slot(21), None);
    }

    /// A ground vehicle's one display: every page has its button, lit while it is up, with the
    /// classic and the modern avionics; the page's own buttons work it.
    #[test]
    fn a_vehicles_display_shows_every_page() {
        for modern in [false, true] {
            let mut s = MfdState { car: true, modern, ..default() };
            let mut raster = MapRaster::default();
            let press = |s: &mut MfdState, raster: &mut MapRaster, label: &str| {
                let (_, f, _) = (0..OSB_COUNT)
                    .filter_map(|n| osb(MfdSide::Left, n, s))
                    .find(|o| o.0 == label)
                    .unwrap_or_else(|| panic!("no {label} on {:?}", s.car_page));
                if let OsbFn::Cmd(cmd) = f {
                    apply_with_zoom(s, raster, cmd, 0);
                }
            };
            for (label, page) in [
                ("TAC", CarPage::Tac),
                ("WAY", CarPage::Way),
                ("ORD", CarPage::Ord),
                ("CAM", CarPage::Cam),
                ("NAV", CarPage::Nav),
                ("WPN", CarPage::Wpn),
                ("ENG", CarPage::Eng),
                ("MAP", CarPage::Map),
            ] {
                press(&mut s, &mut raster, label);
                assert_eq!(s.page(), Some(page));
                let lit: Vec<_> = (0..10)
                    .filter_map(|n| osb(MfdSide::Left, n, &s))
                    .filter(|o| o.2)
                    .map(|o| o.0)
                    .collect();
                assert_eq!(lit, [label]);
                assert_eq!(s.camera_shown(), page == CarPage::Cam);
                assert_eq!(s.camera_on(MfdSide::Left), page == CarPage::Cam);
                assert_eq!(s.map_shown(), page == CarPage::Map);
                assert_eq!(way_shown(&s), page == CarPage::Way);
                assert!((0..OSB_COUNT).all(|n| osb(MfdSide::Right, n, &s).is_none()));
            }
            let zoom = s.map_zoom;
            press(&mut s, &mut raster, "ZM+");
            assert_eq!(s.map_zoom, zoom + 1);
            press(&mut s, &mut raster, "NUP");
            assert!(s.map_heading_up);
            // The camera along the vehicle, off what it was slewed to.
            press(&mut s, &mut raster, "CAM");
            s.av.tgp.mode = crate::avionics::TgpMode::Point(bevy::math::DVec3::ZERO);
            press(&mut s, &mut raster, "REAR");
            assert_eq!((s.cam_dir, s.page()), (CamDir::Rear, Some(CarPage::Cam)));
            assert!(s.av.tgp.mode == crate::avionics::TgpMode::Slaved);
            // A waypoint is moved over the map.
            press(&mut s, &mut raster, "WAY");
            s.way_editing = true;
            assert!(s.map_shown() && way_shown(&s));
            // Up in the turret the pages are the avionics' again.
            s.car = false;
            assert_eq!(s.page(), None);
        }
    }

    /// The HARM display comes with HARMs or Sidearms aboard (an AH-64 with Sidearms on its
    /// wingtips), and goes with neither.
    #[test]
    fn sidearms_bring_the_harm_display() {
        use crate::avionics::Format;
        let mut settings = crate::settings::Settings::from_args();
        settings.aircraft = crate::aircraft::AircraftKind::AH64;
        settings.classic_avionics = false;
        let bay =
            |weapon| crate::hud::Bay { weapon, ..crate::hud::Stores::default().bays[0].clone() };
        let mut app = App::new();
        app.add_message::<ActionEvent>()
            .add_message::<MfdCommand>()
            .add_message::<crate::hotas::TgpZoomAxis>()
            .insert_resource(MfdState { modern: true, ..default() })
            .insert_resource(MapRaster::default())
            .insert_resource(settings)
            .insert_resource(TrackCam::default())
            .insert_resource(crate::hud::HudState::default())
            .add_systems(Update, mfd_keys);
        let hellfire = crate::loadout::HELLFIRE as i32;
        for (weapons, harm) in [
            (vec![stealth_sim::SIDEARM_WEAPON, hellfire], true),
            (vec![hellfire], false),
            (vec![stealth_sim::HARM_WEAPON], true),
        ] {
            let bays = weapons.into_iter().map(bay).collect();
            app.insert_resource(crate::hud::Stores { bays, ..default() });
            app.update();
            let av = &app.world().resource::<MfdState>().av;
            assert_eq!(
                av.available().any(|f| f == Format::Harm),
                harm,
                "{:?}",
                av.available().collect::<Vec<_>>()
            );
        }
    }

    /// Every zoom key pair zooms the sensor of interest: the HSD's range or the targeting pod;
    /// without one (classic avionics, HARM) each keeps its own target.
    #[test]
    fn zoom_keys_follow_the_soi() {
        use crate::avionics::Format;
        let mut s = MfdState { modern: true, ..default() };
        s.av.select(MfdSide::Right, Format::Tgp);
        assert_eq!(s.av.soi_format(), Some(Format::Hsd));
        for (a, want) in [
            (Action::CameraZoomIn, MfdCmd::ZoomIn),
            (Action::MapZoomOut, MfdCmd::ZoomOut),
            (Action::Zoom, MfdCmd::ZoomIn),
        ] {
            assert_eq!(soi_zoom(&s, a), Some(want), "{a:?}");
        }
        s.av.soi = Some(Format::Tgp);
        for (a, want) in [
            (Action::MapZoomIn, MfdCmd::CamZoom(1)),
            (Action::CameraZoomOut, MfdCmd::CamZoom(-1)),
            (Action::Unzoom, MfdCmd::CamZoom(-1)),
        ] {
            assert_eq!(soi_zoom(&s, a), Some(want), "{a:?}");
        }
        assert_eq!(soi_zoom(&s, Action::Flir), None);
        s.modern = false;
        assert_eq!(soi_zoom(&s, Action::MapZoomIn), None);
    }

    /// The square stands 5 classic pixels from the middle, clear of the symbol.
    #[test]
    fn tac_square_edges() {
        let mut c = Canvas::new(77, 60);
        tac_square(&mut c, 38, 30, 0, 1, 7);
        for (x, y) in [(33, 25), (43, 25), (33, 35), (43, 35), (38, 25), (33, 30), (43, 30)] {
            assert_eq!(c.get(x, y), 7, "({x}, {y})");
        }
        for (x, y) in [(38, 30), (34, 26), (32, 25), (44, 36)] {
            assert_eq!(c.get(x, y), 0, "({x}, {y})");
        }
        // Three times larger, twice as thick, the same square scaled.
        let mut c = Canvas::new(231, 180);
        tac_square(&mut c, 114, 90, 0, 3, 7);
        assert_eq!((c.get(99, 75), c.get(100, 76), c.get(101, 77)), (7, 7, 0));
        assert_eq!((c.get(114, 75), c.get(129, 105), c.get(114, 90)), (7, 7, 0));
    }

    /// The mission target is said under the name, whatever lines the name has, and then
    /// whether it is destroyed.
    #[test]
    fn camera_lines() {
        let mut cam = TrackCam { name: ["ANDIMESHK".into(), "ARMY HQ".into()], ..default() };
        assert!(cam.lines().eq(["ANDIMESHK", "ARMY HQ"]));
        cam.mission_target = Some(MissionTarget::Primary);
        assert!(cam.lines().eq(["ANDIMESHK", "ARMY HQ", "PRIMARY TARGET"]));
        cam.name[1].clear();
        cam.mission_target = Some(MissionTarget::Secondary);
        assert!(cam.lines().eq(["ANDIMESHK", "SECONDARY TARGET"]));
        cam.destroyed = true;
        assert!(cam.lines().eq(["ANDIMESHK", "SECONDARY TARGET", "DESTROYED"]));
    }

    /// Squares nested by their width touch: no pixel row between the grey and the green.
    #[test]
    fn nested_squares_touch() {
        for k in [1, 3] {
            let (mx, my) = (38 * k, 30 * k);
            let mut c = Canvas::new(77 * k as usize, 60 * k as usize);
            tac_square(&mut c, mx, my, 0, k, 7);
            tac_square(&mut c, mx, my, square_width(k), k, 10);
            // Down the middle of the top edge: the green rows then the grey ones.
            let t = square_width(k);
            let column: Vec<u8> = (my - 5 * k - t..my - 5 * k + t).map(|y| c.get(mx, y)).collect();
            assert!(column.iter().all(|&p| p == 7 || p == 10), "{column:?}");
            assert_eq!((column[0], column[column.len() - 1]), (10, 7));
        }
    }

    #[test]
    fn orders_wrap() {
        assert_eq!(wrap("Destroy launch site", 18), ["Destroy launch", "site"]);
        assert_eq!(wrap("Return to", 18), ["Return to"]);
        assert_eq!(wrap("ABCDEFGHIJ", 4), ["ABCD", "EFGH", "IJ"]);
        assert_eq!(wrap("", 18), [""]);
        let mut o = MissionOrders::default();
        o.set(vec![(17, "Strike the SS missile at".into()), (41, "Shoot down".into())]);
        o.done = [true, true];
        let rows = o.rows(18);
        let ticks: Vec<bool> = rows.iter().map(|r| r.2).collect();
        assert_eq!(ticks, [true, false, true]);
    }

    #[test]
    fn way_page_edit_buttons() {
        let labels = |s: &MfdState| -> Vec<Option<&str>> {
            [10, 11, 12, 13, 14, 15, 16, 19]
                .map(|i| osb(MfdSide::Right, i, s).map(|o| o.0))
                .to_vec()
        };
        let mut way = MfdState { right: RightMfd::Way, ..default() };
        // The page up: the next / previous waypoint and the edit mode buttons.
        assert_eq!(
            labels(&way),
            [None, None, None, None, None, Some("WP+"), Some("WP-"), Some("MOV")]
        );
        // In edit mode (F8): the slew and reset buttons too, and MOV is lit.
        way.way_editing = true;
        assert_eq!(
            labels(&way),
            [
                Some("UP"),
                Some("DN"),
                Some("LFT"),
                Some("RGT"),
                Some("RST"),
                Some("WP+"),
                Some("WP-"),
                Some("MOV")
            ]
        );
        assert!(osb(MfdSide::Right, 19, &way).is_some_and(|o| o.2));
        // The bottom row has no waypoint buttons: they are on the sides.
        assert!((5..10).all(|i| osb(MfdSide::Right, i, &way).is_none()));
        // Only on the WAY page.
        assert!(labels(&MfdState::default()).iter().all(Option::is_none));
        assert_eq!(osb(MfdSide::Right, 17, &way).map(|o| o.0), None);
        // The same with the modern MAP in WAY mode.
        let mut s = MfdState { modern: true, way_editing: true, ..default() };
        s.av.select(MfdSide::Right, crate::avionics::Format::Map);
        assert!(labels(&s).iter().all(Option::is_none));
        apply(&mut s, &mut MapRaster::default(), MfdCmd::MapWay);
        assert_eq!(labels(&s), labels(&way));
        assert!((0..3).all(|i| osb(MfdSide::Right, i, &s).is_none()));
    }

    #[test]
    fn waypoint_moves_over_the_map() {
        let mut wps =
            Waypoints::planned(vec![crate::hud::Waypoint { east: 1e5, north: 1e5 }], vec![]);
        let mut s = MfdState { map_zoom: 5, ..default() };
        // North up: up is north, right is east, whatever the heading.
        move_waypoint(&mut wps, &s, 1.0, Vec2::new(1.0, 1.0), 5.0);
        let step = 5.0 * hires_scale(5) * 32.0;
        assert!((wps.points[0].east - (1e5 + step)).abs() < 1e-6);
        assert!((wps.points[0].north - (1e5 + step)).abs() < 1e-6);
        // Heading up with the aircraft heading east: up is east.
        s.map_heading_up = true;
        let before = wps.points[0];
        move_waypoint(&mut wps, &s, std::f64::consts::FRAC_PI_2, Vec2::new(0.0, 1.0), 5.0);
        assert!((wps.points[0].east - before.east - step).abs() < 1e-6);
        assert!((wps.points[0].north - before.north).abs() < 1e-6);
    }

    #[test]
    fn map_view_round_trip() {
        let v = MapView {
            centre: DVec2::new(1000.0, 2000.0),
            scale: 2.5,
            rot: 0.7,
            size: Vec2::new(231.0, 180.0),
        };
        for p in [Vec2::ZERO, Vec2::new(30.0, 170.0), Vec2::new(231.0, 2.0)] {
            let m = v.to_map(p);
            assert!(v.to_screen(m.x, m.y).distance(p) < 1e-3);
        }
    }

    #[test]
    fn map_view_orientation() {
        let size = Vec2::new(231.0, 180.0);
        let p = DVec2::new(10000.0, 10000.0);
        // North up: north (map y decreasing) is up on the screen.
        let v = hires_view(p, 1.0, 6, false, size);
        let me = v.to_screen(p.x, p.y);
        assert!(v.to_screen(p.x, p.y - 100.0).y < me.y);
        // Heading up (heading east): a point ahead is straight above the aircraft.
        let v = hires_view(p, std::f64::consts::FRAC_PI_2, 6, true, size);
        let me = v.to_screen(p.x, p.y);
        let ahead = v.to_screen(p.x + 100.0, p.y);
        assert!(ahead.y < me.y && (ahead.x - me.x).abs() < 1e-3);
        assert!((me.y - 0.7 * size.y).abs() < 1.0);
    }
}
