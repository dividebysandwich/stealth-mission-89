//! Drawing order of the ground's coplanar surfaces, independent of world height.
//!
//! Every ground element has a fixed category, drawn in this order: apron, taxiway, runway,
//! marking, runway marking. Inside a category an integer rank (higher on top) orders the
//! elements, and equal ranks have no guaranteed order, so they are kept apart. The surfaces
//! are projected onto the terrain, never lifted over it.
//!
//! Here a surface's priority is its *key*: the layer's base plus a rank. The palette vertex
//! shader scales the key into a relative depth bias (`STEP` per key, `STEP_HI` per key above
//! `KNEE`), so a higher key wins in reverse Z at any distance, while screen positions, lighting, shadows and the
//! wheel contact plane stay those of the real surface.
//!
//! Layers, bottom to top (the table is the single place to change the order):
//!
//! | layer                | keys              | what                                        |
//! |----------------------|-------------------|---------------------------------------------|
//! | tile LOD 4           | 1..=64            | the classic coarse terrain tiles            |
//! | `FIELD`, `BELT`      | 72, 80            | generated farmland and its hedge belts      |
//! | tile LOD 3           | 96..=159          |                                             |
//! | `PAVING`             | 160               | generated town ground, under authored tiles |
//! | tile LOD 2, 1, 0     | 168.., 232.., 296.. | finer authored tiles over coarser ones    |
//! | `ROAD`, `ROAD_LINE`  | 368, 376          | generated roads and their lines             |
//! | `APRON`              | 384               | apron                                       |
//! | `TAXI`               | 392               | taxiway                                     |
//! | `RUNWAY`             | 400               | runway                                      |
//! | `APRON_OVER`         | 408               | an apron its model puts over the runways    |
//! | `HELIPAD`            | 416               |                                             |
//! | `WEAR`, `RUBBER`     | 424, 432          | worn and rubbered runway surface            |
//! | `PAINT`              | 440               | marking                                     |
//! | `RUNWAY_PAINT`       | 448               | runway marking                              |
//! | `SCORCH`             | 456               | burn marks (raised decals)                  |
//! | `SHADOW`             | 464               | the flat aircraft shadow, over everything   |
//!
//! Every layer owns `LAYER` consecutive keys, every tile object `TILE_SUB`: the offset
//! inside is the *rank* (see `ranks`), never a fraction of a key, which the depth buffer
//! could not tell apart.
//!
//! The keys are kept few on purpose. A surface's bias grows with its distance, and the flat
//! world's tile surfaces lie in the plane of height 0, which the hills' ground covers where it
//! rises above it: a bias larger than that height lets them show through.

/// Keys owned by a generated layer: its rank goes up to `LAYER - 1`.
pub const LAYER: u32 = 8;
/// Keys owned by one tile object: the ranks of its flat primitives, painter's order.
pub const TILE_SUB: u32 = 4;
/// Tile objects of one cell's list with a key of their own; later ones share the last.
pub const TILE_SLOTS: u32 = 16;

/// Relative depth bias of one key (the shader's `PRIORITY_STEP`) up to `KNEE`: the tile
/// surfaces lie in the plane of height 0, which a larger bias would lift over the rising
/// hills.
#[cfg_attr(not(test), allow(dead_code))]
pub const STEP: f32 = 0.0000005;
/// First key of the generated layers (`ROAD`), which follow the terrain exactly.
#[cfg_attr(not(test), allow(dead_code))]
pub const KNEE: f32 = 368.0;
/// Relative depth bias of each key above `KNEE` (`PRIORITY_STEP_HI`). Neighbouring layers
/// (asphalt, tyre marks, paint) are coplanar and seen at a grazing angle: the rasterizer's
/// depth error on their long triangles is several times `STEP`, and with a smaller margin
/// the lines flicker. The highest key moves a surface 7e-4 of its distance towards the camera.
///
/// What counts is the distance in depth between two layers, not the number of keys: with the
/// layers 4 keys apart and this step, `tools/ground_order_check.py` measures 0.10 % of the
/// pixels out of order (0.02 % with them 8 apart), and the step has to double, with the same
/// highest bias, to get back there. So the layers keep their 8 keys, though their ranks use 4.
#[cfg_attr(not(test), allow(dead_code))]
pub const STEP_HI: f32 = 0.000008;

/// Bits of the key in a mesh tag (`tag`) and in a ground vertex's colour word.
pub const KEY_BITS: u32 = 11;
pub const KEY_MAX: u32 = (1 << KEY_BITS) - 1;

/// First key of each tile level's band (index = detail level, 0 the finest). Bands are
/// `TILE_SLOTS * TILE_SUB` keys wide; `layers_never_share_a_key_and_keep_their_order` checks the gaps.
const TILE_BASE: [u32; 5] = [296, 232, 168, 96, 1];

