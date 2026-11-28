//! The carriers' jet blast deflectors (`aaa_143`, tools/models/air_defence.py `deflector`):
//! one behind each catapult (`stealth_sim::catapult`), clear of the tail of the longest jet
//! held on it. A panel lying in the deck rises on its rams, hinged at its forward edge, when
//! an aircraft is put on the catapult, turns the blast of its run-up upwards, and lies down
//! again once the shuttle has thrown it off. The launches are the shooters'
//! ([`crate::catapult_crew::launch_phase`]).

use bevy::prelude::*;
use stealth_sim::catapult::{CATAPULTS, CatPose, Phase};
use stealth_sim::oflags;

use crate::combat::Combat;
use crate::flight::{Aircraft, Player};
use crate::models::{ModelAssets, ModelLibrary, ModelState};
use crate::settings::AppState;
use crate::world::{Theater, WU, WorldPos, wu_to_bevy};

pub struct BlastDeflectorPlugin;

impl Plugin for BlastDeflectorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Deflectors>()
            .add_systems(OnExit(AppState::Flight), despawn)
            .add_systems(
                Update,
                (spawn, pose)
                    .chain()
                    .after(crate::sea::SeaSystems)
                    .after(crate::flight::FlightSystems)
                    .run_if(in_state(AppState::Flight))
                    .run_if(resource_exists::<Combat>),
            );
    }
}

/// The model (air_defence.py `DEFLECTOR`) and the slots turning its panel, its rams'
/// cylinders and their rods (`DEFLECTOR_SLOTS`).
pub(crate) const MODEL: &str = "aaa_143";
const PANEL_SLOT: usize = 21;
const CYLINDER_SLOT: usize = 22;
const ROD_SLOT: usize = 23;
/// The hinge behind the aircraft's hold-back point (m): clear of the tails of the longest
/// jets (about 11.5 m behind their reference points).
const BEHIND_M: f64 = 13.0;
/// The model's geometry (m, air_defence.py `JBD_*`): the hinge's height over the deck (on the
/// panel's back, so none of it sinks into the deck as it rises), the rams' pivots on the pit's
/// floor (aft, up from the hinge's foot) and on the panel's back (along it from the hinge).
const HINGE_Z: f32 = 0.06;
const RAM_BASE: (f32, f32) = (-3.9, -0.5);
const RAM_TOP: (f32, f32) = (-2.4, 0.0);
/// Raised, the panel stands this far up from the deck (rad).
pub(crate) const RAISED: f32 = 55.0 * std::f32::consts::PI / 180.0;
/// Seconds to raise it and to lower it, and how long it stays up once the shuttle fires.
const RAISE_S: f32 = 3.0;
const LOWER_S: f32 = 2.0;
const HOLD_S: f32 = 0.5;

#[derive(Resource, Default)]
struct Deflectors {
    panels: Vec<Deflector>,
    /// The carriers looked for (none on this theater, or the model not loaded yet: again).
    done: bool,
}

struct Deflector {
    entity: Entity,
    carrier: usize,
    cat: usize,
    /// The hinge's middle (wu east, north) and the launch heading (rad).
    east: f64,
    north: f64,
    heading: f64,
    /// How far up the panel is (rad, 0 lying in the deck).
    angle: f32,
    /// Seconds it stays up after the shot.
    hold: f32,
}

/// Where catapult `p`'s deflector is hinged (wu east, north).
pub(crate) fn hinge(p: &CatPose) -> (f64, f64) {
    p.along(-BEHIND_M / WU)
}

/// The model's slots with the panel `angle` (rad) up: the panel's, its rams' cylinders' and
/// rods' turns (the engine's turns about x: BAM, the negative of the angle).
pub(crate) fn slots(state: &mut ModelState, angle: f32) {
    let (s, c) = angle.sin_cos();
    // The rod's pivot on the panel's back, the panel turned up about its hinge.
    let (ty, tz) = RAM_TOP;
    let top = (ty * c + tz * s, HINGE_Z - ty * s + tz * c);
    let (by, bz) = RAM_BASE;
    // The cylinder points from its pivot at the rod's (laid along +y at rest, the rod -y).
    let lean = (top.1 - bz).atan2(top.0 - by);
    let bam = |a: f32| (-a / std::f32::consts::TAU * 65536.0).round() as i32 as i16;
    state.0[PANEL_SLOT] = bam(-angle);
    state.0[CYLINDER_SLOT] = bam(lean);
    state.0[ROD_SLOT] = bam(lean + angle);
}

/// How far up a deflector stands `s` seconds after the shuttle fired (rad): held a moment,
/// then lowered (the menu's launches; the game's follow the launch phases).
pub(crate) fn after_shot(s: f32) -> f32 {
    RAISED * (1.0 - ((s - HOLD_S) / LOWER_S).clamp(0.0, 1.0))
}

