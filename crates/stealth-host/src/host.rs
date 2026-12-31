//! The campaign's authority: the campaign model driving one simulation for all its players
//! (the single-player game, a listen server or a dedicated server).
//!
//! The host does not own the simulation (the game keeps it with its renderer): every call
//! takes it. Every frame the simulation's events become campaign reports, and the campaign's
//! events are applied to the simulation. What the players have to know comes back as
//! [`HostEvent`]s; what the host's calls raised in the simulation itself (tiles destroyed and
//! repaired, rearming) is in [`Host::take_sim_events`].

use serde::{Deserialize, Serialize};
use stealth_campaign::weather::Forecast;
use stealth_campaign::{
    AiAirframe, Aircraft, CampaignEvent, CampaignSetup, CampaignState, Command, DefenceKind,
    DefenceStock, FighterTask, FragTarget, LeftCargo, MissionKind, Objective, PlaceId, PlayerId,
    Report, RoutePoint, Side, Sortie, SortieEnd, SortieRecord,
};
use stealth_i18n::{Text, text};
use stealth_mission::{GameData, Mission};
use stealth_sim::crew::{CrewCmd, Seat};
use stealth_sim::station::{SavedStock, StationCmd};
use stealth_sim::{PilotEvent, PlayerState, Sim, SimEvent, oflags};

use crate::glue::{self, side_of};
use crate::rules::Rules;

/// Seconds between the friendly aircraft's looks for enemy radars.
const SPOT_EVERY: f64 = 1.0;
/// A destroyed tile object this close (m) to a supply road's bridge span is that span; the
/// vehicles this close to its middle (m) go down with it (half the Kerch arch's 227 m, and a
/// little).
const ROAD_ARCH_MATCH: f64 = 100.0;
const ROAD_ARCH_FALL: f64 = 130.0;
/// The take-off formation of coop players on a runway (world units, ~0.49 m): the step back
/// between the rows and the columns' offset left and right of the centre line.
const STEP_BACK: i32 = 0x80;
const STEP_SIDE: i32 = 20;
/// Another aircraft this close to a place takes it.
const PLACE_TAKEN: i32 = 30;

/// A finished sortie for its pilot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Debrief {
    pub record: SortieRecord,
    /// How the flight ended.
    pub title: Text,
    /// What happened in the campaign meanwhile.
    pub news: Vec<Text>,
}

/// What the players have to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HostEvent {
    /// The campaign's news and changes (for everyone; `SortieStarted` and `ObjectiveAchieved`
    /// are about one player).
    Campaign(CampaignEvent),
    /// A player's sortie started: the start state for his flight model.
    SortieStarted { player: PlayerId, sortie: Sortie, start: PlayerState },
    SortieFinished {
        player: PlayerId,
        debrief: Debrief,
        /// The other players aboard at the end (his gunner, WSO, RIO): they get the debrief
        /// too.
        #[serde(default)]
        crew: Vec<PlayerId>,
    },
    /// A player came to a stop on a friendly runway (rearm, or end the sortie).
    Landed { player: PlayerId, base: usize },
}

/// The stores a player chose for a sortie: stations (weapon index, count; -1 empty) and the
/// one selected.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Stores {
    pub stations: Vec<(i32, i32)>,
    pub select: usize,
    /// The real F-117A's loadout (two bays, no cannon): taking an F-117A sortie only.
    #[serde(default)]
    pub realistic: bool,
}

/// What a save keeps of an AI aircraft in the air (`Host::state_to_save`): the simulation's
/// flight unit and record, and the ground munition it took off with.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HostAirborne {
    flight: stealth_sim::campaign::AirborneFlight,
    #[serde(default)]
    load: Option<stealth_campaign::Munition>,
}

pub struct Host {
    pub state: CampaignState,
    /// The campaign's own mission (its world is the theater's), the base of the sorties'.
    pub mission: Mission,
    pub rules: Rules,
    spot_timer: f64,
    started: bool,
    /// The sky: days since 1970 of the mission date, the theater's latitude.
    days: f64,
    lat: f64,
    /// The changing weather (none under a clear sky).
    forecast: Option<Forecast>,
    /// Events the host's own calls took from the simulation and did not use.
    leftover: Vec<PilotEvent>,
    /// Places with a Patriot battery placed in the simulation.
    patriots: Vec<PlaceId>,
    /// Seconds since the enemy's magazines were last refilled.
    pub(crate) magazine_timer: f64,
    /// The base each player came to a stop at in his sortie (his stores go back there).
    landed: Vec<(PlayerId, u16)>,
    /// The ground munition each AI strike aircraft (campaign tag) took off with.
    pub(crate) ground_loads: Vec<(u32, stealth_campaign::Munition)>,
    /// The missile strikes' launchers in the simulation (strike id, ground unit).
    launchers: Vec<(u32, usize)>,
    /// Reports the host's own calls raised, handed to the campaign with the next tick's.
    pending: Vec<Report>,
    /// The strategic facilities' buildings in the simulation (facility id, ground unit).
    pub(crate) facility_units: Vec<(u32, usize)>,
    /// The areas without fuel the simulation was given, the seconds since the air defence's
    /// power and fuel were looked at, and whether a facility changed meanwhile.
    pub(crate) dry: Vec<stealth_sim::ground::DryArea>,
    pub(crate) grid_timer: f64,
    pub(crate) grid_due: bool,
    /// The players whose sorties start on the apron (they taxi out), not lined up on the
    /// runway.
    apron: Vec<PlayerId>,
}

impl Host {
    /// A new campaign under `rules` (kept with it).
    pub fn new(setup: CampaignSetup, data: &GameData, rules: Rules) -> anyhow::Result<Self> {
        let mission = glue::base_mission(&setup, data)?;
        let mut state = CampaignState::new(setup, &mission.world);
        state.uid = crate::roster::new_uid(state.setup.seed);
        state.roster = mission.roster.clone();
        state.rules = Some(rules.into());
        crate::theater::set_classic_terrain(rules.classic_terrain);
        state.terrain = glue::terrain(&state.setup, data, rules.classic_terrain);
        Ok(Self::with_state(state, mission, rules))
    }

    /// A saved campaign, under the rules it was started with (an older save without them
    /// takes `rules` from now on).
    pub fn resume(mut state: CampaignState, data: &GameData, rules: Rules) -> anyhow::Result<Self> {
        let mission = glue::base_mission(&state.setup, data)?;
        // A save from before campaigns had a uid: its setup's, kept from now on.
        state.uid = state.roster_uid();
        state.roster = mission.roster.clone();
        let rules = state.rules.map_or(rules, Rules::from);
        state.rules = Some(rules.into());
        crate::theater::set_classic_terrain(rules.classic_terrain);
        state.terrain = glue::terrain(&state.setup, data, rules.classic_terrain);
        Ok(Self::with_state(state, mission, rules))
    }

    fn with_state(state: CampaignState, mission: Mission, rules: Rules) -> Self {
        let (y, m, d) = crate::sky::briefing_date(&mission.briefing.date);
        let days = crate::sky::days_from_civil(y, m, d) as f64;
        let lat = crate::sky::latitude(&state.setup.theater_code.to_ascii_lowercase());
        let forecast = Forecast::new(&state.setup);
        Self {
            state,
            mission,
            rules,
            spot_timer: 0.0,
            started: false,
            days,
            lat,
            forecast,
            leftover: Vec::new(),
            patriots: Vec::new(),
            magazine_timer: 0.0,
            landed: Vec::new(),
            ground_loads: Vec::new(),
            launchers: Vec::new(),
            pending: Vec::new(),
            facility_units: Vec::new(),
            dry: Vec::new(),
            grid_timer: 0.0,
            grid_due: true,
            apron: Vec::new(),
        }
    }

