//! The radio menu: the radio key (`\`) opens the stations to call on the cockpit's message
//! panel (`player_notices.rs`, on the screen and in the headset): 1 the AI wingmen, 2 the
//! AWACS, 3 the controllers (ATC); then 1 to 7 make one of that station's calls. The radio key
//! again (or a while without a call) closes it. A station is offered only while there is one
//! to answer (a wingman with the pilot or on his way, the ATC with its radio on), its key left
//! unused otherwise so the others keep theirs. "Engage SAMs" is there only while the wingman
//! carries anti-radiation missiles. The pilot's call is spoken over the radio (`atc.rs`'s
//! voices), and the answer after it, and shown on the HUD.
//!
//! A single mission's (or a career's) wingmen and fighters fly in this simulation; a
//! campaign's call goes to its host (`campaign::Action::Wing`, `Action::Reinforce`). The
//! AWACS's picture, bogey dope and nearest field are read off this simulation (`awacs.rs`).

use bevy::math::DVec2;
use bevy::prelude::*;
use stealth_i18n::tf;
use stealth_sim::awacs::ReinforceReply;
use stealth_sim::wingman::{Wing, WingCmd, WingReply};

use crate::atc::AtcRequest;
use crate::awacs::AwacsCall;
use crate::combat::Combat;
use crate::input::{Action, ActionEvent, InputBlock, InputSystemsSet, RADIO_KEYS, RadioCapture};
use crate::settings::AppState;

/// Seconds the menu stays open without a call.
const OPEN_SECS: f64 = 12.0;

pub struct RadioMenuPlugin;

impl Plugin for RadioMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RadioMenu>()
            .add_systems(
                PreUpdate,
                radio_menu
                    .after(InputSystemsSet)
                    .run_if(in_state(AppState::Flight))
                    .run_if(resource_exists::<Combat>),
            )
            .add_systems(
                Update,
                answers.run_if(in_state(AppState::Flight)).run_if(resource_exists::<Combat>),
            )
            .add_systems(OnExit(AppState::Flight), close);
    }
}

/// The stations on the menu's first page, on keys 1, 2, 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    Wingman,
    Awacs,
    Atc,
}

impl Station {
    pub const ALL: [Station; 3] = [Station::Wingman, Station::Awacs, Station::Atc];

    fn id(self) -> &'static str {
        match self {
            Station::Wingman => "radio-station-wingman",
            Station::Awacs => "radio-station-awacs",
            Station::Atc => "radio-station-atc",
        }
    }

    fn title_id(self) -> &'static str {
        match self {
            Station::Wingman => "radio-wing-title",
            Station::Awacs => "radio-awacs-title",
            Station::Atc => "radio-atc-title",
        }
    }

    /// Its calls on the menu.
    fn calls(self) -> usize {
        match self {
            Station::Wingman => WingCmd::ALL.len(),
            Station::Awacs => AwacsCall::ALL.len(),
            Station::Atc => AtcRequest::ALL.len(),
        }
    }

    fn call_id(self, k: usize) -> &'static str {
        match self {
            Station::Wingman => call_id(WingCmd::ALL[k]),
            Station::Awacs => AwacsCall::ALL[k].id(),
            Station::Atc => AtcRequest::ALL[k].id(),
        }
    }
}

/// The radio menu: open since when (real seconds), and the station picked (None: the
/// stations page).
#[derive(Resource, Default)]
pub struct RadioMenu {
    open: Option<f64>,
    station: Option<Station>,
    /// A script's call (`radio=n`: the wingman's call on key n; `radio=an` the AWACS's,
    /// `radio=tn` the ATC's: 10 + n, 20 + n), the menu open or not.
    pub script_pick: Option<u8>,
}

