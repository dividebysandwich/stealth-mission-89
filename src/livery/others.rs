//! The players' liveries in a coop game: this player's told to the others, theirs taken in.

use bevy::prelude::*;
use stealth_net::protocol::{LiveryChoice, LiveryNote, ToServer};
use stealth_net::server::LIVERY_RATE;

use super::shop::Paint;
use super::wardrobe::{Liveries, Pick};
use crate::net::{NetInbox, NetLink};

/// Seconds between two of this player's (the server drops more than it takes), so that the last
/// one always arrives.
const EVERY: f32 = 1.1 / LIVERY_RATE;

/// What was last told: the aircraft, the choice and its paint; and when.
#[derive(Default)]
pub struct Told(Option<(String, Pick, Option<u64>)>, f32);

pub(super) fn share(
    mut link: Option<ResMut<NetLink>>,
    mut inbox: ResMut<NetInbox>,
    mut liveries: ResMut<Liveries>,
    settings: Res<crate::settings::Settings>,
    console: Option<Res<crate::station::ConsoleUi>>,
    time: Res<Time<Real>>,
    mut told: Local<Told>,
) {
    let Some(link) = link.as_mut() else {
        if !liveries.others.is_empty() || told.0.is_some() {
            liveries.others.clear();
            *told = Told::default();
        }
        inbox.liveries.clear();
        return;
    };
    // (Another game than the last frame's.)
    if link.is_added() {
        liveries.others.clear();
        *told = Told::default();
    }
    let heard = match &mut **link {
        NetLink::Client(_) => std::mem::take(&mut inbox.liveries),
        NetLink::Host(server) => server.take_liveries(),
    };
    for (from, note) in heard {
        // (Checked by the server; again here.)
        if note.check() {
            liveries.others.insert(from.0, taken(note));
        }
    }
    let joined = match &**link {
        NetLink::Client(c) => c.id.is_some(),
        NetLink::Host(_) => true,
    };
    let now = time.elapsed_secs();
    // (In another's crew seat `Settings::aircraft` is that one's: his own is parked, still seen.)
    let kind = console.and_then(|c| c.parked_kind).unwrap_or(settings.aircraft);
    let Some(aircraft) = liveries.catalogue.type_of(kind.spec().model) else { return };
    if !joined || told.0.is_some() && now - told.1 < EVERY {
        return;
    }
    let pick = liveries.pick(aircraft);
    let own = matches!(pick, Pick::Own(_)).then(|| liveries.paint_of(aircraft, &pick)).flatten();
    let key = own.as_ref().map(|p| p.key());
    let new = |t: &(String, Pick, Option<u64>)| t.0 != aircraft || t.1 != pick || t.2 != key;
    if !told.0.as_ref().is_none_or(new) {
        return;
    }
    let choice = match (&pick, own) {
        (Pick::Unpainted, _) => LiveryChoice::Unpainted,
        (Pick::Game(id), _) => LiveryChoice::Game(id.clone()),
        (Pick::Own(_), Some(p)) => LiveryChoice::Own(p.livery.to_json()),
        _ => LiveryChoice::Automatic,
    };
    let note = LiveryNote { aircraft: aircraft.into(), choice };
    *told = Told(Some((aircraft.into(), pick, key)), now);
    match &mut **link {
        NetLink::Client(c) => c.send(&ToServer::Livery(note)),
        NetLink::Host(s) => s.livery(note),
    }
}

/// A player's choice, its paint made ready.
fn taken(note: LiveryNote) -> (String, Pick, Option<std::sync::Arc<Paint>>) {
    let (pick, paint) = match note.choice {
        LiveryChoice::Automatic => (Pick::Automatic, None),
        LiveryChoice::Unpainted => (Pick::Unpainted, None),
        LiveryChoice::Game(id) => (Pick::Game(id), None),
        LiveryChoice::Own(json) => match stealth_livery::Livery::from_json(&json) {
            Ok(l) => (Pick::Own(String::new()), Some(Paint::new(l))),
            Err(_) => (Pick::Automatic, None),
        },
    };
    (note.aircraft, pick, paint)
}
