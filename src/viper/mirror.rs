//! What a ViperAce ICP's display shows (`ded_device` sends it): the flown aircraft's data
//! entry display as text (`PanelParams::icp_page`); between a campaign's sorties and at its
//! consoles the war's status (the day and time, both sides' materiel, the missions offered, the
//! friendly aircraft, the last event); in the menus the game's name.

use super::ded::{COLS, Ded, LINES};
use super::ded_device::DedOutput;
use crate::campaign::{ActiveCampaign, Phase};
use crate::settings::AppState;
use bevy::prelude::*;
use stealth_campaign::CampaignState;

/// The lines the last event has, from this one down.
const EVENT_LINE: usize = 3;
/// Seconds each part of an event longer than that shows.
const EVENT_SECONDS: f32 = 4.0;

/// In an aircraft: in flight, and not on a campaign's Ops screen or at one of its consoles.
pub(super) fn flying(state: Res<State<AppState>>, campaign: Option<Res<ActiveCampaign>>) -> bool {
    *state.get() == AppState::Flight
        && campaign.is_none_or(|c| matches!(c.phase, Phase::Sortie | Phase::Crew { .. }))
}

pub(super) fn flight(panel: crate::panel::PanelParams, mut out: ResMut<DedOutput>) {
    out.page = panel.icp_page();
}

/// The event shown (its time and text) and since when, so a new one starts at its beginning.
#[derive(Default)]
pub(super) struct Shown {
    event: Option<(f64, String)>,
    since: f32,
}

pub(super) fn status(
    campaign: Option<Res<ActiveCampaign>>,
    time: Res<Time<Real>>,
    mut shown: Local<Shown>,
    mut out: ResMut<DedOutput>,
) {
    let Some(c) = campaign else {
        let mut ded = Ded::default();
        ded.centre(2, "STEALTH MISSION 89");
        out.page = ded;
        return;
    };
    let state = c.state();
    let event = state.log.last().map(|e| (e.time, e.text.tr_flight()));
    let now = time.elapsed_secs();
    if shown.event != event {
        *shown = Shown { event, since: now };
    }
    let text = shown.event.as_ref().map_or("", |e| e.1.as_str());
    out.page = war(state, text, now - shown.since);
}

/// The campaign's status, its last event `text` shown for `seconds` so far.
fn war(s: &CampaignState, text: &str, seconds: f32) -> Ded {
    let mut ded = Ded::default();
    let hours = s.sky_hours();
    let minutes = (hours.rem_euclid(24.0) * 60.0) as u32;
    ded.put(0, 0, &format!("DAY {}", (hours / 24.0).floor() as i64 + 1));
    ded.right(0, COLS, &format!("{:02}:{:02}", minutes / 60, minutes % 60));
    match s.outcome {
        Some(o) if o.winner == stealth_campaign::Side::Blue => ded.centre(0, "WON"),
        Some(_) => ded.centre(0, "LOST"),
        None => {}
    }
    ded.put(1, 0, &format!("MAT {:.0}", s.blue.materiel.floor()));
    ded.right(1, COLS, &format!("RED {:.0}", s.red.materiel.floor()));
    ded.put(2, 0, &format!("MSN {}", s.board.len()));
    ded.right(2, COLS, &format!("FTR {} HEL {}", s.blue.fighters, s.blue.helicopters));
    let lines = wrap(&stealth_i18n::ascii_upper(text), COLS);
    let parts: Vec<_> = lines.chunks(LINES - EVENT_LINE).collect();
    if !parts.is_empty() {
        let part = (seconds / EVENT_SECONDS) as usize % parts.len();
        for (i, line) in parts[part].iter().enumerate() {
            ded.put(EVENT_LINE + i, 0, line);
        }
    }
    ded
}

/// `text` (ASCII) in lines of at most `cols` characters, broken between words (inside one only
/// if it is longer than a line).
fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for mut word in text.split_whitespace() {
        if let Some(last) = lines.last_mut()
            && last.len() + 1 + word.len() <= cols
        {
            last.push(' ');
            last.push_str(word);
            continue;
        }
        while word.len() > cols {
            let (head, tail) = word.split_at(cols);
            lines.push(head.to_string());
            word = tail;
        }
        lines.push(word.to_string());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_between_words() {
        assert_eq!(wrap("", 10), Vec::<String>::new());
        assert_eq!(wrap("SAM SITE  LOST AT KIEL", 10), ["SAM SITE", "LOST AT", "KIEL"]);
        assert_eq!(wrap("A ABCDEFGHIJKLM B", 10), ["A", "ABCDEFGHIJ", "KLM B"]);
    }

    /// The status page: the day and time, the materiel, the aircraft; a long event in parts.
    /// (`SM89_A6_PNG=<dir>` keeps its picture as the device takes it.)
    #[test]
    fn the_wars_status() {
        let data = crate::mission::MissionData::load().unwrap();
        let mut c = crate::campaign::quick::campaign(
            crate::campaign::quick::QuickStation::Patriot,
            "central_europe",
            1,
            1,
            Some(8),
            &crate::settings::Settings::from_args(),
            &data,
        )
        .unwrap();
        let s = &mut c.host_mut().unwrap().state;
        s.clock = 30.0 * 3600.0 / s.setup.sky_ratio as f64;
        s.blue.materiel = 1234.7;
        s.red.materiel = 987.0;
        (s.blue.fighters, s.blue.helicopters) = (24, 10);
        let event = "Enemy SA-6 site near Magdeburg destroyed by the friendly F-16 flight";
        let first = war(s, event, 0.0);
        assert_eq!(first.line(0), "DAY 2              14:00");
        assert_eq!(first.line(1), "MAT 1234         RED 987");
        assert!(first.line(2).ends_with("FTR 24 HEL 10"));
        assert_eq!(first.line(3).trim_end(), "ENEMY SA-6 SITE NEAR");
        assert_eq!(first.line(4).trim_end(), "MAGDEBURG DESTROYED BY");
        let second = war(s, event, EVENT_SECONDS);
        assert_eq!(second.line(3).trim_end(), "THE FRIENDLY F-16 FLIGHT");
        assert_eq!(second.line(4).trim_end(), "");
        assert_eq!(war(s, event, 2.0 * EVENT_SECONDS), first);
        let fonts = crate::font::Fonts::builtin();
        super::super::ded_device::preview(&first, &fonts, "icp_status");
    }
}