/// A call's message id (hud.ftl): the menu's line and what the pilot says.
pub fn call_id(cmd: WingCmd) -> &'static str {
    match cmd {
        WingCmd::Engage => "radio-wing-engage",
        WingCmd::Sams => "radio-wing-sams",
        WingCmd::Cover => "radio-wing-cover",
        WingCmd::Rejoin => "radio-wing-rejoin",
        WingCmd::Rtb => "radio-wing-rtb",
        WingCmd::Trail => "radio-wing-trail",
        WingCmd::Spread => "radio-wing-spread",
    }
}

/// Who can be called now.
#[derive(Debug, Clone, Copy, Default)]
struct Reach {
    /// The first wingman (None: not joined yet), and whether one flies with him or is coming.
    wing: Option<Wing>,
    wingman: bool,
    /// The ATC's radio is on.
    atc: bool,
}

impl Reach {
    fn offers(&self, station: Station) -> bool {
        match station {
            Station::Wingman => self.wingman,
            Station::Awacs => true,
            Station::Atc => self.atc,
        }
    }

    /// Whether the menu offers call `k` of `station`: SAMs only with anti-radiation missiles
    /// aboard.
    fn offers_call(&self, station: Station, k: usize) -> bool {
        k < station.calls()
            && (station != Station::Wingman
                || WingCmd::ALL[k] != WingCmd::Sams
                || self.wing.is_some_and(|w| w.harms > 0))
    }
}

/// The menu's lines: its title, then each station or call offered on its key.
fn lines(page: Option<Station>, reach: &Reach) -> Vec<String> {
    match page {
        None => {
            let mut out = vec![tf!("radio-menu-title").to_string()];
            for (k, &st) in Station::ALL.iter().enumerate() {
                if reach.offers(st) {
                    out.push(format!("{}  {}", k + 1, tf!(st.id())));
                }
            }
            out
        }
        Some(st) => {
            let mut out = vec![tf!(st.title_id()).to_string()];
            for k in 0..st.calls() {
                if reach.offers_call(st, k) {
                    out.push(format!("{}  {}", k + 1, tf!(st.call_id(k))));
                }
            }
            out
        }
    }
}

/// The pilot's callsign on the radio.
fn own_callsign(
    atc: Option<&crate::atc::AtcState>,
    settings: &crate::settings::Settings,
    campaign: Option<&crate::campaign::ActiveCampaign>,
    me: u8,
) -> String {
    if let Some(cs) = atc.and_then(|a| a.callsign()) {
        return cs.to_string();
    }
    let numbers = match campaign {
        Some(c) => c.callsign.unwrap_or((1, me + 1)),
        None => (1, 1),
    };
    crate::atc::callsign(settings.aircraft, numbers)
}