    /// Player `player`'s next sorties start on the apron of their base (`on`), else lined up on
    /// the runway.
    pub fn set_apron_start(&mut self, player: PlayerId, on: bool) {
        self.apron.retain(|&p| p != player);
        if on {
            self.apron.push(player);
        }
    }

    /// The base a player in a sortie came to a stop at.
    pub(crate) fn landed_at(&self, player: PlayerId) -> Option<u16> {
        self.landed.iter().find(|l| l.0 == player).map(|l| l.1)
    }

    /// Player `by`'s kill of `what` at map point (x, y), for his debrief: near the friendly or
    /// enemy place nearest it, and for one his weapon shot down, the weapon and how far he was
    /// from it then.
    fn kill_line(
        &self,
        sim: &Sim,
        what: impl Into<stealth_i18n::Arg>,
        (x, y): (i32, i32),
        by: u8,
        weapon: Option<i16>,
    ) -> Text {
        let d2 = |px: i32, py: i32| {
            (px - x) as i64 * (px - x) as i64 + (py - y) as i64 * (py - y) as i64
        };
        let place = self
            .state
            .places
            .iter()
            .min_by_key(|p| d2(p.x, p.y))
            .map_or(String::new(), |p| p.name.clone());
        let weapon = weapon
            .and_then(|w| sim.weapon_types().get(usize::try_from(w).ok()?))
            .map(|t| t.short_name.clone());
        let Some(weapon) = weapon else {
            return text!("ops-kill-near", what = what, place = place);
        };
        // His aircraft (world units: east, north) to the kill (map units: east, south).
        let p = sim.pilot_input(by);
        let (mx, my) = (p.x as f64 / 32.0, 0x8000 as f64 - p.y as f64 / 32.0);
        let m = (mx - x as f64).hypot(my - y as f64) * stealth_sim::aaa::M_PER_MAP;
        let km = (m / 1000.0).round() as i64;
        text!("ops-kill-weapon", what = what, place = place, weapon = weapon, km = km)
    }

    /// The supply road a destroyed tile object cuts: a bridge's span on it came down (its
    /// trucks on the span go down with it, those still to cross it turn back).
    fn road_cut_by(&self, sim: &mut Sim, t: &stealth_sim::TileDamage) -> Option<usize> {
        if t.shape & 0x100 == 0 {
            return None;
        }
        let net = self.state.road_net()?;
        let at = sim.tile_metres(t)?;
        let edge = net.arch_near((t.shape & 0xFF) as u8, at[0], at[1], ROAD_ARCH_MATCH)?;
        let (x, y, _) = net.edges[edge].arch?;
        sim.cut_supply([x, y], ROAD_ARCH_FALL);
        Some(edge)
    }

    /// The simulation for this campaign (the host's; a client's mirror is built the same way).
    pub fn new_sim(&self, data: &stealth_sim::SimData) -> Sim {
        let water = match self.state.terrain.0.clone() {
            Some(t) => stealth_sim::aaa::Water::new(move |x, y| t.is_water(x, y)),
            None => Default::default(),
        };
        Sim::with_water(data, &self.mission, self.rules.sim_options(), water)
    }

    /// The simulation is made to match the campaign (once, on the first frame).
    pub fn begin(&mut self, sim: &mut Sim) -> Vec<HostEvent> {
        if std::mem::replace(&mut self.started, true) {
            return Vec::new();
        }
        // (A save from before a captured place's lone SAM sites went with it.)
        self.state.overrun_sites();
        let world = self.state.world_state();
        for &(o, side) in &world.owners {
            sim.set_side(o as usize, side == Side::Blue, side == Side::Neutral);
        }
        for &o in &world.destroyed {
            sim.remove_object(o as usize);
        }
        for &o in &world.intel {
            sim.set_intel(o as usize, true);
        }
        sim.set_blue_garrison(self.state.garrison_extra());
        for p in &self.state.places {
            if p.owner != Side::Neutral {
                let blue = p.owner == Side::Blue;
                sim.place_defences(p.x, p.y, p.airfield.is_some(), blue);
                // The guns and armour it lost stay lost until the campaign replaces them.
                sim.wreck_defences(p.x, p.y, blue, p.guns_lost as usize);
                sim.wreck_armour(p.x, p.y, blue, p.armour_lost as usize);
            }
        }
        self.place_facilities(sim);
        // The supply roads' bridges brought down earlier stay down.
        if let Some(net) = self.state.road_net() {
            for &k in &self.state.cut_roads {
                if let Some((x, y, shape)) = net.edges.get(k).and_then(|e| e.arch) {
                    sim.wreck_tile_at(shape, [x, y]);
                }
            }
        }
        // The convoys go on from where they were; those that stopped stand there.
        for (id, side, units, route, moving) in self.state.convoys_to_place() {
            let garrison = sim.garrison_kinds(side == Side::Blue);
            let kinds = glue::convoy_kinds(id, side, &units, garrison);
            sim.spawn_convoy(id, side == Side::Blue, &kinds, &route);
            if !moving {
                sim.end_convoy(id);
            }
        }
        self.place_patriots(sim);
        for b in &self.state.batteries {
            sim.place_battery(b.x, b.y);
        }
        // The new sites the players supplied stand again.
        let built: Vec<(u32, stealth_campaign::DefenceKind, (i32, i32))> = self
            .state
            .deployments
            .iter()
            .filter(|d| d.built)
            .map(|d| (d.id, d.kind, d.unit_at()))
            .collect();
        for (id, kind, (x, y)) in built {
            // A launch site's launcher fires as its strikes say (by the site's id).
            if let Some(unit) = glue::place_site(sim, kind, x, y) {
                self.launchers.retain(|l| l.0 != id);
                self.launchers.push((id, unit));
                self.pending.push(Report::LauncherPlaced { strike: id, unit: unit as u32 });
            }
        }
        // The era's unit keeps it (a Hawk battery's radar for a Patriot's, an M163).
        let fielder = sim.fielder(true);
        let stocks: Vec<SavedStock> = self
            .state
            .defence_stock
            .iter()
            .map(|s| SavedStock {
                x: s.x,
                y: s.y,
                kind: fielder
                    .kind(glue::station_unit(s.kind))
                    .unwrap_or(glue::station_unit(s.kind)),
                stock: s.stock,
                stock2: s.stock2,
                stock3: s.stock3,
                stock4: s.stock4,
            })
            .collect();
        sim.restore_stocks(&stocks);
        if self.state.munitions_on() {
            sim.enable_magazines();
            sim.restore_site_magazines(&self.state.site_magazines);
            self.count_site_demand(sim);
        }
        sim.record_shells(true);
        // The AI's aircraft the save kept in the air fly on where they were.
        let mut restored = Vec::new();
        for saved in self.state.take_airborne() {
            let Ok(a) = serde_json::from_value::<HostAirborne>(saved.data) else { continue };
            if a.flight.flight.tag != saved.tag {
                continue;
            }
            sim.restore_flight(&a.flight);
            sim.set_cas_units(saved.tag, &glue::cas_units(&self.state, saved.tag));
            if let Some(m) = a.load {
                self.ground_loads.retain(|l| l.0 != saved.tag);
                self.ground_loads.push((saved.tag, m));
            }
            restored.push(saved.tag);
        }
        let events = self.state.after_load_keeping(&restored);
        self.apply(sim, events)
    }

