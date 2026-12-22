//! The era flown in (`stealth_mission::eras`): when it is not the theater's own, the mission's
//! [`Roster`] says what each side flies and fields, in place of the classic choices.

use stealth_formats::Era;
use stealth_mission::eras::{Roster, SideRoster};

use crate::Sim;
use crate::ai_loadout::{AiLoadout, Seeker};

/// The jobs a roster has aircraft for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Fighter,
    Strike,
    Recon,
    Helicopter,
    Cargo,
    Awacs,
}

impl Sim {
    /// The era's aircraft and air defences (none: the theater's own era, the classic choices).
    pub fn roster(&self) -> Option<&Roster> {
        self.roster.as_ref()
    }

    /// The period flown in: the era's, or the theater's own when it is flown as built.
    pub fn period(&self) -> Era {
        let code = stealth_formats::ALL_THEATERS.get(self.theater).copied().unwrap_or("");
        self.roster.as_ref().map_or(Era::Native, |r| r.era).in_theater(code)
    }

    fn era_side(&self, blue: bool) -> Option<&SideRoster> {
        self.roster.as_ref().map(|r| r.side(blue))
    }

    /// The era's aircraft types of a side for `job` (none: the classic choice stands), only
    /// those the simulation's tables have.
    pub(crate) fn era_types(&self, blue: bool, job: Job) -> Option<Vec<i32>> {
        let s = self.era_side(blue)?;
        let v = match job {
            Job::Fighter => &s.fighter,
            Job::Strike => &s.strike,
            Job::Recon => &s.recon,
            Job::Helicopter => &s.helicopter,
            Job::Cargo => &s.cargo,
            Job::Awacs => &s.awacs,
        };
        let n = self.aircraft_types.len() as i32;
        Some(v.iter().map(|&t| t as i32).filter(|&t| t >= 0 && t < n).collect())
    }

    /// The era's first type of a side for `job`, else `classic`.
    pub(crate) fn era_type(&self, blue: bool, job: Job, classic: i32) -> i32 {
        self.era_types(blue, job).and_then(|v| v.first().copied()).unwrap_or(classic)
    }

    /// A side has airborne early warning in this era.
    pub fn has_awacs(&self, blue: bool) -> bool {
        self.era_types(blue, Job::Awacs).is_none_or(|v| !v.is_empty())
    }

    /// A side fields air defence unit `name` (`stealth_mission::eras::AIR_DEFENCE`) in this
    /// era; in the theater's own, every one in service in its period.
    pub fn fields(&self, blue: bool, name: &str) -> bool {
        match self.era_side(blue) {
            Some(s) => s.fields(name),
            None => in_service(self.period(), name),
        }
    }

    /// The missile a side's MANPADS teams fire in this era (the classic SA-14 and Stinger in
    /// the theater's own).
    pub fn manpads_missile(&self, blue: bool) -> i32 {
        let classic = if blue { crate::aaa::STINGER } else { crate::aaa::SA14 };
        self.era_side(blue).and_then(|s| s.manpads).map_or(classic, |m| m as i32)
    }

    /// The carriers' Phalanx mounts are there in this era.
    pub fn has_ciws(&self) -> bool {
        self.roster.as_ref().is_none_or(|r| r.ciws)
    }

    /// `l` with the era's air-to-air missiles of a side: its radar missile for the radar-guided
    /// stores, its infrared missile for the others (air-to-air ones only).
    pub(crate) fn era_loadout(&self, blue: bool, mut l: AiLoadout) -> AiLoadout {
        let Some(s) = self.era_side(blue) else { return l };
        for st in &mut l.stores {
            if st.count > 0 {
                st.missile = match st.seeker {
                    Seeker::Radar => s.radar_missile as i32,
                    Seeker::Ir => s.ir_missile as i32,
                };
            }
        }
        l
    }
}

