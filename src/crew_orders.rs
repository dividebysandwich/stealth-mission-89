//! The player's orders to the AI in the other seat of his own aircraft, from the radio menu's
//! crew station (`radio_menu.rs`, key 4) or a script (`crew=<name>`):
//!
//! - **The AI pilot** (the player in the RIO's, WSO's, B/N's or gunner's seat): the route (the
//!   next or the last waypoint, straight to the primary or the secondary target, home, an orbit
//!   where he is), the altitude band (NOE, low, medium, high), the attack pattern of his bombing
//!   runs (`bomb_run`: level, dive, pop-up, laydown, loft), breaking off the attack under way.
//! - **The AI back-seater** (the player flying): the RIO, B/N, WSO, CPG or gunner designates or
//!   locks the primary or the secondary target, the nearest hostile aircraft or the nearest
//!   ground threat (`crew_wso`); a gunner fires at it too, unless told to hold fire.
//!
//! Each crewman answers on the intercom (`crew_chatter`). An order done (the point reached, the
//! target destroyed) he says so and goes back to what he was doing; "Resume" takes back every
//! order given to him.
//!
//! All this is the player's own client's: the AI pilot is his own flight model, the AI
//! back-seater is there only while no other player sits in the seat.

use bevy::math::DVec3;
use bevy::prelude::*;
use stealth_i18n::tf;

use crate::aircraft::AircraftKind;
use crate::crew_chatter::Chatter;
use crate::flight::{Aircraft, Player};
use crate::world::WorldPos;

pub struct CrewOrdersPlugin;

impl Plugin for CrewOrdersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrewOrders>()
            .add_systems(OnExit(crate::settings::AppState::Flight), |mut o: ResMut<CrewOrders>| {
                *o = CrewOrders::default()
            })
            .add_systems(
                Update,
                pilot
                    .after(crate::input::InputSystemsSet)
                    .after(crate::script::ScriptSet)
                    .before(crate::gunner::orbit)
                    .run_if(in_state(crate::settings::AppState::Flight)),
            );
    }
}

/// Who the AI crewman is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Pilot,
    /// The F-14's radar intercept officer.
    Rio,
    /// The A-6's bombardier/navigator.
    Bn,
    /// The EA-18G's electronic warfare officer.
    Ewo,
    /// The Tornado's, F-111's, F-4E's and F-15E's weapon systems officer.
    Wso,
    /// The AH-64's copilot/gunner.
    Cpg,
    /// The OH-58D's and RAH-66's gunner, the AC-130's.
    Gunner,
}

impl Role {
    /// His name on the intercom (crew.ftl).
    pub fn name_id(self) -> &'static str {
        match self {
            Role::Pilot => "crew-name-pilot",
            Role::Rio => "crew-name-rio",
            Role::Bn => "crew-name-bn",
            Role::Ewo => "crew-name-ewo",
            Role::Wso => "crew-name-wso",
            Role::Cpg => "crew-name-cpg",
            Role::Gunner => "crew-name-gunner",
        }
    }

    pub fn name(self) -> String {
        tf!(self.name_id()).to_string()
    }

    /// A gunner fires his own weapons at what he is told to engage (a back-seater in a jet
    /// only designates or locks it for the pilot).
    pub fn fires(self) -> bool {
        matches!(self, Role::Cpg | Role::Gunner)
    }
}

/// The aircraft's other seat (not the pilot's).
pub fn back_seat(kind: AircraftKind) -> Role {
    match kind {
        AircraftKind::F14 => Role::Rio,
        AircraftKind::A6 => Role::Bn,
        AircraftKind::EA18G => Role::Ewo,
        k if k.apache() => Role::Cpg,
        k if k.kiowa() || k.comanche() || k.spectre() || k.seahawk() => Role::Gunner,
        _ => Role::Wso,
    }
}

/// The AI crewman there is to order now: the pilot flying for the player in his own gunner's
/// seat, or the back-seater working for him while he flies (no other player in that seat; not
/// the MH-60R's sensor operator, whose console has its own calls).
pub fn ai_crewman(
    kind: AircraftKind,
    manning: Option<&crate::station::Manning>,
    sim: &stealth_sim::Sim,
) -> Option<Role> {
    if !kind.crew_seat() {
        return None;
    }
    match manning {
        Some(m) if m.gunner() && !m.remote_gunner() => Some(Role::Pilot),
        Some(_) => None,
        None => {
            let me = sim.active_pilot();
            let alone = sim.crew_view(me).is_none_or(|v| v.gunner.is_none_or(|g| g == me));
            (alone && !kind.seahawk()).then(|| back_seat(kind))
        }
    }
}

