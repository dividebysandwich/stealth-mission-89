//! Which model file holds a model number, and its root node's name.
//!
//! Models are numbered across files. The aircraft family (0-99, and from 200: `NEW_MODELS`) is
//! split by faction (tools/models/model_files.py, which these lists mirror): `aircraft_blue`
//! holds the western aircraft, `aircraft_red` the Soviet and Russian ones, `aircraft` the stores
//! the jets hang and their racks, the missiles in flight, the supply drop and the wreck. Their
//! nodes are all named `aircraft_NNN`, whatever their file. 100-109 are the drones'
//! (`drones_NNN`, drones.glb), 110-199 the low-level air defences' and the ships' guns
//! (`aaa_NNN`, aaa.glb), 300-399 the drivable ground vehicles' (`vehicles_NNN`, vehicles.glb,
//! tools/models/humvee.py).

/// The drones' first model number (drones.glb).
pub const DRONE_MODELS: i32 = 100;
/// The air defences' first model number (aaa.glb).
pub const AAA_MODELS: i32 = 110;
/// The ground vehicles' first model number (vehicles.glb): the HMMWV M1151 is 300.
pub const VEHICLE_MODELS: i32 = 300;
/// The aircraft family's numbers after the first hundred.
pub const NEW_MODELS: std::ops::Range<i32> = 200..300;
/// The aircraft family's files.
pub const AIRCRAFT_FILES: [&str; 3] = ["aircraft", "aircraft_blue", "aircraft_red"];

/// The western aircraft (`aircraft_blue`).
const BLUE: &[i32] = &[
    3,   // F/A-18D
    5,   // F-14
    8,   // F-4E
    19,  // Mirage F1
    20,  // F-5
    21,  // F-15C
    23,  // F-16
    24,  // F-117A
    25,  // UH-60
    26,  // F/A-18C
    27,  // A-6
    29,  // F-111
    30,  // C-5
    32,  // A-10
    34,  // F-15E
    37,  // F-35C
    43,  // AH-1Z
    45,  // Tornado
    46,  // RAH-66
    47,  // AV-8B
    48,  // OH-58D
    49,  // CH-47
    75,  // F-22A
    76,  // C-130 / AC-130
    77,  // AH-64
    78,  // MH-60R
    79,  // F/A-18E
    81,  // EA-18G
    200, // Rafale
    205, // Typhoon
    211, // A-4E
];
/// The Soviet and Russian aircraft (`aircraft_red`).
const RED: &[i32] = &[0, 2, 4, 6, 7, 9, 13, 14, 16, 17, 18, 22, 28, 31, 33, 38, 39, 40];

/// The aircraft family's numbers.
fn aircraft_family(model: i32) -> bool {
    (0..DRONE_MODELS).contains(&model) || NEW_MODELS.contains(&model)
}

/// The file (stem, `models/<stem>.glb`) holding model `model`.
pub fn file_of(model: i32) -> &'static str {
    if aircraft_family(model) {
        if BLUE.contains(&model) {
            "aircraft_blue"
        } else if RED.contains(&model) {
            "aircraft_red"
        } else {
            "aircraft"
        }
    } else if model >= VEHICLE_MODELS {
        "vehicles"
    } else if model >= AAA_MODELS {
        "aaa"
    } else {
        "drones"
    }
}

/// The root node's name of model `model` (`aircraft_024`, `drones_102`, `aaa_123`).
pub fn node_of(model: i32) -> String {
    let family = match file_of(model) {
        "drones" => "drones",
        "aaa" => "aaa",
        "vehicles" => "vehicles",
        _ => "aircraft",
    };
    format!("{family}_{:03}", model.clamp(0, 999))
}

/// The file holding a numbered model's node (its root, `aircraft_024`, or a node under it,
/// `aircraft_024_lod0`).
pub fn file_of_node(name: &str) -> &'static str {
    let mut parts = name.split('_');
    let family = parts.next().unwrap_or_default();
    let number = parts.next().and_then(|n| n.get(..3)?.parse().ok());
    match (family, number) {
        ("drones", _) => "drones",
        ("aaa", _) => "aaa",
        ("vehicles", _) => "vehicles",
        ("aircraft", Some(n)) => file_of(n),
        _ => {
            debug_assert!(false, "{name}: not a numbered model");
            "aircraft"
        }
    }
}

/// The asset path of the file holding a numbered model's node.
#[cfg(test)]
pub fn glb_of_node(name: &str) -> std::path::PathBuf {
    crate::asset_path::asset(&format!("models/{}.glb", file_of_node(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The root nodes (models) of a shipped model file (its glTF JSON chunk).
    fn roots(stem: &str) -> Vec<String> {
        let data = std::fs::read(crate::asset_path::asset(&format!("models/{stem}.glb"))).unwrap();
        let len = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&data[20..20 + len]).unwrap();
        j["scenes"][0]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| j["nodes"][i.as_u64().unwrap() as usize]["name"].as_str().unwrap().to_string())
            .collect()
    }

    /// Every model of the aircraft family is in the file the lists say, once.
    #[test]
    fn aircraft_models_are_in_their_files() {
        let mut seen = std::collections::HashSet::new();
        for stem in AIRCRAFT_FILES {
            for name in roots(stem) {
                assert_eq!(file_of_node(&name), stem, "{name} is in {stem}.glb");
                assert!(seen.insert(name.clone()), "{name} is in two files");
            }
        }
        for model in (0..DRONE_MODELS).chain(BLUE.iter().chain(RED).copied()) {
            assert!(seen.contains(&node_of(model)), "model {model} is in no file");
        }
    }

    /// The flyable aircraft, the AI's, the stores and the other numbered models all name a
    /// model their file has.
    #[test]
    fn every_model_used_is_in_its_file() {
        let mut files = std::collections::HashMap::new();
        let mut has = |name: &str| {
            let stem = file_of_node(name);
            files.entry(stem).or_insert_with(|| roots(stem)).iter().any(|r| r == name)
        };
        for kind in crate::aircraft::AircraftKind::ALL {
            let model = kind.spec().model;
            assert!(has(model), "{kind:?}: {model}");
        }
        let data = stealth_host::theater::sim_tables().expect("assets/sim/units.ron");
        for (i, t) in data.aircraft.iter().enumerate() {
            let model = i32::from(t.model);
            if (0..DRONE_MODELS).contains(&model) || NEW_MODELS.contains(&model) {
                assert!(has(&node_of(model)), "aircraft type {i}: model {model}");
            }
        }
        for model in crate::stores::table_models() {
            assert!(has(&node_of(model)), "store table model {model}");
        }
    }

    #[test]
    fn files_and_nodes() {
        assert_eq!(file_of(23), "aircraft_blue");
        assert_eq!(file_of(22), "aircraft_red");
        assert_eq!(file_of(44), "aircraft");
        assert_eq!(file_of(102), "drones");
        assert_eq!(file_of(123), "aaa");
        assert_eq!(file_of(200), "aircraft_blue");
        assert_eq!(node_of(5), "aircraft_005");
        assert_eq!(node_of(107), "drones_107");
        assert_eq!(node_of(153), "aaa_153");
        assert_eq!(file_of_node("aircraft_024_lod0"), "aircraft_blue");
        assert_eq!(file_of_node("drones_102"), "drones");
        assert_eq!(file_of(300), "vehicles");
        assert_eq!(node_of(300), "vehicles_300");
        assert_eq!(file_of_node("vehicles_300_lod0"), "vehicles");
    }
}