    /// The campaign as it is to be saved: with the AI's aircraft in the air now (`sim`'s), so
    /// a load puts them back (`begin`).
    pub fn state_to_save(&self, sim: &Sim) -> CampaignState {
        let mut state = self.state.clone();
        state.airborne = sim
            .airborne_flights()
            .into_iter()
            .filter(|f| self.state.keeps_in_air(f.flight.tag))
            .filter_map(|flight| {
                let tag = flight.flight.tag;
                let load = self.ground_loads.iter().find(|l| l.0 == tag).map(|l| l.1);
                let data = serde_json::to_value(HostAirborne { flight, load }).ok()?;
                Some(stealth_campaign::SavedAirborne { tag, data })
            })
            .collect();
        state
    }

    /// Patriot batteries at the friendly airfields in the rear that have none yet (batteries
    /// stay where they are when the front moves on).
    fn place_patriots(&mut self, sim: &mut Sim) {
        for (place, x, y) in self.state.patriot_sites() {
            if !self.patriots.contains(&place) {
                self.patriots.push(place);
                sim.place_patriot(x, y);
            }
        }
    }

    pub fn started(&self) -> bool {
        self.started
    }

    /// A player joins (a slot and record by name): his id, a pilot of the simulation. None:
    /// every slot is taken by someone `busy` or flying.
    pub fn join(
        &mut self,
        sim: &mut Sim,
        name: &str,
        busy: impl Fn(PlayerId) -> bool,
    ) -> Option<PlayerId> {
        let id = self.state.join(name, stealth_sim::MAX_PILOTS, busy)?;
        sim.add_pilot(id.0);
        Some(id)
    }

    /// A player's sortie: a mission of the board from a friendly base (None: the offer's) in
    /// an aircraft with stores (None: the mission's).
    pub fn take_mission(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        offer: u32,
        base: Option<u16>,
        aircraft: Aircraft,
        stores: Option<Stores>,
    ) -> Result<Vec<HostEvent>, Text> {
        // His base must have the munitions he loads.
        let from = base.or_else(|| self.state.board.iter().find(|o| o.id == offer).map(|o| o.base));
        if let (Some(b), Some(s)) = (from, &stores)
            && self.state.sortie(player).is_none()
            && let Some(why) = self.stores_refusal(b, &s.stations)
        {
            return Err(why);
        }
        let realistic = stores.as_ref().is_some_and(|s| s.realistic);
        let events =
            self.state.apply(player, Command::TakeMission { offer, base, aircraft, realistic })?;
        // Off to fly: his console is unmanned.
        sim.leave_station(player.0);
        let out = self.apply(sim, events);
        self.load_stores(sim, &out, stores, true);
        Ok(out)
    }

    /// The player who just took a mission takes `n` AI wingmen of his aircraft along (at most
    /// `MAX_WINGMEN`): their stores (his, again) come out of his base's stock, and they take
    /// off with him (or join him once he is up).
    pub fn take_wingmen(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        aircraft: Aircraft,
        n: u8,
    ) -> Result<Vec<HostEvent>, Text> {
        let Some(base) = self.state.sortie(player).map(|s| s.base) else {
            return Err(stealth_i18n::text!("cl-wingman-no-sortie"));
        };
        for slot in 0..n.min(stealth_sim::wingman::MAX_WINGMEN) {
            let mut stores = sim.pilot_bays(player.0);
            self.draw_stores(base, &mut stores);
            sim.request_wingman_with(player.0, glue::ai_spec(aircraft), slot, stores);
        }
        Ok(Vec::new())
    }

    /// The stores of the sorties started in `out`: `stores`, else the mission's bays (out of
    /// the base's stock when `draw`).
    fn load_stores(
        &mut self,
        sim: &mut Sim,
        out: &[HostEvent],
        stores: Option<Stores>,
        draw: bool,
    ) {
        for e in out {
            if let HostEvent::SortieStarted { player, sortie, .. } = e {
                let mut st = match &stores {
                    Some(s) => s.clone(),
                    None => {
                        let m = glue::sortie_mission(&self.mission, &self.state, sortie);
                        Stores {
                            stations: m
                                .loadout
                                .bays
                                .iter()
                                .take(m.loadout.usable_bays)
                                .map(|b| (b.weapon as i32, b.count as i32))
                                .collect(),
                            select: 0,
                            realistic: sortie.realistic,
                        }
                    }
                };
                self.landed.retain(|l| l.0 != *player);
                if draw {
                    self.draw_stores(sortie.base, &mut st.stations);
                }
                sim.set_pilot_loadout(player.0, &st.stations, st.select);
            }
        }
    }

