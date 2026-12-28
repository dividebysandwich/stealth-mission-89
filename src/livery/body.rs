//! An aircraft model's faces laid out for its livery: gathered from its loaded file, laid out in
//! the background, and its meshes made again with each face's place on the texture.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use bevy::gltf::{Gltf, GltfMaterial, GltfNode};
use bevy::prelude::*;
use stealth_livery::{Anchors, Atlas, Face, ramps, unwrap};

use crate::models::ModelAssets;
use crate::palette::index_from_name;
use crate::palette_material::ATTRIBUTE_LIVERY;

/// The faces of each of a model's meshes (into `Body::atlas`' faces), in its triangles' order.
type Parts = HashMap<AssetId<Mesh>, Range<usize>>;

/// A model ready to be painted.
pub struct Body {
    pub atlas: Atlas,
    pub anchors: Anchors,
    parts: Parts,
}

impl ModelAssets<'_> {
    /// The faces of an aircraft model (in metres, at rest) and which are whose; None until its
    /// file is loaded, or for a model that takes no livery.
    pub(super) fn livery_faces(
        &self,
        file: &Handle<Gltf>,
        model: &str,
    ) -> Option<(Vec<Face>, Parts)> {
        ramps::of(model)?;
        let scale = metres(model);
        let g = self.gltfs.get(file)?;
        let root = g.named_nodes.get(model)?;
        let materials: HashMap<AssetId<GltfMaterial>, &str> =
            g.named_materials.iter().map(|(n, h)| (h.id(), n.as_ref())).collect();
        let (mut faces, mut parts) = (Vec::new(), Parts::new());
        let mut todo = vec![(root.clone(), Transform::IDENTITY, 1.0, true)];
        while let Some((h, parent, weight, shown)) = todo.pop() {
            let Some(node) = self.nodes.get(&h) else { continue };
            let name = node.name.as_str();
            let at = parent.mul_transform(node.transform);
            // The coarser detail levels take less of the texture.
            let weight =
                if name.contains("_lod1") || name.contains("_lod2") { 0.25 } else { weight };
            let shown = shown && ramps::in_flight(name);
            if ramps::node_takes_paint(name, turns(node))
                && let Some(mesh) = node.mesh.as_ref().and_then(|m| self.meshes.get(m))
            {
                for prim in &mesh.primitives {
                    let colour = prim
                        .material
                        .as_ref()
                        .and_then(|m| materials.get(&m.id()))
                        .and_then(|n| index_from_name(n));
                    let Some(colour) = colour else { continue };
                    if parts.contains_key(&prim.mesh.id()) {
                        continue;
                    }
                    let start = faces.len();
                    faces.extend(self.triangles(&prim.mesh).into_iter().map(|t| {
                        let p = t.map(|v| at.transform_point(v) * scale);
                        Face { p, paint: false, weight, shown }
                    }));
                    ramps::find_paint(model, colour, &mut faces[start..]);
                    parts.insert(prim.mesh.id(), start..faces.len());
                }
            }
            todo.extend(node.children.iter().map(|c| (c.clone(), at, weight, shown)));
        }
        Some((faces, parts))
    }
}

/// The model file with root node `model`.
pub(super) fn file_of(model: &str) -> &str {
    if ramps::sam_site(model) {
        model.rsplit_once('_').map_or(model, |(file, _)| file)
    } else {
        crate::model_files::file_of_node(model)
    }
}

/// Metres a model's unit (the SAM sites' are the scenery's: a world unit).
fn metres(model: &str) -> f32 {
    let unit =
        if ramps::sam_site(model) { crate::world::WU } else { crate::player::AIRCRAFT_MODEL_SCALE };
    unit as f32
}

/// A rotor: turned by state slot 17.
fn turns(node: &GltfNode) -> bool {
    node.name.contains("_part")
        && node
            .extras
            .as_ref()
            .and_then(|x| serde_json::from_str::<serde_json::Value>(&x.value).ok())
            .is_some_and(|v| v["state_slot"].as_u64() == Some(17))
}

impl Body {
    pub fn new((faces, parts): (Vec<Face>, Parts)) -> Arc<Self> {
        let anchors = Anchors::of(&faces);
        Arc::new(Self { atlas: unwrap(faces), anchors, parts })
    }

    /// The model's meshes.
    pub fn meshes(&self) -> impl Iterator<Item = AssetId<Mesh>> {
        self.parts.keys().copied()
    }

    /// Which faces are in these meshes.
    pub fn faces_of(&self, meshes: impl Iterator<Item = AssetId<Mesh>>) -> Vec<bool> {
        let mut shown = vec![false; self.atlas.faces.len()];
        for r in meshes.filter_map(|m| self.parts.get(&m)) {
            shown[r.clone()].fill(true);
        }
        shown
    }

    /// Whether any face of a model's mesh takes paint.
    pub fn paints(&self, mesh: AssetId<Mesh>) -> bool {
        self.parts.get(&mesh).is_some_and(|r| self.atlas.uv[r.clone()].iter().any(Option::is_some))
    }

    /// A face's corners on the texture and its light (`ATTRIBUTE_LIVERY`).
    fn corners(&self, face: usize) -> [[f32; 3]; 3] {
        let shade = ramps::shade(self.atlas.faces[face].normal()).powf(2.2);
        self.atlas.uv[face].map_or([[0.0; 3]; 3], |uv| uv.map(|v| [v.x, v.y, shade]))
    }

    /// Mesh `of` (its triangles `tris`, in its own frame) with its places on the texture: only
    /// the triangles `kept`, given by number and whether they are turned over (the inside of the
    /// hull: without paint), or all.
    pub fn mesh(
        &self,
        of: AssetId<Mesh>,
        tris: &[[Vec3; 3]],
        kept: Option<&[(u32, bool)]>,
    ) -> Option<Mesh> {
        let part = self.parts.get(&of)?.clone();
        if part.len() != tris.len() {
            return None;
        }
        let all: Vec<(u32, bool)>;
        let kept = match kept {
            Some(k) => k,
            None => {
                all = (0..tris.len() as u32).map(|i| (i, false)).collect();
                &all
            }
        };
        let mut points = Vec::with_capacity(kept.len());
        let mut livery = Vec::with_capacity(kept.len() * 3);
        for &(i, turned) in kept {
            let t = tris[i as usize];
            if turned {
                points.push([t[0], t[2], t[1]]);
                livery.extend([[0.0; 3]; 3]);
            } else {
                points.push(t);
                livery.extend(self.corners(part.start + i as usize));
            }
        }
        let mut m = crate::models::triangle_mesh(&points);
        m.insert_attribute(ATTRIBUTE_LIVERY, livery);
        Some(m)
    }
}
