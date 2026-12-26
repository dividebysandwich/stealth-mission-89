//! What can be said: the radio menu's calls, each as its line on the menu, alone or after who
//! is called ("Two, cover me"), and the cockpit's commands ("Gear"), and whether what was heard
//! is one of them.

use stealth_i18n::{Language, tr_in};

use crate::crew_orders::{CrewCall, Role};
use crate::input::Action;
use crate::radio_menu::Station;

/// The cockpit's commands that can be said, as their keys pressed: by group, the heading's
/// message, then each action and its phrases' message (a phrase per line). Left to the keys:
/// what is held (stick, rudder, trim, cursor) and what a misheard word mustn't do (eject,
/// jettison everything, cut an engine off, quit).
#[rustfmt::skip]
pub const COMMANDS: &[(&str, &[(Action, &str)])] = &[
    ("vc-group-engines", &[
        (Action::ThrottleUp, "vc-throttle-up"),
        (Action::ThrottleDown, "vc-throttle-down"),
        (Action::ThrottleMax, "vc-throttle-max"),
        (Action::ThrottleIdle, "vc-throttle-idle"),
        (Action::AutoStart, "vc-auto-start"),
    ]),
    ("vc-group-configuration", &[
        (Action::Gear, "vc-gear"),
        (Action::Flaps, "vc-flaps"),
        (Action::Brakes, "vc-brakes"),
        (Action::Autopilot, "vc-autopilot"),
        (Action::Hover, "vc-hover"),
        (Action::BayDoors, "vc-bay-doors"),
        (Action::NozzleDown, "vc-nozzle-down"),
        (Action::NozzleAft, "vc-nozzle-aft"),
        (Action::NozzleHover, "vc-nozzle-hover"),
        (Action::NozzleFullAft, "vc-nozzle-full-aft"),
        (Action::WingSweepAft, "vc-wing-sweep-aft"),
        (Action::WingSweepForward, "vc-wing-sweep-forward"),
        (Action::WingSweepAuto, "vc-wing-sweep-auto"),
        (Action::TrimReset, "vc-trim-reset"),
        (Action::MasterCaution, "vc-master-caution"),
    ]),
    ("vc-group-weapons", &[
        (Action::SelectWeapon, "vc-select-weapon"),
        (Action::FireWeapon, "vc-fire-weapon"),
        (Action::JettisonSelect, "vc-jettison-select"),
        (Action::Iff, "vc-iff"),
        (Action::Flare, "vc-flare"),
        (Action::Chaff, "vc-chaff"),
        (Action::IrJammer, "vc-ir-jammer"),
        (Action::Ecm, "vc-ecm"),
        (Action::Decoy, "vc-decoy"),
        (Action::CmdsDispense, "vc-cmds-dispense"),
    ]),
    ("vc-group-sensors", &[
        (Action::DesignateTarget, "vc-designate-target"),
        (Action::SelectTarget, "vc-select-target"),
        (Action::NearestTarget, "vc-nearest-target"),
        (Action::ClearTarget, "vc-clear-target"),
        (Action::LockCursor, "vc-lock-cursor"),
        (Action::SwapSoi, "vc-swap-soi"),
        (Action::PodToHelmet, "vc-pod-to-helmet"),
        (Action::CameraZoomIn, "vc-camera-zoom-in"),
        (Action::CameraZoomOut, "vc-camera-zoom-out"),
        (Action::RwrPriority, "vc-rwr-priority"),
        (Action::RwrSeparate, "vc-rwr-separate"),
    ]),
    ("vc-group-navigation", &[
        (Action::SelectWaypoint, "vc-select-waypoint"),
        (Action::ChangeWaypoint, "vc-change-waypoint"),
        (Action::ResetWaypoint, "vc-reset-waypoint"),
        (Action::LastWaypoint, "vc-last-waypoint"),
        (Action::NextWaypoint, "vc-next-waypoint"),
        (Action::Ils, "vc-ils"),
        (Action::MissionOrders, "vc-mission-orders"),
        (Action::AcceptTasking, "vc-accept-tasking"),
        (Action::Resupply, "vc-resupply"),
    ]),
    ("vc-group-displays", &[
        (Action::HudMode, "vc-hud-mode"),
        (Action::HudNav, "vc-hud-nav"),
        (Action::HudAir, "vc-hud-air"),
        (Action::HudGnd, "vc-hud-gnd"),
        (Action::BombMode, "vc-bomb-mode"),
        (Action::HudDeclutter, "vc-hud-declutter"),
        (Action::Maps, "vc-maps"),
        (Action::MapZoomIn, "vc-map-zoom-in"),
        (Action::MapZoomOut, "vc-map-zoom-out"),
        (Action::MapOrientation, "vc-map-orientation"),
        (Action::Nvg, "vc-nvg"),
        (Action::HmdMode, "vc-hmd-mode"),
        (Action::HudColour, "vc-hud-colour"),
        (Action::Ordnance, "vc-ordnance"),
        (Action::Flir, "vc-flir"),
        (Action::Kneeboard, "vc-kneeboard"),
    ]),
    ("vc-group-views", &[
        (Action::CamAhead, "vc-cam-ahead"),
        (Action::CamRear, "vc-cam-rear"),
        (Action::CamRight, "vc-cam-right"),
        (Action::CamLeft, "vc-cam-left"),
        (Action::ViewCockpit, "vc-view-cockpit"),
        (Action::LookAhead, "vc-look-ahead"),
        (Action::LookRear, "vc-look-rear"),
        (Action::LookLeft, "vc-look-left"),
        (Action::LookRight, "vc-look-right"),
        (Action::ViewSlot, "vc-view-slot"),
        (Action::ViewChase, "vc-view-chase"),
        (Action::ViewSide, "vc-view-side"),
        (Action::ViewMissile, "vc-view-missile"),
        (Action::ViewTactical, "vc-view-tactical"),
        (Action::ViewInverseTactical, "vc-view-inverse-tactical"),
        (Action::ViewFree, "vc-view-free"),
        (Action::ViewObserve, "vc-view-observe"),
        (Action::ViewPadlock, "vc-view-padlock"),
        (Action::ViewFlyBy, "vc-view-fly-by"),
        (Action::Zoom, "vc-zoom"),
        (Action::Unzoom, "vc-unzoom"),
        (Action::WideAngle, "vc-wide-angle"),
    ]),
    ("vc-group-misc", &[
        (Action::TimeAccel, "vc-time-accel"),
        (Action::TimeNormal, "vc-time-normal"),
        (Action::Menu, "vc-menu"),
        (Action::Detail, "vc-detail"),
        (Action::Volume, "vc-volume"),
        (Action::Training, "vc-training"),
        (Action::StickSensitivity, "vc-stick-sensitivity"),
        (Action::HideControls, "vc-hide-controls"),
        (Action::RecordGif, "vc-record-gif"),
    ]),
];

