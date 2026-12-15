//! The Eurofighter Typhoon's cockpit (`PanelStyle::Typhoon`): the free model's cockpit in flat
//! paints (`tools/models/typhoon_source.py --cockpit`), the game's faces on the keys and
//! displays its picture had, where the survey of that picture puts them (`SURVEY`): each face
//! stands on the model in its own frame (`tools/models/build_cockpit_typhoon.py`), so the
//! millimetres here (x right, y down from the eye's level, the keypad's moved clear of the left
//! MHDD) only give the faces their sizes and keep them apart.
//! - The three MHDDs: left, centre (the third display) and right, each with its seventeen keys
//!   (`typhoon::keys`): the pages' button legends are on the keys, not on the screens.
//! - Under the HUD: its control panel's five keys, the up-front display (the data entry
//!   display's canvas) with its three keys either side, the engine and fuel panel under it
//!   (`aux`).
//! - Left of them on the glare shield: the autopilot's keys, the radar warning receiver's and
//!   the countermeasures' grid (the goggles' NVG at the end of the row over it) and the rest;
//!   right of them the standby attitude display.
//!   Right of that the master modes' keys (A/A, A/G) and the helmet's and the flaps'.
//! - The keypad on the left side panel, the radios' display over it, the altimeter setting's
//!   and the countermeasures' small displays beside that; the master caution light on the
//!   glare shield right of the HUD, by the standby display.
//! - On the panel right of the right MHDD the TACAN channel's display, the data link's nets'
//!   (MIDS NET) and the identification's three tall columns (NIS, IFF, XPDR); the dedicated
//!   warning panel on the right console.

use super::layout::{Effect, Elem, MfdUnit, PanelLayout, PanelStyle, Placed, PxRect, rect};
use crate::input::Action;
use crate::mfd::MfdSide;
use crate::panel::LampId;
use crate::typhoon::keys::{Key, MHDD_KEYS};

