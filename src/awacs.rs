//! What the friendly AWACS says when called on the radio menu (`radio_menu.rs`): the picture
//! (the hostile groups round the pilot), the bogey dope (the nearest group), the nearest
//! friendly field, and its answer to a call for help (the fighters themselves come from the
//! simulation, `stealth_sim::awacs`). Radio calls are in English, as the controllers' are.

use bevy::math::DVec2;
use stealth_sim::Sim;
use stealth_sim::awacs::{AwacsContact, ReinforceReply};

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

    /// What the pilot says, after the station and his callsign.
    fn spoken(self) -> &'static str {
        match self {
            AwacsCall::Picture => "request picture",
            AwacsCall::BogeyDope => "bogey dope",
            AwacsCall::Reinforce => "request fighter support",
            AwacsCall::NearestBase => "request nearest friendly field",
        }
    }
}

/// The AWACS's callsign: the E-3's, or the EC-121's in an era without AWACS.
pub fn station(sim: &Sim) -> &'static str {
    if sim.has_awacs(true) { "Magic" } else { "Disco" }
}

/// The pilot's call.
pub fn pilot_call(call: AwacsCall, station: &str, me: &str) -> String {
    format!("{station}, {me}, {}", call.spoken())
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
/// away (cold).
fn aspect(g: &Group, own: DVec2) -> &'static str {
    let to_me = heading_of(own - g.pos);
    let off = (g.heading - to_me + 540.0).rem_euclid(360.0) - 180.0;
    match off.abs() {
        a if a <= 30.0 => "hot",
        a if a <= 70.0 => "flank",
        a if a <= 110.0 => "beam",
        _ => "cold",
    }
}

/// "group bearing 045, 32 miles, angels 20, hot, hostile, 2 contacts".
fn describe(g: &Group, own: DVec2) -> String {
    let alt = if g.alt_ft < 1000 {
        "low".to_string()
    } else {
        format!("angels {}", (g.alt_ft + 500) / 1000)
    };
    let what = if g.helicopters { "hostile helicopters" } else { "hostile" };
    let count = if g.count > 1 { format!(", {} contacts", g.count) } else { String::new() };
    format!(
        "group bearing {}, {} miles, {alt}, {}, {what}{count}",
        bearing_text(heading_of(g.pos - own)),
        miles(g.pos.distance(own)),
        aspect(g, own),
    )
}

/// The picture: how many groups, the nearest few.
pub fn picture(contacts: &[AwacsContact], own: DVec2, station: &str, me: &str) -> String {
    let gs = groups(contacts, own);
    let head = format!("{me}, {station}");
    match gs.len() {
        0 => format!("{head}, picture clean"),
        1 => format!("{head}, single {}", describe(&gs[0], own)),
        n => {
            let named: Vec<String> = gs
                .iter()
                .take(PICTURE_GROUPS)
                .zip(["nearest", "next", "third"])
                .map(|(g, which)| format!("{which} {}", describe(g, own)))
                .collect();
            format!("{head}, {n} groups. {}", named.join(". "))
        }
    }
}

/// The bogey dope: the nearest group.
pub fn bogey_dope(contacts: &[AwacsContact], own: DVec2, station: &str, me: &str) -> String {
    match groups(contacts, own).first() {
        Some(g) => format!("{me}, {station}, bogey dope, {}", describe(g, own)),
        None => format!("{me}, {station}, clean"),
    }
}

/// The nearest friendly field or carrier still open.
pub fn nearest_base(bases: &[crate::atc::Base], own: DVec2, station: &str, me: &str) -> String {
    let b = bases
        .iter()
        .filter(|b| b.open)
        .min_by(|a, b| a.pos.distance(own).total_cmp(&b.pos.distance(own)));
    match b {
        Some(b) => format!(
            "{me}, {station}, nearest friendly {} {}, bearing {}, {} miles",
            if b.carrier { "deck" } else { "field" },
            b.name,
            bearing_text(heading_of(b.pos - own)),
            miles(b.pos.distance(own)),
        ),
        None => format!("{me}, {station}, negative, no friendly field open"),
    }
}

