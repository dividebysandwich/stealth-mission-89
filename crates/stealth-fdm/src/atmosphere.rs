//! The 1976 U.S. standard atmosphere, dry (FGStandardAtmosphere, FGAtmosphere).

const FT_TO_M: f64 = 0.3048;
const KG_TO_SLUG: f64 = 0.06852168;
/// The gas constant of dry air (ft lbf / slug R), standard gravity (ft/s^2).
const R_STAR: f64 = 8.31432 * KG_TO_SLUG / (1.8 * FT_TO_M * FT_TO_M);
const R_AIR: f64 = R_STAR / (28.9645 * KG_TO_SLUG / 1000.0);
const G0: f64 = 9.80665 / FT_TO_M;
const EARTH_RADIUS: f64 = 6_356_766.0 / FT_TO_M;
const SL_PRESSURE: f64 = 2116.228;
const SL_TEMPERATURE: f64 = 518.67;
const GAMMA: f64 = 1.4;
/// Sea level density (slug/ft^3).
pub const SL_DENSITY: f64 = SL_PRESSURE / (R_AIR * SL_TEMPERATURE);

/// (geopotential altitude, temperature), as high as an aircraft goes.
const LAYERS: [(f64, f64); 5] = [
    (0.0, 518.67),
    (36_089.2388, 389.97),
    (65_616.7979, 389.97),
    (104_986.8766, 411.57),
    (154_199.4751, 487.17),
];

/// The air at an altitude.
#[derive(Debug, Clone, Copy, Default)]
pub struct Air {
    /// lbf/ft^2, Rankine, slug/ft^3, ft/s.
    pub pressure: f64,
    pub temperature: f64,
    pub density: f64,
    pub sound: f64,
}

/// The air at `h` feet (geometric altitude above the sea).
pub fn air(h: f64) -> Air {
    let h = h.clamp(-2000.0, 150_000.0);
    let gp = h * EARTH_RADIUS / (EARTH_RADIUS + h);
    let mut base = SL_PRESSURE;
    let mut i = 0;
    let climb = |p: f64, i: usize, dh: f64| {
        let ((h0, t0), (h1, t1)) = (LAYERS[i], LAYERS[i + 1]);
        let lapse = (t1 - t0) / (h1 - h0);
        if lapse != 0.0 {
            p * (t0 / (t0 + lapse * dh)).powf(G0 / (R_AIR * lapse))
        } else {
            p * (-G0 * dh / (R_AIR * t0)).exp()
        }
    };
    while i + 2 < LAYERS.len() && gp >= LAYERS[i + 1].0 {
        base = climb(base, i, LAYERS[i + 1].0 - LAYERS[i].0);
        i += 1;
    }
    let ((h0, t0), (h1, t1)) = (LAYERS[i], LAYERS[i + 1]);
    let temperature = t0 + (t1 - t0) / (h1 - h0) * (gp - h0);
    let pressure = climb(base, i, gp - h0);
    let density = pressure / (R_AIR * temperature);
    Air { pressure, temperature, density, sound: (GAMMA * R_AIR * temperature).sqrt() }
}