impl crate::aaa::GroundKind {
    /// Its name among a roster's air defence (`stealth_mission::eras::AIR_DEFENCE`); none for
    /// what is not air defence.
    pub fn air_defence_name(self) -> Option<&'static str> {
        use crate::aaa::GroundKind as K;
        Some(match self {
            K::Zsu => "Zsu",
            K::Zsu572 => "Zsu572",
            K::S60 => "S60",
            K::Manpads => "Manpads",
            K::Gepard => "Gepard",
            K::PatriotLauncher | K::PatriotRadar => "Patriot",
            K::NasamsLauncher | K::NasamsRadar => "Nasams",
            // The KS-19 battery's gun laying radar comes with its guns.
            K::Ks19 | K::FireCan => "Ks19",
            K::M163 => "M163",
            K::HawkLauncher | K::HawkRadar => "Hawk",
            K::Chaparral => "Chaparral",
            K::Sa9 => "Sa9",
            K::Sa13 => "Sa13",
            _ => return None,
        })
    }

    /// Its name among a roster's garrison armour (`stealth_mission::eras::GARRISON`).
    pub fn garrison_name(self) -> Option<&'static str> {
        use crate::aaa::GroundKind as K;
        Some(match self {
            K::T90 => "T90",
            K::Bmp2 => "Bmp2",
            K::Leopard2 => "Leopard2",
            K::Bradley => "Bradley",
            K::T55 => "T55",
            K::Btr60 => "Btr60",
            K::T72 => "T72",
            K::M48 => "M48",
            K::M113 => "M113",
            _ => return None,
        })
    }

    /// The armour named `name` among a roster's garrison armour.
    pub fn of_garrison_name(name: &str) -> Option<Self> {
        use crate::aaa::GroundKind as K;
        [K::T90, K::Bmp2, K::Leopard2, K::Bradley, K::T55, K::Btr60, K::T72, K::M48, K::M113]
            .into_iter()
            .find(|k| k.garrison_name() == Some(name))
    }
}

/// Air defence unit `name` (`stealth_mission::eras::AIR_DEFENCE`) is in service in `period`
/// (what the table does not name always is).
fn in_service(period: Era, name: &str) -> bool {
    stealth_mission::eras::AIR_DEFENCE
        .iter()
        .find(|a| a.0 == name)
        .is_none_or(|a| period.allows(a.1))
}

/// Which air defence units a side fields in the era: [`Fielder::kind`] maps each one placed to
/// the era's (another gun for a gun it lacks), or to none. `list` is the era's roster; in the
/// theater's own era (none) the side fields what is in service in its `period`.
#[derive(Debug, Clone, Default)]
pub struct Fielder {
    list: Option<Vec<String>>,
    period: Era,
}

impl Fielder {
    /// The era's unit for `kind` (itself when the side fields it, or when it is no air
    /// defence); none when the side has nothing like it.
    pub fn kind(&self, kind: crate::aaa::GroundKind) -> Option<crate::aaa::GroundKind> {
        use crate::aaa::GroundKind as K;
        let has = |k: K| {
            k.air_defence_name().is_none_or(|n| match &self.list {
                Some(list) => list.iter().any(|l| l == n),
                None => in_service(self.period, n),
            })
        };
        if has(kind) {
            return Some(kind);
        }
        match kind {
            K::Zsu | K::S60 | K::Zsu572 | K::Ks19 => {
                [K::Zsu, K::S60, K::Zsu572, K::Ks19].into_iter().find(|&k| has(k))
            }
            // The eras before the Gepard and the Patriot have the M163 and the Hawk instead.
            K::Gepard => Some(K::M163).filter(|&k| has(k)),
            K::M163 => Some(K::Gepard).filter(|&k| has(k)),
            K::PatriotRadar => Some(K::HawkRadar).filter(|&k| has(k)),
            K::PatriotLauncher => Some(K::HawkLauncher).filter(|&k| has(k)),
            K::HawkRadar => Some(K::PatriotRadar).filter(|&k| has(k)),
            K::HawkLauncher => Some(K::PatriotLauncher).filter(|&k| has(k)),
            // Where the Chaparral is not in service, a gun goes in its place.
            K::Chaparral => [K::Gepard, K::M163].into_iter().find(|&k| has(k)),
            // An era with only one of the infrared missile vehicles has it for both.
            K::Sa9 => Some(K::Sa13).filter(|&k| has(k)),
            K::Sa13 => Some(K::Sa9).filter(|&k| has(k)),
            _ => None,
        }
    }

    /// The guns of a 57 mm battery at (x, y) ([`crate::aaa::flak_battery`]): in an era that
    /// fields the KS-19, about half the batteries are 100 mm ones.
    pub fn flak_battery(&self, x: i32, y: i32) -> crate::aaa::GroundKind {
        let ks19 = self.list.as_ref().is_some_and(|l| l.iter().any(|n| n == "Ks19"));
        if ks19 && crate::aaa::heavy_flak_battery(x, y) {
            crate::aaa::GroundKind::Ks19
        } else {
            crate::aaa::flak_battery(x, y)
        }
    }

