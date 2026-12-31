//! The realtime dynamic campaign: two sides hold the cities and
//! airfields of a theater and take each other's places by landing troops with helicopters;
//! the enemy also raids the friendly airfields. A mission board offers sorties made from the
//! live situation (recon, SEAD, CAP, CAS, anti-ship, strike, escort, intercept, airfield
//! defence), and insertions the AI flies. Pilots never die or get captured: a sortie just
//! ends and the next one starts from the board. The war is won when the enemy holds no
//! airfield, lost when the friendly side holds none (nor a carrier). Each side's AI runs on
//! the war materiel its places bring in and the aircraft it has left; the players never run
//! short of either.
//!
//! The crate knows nothing of the flight or the renderer. One authority (the game, or a coop
//! host) owns a [`CampaignState`] and drives it with:
//!
//! * [`CampaignState::apply`]: a player's [`Command`] (take a mission, order an insertion, end
//!   a sortie), with the player's id.
//! * [`CampaignState::tick`]: the campaign clock (real seconds), a [`WorldView`] of what the
//!   simulation sees now and the [`Report`]s of what happened since the last tick.
//!
//! Both return [`CampaignEvent`]s the authority applies to its simulation (helicopters to
//! launch, places that change hands, repairs, intelligence) and shows to the players. The
//! state is plain serialisable data with its own random stream: the same seed, commands and
//! reports give the same campaign, and a snapshot is all a joining client needs.

mod ai_missions;
mod balance;
mod convoy;
mod crew;
mod deploy;
mod director;
mod effects;
mod events;
mod facilities;
mod flow;
mod frag;
pub mod ground;
pub mod missile_strikes;
mod missions;
mod munitions;
mod protect;
mod quick;
mod record;
mod resupply;
pub mod rng;
mod roads;
mod roster;
mod sead;
mod state;
mod supply;
pub mod tuning;
pub mod weather;

use serde::{Deserialize, Serialize};
use stealth_i18n::Text;

/// A player's AI wingman's campaign tag: this plus his id plus its slot × 0x100 (0-2:
/// `stealth_sim::wingman::wing_tag`).
pub const WING_TAG: u32 = 0xE5C1_0000;

pub use ai_missions::{
    AiAirframe, AiMission, AiMissionState, AiTarget, RedJob, ai_flown, pick_blue, pick_red,
};
pub use balance::StartBalance;
pub use convoy::{COLUMN, Convoy, ConvoyState, ConvoyUnit};
pub use crew::{Crew, crew_scale};
pub use deploy::{fast_track_cost, footprint, loads};
pub use facilities::{Avoid, Facility, FacilityKind};
pub use flow::{Due, Operation, WarEvent, divertible};
pub use frag::{FRAG_KINDS, Frag, FragTarget};
pub use munitions::{CargoRun, CargoState, Munition, Stock, spec as munition_spec};
pub use protect::{HeloCover, HeloEscort};
pub use quick::{QUICK_LEAD, QuickAttack, QuickFront};
pub use record::PilotRecord;
pub use roster::{CampaignTally, PilotRoster, RosterPilot, all_time, new_uid};
pub use state::*;

/// What the simulation sees now (sent with every tick).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldView {
    /// The ground units (air defences, armour), by their index in the simulation.
    #[serde(rename = "aaa")]
    pub units: Vec<GroundView>,
    /// Aircraft in the air (alive).
    pub flights: Vec<FlightView>,
    /// The players' aircraft (absent while on the board).
    pub players: Vec<PlayerPos>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GroundView {
    pub x: i32,
    pub y: i32,
    pub side: Side,
    pub alive: bool,
    /// What a convoy's vehicle or a garrison's armour is (None: an air defence unit not with
    /// a convoy).
    #[serde(default)]
    pub vehicle: Option<ConvoyUnit>,
    /// The convoy it came with (0: none).
    #[serde(default)]
    pub convoy: u32,
    /// The strategic facility it is (its id), a building and no gun.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facility: Option<u32>,
}

