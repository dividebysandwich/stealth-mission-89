//! The radio menu: the radio key (`\`) opens the stations to call on the cockpit's message
//! panel (`player_notices.rs`, on the screen and in the headset): 1 the AI wingmen, 2 the
//! AWACS, 3 the controllers (ATC); then 1 to 9 and 0 make one of that station's calls. The radio key
//! again (or a while without a call) closes it. A station is offered only while there is one
//! to answer (a wingman with the pilot or on his way, the ATC with its radio on), its key left
//! unused otherwise so the others keep theirs. "Engage SAMs" is there only while the wingman
//! carries anti-radiation missiles. The pilot's call is spoken over the radio, and the answer
//! after it, and shown on the message panel: the AWACS's in the controllers' voice (`atc.rs`),
//! the wingman's in the pilot's (`crew_chatter.rs`).
//!
//! In VR the page is on a panel in the cockpit instead (`radio_panel.rs`), picked with a
//! fingertip and the trigger or a thumbstick; a tap of the radio button (push-to-talk, the right
//! thumbstick click by default) opens and closes it.
//!
//! A single mission's (or a career's) wingmen and fighters fly in this simulation; a
//! campaign's call goes to its host (`campaign::Action::Wing`, `Action::Reinforce`). The
//! AWACS's picture, bogey dope and nearest field are read off this simulation (`awacs.rs`).

use bevy::math::DVec2;
use bevy::prelude::*;
use stealth_i18n::{Language, Text, t_in};
use stealth_sim::awacs::ReinforceReply;
use stealth_sim::wingman::{Wing, WingCmd, WingReply};

use crate::atc::AtcRequest;
use crate::awacs::AwacsCall;
use crate::combat::Combat;
use crate::crew_orders::{CrewCall, Group, Item, Role};
use crate::input::{Action, ActionEvent, InputBlock, InputSystemsSet, RADIO_KEYS, RadioCapture};
use crate::radio_text::english;
use crate::settings::AppState;
use crate::voice_command::{Order, spoken as spoken_line};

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
                    .after(crate::radio_panel::PanelInput)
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

/// The stations on the menu's first page, on keys 1, 2, 3, 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    Wingman,
    Awacs,
    Atc,
    /// The AI in the other seat (`crew_orders`), on the intercom.
    Crew,
    /// The ground crew and their carts (`cold::GroundCrew`), on the ground.
    Ground,
}

impl Station {
    pub const ALL: [Station; 5] =
        [Station::Wingman, Station::Awacs, Station::Atc, Station::Crew, Station::Ground];

    fn id(self) -> &'static str {
        match self {
            Station::Wingman => "radio-station-wingman",
            Station::Awacs => "radio-station-awacs",
            Station::Atc => "radio-station-atc",
            Station::Crew => "radio-station-crew",
            Station::Ground => "radio-station-ground",
        }
    }

    fn title_id(self) -> &'static str {
        match self {
            Station::Wingman => "radio-wing-title",
            Station::Awacs => "radio-awacs-title",
            Station::Atc => "radio-atc-title",
            Station::Crew => "radio-station-crew",
            Station::Ground => "radio-station-ground",
        }
    }

    /// Its calls on the menu (the crew's are on its pages, `crew_orders::page`).
    pub(crate) fn calls(self) -> usize {
        match self {
            Station::Wingman => WingCmd::ALL.len(),
            Station::Awacs => AwacsCall::ALL.len(),
            Station::Atc => AtcRequest::ALL.len(),
            Station::Crew => 0,
            Station::Ground => crate::cold::GroundCall::ALL.len(),
        }
    }

    pub(crate) fn call_id(self, k: usize) -> &'static str {
        match self {
            Station::Wingman => call_id(WingCmd::ALL[k]),
            Station::Awacs => AwacsCall::ALL[k].id(),
            Station::Atc => AtcRequest::ALL[k].id(),
            Station::Crew => "",
            Station::Ground => crate::cold::GroundCall::ALL[k].id(),
        }
    }
}