/// Opens and closes the menu, and makes the call picked on it.
#[allow(clippy::too_many_arguments)]
fn radio_menu(
    mut actions: MessageReader<ActionEvent>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    block: Res<InputBlock>,
    mut menu: ResMut<RadioMenu>,
    mut capture: ResMut<RadioCapture>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    mut combat: ResMut<Combat>,
    mut campaign: Option<ResMut<crate::campaign::ActiveCampaign>>,
    mut atc: Option<ResMut<crate::atc::AtcState>>,
    mut msgs: ResMut<crate::hud::HudMessages>,
    settings: Res<crate::settings::Settings>,
    places: (Option<Res<crate::mission::ActiveMission>>, Option<Res<crate::scenery::PapiSites>>),
) {
    let now = time.elapsed_secs_f64();
    let pressed = actions.read().any(|a| a.0 == Action::RadioMenu);
    if block.0 {
        menu.open = None;
    } else if pressed {
        menu.open = if menu.open.is_some() { None } else { Some(now) };
        menu.station = None;
    }
    if menu.open.is_some_and(|t| now - t > OPEN_SECS) {
        menu.open = None;
    }
    let me = combat.sim.active_pilot();
    let reach = Reach {
        wing: combat.sim.wing(me),
        wingman: combat.sim.wingman_of(me).is_some() || combat.sim.wingman_pending(me),
        atc: atc.as_ref().is_some_and(|a| a.callsign().is_some()),
    };
    let key = menu.open.and_then(|_| RADIO_KEYS.iter().position(|&k| keys.just_pressed(k)));
    // A script's call goes straight to its station.
    let scripted = menu.script_pick.take().and_then(|n| {
        let st = Station::ALL.get(n as usize / 10)?;
        Some((*st, (n as usize % 10).checked_sub(1)?))
    });
    let picked = match (menu.station, key) {
        (None, Some(k)) => {
            if let Some(&st) = Station::ALL.get(k).filter(|&&st| reach.offers(st)) {
                menu.station = Some(st);
                menu.open = Some(now);
            }
            None
        }
        (Some(st), Some(k)) => Some((st, k)),
        _ => None,
    };
    let picked =
        picked.or(scripted).filter(|&(st, k)| reach.offers(st) && reach.offers_call(st, k));
    if let Some((st, k)) = picked {
        menu.open = None;
        menu.station = None;
        let me_cs = own_callsign(atc.as_deref(), &settings, campaign.as_deref(), me);
        match st {
            Station::Wingman => {
                let cmd = WingCmd::ALL[k];
                // The pilot's call over the radio, then the wingman's answer (`answers`).
                let call = tf!(call_id(cmd)).to_string();
                if !atc.as_mut().is_some_and(|a| a.radio("", String::new(), Some(call.clone()))) {
                    msgs.show(call);
                }
                match campaign.as_deref_mut() {
                    Some(c) => c.actions.push(crate::campaign::Action::Wing(cmd)),
                    // Its answer comes with the simulation's next step (`answers`).
                    None => {
                        combat.sim.wing_command(me, cmd);
                    }
                }
            }
            Station::Awacs => {
                let call = AwacsCall::ALL[k];
                let station = crate::awacs::station(&combat.sim);
                let said = crate::awacs::pilot_call(call, station, &me_cs);
                let (e, n) = combat.sim.pilot_ground_m(me);
                let own = DVec2::new(e, n);
                let answer = match call {
                    AwacsCall::Picture => Some(crate::awacs::picture(
                        &combat.sim.awacs_contacts(),
                        own,
                        station,
                        &me_cs,
                    )),
                    AwacsCall::BogeyDope => Some(crate::awacs::bogey_dope(
                        &combat.sim.awacs_contacts(),
                        own,
                        station,
                        &me_cs,
                    )),
                    AwacsCall::NearestBase => {
                        let bases = crate::atc::bases(
                            &combat.sim,
                            places.0.as_deref(),
                            places.1.as_deref(),
                        );
                        Some(crate::awacs::nearest_base(&bases, own, station, &me_cs))
                    }
                    // Its answer comes with the simulation's next step (`answers`).
                    AwacsCall::Reinforce => {
                        match campaign.as_deref_mut() {
                            Some(c) => c.actions.push(crate::campaign::Action::Reinforce),
                            None => {
                                combat.sim.request_reinforcements(me);
                            }
                        }
                        None
                    }
                };
                info!("AWACS {said} / {answer:?}");
                let spoken = atc.as_mut().is_some_and(|a| {
                    a.radio("", String::new(), Some(said.clone()));
                    if let Some(text) = &answer {
                        a.radio(station, text.clone(), None);
                    }
                    true
                });
                if !spoken {
                    msgs.show(said);
                    if let Some(text) = answer {
                        msgs.show(text);
                    }
                }
            }
            Station::Atc => {
                if let Some(a) = atc.as_mut() {
                    a.request(AtcRequest::ALL[k]);
                }
            }
        }
    }
    let open = menu.open.is_some();
    if !open {
        menu.station = None;
    }
    if capture.0 != open {
        capture.0 = open;
    }
    let want = if open { lines(menu.station, &reach) } else { Vec::new() };
    if notices.menu != want {
        notices.menu = want;
    }
}

