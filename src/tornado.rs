//! The Tornado's two seats. The weapon systems officer in the back works the same avionics as
//! the pilot on his own four displays: his hand controller slews the sensor of interest's
//! cursor (the ground map's, the air-to-air radar's, the pod), he locks what is under it,
//! steps the weapons and releases them, and fires the flares and chaff. With the pilot in the
//! back himself (the AI flying) all of that works as from the front seat. Another player in
//! the back has his own client's displays; what he does that only the pilot's simulation can
//! (the weapon's step, the release, a lock on an aircraft, the unlock) crosses in the crew's
//! panel (`CrewCmd::Panel`, as the F-14's): press counts and the aircraft he locked, which the
//! pilot's client acts on. His locks on the ground go as any gunner's designations
//! (`gunner::send_aim`).
//!
//! A newly selected weapon (in either seat) is named on the displays for a moment
//! (`MfdState::weapon_notice`), as on the F-14's TID.

use bevy::prelude::*;

use crate::aircraft::AircraftKind;
use crate::avionics::{LockRequest, Unlock};
use crate::input::{Action, ActionEvent};
use crate::intruder::crew::{Shared, crew_panel, share_step};
use crate::mfd::ContactRef;

/// Seconds a newly selected weapon stays named on the displays.
const NOTICE_SECS: f32 = 3.0;

pub struct TornadoPlugin;

impl Plugin for TornadoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TornadoPanel>().add_systems(
            Update,
            (share, back_seat, front_seat, weapon_notice, log)
                .chain()
                .after(crate::combat::CombatSystems)
                .run_if(in_state(crate::settings::AppState::Flight)),
        );
    }
}

/// What the crew shares: how often the back seat stepped the weapon, released, locked and
/// unlocked (counts that wrap), and the aircraft of his last lock (`tomcat::hook_code`).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TornadoPanel {
    pub selects: u8,
    pub releases: u8,
    pub locks: u8,
    pub unlocks: u8,
    pub target: u16,
}

impl TornadoPanel {
    /// In the crew's 16 bytes (`SharedPanel::bits`).
    pub fn pack(&self) -> [u8; 16] {
        let mut b = [0u8; 16];
        b[0] = self.selects;
        b[1] = self.releases;
        b[2] = self.locks;
        b[3] = self.unlocks;
        b[4..6].copy_from_slice(&self.target.to_le_bytes());
        b
    }

    pub fn unpack(&mut self, b: &[u8; 16]) {
        *self = Self {
            selects: b[0],
            releases: b[1],
            locks: b[2],
            unlocks: b[3],
            target: u16::from_le_bytes([b[4], b[5]]),
        };
    }
}

/// My place in a Tornado's crew of two players: true in the pilot's seat (my own aircraft,
/// another player behind me), false in another's back seat; None alone or elsewhere.
fn crewed(
    settings: &crate::settings::Settings,
    combat: Option<&crate::combat::Combat>,
) -> Option<bool> {
    let c = combat.filter(|_| settings.aircraft == AircraftKind::Tornado)?;
    let me = c.sim.active_pilot();
    let v = c.sim.crew_view(me)?;
    if v.owner == me { v.gunner.filter(|&g| g != me).map(|_| true) } else { Some(false) }
}

/// The crew's one panel: what I count goes to the server for the other seat, the other's
/// comes to mine. Alone aboard nothing is sent.
fn share(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    mut campaign: Option<ResMut<crate::campaign::ActiveCampaign>>,
    mut panel: ResMut<TornadoPanel>,
    mut state: Local<Shared>,
) {
    let crew = combat
        .as_deref()
        .filter(|_| settings.aircraft == AircraftKind::Tornado)
        .and_then(crew_panel);
    let (Some((me, shared)), Some(c)) = (crew, campaign.as_deref_mut()) else {
        *state = Shared::default();
        return;
    };
    let (take, send) = share_step(time.elapsed_secs(), me, shared, panel.pack(), &mut state);
    if let Some(bits) = take {
        panel.unpack(&bits);
    }
    if let Some(cmd) = send {
        c.actions.push(crate::campaign::Action::Crew(cmd));
    }
}

