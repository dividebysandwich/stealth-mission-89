//! The ALARM's parachute (`stealth_sim::alarm`): while a loiter shot hangs under it, nose
//! down, the canopy (the pilot's, `spawn_canopy`, scaled down) is drawn over its tail; it is
//! gone the moment the missile cuts it away and falls onto a radar, or destroys itself.

use bevy::math::DVec3;
use bevy::prelude::*;
use stealth_sim::N_PROJ;
use stealth_sim::alarm::Phase;

use crate::combat::Combat;
use crate::models::ModelAssets;
use crate::sim_render::{CANOPY_RISERS, SimObject, projectile_pose, spawn_canopy};
use crate::world::WorldPos;

/// The canopy against the pilot's: some 3.4 m across the skirt.
const CANOPY_SCALE: f32 = 0.5;
/// The rigging meets at the missile's tail, this far above its middle (m) hanging nose down:
/// the canopy's origin (its wearer's feet) the risers' length below that.
const TAIL: f64 = 2.15 - (CANOPY_RISERS * CANOPY_SCALE) as f64;

/// The canopy of each projectile slot under its chute.
#[derive(Resource, Default)]
pub struct AlarmChutes {
    canopies: [Option<Entity>; N_PROJ],
}

/// Draws the canopies of the ALARMs hanging under their chutes.
pub fn sync_alarm_chutes(
    mut commands: Commands,
    combat: Res<Combat>,
    mut chutes: ResMut<AlarmChutes>,
    assets: ModelAssets,
    mut q: Query<(&mut WorldPos, &mut Visibility), With<SimObject>>,
) {
    let projs = combat.sim.projectiles();
    for s in 0..N_PROJ {
        let hanging = projs
            .get(s)
            .is_some_and(|m| m.ttl != 0 && m.loiter.is_some_and(|g| g.phase == Phase::Chute));
        let pose = if hanging { projectile_pose(&combat, s) } else { None };
        let Some((at, _)) = pose else {
            if let Some(e) = chutes.canopies[s].take() {
                commands.entity(e).try_despawn();
            }
            continue;
        };
        let e = *chutes.canopies[s].get_or_insert_with(|| {
            let canopy = spawn_canopy(&mut commands, &assets);
            commands.entity(canopy).insert(Transform::from_scale(Vec3::splat(CANOPY_SCALE)));
            canopy
        });
        if let Ok((mut pos, mut v)) = q.get_mut(e) {
            pos.0 = at + DVec3::Y * TAIL;
            v.set_if_neq(Visibility::Inherited);
        }
    }
}