impl GroundView {
    /// An air defence unit (not a convoy's).
    pub fn gun(x: i32, y: i32, side: Side, alive: bool) -> Self {
        Self { x, y, side, alive, vehicle: None, convoy: 0, facility: None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FlightView {
    pub x: i32,
    pub y: i32,
    pub side: Side,
    /// Campaign tag (0: not launched by the campaign).
    pub tag: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlayerPos {
    pub id: PlayerId,
    pub x: i32,
    pub y: i32,
    pub airborne: bool,
    /// A helicopter stopped on the ground (anywhere).
    #[serde(default)]
    pub landed: bool,
    /// A helicopter hovering low at a friendly air defence unit (AAA index) for a resupply
    /// drop.
    #[serde(default)]
    pub hover_over: Option<u32>,
}

/// Something that happened in the simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Report {
    /// A world object (SAM site, airfield, ship, city building) was destroyed.
    ObjectDestroyed {
        object: ObjectId,
        by: Option<PlayerId>,
    },
    /// Airfield `object`'s runway was hit by weapon type `weapon`: by the hit that closed it
    /// (`closing`, after its `ObjectDestroyed`), or closed already; a JP233's `craters` and
    /// `mines` on it.
    RunwayHit {
        object: ObjectId,
        weapon: u8,
        closing: bool,
        craters: u16,
        mines: u16,
        by: Option<PlayerId>,
    },
    /// A gun or MANPADS team (AAA unit index) was destroyed.
    AaaDestroyed {
        index: u32,
        by: Option<PlayerId>,
    },
    FlightDestroyed {
        tag: u32,
        side: Side,
        x: i32,
        y: i32,
        by: Option<PlayerId>,
    },
    /// A campaign aircraft landed (helicopters at their goal, patrols back at base).
    FlightLanded {
        tag: u32,
        x: i32,
        y: i32,
    },
    /// The submarine a player hunted was sunk (ASW).
    SubSunk {
        player: PlayerId,
    },
    /// The attack boats a player fought are all sunk, none reached a ship (fleet defence).
    RaidBeaten {
        player: PlayerId,
    },
    /// A player's paratroopers came down in the drop zone of his insertion.
    TroopsDropped {
        player: PlayerId,
    },
    /// A player photographed a world object (recon).
    PhotoTaken {
        player: PlayerId,
        object: ObjectId,
    },
    /// A friendly aircraft detected an enemy site (its radar on the RWR, or it fired).
    SiteSpotted {
        object: ObjectId,
    },
    /// A player's parachute came down in enemy territory and a rescue helicopter is on its way.
    PilotDown {
        player: PlayerId,
        x: i32,
        y: i32,
    },
    /// A campaign resupply helicopter set its load down at its air defence unit.
    SupplyDelivered {
        tag: u32,
    },
    /// Road run `tag`'s supply convoy is over: `trucks` of its trucks got to the base (0: all
    /// lost, or turned back).
    SupplyConvoyArrived {
        tag: u32,
        trucks: u8,
    },
    /// `trucks` trucks of road run `tag` turned back at a cut road.
    SupplyTurnedBack {
        tag: u32,
        trucks: u8,
    },
    /// Supply road `edge` (`RoadNet` edge) is cut: its bridge's span came down.
    RoadCut {
        edge: usize,
    },
    /// An aircraft of a side was shot down by a missile of the SAM battery of the other side's
    /// radar `aaa` (AAA unit index).
    SamKill {
        aaa: u32,
        side: Side,
    },
    /// An AI recon flight's aircraft photographed its object.
    Photographed {
        tag: u32,
    },
    /// The submarine an AI ASW flight hunted (one of its aircraft `tag`) was sunk.
    AiSubSunk {
        tag: u32,
    },
    /// A player stopped on a friendly airbase (his sortie goes on).
    PlayerLanded {
        player: PlayerId,
        base: ObjectId,
    },
    /// Missile strike `strike`'s launcher is ground unit `unit`.
    LauncherPlaced {
        strike: u32,
        unit: u32,
    },
    /// It is at its firing point.
    LauncherArrived {
        strike: u32,
    },
    /// It was destroyed before it fired.
    LauncherLost {
        strike: u32,
    },
    /// The missiles of the strike whose carrier tag is `tag` are away.
    MissilesAway {
        tag: u32,
    },
    /// A strike missile (its tag) came down on its target, destroying `kills` things.
    MissileImpact {
        tag: u32,
        kills: u8,
    },
    /// Player `by` destroyed something: what and where, for his debrief.
    Kill {
        by: PlayerId,
        line: Text,
    },
}

/// A player's request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Command {
    /// Fly a mission from the board, from a friendly base (None: the offer's base).
    TakeMission {
        offer: u32,
        base: Option<ObjectId>,
        #[serde(default)]
        aircraft: Aircraft,
        /// The real F-117A's loadout (an F-117A only).
        #[serde(default)]
        realistic: bool,
    },
    /// Send helicopters with troops against an enemy place.
    OrderInsertion { place: PlaceId },
    /// The player's sortie is over (landed and done, crashed, ejected, aborted).
    EndSortie { end: SortieEnd },
    /// Join the plan of an offer from a base (the plan's base unless nobody is on it), or
    /// leave the plans (None).
    Select { offer: Option<u32>, base: ObjectId },
    /// Change the plan the player is on: its base (resets the route) and its route.
    Plan { offer: u32, base: ObjectId, route: Vec<RoutePoint> },
    /// The plan's planner (the first of its crew) shares his aircraft and stores with the
    /// others on it.
    ShareLoadout { offer: u32, aircraft: Aircraft, realistic: bool, stores: Vec<Option<u8>> },
    /// Call in AI SEAD against the SAM sites of an offer's place.
    RequestSupport { offer: u32 },
    /// From an air defence console: a new stockpile for its unit (AAA index, where it stands,
    /// what it is).
    RequestResupply { aaa: u32, x: i32, y: i32, kind: DefenceKind },
    /// Designate a new site (a Patriot battery, a Gepard, a drone command center) with its
    /// helipad at (x, y): its cargo goes on the board.
    DesignateSite { x: i32, y: i32, kind: DefenceKind },
    /// Build new site `id` at once for materiel, without the cargo still to come.
    FastTrackSite { id: u32 },
    /// Hook the crate of load `leg` of new site `id` under the helicopter (the host checked
    /// where it is with [`CampaignState::hook_refusal`]).
    HookCrate { id: u32, leg: u8 },
    /// Set it down at (`east`, `north`) metres from the site's helipad, heading `heading`.
    DropCrate { id: u32, leg: u8, east: f32, north: f32, heading: f32 },
    /// In the air: take an urgent mission from the board instead of the one flown (a divert
    /// the AWACS called).
    Retask { offer: u32 },
    /// Take over aircraft `tag` of a friendly AI flight in the air.
    TakeControl { tag: u32 },
    /// In the air: leave the aircraft to the AI (it flies the mission on).
    LeaveAircraft,
    /// Sit at the gunner's console of player `owner`'s aircraft (its sortie's crew).
    JoinCrew { owner: PlayerId },
    /// In the air: the aircraft goes on with player `to` (his gunner) as its pilot, the
    /// player's sortie ends as handed over.
    HandSortie { to: PlayerId },
    /// Frag a mission of his own: its kind and the target picked on the map. It goes on the
    /// board beside the campaign's offers.
    Frag { kind: MissionKind, target: FragTarget },
    /// Take back a frag of his (its id) nobody flies.
    CancelFrag { id: u32 },
    /// Order `count` Tomahawks from the carrier group's escorts at a target picked on the map,
    /// for materiel (`CampaignState::order_tomahawks`).
    OrderTomahawks { target: FragTarget, count: u8 },
}

/// What the authority has to do or show.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CampaignEvent {
    /// The mission board changed.
    BoardChanged,
    /// The players' plans changed (all of them).
    PlansChanged(Vec<MissionPlan>),
    SortieStarted {
        player: PlayerId,
        sortie: Sortie,
    },
    /// A player in the air took another mission (`Command::Retask`).
    SortieRetasked {
        player: PlayerId,
        sortie: Sortie,
    },
    /// The player's objective is achieved (once per sortie).
    ObjectiveAchieved {
        player: PlayerId,
        title: Text,
    },
    SortieFinished {
        player: PlayerId,
        record: SortieRecord,
    },
    /// Launch helicopters (tags) of a side from a base to land at a world object.
    InsertionLaunched {
        id: u32,
        #[serde(default = "blue")]
        side: Side,
        from: ObjectId,
        target: ObjectId,
        tags: Vec<u32>,
    },
    InsertionFailed {
        id: u32,
        place: PlaceId,
    },
    /// A place changed hands: its cities and airfields (repaired) and the defences removed with
    /// it.
    PlaceCaptured {
        place: PlaceId,
        side: Side,
        members: Vec<ObjectId>,
        removed: Vec<ObjectId>,
    },
    /// A destroyed site or airfield is back in service.
    Repaired {
        object: ObjectId,
    },
    /// The friendly missile battery of a place whose radar stood at (x, y) is back in action
    /// (`patriots_lost` no more).
    BatteryRestored {
        place: PlaceId,
        x: i32,
        y: i32,
    },
    /// One of a place's destroyed guns or MANPADS teams is replaced.
    GunRepaired {
        place: PlaceId,
    },
    /// One of a place's garrison's destroyed tanks or infantry fighting vehicles is replaced.
    ArmourRepaired {
        place: PlaceId,
    },
    /// A side's convoy of these vehicles (head first) sets off along a route (map units).
    ConvoyLaunched {
        id: u32,
        side: Side,
        units: Vec<ConvoyUnit>,
        route: Vec<(i32, i32)>,
    },
    /// A convoy is over: its vehicles stop where they are.
    ConvoyEnded {
        id: u32,
    },
    /// Strike aircraft (tags) of a side take off from a base to bomb a world object, or
    /// attack drones to dive into it, or SEAD aircraft to fire anti-radiation missiles at a
    /// SAM battery's radar (`sam`, AAA index; `target` is then no object).
    RaidLaunched {
        id: u32,
        side: Side,
        from: ObjectId,
        target: ObjectId,
        tags: Vec<u32>,
        #[serde(default)]
        drones: bool,
        #[serde(default)]
        sam: Option<u32>,
    },
    /// An AWACS of a side takes off from a base to orbit a point.
    LaunchAwacs {
        tag: u32,
        side: Side,
        from: ObjectId,
        x: i32,
        y: i32,
    },
    /// A campaign aircraft is called home (it lands at its base).
    Recall {
        tag: u32,
    },
    /// The war is over.
    Ended {
        winner: Side,
    },
    /// Recon: the defences of these objects see less far and the players spot them from
    /// further away, until the intelligence expires.
    IntelGained {
        place: PlaceId,
        objects: Vec<ObjectId>,
    },
    IntelExpired {
        place: PlaceId,
        objects: Vec<ObjectId>,
    },
    /// Fighters of a side take off from a base towards a point.
    LaunchFighters {
        tag: u32,
        side: Side,
        from: ObjectId,
        x: i32,
        y: i32,
        #[serde(default)]
        task: FighterTask,
        /// It escorts the cargo aircraft with this campaign tag (flies with it).
        #[serde(default)]
        escort: Option<u32>,
    },
    /// A resupply helicopter (tag) takes off from a base's helipad for an air defence unit
    /// (AAA index).
    SupplyLaunched {
        id: u32,
        from: ObjectId,
        aaa: u32,
        tag: u32,
    },
    /// A resupply was delivered: the air defence unit's (AAA index) stockpile is full again.
    Restocked {
        aaa: u32,
    },
    /// A missile strike's launcher (strike `strike`): a TEL drives from `from` to `to` (map
    /// units), a friendly launch site's launcher stands at `to` (`fixed`; `strike` the site's
    /// id: for each salvo, a loaded one in place of the one that left empty).
    LauncherDeploy {
        strike: u32,
        missile: missile_strikes::StrikeMissile,
        from: (i32, i32),
        to: (i32, i32),
        blue: bool,
        fixed: bool,
    },
    /// Strike `strike`'s launcher fires at `aims` (map units, the object there): campaign tags
    /// `tag` + 1 + k.
    LauncherFire {
        strike: u32,
        missile: missile_strikes::StrikeMissile,
        aims: Vec<((i32, i32), Option<ObjectId>)>,
        tag: u32,
    },
    /// A bomber (campaign tag `tag`) takes off from `base` for its launch point, with
    /// missiles for `aims` (tags `tag` + 1 + k).
    CarrierLaunched {
        strike: u32,
        missile: missile_strikes::StrikeMissile,
        base: ObjectId,
        launch: (i32, i32),
        aims: Vec<((i32, i32), Option<ObjectId>)>,
        tag: u32,
    },
    /// A cargo helicopter (tag) takes off from a base's helipad for the helipad of a new site
    /// (deployment `id`) at (x, y).
    CargoLaunched {
        id: u32,
        from: ObjectId,
        x: i32,
        y: i32,
        tag: u32,
        /// The side building it (the enemy's helicopter is a Mi-24).
        side: Side,
    },
    /// A new site (deployment `id`) has all its cargo: its unit stands at (x, y).
    SiteBuilt {
        id: u32,
        x: i32,
        y: i32,
        kind: DefenceKind,
    },
    /// A player hooked the crate of load `leg` of new site `id`.
    CrateHooked {
        id: u32,
        leg: u8,
        player: PlayerId,
    },
    /// It was set down by the site's helipad.
    CrateDropped {
        id: u32,
        leg: u8,
        east: f32,
        north: f32,
        heading: f32,
    },
    /// The enemy pushes a battery of guns forward to (x, y).
    BatteryDeployed {
        id: u32,
        x: i32,
        y: i32,
    },
    /// News for the players (shown on the HUD and in the campaign log), translated where it is
    /// shown.
    Message(Text),
    /// A flight of the AI (tags) of a side takes off from a base for a mission of its board.
    AiMissionLaunched {
        id: u32,
        side: Side,
        from: ObjectId,
        airframe: AiAirframe,
        target: AiTarget,
        tags: Vec<u32>,
    },
    /// A player took over aircraft `tag` of a friendly AI flight: his sortie starts where it
    /// is.
    ControlTaken {
        player: PlayerId,
        tag: u32,
        sortie: Sortie,
    },
    /// A cargo aircraft (tag) of a side takes off from its production base `from` with
    /// munitions for base `to` (run `id`), and lands there.
    CargoPlaneLaunched {
        id: u32,
        side: Side,
        from: ObjectId,
        to: ObjectId,
        tag: u32,
    },
    /// Road run `id`'s supply convoy (campaign tag `tag`) of `units`, head first, sets off along
    /// `route` (metres east, north) to the base at its end.
    SupplyConvoyLaunched {
        id: u32,
        side: Side,
        tag: u32,
        units: Vec<ConvoyUnit>,
        route: Vec<[f64; 2]>,
    },
    /// Player `from`'s aircraft goes on with player `to` (his gunner, `Command::HandSortie`):
    /// `to`'s sortie starts where it is.
    SortieHanded {
        from: PlayerId,
        to: PlayerId,
        sortie: Sortie,
    },
    /// A player left his aircraft to the AI (it is `tag` from now on, flying for `target` from
    /// base `from`; `home`: its job is done, it flies home).
    ControlLeft {
        player: PlayerId,
        tag: u32,
        aircraft: Aircraft,
        from: ObjectId,
        target: AiTarget,
        home: bool,
    },
    /// A player left his helicopter to the AI on a cargo or resupply run: it is the cargo
    /// helicopter `tag` from now on (home base `from`), carrying `cargo` on from where it is
    /// (`hooked`: the crate hangs under it; else it fetches it first, or has the load aboard).
    CargoLeft {
        player: PlayerId,
        tag: u32,
        aircraft: Aircraft,
        from: ObjectId,
        cargo: LeftCargo,
        hooked: bool,
    },
    /// Strategic facility `id`'s building was destroyed: it is out of action.
    FacilityDestroyed {
        id: u32,
    },
    /// It is back in action (its building stands again).
    FacilityRestored {
        id: u32,
    },
    /// It is built again elsewhere (a headquarters moved back from the front; destroyed
    /// meanwhile when it was overrun).
    FacilityMoved {
        id: u32,
    },
    /// It changed sides (the front passed it).
    FacilityChanged {
        id: u32,
    },
}

/// What a helicopter handed to the AI goes on to deliver.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LeftCargo {
    /// Load `leg` of new site `id`, its helipad at map point (`x`, `y`).
    Site { id: u32, leg: u8, x: i32, y: i32 },
    /// A new stockpile for AAA unit `aaa`.
    Resupply { aaa: u32 },
}