/// The player's own name on the intercom (the seat he is in).
pub fn own_name(kind: AircraftKind, crewman: Role) -> String {
    if crewman == Role::Pilot { back_seat(kind).name() } else { Role::Pilot.name() }
}

/// An order (one line of the crew station's menu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrewCall {
    NextWaypoint,
    PrevWaypoint,
    DirectPrimary,
    DirectSecondary,
    Home,
    OrbitHere,
    Noe,
    Low,
    Medium,
    High,
    Level,
    Dive,
    PopUp,
    Laydown,
    Loft,
    Abort,
    AttackPrimary,
    AttackSecondary,
    EngageAir,
    EngageGround,
    HoldFire,
    Resume,
}

impl CrewCall {
    pub const ALL: [CrewCall; 22] = [
        CrewCall::NextWaypoint,
        CrewCall::PrevWaypoint,
        CrewCall::DirectPrimary,
        CrewCall::DirectSecondary,
        CrewCall::Home,
        CrewCall::OrbitHere,
        CrewCall::Noe,
        CrewCall::Low,
        CrewCall::Medium,
        CrewCall::High,
        CrewCall::Level,
        CrewCall::Dive,
        CrewCall::PopUp,
        CrewCall::Laydown,
        CrewCall::Loft,
        CrewCall::Abort,
        CrewCall::AttackPrimary,
        CrewCall::AttackSecondary,
        CrewCall::EngageAir,
        CrewCall::EngageGround,
        CrewCall::HoldFire,
        CrewCall::Resume,
    ];

    /// The script's name (`crew=<name>`).
    pub fn name(self) -> &'static str {
        match self {
            CrewCall::NextWaypoint => "next-waypoint",
            CrewCall::PrevWaypoint => "prev-waypoint",
            CrewCall::DirectPrimary => "direct-primary",
            CrewCall::DirectSecondary => "direct-secondary",
            CrewCall::Home => "home",
            CrewCall::OrbitHere => "orbit",
            CrewCall::Noe => "noe",
            CrewCall::Low => "low",
            CrewCall::Medium => "medium",
            CrewCall::High => "high",
            CrewCall::Level => "level",
            CrewCall::Dive => "dive",
            CrewCall::PopUp => "popup",
            CrewCall::Laydown => "laydown",
            CrewCall::Loft => "loft",
            CrewCall::Abort => "abort",
            CrewCall::AttackPrimary => "attack-primary",
            CrewCall::AttackSecondary => "attack-secondary",
            CrewCall::EngageAir => "engage-air",
            CrewCall::EngageGround => "engage-ground",
            CrewCall::HoldFire => "hold-fire",
            CrewCall::Resume => "resume",
        }
    }

    pub fn from_name(name: &str) -> Option<CrewCall> {
        CrewCall::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Its line on the menu, what the player says (crew.ftl).
    pub fn id(self) -> &'static str {
        match self {
            CrewCall::NextWaypoint => "radio-crew-next-waypoint",
            CrewCall::PrevWaypoint => "radio-crew-prev-waypoint",
            CrewCall::DirectPrimary => "radio-crew-direct-primary",
            CrewCall::DirectSecondary => "radio-crew-direct-secondary",
            CrewCall::Home => "radio-crew-home",
            CrewCall::OrbitHere => "radio-crew-orbit",
            CrewCall::Noe => "radio-crew-noe",
            CrewCall::Low => "radio-crew-low",
            CrewCall::Medium => "radio-crew-medium",
            CrewCall::High => "radio-crew-high",
            CrewCall::Level => "radio-crew-level",
            CrewCall::Dive => "radio-crew-dive",
            CrewCall::PopUp => "radio-crew-popup",
            CrewCall::Laydown => "radio-crew-laydown",
            CrewCall::Loft => "radio-crew-loft",
            CrewCall::Abort => "radio-crew-abort",
            CrewCall::AttackPrimary => "radio-crew-attack-primary",
            CrewCall::AttackSecondary => "radio-crew-attack-secondary",
            CrewCall::EngageAir => "radio-crew-engage-air",
            CrewCall::EngageGround => "radio-crew-engage-ground",
            CrewCall::HoldFire => "radio-crew-hold-fire",
            CrewCall::Resume => "radio-crew-resume",
        }
    }

    /// An order for the pilot (else for the back-seater; "Resume" for either).
    pub fn for_pilot(self) -> bool {
        !matches!(
            self,
            CrewCall::AttackPrimary
                | CrewCall::AttackSecondary
                | CrewCall::EngageAir
                | CrewCall::EngageGround
                | CrewCall::HoldFire
        )
    }

    /// Whether `role` takes it.
    pub fn for_role(self, role: Role) -> bool {
        self == CrewCall::Resume
            || (role == Role::Pilot) == self.for_pilot()
                && (self != CrewCall::HoldFire || role.fires())
    }
}

