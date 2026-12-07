//! Eras a player can fly in: each theater has the eras that suit it (`assets/mission/eras.ron`),
//! and the units of the others stay out of it. A unit is in service for [`Years`]; it belongs
//! to an era when those years meet the era's span, give or take [`LEEWAY`].

use serde::{Deserialize, Serialize};

/// Years a unit may be early (in service up to this long after an era's end) and still fly in
/// it: none (two let the A-10, the F-15 and the Gepard into the Vietnam era).
pub const LEEWAY: u16 = 0;

/// A period of history to fly in.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
pub enum Era {
    /// Each theater as it is built: its own date and order of battle, every unit allowed.
    #[default]
    Native,
    /// The Vietnam War and its time (1960-1975).
    Vietnam,
    /// The late Cold War and the 1990s (1976-1999).
    ColdWar,
    /// Today (2000-2030).
    Modern,
}

impl Era {
    pub const ALL: [Era; 4] = [Era::Native, Era::Vietnam, Era::ColdWar, Era::Modern];
    /// The periods (every era but [`Era::Native`]).
    pub const PERIODS: [Era; 3] = [Era::Vietnam, Era::ColdWar, Era::Modern];

    /// First and last year of the era; none for [`Era::Native`].
    pub fn span(self) -> Option<(u16, u16)> {
        match self {
            Era::Native => None,
            Era::Vietnam => Some((1960, 1975)),
            Era::ColdWar => Some((1976, 1999)),
            Era::Modern => Some((2000, 2030)),
        }
    }

    /// The era a year falls in.
    pub fn of_year(year: u16) -> Era {
        Era::PERIODS
            .into_iter()
            .find(|e| e.span().is_some_and(|(_, end)| year <= end))
            .unwrap_or(Era::Modern)
    }

    /// A unit in service for `years` fits the era (every unit fits [`Era::Native`]).
    pub fn allows(self, years: Years) -> bool {
        match self.span() {
            None => true,
            Some((start, end)) => years.from <= end + LEEWAY && years.to.is_none_or(|t| t >= start),
        }
    }

    /// Its id in files, settings and on the command line.
    pub fn code(self) -> &'static str {
        match self {
            Era::Native => "native",
            Era::Vietnam => "vietnam",
            Era::ColdWar => "cold_war",
            Era::Modern => "modern",
        }
    }

    /// The era of a [`Era::code`] (also "cold-war", "coldwar", any case).
    pub fn parse(s: &str) -> Option<Era> {
        let s = s.to_ascii_lowercase().replace(['-', ' '], "_");
        Era::ALL.into_iter().find(|e| e.code() == s || e.code().replace('_', "") == s)
    }

    pub fn is_native(&self) -> bool {
        *self == Era::Native
    }

    /// The period flown in theater `code`: the era itself, or the theater's own period for
    /// [`Era::Native`] (which by itself allows every unit).
    pub fn in_theater(self, code: &str) -> Era {
        if self.is_native() { native_period(code) } else { self }
    }

    /// Attack and reconnaissance drones fly in it: today's (or the theater's own, whose
    /// theater decides), not in the Vietnam era or the Cold War.
    pub fn has_drones(self) -> bool {
        matches!(self, Era::Native | Era::Modern)
    }
}

/// The period theater `code` is built in (its `native` in `assets/mission/eras.ron`): today
/// for the drone theaters, the late Cold War for the classic ones.
pub fn native_period(code: &str) -> Era {
    if crate::drone_theater(code) { Era::Modern } else { Era::ColdWar }
}

/// Years a unit is in service: from `from`, until `to` (none: still).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Years {
    pub from: u16,
    #[serde(default)]
    pub to: Option<u16>,
}

impl Years {
    pub const fn new(from: u16, to: Option<u16>) -> Self {
        Years { from, to }
    }

    /// In service since `from`, still.
    pub const fn since(from: u16) -> Self {
        Years { from, to: None }
    }

    /// In service from `from` to `to`.
    pub const fn between(from: u16, to: u16) -> Self {
        Years { from, to: Some(to) }
    }

    /// Always (a unit of no particular time).
    pub const ANY: Years = Years { from: 1900, to: None };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eras_take_their_units() {
        let f4 = Years::since(1960);
        let f22 = Years::since(2005);
        let f117 = Years::between(1983, 2008);
        let mig17 = Years::between(1952, 2002);
        assert!(Era::Vietnam.allows(f4) && Era::Modern.allows(f4));
        assert!(!Era::Vietnam.allows(f22) && !Era::ColdWar.allows(f22) && Era::Modern.allows(f22));
        assert!(
            !Era::Vietnam.allows(f117) && Era::ColdWar.allows(f117) && Era::Modern.allows(f117)
        );
        assert!(Era::Vietnam.allows(mig17));
        // The F-14 (1974) flies in the Vietnam era, the Gepard and the F-15 (1976) do not.
        assert!(Era::Vietnam.allows(Years::since(1974)));
        assert!(!Era::Vietnam.allows(Years::since(1976)));
        assert!(Era::Native.allows(f22));
    }

    #[test]
    fn codes_parse() {
        for e in Era::ALL {
            assert_eq!(Era::parse(e.code()), Some(e));
        }
        assert_eq!(Era::parse("Cold-War"), Some(Era::ColdWar));
        assert_eq!(Era::of_year(1972), Era::Vietnam);
        assert_eq!(Era::of_year(1987), Era::ColdWar);
        assert_eq!(Era::of_year(2026), Era::Modern);
    }

    #[test]
    fn native_resolves_to_the_theaters_period() {
        assert_eq!(Era::Native.in_theater("libya"), Era::ColdWar);
        assert_eq!(Era::Native.in_theater("ukraine"), Era::Modern);
        assert_eq!(Era::Vietnam.in_theater("ukraine"), Era::Vietnam);
    }
}
