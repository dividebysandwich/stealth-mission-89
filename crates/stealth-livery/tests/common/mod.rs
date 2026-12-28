//! The aircraft's faces from the shipped model files, as the game takes them
//! (`src/livery/model.rs`).

use std::path::{Path, PathBuf};

use glam::{Affine3A, Quat, Vec3};
use stealth_livery::{Face, ramps};

/// Metres a unit of the aircraft's and ground units' models, and of the SAM sites'.
const SCALE: f32 = 1.0 / 16.384;
const SITE_SCALE: f32 = 8.0 * SCALE;

pub fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

struct Glb {
    json: serde_json::Value,
    bin: Vec<u8>,
}

fn glb(stem: &str) -> Glb {
    let data = std::fs::read(assets().join(format!("models/{stem}.glb"))).unwrap();
    let n = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
    Glb { json: serde_json::from_slice(&data[20..20 + n]).unwrap(), bin: data[28 + n..].to_vec() }
}

impl Glb {
    fn bytes(&self, accessor: usize) -> (&[u8], usize, u64) {
        let a = &self.json["accessors"][accessor];
        let v = &self.json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        let at = |j: &serde_json::Value| j["byteOffset"].as_u64().unwrap_or(0) as usize;
        let count = a["count"].as_u64().unwrap() as usize;
        (&self.bin[at(v) + at(a)..], count, a["componentType"].as_u64().unwrap())
    }

    #[allow(clippy::too_many_arguments)]
    fn faces(
        &self,
        node: usize,
        at: Affine3A,
        weight: f32,
        shown: bool,
        model: &str,
        out: &mut Vec<Face>,
    ) {
        let n = &self.json["nodes"][node];
        let name = n["name"].as_str().unwrap();
        let list = |k: &str| -> Option<Vec<f32>> {
            Some(n[k].as_array()?.iter().map(|v| v.as_f64().unwrap() as f32).collect())
        };
        let t = list("translation").map_or(Vec3::ZERO, |v| Vec3::from_slice(&v));
        let r = list("rotation").map_or(Quat::IDENTITY, |v| Quat::from_slice(&v));
        let s = list("scale").map_or(Vec3::ONE, |v| Vec3::from_slice(&v));
        let at = at * Affine3A::from_scale_rotation_translation(s, r, t);
        let weight = if name.contains("_lod1") || name.contains("_lod2") { 0.25 } else { weight };
        let shown = shown && ramps::in_flight(name);
        let rotor = name.contains("_part") && n["extras"]["state_slot"].as_u64() == Some(17);
        if let Some(m) = n["mesh"].as_u64()
            && ramps::node_takes_paint(name, rotor)
        {
            let scale = if ramps::sam_site(model) { SITE_SCALE } else { SCALE };
            for p in self.json["meshes"][m as usize]["primitives"].as_array().unwrap() {
                if p["mode"].as_u64().unwrap_or(4) != 4 {
                    continue;
                }
                let material = p["material"].as_u64().unwrap() as usize;
                let name = self.json["materials"][material]["name"].as_str().unwrap();
                let colour: u8 = name[4..7].parse().unwrap();
                let (b, count, _) =
                    self.bytes(p["attributes"]["POSITION"].as_u64().unwrap() as usize);
                let f = |i: usize| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
                let points: Vec<Vec3> = (0..count)
                    .map(|i| Vec3::new(f(i * 3), f(i * 3 + 1), f(i * 3 + 2)))
                    .map(|p| at.transform_point3(p) * scale)
                    .collect();
                let index: Vec<usize> = match p["indices"].as_u64() {
                    None => (0..count).collect(),
                    Some(i) => {
                        let (b, count, kind) = self.bytes(i as usize);
                        let size = if kind == 5125 { 4 } else { 2 };
                        (0..count)
                            .map(|i| match size {
                                4 => u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
                                    as usize,
                                _ => u16::from_le_bytes(b[i * 2..i * 2 + 2].try_into().unwrap())
                                    as usize,
                            })
                            .collect()
                    }
                };
                let start = out.len();
                out.extend(index.as_chunks::<3>().0.iter().map(|t| Face {
                    p: [points[t[0]], points[t[1]], points[t[2]]],
                    paint: false,
                    weight,
                    shown,
                }));
                ramps::find_paint(model, colour, &mut out[start..]);
            }
        }
        for c in n["children"].as_array().into_iter().flatten() {
            self.faces(c.as_u64().unwrap() as usize, at, weight, shown, model, out);
        }
    }
}

fn root(g: &Glb, model: &str) -> Option<Vec<Face>> {
    let i = g.json["nodes"].as_array().unwrap().iter().position(|n| n["name"] == model)?;
    let mut out = Vec::new();
    g.faces(i, Affine3A::IDENTITY, 1.0, true, model, &mut out);
    Some(out)
}

/// The faces of every aircraft that takes a livery.
#[allow(dead_code)]
pub fn models() -> Vec<(&'static str, Vec<Face>)> {
    let files = ["aircraft_blue", "aircraft_red", "drones"].map(glb);
    ramps::models()
        .map(|m| (m, files.iter().find_map(|g| root(g, m)).unwrap_or_else(|| panic!("no {m}"))))
        .collect()
}

/// The faces of every ground unit that takes one.
#[allow(dead_code)]
pub fn vehicles() -> Vec<(String, Vec<Face>)> {
    let mut files = std::collections::HashMap::new();
    ramps::vehicles()
        .map(|m| {
            let file = m.rsplit_once('_').unwrap().0.to_string();
            let g = files.entry(file.clone()).or_insert_with(|| glb(&file));
            let faces = root(g, &m).unwrap_or_else(|| panic!("no {m}"));
            (m, faces)
        })
        .collect()
}
