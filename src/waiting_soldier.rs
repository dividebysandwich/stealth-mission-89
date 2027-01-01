//! The waiting soldier in a custom pickup mission and its recording.
//! The animation is sampled from the Blender export so seeking needs no simulation.

use bevy::gltf::GltfMaterial;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use crate::combat::Combat;
use crate::mission::ActiveMission;
use crate::models::{ModelAssets, ModelLibrary, ModelState};
use crate::palette_material::{ATTRIBUTE_LIVERY, PaletteMaterial};
use crate::recordings::Playback;
use crate::sim_render::{SimObject, map_point, on_ground};
use crate::world::{Theater, WorldPos};

#[derive(Component, serde::Deserialize)]
pub(crate) struct Search {
    fps: u16,
    // Waist, neck, head, then three axes each for shoulder, elbow and wrist.
    search_cycle: Vec<[i16; 12]>,
}

impl Search {
    fn pose(&self, seconds: f64, state: &mut ModelState) {
        let frame = (seconds * f64::from(self.fps)) as usize % self.search_cycle.len();
        state.0[20..32].copy_from_slice(&self.search_cycle[frame]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    mut commands: Commands,
    mission: Option<Res<ActiveMission>>,
    combat: Option<Res<Combat>>,
    playback: Option<Res<Playback>>,
    theater: Option<Res<Theater>>,
    server: Res<AssetServer>,
    mut library: ResMut<ModelLibrary>,
    assets: ModelAssets,
    materials: Res<Assets<GltfMaterial>>,
    mut soldiers: Query<(Entity, &Search, &mut ModelState)>,
) {
    let Some(soldier) = mission.as_ref().and_then(|m| m.0.custom.as_ref()?.rescue()) else {
        return;
    };
    let Some(theater) = theater else { return };
    let time = if let Some(p) = playback {
        p.waiting().then(|| p.span().1)
    } else {
        combat.as_ref().and_then(|c| c.sim.custom_run()).filter(|r| !r.done[0]).map(|r| r.t)
    };
    if let Ok((entity, search, mut state)) = soldiers.single_mut() {
        if let Some(t) = time {
            search.pose(t, &mut state);
        } else {
            commands.entity(entity).try_despawn();
        }
        return;
    }
    let Some(t) = time else { return };
    let file = library.load(&server, "waiting-soldier-1");
    let Some(gltf) = assets.gltfs.get(&file) else { return };
    let name = "rescue_001";
    let Some(extras) = gltf
        .named_nodes
        .get(name)
        .and_then(|h| assets.nodes.get(h))
        .and_then(|n| n.extras.as_ref())
    else {
        return;
    };
    let Ok(search) = serde_json::from_str::<Search>(&extras.value) else { return };
    if search.search_cycle.is_empty() {
        return;
    }
    let Some(texture) = gltf
        .named_materials
        .get("pal_170")
        .and_then(|h| materials.get(h))
        .and_then(|m| m.base_color_texture.clone())
    else {
        return;
    };
    let Some(entity) =
        assets.spawn(&mut commands, &file, name, crate::palette_material::LEVEL_AIRCRAFT, false)
    else {
        return;
    };
    let mut state = ModelState::default();
    search.pose(t, &mut state);
    let at = map_point(soldier.x as f64, soldier.y as f64, 0.0);
    commands.entity(entity).insert((
        SimObject,
        search,
        Uniform(texture),
        state,
        WorldPos(on_ground(&theater.hills, at)),
        Transform::from_rotation(Quat::from_rotation_y(-(soldier.heading as f32).to_radians()))
            .with_scale(Vec3::splat(crate::player::AIRCRAFT_MODEL_SCALE as f32)),
    ));
}

#[derive(Component)]
pub(crate) struct Uniform(Handle<Image>);

/// Use the aircraft paint shader for the soldier's single embedded atlas. The
/// six meshes belong exclusively to waiting-soldier-1.glb. Convert their UVs once, even
/// when seeking back across the pickup creates another instance of the model.
pub(crate) fn dress(
    mut commands: Commands,
    soldiers: Query<(Entity, &Uniform), Added<Uniform>>,
    children: Query<&Children>,
    parts: Query<&Mesh3d>,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<crate::palette::Palette>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
) {
    for (root, uniform) in &soldiers {
        let Some(mut material) = materials.get(&palette.dry_material(170)).cloned() else {
            continue;
        };
        material.livery = Some(uniform.0.clone());
        let painted = MeshMaterial3d(materials.add(material));
        for part in children.iter_descendants(root) {
            let Ok(handle) = parts.get(part) else { continue };
            let Some(mut mesh) = meshes.get_mut(&handle.0) else { continue };
            if let Some(VertexAttributeValues::Float32x2(uv)) =
                mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0)
            {
                let light = Vec3::new(-0.3, 1.0, -0.2).normalize();
                let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|n| n.as_float3());
                let paint: Vec<_> = uv
                    .into_iter()
                    .enumerate()
                    .map(|(i, [u, v])| {
                        let n = normals.map_or(Vec3::Y, |ns| Vec3::from_array(ns[i]));
                        [u, v, 0.78 + 0.32 * n.dot(light)]
                    })
                    .collect();
                mesh.insert_attribute(ATTRIBUTE_LIVERY, paint);
            }
            commands.entity(part).insert(painted.clone());
        }
    }
}
