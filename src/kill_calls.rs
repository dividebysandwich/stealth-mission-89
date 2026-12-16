//! The calls that confirm a kill: someone on the intercom or the radio saying the mission's
//! target is destroyed.
//!
//! - **The mission's target destroyed** (the simulation's delayed "target destroyed" cues,
//!   sounds 0x29 / 0x2A, which have no sample): said by the AI pilot when the player is in his
//!   back seat (a back-seater says it himself, `crew_wso`), else by the wingman, else by the
//!   AWACS.

use bevy::prelude::*;
use stealth_i18n::tf;

use crate::crew_orders::Role;
use crate::settings::AppState;
use crate::sound::PlaySound;

pub struct KillCallsPlugin;

impl Plugin for KillCallsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, objective_calls.run_if(in_state(AppState::Flight)));
    }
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
    mut msgs: ResMut<crate::hud::HudMessages>,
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
        Some(Caller::Crew(role)) => chatter.crew(&role.name(), tf!(id).to_string()),
        Some(Caller::Wing) => chatter.wing(tf!("radio-wing-callsign"), tf!(id).to_string()),
        Some(Caller::Awacs) => {
            let me_cs =
                crate::radio_menu::own_callsign(atc.as_deref(), &settings, campaign.as_deref(), me);
            let station = crate::awacs::station(sim);
            let text = crate::awacs::target_destroyed(station, &me_cs, primary);
            info!("AWACS {text}");
            if !atc.as_mut().is_some_and(|a| a.radio(station, text.clone(), None)) {
                msgs.show(text);
            }
        }
        None => {}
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
}