/// The crew station's sub-pages (the pilot's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Route,
    Altitude,
    Pattern,
}

impl Group {
    pub fn id(self) -> &'static str {
        match self {
            Group::Route => "radio-crew-route",
            Group::Altitude => "radio-crew-altitude",
            Group::Pattern => "radio-crew-pattern",
        }
    }
}

/// A line of the crew station's menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Group(Group),
    Call(CrewCall),
}

/// The crew station's page: its lines on keys 1, 2, ... (None: a key not offered, kept so
/// the others keep theirs).
pub fn page(role: Role, group: Option<Group>) -> Vec<Option<Item>> {
    use CrewCall as C;
    let calls = |c: &[CrewCall]| c.iter().map(|&c| Some(Item::Call(c))).collect();
    match (role, group) {
        (Role::Pilot, None) => vec![
            Some(Item::Group(Group::Route)),
            Some(Item::Group(Group::Altitude)),
            Some(Item::Group(Group::Pattern)),
            Some(Item::Call(C::Abort)),
            Some(Item::Call(C::Resume)),
        ],
        (Role::Pilot, Some(Group::Route)) => calls(&[
            C::NextWaypoint,
            C::PrevWaypoint,
            C::DirectPrimary,
            C::DirectSecondary,
            C::Home,
            C::OrbitHere,
        ]),
        (Role::Pilot, Some(Group::Altitude)) => calls(&[C::Noe, C::Low, C::Medium, C::High]),
        (Role::Pilot, Some(Group::Pattern)) => {
            calls(&[C::Level, C::Dive, C::PopUp, C::Laydown, C::Loft])
        }
        (r, _) => vec![
            Some(Item::Call(C::AttackPrimary)),
            Some(Item::Call(C::AttackSecondary)),
            Some(Item::Call(C::EngageAir)),
            Some(Item::Call(C::EngageGround)),
            r.fires().then_some(Item::Call(C::HoldFire)),
            Some(Item::Call(C::Resume)),
        ],
    }
}

/// The AI pilot's altitude band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Noe,
    Low,
    Medium,
    High,
}

/// A jet's: the terrain following clearance (metres) of NOE and low, the altitude (altitude
/// units) of medium and high.
pub const NOE_CLEARANCE: f32 = crate::flight::terrain_follow::CLEARANCE;
pub const LOW_CLEARANCE: f32 = 500.0 * crate::world::WU as f32;
pub const MEDIUM_ALT: f32 = 12_000.0;
pub const HIGH_ALT: f32 = 25_000.0;

impl Band {
    /// A helicopter's height over the ground (altitude units).
    pub fn heli_height(self) -> f32 {
        match self {
            Band::Noe => 30.0,
            Band::Low => 150.0,
            Band::Medium => 500.0,
            Band::High => 1500.0,
        }
    }

    /// A jet's terrain following: at a clearance, else an altitude held (altitude units).
    pub fn jet(self) -> (crate::flight::TfOrder, Option<f32>) {
        use crate::flight::TfOrder;
        match self {
            Band::Noe => (TfOrder::Follow(NOE_CLEARANCE), None),
            Band::Low => (TfOrder::Follow(LOW_CLEARANCE), None),
            Band::Medium => (TfOrder::Off, Some(MEDIUM_ALT)),
            Band::High => (TfOrder::Off, Some(HIGH_ALT)),
        }
    }
}

/// The AI pilot's bombing run (`bomb_run`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pattern {
    /// Level at medium height over the point.
    #[default]
    Level,
    /// Rolling in from high to a steep dive.
    Dive,
    /// In low, pulling up short of the point to dive onto it.
    PopUp,
    /// Level and low over the point.
    Laydown,
    /// In low, pulling up to toss the bomb onto the point from afar.
    Loft,
}

/// The AI pilot's route order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RouteOrder {
    /// Straight to this waypoint (then on along the route).
    Direct(usize),
    /// Round this point (Bevy world) until told otherwise.
    Orbit(DVec3),
}

