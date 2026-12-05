//! IFF in the jets with an air-to-air radar (the F-14's AWG-9 has its own, `crate::awg9`): the
//! aircraft on the displays are UNKNOWN until interrogated. The IFF key (`Action::Iff`, the A/A
//! radar page's IFF button) asks every aircraft shown within the interrogator's reach ahead
//! (`REACH_M`, `REACH_AZ` off the nose); their answers (friend, or no answer: hostile) stay with
//! them while they are on the displays, and are lost with them.
//!
//! The other aircraft show what they are (`Contact::friendly`): they have nothing to ask with.

use bevy::prelude::*;

use crate::input::{Action, ActionEvent};
use crate::mfd::{ContactKind, ContactRef, Contacts, MfdCmd, MfdCommand, MfdState};

/// The interrogator's reach: 40 nautical miles, 60 degrees either side of the nose.
const REACH_M: f64 = 74_080.0;
const REACH_AZ: f64 = std::f64::consts::FRAC_PI_3;
/// Seconds the IFF button stays lit after a press.
const ASK_SECS: f32 = 1.5;

pub struct IffPlugin;

impl Plugin for IffPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Iff>()
            .add_systems(Update, keys.run_if(in_state(crate::settings::AppState::Flight)));
    }
}

#[derive(Resource, Default, Debug)]
pub struct Iff {
    /// The flown aircraft identifies its contacts by IFF (an A/A radar, the modern avionics,
    /// not the F-14).
    pub active: bool,
    /// The aircraft that answered (or not: false) an interrogation.
    identified: Vec<(ContactRef, bool)>,
    /// Asked, to be answered the next time the contacts are published.
    pending: bool,
    /// Seconds the interrogation's light stays on.
    asking: f32,
}

impl Iff {
    pub fn interrogate(&mut self) {
        self.pending = true;
        self.asking = ASK_SECS;
    }

    pub fn asking(&self) -> bool {
        self.asking > 0.0
    }

    /// What `r` answered, None if it was not asked since it came on the displays.
    pub fn identity(&self, r: ContactRef) -> Option<bool> {
        self.identified.iter().find(|i| i.0 == r).map(|i| i.1)
    }

    /// Sets every contact's `identity`: with IFF the aircraft's answers (an interrogation
    /// pending is answered now by those within reach of the aircraft at (`east`, `north`) wu
    /// heading `heading` radians from north), the identities of those gone forgotten; without
    /// IFF what they are.
    pub fn apply(&mut self, contacts: &mut Contacts, east: f64, north: f64, heading: f32) {
        let air = |k: &crate::mfd::Contact| {
            matches!(k.kind, ContactKind::Aircraft | ContactKind::Drone) && !k.own
        };
        if !self.active {
            self.identified.clear();
            self.pending = false;
            for k in &mut contacts.list {
                k.identity = Some(k.friendly);
            }
            return;
        }
        let shown: Vec<ContactRef> =
            contacts.list.iter().filter(|k| air(k) && k.seen).filter_map(|k| k.target).collect();
        self.identified.retain(|i| shown.contains(&i.0));
        if std::mem::take(&mut self.pending) {
            for k in contacts.list.iter().filter(|k| air(k) && k.seen) {
                let Some(r) = k.target else { continue };
                let (de, dn) =
                    ((k.east - east) * crate::world::WU, (k.north - north) * crate::world::WU);
                let off = (de.atan2(dn) - heading as f64 + std::f64::consts::PI)
                    .rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                if de.hypot(dn) <= REACH_M && off.abs() <= REACH_AZ {
                    self.identified.retain(|i| i.0 != r);
                    self.identified.push((r, k.friendly));
                }
            }
        }
        for k in &mut contacts.list {
            k.identity =
                if air(k) { k.target.and_then(|r| self.identity(r)) } else { Some(k.friendly) };
        }
    }
}

/// The IFF key and button: an interrogation (the F-14's: its IFF key on the AWG-9's panel).
#[allow(clippy::too_many_arguments)]
fn keys(
    mut actions: MessageReader<ActionEvent>,
    mut cmds: MessageReader<MfdCommand>,
    mut iff: ResMut<Iff>,
    mut mfd: ResMut<MfdState>,
    settings: Res<crate::settings::Settings>,
    time: Res<Time>,
    tomcat: Option<ResMut<crate::tomcat::TomcatPanel>>,
    mut msgs: ResMut<crate::hud::HudMessages>,
) {
    let f14 = settings.aircraft == crate::aircraft::AircraftKind::F14;
    let active = !f14 && mfd.modern && mfd.av.radar;
    if iff.active != active {
        iff.active = active;
    }
    iff.asking = (iff.asking - time.delta_secs()).max(0.0);
    let asked = actions.read().filter(|a| a.0 == Action::Iff).count()
        + cmds.read().filter(|c| c.0 == MfdCmd::Iff).count();
    if asked > 0 {
        if f14 {
            if let Some(mut panel) = tomcat {
                panel.press(crate::tomcat::Key::Iff);
            }
        } else if active {
            iff.interrogate();
            msgs.show(stealth_i18n::tf!("hud-iff"));
        }
    }
    let lit = iff.asking();
    if mfd.iff_asking != lit {
        mfd.iff_asking = lit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mfd::Contact;

    fn aircraft(i: usize, north: f64, friendly: bool) -> Contact {
        Contact {
            kind: ContactKind::Aircraft,
            east: 0.0,
            north,
            alt: 10000.0,
            heading: 0,
            friendly,
            identity: None,
            target: Some(ContactRef::Unit(i)),
            threat: None,
            seen: true,
            own: false,
            jammer: false,
            speed: 200.0,
        }
    }

    /// Unknown until asked; asked, friends and foes within reach answer and keep it while
    /// shown; one gone is forgotten; without IFF everything shows what it is.
    #[test]
    fn unknown_until_interrogated() {
        let wu = |m: f64| m / crate::world::WU;
        let mut contacts = Contacts::default();
        contacts.list = vec![
            aircraft(1, wu(20_000.0), true),
            aircraft(2, wu(30_000.0), false),
            aircraft(3, wu(200_000.0), false),
        ];
        let mut iff = Iff { active: true, ..default() };
        iff.apply(&mut contacts, 0.0, 0.0, 0.0);
        assert!(contacts.list.iter().all(|k| k.identity.is_none()));
        iff.interrogate();
        iff.apply(&mut contacts, 0.0, 0.0, 0.0);
        let ids: Vec<Option<bool>> = contacts.list.iter().map(|k| k.identity).collect();
        assert_eq!(ids, [Some(true), Some(false), None], "the far one is out of reach");
        // Behind the aircraft: out of the interrogator's cone.
        let mut behind = Iff { active: true, ..default() };
        behind.interrogate();
        behind.apply(&mut contacts, 0.0, 0.0, std::f32::consts::PI);
        assert!(contacts.list.iter().all(|k| k.identity.is_none()));
        // Gone from the displays: forgotten when it comes back.
        contacts.list[0].seen = false;
        iff.apply(&mut contacts, 0.0, 0.0, 0.0);
        contacts.list[0].seen = true;
        iff.apply(&mut contacts, 0.0, 0.0, 0.0);
        assert_eq!(contacts.list[0].identity, None);
        assert_eq!(contacts.list[1].identity, Some(false));
        iff.active = false;
        iff.apply(&mut contacts, 0.0, 0.0, 0.0);
        assert_eq!(contacts.list[2].identity, Some(false));
    }
}