/// The AWACS confirming the mission's primary (or secondary) target destroyed.
pub fn target_destroyed(station: &str, me: &str, primary: bool) -> String {
    let which = if primary { "primary" } else { "secondary" };
    format!("{me}, {station}, good effect, {which} target destroyed")
}

/// The AWACS seeing the player's kill go from its picture (`clean`: no hostile group left in
/// its reach).
pub fn splash(station: &str, me: &str, clean: bool) -> String {
    if clean {
        format!("{me}, {station}, splash one, picture clean")
    } else {
        format!("{me}, {station}, copy splash one")
    }
}

/// The AWACS's answer to a call for help: `aircraft` the fighters' type name, `base` the
/// field a scramble takes off from and its distance (metres) from the pilot.
pub fn reinforce_reply(
    reply: ReinforceReply,
    aircraft: &str,
    base: Option<(&str, f64)>,
    station: &str,
    me: &str,
) -> String {
    let head = format!("{me}, {station}");
    let fighters = |n: u8| match n {
        1 => format!("one {aircraft}"),
        2 => format!("a pair of {aircraft}"),
        n => format!("{n} {aircraft}"),
    };
    match reply {
        ReinforceReply::Scrambling { n, .. } => match base {
            Some((name, m)) => format!(
                "{head}, copy, {} scrambling from {name}, {} miles from you",
                fighters(n),
                miles(m)
            ),
            None => format!("{head}, copy, {} scrambling", fighters(n)),
        },
        ReinforceReply::Committing { n, km, .. } => format!(
            "{head}, copy, {} committing to you, {} miles out",
            fighters(n),
            miles(km as f64 * 1000.0)
        ),
        ReinforceReply::EnRoute => format!("{head}, help is already on the way"),
        ReinforceReply::Unable => format!("{head}, negative, no fighters available"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let text = bogey_dope(&[c(d, d, 19_600, 225.0)], own, "Magic", "Viper 1-1");
        assert_eq!(
            text,
            "Viper 1-1, Magic, bogey dope, group bearing 045, 32 miles, angels 20, hot, hostile"
        );
        // Flying away from him, low.
        let text = bogey_dope(&[c(0.0, -20_000.0, 300, 180.0)], own, "Magic", "Viper 1-1");
        assert!(text.ends_with("bearing 180, 11 miles, low, cold, hostile"), "{text}");
        assert_eq!(bogey_dope(&[], own, "Magic", "Viper 1-1"), "Viper 1-1, Magic, clean");
    }

    /// The picture counts the groups and names the nearest three.
    #[test]
    fn picture_names_the_nearest_groups() {
        let own = DVec2::ZERO;
        let cs: Vec<AwacsContact> =
            (1..=4).map(|k| c(0.0, k as f64 * 30_000.0, 10_000, 90.0)).collect();
        let text = picture(&cs, own, "Magic", "Viper 1-1");
        assert!(
            text.starts_with("Viper 1-1, Magic, 4 groups. nearest group bearing 360, 16 miles"),
            "{text}"
        );
        assert!(text.contains("third group bearing 360, 49 miles, angels 10, beam"), "{text}");
        assert!(!text.contains("65 miles"), "{text}");
        assert_eq!(picture(&[], own, "Magic", "Viper 1-1"), "Viper 1-1, Magic, picture clean");
    }

    #[test]
    fn help_replies() {
        let r = ReinforceReply::Scrambling { n: 2, spec: 21, from: 7 };
        assert_eq!(
            reinforce_reply(r, "F-15C", Some(("Incirlik", 74_000.0)), "Magic", "Viper 1-1"),
            "Viper 1-1, Magic, copy, a pair of F-15C scrambling from Incirlik, 40 miles from you"
        );
        let r = ReinforceReply::Committing { n: 1, spec: 22, km: 50 };
        assert_eq!(
            reinforce_reply(r, "F-16C", None, "Magic", "Viper 1-1"),
            "Viper 1-1, Magic, copy, one F-16C committing to you, 27 miles out"
        );
    }
}
