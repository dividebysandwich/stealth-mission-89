//! The aircrew's talk: the AI crew's calls on the intercom (the pilot flying for the player in
//! the other seat, the RIO, B/N, WSO or gunner working the back seat for him) and the
//! wingmen's on the radio, with the player's own calls to them. Each line goes onto the
//! cockpit's message panel (`player_notices.rs`), this player's only (nothing goes to the
//! others), and is said in the pilot's voice (`atc::speak_aircrew`: another of its speakers
//! than the player's), one after the other and between the controllers' calls (both wait while
//! the radio speaks).
//!
//! A call made again and again (a missile warning, a bandit's bearing) goes out once in its
//! while (`Chatter::once`).

use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;
use stealth_i18n::Text;

use crate::radio_text::english;
use crate::settings::AppState;

pub struct CrewChatterPlugin;

impl Plugin for CrewChatterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chatter>()
            .add_systems(Update, release.run_if(in_state(AppState::Flight)))
            .add_systems(OnExit(AppState::Flight), |mut c: ResMut<Chatter>| {
                *c = Chatter::default();
            });
    }
}

/// Who says a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The player (his own voice).
    Own,
    /// His AI crew on the intercom.
    Crew,
    /// A wingman on the radio.
    Wing,
}

/// Seconds before the player's call, before an answer to it on the intercom, and on the radio.
const OWN_DELAY: f32 = 0.3;
const CREW_DELAY: f32 = 0.9;
const WING_DELAY: f32 = 1.8;
/// Lines waiting: more and the oldest of the crew's go (stale news).
const MAX_QUEUE: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub from: Text,
    pub text: Text,
    pub kind: Kind,
    /// Seconds still to wait before it goes out.
    delay: f32,
}

/// The lines waiting to go out, and when each call made once in a while last went.
#[derive(Resource, Default)]
pub struct Chatter {
    queue: VecDeque<Line>,
    said: HashMap<String, f64>,
    /// Seconds of flight (the clock of `once`).
    clock: f64,
}

impl Chatter {
    /// The player's call (to his crew or his wingmen).
    pub fn own(&mut self, from: &Text, text: Text) {
        self.push(from, text, Kind::Own, OWN_DELAY);
    }

    /// A crewman's call on the intercom.
    pub fn crew(&mut self, from: &Text, text: Text) {
        self.push(from, text, Kind::Crew, CREW_DELAY);
    }

    /// A wingman's call on the radio.
    pub fn wing(&mut self, from: &Text, text: Text) {
        self.push(from, text, Kind::Wing, WING_DELAY);
    }

    /// A crewman's call about `topic`, unless one went less than `secs` ago: whether it is
    /// made.
    pub fn crew_once(&mut self, topic: &str, secs: f64, from: &Text, text: Text) -> bool {
        if !self.may(topic, secs) {
            return false;
        }
        self.crew(from, text);
        true
    }

    /// Whether a call about `topic` may go now (none less than `secs` ago); counts it made.
    pub fn may(&mut self, topic: &str, secs: f64) -> bool {
        if self.said.get(topic).is_some_and(|&t| self.clock - t < secs) {
            return false;
        }
        self.said.insert(topic.to_string(), self.clock);
        true
    }

    /// The lines waiting.
    #[cfg(test)]
    pub fn waiting(&self) -> impl Iterator<Item = &Line> {
        self.queue.iter()
    }

    fn push(&mut self, from: &Text, text: Text, kind: Kind, delay: f32) {
        self.queue.push_back(Line { from: from.clone(), text, kind, delay });
        while self.queue.len() > MAX_QUEUE {
            match self.queue.iter().position(|l| l.kind == Kind::Crew) {
                Some(i) => {
                    self.queue.remove(i);
                }
                None => {
                    self.queue.pop_front();
                }
            }
        }
    }