/// A radio call or a cockpit command that can be spoken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Call `k` of a station (the wingman, the AWACS, the ATC, the ground crew).
    Call(Station, usize),
    /// An order to the crewman in the other seat.
    Crew(CrewCall),
    /// A key of the cockpit's, said instead of pressed, and its phrases' message.
    Command(Action, &'static str),
}

impl Order {
    /// Every order: the radio menu's, then the cockpit's commands (a phrase that is both goes
    /// to the radio when somebody there can take it).
    pub fn all() -> impl Iterator<Item = Order> {
        Station::ALL
            .into_iter()
            .flat_map(|st| (0..st.calls()).map(move |k| Order::Call(st, k)))
            .chain(CrewCall::ALL.into_iter().map(Order::Crew))
            .chain(
                COMMANDS.iter().flat_map(|g| g.1).map(|&(action, id)| Order::Command(action, id)),
            )
    }

    /// Its message: a line of the menu, or a command's phrases.
    pub fn id(self) -> &'static str {
        match self {
            Order::Call(st, k) => st.call_id(k),
            Order::Crew(c) => c.id(),
            Order::Command(_, id) => id,
        }
    }

    /// The ways to say it in `lang`, the first the usual one.
    pub fn lines(self, lang: Language) -> impl Iterator<Item = String> {
        tr_in(lang, self.id()).lines().map(spoken)
    }

    /// Only said under the key: a word overheard mustn't pause the flight or launch a weapon.
    pub fn key_only(self) -> bool {
        matches!(self, Order::Command(Action::Menu | Action::FireWeapon, _))
    }

    /// Whether it is taken, its phrase (of `letters`) accepted and `alike` the words heard
    /// (`similarity`).
    /// The commands are short, and much that is no order sounds nearly like one: overheard,
    /// their words must be there, and a weapon's always ("Please" is no "Release").
    fn taken(self, letters: usize, alike: f32, by_key: bool) -> bool {
        match self {
            Order::Command(Action::FireWeapon, _) => {
                by_key && alike >= if letters < LONG { SURE } else { SIMILAR }
            }
            Order::Command(..) if !by_key => !self.key_only() && alike >= SIMILAR,
            _ => true,
        }
    }

    /// The messages that name who it is said to, before the order.
    fn called(self, role: Option<Role>) -> Vec<&'static str> {
        match self {
            Order::Call(Station::Wingman, _) => {
                vec!["radio-wing-callsign", "radio-station-wingman"]
            }
            Order::Call(Station::Awacs, _) => vec!["radio-station-awacs"],
            Order::Call(Station::Atc, _) => vec!["radio-station-atc", "voice-call-tower"],
            Order::Call(Station::Ground, _) => vec!["radio-station-ground"],
            Order::Call(Station::Crew, _) | Order::Command(..) => Vec::new(),
            Order::Crew(_) => {
                std::iter::once("radio-station-crew").chain(role.map(Role::name_id)).collect()
            }
        }
    }
}