fn spawn(
    mut commands: Commands,
    mut deflectors: ResMut<Deflectors>,
    combat: Res<Combat>,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    assets: ModelAssets,
) {
    if deflectors.done {
        return;
    }
    let sim = &combat.sim;
    // The world not there yet (a client's before the host sends it).
    if sim.objects().is_empty() {
        return;
    }
    let file = library.load(&server, "aaa");
    let mut panels: Vec<Deflector> = Vec::new();
    for b in (0..sim.objects().len()).filter(|&b| sim.objects()[b].flags & oflags::CARRIER != 0) {
        for cat in 0..CATAPULTS {
            let Some(entity) = assets.spawn(
                &mut commands,
                &file,
                MODEL,
                crate::palette_material::LEVEL_AIRCRAFT,
                false,
            ) else {
                // Not loaded yet: again next frame.
                for d in panels.drain(..) {
                    commands.entity(d.entity).try_despawn();
                }
                return;
            };
            let p = sim.catapult(b, cat);
            let (east, north) = hinge(&p);
            commands.entity(entity).insert((
                WorldPos(wu_to_bevy(east, north, crate::sea::DECK_WU as f64)),
                Transform::from_scale(Vec3::splat(crate::player::AIRCRAFT_MODEL_SCALE as f32)),
                Visibility::Inherited,
            ));
            panels.push(Deflector {
                entity,
                carrier: b,
                cat,
                east,
                north,
                heading: p.heading_rad(),
                angle: 0.0,
                hold: 0.0,
            });
        }
    }
    deflectors.panels = panels;
    deflectors.done = true;
}

fn despawn(mut commands: Commands, mut deflectors: ResMut<Deflectors>) {
    for d in deflectors.panels.drain(..) {
        commands.entity(d.entity).try_despawn();
    }
    deflectors.done = false;
}

fn pose(
    time: Res<Time>,
    mut deflectors: ResMut<Deflectors>,
    combat: Res<Combat>,
    theater: Option<Res<Theater>>,
    decks: Res<crate::sea::Decks>,
    player: Query<&Aircraft, With<Player>>,
    mut q: Query<(&mut WorldPos, &mut Transform, &mut ModelState)>,
) {
    let dt = time.delta_secs();
    let own = player.single().ok();
    let deck_list = theater.as_deref().map_or(&[][..], |t| &t.decks[..]);
    for d in &mut deflectors.panels {
        let phase = crate::catapult_crew::launch_phase(&combat.sim, own, d.carrier, d.cat);
        let up = match phase {
            Some(Phase::Tension | Phase::Shoot) => {
                d.hold = HOLD_S;
                true
            }
            // The shuttle runs: a moment more, then down before the next one taxies over it.
            _ if d.hold > 0.0 => {
                d.hold -= dt;
                true
            }
            _ => false,
        };
        d.angle = if up {
            (d.angle + RAISED / RAISE_S * dt).min(RAISED)
        } else {
            (d.angle - RAISED / LOWER_S * dt).max(0.0)
        };
        let Ok((mut pos, mut tf, mut state)) = q.get_mut(d.entity) else { continue };
        // In the deck, riding the sea with it.
        let mut at = wu_to_bevy(d.east, d.north, crate::sea::DECK_WU as f64);
        let turn = Quat::from_rotation_y(-d.heading as f32);
        let rot = match crate::sea::on_deck(deck_list, &decks.motion, at) {
            Some((lift, tilt)) => {
                at.y += lift;
                tilt * turn
            }
            None => turn,
        };
        pos.0 = at;
        tf.rotation = rot;
        slots(&mut state, d.angle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slots' turns back to angles (rad).
    fn angles(angle: f32) -> (f32, f32, f32) {
        let mut state = ModelState::default();
        slots(&mut state, angle);
        let rad = |v: i16| -(v as f32) / 65536.0 * std::f32::consts::TAU;
        (rad(state.0[PANEL_SLOT]), rad(state.0[CYLINDER_SLOT]), rad(state.0[ROD_SLOT]))
    }

    #[test]
    fn rams_follow_the_panel_up() {
        // Lying in the deck: the panel flat, the rams nearly flat along it under the deck.
        let (panel, cyl, rod) = angles(0.0);
        assert!(panel.abs() < 1e-3);
        assert!((0.0..0.5).contains(&cyl), "{cyl}");
        assert!((rod - cyl).abs() < 1e-3);
        // Raised: the panel's far edge up (a turn about x lifting -y), the rams steeper.
        let (panel, cyl, rod) = angles(RAISED);
        assert!((panel + RAISED).abs() < 1e-3, "{panel}");
        assert!(cyl > 0.6 && cyl < 1.2, "{cyl}");
        // The rod in the panel's frame turns the panel's angle back plus the ram's.
        assert!((rod - (cyl + RAISED)).abs() < 1e-3, "{rod}");
    }
}