fn blue() -> Side {
    Side::Blue
}

impl CampaignState {
    /// Carry out a player's command.
    pub fn apply(&mut self, player: PlayerId, cmd: Command) -> Result<Vec<CampaignEvent>, Text> {
        match cmd {
            Command::TakeMission { offer, base, aircraft, realistic } => {
                self.take_mission(player, offer, base, aircraft, realistic)
            }
            Command::OrderInsertion { place } => self.order_insertion(Some(player), place),
            Command::EndSortie { end } => Ok(self.end_sortie(player, end)),
            Command::Retask { offer } => self.retask(player, offer),
            Command::TakeControl { tag } => self.take_control(player, tag),
            Command::LeaveAircraft => self.leave_aircraft(player),
            Command::JoinCrew { owner } => self.join_crew(player, owner),
            Command::HandSortie { to } => self.hand_sortie(player, to),
            Command::Select { offer, base } => self.select(player, offer, base),
            Command::Plan { offer, base, route } => self.edit_plan(player, offer, base, route),
            Command::ShareLoadout { offer, aircraft, realistic, stores } => {
                self.share_loadout(player, offer, aircraft, realistic, stores)
            }
            Command::RequestSupport { offer } => self.request_support(player, offer),
            Command::RequestResupply { aaa, x, y, kind } => {
                self.request_resupply(Some(player), aaa, x, y, kind)
            }
            Command::DesignateSite { x, y, kind } => self.designate(player, x, y, kind),
            Command::FastTrackSite { id } => self.fast_track(player, id),
            Command::HookCrate { id, leg } => self.hook_crate(player, id, leg),
            Command::DropCrate { id, leg, east, north, heading } => {
                self.drop_crate(player, id, leg, east, north, heading)
            }
            Command::Frag { kind, target } => self.frag(player, kind, target),
            Command::CancelFrag { id } => self.cancel_frag(player, id),
            Command::OrderTomahawks { target, count } => {
                self.order_tomahawks(player, target, count)
            }
        }
    }