/// The phrases to listen for, and the orders each may be (two stations may share a word in
/// some language: the first that answers gets it).
#[derive(Debug, Default)]
pub struct Phrases {
    pub text: Vec<String>,
    pub orders: Vec<Vec<Order>>,
}

impl Phrases {
    /// Every order's phrases in `lang`; `role`: the crewman there is to talk to.
    pub fn new(lang: Language, role: Option<Role>) -> Self {
        let mut out = Self::default();
        for order in Order::all() {
            for line in order.lines(lang) {
                out.add(line.clone(), order);
                for id in order.called(role) {
                    let who = spoken(tr_in(lang, id));
                    out.add(format!("{who}, {}", continued(&line)), order);
                }
            }
        }
        out
    }

    /// The orders `heard` is taken for, phrase `k` the most probable one (see `accept`);
    /// `by_key`: said under the key, not overheard.
    pub fn taken(
        &self,
        k: usize,
        heard: &str,
        gap: f32,
        no_speech: f32,
        by_key: bool,
    ) -> Vec<Order> {
        let (Some(text), Some(orders)) = (self.text.get(k), self.orders.get(k)) else {
            return Vec::new();
        };
        if !accept(heard, text, gap, no_speech) {
            return Vec::new();
        }
        let phrase = plain(text);
        let alike = similarity(&plain(heard), &phrase);
        orders.iter().copied().filter(|o| o.taken(phrase.len(), alike, by_key)).collect()
    }

    fn add(&mut self, text: String, order: Order) {
        match self.text.iter().position(|t| *t == text) {
            Some(k) if !self.orders[k].contains(&order) => self.orders[k].push(order),
            Some(_) => {}
            None => {
                self.text.push(text);
                self.orders.push(vec![order]);
            }
        }
    }
}

/// Orders listed together for the player: the message of the heading, who may be named before
/// them, and the lines, as they are said.
pub struct Listed {
    pub title: &'static str,
    pub callers: Vec<String>,
    pub lines: Vec<String>,
}