pub const FIELD: u32 = 72;
pub const BELT: u32 = 80;
pub const PAVING: u32 = 160;
pub const ROAD: u32 = 368;
pub const ROAD_LINE: u32 = 376;
pub const APRON: u32 = 384;
pub const TAXI: u32 = 392;
pub const RUNWAY: u32 = 400;
/// An apron its model puts over the runways (`GroundDecl::above_runways`).
pub const APRON_OVER: u32 = 408;
pub const HELIPAD: u32 = 416;
pub const WEAR: u32 = 424;
pub const RUBBER: u32 = 432;
pub const PAINT: u32 = 440;
pub const RUNWAY_PAINT: u32 = 448;
pub const SCORCH: u32 = 456;
pub const SHADOW: u32 = 464;

/// A tile object's key: its level's band, its place in the cell's list, its primitive's
/// rank. Finer levels lie over coarser ones, later objects over earlier ones.
pub fn tile(lod: u32, order: u32, rank: u32) -> u32 {
    TILE_BASE[lod as usize] + order.min(TILE_SLOTS - 1) * TILE_SUB + rank.min(TILE_SUB - 1)
}

/// A generated layer with its element's rank (within the layer, higher on top).
pub fn ranked(layer: u32, rank: u32) -> u32 {
    layer + rank.min(LAYER - 1)
}

/// The painter's ranks of a set of flat surfaces given their heights in their model: the
/// converter stacks overlapping faces a few hundredths of a unit apart, the topmost last.
/// Equal heights (to a thousandth) share a rank; ranks past `TILE_SUB - 1` share the last.
pub fn ranks(heights: &[f32]) -> Vec<u32> {
    let level = |y: f32| (y * 1000.0).round() as i64;
    let mut levels: Vec<i64> = heights.iter().map(|&y| level(y)).collect();
    levels.sort_unstable();
    levels.dedup();
    heights
        .iter()
        .map(|&y| (levels.binary_search(&level(y)).unwrap_or(0) as u32).min(TILE_SUB - 1))
        .collect()
}

/// In a non-dot, non-smoke MeshTag. Generated triangles instead carry their
/// key per vertex to preserve batching across layers.
pub const fn tag(key: u32) -> u32 {
    debug_assert!(key <= KEY_MAX);
    key << 18
}
pub const PROJECT_TILE: u32 = 1 << 29;

#[cfg(test)]
mod tests {
    use super::*;

    /// The layers' whole key ranges, bottom to top.
    fn ranges() -> Vec<(&'static str, u32, u32)> {
        let band = |name, lod: u32| (name, tile(lod, 0, 0), tile(lod, TILE_SLOTS, TILE_SUB));
        let gen_ = |name, base: u32| (name, base, base + LAYER - 1);
        vec![
            band("tile 4", 4),
            gen_("field", FIELD),
            gen_("belt", BELT),
            band("tile 3", 3),
            gen_("paving", PAVING),
            band("tile 2", 2),
            band("tile 1", 1),
            band("tile 0", 0),
            gen_("road", ROAD),
            gen_("road line", ROAD_LINE),
            gen_("apron", APRON),
            gen_("taxi", TAXI),
            gen_("runway", RUNWAY),
            gen_("apron over", APRON_OVER),
            gen_("helipad", HELIPAD),
            gen_("wear", WEAR),
            gen_("rubber", RUBBER),
            gen_("paint", PAINT),
            gen_("runway paint", RUNWAY_PAINT),
            gen_("scorch", SCORCH),
            gen_("shadow", SHADOW),
        ]
    }

    /// No two layers share a key, and the order is the documented one:
    /// apron, taxiway, runway, marking, runway marking.
    #[test]
    fn layers_never_share_a_key_and_keep_their_order() {
        let r = ranges();
        for p in r.windows(2) {
            assert!(
                p[0].2 < p[1].1,
                "{} (to {}) reaches {} (from {})",
                p[0].0,
                p[0].2,
                p[1].0,
                p[1].1
            );
        }
        assert!(r[0].1 >= 1, "key 0 is the unlayered ground");
        assert!(r.last().unwrap().2 <= KEY_MAX);
        assert!(APRON < TAXI && TAXI < RUNWAY && RUNWAY < APRON_OVER && APRON_OVER < PAINT);
        assert!(PAINT < RUNWAY_PAINT);
        // Authored fine tiles are over the generated town ground, which is over coarse ones.
        assert!(tile(3, TILE_SLOTS, TILE_SUB) < PAVING && PAVING < tile(2, 0, 0));
        assert!(tile(4, TILE_SLOTS, TILE_SUB) < FIELD && BELT + LAYER <= tile(3, 0, 0));
        // Roads and every infrastructure layer are over every tile.
        assert!(tile(0, TILE_SLOTS, TILE_SUB) < ROAD);
        assert!(RUNWAY_PAINT < SCORCH && SCORCH < SHADOW);
    }