    /// Advance the campaign clock by `dt` real seconds with what happened meanwhile.
    pub fn tick(&mut self, dt: f64, view: &WorldView, reports: &[Report]) -> Vec<CampaignEvent> {
        let mut ev = Vec::new();
        self.clock += dt.max(0.0);
        self.run_crew(dt.max(0.0));
        for r in reports {
            self.report(r, view, &mut ev);
        }
        self.track_sorties(dt, view, &mut ev);
        // Over: the sorties in the air may still finish, nothing else happens.
        if self.outcome.is_some() {
            return ev;
        }
        self.supply();
        self.run_downed(&mut ev);
        self.run_insertions(view, &mut ev);
        self.run_convoys(view, &mut ev);
        self.run_raids(view, &mut ev);
        self.repairs(&mut ev);
        self.run_facilities(&mut ev);
        self.expire_intel(&mut ev);
        self.enemy_air(view, &mut ev);
        self.friendly_cap(view, &mut ev);
        self.auto_insertion(view, &mut ev);
        self.enemy_offensive(view, &mut ev);
        self.run_awacs(&mut ev);
        self.drone_waves(&mut ev);
        self.missile_strikes_due(&mut ev);
        self.run_missile_strikes(&mut ev);
        self.blue_missile_war(&mut ev);
        self.forward_batteries(view, &mut ev);
        self.run_resupply(view, &mut ev);
        self.run_deployments(view, &mut ev);
        self.auto_air_defence(view, &mut ev);
        self.run_munitions(dt.max(0.0), &mut ev);
        self.run_ai_missions(view, &mut ev);
        if self.check_outcome(&mut ev) {
            return ev;
        }
        if self.clock - self.board_at >= tuning::BOARD_REFRESH
            || ev.iter().any(|e| matches!(e, CampaignEvent::PlaceCaptured { .. }))
        {
            self.board_at = self.clock;
            if self.rebuild_board(view) {
                ev.push(CampaignEvent::BoardChanged);
            }
            if self.ai_missions_on() {
                self.rebuild_red_board(view);
            }
            if self.prune_plans() {
                ev.push(self.plans_changed());
            }
        }
        ev
    }