/// The radio menu: open since when (real seconds), and the station picked (None: the
/// stations page).
#[derive(Resource, Default)]
pub struct RadioMenu {
    open: Option<f64>,
    station: Option<Station>,
    /// The crew station's sub-page.
    group: Option<Group>,
    /// A script's crew call (`crew=<name>`), the menu open or not.
    pub crew_pick: Option<CrewCall>,
    /// A script's call (`radio=n`: the wingman's call on key n; `radio=an` the AWACS's,
    /// `radio=tn` the ATC's: 10 + n, 20 + n), the menu open or not.
    pub script_pick: Option<u8>,
    /// A spoken order (`voice_command`): what it may be, the menu open or not.
    pub voice_pick: Option<Vec<Order>>,
    /// The crewman there is to order (the voice orders call him by name).
    pub crew: Option<Role>,
    /// The page open now (None: the menu is closed), for the VR panel (`radio_panel.rs`).
    pub shown: Option<Page>,
    /// What the VR panel chose this frame.
    pub panel_pick: Option<PanelPick>,
    /// The VR panel is being used (a fingertip on it, its thumbstick moved): the menu stays
    /// open.
    pub panel_busy: bool,
}

/// A choice on the VR panel (`radio_panel.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelPick {
    /// The entry on this key (0 for the radio's 1).
    Key(usize),
    /// The page before (on the stations page: close).
    Back,
    Close,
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
        WingCmd::Ground => "radio-wing-ground",
        WingCmd::Air => "radio-wing-air",
        WingCmd::Type => "radio-wing-type",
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
    /// The AI crewman in the other seat.
    crew: Option<Role>,
    /// The ground crew (an aircraft that starts on carts, on the ground and standing still).
    ground: bool,
}

impl Reach {
    fn offers(&self, station: Station) -> bool {
        match station {
            Station::Wingman => self.wingman,
            Station::Awacs => true,
            Station::Atc => self.atc,
            Station::Crew => self.crew.is_some(),
            Station::Ground => self.ground,
        }
    }

