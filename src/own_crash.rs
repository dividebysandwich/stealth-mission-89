//! The player's own crash: the aircraft goes up in a fuel fireball with its tanks going off one
//! after the other, its wreckage thrown on the way it flew, and burns there; seen from outside
//! (`camera::switch_view`), far enough back for the whole blast, before MISSION OVER comes up.

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::camera::ViewState;
use crate::combat::{Combat, Kill};
use crate::explosions::{Blast, Breakup, Explosions, Wreck};
use crate::flight::{Aircraft, FlightEnd, Player};
use crate::settings::AppState;
use crate::world::{WU, WorldPos};

/// Seconds the crash is watched before the MISSION OVER page.
const WATCH_SECS: f32 = 7.0;
/// The external views' zoom steps for it (each halves the distance: the chase view 160 m back).
const ZOOM: i32 = -2;
/// This close to the ground (m) the aircraft crashed into it, not in the air.
const ON_GROUND_M: f32 = 5.0;
/// The wreckage off the ground is thrown up at this speed (m/s).
const THROWN_UP: f32 = 14.0;
/// The simulation's own blast for the crash site (seconds after, m away) is this one again.
const SAME_SECS: f32 = 10.0;
const SAME_M: f64 = 60.0;

/// The crash of the player's aircraft, until the next flight or sortie.
#[derive(Resource, Default)]
pub struct OwnCrash(Option<Crash>);

struct Crash {
    age: f32,
    at: DVec3,
    /// The view's zoom before (`ViewState::zoom`, `wheel_zoom`).
    zoom: (i32, f32),
}

impl OwnCrash {
    /// The aircraft is a wreck: not drawn, no cockpit to sit in.
    pub fn wrecked(&self) -> bool {
        self.0.is_some()
    }

    /// The crash is still being watched: no page over it yet.
    pub fn watching(&self) -> bool {
        self.0.as_ref().is_some_and(|c| c.age < WATCH_SECS)
    }
}

pub struct OwnCrashPlugin;

impl Plugin for OwnCrashPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OwnCrash>()
            .add_systems(
                Update,
                own_crash
                    .after(crate::combat::CombatSystems)
                    .before(crate::sim_render::SimRenderSystems)
                    .before(crate::fires::ignite)
                    .run_if(in_state(AppState::Flight))
                    .run_if(resource_exists::<Combat>),
            )
            .add_systems(OnExit(AppState::Flight), over);
    }
}

fn over(mut crash: ResMut<OwnCrash>, mut view: ResMut<ViewState>) {
    if let Some(c) = crash.0.take() {
        (view.zoom, view.wheel_zoom) = c.zoom;
    }
}

fn own_crash(
    mut crash: ResMut<OwnCrash>,
    mut combat: ResMut<Combat>,
    mut ex: ResMut<Explosions>,
    mut view: ResMut<ViewState>,
    player: Query<(&Aircraft, &WorldPos), With<Player>>,
    settings: Res<crate::settings::Settings>,
    scenery: Option<Res<crate::scenery::Scenery>>,
    time: Res<Time>,
) {
    let Ok((a, pos)) = player.single() else { return };
    if !matches!(a.ended, Some(FlightEnd::Crash | FlightEnd::BadLanding)) {
        if crash.wrecked() {
            over(crash, view);
        }
        return;
    }
    if let Some(c) = crash.0.as_mut() {
        c.age += time.delta_secs();
    } else {
        let agl = (a.altitude - a.ground_altitude) * WU as f32;
        let ground = agl < ON_GROUND_M;
        let at = if ground { pos.0 - DVec3::Y * agl as f64 } else { pos.0 };
        info!("own crash: at {at:.0}, {}", if ground { "on the ground" } else { "in the air" });
        ex.pending.push((at, Blast::Destroyed(Wreck::Fuel)));
        let mut vel = a.path_dir() * a.knots() * 0.514_444;
        if ground {
            vel.y = THROWN_UP;
        }
        let size = crate::sim_render::aircraft_size(settings.aircraft.spec().model_number());
        ex.breakups.push(Breakup { pos: at + DVec3::Y * 3.0, vel, size });
        // It burns on where it lies (not on the water).
        let water = scenery.is_some_and(|s| {
            s.surface(bevy::math::DVec2::new(at.x, -at.z)) == crate::scenery::Surface::Water
        });
        if ground && !water {
            let (east, north, _) = crate::world::bevy_to_wu(at);
            let (x, y) = ((east / 32.0) as i32, 0x8000 - (north / 32.0).ceil() as i32);
            combat.kills.push(Kill { x, y, vehicle: true });
        }
        crash.0 = Some(Crash { age: 0.0, at, zoom: (view.zoom, view.wheel_zoom) });
        (view.zoom, view.wheel_zoom) = (ZOOM, 0.0);
    }
    // A campaign's simulation blows the crash site up for everybody, up to seconds later: here
    // it has been.
    let Some(c) = crash.0.as_ref().filter(|c| c.age < SAME_SECS) else { return };
    combat.explosions.retain(|&(x, y, _, kind)| {
        let p = crate::sim_render::map_point(x as f64 + 0.5, y as f64 + 0.5, 0.0);
        let near = (p - c.at).with_y(0.0).length() < SAME_M;
        !(near && Blast::from_kind(kind) == Blast::Crash)
    });
}