/// What the AI pilot was told.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PilotOrders {
    pub route: Option<RouteOrder>,
    /// The waypoint steered to was changed (put back on "Resume").
    pub rerouted: bool,
    pub band: Option<Band>,
    pub pattern: Pattern,
    /// The attack on this point (wu east, north) broken off: no run on it until another is
    /// designated.
    pub abort: Option<(f64, f64)>,
    /// The altitude (viewZ) and a helicopter's height over the ground before the first band,
    /// for "Resume".
    pub before: Option<(f32, Option<f32>)>,
}

/// The back-seater's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsoOrder {
    /// The mission's primary (0) or secondary (1) target.
    Attack(u8),
    EngageAir,
    EngageGround,
}

/// The orders given.
#[derive(Resource, Debug, Default)]
pub struct CrewOrders {
    /// Calls made, for the crewman to take this frame.
    pub pending: Vec<CrewCall>,
    pub pilot: PilotOrders,
    pub wso: Option<WsoOrder>,
    /// The gunner holds his fire.
    pub hold_fire: bool,
}

impl CrewOrders {
    /// The calls for the pilot, taken off the list.
    fn take_pilot(&mut self) -> Vec<CrewCall> {
        let (mine, rest) = self.pending.drain(..).partition(|c| c.for_role(Role::Pilot));
        self.pending = rest;
        mine
    }

    /// The calls for the back-seater, taken off the list.
    pub fn take_wso(&mut self, role: Role) -> Vec<CrewCall> {
        let (mine, rest) = self.pending.drain(..).partition(|c| c.for_role(role));
        self.pending = rest;
        mine
    }

    /// The band the AI pilot flies.
    pub fn band(&self) -> Option<Band> {
        self.pilot.band
    }
}