/// The keys' and displays' rectangles (mm: x right, y down from the eye's level, width,
/// height), printed by `tools/models/typhoon_source.py --cockpit` from its survey (the
/// identification panel's three columns all the middle one's height, as the cockpit has them).
const SURVEY: &[(&str, f32, f32, f32, f32)] = &[
    ("aa", 202.9, 217.6, 17.8, 17.3),
    ("ag", 229.0, 216.9, 17.3, 18.5),
    ("aids", -204.4, 205.5, 15.8, 8.7),
    ("alt", -224.5, 183.9, 14.8, 7.8),
    ("apat", -278.6, 211.3, 11.7, 15.2),
    ("app", -139.7, 170.3, 16.8, 8.1),
    ("as", -312.3, 233.2, 16.1, 8.7),
    ("atk", -161.2, 170.4, 16.7, 8.0),
    ("baro", -423.0, 251.1, 15.7, 9.3),
    ("clm", -183.0, 170.6, 16.7, 8.0),
    ("cmc", -439.3, 265.2, 14.2, 15.7),
    ("das", -226.0, 232.2, 16.2, 9.1),
    ("dtr", -205.0, 174.7, 14.8, 7.8),
    ("dwp", 307.5, 531.3, 95.6, 95.9),
    ("flap", 228.7, 196.6, 17.3, 17.3),
    ("hdg", -263.2, 202.9, 14.8, 7.8),
    ("hmd", 202.6, 197.1, 17.8, 17.3),
    ("hud_0", -55.2, 89.8, 14.2, 13.5),
    ("hud_1", -31.2, 89.8, 14.2, 13.5),
    ("hud_2", -7.1, 89.8, 14.2, 13.5),
    ("hud_3", 17.0, 89.8, 14.2, 13.5),
    ("hud_4", 41.0, 89.8, 14.2, 13.5),
    ("int", -226.4, 219.1, 16.2, 8.0),
    ("mc", 112.9, 145.8, 11.4, 9.9),
    ("mhdd_c_0", -101.0, 339.3, 16.8, 16.8),
    ("mhdd_c_1", -101.1, 366.5, 16.8, 16.8),
    ("mhdd_c_10", 86.4, 449.1, 17.0, 16.9),
    ("mhdd_c_11", 86.7, 476.4, 17.0, 16.9),
    ("mhdd_c_12", -63.6, 498.7, 17.0, 17.0),
    ("mhdd_c_13", -35.1, 498.9, 17.0, 17.0),
    ("mhdd_c_14", -6.6, 499.0, 17.0, 17.0),
    ("mhdd_c_15", 21.9, 499.2, 17.0, 17.0),
    ("mhdd_c_16", 50.4, 499.4, 17.0, 17.0),
    ("mhdd_c_2", -101.2, 393.6, 16.8, 16.8),
    ("mhdd_c_3", -101.3, 420.8, 16.8, 16.8),
    ("mhdd_c_4", -101.3, 447.9, 16.9, 16.8),
    ("mhdd_c_5", -101.0, 475.2, 17.0, 16.9),
    ("mhdd_c_6", 85.2, 339.8, 17.0, 16.9),
    ("mhdd_c_7", 85.5, 367.1, 17.0, 16.9),
    ("mhdd_c_8", 85.8, 394.4, 17.0, 16.9),
    ("mhdd_c_9", 86.1, 421.8, 17.0, 16.9),
    ("mhdd_l_0", -320.4, 277.7, 16.5, 16.6),
    ("mhdd_l_1", -320.6, 305.0, 16.5, 16.6),
    ("mhdd_l_10", -134.8, 387.7, 16.8, 16.8),
    ("mhdd_l_11", -134.8, 415.2, 16.8, 16.8),
    ("mhdd_l_12", -284.9, 437.0, 16.5, 16.6),
    ("mhdd_l_13", -256.6, 436.9, 16.5, 16.7),
    ("mhdd_l_14", -228.3, 437.2, 16.6, 16.8),
    ("mhdd_l_15", -200.0, 437.6, 16.6, 16.8),
    ("mhdd_l_16", -171.6, 437.9, 16.6, 16.8),
    ("mhdd_l_2", -320.8, 332.3, 16.5, 16.6),
    ("mhdd_l_3", -321.0, 359.5, 16.6, 16.6),
    ("mhdd_l_4", -321.2, 386.8, 16.7, 16.6),
    ("mhdd_l_5", -321.5, 414.0, 16.7, 16.6),
    ("mhdd_l_6", -134.4, 277.9, 16.6, 16.7),
    ("mhdd_l_7", -134.5, 305.4, 16.7, 16.8),
    ("mhdd_l_8", -134.6, 332.8, 16.7, 16.8),
    ("mhdd_l_9", -134.7, 360.3, 16.8, 16.8),
    ("mhdd_r_0", 119.8, 277.2, 16.7, 16.9),
    ("mhdd_r_1", 120.2, 304.6, 16.7, 16.9),
    ("mhdd_r_10", 306.4, 386.6, 16.6, 16.9),
    ("mhdd_r_11", 306.5, 413.9, 16.6, 16.9),
    ("mhdd_r_12", 158.4, 438.1, 16.6, 16.9),
    ("mhdd_r_13", 186.4, 438.0, 16.6, 16.9),
    ("mhdd_r_14", 214.4, 438.0, 16.6, 16.9),
    ("mhdd_r_15", 242.3, 437.9, 16.8, 16.9),
    ("mhdd_r_16", 270.7, 438.0, 16.8, 16.8),
    ("mhdd_r_2", 120.5, 331.9, 16.8, 16.9),
    ("mhdd_r_3", 120.8, 359.2, 16.9, 16.9),
    ("mhdd_r_4", 121.0, 386.6, 17.0, 16.9),
    ("mhdd_r_5", 121.3, 413.9, 17.0, 16.9),
    ("mhdd_r_6", 306.0, 277.3, 16.8, 16.8),
    ("mhdd_r_7", 306.1, 304.6, 16.8, 16.9),
    ("mhdd_r_8", 306.2, 331.9, 16.8, 16.9),
    ("mhdd_r_9", 306.4, 359.3, 16.7, 16.9),
    ("mids", -204.5, 192.2, 15.8, 8.7),
    ("misc", -204.3, 231.9, 15.7, 9.0),
    ("nav", -226.4, 205.8, 16.2, 8.5),
    ("nis", -247.7, 219.2, 16.0, 8.0),
    ("nvg", -117.7, 169.9, 16.4, 8.1),
    ("pad_0", -459.3, 332.4, 10.7, 9.9),
    ("pad_1", -458.0, 346.9, 10.7, 9.9),
    ("pad_10", -427.6, 334.3, 10.7, 9.8),
    ("pad_11", -426.3, 348.7, 10.7, 9.8),
    ("pad_12", -425.0, 363.1, 10.7, 9.8),
    ("pad_13", -423.7, 377.5, 10.7, 9.9),
    ("pad_14", -422.4, 392.0, 10.7, 9.9),
    ("pad_15", -411.9, 335.1, 10.7, 9.8),
    ("pad_16", -410.5, 349.6, 10.7, 9.8),
    ("pad_17", -409.2, 364.0, 10.7, 9.8),
    ("pad_18", -407.8, 378.5, 10.7, 9.8),
    ("pad_19", -406.5, 392.9, 10.7, 9.8),
    ("pad_2", -456.7, 361.4, 10.7, 9.9),
    ("pad_3", -455.3, 375.9, 10.7, 9.9),
    ("pad_4", -454.0, 390.4, 10.7, 9.9),
    ("pad_5", -443.5, 333.3, 10.7, 9.8),
    ("pad_6", -442.2, 347.7, 10.7, 9.9),
    ("pad_7", -440.8, 362.2, 10.7, 9.9),
    ("pad_8", -439.5, 376.7, 10.7, 9.9),
    ("pad_9", -438.2, 391.2, 10.7, 9.9),
    ("rad1", -268.9, 232.8, 15.6, 8.8),
    ("rad2", -247.0, 232.5, 15.9, 9.1),
    ("radio", -451.9, 296.8, 40.5, 34.2),
    ("rwr_0", -182.9, 183.8, 16.7, 13.8),
    ("rwr_1", -161.3, 183.7, 16.7, 13.8),
    ("rwr_10", -139.5, 224.5, 16.7, 13.8),
    ("rwr_11", -117.9, 224.4, 16.7, 13.8),
    ("rwr_2", -139.7, 183.5, 16.7, 13.8),
    ("rwr_3", -117.9, 183.2, 16.7, 13.8),
    ("rwr_4", -182.8, 204.3, 16.7, 13.8),
    ("rwr_5", -161.2, 204.1, 16.7, 13.8),
    ("rwr_6", -139.6, 204.0, 16.7, 13.8),
    ("rwr_7", -118.0, 203.9, 16.8, 13.8),
    ("rwr_8", -182.7, 224.8, 16.7, 13.8),
    ("rwr_9", -161.1, 224.6, 16.7, 13.8),
    ("screen_adi", 119.4, 179.3, 59.2, 55.0),
    ("screen_aux", -51.8, 199.6, 103.3, 76.5),
    ("screen_ded", -41.2, 122.1, 80.9, 58.0),
    ("screen_left", -296.4, 279.6, 154.4, 154.7),
    ("screen_right", 144.6, 279.7, 155.7, 154.3),
    ("screen_third", -74.4, 343.1, 151.2, 149.0),
    ("tac_disp", 326.2, 264.8, 21.9, 8.1),
    ("tac_s1", 325.9, 318.0, 14.9, 60.2),
    ("tac_s2", 344.3, 318.0, 14.9, 60.2),
    ("tac_s3", 363.6, 318.0, 14.9, 60.2),
    ("tac_win", 325.5, 282.8, 16.8, 21.7),
    ("trk", -244.1, 193.7, 14.8, 7.8),
    ("ufd_0", 57.3, 124.6, 14.7, 9.8),
    ("ufd_1", 57.4, 142.8, 14.7, 9.8),
    ("ufd_2", 57.6, 161.1, 14.6, 9.7),
    ("ufd_3", -71.0, 124.6, 16.5, 9.8),
    ("ufd_4", -71.1, 142.8, 16.5, 9.8),
    ("ufd_5", -71.3, 161.1, 16.5, 9.8),
    ("xmit", -290.4, 233.0, 15.7, 8.7),
    ("xpdr", -204.3, 219.0, 15.8, 8.0),
];