    /// Time passes (`dt` s); the next line if its turn has come (`hold`: the radio speaks,
    /// nothing goes).
    fn next(&mut self, dt: f32, hold: bool) -> Option<Line> {
        self.clock += dt as f64;
        if hold {
            return None;
        }
        let first = self.queue.front_mut()?;
        first.delay -= dt;
        if first.delay > 0.0 {
            return None;
        }
        self.queue.pop_front()
    }
}

/// The next line on the panel and in the pilot's voice, while the radio is free.
fn release(
    time: Res<Time>,
    mut chatter: ResMut<Chatter>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    settings: Res<crate::settings::Settings>,
    mut tts: Option<ResMut<crate::tts::Tts>>,
    mut sounds: MessageWriter<crate::sound::PlaySound>,
) {
    let hold = tts.as_ref().is_some_and(|t| t.busy());
    let Some(line) = chatter.next(time.delta_secs(), hold) else { return };
    let (from, text) = (english(&line.from), english(&line.text));
    info!("CREW {from}: {text}");
    let own = line.kind == Kind::Own;
    let lang = settings.radio_language();
    notices.chat(&line.from.tr_in(lang), &line.text.tr_in(lang), own);
    let spoken = tts.as_deref_mut().is_some_and(|tts| match line.kind {
        Kind::Own => {
            let call =
                crate::atc::Call { from: line.from.clone(), text: line.text.clone(), own: true };
            crate::atc::speak(tts, &settings, &call)
        }
        Kind::Crew | Kind::Wing => crate::atc::speak_aircrew(tts, &settings, &from, &text),
    });
    // Unspoken, the radio's loudspeaker clicks (the intercom does not).
    if !spoken && line.kind != Kind::Crew {
        sounds.write(crate::sound::PlaySound {
            id: crate::atc::RADIO_CLICK,
            priority: crate::sound::DIRECT,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_wait_their_turn_and_for_the_radio() {
        let mut c = Chatter::default();
        c.own(&Text::raw("Pilot"), Text::raw("Go low"));
        c.crew(&Text::raw("WSO"), Text::raw("Copy"));
        assert!(c.next(0.1, false).is_none());
        assert_eq!(c.next(0.3, false).map(|l| l.kind), Some(Kind::Own));
        // The radio speaks: the answer waits however long.
        assert!(c.next(5.0, true).is_none());
        assert!(c.next(0.5, false).is_none());
        assert_eq!(c.next(0.5, false).map(|l| l.text), Some(Text::raw("Copy")));
        assert!(c.next(1.0, false).is_none());
    }

    #[test]
    fn a_call_made_once_in_a_while() {
        let mut c = Chatter::default();
        let (rio, bandit) = (Text::raw("RIO"), Text::raw("Bandit"));
        assert!(c.crew_once("bandit", 30.0, &rio, bandit.clone()));
        assert!(!c.crew_once("bandit", 30.0, &rio, bandit.clone()));
        assert!(c.crew_once("spike", 30.0, &rio, Text::raw("Spike")));
        c.next(31.0, true);
        assert!(c.crew_once("bandit", 30.0, &rio, bandit));
    }

    #[test]
    fn too_many_lines_drop_the_crews_oldest() {
        let mut c = Chatter::default();
        c.crew(&Text::raw("RIO"), Text::raw("old news"));
        for k in 0..MAX_QUEUE {
            c.wing(&Text::raw("Two"), Text::raw(format!("{k}")));
        }
        assert_eq!(c.waiting().count(), MAX_QUEUE);
        assert!(c.waiting().all(|l| l.kind == Kind::Wing));
    }

    #[test]
    fn the_crew_never_speaks_with_the_players_speaker() {
        for speakers in 2..12 {
            for player in 0..speakers {
                for from in ["Two", "Three", "Four", "Pilot", "RIO", "WSO", "B/N", "Gunner"] {
                    let s = crate::atc::crew_speaker(from, player, speakers);
                    assert!(s < speakers && s != player, "{from} {player}/{speakers}");
                }
            }
        }
        assert_eq!(crate::atc::crew_speaker("Two", 0, 1), 0);
    }
}
