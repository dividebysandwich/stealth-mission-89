//! What the friendly AWACS says when called on the radio menu (`radio_menu.rs`): the picture
//! (the hostile groups round the pilot), the bogey dope (the nearest group), the nearest
//! friendly field, and its answer to a call for help (the fighters themselves come from the
//! simulation, `stealth_sim::awacs`). Its words are `radio_text`'s, as the controllers'.

use bevy::math::DVec2;
use stealth_i18n::{Text, text};
use stealth_sim::Sim;
use stealth_sim::awacs::{AwacsContact, ReinforceReply};

use crate::radio_text::{clauses, sentences};

/// Metres in a nautical mile.
const NM: f64 = 1852.0;
/// Contacts this close together (metres) are one group.
const GROUP_M: f64 = 5.0 * NM;
/// The AWACS reports groups within this range of the pilot (metres).
const REACH_M: f64 = 150.0 * NM;
/// Groups the picture names.
const PICTURE_GROUPS: usize = 3;

/// A call to the AWACS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AwacsCall {
    Picture,
    BogeyDope,
    Reinforce,
    NearestBase,
}

impl AwacsCall {
    pub const ALL: [AwacsCall; 4] =
        [AwacsCall::Picture, AwacsCall::BogeyDope, AwacsCall::Reinforce, AwacsCall::NearestBase];

    /// Its message id (hud.ftl): the menu's line.
    pub fn id(self) -> &'static str {
        match self {
            AwacsCall::Picture => "radio-awacs-picture",
            AwacsCall::BogeyDope => "radio-awacs-bogey-dope",
            AwacsCall::Reinforce => "radio-awacs-reinforce",
            AwacsCall::NearestBase => "radio-awacs-nearest-base",
        }
    }

    /// What the pilot says, after the station and his callsign (its message id).
    fn spoken(self) -> &'static str {
        match self {
            AwacsCall::Picture => "awacs-request-picture",
            AwacsCall::BogeyDope => "awacs-request-bogey-dope",
            AwacsCall::Reinforce => "awacs-request-support",
            AwacsCall::NearestBase => "awacs-request-base",
        }
    }
}

/// The AWACS's callsign: the E-3's, or the EC-121's in an era without AWACS.
pub fn station(sim: &Sim) -> &'static str {
    if sim.has_awacs(true) { "Magic" } else { "Disco" }
}

/// The pilot's call.
pub fn pilot_call(call: AwacsCall, station: &str, me: &str) -> Text {
    clauses([Text::raw(station), Text::raw(me), Text::new(call.spoken())])
}

/// The AWACS saying `words` to the pilot.
fn to_pilot(station: &str, me: &str, words: Text) -> Text {
    clauses([Text::raw(me), Text::raw(station), words])
}

/// Hostile aircraft flying together.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// Ground metres (x east, y north): the middle of the group.
    pub pos: DVec2,
    pub count: usize,
    /// The highest of them (ft).
    pub alt_ft: i32,
    /// Degrees from north (its first contact's).
    pub heading: f64,
    pub helicopters: bool,
}

/// The contacts in groups (each within `GROUP_M` of another of its group), nearest `own`
/// first, those beyond the AWACS's reach left out.
pub fn groups(contacts: &[AwacsContact], own: DVec2) -> Vec<Group> {
    let pos = |c: &AwacsContact| DVec2::new(c.east_m, c.north_m);
    let n = contacts.len();
    let mut of: Vec<usize> = (0..n).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i {
            of[i] = of[of[i]];
            i = of[i];
        }
        i
    }
    for a in 0..n {
        for b in a + 1..n {
            if pos(&contacts[a]).distance(pos(&contacts[b])) < GROUP_M {
                let (ra, rb) = (root(&mut of, a), root(&mut of, b));
                of[rb] = ra;
            }
        }
    }
    let mut out: Vec<Group> = Vec::new();
    let mut ids: Vec<usize> = Vec::new();
    for (i, c) in contacts.iter().enumerate() {
        let r = root(&mut of, i);
        match ids.iter().position(|&g| g == r) {
            Some(k) => {
                let g = &mut out[k];
                g.pos = (g.pos * g.count as f64 + pos(c)) / (g.count + 1) as f64;
                g.count += 1;
                g.alt_ft = g.alt_ft.max(c.alt_ft);
                g.helicopters &= c.helicopter;
            }
            None => {
                ids.push(r);
                out.push(Group {
                    pos: pos(c),
                    count: 1,
                    alt_ft: c.alt_ft,
                    heading: c.heading_deg,
                    helicopters: c.helicopter,
                });
            }
        }
    }
    out.retain(|g| g.pos.distance(own) < REACH_M);
    out.sort_by(|a, b| a.pos.distance(own).total_cmp(&b.pos.distance(own)));
    out
}