    #[test]
    fn tile_keys_are_ordered_by_level_object_and_rank() {
        for lod in 0..5 {
            for order in 0..TILE_SLOTS - 1 {
                assert!(tile(lod, order, 0) < tile(lod, order, 1));
                assert!(tile(lod, order, TILE_SUB - 1) < tile(lod, order + 1, 0));
            }
            // Past the last slot or rank, keys are shared, never run into the next band.
            assert_eq!(tile(lod, 1000, 1000), tile(lod, TILE_SLOTS - 1, TILE_SUB - 1));
        }
        assert!(tile(1, 3, 2) > tile(2, 3, 2));
        assert!(ranked(RUNWAY, 99) < HELIPAD);
    }

    #[test]
    fn ranks_follow_the_converters_stacking() {
        // Asphalt at 0 to 0.06 of a unit, tyre marks at 0.15.
        assert_eq!(ranks(&[0.0, 0.03, 0.06, 0.15, 0.15]), [0, 1, 2, 3, 3]);
        // A thousandth apart still counts: the converter's finest stacking.
        assert_eq!(ranks(&[0.100, 0.102, 0.103]), [0, 1, 2]);
        // Only so many ranks: the rest tie with the last, never beyond the object's keys.
        assert_eq!(*ranks(&[0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6]).last().unwrap(), TILE_SUB - 1);
        assert!(ranks(&[]).is_empty());
    }

    /// The shaders' copies of these numbers are the ones that draw: they must be the same, in
    /// the palette shader and in the GL VR renderer's (`glvr`).
    #[test]
    fn shader_constants_match() {
        let shaders = [
            ("palette.wgsl", include_str!("../../assets/shaders/palette.wgsl"), true),
            ("gl/palette.glsl", include_str!("../../assets/shaders/gl/palette.glsl"), false),
        ];
        for (file, src, wgsl) in shaders {
            let value = |name: &str, ty: &str| -> String {
                let decl = if wgsl {
                    format!("const {name}: {ty}")
                } else {
                    format!("const {} {name}", if ty == "u32" { "uint" } else { "float" })
                };
                let line = src
                    .lines()
                    .find(|l| l.trim_start().starts_with(&format!("{decl} ")))
                    .unwrap_or_else(|| panic!("{file} has no `{name}`"));
                line.split('=').nth(1).unwrap().trim().trim_end_matches(';').to_string()
            };
            let float = |name: &str| value(name, "f32").parse::<f32>().unwrap();
            assert_eq!(value("PROJECT_TILE", "u32"), format!("{PROJECT_TILE}u"), "{file}");
            assert_eq!(float("PRIORITY_STEP"), STEP, "{file}");
            assert_eq!(float("PRIORITY_STEP_HI"), STEP_HI, "{file}");
            assert_eq!(float("PRIORITY_KNEE"), KNEE, "{file}");
            let shift = format!("{}u", tag(1).trailing_zeros());
            assert_eq!(value("PRIORITY_SHIFT", "u32"), shift, "{file}");
            assert_eq!(value("PRIORITY_MASK", "u32"), format!("{KEY_MAX}u"), "{file}");
            // A ground vertex's colour word keeps the key from `WORD_KEY_SHIFT` up.
            let word_shift = crate::palette_material::WORD_KEY_SHIFT;
            assert_eq!(value("WORD_KEY_SHIFT", "u32"), format!("{word_shift}u"), "{file}");
            let ground = crate::palette_material::WORD_GROUND;
            assert_eq!(value("WORD_GROUND", "u32"), format!("{ground}u"), "{file}");
        }
        // The tile keys all lie below the knee, the generated layers at or above it.
        assert!(tile(0, TILE_SLOTS - 1, TILE_SUB - 1) < KNEE as u32 && ROAD == KNEE as u32);
        assert!(crate::palette_material::WORD_KEY_SHIFT + KEY_BITS <= 32);
    }

    #[test]
    fn keys_leave_tag_flags_alone() {
        for key in [1, FIELD, PAVING, tile(0, 19, 4), RUNWAY_PAINT, SHADOW] {
            let tag = tag(key) | PROJECT_TILE | crate::palette_material::TAG_VERTEX_HAZE;
            assert_eq!((tag >> 18) & KEY_MAX, key);
            assert_eq!(tag & ((1 << 18) - 1), 0);
        }
    }
}