/// A heading's message, the orders under it and whose names may be said before them.
type Group = (&'static str, fn(Order) -> bool, &'static [Role]);

/// Every order in `lang` for the player to read: by station, then the crew's, to the AI pilot
/// and to the other seat ("Resume" is for both), then the cockpit's commands by group (the ways
/// to say one on its line).
pub fn listed(lang: Language) -> Vec<Listed> {
    const ROLES: &[Role; 7] =
        &[Role::Pilot, Role::Rio, Role::Bn, Role::Ewo, Role::Wso, Role::Cpg, Role::Gunner];
    let groups: [Group; 6] = [
        ("radio-station-wingman", |o| matches!(o, Order::Call(Station::Wingman, _)), &[]),
        ("radio-station-awacs", |o| matches!(o, Order::Call(Station::Awacs, _)), &[]),
        ("radio-station-atc", |o| matches!(o, Order::Call(Station::Atc, _)), &[]),
        ("radio-station-ground", |o| matches!(o, Order::Call(Station::Ground, _)), &[]),
        ("vo-list-to-pilot", |o| matches!(o, Order::Crew(c) if c.for_pilot()), ROLES.split_at(1).0),
        (
            "vo-list-to-seat",
            |o| matches!(o, Order::Crew(c) if c == CrewCall::Resume || !c.for_pilot()),
            ROLES.split_at(1).1,
        ),
    ];
    let said = |id| spoken(tr_in(lang, id));
    let commands = COMMANDS.iter().map(|&(title, list)| {
        let line =
            |&(action, id)| Order::Command(action, id).lines(lang).collect::<Vec<_>>().join(" / ");
        Listed { title, callers: Vec::new(), lines: list.iter().map(line).collect() }
    });
    groups
        .into_iter()
        .map(|(title, takes, roles)| {
            let orders: Vec<Order> = Order::all().filter(|&o| takes(o)).collect();
            let mut callers: Vec<String> = Vec::new();
            if let Some(&order) = orders.first() {
                let roles = std::iter::once(None).chain(roles.iter().copied().map(Some));
                for id in roles.flat_map(|r| order.called(r)) {
                    let who = said(id);
                    if !callers.contains(&who) {
                        callers.push(who);
                    }
                }
            }
            let lines = orders.into_iter().map(|o| said(o.id())).collect();
            Listed { title, callers, lines }
        })
        .chain(commands)
        .collect()
}

/// The language spoken: the game's (or English, asked for, and for what Whisper doesn't know:
/// Irish).
pub fn spoken_language(game: Language, english: bool) -> Language {
    match game {
        _ if english => Language::En,
        Language::Ga | Language::Pseudo => Language::En,
        l => l,
    }
}

/// Whisper's code of a language (`pt`, `zh`).
pub fn whisper_code(lang: Language) -> &'static str {
    lang.code().split('-').next().unwrap_or("en")
}