fn heading_of(v: DVec2) -> f64 {
    v.x.atan2(v.y).to_degrees().rem_euclid(360.0)
}

/// A bearing as said on the radio, 001..360.
fn bearing_text(h: f64) -> String {
    let b = (h.round() as i32).rem_euclid(360);
    format!("{:03}", if b == 0 { 360 } else { b })
}

fn miles(m: f64) -> i32 {
    (m / NM).round().max(1.0) as i32
}

/// Which way the group flies seen from the pilot: toward him (hot), across (flank, beam) or
/// away (cold): its message id.
fn aspect(g: &Group, own: DVec2) -> &'static str {
    let to_me = heading_of(own - g.pos);
    let off = (g.heading - to_me + 540.0).rem_euclid(360.0) - 180.0;
    match off.abs() {
        a if a <= 30.0 => "awacs-hot",
        a if a <= 70.0 => "awacs-flank",
        a if a <= 110.0 => "awacs-beam",
        _ => "awacs-cold",
    }
}

/// "group bearing 045, 32 miles, angels 20, hot, hostile, 2 contacts".
fn describe(g: &Group, own: DVec2) -> Text {
    let at = text!(
        "awacs-group",
        bearing = bearing_text(heading_of(g.pos - own)),
        miles = miles(g.pos.distance(own)),
    );
    let alt = if g.alt_ft < 1000 {
        Text::new("awacs-low")
    } else {
        text!("awacs-angels", angels = (g.alt_ft + 500) / 1000)
    };
    let what = if g.helicopters { "awacs-hostile-helicopters" } else { "awacs-hostile" };
    let count = (g.count > 1).then(|| text!("awacs-contacts", count = g.count));
    clauses([at, alt, Text::new(aspect(g, own)), Text::new(what)].into_iter().chain(count))
}

/// The picture: how many groups, the nearest few.
pub fn picture(contacts: &[AwacsContact], own: DVec2, station: &str, me: &str) -> Text {
    let gs = groups(contacts, own);
    match gs.len() {
        0 => to_pilot(station, me, Text::new("awacs-picture-clean")),
        1 => to_pilot(station, me, text!("awacs-single", group = describe(&gs[0], own))),
        n => {
            let head = to_pilot(station, me, text!("awacs-groups", count = n));
            let named = gs
                .iter()
                .take(PICTURE_GROUPS)
                .zip(["awacs-nearest", "awacs-next", "awacs-third"])
                .map(|(g, which)| text!(which, group = describe(g, own)));
            sentences(std::iter::once(head).chain(named))
        }
    }
}

/// The bogey dope: the nearest group.
pub fn bogey_dope(contacts: &[AwacsContact], own: DVec2, station: &str, me: &str) -> Text {
    let words = match groups(contacts, own).first() {
        Some(g) => clauses([Text::new("awacs-bogey-dope"), describe(g, own)]),
        None => Text::new("awacs-clean"),
    };
    to_pilot(station, me, words)
}

/// The nearest friendly field or carrier still open.
pub fn nearest_base(bases: &[crate::atc::Base], own: DVec2, station: &str, me: &str) -> Text {
    let b = bases
        .iter()
        .filter(|b| b.open)
        .min_by(|a, b| a.pos.distance(own).total_cmp(&b.pos.distance(own)));
    let words = match b {
        Some(b) => text!(
            if b.carrier { "awacs-deck" } else { "awacs-field" },
            base = b.name.as_str(),
            bearing = bearing_text(heading_of(b.pos - own)),
            miles = miles(b.pos.distance(own)),
        ),
        None => Text::new("awacs-no-field"),
    };
    to_pilot(station, me, words)
}

/// The AWACS confirming the mission's primary (or secondary) target destroyed.
pub fn target_destroyed(station: &str, me: &str, primary: bool) -> Text {
    let id = if primary { "awacs-primary-destroyed" } else { "awacs-secondary-destroyed" };
    to_pilot(station, me, Text::new(id))
}

/// The AWACS seeing the player's kill go from its picture (`clean`: no hostile group left in
/// its reach).
pub fn splash(station: &str, me: &str, clean: bool) -> Text {
    let id = if clean { "awacs-splash-clean" } else { "awacs-splash" };
    to_pilot(station, me, Text::new(id))
}