    /// Whether this order can be given now.
    fn can(&self, order: Order) -> bool {
        match order {
            Order::Call(st, k) => self.offers(st) && self.offers_call(st, k),
            Order::Crew(c) => self.crew.is_some_and(|r| c.for_role(r)),
            // (The game ignores a key the aircraft has no use for.)
            Order::Command(..) => true,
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

/// A page of the menu, as the message panel and the VR panel (`radio_panel.rs`) show it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Page {
    /// The title's message id; `caps`: a line of the page before (shown in capitals, without
    /// its "...").
    pub title: &'static str,
    pub caps: bool,
    /// The entries offered: their key (0 for the radio's 1) and message id.
    pub entries: Vec<(usize, &'static str)>,
    /// A station's page or a sub-page: BACK goes to the page before (on the stations page it
    /// closes the menu).
    pub sub: bool,
}

impl Page {
    /// The title in `lang` (`Settings::radio_language`).
    pub fn title_text(&self, lang: Language) -> String {
        let t = t_in!(lang, self.title);
        if self.caps { title(t) } else { t.to_string() }
    }
}

/// A page's title: a line of the page before, in capitals (without its "...").
fn title(label: &str) -> String {
    label.trim_end_matches(['.', '…', ' ']).to_uppercase()
}

/// The menu's page: its title, then each station or call offered on its key.
fn page(station: Option<Station>, group: Option<Group>, reach: &Reach) -> Option<Page> {
    match station {
        None => {
            let entries = Station::ALL
                .iter()
                .enumerate()
                .filter(|&(_, &st)| reach.offers(st))
                .map(|(k, &st)| match (st, reach.crew) {
                    (Station::Crew, Some(role)) => (k, role.name_id()),
                    _ => (k, st.id()),
                })
                .collect();
            Some(Page { title: "radio-menu-title", caps: false, entries, sub: false })
        }
        Some(Station::Crew) => {
            let role = reach.crew?;
            let title = match group {
                Some(g) => g.id(),
                None => role.name_id(),
            };
            let entries = crate::crew_orders::page(role, group)
                .into_iter()
                .enumerate()
                .filter_map(|(k, item)| match item? {
                    Item::Group(g) => Some((k, g.id())),
                    Item::Call(c) => Some((k, c.id())),
                })
                .collect();
            Some(Page { title, caps: true, entries, sub: true })
        }
        Some(st) => {
            let entries = (0..st.calls())
                .filter(|&k| reach.offers_call(st, k))
                .map(|k| (k, st.call_id(k)))
                .collect();
            Some(Page { title: st.title_id(), caps: false, entries, sub: true })
        }
    }
}

/// The menu's lines on the message panel: its title, then each entry on its key.
fn lines(
    lang: Language,
    station: Option<Station>,
    group: Option<Group>,
    reach: &Reach,
) -> Vec<String> {
    let Some(p) = page(station, group, reach) else { return Vec::new() };
    let mut out = vec![p.title_text(lang)];
    let entry = |&(k, id): &(usize, &str)| format!("{}  {}", key_digit(k), t_in!(lang, id));
    out.extend(p.entries.iter().map(entry));
    out
}

/// The digit on the key of entry `k` (the tenth is on 0).
pub(crate) fn key_digit(k: usize) -> usize {
    (k + 1) % 10
}

/// The pilot's callsign on the radio.
pub(crate) fn own_callsign(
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

/// Opens and closes the menu, makes the call picked on it, and presses a spoken command's
/// key.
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
    settings: Res<crate::settings::Settings>,
    places: (Option<Res<crate::mission::ActiveMission>>, Option<Res<crate::scenery::PapiSites>>),
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
    // (A writer of `ActionEvent` can't stand beside its reader above.)
    mut commands: Commands,
    (mut orders, manning, mut ground, player): (
        ResMut<crate::crew_orders::CrewOrders>,
        Option<Res<crate::station::Manning>>,
        ResMut<crate::cold::GroundCrew>,
        Query<&crate::flight::Aircraft, With<crate::flight::Player>>,
    ),
) {
    let now = time.elapsed_secs_f64();
    let pressed = actions.read().any(|a| a.0 == Action::RadioMenu);
    if block.0 {
        menu.open = None;
    } else if pressed {
        menu.open = if menu.open.is_some() { None } else { Some(now) };
        menu.station = None;
        menu.group = None;
    }
    // The VR panel: in use it keeps the menu open; its BACK goes up a page, its CLOSE closes.
    let panel = menu.panel_pick.take();
    if menu.open.is_some() && std::mem::take(&mut menu.panel_busy) {
        menu.open = Some(now);
    }
    match panel {
        Some(PanelPick::Back) if menu.group.is_some() => {
            menu.group = None;
            menu.open = Some(now);
        }
        Some(PanelPick::Back) if menu.station.is_some() => {
            menu.station = None;
            menu.open = Some(now);
        }
        Some(PanelPick::Back | PanelPick::Close) => menu.open = None,
        _ => {}
    }
    if menu.open.is_some_and(|t| now - t > OPEN_SECS) {
        menu.open = None;
    }
    let me = combat.sim.active_pilot();
    let reach = Reach {
        wing: combat.sim.wing(me),
        wingman: combat.sim.wingman_of(me).is_some() || combat.sim.wingman_pending(me),
        atc: atc.as_ref().is_some_and(|a| a.is_on_air()),
        crew: crate::crew_orders::ai_crewman(settings.aircraft, manning.as_deref(), &combat.sim),
        ground: crate::cold::needs_carts(settings.aircraft)
            && player.single().is_ok_and(|a| a.on_ground && a.ground_knots() < 1.0),
    };
    menu.crew = reach.crew;
    let key = menu.open.and_then(|_| {
        RADIO_KEYS.iter().position(|&k| keys.just_pressed(k)).or(match panel {
            Some(PanelPick::Key(k)) => Some(k),
            _ => None,
        })
    });
    // A script's call goes straight to its station.
    let scripted = menu.script_pick.take().and_then(|n| {
        let st = Station::ALL.get(n as usize / 10)?;
        // (Key 0 is the tenth.)
        Some((*st, (n as usize + 9) % 10))
    });
    let mut crew_call = menu.crew_pick.take();
    // A spoken order: the first of those it may be that can be given.
    let mut spoken = None;
    if let Some(orders) = menu.voice_pick.take() {
        match orders.iter().copied().find(|&o| reach.can(o)) {
            Some(Order::Crew(c)) => crew_call = Some(c),
            Some(Order::Call(st, k)) => spoken = Some((st, k)),
            Some(order @ Order::Command(action, _)) => {
                commands.write_message(ActionEvent(action));
                let lang = settings.radio_language();
                let said = order.lines(lang).next().unwrap_or_default();
                notices.voice_said(t_in!(lang, "vo-done", order = said.as_str()));
            }
            None => {
                if let Some(o) = orders.first() {
                    let lang = settings.radio_language();
                    let order = spoken_line(t_in!(lang, o.id()));
                    notices.voice_said(t_in!(lang, "vo-unavailable", order = order));
                }
            }
        }
    }
    let picked = match (menu.station, key) {
        (None, Some(k)) => {
            if let Some(&st) = Station::ALL.get(k).filter(|&&st| reach.offers(st)) {
                menu.station = Some(st);
                menu.group = None;
                menu.open = Some(now);
            }
            None
        }
        // The crew's pages: a sub-page, or a call.
        (Some(Station::Crew), Some(k)) => {
            let items = reach.crew.map(|r| crate::crew_orders::page(r, menu.group));
            match items.and_then(|i| i.get(k).copied().flatten()) {
                Some(Item::Group(g)) => {
                    menu.group = Some(g);
                    menu.open = Some(now);
                }
                Some(Item::Call(c)) => crew_call = Some(c),
                None => {}
            }
            None
        }
        (Some(st), Some(k)) => Some((st, k)),
        _ => None,
    };
    // A call to the crewman in the other seat: the player's on the intercom, then his answer
    // (`crew_orders`, `crew_wso`).
    if let (Some(c), Some(role)) = (crew_call, reach.crew)
        && c.for_role(role)
    {
        menu.open = None;
        menu.station = None;
        chatter.own(&crate::crew_orders::own_name(settings.aircraft, role), Text::new(c.id()));
        orders.pending.push(c);
    }
    if reach.crew.is_none() {
        orders.pending.clear();
    }
    let picked = picked
        .or(scripted)
        .or(spoken)
        .filter(|&(st, k)| reach.offers(st) && reach.offers_call(st, k));
    if let Some((st, k)) = picked {
        menu.open = None;
        menu.station = None;
        let me_cs = own_callsign(atc.as_deref(), &settings, campaign.as_deref(), me);
        match st {
            Station::Wingman => {
                let cmd = WingCmd::ALL[k];
                // The pilot's call over the radio, then the wingman's answer (`answers`).
                chatter.own(&Text::raw(&me_cs), Text::new(call_id(cmd)));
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
                info!("AWACS {} / {:?}", english(&said), answer.as_ref().map(english));
                // The call first, then the answer; with no radio to say them on (air traffic
                // control off), both written on the message panel.
                let spoken = atc.as_mut().is_some_and(|a| {
                    a.pilot(said.clone())
                        && answer.clone().is_none_or(|text| a.radio(station, text))
                });
                if !spoken {
                    let lang = settings.radio_language();
                    notices.chat(&me_cs, &said.tr_in(lang), true);
                    if let Some(text) = answer {
                        notices.chat(station, &text.tr_in(lang), false);
                    }
                }
            }
            Station::Atc => {
                if let Some(a) = atc.as_mut() {
                    a.request(AtcRequest::ALL[k]);
                }
            }
            Station::Crew => {}
            Station::Ground => {
                let call = crate::cold::GroundCall::ALL[k];
                chatter.own(&Text::raw(&me_cs), Text::new(call.id()));
                ground.call(call);
            }
        }
    }
    let open = menu.open.is_some();
    if !open {
        menu.station = None;
        menu.group = None;
    }
    if capture.0 != open {
        capture.0 = open;
    }
    let shown = if open { page(menu.station, menu.group, &reach) } else { None };
    if menu.shown != shown {
        menu.shown = shown;
    }
    // In VR the panel shows it (`radio_panel.rs`), the message panel not.
    let want = if open && !settings.vr {
        lines(settings.radio_language(), menu.station, menu.group, &reach)
    } else {
        Vec::new()
    };
    if notices.menu != want {
        notices.menu = want;
    }
}

/// The wingman's and the AWACS's answers: spoken over the radio and written on the message
/// panel.
#[allow(clippy::too_many_arguments)]
fn answers(
    mut combat: ResMut<Combat>,
    mut atc: Option<ResMut<crate::atc::AtcState>>,
    mut notices: ResMut<crate::player_notices::PlayerNotices>,
    settings: Res<crate::settings::Settings>,
    campaign: Option<Res<crate::campaign::ActiveCampaign>>,
    mission: Option<Res<crate::mission::ActiveMission>>,
    mut chatter: ResMut<crate::crew_chatter::Chatter>,
) {
    // The wingman's, in the pilot's voice (`crew_chatter`).
    let replies: Vec<WingReply> = std::mem::take(&mut combat.wing_replies);
    for reply in replies {
        chatter.wing(&Text::new("radio-wing-callsign"), Text::new(reply.id()));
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
        info!("AWACS {}", english(&text));
        if !atc.as_mut().is_some_and(|a| a.radio(station, text.clone())) {
            notices.chat(station, &text.tr_in(settings.radio_language()), false);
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
    menu.group = None;
    menu.shown = None;
    menu.panel_pick = None;
    menu.panel_busy = false;
    menu.voice_pick = None;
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
        let none = Reach {
            wing: Some(Wing::default()),
            wingman: true,
            atc: true,
            crew: None,
            ground: false,
        };
        let armed = Reach { wing: Some(Wing { harms: 2, ..default() }), ..none };
        let sams = WingCmd::ALL.iter().position(|&c| c == WingCmd::Sams).unwrap();
        assert!(!Reach { wing: None, ..none }.offers_call(Station::Wingman, sams));
        assert!(!none.offers_call(Station::Wingman, sams));
        assert!(armed.offers_call(Station::Wingman, sams));
        let shown = lines(Language::En, Some(Station::Wingman), None, &none);
        assert_eq!(shown.len(), WingCmd::ALL.len());
        assert!(shown[2].starts_with("3 "), "{shown:?}");
    }

    /// The menu is written in the language asked for, whatever the game's (`radio_in_english`).
    #[test]
    fn menu_written_in_the_radio_language() {
        let all = Reach { wing: None, wingman: true, atc: true, crew: None, ground: true };
        let english = lines(Language::En, Some(Station::Ground), None, &all);
        let french = lines(Language::Fr, Some(Station::Ground), None, &all);
        assert_eq!(english.len(), french.len());
        assert!(english.iter().zip(&french).all(|(e, f)| e != f), "{english:?} {french:?}");
        let mut settings = crate::settings::Settings::from_args();
        settings.radio_in_english = true;
        assert_eq!(settings.radio_language(), Language::En);
    }

    /// The first page lists the stations there are to call, each on its own key.
    #[test]
    fn stations_page_lists_who_answers() {
        let all =
            Reach { wing: None, wingman: true, atc: true, crew: Some(Role::Rio), ground: false };
        assert_eq!(lines(Language::En, None, None, &all).len(), 5);
        let alone = Reach { wing: None, wingman: false, atc: false, crew: None, ground: false };
        let shown = lines(Language::En, None, None, &alone);
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert!(shown[1].starts_with("2 "), "{shown:?}");
        assert_eq!(
            lines(Language::En, Some(Station::Awacs), None, &alone).len(),
            AwacsCall::ALL.len() + 1
        );
        // The ground crew on key 5, with its carts' calls.
        let carts = Reach { ground: true, ..alone };
        let shown = lines(Language::En, None, None, &carts);
        assert!(shown.last().is_some_and(|l| l.starts_with("5 ")), "{shown:?}");
        let calls = crate::cold::GroundCall::ALL.len();
        assert_eq!(lines(Language::En, Some(Station::Ground), None, &carts).len(), calls + 1);
    }

    /// The crew station is on key 4, its pages the crewman's: a jet's back-seater holds no
    /// fire (its key kept for "Resume"), the pilot's sub-pages list their calls.
    #[test]
    fn crew_pages() {
        let wso =
            Reach { wing: None, wingman: false, atc: false, crew: Some(Role::Wso), ground: false };
        let shown = lines(Language::En, None, None, &wso);
        assert_eq!(shown.len(), 3, "{shown:?}");
        assert!(shown[2].starts_with("4 "), "{shown:?}");
        let page = lines(Language::En, Some(Station::Crew), None, &wso);
        assert_eq!(page.len(), 6, "{page:?}");
        assert!(page[5].starts_with("6 "), "{page:?}");
        let pilot = Reach { crew: Some(Role::Pilot), ..wso };
        assert_eq!(lines(Language::En, Some(Station::Crew), None, &pilot).len(), 6);
        assert_eq!(
            lines(Language::En, Some(Station::Crew), Some(Group::Altitude), &pilot).len(),
            5
        );
        assert!(
            lines(Language::En, Some(Station::Crew), None, &Reach { crew: None, ..wso }).is_empty()
        );
    }
}