/// The AI pilot takes his orders: the route ones change the waypoint steered to (the orbit is
/// `gunner::orbit`'s), the band is flown by `gunner::orbit`, the pattern by `bomb_run`.
#[allow(clippy::too_many_arguments)]
fn pilot(
    mut orders: ResMut<CrewOrders>,
    mut chatter: ResMut<Chatter>,
    manning: Option<Res<crate::station::Manning>>,
    mut waypoints: ResMut<crate::hud::Waypoints>,
    mut gunner: ResMut<crate::gunner::GunnerState>,
    attack: Res<crate::bomb_run::Attack>,
    k: Res<crate::flight::FlightConstants>,
    mut player: Query<(&mut Aircraft, &WorldPos), With<Player>>,
) {
    let own = manning.as_deref().is_some_and(|m| m.gunner() && !m.remote_gunner());
    if !own {
        if orders.pilot != PilotOrders::default() {
            orders.pilot = PilotOrders::default();
        }
        return;
    }
    let Ok((mut a, pos)) = player.single_mut() else { return };
    let name = Role::Pilot.name();
    let t = |id: &str| tf!(id).to_string();
    let heli = k.heli.is_some();
    let n = waypoints.points.len();
    let anchor = |w: &crate::hud::Waypoints, i: usize| w.anchors.get(i).copied().unwrap_or(i);
    for call in orders.take_pilot() {
        let said = match call {
            CrewCall::NextWaypoint | CrewCall::PrevWaypoint if n > 0 => {
                let step = if call == CrewCall::NextWaypoint { 1 } else { n - 1 };
                waypoints.current = (waypoints.current + step) % n;
                orders.pilot.route = None;
                orders.pilot.rerouted = true;
                tf!("crew-ack-waypoint", waypoint = waypoints.current + 1).to_string()
            }
            CrewCall::DirectPrimary | CrewCall::DirectSecondary | CrewCall::Home => {
                let i = match call {
                    CrewCall::DirectPrimary => anchor(&waypoints, 1),
                    CrewCall::DirectSecondary => anchor(&waypoints, 2),
                    _ => waypoints.land_index(),
                };
                if i < n {
                    waypoints.current = i;
                    orders.pilot.route = Some(RouteOrder::Direct(i));
                    orders.pilot.rerouted = true;
                    t(match call {
                        CrewCall::DirectPrimary => "crew-ack-direct-primary",
                        CrewCall::DirectSecondary => "crew-ack-direct-secondary",
                        _ => "crew-ack-home",
                    })
                } else {
                    t("crew-unable-no-point")
                }
            }
            CrewCall::OrbitHere => {
                orders.pilot.route = Some(RouteOrder::Orbit(pos.0));
                orders.pilot.rerouted = true;
                t("crew-ack-orbit")
            }
            CrewCall::Noe | CrewCall::Low | CrewCall::Medium | CrewCall::High => {
                if orders.pilot.before.is_none() {
                    orders.pilot.before = Some((a.autopilot_alt, gunner.height));
                }
                let band = match call {
                    CrewCall::Noe => Band::Noe,
                    CrewCall::Low => Band::Low,
                    CrewCall::Medium => Band::Medium,
                    _ => Band::High,
                };
                orders.pilot.band = Some(band);
                if heli {
                    gunner.height = Some(band.heli_height());
                }
                t(match band {
                    Band::Noe => "crew-ack-noe",
                    Band::Low => "crew-ack-low",
                    Band::Medium => "crew-ack-medium",
                    Band::High => "crew-ack-high",
                })
            }
            CrewCall::Level
            | CrewCall::Dive
            | CrewCall::PopUp
            | CrewCall::Laydown
            | CrewCall::Loft => {
                let (pattern, id) = match call {
                    CrewCall::Level => (Pattern::Level, "crew-ack-level"),
                    CrewCall::Dive => (Pattern::Dive, "crew-ack-dive"),
                    CrewCall::PopUp => (Pattern::PopUp, "crew-ack-popup"),
                    CrewCall::Laydown => (Pattern::Laydown, "crew-ack-laydown"),
                    _ => (Pattern::Loft, "crew-ack-loft"),
                };
                orders.pilot.pattern = pattern;
                t(id)
            }
            CrewCall::Abort => match attack.point().filter(|_| attack.phase.is_some()) {
                Some(p) => {
                    orders.pilot.abort = Some(p);
                    t("crew-ack-abort")
                }
                None => t("crew-unable-no-attack"),
            },
            CrewCall::Resume => {
                // Back to the waypoint the route was flown to.
                if orders.pilot.rerouted && n > 0 {
                    waypoints.current = waypoints.mission_current.min(n - 1);
                }
                if let Some(RouteOrder::Orbit(_)) = orders.pilot.route {
                    a.orbit = None;
                }
                if let Some((alt, height)) = orders.pilot.before.take() {
                    if !heli && alt > 0.0 {
                        a.autopilot_alt = alt;
                    }
                    if heli {
                        gunner.height = height;
                    }
                }
                gunner.resume_cruise();
                orders.pilot = PilotOrders::default();
                t("crew-ack-resume")
            }
            _ => continue,
        };
        chatter.crew(&name, said);
    }
    // Done: the point flown to reached (on along the route from there).
    if let Some(RouteOrder::Direct(i)) = orders.pilot.route
        && waypoints.passed.get(i).copied().unwrap_or(false)
    {
        orders.pilot.route = None;
        chatter.crew(&name, tf!("crew-say-reached", waypoint = i + 1).to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_call_has_a_name_and_a_page() {
        for c in CrewCall::ALL {
            assert_eq!(CrewCall::from_name(c.name()), Some(c));
            let role = if c.for_pilot() { Role::Pilot } else { Role::Gunner };
            let on_a_page = std::iter::once(None)
                .chain([Group::Route, Group::Altitude, Group::Pattern].map(Some))
                .any(|g| page(role, g).contains(&Some(Item::Call(c))));
            assert!(on_a_page, "{c:?}");
        }
    }

    #[test]
    fn pages_fit_the_radio_keys() {
        for role in [Role::Pilot, Role::Rio, Role::Gunner] {
            for g in [None, Some(Group::Route), Some(Group::Altitude), Some(Group::Pattern)] {
                assert!(page(role, g).len() <= crate::input::RADIO_KEYS.len());
            }
        }
    }

    #[test]
    fn only_a_gunner_holds_fire() {
        assert!(CrewCall::HoldFire.for_role(Role::Cpg));
        assert!(!CrewCall::HoldFire.for_role(Role::Wso));
        assert!(!CrewCall::HoldFire.for_role(Role::Pilot));
        assert_eq!(page(Role::Wso, None)[4], None);
        assert!(CrewCall::Resume.for_role(Role::Pilot) && CrewCall::Resume.for_role(Role::Rio));
        assert!(!CrewCall::Noe.for_role(Role::Rio) && !CrewCall::EngageAir.for_role(Role::Pilot));
    }

    #[test]
    fn back_seats() {
        assert_eq!(back_seat(AircraftKind::F14), Role::Rio);
        assert_eq!(back_seat(AircraftKind::A6), Role::Bn);
        assert_eq!(back_seat(AircraftKind::F15E), Role::Wso);
        assert_eq!(back_seat(AircraftKind::AH64), Role::Cpg);
        assert_eq!(back_seat(AircraftKind::AC130), Role::Gunner);
    }
}
