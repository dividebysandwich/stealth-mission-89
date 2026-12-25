//! The calls that confirm a kill: someone on the intercom or the radio saying the mission's
//! target is destroyed.
//!
//! - **The mission's target destroyed** (the simulation's delayed "target destroyed" cues,
//!   sounds 0x29 / 0x2A, which have no sample): said by the AI pilot when the player is in his
//!   back seat (a back-seater says it himself, `crew_wso`), else by the wingman, else by the
//!   AWACS.
//! - **Anything else the player's weapons destroy**: the AI crewman on the intercom ("Splash
//!   one", "Good hits"), the wingman on the radio for an aircraft (for something on the ground
//!   too when there is no crewman to say it), and the AWACS a moment after an aircraft falls,
//!   with whether the picture is clean. Each once in a while, so a cluster bomb's pass or a
//!   gun's spray makes one call.
//!
//! Each of the player's kills also goes out as an `OwnKill` (`kill_feedback`).

use bevy::prelude::*;
use stealth_i18n::Text;

use crate::combat::Victim;
use crate::crew_orders::Role;
use crate::radio_text::english;
use crate::settings::AppState;
use crate::sound::PlaySound;

pub struct KillCallsPlugin;

impl Plugin for KillCallsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KillCalls>()
            .add_message::<OwnKill>()
            .add_systems(
                Update,
                (objective_calls, own_kill_calls)
                    .in_set(KillCallsSet)
                    .run_if(in_state(AppState::Flight)),
            )
            .add_systems(OnExit(AppState::Flight), |mut k: ResMut<KillCalls>| {
                *k = KillCalls::default()
            });
    }
}

/// The kill calls' systems (an `OwnKill` is written in them).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct KillCallsSet;

/// Something the player's weapon destroyed this frame.
#[derive(Message, Debug, Clone, Copy)]
pub struct OwnKill(pub Victim);

/// The topic of the crew's kill calls (`Chatter::may`): shared with the back-seater's own call
/// on the target he was told to engage (`crew_wso`), so one kill makes one call.
pub const CREW_KILL_TOPIC: &str = "crew-kill";
/// Seconds between the crew's kill calls, the wingman's (for an aircraft, for the ground), and
/// the AWACS's.
pub const CREW_KILL_EVERY: f64 = 6.0;
const WING_AIR_EVERY: f64 = 10.0;
const WING_GROUND_EVERY: f64 = 20.0;
const AWACS_EVERY: f64 = 20.0;
/// Seconds from an aircraft's fall to the AWACS's call (it sees the track go).
const AWACS_DELAY: f32 = 3.0;

/// The kill calls' state: how many were made (to vary the words), the AWACS's call to come.
#[derive(Resource, Default)]
struct KillCalls {
    made: u32,
    awacs_in: Option<f32>,
}

/// The simulation's delayed "primary / secondary target destroyed" cues.
const PRIMARY_CUE: u8 = 0x29;
const SECONDARY_CUE: u8 = 0x2A;

/// Who says a call: the crewman in the other seat, the wingman, or the AWACS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Caller {
    Crew(Role),
    Wing,
    Awacs,
}

/// Who confirms the mission's target: the back-seater has said so already (`crew_wso`).
fn objective_caller(crew: Option<Role>, wingman: bool) -> Option<Caller> {
    match crew {
        Some(Role::Pilot) => Some(Caller::Crew(Role::Pilot)),
        Some(_) => None,
        None if wingman => Some(Caller::Wing),
        None => Some(Caller::Awacs),
    }
}

/// The mission's target destroyed: said a while after the kill, as the simulation's cue asks.
#[allow(clippy::too_many_arguments)]
fn objective_calls(
    mut cues: MessageReader<PlaySound>,
    combat: Option<Res<crate::combat::Combat>>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mut atc: Option<ResMut<crate::atc::AtcState>>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
) {
    let primary = match cues.read().filter(|c| matches!(c.id, PRIMARY_CUE | SECONDARY_CUE)).last() {
        Some(c) => c.id == PRIMARY_CUE,
        None => return,
    };
    let Some(combat) = combat else { return };
    let sim = &combat.sim;
    let me = sim.active_pilot();
    let crew = crate::crew_orders::ai_crewman(settings.aircraft, manning.as_deref(), sim);
    let wingman = sim.wingman_of(me).is_some();
    let id = if primary { "crew-say-primary-destroyed" } else { "crew-say-secondary-destroyed" };
    match objective_caller(crew, wingman) {
        Some(Caller::Crew(role)) => chatter.crew(&role.name(), Text::new(id)),
        Some(Caller::Wing) => chatter.wing(&Text::new("radio-wing-callsign"), Text::new(id)),
        Some(Caller::Awacs) => {
            let me_cs =
                crate::radio_menu::own_callsign(atc.as_deref(), &settings, campaign.as_deref(), me);
            let station = crate::awacs::station(sim);
            let text = crate::awacs::target_destroyed(station, &me_cs, primary);
            info!("AWACS {}", english(&text));
            if !atc.as_mut().is_some_and(|a| a.radio(station, text.clone())) {
                notices.chat(station, &text.tr_in(settings.radio_language()), false);
            }
        }
        None => {}
    }
}

