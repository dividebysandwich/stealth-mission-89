//! What can be said: the radio menu's calls, each as its line on the menu, alone or after who
//! is called ("Two, cover me"), and whether what was heard is one of them.

use stealth_i18n::{Language, tr_in};

use crate::crew_orders::{CrewCall, Role};
use crate::radio_menu::Station;

/// A radio call that can be spoken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Call `k` of a station (the wingman, the AWACS, the ATC, the ground crew).
    Call(Station, usize),
    /// An order to the crewman in the other seat.
    Crew(CrewCall),
}

impl Order {
    /// Every order of the radio menu.
    pub fn all() -> impl Iterator<Item = Order> {
        Station::ALL
            .into_iter()
            .flat_map(|st| (0..st.calls()).map(move |k| Order::Call(st, k)))
            .chain(CrewCall::ALL.into_iter().map(Order::Crew))
    }

    /// Its line's message on the menu.
    pub fn id(self) -> &'static str {
        match self {
            Order::Call(st, k) => st.call_id(k),
            Order::Crew(c) => c.id(),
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
            Order::Call(Station::Crew, _) => Vec::new(),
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
            let line = spoken(tr_in(lang, order.id()));
            out.add(line.clone(), order);
            for id in order.called(role) {
                let who = spoken(tr_in(lang, id));
                out.add(format!("{who}, {}", continued(&line)), order);
            }
        }
        out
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

/// Calls listed together for the player: the message of the heading, who may be named before
/// them, and the lines, as they are said.
pub struct Listed {
    pub title: &'static str,
    pub callers: Vec<String>,
    pub lines: Vec<String>,
}

/// A heading's message, the orders under it and whose names may be said before them.
type Group = (&'static str, fn(Order) -> bool, &'static [Role]);

/// Every call in `lang` for the player to read: by station, then the crew's, to the AI pilot
/// and to the other seat ("Resume" is for both).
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
/// Or the phrase nearly as probable as they are (what is no order is 11 and more away).
const GAP: f32 = 10.0;

/// Whether `heard`, the free words, was the order `phrase`, the most probable one (`gap` less
/// than the words).
pub fn accept(heard: &str, phrase: &str, gap: f32, no_speech: f32) -> bool {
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

    /// The 41 orders of the radio menu, each with its own line.
    #[test]
    fn every_order_is_there() {
        let all: Vec<Order> = Order::all().collect();
        assert_eq!(all.len(), 41);
        for (k, o) in all.iter().enumerate() {
            assert!(stealth_i18n::exists(o.id()), "{o:?}");
            assert!(!all[..k].contains(o), "{o:?}");
        }
    }

    /// In every language each order can be said, and no two share a phrase but across
    /// stations (the one there is gets it).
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
                    Order::Call(st, _) => Some(*st),
                    Order::Crew(_) => None,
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
            assert_eq!(list.iter().map(|g| g.lines.len()).sum::<usize>(), 42, "{lang:?}");
            let heard = Phrases::new(lang, Some(Role::Wso)).text;
            for group in &list {
                assert!(!group.callers.is_empty(), "{lang:?} {}", group.title);
                for line in &group.lines {
                    assert!(heard.contains(line), "{lang:?} {line:?}");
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