fn surveyed(name: &str) -> PxRect {
    let &(_, x, y, w, h) =
        SURVEY.iter().find(|s| s.0 == name).unwrap_or_else(|| panic!("{name} not surveyed"));
    rect(x, y, w, h)
}

impl PanelLayout {
    pub fn typhoon() -> Self {
        let mut keys: Vec<Key> = Vec::new();
        for side in [MfdSide::Left, MfdSide::Third, MfdSide::Right] {
            keys.extend((0..MHDD_KEYS).map(|k| Key::Mhdd(side, k)));
        }
        keys.extend(Key::panel());
        // (A panel key's cap is its action's: MISC the flight menu's. A display has none.)
        let mut items: Vec<Placed> = keys
            .into_iter()
            .map(|k| Placed {
                elem: Elem::Typhoon(k),
                rect: surveyed(&k.survey()),
                cap: match k {
                    Key::Mhdd(..) => Some(Effect::Typhoon(k)),
                    k => k.action().map(Effect::Action),
                },
                round: false,
            })
            .collect();
        // The master caution light on the glare shield by the standby display.
        items.push(Placed {
            elem: Elem::Lamp(LampId::Mw, Some("MASTER\nCAUTION")),
            rect: surveyed("mc"),
            cap: Some(Effect::Action(Action::MasterCaution)),
            round: false,
        });
        let screen = |side, name| MfdUnit { side, screen: surveyed(name), osbs: false };
        Self {
            style: PanelStyle::Typhoon,
            items,
            adi: surveyed("screen_adi"),
            mfds: vec![
                screen(MfdSide::Left, "screen_left"),
                screen(MfdSide::Right, "screen_right"),
                screen(MfdSide::Third, "screen_third"),
            ],
            rwr: None,
            hsi: None,
            tfr: None,
            ded: Some(surveyed("screen_ded")),
            lmpd: None,
            rmpd: None,
            a6: None,
            f14: None,
            pcd: None,
            aux: Some(surveyed("screen_aux")),
        }
    }
}