/// A menu line as it is said: without what it has in parentheses, and its dots.
pub fn spoken(line: &str) -> String {
    let mut depth = 0u32;
    let mut out = String::new();
    for c in line.chars() {
        match c {
            '(' | '（' => depth += 1,
            ')' | '）' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.trim_end_matches(['.', '…', ' ']).trim().to_string()
}

/// A line going on after a comma: its capital lowered, unless it is an acronym's.
fn continued(line: &str) -> String {
    let mut chars = line.chars();
    let Some(first) = chars.next() else { return String::new() };
    if chars.clone().next().is_some_and(char::is_uppercase) {
        return line.to_string();
    }
    first.to_lowercase().chain(chars).collect()
}

/// Letters and digits only, lower case and without accents: what two spellings are compared by.
fn plain(text: &str) -> Vec<char> {
    stealth_i18n::fold_accents(text)
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// 1 for the same text, 0 for nothing alike (the edit distance against the longer's length).
fn similarity(a: &[char], b: &[char]) -> f32 {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cost = (diagonal + (x != y) as usize).min(row[j] + 1).min(row[j + 1] + 1);
            diagonal = row[j + 1];
            row[j + 1] = cost;
        }
    }
    1.0 - row[b.len()] as f32 / a.len().max(b.len()).max(1) as f32
}

/// Whether what was written can be speech at all: the model writes a noise as "(music)" or
/// "[BLANK_AUDIO]", silence as dots.
pub fn is_speech(text: &str) -> bool {
    let text = text.trim();
    !text.starts_with(['(', '[', '*', '♪', '（']) && text.chars().any(char::is_alphanumeric)
}

/// The words written are near enough the phrase's.
const SIMILAR: f32 = 0.7;
/// The words written are the phrase's, but for a letter at most.
const SURE: f32 = 0.85;
/// A phrase of this many letters is not near other words by chance ("Please", "Release").
const LONG: usize = 8;
/// Or the phrase nearly as probable as they are (what is no order is 11 and more away).
const GAP: f32 = 10.0;

/// Whether `heard`, the free words, was the order `phrase`, the most probable one (`gap` less
/// than the words).
fn accept(heard: &str, phrase: &str, gap: f32, no_speech: f32) -> bool {
    if !is_speech(heard) || no_speech > 0.6 {
        return false;
    }
    let (a, b) = (plain(heard), plain(phrase));
    // A long ramble is what the model makes of a noise, no order.
    if a.len() > 2 * b.len() + 8 {
        return false;
    }
    similarity(&a, &b) >= SIMILAR || gap <= GAP
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 41 orders of the radio menu and the cockpit's 97 commands, each with its message.
    #[test]
    fn every_order_is_there() {
        let all: Vec<Order> = Order::all().collect();
        assert_eq!(all.len(), 41 + 97);
        for (k, o) in all.iter().enumerate() {
            assert!(stealth_i18n::exists(o.id()), "{o:?}");
            assert!(!all[..k].contains(o), "{o:?}");
        }
    }

    /// In every language each order can be said, and no two share a phrase but across
    /// stations and the cockpit (the radio gets it if somebody there answers).
    #[test]
    fn every_language_has_its_phrases() {
        for lang in Language::ALL {
            let p = Phrases::new(lang, Some(Role::Wso));
            assert_eq!(p.text.len(), p.orders.len());
            for order in Order::all() {
                assert!(p.orders.iter().any(|o| o.contains(&order)), "{lang:?} {order:?}");
            }
            for (text, orders) in p.text.iter().zip(&p.orders) {
                assert!(!text.is_empty() && !text.contains(['(', ')']), "{lang:?} {text:?}");
                let station = |o: &Order| match o {
                    Order::Call(st, _) => (Some(*st), false),
                    Order::Crew(_) => (None, false),
                    Order::Command(..) => (None, true),
                };
                for (k, o) in orders.iter().enumerate() {
                    assert!(
                        !orders[..k].iter().any(|p| station(p) == station(o)),
                        "{lang:?} {text:?} is {orders:?}"
                    );
                }
            }
        }
    }

    /// The list the player reads holds every order, and only what is listened for.
    #[test]
    fn lists_what_can_be_said() {
        for lang in Language::ALL {
            let list = listed(lang);
            // "Resume" is listed for the pilot and for the other seat.
            assert_eq!(list.iter().map(|g| g.lines.len()).sum::<usize>(), 42 + 97, "{lang:?}");
            let heard = Phrases::new(lang, Some(Role::Wso)).text;
            for (k, group) in list.iter().enumerate() {
                // Only the radio's orders may start with who is called.
                assert_eq!(group.callers.is_empty(), k >= 6, "{lang:?} {}", group.title);
                assert!(stealth_i18n::exists(group.title), "{}", group.title);
                for line in group.lines.iter().flat_map(|l| l.split(" / ")) {
                    assert!(heard.iter().any(|h| h == line), "{lang:?} {line:?}");
                }
            }
        }
        let seat = &listed(Language::En)[5];
        assert!(seat.callers.iter().any(|c| c == "RIO"), "{:?}", seat.callers);
    }

    #[test]
    fn says_a_line_without_its_notes() {
        assert_eq!(spoken("Bogey dope (nearest bandit)"), "Bogey dope");
        assert_eq!(spoken("Route..."), "Route");
        assert_eq!(continued("Cover me"), "cover me");
        assert_eq!(continued("SAM off"), "SAM off");
        let p = Phrases::new(Language::En, Some(Role::Rio));
        for said in ["Cover me", "Two, cover me", "Wingman, cover me", "RIO, next waypoint"] {
            assert!(p.text.iter().any(|t| t == said), "{said}: {:?}", p.text);
        }
    }

    /// A command is said alone, any of its ways, and the radio comes first for a phrase it
    /// shares with one.
    #[test]
    fn says_the_cockpit_commands() {
        let p = Phrases::new(Language::En, Some(Role::Wso));
        let orders = |said: &str| {
            let k = p.text.iter().position(|t| t == said);
            p.orders[k.unwrap_or_else(|| panic!("{said}"))].clone()
        };
        let gear = Order::Command(Action::Gear, "vc-gear");
        assert_eq!(orders("Gear"), [gear]);
        assert_eq!(orders("Landing gear"), [gear]);
        let next = orders("Next waypoint");
        assert!(matches!(next[..], [Order::Crew(_), Order::Command(..)]), "{next:?}");
        assert!(orders("Menu")[0].key_only() && !gear.key_only());
    }

    /// A weapon needs the key and its words, a command overheard its words.
    #[test]
    fn takes_no_command_for_what_sounds_like_it() {
        let p = Phrases::new(Language::En, None);
        let taken = |heard: &str, phrase: &str, by_key| {
            let k = p.text.iter().position(|t| t == phrase).expect(phrase);
            !p.taken(k, heard, 5.0, 0.0, by_key).is_empty()
        };
        assert!(taken("Fire!", "Fire", true) && !taken("Fire!", "Fire", false));
        for (heard, phrase) in [("Please.", "Release"), ("Five.", "Fire"), ("There.", "Fire")] {
            assert!(!taken(heard, phrase, true), "{heard}");
        }
        assert!(taken("Find weapon.", "Fire weapon", true));
        assert!(taken("Menu.", "Menu", true) && !taken("Menu.", "Menu", false));
        assert!(taken("Landing gears.", "Landing gear", false));
        assert!(taken("Lending here.", "Landing gear", true));
        assert!(!taken("Bye!", "Gear", false));
        assert!(taken("Copper me.", "Cover me", false));
    }

    #[test]
    fn rejects_what_is_no_order() {
        // The words themselves, or nearly.
        assert!(accept("Cover me.", "Cover me", 0.1, 0.0));
        // Misheard, but the order is nearly as probable.
        assert!(accept("Vlishois", "Rejoins", 6.0, 0.0));
        // Something else was said.
        assert!(!accept("Honey, dinner is ready.", "Cover me", 18.0, 0.0));
        // Noise and silence.
        for heard in ["", "...", "(siren wailing)", "[BLANK_AUDIO]", "*music*"] {
            assert!(!accept(heard, "Cover me", 2.0, 0.0), "{heard}");
        }
        assert!(!accept("and then we went to the shop to buy some bread", "Go low", -20.0, 0.0));
        assert!(!accept("you", "Go low", 2.0, 0.9));
    }

    #[test]
    fn compares_spellings() {
        let s = |a, b| similarity(&plain(a), &plain(b));
        assert_eq!(s("Couvre-moi !", "couvre moi"), 1.0);
        assert!(s("Engage SAM", "Engage SAMs") > 0.8);
        assert!(s("Yes", "Resume") < 0.5);
    }
}
