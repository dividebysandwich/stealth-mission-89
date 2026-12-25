//! The gamey kill cues (the hit feedback option, `Settings::hit_feedback`, on by default):
//! when the player's weapon destroys something,
//!
//! - a soft two-note chime at once (`sfx_33_kill_confirm`, tools/gen_sfx.py), however far off
//!   the target: the system's confirmation, before the blast is heard;
//! - a line on the message panel (`player_notices`) with what it was and how many of its kind
//!   so far, SPLASH for an aircraft, KILL for the ground;
//! - a jolt: the view's shake (`shake.rs`), the force feedback stick's kick (`ffb.rs`), the VR
//!   controllers' buzz, the gamepads' rumble.
//!
//! The kills come from the kill calls (`kill_calls::OwnKill`), which take them from the
//! simulation's events.

use std::time::Duration;

use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
use stealth_i18n::ts;

use crate::combat::Victim;
use crate::kill_calls::OwnKill;
use crate::settings::AppState;

pub struct KillFeedbackPlugin;

impl Plugin for KillFeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KillFeedback>()
            .init_resource::<Jolt>()
            .add_systems(
                Update,
                (feedback.after(crate::kill_calls::KillCallsSet), buzz_hands)
                    .chain()
                    .run_if(in_state(AppState::Flight)),
            )
            .add_systems(
                OnExit(AppState::Flight),
                |mut k: ResMut<KillFeedback>, mut j: ResMut<Jolt>| {
                    *k = KillFeedback::default();
                    *j = Jolt::default();
                },
            );
    }
}

/// The kill chime's sound id (`sfx_33_kill_confirm.flac`).
pub const KILL_CHIME: u8 = 0x21;
/// The jolt: seconds it lasts, its strength (0..1: the stick's kick, the controllers' buzz),
/// the view shake's trauma, the gamepad's rumble.
const JOLT_SECS: f32 = 0.22;
const JOLT: f32 = 0.6;
const SHAKE: f32 = 0.18;
const RUMBLE: (f32, f32) = (0.55, 0.35);
/// Lines a frame's kills put on the panel at most (a cluster bomb's pass: the rest in the
/// tally).
const MAX_LINES: usize = 3;

/// The flight's kills so far: aircraft, on the ground.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct KillFeedback {
    pub air: u32,
    pub ground: u32,
}

/// A kill's jolt, for those that feel it: seconds left, and the view shake's trauma still to
/// take (`shake.rs` takes it once).
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct Jolt {
    pub left: f32,
    pub shake: f32,
}

impl Jolt {
    /// Its strength now (0..1): full, then dying away.
    pub fn strength(&self) -> f32 {
        JOLT * (self.left / JOLT_SECS).clamp(0.0, 1.0)
    }
}

/// A panel line for a kill: SPLASH or KILL, what it was, and from the second on how many of
/// its kind (aircraft, ground) so far (short: the panel is narrow).
fn line(air: bool, name: &str, tally: KillFeedback) -> String {
    let (word, n) =
        if air { (ts!("notice-splash"), tally.air) } else { (ts!("notice-kill"), tally.ground) };
    let what = if name.is_empty() { String::new() } else { format!(" {}", name.to_uppercase()) };
    let count = if n > 1 { format!("  #{n}") } else { String::new() };
    format!("{word}{what}{count}")
}

#[allow(clippy::too_many_arguments)]
fn feedback(
    time: Res<Time>,
    mut kills: MessageReader<OwnKill>,
    settings: Res<crate::settings::Settings>,
    combat: Option<Res<crate::combat::Combat>>,
    mut state: ResMut<KillFeedback>,
    mut jolt: ResMut<Jolt>,
    mut sounds: MessageWriter<crate::sound::PlaySound>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    mut rumble: MessageWriter<GamepadRumbleRequest>,
    gamepads: Query<Entity, With<Gamepad>>,
) {
    jolt.left = (jolt.left - time.delta_secs()).max(0.0);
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
    *jolt = Jolt { left: JOLT_SECS, shake: SHAKE };
    for gamepad in &gamepads {
        rumble.write(GamepadRumbleRequest::Add {
            gamepad,
            intensity: GamepadRumbleIntensity { strong_motor: RUMBLE.0, weak_motor: RUMBLE.1 },
            duration: Duration::from_secs_f32(JOLT_SECS),
        });
    }
}

/// The VR controllers buzz with the jolt.
fn buzz_hands(jolt: Res<Jolt>, hands: Option<ResMut<crate::cockpit3d::Hands>>) {
    let (Some(mut hands), true) = (hands, jolt.left > 0.0) else { return };
    let s = jolt.strength();
    for hand in &mut hands.hands {
        hand.haptic = hand.haptic.max(s);
    }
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

    #[test]
    fn the_jolt_dies_away() {
        let mut j = Jolt { left: JOLT_SECS, shake: 0.0 };
        assert_eq!(j.strength(), JOLT);
        j.left = JOLT_SECS / 2.0;
        assert!((j.strength() - JOLT / 2.0).abs() < 1e-6);
        j.left = 0.0;
        assert_eq!(j.strength(), 0.0);
    }
}
