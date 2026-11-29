//! The era flown in (`stealth_mission::eras`): when it is not the theater's own, the mission's
//! [`Roster`] says what each side flies and fields, in place of the classic choices.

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
    /// era; every one in the theater's own.
    pub fn fields(&self, blue: bool, name: &str) -> bool {
        self.era_side(blue).is_none_or(|s| s.fields(name))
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
            _ => return None,
        })
    }
}

/// Which air defence units a side fields in the era: [`Fielder::kind`] maps each one placed to
/// the era's (another gun for a gun it lacks), or to none.
#[derive(Debug, Clone, Default)]
pub struct Fielder(Option<Vec<String>>);

impl Fielder {
    /// The era's unit for `kind` (itself when the side fields it, or when it is no air
    /// defence); none when the side has nothing like it.
    pub fn kind(&self, kind: crate::aaa::GroundKind) -> Option<crate::aaa::GroundKind> {
        use crate::aaa::GroundKind as K;
        let Some(list) = &self.0 else { return Some(kind) };
        let has = |k: K| k.air_defence_name().is_none_or(|n| list.iter().any(|l| l == n));
        if has(kind) {
            return Some(kind);
        }
        match kind {
            K::Zsu | K::S60 | K::Zsu572 => {
                [K::Zsu, K::S60, K::Zsu572].into_iter().find(|&k| has(k))
            }
            _ => None,
        }
    }
}

impl Sim {
    /// The air defence a side fields in this era.
    pub fn fielder(&self, blue: bool) -> Fielder {
        Fielder(self.era_side(blue).map(|s| s.air_defence.clone()))
    }
}