/// In another player's back seat: my weapon key, release, locks on aircraft and unlocks are
/// counted in the panel for his client to act on.
fn back_seat(
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    mut panel: ResMut<TornadoPanel>,
    mut actions: MessageReader<ActionEvent>,
    mut locks: MessageReader<LockRequest>,
    mut unlocks: MessageReader<Unlock>,
) {
    if crewed(&settings, combat.as_deref()) != Some(false) {
        actions.clear();
        locks.clear();
        unlocks.clear();
        return;
    }
    let mut p = *panel;
    for ActionEvent(a) in actions.read() {
        match a {
            Action::SelectWeapon => p.selects = p.selects.wrapping_add(1),
            Action::FireWeapon => p.releases = p.releases.wrapping_add(1),
            Action::ClearTarget => p.unlocks = p.unlocks.wrapping_add(1),
            _ => {}
        }
    }
    for LockRequest(target) in locks.read() {
        if matches!(target, ContactRef::Unit(_) | ContactRef::Pilot(_)) {
            p.target = crate::tomcat::hook_code(Some(*target));
            p.locks = p.locks.wrapping_add(1);
        }
    }
    for Unlock in unlocks.read() {
        p.unlocks = p.unlocks.wrapping_add(1);
    }
    if *panel != p {
        *panel = p;
    }
}

/// In my own Tornado with another player behind me: what he counted in the panel my client
/// does, as if I had pressed it.
fn front_seat(
    settings: Res<crate::settings::Settings>,
    mut combat: Option<ResMut<crate::combat::Combat>>,
    panel: Res<TornadoPanel>,
    mut last: Local<Option<TornadoPanel>>,
    mut actions: MessageWriter<ActionEvent>,
    mut locks: MessageWriter<LockRequest>,
) {
    if crewed(&settings, combat.as_deref()) != Some(true) {
        *last = None;
        return;
    }
    if let Some(old) = *last {
        if old.selects != panel.selects
            && let Some(c) = combat.as_deref_mut()
        {
            c.step_weapon();
        }
        if old.releases != panel.releases {
            actions.write(ActionEvent(Action::FireWeapon));
        }
        if old.locks != panel.locks
            && let Some(target) = crate::tomcat::hook_ref(panel.target)
        {
            locks.write(LockRequest(target));
        }
        if old.unlocks != panel.unlocks {
            actions.write(ActionEvent(Action::ClearTarget));
        }
    }
    *last = Some(*panel);
}

/// The displays' name for a selection: the weapon and its rounds, the gun.
pub fn notice_text(selected: Option<(i8, i8)>) -> String {
    match selected {
        None => "GUN".to_string(),
        Some((w, n)) => match crate::loadout::WEAPONS.get(w as usize) {
            Some((name, _)) => format!("{} {n}", name.to_uppercase()),
            None => format!("{n}"),
        },
    }
}

/// A newly selected weapon (in either seat, or by the AI pilot) is named on the Tornado's
/// displays for a moment.
fn weapon_notice(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    mut mfd: ResMut<crate::mfd::MfdState>,
    mut last: Local<Option<(Option<i8>, f32)>>,
) {
    let sel = combat
        .as_deref()
        .filter(|_| settings.aircraft == AircraftKind::Tornado)
        .map(|c| crate::tomcat::avionics::selection(&c.sim));
    let Some(sel) = sel else {
        *last = None;
        if mfd.weapon_notice.is_some() {
            mfd.weapon_notice = None;
        }
        return;
    };
    let kind = sel.map(|s| s.0);
    let now = time.elapsed_secs();
    let since = match *last {
        Some((k, at)) if k == kind => at,
        // The first look at it is no change.
        None => now - NOTICE_SECS,
        Some(_) => now,
    };
    *last = Some((kind, since));
    let notice = (now - since < NOTICE_SECS).then(|| notice_text(sel));
    if mfd.weapon_notice != notice {
        mfd.weapon_notice = notice;
    }
}

/// Test aid `SM89_TORNADO_LOG`: the crew's panel and the selection once a second.
fn log(
    time: Res<Time>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    panel: Res<TornadoPanel>,
    mfd: Res<crate::mfd::MfdState>,
    mut since: Local<f32>,
) {
    *since += time.delta_secs();
    if *since < 1.0 || settings.aircraft != AircraftKind::Tornado {
        return;
    }
    *since = 0.0;
    if std::env::var_os("SM89_TORNADO_LOG").is_some() {
        let c = combat.as_deref();
        eprintln!(
            "tornado panel {:?} seat={:?} weapon={:?} soi={:?} air={:?} ground={:?} gm_cursor={:?} fcr_cursor={:?} notice={:?}",
            *panel,
            crewed(&settings, c),
            c.map(|c| crate::tomcat::avionics::selection(&c.sim)),
            mfd.av.soi,
            c.map(|c| c.sim.targeting().air),
            c.map(|c| c.sim.targeting().ground),
            mfd.av.gm_cursor,
            mfd.av.fcr_cursor,
            mfd.weapon_notice,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_survives_its_sixteen_bytes() {
        let p = TornadoPanel { selects: 3, releases: 250, locks: 7, unlocks: 1, target: 0x803 };
        let mut q = TornadoPanel::default();
        q.unpack(&p.pack());
        assert_eq!(p, q);
    }
}