/// The wingman's and the AWACS's answers: spoken over the radio and shown on the HUD.
#[allow(clippy::too_many_arguments)]
fn answers(
    mut combat: ResMut<Combat>,
    mut atc: Option<ResMut<crate::atc::AtcState>>,
    mut msgs: ResMut<crate::hud::HudMessages>,
    settings: Res<crate::settings::Settings>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mission: Option<Res<crate::mission::ActiveMission>>,
) {
    let replies: Vec<WingReply> = std::mem::take(&mut combat.wing_replies);
    for reply in replies {
        let text = tf!(reply.id()).to_string();
        let from = tf!("radio-wing-callsign").to_string();
        if !atc.as_mut().is_some_and(|a| a.radio(&from, text.clone(), None)) {
            msgs.show(format!("{from}: {text}"));
        }
    }
    let replies: Vec<ReinforceReply> = std::mem::take(&mut combat.awacs_replies);
    for reply in replies {
        let sim = &combat.sim;
        let me = sim.active_pilot();
        let me_cs = own_callsign(atc.as_deref(), &settings, campaign.as_deref(), me);
        let station = crate::awacs::station(sim);
        let (aircraft, base) = match reply {
            ReinforceReply::Scrambling { spec, from, .. } => {
                let base = usize::try_from(from).ok().and_then(|id| {
                    let o = sim.objects().get(id)?;
                    let name = mission.as_ref().map(|m| crate::map_draw::object_name(&m.0, id))?;
                    let p = crate::sim_render::map_point(o.x as f64, o.y as f64, 0.0);
                    let (e, n) = sim.pilot_ground_m(me);
                    let m = DVec2::new(p.x, -p.z).distance(DVec2::new(e, n));
                    (!name.is_empty()).then_some((name, m))
                });
                (sim.aircraft_name(spec), base)
            }
            ReinforceReply::Committing { spec, .. } => (sim.aircraft_name(spec), None),
            _ => (String::new(), None),
        };
        let text = crate::awacs::reinforce_reply(
            reply,
            &aircraft,
            base.as_ref().map(|(n, m)| (n.as_str(), *m)),
            station,
            &me_cs,
        );
        info!("AWACS {text}");
        if !atc.as_mut().is_some_and(|a| a.radio(station, text.clone(), None)) {
            msgs.show(text);
        }
    }
}

fn close(
    mut menu: ResMut<RadioMenu>,
    mut capture: ResMut<RadioCapture>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
) {
    menu.open = None;
    menu.station = None;
    capture.0 = false;
    notices.menu.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Engage SAMs" is offered only with anti-radiation missiles aboard; the other calls keep
    /// their keys.
    #[test]
    fn sams_only_with_anti_radiation_missiles() {
        let none = Reach { wing: Some(Wing::default()), wingman: true, atc: true };
        let armed = Reach { wing: Some(Wing { harms: 2, ..default() }), ..none };
        let sams = WingCmd::ALL.iter().position(|&c| c == WingCmd::Sams).unwrap();
        assert!(!Reach { wing: None, ..none }.offers_call(Station::Wingman, sams));
        assert!(!none.offers_call(Station::Wingman, sams));
        assert!(armed.offers_call(Station::Wingman, sams));
        let shown = lines(Some(Station::Wingman), &none);
        assert_eq!(shown.len(), WingCmd::ALL.len());
        assert!(shown[2].starts_with("3 "), "{shown:?}");
    }

    /// The first page lists the stations there are to call, each on its own key.
    #[test]
    fn stations_page_lists_who_answers() {
        let all = Reach { wing: None, wingman: true, atc: true };
        assert_eq!(lines(None, &all).len(), 4);
        let alone = Reach { wing: None, wingman: false, atc: false };
        let shown = lines(None, &alone);
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert!(shown[1].starts_with("2 "), "{shown:?}");
        assert_eq!(lines(Some(Station::Awacs), &alone).len(), AwacsCall::ALL.len() + 1);
    }
}