/// Whether a victim is one of the mission's targets (its own call: `objective_calls`,
/// `crew_wso`).
fn mission_target(slots: &[stealth_sim::TargetSlot; 2], victim: Victim) -> bool {
    match victim {
        Victim::Object(i) => slots.iter().any(|t| t.object >= 0 && t.object as usize == i),
        // The aircraft to shoot down is flight unit 0.
        Victim::Flight(0) => slots.iter().any(|t| (5..=8).contains(&t.mission_type)),
        _ => false,
    }
}

/// The crew's words for a kill: varied from one to the next.
fn crew_line(air: bool, made: u32) -> &'static str {
    match (air, made % 2) {
        (true, 0) => "crew-say-splash",
        (true, _) => "crew-say-good-kill",
        (false, 0) => "crew-say-good-hits",
        (false, _) => "crew-say-threat-destroyed",
    }
}

/// The player's own kills called: by the crewman, the wingman, the AWACS.
#[allow(clippy::too_many_arguments)]
fn own_kill_calls(
    time: Res<Time>,
    combat: Option<ResMut<crate::combat::Combat>>,
    settings: Res<crate::settings::Settings>,
    manning: Option<Res<crate::station::Manning>>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mut atc: Option<ResMut<crate::atc::AtcState>>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
    mut state: ResMut<KillCalls>,
    mut own: MessageWriter<OwnKill>,
) {
    let Some(mut combat) = combat else { return };
    let feed = std::mem::take(&mut combat.kill_feed);
    own.write_batch(feed.iter().map(|&v| OwnKill(v)));
    let sim = &combat.sim;
    let me = sim.active_pilot();
    if feed.iter().any(|v| matches!(v, Victim::Flight(_))) {
        state.awacs_in = Some(AWACS_DELAY);
    }
    let slots = sim.target_slots();
    let others: Vec<Victim> = feed.into_iter().filter(|&v| !mission_target(&slots, v)).collect();
    if !others.is_empty() {
        let air = others.iter().any(|v| matches!(v, Victim::Flight(_)));
        let crew = crate::crew_orders::ai_crewman(settings.aircraft, manning.as_deref(), sim);
        if let Some(role) = crew
            && chatter.may(CREW_KILL_TOPIC, CREW_KILL_EVERY)
        {
            chatter.crew(&role.name(), Text::new(crew_line(air, state.made)));
            state.made += 1;
        }
        if sim.wingman_of(me).is_some() {
            let call = if air {
                chatter.may("wing-kill-air", WING_AIR_EVERY).then_some("wing-say-splash")
            } else if crew.is_none() {
                chatter.may("wing-kill-ground", WING_GROUND_EVERY).then_some("wing-say-good-hits")
            } else {
                None
            };
            if let Some(id) = call {
                chatter.wing(&Text::new("radio-wing-callsign"), Text::new(id));
            }
        }
    }
    // The AWACS, once the track has gone from its picture.
    let Some(left) = state.awacs_in.map(|t| t - time.delta_secs()) else { return };
    state.awacs_in = (left > 0.0).then_some(left);
    if left > 0.0 || !chatter.may("awacs-splash", AWACS_EVERY) {
        return;
    }
    let (e, n) = sim.pilot_ground_m(me);
    let clean =
        crate::awacs::groups(&sim.awacs_contacts(), bevy::math::DVec2::new(e, n)).is_empty();
    let me_cs = crate::radio_menu::own_callsign(atc.as_deref(), &settings, campaign.as_deref(), me);
    let station = crate::awacs::station(sim);
    let text = crate::awacs::splash(station, &me_cs, clean);
    info!("AWACS {}", english(&text));
    if !atc.as_mut().is_some_and(|a| a.radio(station, text.clone())) {
        notices.chat(station, &text.tr_in(settings.radio_language()), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_target_confirmed_once_by_whoever_flies_along() {
        // The back-seater says it himself.
        assert_eq!(objective_caller(Some(Role::Wso), true), None);
        assert_eq!(objective_caller(Some(Role::Pilot), true), Some(Caller::Crew(Role::Pilot)));
        assert_eq!(objective_caller(None, true), Some(Caller::Wing));
        assert_eq!(objective_caller(None, false), Some(Caller::Awacs));
    }

    #[test]
    fn mission_targets_have_their_own_calls() {
        let slot = |mission_type, object| stealth_sim::TargetSlot {
            mission_type,
            object,
            ..Default::default()
        };
        let slots = [slot(2, 9), slot(1, -1)];
        assert!(mission_target(&slots, Victim::Object(9)));
        assert!(!mission_target(&slots, Victim::Object(10)));
        assert!(!mission_target(&slots, Victim::Flight(0)));
        let air = [slot(6, -1), slot(2, 4)];
        assert!(mission_target(&air, Victim::Flight(0)));
        assert!(!mission_target(&air, Victim::Flight(3)));
        assert!(!mission_target(&air, Victim::Unit(4)));
    }

    #[test]
    fn kill_calls_vary() {
        assert_ne!(crew_line(true, 0), crew_line(true, 1));
        assert_ne!(crew_line(false, 0), crew_line(false, 1));
        assert_eq!(crew_line(false, 2), crew_line(false, 0));
    }
}