    /// After loading a save: the simulation starts afresh, so whatever was in the air is gone.
    /// Insertions in flight start over, sorties end as aborted.
    pub fn after_load(&mut self) -> Vec<CampaignEvent> {
        self.after_load_keeping(&[])
    }

    /// The aircraft the save kept in the air (`airborne`, taken) that still fly for the
    /// campaign (a patrol's, a CAP's, a raid's, an insertion's, the AWACS, an AI mission's),
    /// for the host to put back in the simulation before `after_load_keeping`.
    pub fn take_airborne(&mut self) -> Vec<SavedAirborne> {
        let saved = std::mem::take(&mut self.airborne);
        saved.into_iter().filter(|a| self.keeps_in_air(a.tag)).collect()
    }

    /// The aircraft `tag` flies for one of the campaign's flights in the air.
    pub fn keeps_in_air(&self, tag: u32) -> bool {
        let up =
            |tags: &[u32], alive: &[bool]| tags.iter().zip(alive).any(|(&t, &a)| a && t == tag);
        self.patrols.iter().any(|p| p.0 == tag)
            || self.caps.iter().any(|c| c.tags.contains(&tag))
            || self.raids.iter().any(|r| r.state == RaidState::Enroute && up(&r.aircraft, &r.alive))
            || self
                .insertions
                .iter()
                .any(|i| i.state == InsertionState::Enroute && up(&i.helicopters, &i.alive))
            || self.awacs.as_ref().is_some_and(|a| a.tag == tag)
            || self.ai_missions.iter().any(|m| m.open() && up(&m.tags, &m.alive))
    }

