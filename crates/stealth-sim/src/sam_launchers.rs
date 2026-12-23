//! A SAM site's launchers: the theater's launcher tile objects round its radar, where its
//! missiles leave from (the client draws the site's launchers on those tile objects,
//! `src/sam_models.rs`).

use crate::Sim;

/// The launchers stand 420 to 450 m from their radar; further than this (world units) they
/// belong to another battery.
const REACH_WU: f64 = 1200.0;
/// An LOD1 tile cell's side (world units).
const CELL_WU: f64 = 4096.0;

/// The launcher tile shapes of theater `theater`'s model library (tools/theater/libraries
/// `kinds`: `sa_missile`, `mobile_sam`, `sa17_launcher`, `sa22_unit`; the remake theaters
/// use Central Europe's).
fn launcher_shapes(theater: usize) -> &'static [u8] {
    match stealth_formats::ALL_THEATERS.get(theater).copied() {
        Some("central_europe" | "ukraine" | "gulf_of_finland" | "suwalki") => &[33, 76, 87, 89],
        Some("cuba" | "korea" | "vietnam") => &[33],
        Some("desert_storm" | "middle_east" | "persian_gulf") => &[47],
        Some("libya") => &[44, 76],
        Some("north_cape") => &[31],
        _ => &[],
    }
}

impl Sim {
    /// Site `site`'s launchers still standing: their places (world units east, south).
    pub(crate) fn site_launchers(&self, site: usize) -> Vec<[f64; 2]> {
        if self.object_carried(site) {
            return self.carried_launchers(site);
        }
        let shapes = launcher_shapes(self.theater);
        let (Some(tiles), Some(o)) = (self.tiles.as_ref(), self.objects.get(site)) else {
            return Vec::new();
        };
        if shapes.is_empty() {
            return Vec::new();
        }
        let east = o.x as f64 * 32.0;
        let north = (0x8000 - o.y) as f64 * 32.0;
        let (col, row) = ((east / CELL_WU).floor() as i32, (north / CELL_WU).floor() as i32);
        let mut out = Vec::new();
        for r in row - 1..=row + 1 {
            for c in col - 1..=col + 1 {
                let cell = tiles.cell(1, c, r);
                for (k, &(ox, oy, shape)) in tiles.objects_of(1, cell).iter().enumerate() {
                    if !shapes.contains(&shape) {
                        continue;
                    }
                    let e = c as f64 * CELL_WU + 2048.0 + ox as f64;
                    let n = r as f64 * CELL_WU + 2048.0 + oy as f64;
                    if (e - east).hypot(n - north) > REACH_WU {
                        continue;
                    }
                    let wrecked = self
                        .tile_damage
                        .iter()
                        .any(|t| t.level == 1 && t.index as usize == k && t.col == c && t.row == r);
                    if !wrecked {
                        out.push([e, 0x8000 as f64 * 32.0 - n]);
                    }
                }
            }
        }
        out
    }

    /// Where site `site`'s next missile leaves from (world units east, south): its launchers in
    /// turn, else (none left, or a site without any) beside its radar as before.
    pub(crate) fn sam_launch_point(&self, site: usize) -> [f64; 2] {
        let launchers = self.site_launchers(site);
        if launchers.is_empty() {
            let o = self.objects[site];
            return [(o.x + 8) as f64 * 32.0 + 16.0, o.y as f64 * 32.0 + 16.0];
        }
        launchers[self.pl.launches.max(0) as usize % launchers.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_classic_theater_has_launcher_shapes() {
        for t in 0..stealth_formats::ALL_THEATERS.len() {
            assert!(!launcher_shapes(t).is_empty(), "{}", stealth_formats::ALL_THEATERS[t]);
        }
    }
}
