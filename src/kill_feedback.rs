//! The gamey kill cues (the hit feedback option, `Settings::hit_feedback`, on by default):
//! when the player's weapon destroys something,
//!
//! - a soft two-note chime at once (`sfx_33_kill_confirm`, tools/gen_sfx.py), however far off
//!   the target: the system's confirmation, before the blast is heard;
//! - a line on the message panel (`player_notices`) with what it was and how many of its kind
//!   so far, SPLASH for an aircraft, KILL for the ground.
//!
//! The kills come from the kill calls (`kill_calls::OwnKill`), which take them from the
//! simulation's events.

use bevy::prelude::*;

use crate::combat::Victim;
use crate::kill_calls::OwnKill;
use crate::settings::AppState;

pub struct KillFeedbackPlugin;

impl Plugin for KillFeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KillFeedback>()
            .add_systems(
                Update,
                feedback.after(crate::kill_calls::KillCallsSet).run_if(in_state(AppState::Flight)),
            )
            .add_systems(OnExit(AppState::Flight), |mut k: ResMut<KillFeedback>| {
                *k = KillFeedback::default();
            });
    }
}

/// The kill chime's sound id (`sfx_33_kill_confirm.flac`).
pub const KILL_CHIME: u8 = 0x21;
/// Lines a frame's kills put on the panel at most (a cluster bomb's pass: the rest in the
/// tally).
const MAX_LINES: usize = 3;

/// The flight's kills so far: aircraft, on the ground.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct KillFeedback {
    pub air: u32,
    pub ground: u32,
}

/// A panel line for a kill: SPLASH or KILL, what it was, and from the second on how many of
/// its kind (aircraft, ground) so far (short: the panel is narrow).
fn line(air: bool, name: &str, tally: KillFeedback) -> String {
    let (word, n) = if air { ("SPLASH", tally.air) } else { ("KILL", tally.ground) };
    let what = if name.is_empty() { String::new() } else { format!(" {}", name.to_uppercase()) };
    let count = if n > 1 { format!("  #{n}") } else { String::new() };
    format!("{word}{what}{count}")
}

fn feedback(
    mut kills: MessageReader<OwnKill>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    mut state: ResMut<KillFeedback>,
    mut sounds: MessageWriter<crate::sound::PlaySound>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
) {
    let kills: Vec<Victim> = kills.read().map(|k| k.0).collect();
    if kills.is_empty() || !settings.hit_feedback {
        return;
    }
    let Some(combat) = combat else { return };
    let mut lines = Vec::new();
    for v in kills {
        let air = matches!(v, Victim::Flight(_));
        if air {
            state.air += 1;
        } else {
            state.ground += 1;
        }
        lines.push((air, combat.victim_name(v)));
    }
    // (Each line with the count as of its kill.)
    let mut tally = *state;
    let mut said = Vec::new();
    for (air, name) in lines.into_iter().rev() {
        said.push(line(air, &name, tally));
        if air {
            tally.air -= 1;
        } else {
            tally.ground -= 1;
        }
    }
    for l in said.into_iter().take(MAX_LINES).rev() {
        notices.push(l);
    }
    sounds.write(crate::sound::PlaySound { id: KILL_CHIME, priority: 2 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kill_lines_say_what_and_the_tally() {
        let tally = KillFeedback { air: 2, ground: 1 };
        assert_eq!(line(true, "MiG-29", tally), "SPLASH MIG-29  #2");
        assert_eq!(line(false, "SAM Radar", tally), "KILL SAM RADAR");
        assert_eq!(line(false, "", tally), "KILL");
    }
}
