//! The clouds' ground table (`data/ground.bin`) is made from the theaters.

use std::path::Path;

use stealth_formats::{ALL_THEATERS, theater_span_at};
use stealth_mission::GameData;
use stealth_mission::weather::{climate, ground};

/// Cells of the reliefs (stealth_sim::relief) along a 512 km block, and metres per step.
const RELIEF_DIM: usize = 256;
const RELIEF_STEP_M: f32 = 32.0;

fn data() -> GameData {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mission");
    GameData::load_json(&dir).expect("assets/mission")
}

/// `SM89_WRITE_GROUND=1` writes the table; the theaters changed when this fails.
#[test]
fn the_clouds_know_the_theaters_ground() {
    let data = data();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut table = Vec::new();
    for (t, code) in ALL_THEATERS.iter().enumerate() {
        let dim = theater_span_at(t).cells(RELIEF_DIM);
        let relief = std::fs::read(root.join(format!("../../assets/theaters/{code}.relief")))
            .expect("a relief");
        let water = data.theaters[t].water_grid(dim);
        // Each square's mean over its cells.
        let n = RELIEF_DIM / ground::PER_BLOCK;
        for row in (0..dim).step_by(n) {
            for col in (0..dim).step_by(n) {
                let cells = || (0..n * n).map(move |k| (row + k / n) * dim + col + k % n);
                let mean = |f: &dyn Fn(usize) -> f32| cells().map(f).sum::<f32>() / (n * n) as f32;
                let height = mean(&|i| relief[i] as f32 * RELIEF_STEP_M);
                table.push(ground::pack(height, mean(&|i| !water[i] as u8 as f32)));
            }
        }
    }
    if std::env::var_os("SM89_WRITE_GROUND").is_some() {
        std::fs::write(root.join("data/ground.bin"), &table).unwrap();
        return;
    }
    assert!(
        ground::table() == table,
        "make it again: SM89_WRITE_GROUND=1 cargo test --test ground"
    );
}

#[test]
fn a_campaigns_month_is_its_theaters() {
    let data = data();
    for (t, th) in data.theaters.iter().enumerate() {
        for era in std::iter::once(Default::default()).chain(th.periods()) {
            assert_eq!(climate::month(t, era), th.date_for(era).0, "{} {era:?}", ALL_THEATERS[t]);
        }
    }
}