    /// A player calls in AI SEAD for an offer's place.
    pub fn request_support(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        offer: u32,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::RequestSupport { offer })?;
        Ok(self.apply(sim, events))
    }

    /// A player in the air takes an urgent mission instead of his own (the AWACS's divert).
    pub fn retask(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        offer: u32,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::Retask { offer })?;
        Ok(self.apply(sim, events))
    }

    /// A player orders an insertion against an enemy place.
    pub fn order_insertion(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        place: PlaceId,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::OrderInsertion { place })?;
        Ok(self.apply(sim, events))
    }

    /// A player designates a new air defence site with its helipad at (x, y): clear of the
    /// units on the ground, its cargo goes on the board.
    pub fn designate_site(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        x: i32,
        y: i32,
        kind: DefenceKind,
    ) -> Result<Vec<HostEvent>, Text> {
        if let Some(why) = self.state.deploy_refusal(x, y, kind, &glue::world_view(sim).units) {
            return Err(Text::raw(why));
        }
        let events = self.state.apply(player, Command::DesignateSite { x, y, kind })?;
        Ok(self.apply(sim, events))
    }

    /// A player frags a mission of his own: it goes on the board.
    pub fn frag(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        kind: MissionKind,
        target: FragTarget,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::Frag { kind, target })?;
        Ok(self.apply(sim, events))
    }

    /// A player orders `count` Tomahawks from the carrier group's escorts at `target`, for
    /// materiel: none without an Arleigh Burke in the group.
    pub fn order_tomahawks(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        target: FragTarget,
        count: u8,
    ) -> Result<Vec<HostEvent>, Text> {
        if self.state.tomahawk_refusal(Some(&target), count).is_none() && sim.burkes().is_empty() {
            return Err(stealth_i18n::text!("ce-tomahawk-no-ships"));
        }
        let events = self.state.apply(player, Command::OrderTomahawks { target, count })?;
        Ok(self.apply(sim, events))
    }

    /// A player takes back a frag of his nobody flies.
    pub fn cancel_frag(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        id: u32,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::CancelFrag { id })?;
        Ok(self.apply(sim, events))
    }

    /// A player fast-tracks new site `id` with materiel: it is built at once.
    pub fn fast_track_site(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        id: u32,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::FastTrackSite { id })?;
        Ok(self.apply(sim, events))
    }

    /// A player hooked the crate of load `leg` of new site `id` under his helicopter (his
    /// client saw the hover; near its base, it counts).
    pub fn hook_crate(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        id: u32,
        leg: u8,
    ) -> Result<Vec<HostEvent>, Text> {
        if let Some(why) = self.state.hook_refusal(player, id, leg, &glue::world_view(sim)) {
            return Err(Text::raw(why));
        }
        let events = self.state.apply(player, Command::HookCrate { id, leg })?;
        Ok(self.apply(sim, events))
    }

    /// A player set his crate down at (`east`, `north`) metres from its site's helipad.
    #[allow(clippy::too_many_arguments)]
    pub fn drop_crate(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        id: u32,
        leg: u8,
        east: f32,
        north: f32,
        heading: f32,
    ) -> Result<Vec<HostEvent>, Text> {
        let events =
            self.state.apply(player, Command::DropCrate { id, leg, east, north, heading })?;
        Ok(self.apply(sim, events))
    }

    /// A player joins the plan of an offer from a base, or leaves the plans (None).
    pub fn select(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        offer: Option<u32>,
        base: u16,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::Select { offer, base })?;
        Ok(self.apply(sim, events))
    }

    /// A player changes the base and route of the plan he is on.
    pub fn edit_plan(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        offer: u32,
        base: u16,
        route: Vec<RoutePoint>,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(player, Command::Plan { offer, base, route })?;
        Ok(self.apply(sim, events))
    }

    /// The planner of a plan shares his aircraft and stores with the others on it.
    pub fn share_loadout(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        offer: u32,
        aircraft: Aircraft,
        realistic: bool,
        stores: Vec<Option<u8>>,
    ) -> Result<Vec<HostEvent>, Text> {
        let cmd = Command::ShareLoadout { offer, aircraft, realistic, stores };
        let events = self.state.apply(player, cmd)?;
        Ok(self.apply(sim, events))
    }

    /// A player takes over aircraft `tag` of a friendly AI flight in the air, with stores
    /// (None: the mission's).
    pub fn take_control(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        tag: u32,
        stores: Option<Stores>,
        seat: Seat,
    ) -> Result<Vec<HostEvent>, Text> {
        if !sim.takeable(tag) {
            return Err(text!("ce-no-ai-aircraft"));
        }
        if seat == Seat::Gunner
            && !self.state.ai_mission_of_tag(tag).is_some_and(|m| m.gunner_seat())
        {
            return Err(text!("crew-no-such-seat"));
        }
        sim.leave_crew(player.0);
        let events = self.state.apply(player, Command::TakeControl { tag })?;
        // Off to fly: his console is unmanned.
        sim.leave_station(player.0);
        let out = self.apply(sim, events);
        // The aircraft was gone after all: no sortie.
        if !out.iter().any(|e| matches!(e, HostEvent::SortieStarted { .. })) {
            self.state.apply(player, Command::EndSortie { end: SortieEnd::Aborted }).ok();
            return Err(text!("ce-no-ai-aircraft"));
        }
        self.load_stores(sim, &out, stores, false);
        if seat == Seat::Gunner {
            sim.set_owner_seat(player.0, Seat::Gunner);
        }
        Ok(out)
    }

    /// A player's seat command (sitting at another's gunner's console, leaving it, moving
    /// seats in his own aircraft, the console itself).
    pub fn crew(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        cmd: CrewCmd,
    ) -> Result<Vec<HostEvent>, Text> {
        if let CrewCmd::Join { owner } = cmd {
            if self.state.sortie(player).is_some() {
                return Err(text!("ce-finish-sortie"));
            }
            // Off to the aircraft: his console is unmanned.
            sim.leave_station(player.0);
            sim.crew_command(player.0, cmd)?;
            return match self.state.apply(player, Command::JoinCrew { owner: PlayerId(owner) }) {
                Ok(events) => Ok(self.apply(sim, events)),
                Err(e) => {
                    sim.leave_crew(player.0);
                    Err(e)
                }
            };
        }
        sim.crew_command(player.0, cmd)?;
        Ok(Vec::new())
    }

    /// Player `from`'s aircraft goes on with `to` (his gunner) as its pilot, from the gunner's
    /// console with the AI flying; `from`'s sortie ends as handed over.
    fn hand_to_gunner(
        &mut self,
        sim: &mut Sim,
        from: PlayerId,
        to: PlayerId,
    ) -> Result<Vec<HostEvent>, Text> {
        let events = self.state.apply(from, Command::HandSortie { to })?;
        let mut out = self.apply(sim, events);
        let (ended, rest): (Vec<PilotEvent>, Vec<PilotEvent>) = self
            .take_sim_events(sim)
            .into_iter()
            .partition(|e| e.pilot == from.0 && matches!(e.event, SimEvent::SortieEnded(_)));
        self.leftover = rest;
        out.extend(self.tick(sim, 0.0, &ended));
        Ok(out)
    }

    /// The other player at player `player`'s gunner's console, while his aircraft is in the
    /// air (it goes on with him when `player` leaves it).
    fn gunner_aboard(&self, sim: &Sim, player: PlayerId) -> Option<PlayerId> {
        let g = sim.gunner_of(player.0)?;
        (sim.pilot_in_the_air(player.0) && self.state.sortie(PlayerId(g)).is_none())
            .then_some(PlayerId(g))
    }

    /// A player in the air leaves his aircraft to the AI: it flies his mission on, his sortie
    /// ends.
    pub fn leave_aircraft(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
    ) -> Result<Vec<HostEvent>, Text> {
        if self.state.sortie(player).is_none() || !sim.pilot_in_the_air(player.0) {
            return Err(text!("ce-not-in-the-air"));
        }
        // His gunner flies on with it.
        if let Some(g) = self.gunner_aboard(sim, player) {
            return self.hand_to_gunner(sim, player, g);
        }
        let events = self.state.apply(player, Command::LeaveAircraft)?;
        let mut out = self.apply(sim, events);
        // His sortie's end (the rest goes on to the players as usual).
        let (ended, rest): (Vec<PilotEvent>, Vec<PilotEvent>) = self
            .take_sim_events(sim)
            .into_iter()
            .partition(|e| e.pilot == player.0 && matches!(e.event, SimEvent::SortieEnded(_)));
        self.leftover = rest;
        out.extend(self.tick(sim, 0.0, &ended));
        Ok(out)
    }

    /// A player's sortie ends from outside (aborted, or his flight model's crash), with the
    /// simulation's outcome codes.
    pub fn end_sortie(&mut self, sim: &mut Sim, player: PlayerId, outcome: u8) -> Vec<HostEvent> {
        // Aborted in the air with a gunner aboard: the aircraft goes on with him.
        if outcome == 7
            && let Some(g) = self.gunner_aboard(sim, player)
            && let Ok(out) = self.hand_to_gunner(sim, player, g)
        {
            return out;
        }
        sim.end_sortie_pilot(player.0, outcome);
        let events = sim.take_pilot_events();
        self.tick(sim, 0.0, &events)
    }

    /// A player's command at an air defence console (manning one, leaving it, fighting it).
    pub fn station(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
        cmd: StationCmd,
    ) -> Result<Vec<HostEvent>, Text> {
        if matches!(cmd, StationCmd::Man { .. }) && self.state.sortie(player).is_some() {
            return Err(text!("ce-finish-sortie"));
        }
        if cmd == StationCmd::RequestResupply {
            return self.request_resupply(sim, player);
        }
        sim.station_command(player.0, cmd)?;
        Ok(Vec::new())
    }

    /// A player at an air defence console asks for a new stockpile for its unit: the request
    /// goes on the board.
    fn request_resupply(
        &mut self,
        sim: &mut Sim,
        player: PlayerId,
    ) -> Result<Vec<HostEvent>, Text> {
        let k = sim.station_of(player.0).ok_or_else(|| text!("st-not-at-a-console"))?.unit as usize;
        let u = sim.units()[k];
        let full = |s: i32, f: i32| s >= f;
        let d = sim.defence().ok_or_else(|| text!("st-no-campaign"))?;
        if full(sim.stockpile(k), stealth_sim::station::initial_stock(u.kind))
            && full(
                d.stock2.get(k).copied().unwrap_or(0),
                stealth_sim::station::initial_stock2(u.kind),
            )
            && full(
                d.stock3.get(k).copied().unwrap_or(0),
                stealth_sim::station::initial_stock3(u.kind),
            )
            && full(
                d.stock4.get(k).copied().unwrap_or(0),
                stealth_sim::station::initial_stock4(u.kind),
            )
        {
            return Err(text!("ce-stockpile-full"));
        }
        let kind = glue::defence_kind(u.kind).ok_or_else(|| text!("ce-nothing-to-resupply"))?;
        let cmd = Command::RequestResupply { aaa: k as u32, x: u.x, y: u.y, kind };
        let events = self.state.apply(player, cmd)?;
        Ok(self.apply(sim, events))
    }

    /// The friendly Patriot batteries, Gepards and drone command centers whose stockpile ran
    /// out (their own fire, or a player's at the console; a drone command center out of any
    /// kind of drone): a resupply is ordered for each.
    fn out_of_stock(&mut self, sim: &Sim) -> Vec<CampaignEvent> {
        use stealth_sim::aaa::GroundKind;
        let empty: Vec<(usize, stealth_sim::aaa::GroundUnit)> = (0..sim.units().len())
            .map(|k| (k, sim.units()[k]))
            .filter(|(k, u)| {
                let Some(d) = sim.defence() else { return false };
                // A unit placed this frame has no stock yet (not an empty one).
                let empty = |v: &Vec<i32>| v.get(*k).is_some_and(|&s| s <= 0);
                !u.destroyed
                    && sim.aaa_blue(*k)
                    && match u.kind {
                        GroundKind::PatriotRadar
                        | GroundKind::NasamsRadar
                        | GroundKind::HawkRadar
                        | GroundKind::Gepard
                        | GroundKind::M163
                        | GroundKind::Chaparral => empty(&d.stock),
                        GroundKind::DroneCenter => {
                            empty(&d.stock)
                                || empty(&d.stock2)
                                || empty(&d.stock3)
                                || empty(&d.stock4)
                        }
                        _ => false,
                    }
            })
            .collect();
        let mut events = Vec::new();
        for (k, u) in empty {
            let Some(kind) = glue::defence_kind(u.kind) else { continue };
            // Nothing at its base to bring: it waits for the base's cargo flight.
            if !self.can_resupply(sim, k) {
                continue;
            }
            events.extend(self.state.order_resupply(k as u32, u.x, u.y, kind));
        }
        events
    }

    /// `real` seconds of wall clock: the air defence's refills (they take real time whatever
    /// the time scale), and its stockpiles noted for the save.
    pub fn refills(&mut self, sim: &mut Sim, real: f32) {
        sim.tick_refills(real);
        let stocks: Vec<DefenceStock> = sim
            .saved_stocks()
            .into_iter()
            .filter_map(|s| {
                Some(DefenceStock {
                    x: s.x,
                    y: s.y,
                    kind: glue::defence_kind(s.kind)?,
                    stock: s.stock,
                    stock2: s.stock2,
                    stock3: s.stock3,
                    stock4: s.stock4,
                })
            })
            .collect();
        if !stocks.is_empty() && stocks != self.state.defence_stock {
            self.state.defence_stock = stocks;
        }
        let magazines = sim.site_magazines();
        if magazines != self.state.site_magazines {
            self.state.site_magazines = magazines;
        }
    }

    /// A player landed at a friendly base rearms and refuels (Err: the base is out of a
    /// munition he loads).
    pub fn rearm(&mut self, sim: &mut Sim, player: PlayerId, stores: &Stores) -> Result<(), Text> {
        self.rearm_stock(sim, player, &stores.stations)?;
        sim.rearm_pilot(player.0, &stores.stations);
        sim.set_pilot_loadout(player.0, &stores.stations, stores.select);
        let ev = sim.take_pilot_events();
        self.leftover.extend(ev);
        Ok(())
    }

    /// One frame: `dt` campaign seconds and the events of the simulation's steps since the
    /// last one.
    pub fn tick(&mut self, sim: &mut Sim, dt: f64, events: &[PilotEvent]) -> Vec<HostEvent> {
        let mut out = Vec::new();
        let mut reports = std::mem::take(&mut self.pending);
        let mut ended = Vec::new();
        for e in events {
            let player = PlayerId(e.pilot);
            // The missile strikes' launchers and missiles.
            match e.event {
                SimEvent::LauncherArrived { unit } => {
                    if let Some(&(strike, _)) = self.launchers.iter().find(|l| l.1 == unit) {
                        reports.push(Report::LauncherArrived { strike });
                    }
                }
                SimEvent::AaaDestroyed { unit, .. } => {
                    if let Some(&(strike, _)) = self.launchers.iter().find(|l| l.1 == unit) {
                        reports.push(Report::LauncherLost { strike });
                    }
                }
                SimEvent::StrikeMissilesAway { tag, .. } => {
                    reports.push(Report::MissilesAway { tag })
                }
                SimEvent::StrikeMissileImpact { tag, kills, .. } => {
                    reports.push(Report::MissileImpact { tag, kills })
                }
                _ => {}
            }
            match e.event {
                SimEvent::GroundDestroyed { object, by, .. } if object > 2 => {
                    reports.push(Report::ObjectDestroyed {
                        object: object as u16,
                        by: by.map(PlayerId),
                    });
                    if let (Some(by), Some(o)) = (by, sim.objects().get(object)) {
                        // (Its own name is its place's, most often.)
                        let what = match sim.sam_name(object) {
                            Some(sam) => text!("ops-kill-sam", sam = sam),
                            None => Text::raw(sim.object_kind_name(object)),
                        };
                        let line = self.kill_line(sim, what, (o.x, o.y), by, None);
                        reports.push(Report::Kill { by: PlayerId(by), line });
                    }
                }
                SimEvent::RunwayHit { object, weapon, closing, craters, mines, by } => {
                    reports.push(Report::RunwayHit {
                        object: object as u16,
                        weapon,
                        closing,
                        craters,
                        mines,
                        by: by.map(PlayerId),
                    });
                }
                SimEvent::CampaignFlightDestroyed { unit, tag, by, radar, weapon, .. } => {
                    let u = sim.flights().get(unit).copied().unwrap_or_default();
                    let blue = sim.campaign_flight(unit).is_some_and(|f| f.blue);
                    reports.push(Report::FlightDestroyed {
                        tag,
                        side: side_of(blue),
                        x: u.x,
                        y: u.y,
                        by: by.map(PlayerId),
                    });
                    if let Some(by) = by.filter(|_| unit < sim.flights().len()) {
                        let what = sim.aircraft_name(u.spec);
                        let line = self.kill_line(sim, what, (u.x, u.y), by, weapon);
                        reports.push(Report::Kill { by: PlayerId(by), line });
                    }
                    if let Some(aaa) = radar {
                        reports.push(Report::SamKill { aaa: aaa as u32, side: side_of(blue) });
                    }
                }
                SimEvent::CampaignFlightLanded { tag, x, y, .. } => {
                    reports.push(Report::FlightLanded { tag, x, y })
                }
                SimEvent::CampaignPhotographed { tag, .. } => {
                    reports.push(Report::Photographed { tag })
                }
                SimEvent::CampaignSubSunk { tag } => reports.push(Report::AiSubSunk { tag }),
                SimEvent::CampaignFlightDelivered { tag, .. } => {
                    reports.push(Report::SupplyDelivered { tag })
                }
                SimEvent::SupplyConvoyArrived { tag, trucks } => {
                    reports.push(Report::SupplyConvoyArrived { tag, trucks })
                }
                SimEvent::SupplyTurnedBack { tag, trucks } => {
                    reports.push(Report::SupplyTurnedBack { tag, trucks })
                }
                SimEvent::TileDestroyed(t) => {
                    if let Some(edge) = self.road_cut_by(sim, &t) {
                        reports.push(Report::RoadCut { edge });
                    }
                }
                SimEvent::ObjectiveDone { primary: true } => {
                    match self.state.sortie(player).map(|s| &s.offer.objective) {
                        Some(Objective::Recon { object, .. }) => {
                            reports.push(Report::PhotoTaken { player, object: *object });
                        }
                        Some(Objective::Asw { .. } | Objective::Barrier { .. }) => {
                            reports.push(Report::SubSunk { player })
                        }
                        Some(Objective::FleetDefence { .. }) => {
                            reports.push(Report::RaidBeaten { player })
                        }
                        Some(Objective::Insertion { .. }) => {
                            reports.push(Report::TroopsDropped { player })
                        }
                        _ => {}
                    }
                }
                SimEvent::AaaDestroyed { unit, by } => {
                    reports.push(Report::AaaDestroyed { index: unit as u32, by: by.map(PlayerId) });
                    if let (Some(by), Some(u)) = (by, sim.units().get(unit)) {
                        let (x, y) = u.map_xy();
                        let what = u.kind.name().to_string();
                        let line = self.kill_line(sim, what, (x as i32, y as i32), by, None);
                        reports.push(Report::Kill { by: PlayerId(by), line });
                    }
                }
                SimEvent::PilotDown { x, y } => reports.push(Report::PilotDown { player, x, y }),
                SimEvent::SortieEnded(end) => ended.push((player, end)),
                SimEvent::LandedAtBase { object } if self.state.sortie(player).is_some() => {
                    reports.push(Report::PlayerLanded { player, base: object as u16 });
                    self.landed.retain(|l| l.0 != player);
                    self.landed.push((player, object as u16));
                    out.push(HostEvent::Landed { player, base: object })
                }
                _ => {}
            }
        }
        // Enemy radars friendly aircraft pick up, once a second.
        self.spot_timer += dt;
        if self.spot_timer > SPOT_EVERY {
            self.spot_timer = 0.0;
            reports.extend(glue::spotted(&self.state, sim));
        }
        self.return_landed(sim);
        self.refill_magazines(sim, dt);
        let mut view = glue::world_view(sim);
        self.tag_facilities(&mut view);
        let events = self.state.tick(dt, &view, &reports);
        out.extend(self.apply(sim, events));
        let due = std::mem::take(&mut self.grid_due);
        self.apply_grid(sim, dt, due);
        let events = self.out_of_stock(sim);
        out.extend(self.apply(sim, events));
        for (player, e) in ended {
            let (end, title) = glue::sortie_end(&e);
            // Landed at a base: what he did not fire goes back into its stock.
            if end == SortieEnd::Landed
                && let Some(b) = self.landed_at(player)
            {
                let bays = sim.pilot_bays(player.0);
                self.return_stores(b, &bays);
            }
            self.landed.retain(|l| l.0 != player);
            let started = self.state.sortie(player).map_or(self.state.clock, |s| s.started);
            let crew: Vec<PlayerId> = sim
                .crew_of(player.0)
                .and_then(|(owner, _)| sim.crews().iter().find(|c| c.owner == owner).copied())
                .into_iter()
                .flat_map(|c| [c.owner, c.gunner.unwrap_or(c.owner)])
                .filter(|&p| p != player.0)
                .map(PlayerId)
                .collect();
            if let Ok(events) = self.state.apply(player, Command::EndSortie { end }) {
                for ev in events {
                    if let CampaignEvent::PlansChanged(_) = ev {
                        out.push(HostEvent::Campaign(ev));
                    } else if let CampaignEvent::SortieFinished { record, .. } = ev {
                        let news = self
                            .state
                            .log
                            .iter()
                            .filter(|l| l.time >= started)
                            .map(|l| l.text.clone())
                            .collect();
                        out.push(HostEvent::SortieFinished {
                            player,
                            debrief: Debrief { record, title: text!(title), news },
                            crew: crew.clone(),
                        });
                    }
                }
            }
        }
        if self.rules.continuous_time {
            let hours = self.state.sky_hours();
            sim.set_visual_light(Some(crate::sky::visual_light(self.days, hours, self.lat)));
        } else {
            sim.set_visual_light(None);
        }
        if let Some(f) = &mut self.forecast {
            sim.set_weather(f.at(self.state.clock).weather);
        }
        // The friendly places' search radars, on the side's air picture.
        let radars: Vec<(i32, i32)> = self
            .state
            .places
            .iter()
            .filter(|p| p.owner == Side::Blue)
            .map(|p| (p.x, p.y))
            .collect();
        sim.set_place_radars(radars);
        out
    }

    /// The events the host's own calls raised in the simulation (tiles destroyed and
    /// repaired, rearming): the caller hands them on like a step's.
    pub fn take_sim_events(&mut self, sim: &mut Sim) -> Vec<PilotEvent> {
        let mut ev = std::mem::take(&mut self.leftover);
        ev.extend(sim.take_pilot_events());
        ev
    }

    /// Applies the campaign's events to the simulation.
    fn apply(&mut self, sim: &mut Sim, events: Vec<CampaignEvent>) -> Vec<HostEvent> {
        let mut out = Vec::new();
        for e in events {
            self.facility_event(sim, &e);
            match &e {
                CampaignEvent::LauncherDeploy { strike, missile, from, to, blue, fixed } => {
                    // A launch site's launcher still loaded fires this salvo.
                    let loaded = *fixed
                        && self
                            .launchers
                            .iter()
                            .find(|l| l.0 == *strike)
                            .is_some_and(|&(_, u)| sim.launcher_loaded(u));
                    if !loaded {
                        let kind = glue::launcher_kind(*missile);
                        let unit = sim.spawn_launcher(kind, *from, *to, *blue, *fixed);
                        self.launchers.retain(|l| l.0 != *strike);
                        self.launchers.push((*strike, unit));
                        self.pending
                            .push(Report::LauncherPlaced { strike: *strike, unit: unit as u32 });
                    }
                }
                CampaignEvent::LauncherFire { strike, missile, aims, tag } => {
                    let aims: Vec<((i32, i32), Option<usize>)> =
                        aims.iter().map(|&(p, o)| (p, o.map(usize::from))).collect();
                    let unit = self.launchers.iter().find(|l| l.0 == *strike).map(|l| l.1);
                    let kind = glue::sim_missile(*missile);
                    // A carrier group's Tomahawks rise from its escorts' launch cells.
                    let fired =
                        if *missile == stealth_campaign::missile_strikes::StrikeMissile::Tomahawk {
                            sim.fire_vls(kind, &aims, *tag)
                        } else {
                            unit.map_or(0, |u| sim.fire_launcher(u, kind, &aims, *tag))
                        };
                    if fired == 0 {
                        self.pending.push(Report::LauncherLost { strike: *strike });
                    }
                }
                CampaignEvent::CarrierLaunched { missile, base, launch, aims, tag, .. } => {
                    let mut salvo = stealth_sim::strike_missiles::Salvo {
                        kind: glue::sim_missile(*missile),
                        count: aims.len().min(6) as u8,
                        tag: *tag,
                        ..Default::default()
                    };
                    for (k, &(p, o)) in aims.iter().take(6).enumerate() {
                        salvo.aims[k] = p;
                        salvo.objects[k] = o;
                    }
                    let blue = salvo.kind.blue();
                    sim.spawn_missile_carrier(*base as usize, *launch, salvo, blue);
                }
                CampaignEvent::InsertionLaunched { from, target, tags, side, .. } => {
                    let blue = *side == Side::Blue;
                    for (n, &tag) in tags.iter().enumerate() {
                        sim.spawn_insertion_for(*from as usize, *target as usize, tag, n, blue);
                    }
                }
                CampaignEvent::RaidLaunched { from, target, tags, side, drones, sam, .. } => {
                    let base = *from;
                    let (from, target) = (*from as usize, *target as usize);
                    let blue = *side == Side::Blue;
                    for &tag in tags {
                        let i = if let Some(aaa) = *sam {
                            sim.spawn_sead(from, aaa as usize, tag, blue)
                        } else if *drones {
                            sim.spawn_drone(from, target, tag, blue)
                        } else {
                            sim.spawn_striker(from, target, tag, blue)
                        };
                        self.arm_from_stock(sim, i, *side, base);
                    }
                }
                CampaignEvent::CargoPlaneLaunched { from, to, side, tag, .. } => {
                    sim.spawn_transport(*from as usize, *to as usize, *tag, *side == Side::Blue);
                }
                CampaignEvent::LaunchAwacs { tag, side, from, x, y } => {
                    sim.spawn_awacs(*from as usize, *x, *y, *tag, *side == Side::Blue);
                }
                CampaignEvent::Recall { tag } => sim.recall_flight(*tag),
                CampaignEvent::AiMissionLaunched { id, side, from, airframe, target, tags } => {
                    let from = *from as usize;
                    let spec = match *airframe {
                        AiAirframe::Blue(a) => glue::ai_spec(a),
                        AiAirframe::Red(job) => {
                            let to = glue::ai_target_point(&self.state, *target);
                            sim.red_type(glue::red_type(job), from, to)
                        }
                    };
                    for &tag in tags {
                        let task = glue::ai_task(*target);
                        let i = sim.spawn_ai_mission(from, spec, task, tag, *side == Side::Blue);
                        sim.set_cas_units(tag, &glue::cas_units(&self.state, tag));
                        self.arm_from_stock(sim, i, *side, from as u16);
                        // An ASW mission: its own submarine to hunt.
                        if let Some(hunt) = self
                            .state
                            .ai_mission_of_tag(tag)
                            .and_then(|m| glue::hunt_target(&self.state, &m.offer.objective))
                        {
                            sim.start_ai_hunt(*id, tag, hunt, *id);
                        }
                    }
                }
                CampaignEvent::ControlLeft { player, tag, aircraft, from, target, home } => {
                    let spec = glue::ai_spec(*aircraft);
                    let task = glue::ai_task(*target);
                    sim.hand_over(player.0, *tag, spec, task, *from as usize, *home, true);
                    sim.set_cas_units(*tag, &glue::cas_units(&self.state, *tag));
                }
                CampaignEvent::CargoLeft { player, tag, aircraft, from, cargo, hooked } => {
                    let from = *from as usize;
                    let (pickup, drop, unit) = match *cargo {
                        LeftCargo::Site { id, x, y, .. } => {
                            let (pickup, drop) =
                                crate::cargo::cargo_run(sim, &self.state, id, *tag, x, y);
                            (pickup, drop, stealth_sim::supply::NO_UNIT)
                        }
                        LeftCargo::Resupply { aaa } => {
                            (None, sim.supply_drop(from, aaa as usize), aaa as u16)
                        }
                    };
                    let pickup = pickup.filter(|_| !*hooked);
                    let spec = glue::ai_spec(*aircraft);
                    sim.hand_over_supply(player.0, *tag, spec, from, unit, pickup, drop, *hooked);
                }
                CampaignEvent::SupplyLaunched { from, aaa, tag, .. } => {
                    let (at, _) = crate::cargo::supply_crate(sim, *from as usize, *tag);
                    let pickup = Some(crate::cargo::world_units(at));
                    sim.spawn_supply(*from as usize, *aaa as usize, pickup, *tag);
                }
                CampaignEvent::Restocked { aaa } => self.restock_from_base(sim, *aaa as usize),
                CampaignEvent::CargoLaunched { id, from, x, y, tag, side } => {
                    let (pickup, drop) =
                        crate::cargo::cargo_run(sim, &self.state, *id, *tag, *x, *y);
                    let blue = *side == Side::Blue;
                    sim.spawn_cargo_for(*from as usize, pickup, drop, *tag, blue);
                }
                CampaignEvent::SiteBuilt { id, x, y, kind } => {
                    if let Some(unit) = glue::place_site(sim, *kind, *x, *y) {
                        self.launchers.retain(|l| l.0 != *id);
                        self.launchers.push((*id, unit));
                        self.pending
                            .push(Report::LauncherPlaced { strike: *id, unit: unit as u32 });
                    }
                }
                CampaignEvent::BatteryDeployed { x, y, .. } => sim.place_battery(*x, *y),
                // The battery's destroyed radar and launchers stand again (placed anew in a
                // simulation reloaded while it was lost).
                CampaignEvent::BatteryRestored { place, x, y } => {
                    if self.patriots.contains(place) {
                        sim.restore_battery(*x, *y);
                    } else {
                        self.patriots.push(*place);
                        sim.place_patriot(*x, *y);
                    }
                }
                CampaignEvent::GunRepaired { place } => {
                    if let Some(p) = self.state.place(*place) {
                        sim.restore_defence(p.x, p.y, p.owner == Side::Blue);
                    }
                }
                CampaignEvent::ArmourRepaired { place } => {
                    if let Some(p) = self.state.place(*place) {
                        sim.restore_armour(p.x, p.y, p.owner == Side::Blue);
                    }
                }
                CampaignEvent::ConvoyLaunched { id, side, units, route } => {
                    let garrison = sim.garrison_kinds(*side == Side::Blue);
                    let kinds = glue::convoy_kinds(*id, *side, units, garrison);
                    sim.spawn_convoy(*id, *side == Side::Blue, &kinds, route);
                }
                CampaignEvent::ConvoyEnded { id } => sim.end_convoy(*id),
                CampaignEvent::SupplyConvoyLaunched { side, tag, units, route, .. } => {
                    let garrison = sim.garrison_kinds(*side == Side::Blue);
                    let kinds = glue::convoy_kinds(*tag, *side, units, garrison);
                    // Test aid: `SM89_SUPPLY_ALONG=<m>` starts them that far along the road
                    // (each one 900 m short of the last, as they would have driven).
                    let ahead = sim.convoys().iter().filter(|c| c.supply).count() as f64;
                    let along = std::env::var("SM89_SUPPLY_ALONG")
                        .ok()
                        .and_then(|v| v.parse::<f64>().ok())
                        .map_or(0.0, |m| (m - ahead * 900.0).max(0.0));
                    sim.spawn_supply_convoy(*tag, *side == Side::Blue, &kinds, route, along);
                }
                CampaignEvent::PlaceCaptured { place, side, members, removed } => {
                    let blue = *side == Side::Blue;
                    for &m in members {
                        sim.restore_object(m as usize);
                        sim.set_side(m as usize, blue, false);
                    }
                    for &r in removed {
                        sim.remove_object(r as usize);
                    }
                    if let Some(p) = self.state.place(*place) {
                        sim.convoys_hand_over(p.x, p.y, blue);
                        sim.place_defences(p.x, p.y, p.airfield.is_some(), blue);
                        // The armour its reserve could not give.
                        sim.wreck_armour(p.x, p.y, blue, p.armour_lost as usize);
                    }
                    // A battery at a place the enemy took is gone with its other defences.
                    if !blue {
                        self.patriots.retain(|p| p != place);
                    }
                    // The front moved: airfields now in the rear may get a battery.
                    self.place_patriots(sim);
                }
                CampaignEvent::Repaired { object } => sim.restore_object(*object as usize),
                CampaignEvent::IntelGained { objects, .. } => {
                    for &o in objects {
                        sim.set_intel(o as usize, true);
                    }
                }
                CampaignEvent::IntelExpired { objects, .. } => {
                    for &o in objects {
                        sim.set_intel(o as usize, false);
                    }
                }
                CampaignEvent::LaunchFighters { tag, side, from, x, y, task, escort } => {
                    let task = match task {
                        FighterTask::Patrol => stealth_sim::ai_loadout::FighterTask::Patrol,
                        FighterTask::Cap => stealth_sim::ai_loadout::FighterTask::Cap,
                    };
                    let i =
                        sim.spawn_fighter(*from as usize, *x, *y, *tag, *side == Side::Blue, task);
                    self.arm_from_stock(sim, i, *side, *from);
                    if let Some(cargo) = *escort {
                        sim.set_hunt(*tag, cargo);
                    }
                }
                // His aircraft's target is the new mission's.
                CampaignEvent::SortieRetasked { player, sortie } => {
                    sim.set_pilot_target(player.0, glue::sim_objective(sortie));
                }
                // He flies on from where the AI's aircraft was.
                CampaignEvent::ControlTaken { player, tag, sortie } => {
                    let airframe = self.rules.sortie_airframe(sortie);
                    let objective = glue::sim_objective(sortie);
                    let base = sortie.base as usize;
                    let Some(start) = sim.take_control(player.0, *tag, base, objective, airframe)
                    else {
                        continue;
                    };
                    out.push(HostEvent::SortieStarted {
                        player: *player,
                        sortie: sortie.clone(),
                        start,
                    });
                    continue;
                }
                // His gunner flies on from where it is, as everything it was.
                CampaignEvent::SortieHanded { from, to, sortie } => {
                    match sim.transfer_pilot(from.0, to.0) {
                        Some(start) => out.push(HostEvent::SortieStarted {
                            player: *to,
                            sortie: sortie.clone(),
                            start,
                        }),
                        None => {
                            self.state
                                .apply(*to, Command::EndSortie { end: SortieEnd::Aborted })
                                .ok();
                        }
                    }
                    continue;
                }
                CampaignEvent::SortieStarted { player, sortie } => {
                    let base = sortie.base as usize;
                    let airframe = self.rules.sortie_airframe(sortie);
                    let mut start =
                        sim.respawn_pilot(player.0, base, glue::sim_objective(sortie), airframe);
                    // Hunting a submarine: his own, closing on the carrier's group or making for
                    // the barrier.
                    if let Some(hunt) = glue::hunt_target(&self.state, &sortie.offer.objective) {
                        sim.start_hunt_for(player.0, hunt, sortie.offer.id);
                    }
                    // An insertion: its place's centre is the drop zone of his paratroopers.
                    if let Objective::Insertion { .. } = sortie.offer.objective
                        && let Some(t) = sortie
                            .progress
                            .insertion
                            .and_then(|i| self.state.insertion(i))
                            .map(|i| i.target)
                    {
                        sim.set_pilot_target(
                            player.0,
                            Some((stealth_sim::paradrop::PARA_MISSION, t as usize)),
                        );
                    }
                    // Defending the fleet: his own swarm of attack boats racing in at it.
                    if let Objective::FleetDefence { carrier } = sortie.offer.objective {
                        sim.start_raid_for(player.0, carrier as usize, sortie.offer.id);
                    }
                    // Flying a cargo run: hunted and escorted as its AI aircraft would be.
                    if let Objective::Airlift { run } = sortie.offer.objective {
                        let tag = self.state.cargo_runs.iter().find(|r| r.id == run).map(|r| r.tag);
                        sim.set_cargo_tag(player.0, tag);
                    }
                    // Coop players taking off from the same base: a staggered formation on
                    // the runway, the first free place.
                    let carrier =
                        sim.objects().get(base).is_some_and(|o| o.flags & oflags::CARRIER != 0);
                    if carrier {
                        // On a carrier: a free catapult.
                        let (x, y, heading, catapult) = sim.catapult_start(base, player.0);
                        start = PlayerState { x, y, heading: heading as u16, catapult, ..start };
                    } else if let Some(st) = self
                        .apron
                        .contains(player)
                        .then(|| sim.apron_start_at(base, player.0))
                        .flatten()
                    {
                        // On a free apron spot, to taxi out.
                        start = PlayerState { x: st.x, y: st.y, heading: st.heading, ..start };
                    } else {
                        start = formation_place(sim, player.0, &start);
                    }
                    sim.set_pilot_input(player.0, &start);
                    out.push(HostEvent::SortieStarted {
                        player: *player,
                        sortie: sortie.clone(),
                        start,
                    });
                    continue;
                }
                _ => {}
            }
            out.push(HostEvent::Campaign(e));
        }
        let ev = sim.take_pilot_events();
        self.leftover.extend(ev);
        out
    }
}