    /// The guns of a battery of `kind` for `n` drawn: a KS-19 battery has two more.
    pub fn battery_guns(&self, kind: crate::aaa::GroundKind, n: i32) -> i32 {
        if kind == crate::aaa::GroundKind::Ks19 { crate::aaa::ks19_guns(n) } else { n }
    }

    /// The radar that lays a battery of `kind`'s guns, beside them: a KS-19 battery's Fire Can.
    pub fn battery_director(&self, kind: crate::aaa::GroundKind) -> Option<crate::aaa::GroundKind> {
        use crate::aaa::GroundKind as K;
        (kind == K::Ks19).then_some(K::FireCan).and_then(|k| self.kind(k))
    }
}

impl Sim {
    /// The air defence a side fields in this era.
    pub fn fielder(&self, blue: bool) -> Fielder {
        Fielder { list: self.era_side(blue).map(|s| s.air_defence.clone()), period: self.period() }
    }

    /// A side's tank and infantry fighting vehicle in this era (the classic ones in the
    /// theater's own, [`crate::campaign::garrison_kinds`]).
    pub fn garrison_kinds(&self, blue: bool) -> (crate::aaa::GroundKind, crate::aaa::GroundKind) {
        use crate::aaa::GroundKind as K;
        let classic = crate::campaign::garrison_kinds(blue);
        let Some((tank, ifv)) = self.era_side(blue).and_then(|s| s.garrison.as_ref()) else {
            return classic;
        };
        (
            K::of_garrison_name(tank).unwrap_or(classic.0),
            K::of_garrison_name(ifv).unwrap_or(classic.1),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Fielder;
    use crate::aaa::GroundKind as K;
    use stealth_formats::Era;

    fn vietnam(blue: bool) -> Fielder {
        let list: &[&str] = if blue {
            &["M163", "Hawk", "Manpads"]
        } else {
            &["S60", "Zsu572", "Zsu", "Manpads", "Ks19"]
        };
        Fielder { list: Some(list.iter().map(|s| s.to_string()).collect()), period: Era::Vietnam }
    }

    /// The theater's own era, in `period`.
    fn native(period: Era) -> Fielder {
        Fielder { list: None, period }
    }

    #[test]
    fn the_eras_before_them_field_m163s_and_hawks() {
        let blue = vietnam(true);
        assert_eq!(blue.kind(K::Gepard), Some(K::M163));
        assert_eq!(blue.kind(K::PatriotRadar), Some(K::HawkRadar));
        assert_eq!(blue.kind(K::PatriotLauncher), Some(K::HawkLauncher));
        assert_eq!(blue.kind(K::NasamsRadar), None);
        // The theater's own era: as placed.
        let classic = native(Era::ColdWar);
        assert_eq!(classic.kind(K::Gepard), Some(K::Gepard));
        assert_eq!(classic.kind(K::PatriotRadar), Some(K::PatriotRadar));
    }

    #[test]
    fn the_chaparral_serves_until_the_modern_era() {
        assert_eq!(native(Era::ColdWar).kind(K::Chaparral), Some(K::Chaparral));
        // A gun in its place today, and in a Vietnam era roster that does not name it.
        assert_eq!(native(Era::Modern).kind(K::Chaparral), Some(K::Gepard));
        assert_eq!(vietnam(true).kind(K::Chaparral), Some(K::M163));
        // The rest of the theater's own era stays as placed.
        for k in [K::Zsu, K::S60, K::Manpads, K::Gepard, K::NasamsRadar, K::M163, K::HawkRadar] {
            assert_eq!(native(Era::ColdWar).kind(k), Some(k));
            assert_eq!(native(Era::Modern).kind(k), Some(k));
        }
    }

    #[test]
    fn about_half_the_vietnam_flak_batteries_are_ks19s() {
        let red = vietnam(false);
        let spots = || (0..60).flat_map(|x| (0..60).map(move |y| (x * 97 + 40, y * 131 + 40)));
        let n = spots().filter(|&(x, y)| red.flak_battery(x, y) == K::Ks19).count();
        assert!((1400..2200).contains(&n), "{n} of 3600");
        assert_eq!(red.battery_guns(K::Ks19, 2), 4);
        assert_eq!(red.battery_guns(K::S60, 2), 2);
        // None without the KS-19 in the era (the classic choice).
        let classic = native(Era::ColdWar);
        assert!(spots().all(|(x, y)| classic.flak_battery(x, y) == crate::aaa::flak_battery(x, y)));
    }
}
