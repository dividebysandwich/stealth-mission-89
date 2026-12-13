//! What stands on the patch of ground the radar's SAR picture is of (`ground_radar::
//! SarPicture`), as a camera straight above it sees it: the world's geometry there (the
//! theater's objects, the generated towns and trees, vehicles, ships and parked aircraft)
//! drawn from above into the picture's cells, each keeping its highest point
//! (`ground_radar::Overhead`). The radar then lights that picture from where it is.
//!
//! It is drawn here from the meshes themselves and not by a camera of the renderer's: the
//! picture is the same whatever draws the world (and whether anything does), each model is
//! taken at its finest detail level however far the aircraft is from it, and there is no
//! picture to read back.

use std::collections::HashMap;

use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemParam;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use crate::ground_radar::{Ground, Overhead, SAR_CELLS, SarPatch};
use crate::models::{LodLevel, ModelState};
use crate::palette_material::{TAG_DOT, TAG_HOT, TAG_WARM};

/// Models this far (metres) over the ground are in flight: not in the picture (a moving
/// target is smeared out of a real one).
const AIRBORNE_M: f32 = 60.0;
/// A mesh no higher than the first (metres, half its height) and no further over the ground
/// than the second is drawn on the ground, not standing on it.
const FLAT_M: f32 = 0.15;
const DRAWN_M: f32 = 3.0;

#[derive(SystemParam)]
pub struct SarScene<'w, 's> {
    origin: Option<Res<'w, crate::world::FloatingOrigin>>,
    meshes: Res<'w, Assets<Mesh>>,
    #[allow(clippy::type_complexity)]
    solids: Query<
        'w,
        's,
        (
            Entity,
            &'static Mesh3d,
            &'static GlobalTransform,
            Option<&'static Aabb>,
            &'static MeshTag,
        ),
    >,
    #[allow(clippy::type_complexity)]
    nodes: Query<
        'w,
        's,
        (
            Option<&'static ChildOf>,
            Option<&'static LodLevel>,
            Option<&'static Visibility>,
            Has<ModelState>,
            Has<crate::scenery::SceneryBlock>,
        ),
    >,
    lods: Query<'w, 's, &'static LodLevel>,
}

impl SarScene<'_, '_> {
    /// The picture from above of what stands on `patch`.
    pub fn overhead(&self, patch: &SarPatch, ground: &impl Ground) -> Overhead {
        let mut out = Overhead::default();
        let origin = self.origin.as_ref().map_or(bevy::math::DVec3::ZERO, |o| o.origin);
        // The patch's middle from the floating origin (metres east, north), and a point there
        // (Bevy's x east, y up, z south) in cells across and up the picture and metres up.
        let mid = Vec2::new((patch.centre.x - origin.x) as f32, (patch.centre.y + origin.z) as f32);
        let (right, up) = (patch.right.as_vec2(), patch.up.as_vec2());
        let (n, per_m) = (SAR_CELLS as f32, SAR_CELLS as f32 / patch.side as f32);
        let cells = |p: Vec3| {
            let d = Vec2::new(p.x, -p.z) - mid;
            Vec3::new(
                d.dot(right) * per_m + n * 0.5,
                d.dot(up) * per_m + n * 0.5,
                (p.y as f64 + origin.y) as f32,
            )
        };
        // Each model's finest detail level.
        let mut finest: HashMap<Entity, u32> = HashMap::new();
        for l in &self.lods {
            finest.entry(l.root).and_modify(|f| *f = (*f).min(l.level)).or_insert(l.level);
        }
        for (entity, mesh, at, aabb, tag) in &self.solids {
            if tag.0 & TAG_DOT != 0 {
                continue;
            }
            let m = at.affine();
            // Near the patch at all.
            if let Some(b) = aabb {
                let c = cells(m.transform_point3a(b.center).into());
                let r = (m.matrix3 * b.half_extents).length() * per_m
                    + b.half_extents.length() * m.matrix3.x_axis.length() * per_m;
                if c.x < -r || c.y < -r || c.x > n + r || c.y > n + r {
                    continue;
                }
            }
            if !self.stands(entity, &finest) {
                continue;
            }
            let Some(mesh) = self.meshes.get(&mesh.0) else { continue };
            if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
                continue;
            }
            let Ok(Some(VertexAttributeValues::Float32x3(pos))) =
                mesh.try_attribute_option(Mesh::ATTRIBUTE_POSITION)
            else {
                continue;
            };
            // Not what is in flight over the patch, nor what is drawn flat on the ground (a
            // runway's markings float a little over it to be seen from afar).
            let over = |p: Vec3| {
                (p.y as f64 + origin.y) as f32
                    - ground.height(p.x as f64 + origin.x, -(p.z as f64 + origin.z))
            };
            if over(at.translation()) > AIRBORNE_M {
                continue;
            }
            if let Some(b) = aabb {
                let height = (m.matrix3 * b.half_extents)
                    .y
                    .abs()
                    .max(b.half_extents.y * m.matrix3.y_axis.y.abs());
                if height < FLAT_M && over(m.transform_point3a(b.center).into()) < DRAWN_M {
                    continue;
                }
            }
            let made = tag.0 & (TAG_WARM | TAG_HOT) != 0;
            let corner = |i: usize| pos.get(i).map(|&p| cells(m.transform_point3(p.into())));
            let mut draw = |i: [usize; 3]| {
                if let (Some(a), Some(b), Some(c)) = (corner(i[0]), corner(i[1]), corner(i[2])) {
                    out.triangle([a, b, c], made);
                }
            };
            match mesh.try_indices_option() {
                Ok(Some(Indices::U16(ix))) => ix
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .for_each(|t| draw([t[0] as usize, t[1] as usize, t[2] as usize])),
                Ok(Some(Indices::U32(ix))) => ix
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .for_each(|t| draw([t[0] as usize, t[1] as usize, t[2] as usize])),
                Ok(None) => (0..pos.len() / 3).for_each(|t| draw([t * 3, t * 3 + 1, t * 3 + 2])),
                Err(_) => {}
            }
        }
        out
    }

    /// A mesh is part of the world's standing geometry as it is now: of a model or a scenery
    /// block, in the model's finest detail level, and not switched off (a part of another
    /// state of the model's, a hidden model).
    fn stands(&self, mesh: Entity, finest: &HashMap<Entity, u32>) -> bool {
        let (mut e, mut world) = (mesh, false);
        // (Models are a few nodes deep.)
        for _ in 0..16 {
            let Ok((parent, lod, visibility, model, block)) = self.nodes.get(e) else {
                return false;
            };
            match lod {
                Some(l) if finest.get(&l.root) != Some(&l.level) => return false,
                Some(_) => {}
                None if visibility == Some(&Visibility::Hidden) => return false,
                None => {}
            }
            world |= model || block;
            match parent {
                Some(p) => e = p.parent(),
                None => break,
            }
        }
        world
    }
}