/// Places of the take-off formation on the runway.
const FORMATION: usize = 8;

/// The places of the take-off formation, relative to the runway start (along the runway,
/// to its right): the lead in the middle, far enough down the runway for the others; behind
/// him rows of two, left and right of the centre line, the right one a little behind the
/// left one, each row a step further back.
pub fn formation(k: usize) -> (i32, i32) {
    let lead = 3 * STEP_BACK;
    if k == 0 {
        return (lead, 0);
    }
    let row = (k as i32 + 1) / 2;
    let right = k.is_multiple_of(2);
    let along = lead - row * STEP_BACK - if right { STEP_BACK / 3 } else { 0 };
    (along, if right { STEP_SIDE } else { -STEP_SIDE })
}

/// Where pilot `id` starts: the first place of the formation nobody stands on.
fn formation_place(sim: &Sim, id: u8, start: &PlayerState) -> PlayerState {
    // Heading north (0) or south (0x8000): along the runway and to its right.
    let dir = if start.heading == 0 { 1 } else { -1 };
    let at = |(along, right): (i32, i32)| (start.x + dir * right, start.y + dir * along);
    let others: Vec<(i32, i32)> = (0..sim.pilot_count() as u8)
        .filter(|&k| k != id)
        .filter_map(|k| sim.pilot_view(k))
        .map(|v| (v.wx, v.wy))
        .collect();
    let room = |(x, y): (i32, i32)| {
        others.iter().map(|&(ox, oy)| (ox - x).abs().max((oy - y).abs())).min().unwrap_or(i32::MAX)
    };
    let places = || (0..FORMATION).map(formation).map(at);
    // All places taken (a crowd at one base): the one with the most room.
    let (x, y) = places()
        .find(|&p| room(p) > PLACE_TAKEN)
        .or_else(|| places().max_by_key(|&p| room(p)))
        .expect("the formation has places");
    PlayerState { x, y, ..start.clone() }
}

#[cfg(test)]
mod tests {
    use super::formation;

    #[test]
    fn the_formation_is_staggered() {
        assert_eq!(formation(0).1, 0, "the lead in the middle");
        // Rows of two, left then right a little behind it, each row further back.
        for row in 0..3 {
            let (l, r) = (formation(1 + 2 * row), formation(2 + 2 * row));
            assert!(l.1 < 0 && r.1 > 0 && r.0 < l.0, "{l:?} {r:?}");
            assert!(formation(2 * row + 3).0 < r.0);
        }
        assert!(formation(0).0 > formation(1).0);
        // Never wider than the two columns.
        assert!((0..8).all(|k| formation(k).1.abs() <= formation(1).1.abs()));
        let all: Vec<_> = (0..8).map(formation).collect();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!((a.0 - b.0).abs().max((a.1 - b.1).abs()) > 20, "{a:?} {b:?}");
            }
        }
    }
}
