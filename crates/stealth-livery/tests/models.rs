//! Every aircraft model takes paint: enough of it, laid out without overlaps, with places for
//! its markings.

mod common;

use std::collections::BTreeMap;

use stealth_livery::{Anchors, Texels, unwrap};

#[test]
fn every_model_takes_paint() {
    for (model, faces) in common::models() {
        let area = |paint: bool| -> f32 {
            faces
                .iter()
                .filter(|f| f.weight >= 1.0 && (f.paint || !paint))
                .map(|f| (f.p[1] - f.p[0]).cross(f.p[2] - f.p[0]).length() / 2.0)
                .sum()
        };
        let share = area(true) / area(false);
        let anchors = Anchors::of(&faces);
        let names: BTreeMap<_, _> = anchors.iter().map(|(n, a)| (n, a.radius)).collect();
        let started = std::time::Instant::now();
        let atlas = unwrap(faces);
        let laid = started.elapsed();
        let texels = Texels::new(&atlas, 512);
        let used = texels.len() as f32 / (512.0 * 512.0);
        println!(
            "{model}: paint {share:.2}, {} charts, {:.0} texels a metre at 512, {used:.2} used, \
             laid out in {laid:?}, {names:.2?}",
            atlas.charts.len(),
            512.0 / atlas.charts.iter().map(|c| c.metres).fold(f32::MAX, f32::min),
        );
        // (Their warped faces: nothing but the canopy and the engines' insides stays bare.)
        if ["aircraft_022", "aircraft_038", "aircraft_039", "aircraft_040"].contains(&model) {
            assert!(share > 0.96, "{model}: {share} of it is paint");
        }
        assert!(share > 0.35, "{model}: {share} of it is paint");
        assert!(used > 0.25, "{model}: {used} of the texture used");
        assert_eq!(atlas.uv.iter().flatten().count(), atlas.chart_of.iter().flatten().count());
    }
}