    /// After loading a save (`after_load`), the aircraft `restored` back in the air: theirs
    /// fly on (the patrols, CAPs, raids, insertions, the AWACS and the AI missions they are
    /// in); the others of those that were up are back on the ground (or lost) as before.
    pub fn after_load_keeping(&mut self, restored: &[u32]) -> Vec<CampaignEvent> {
        let kept = |tags: &[u32]| tags.iter().any(|t| restored.contains(t));
        self.ground_everything(restored);
        // An older save: the sides as they stand now count as the start.
        if self.start == StartBalance::default() {
            self.start = self.measure_start();
        }
        // Munitions added since the save: in stock everywhere, as at the war's start.
        self.stock_new_munitions();
        let lead = self.clock + tuning::INSERTION_LEAD;
        for ins in &mut self.insertions {
            if ins.state == InsertionState::Enroute && kept(&ins.helicopters) {
                for (t, a) in ins.helicopters.iter().zip(ins.alive.iter_mut()) {
                    *a &= restored.contains(t);
                }
            } else if ins.state == InsertionState::Enroute {
                ins.state = InsertionState::Pending { launch_at: lead };
                ins.helicopters.clear();
                ins.alive.clear();
                ins.scrambled = false;
                ins.enroute_at = None;
            }
        }
        let lead = self.clock + tuning::RAID_LEAD;
        for r in &mut self.raids {
            if r.state == RaidState::Enroute && kept(&r.aircraft) {
                // (The ones still waiting for their turn take off as they would have.)
                for (k, t) in r.aircraft.iter().enumerate() {
                    let waiting = r.due.get(k).copied().flatten().is_some();
                    r.alive[k] &= waiting || restored.contains(t);
                }
            } else if r.state == RaidState::Enroute {
                r.state = RaidState::Pending { launch_at: lead };
                r.aircraft.clear();
                r.alive.clear();
                r.due.clear();
                r.escorted = false;
                r.enroute_at = None;
            }
        }
        self.patrols.retain(|p| restored.contains(&p.0));
        for c in &mut self.caps {
            c.tags.retain(|t| restored.contains(t));
        }
        self.caps.retain(|c| !c.tags.is_empty());
        // An AWACS that went down with the simulation: another one goes up soon.
        if self.awacs.as_ref().is_some_and(|a| !restored.contains(&a.tag)) {
            self.awacs = None;
        }
        // The batteries' guns are placed again.
        for b in &mut self.batteries {
            b.seen = false;
        }
        // A resupply helicopter in the air is gone: the request is back on the board.
        let now = self.clock;
        for r in &mut self.supply_requests {
            r.state = SupplyState::Open { since: now };
        }
        // So are the cargo helicopters: their loads are open again, and the crates slung under
        // the players' are back at their bases.
        let bases: Vec<Option<ObjectId>> = self
            .deployments
            .iter()
            .map(|d| d.base.or_else(|| self.supply_base_for(d.side(), d.x, d.y)))
            .collect();
        for (d, base) in self.deployments.iter_mut().zip(bases) {
            d.ai.clear();
            d.open_since = now;
            d.seen = false;
            d.base = base;
            if !d.built {
                for leg in 0..d.loads {
                    let c = match d.crate_state(leg) {
                        CrateState::Carried(_) => CrateState::AtBase,
                        c => c,
                    };
                    d.set_crate(leg, c);
                }
            }
        }
        self.board_at = f64::MIN;
        for p in &mut self.plans {
            p.crew.clear();
        }
        self.ground_ai_missions(restored);
        self.ground_missile_strikes();
        self.ground_cargo();
        let players: Vec<PlayerId> =
            self.players.iter().filter(|p| p.sortie.is_some()).map(|p| p.id).collect();
        players.into_iter().flat_map(|p| self.end_sortie(p, SortieEnd::Aborted)).collect()
    }

    /// Everything the simulation needs to match the campaign when it is built: destroyed and
    /// removed objects, intelligence, and the owner of every tracked object.
    pub fn world_state(&self) -> WorldState {
        WorldState {
            owners: self
                .sites
                .iter()
                .filter_map(|s| Some((s.object, self.owner(s.object)?)))
                .collect(),
            destroyed: self.sites.iter().filter(|s| !s.alive()).map(|s| s.object).collect(),
            intel: self
                .sites
                .iter()
                .filter(|s| self.has_intel(s.object))
                .map(|s| s.object)
                .collect(),
        }
    }
}

/// The campaign's world for building a simulation (see [`CampaignState::world_state`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldState {
    pub owners: Vec<(ObjectId, Side)>,
    pub destroyed: Vec<ObjectId>,
    pub intel: Vec<ObjectId>,
}

#[cfg(test)]
mod tests;