/// The AWACS's answer to a call for help: `aircraft` the fighters' type name, `base` the
/// field a scramble takes off from and its distance (metres) from the pilot.
pub fn reinforce_reply(
    reply: ReinforceReply,
    aircraft: &str,
    base: Option<(&str, f64)>,
    station: &str,
    me: &str,
) -> Text {
    let fighters = |n: u8| text!("awacs-fighters", count = n, aircraft = aircraft);
    let words = match reply {
        ReinforceReply::Scrambling { n, .. } => match base {
            Some((name, m)) => text!(
                "awacs-scrambling-from",
                fighters = fighters(n),
                base = name,
                miles = miles(m),
            ),
            None => text!("awacs-scrambling", fighters = fighters(n)),
        },
        ReinforceReply::Committing { n, km, .. } => {
            text!("awacs-committing", fighters = fighters(n), miles = miles(km as f64 * 1000.0),)
        }
        ReinforceReply::EnRoute => Text::new("awacs-en-route"),
        ReinforceReply::Unable => Text::new("awacs-unable"),
    };
    to_pilot(station, me, words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::radio_text::english;

    fn c(e: f64, n: f64, alt: i32, heading: f64) -> AwacsContact {
        AwacsContact { east_m: e, north_m: n, alt_ft: alt, heading_deg: heading, helicopter: false }
    }

    /// Two jets close together are one group; one further off is another; the nearest comes
    /// first, and one beyond the AWACS's reach is left out.
    #[test]
    fn contacts_make_groups_nearest_first() {
        let own = DVec2::ZERO;
        let cs = [
            c(0.0, 60_000.0, 20_000, 180.0),
            c(3000.0, 61_000.0, 22_000, 180.0),
            c(-30_000.0, -10_000.0, 500, 90.0),
            c(400_000.0, 0.0, 30_000, 0.0),
        ];
        let gs = groups(&cs, own);
        assert_eq!(gs.len(), 2, "{gs:?}");
        assert_eq!(gs[0].count, 1);
        assert_eq!(gs[1].count, 2);
        assert_eq!(gs[1].alt_ft, 22_000);
    }

    /// The bogey dope reads bearing, range, altitude and aspect.
    #[test]
    fn bogey_dope_reads_braa() {
        let own = DVec2::ZERO;
        // 32 miles north-east, heading for him.
        let d = 32.0 * NM / 2f64.sqrt();
        let said =
            |contacts: &[AwacsContact]| english(&bogey_dope(contacts, own, "Magic", "Viper 1-1"));
        let text = said(&[c(d, d, 19_600, 225.0)]);
        assert_eq!(
            text,
            "Viper 1-1, Magic, bogey dope, group bearing 045, 32 miles, angels 20, hot, hostile"
        );
        // Flying away from him, low.
        let text = said(&[c(0.0, -20_000.0, 300, 180.0)]);
        assert!(text.ends_with("bearing 180, 11 miles, low, cold, hostile"), "{text}");
        assert_eq!(said(&[]), "Viper 1-1, Magic, clean");
    }

    /// The picture counts the groups and names the nearest three.
    #[test]
    fn picture_names_the_nearest_groups() {
        let own = DVec2::ZERO;
        let cs: Vec<AwacsContact> =
            (1..=4).map(|k| c(0.0, k as f64 * 30_000.0, 10_000, 90.0)).collect();
        let said =
            |contacts: &[AwacsContact]| english(&picture(contacts, own, "Magic", "Viper 1-1"));
        let text = said(&cs);
        assert!(
            text.starts_with("Viper 1-1, Magic, 4 groups. nearest group bearing 360, 16 miles"),
            "{text}"
        );
        assert!(text.contains("third group bearing 360, 49 miles, angels 10, beam"), "{text}");
        assert!(!text.contains("65 miles"), "{text}");
        assert_eq!(said(&[]), "Viper 1-1, Magic, picture clean");
    }

    #[test]
    fn help_replies() {
        let r = ReinforceReply::Scrambling { n: 2, spec: 21, from: 7 };
        assert_eq!(
            english(&reinforce_reply(
                r,
                "F-15C",
                Some(("Incirlik", 74_000.0)),
                "Magic",
                "Viper 1-1"
            )),
            "Viper 1-1, Magic, copy, a pair of F-15C scrambling from Incirlik, 40 miles from you"
        );
        let r = ReinforceReply::Committing { n: 1, spec: 22, km: 50 };
        assert_eq!(
            english(&reinforce_reply(r, "F-16C", None, "Magic", "Viper 1-1")),
            "Viper 1-1, Magic, copy, one F-16C committing to you, 27 miles out"
        );
    }
}
