//! The clouds drawn one by one ([`CloudVolume`]), and which of them stand in each other's sun.

use bevy::prelude::*;

use crate::library::Form;

/// Most clouds drawn at once.
pub const MAX_VOLUMES: usize = 512;

/// A cumulus or a storm cell, its base's middle at the entity: one of the baked shapes
/// ([`crate::library`]) stretched to its size.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct CloudVolume {
    /// Radius and height (world units).
    pub radius: f32,
    pub height: f32,
    pub form: Form,
    pub seed: u32,
    /// How far its top stands from over its base's middle, x and z (world units): blown over by
    /// the wind, which its anvil follows.
    pub lean: Vec2,
    /// 0..1: how built up it is (0: not drawn).
    pub fill: f32,
    /// 0..1: how much darker it is drawn in its own shadow (storm cells).
    pub darken: f32,
}

/// An ellipsoid standing in a cloud's sun: its centre from the shaded cloud's base and how much
/// it shades (0..1), and its half axes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Shade {
    pub centre: Vec3,
    pub strength: f32,
    pub radii: Vec3,
}

/// How many clouds shade one at most.
pub const SHADERS: usize = 2;
/// Clouds farther than this along the sun's ray shade no more (world units), fading out from
/// half of it: with a low sun the shadows would reach on for ever.
const SHADE_REACH: f32 = 30_000.0;

/// A cloud as the shadows see it.
#[derive(Clone, Copy, Debug)]
pub struct Shading {
    pub base: Vec3,
    pub radius: f32,
    pub height: f32,
    pub form: Form,
    pub fill: f32,
}

impl Shading {
    /// Its body (a storm cell's tower, then its anvil).
    fn ellipsoids(&self) -> impl Iterator<Item = (Vec3, Vec3)> {
        let up = |f: f32| self.base + Vec3::Y * self.height * f;
        let body = if self.form.is_storm() {
            (up(0.45), Vec3::new(1.0 * self.radius, 0.52 * self.height, 1.0 * self.radius))
        } else {
            (up(0.4), Vec3::new(0.85 * self.radius, 0.55 * self.height, 0.85 * self.radius))
        };
        let anvil = (up(0.9), Vec3::new(1.7 * self.radius, 0.09 * self.height, 1.7 * self.radius));
        std::iter::once(body).chain(self.form.has_anvil().then_some(anvil))
    }
}

/// The clouds shading each cloud most with the light from `sun`.
pub fn shaders(clouds: &[Shading], sun: Vec3) -> Vec<[Shade; SHADERS]> {
    clouds
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let mut best = [(0.0f32, Shade::default()); SHADERS];
            let middle = c.base + Vec3::Y * 0.5 * c.height;
            let size = c.radius.max(0.5 * c.height);
            for (j, o) in clouds.iter().enumerate() {
                if i == j || o.fill <= 0.0 {
                    continue;
                }
                // Cheap first: is it up the sun's ray at all, and near it?
                let to = o.base + Vec3::Y * 0.5 * o.height - middle;
                let along = to.dot(sun);
                if along <= 0.0 || along > SHADE_REACH {
                    continue;
                }
                let reach = o.radius * if o.form.has_anvil() { 1.7 } else { 1.0 };
                let off = (to - sun * along).length();
                if off > size + reach.max(0.5 * o.height) {
                    continue;
                }
                let fade = 1.0 - ((2.0 * along / SHADE_REACH) - 1.0).clamp(0.0, 1.0);
                for (centre, radii) in o.ellipsoids() {
                    let to = centre - middle;
                    let along = to.dot(sun);
                    if along <= 0.0 {
                        continue;
                    }
                    // How wide it is across the ray, about; how much of the cloud it covers.
                    let across = to - sun * along;
                    let wide = 1.0 / (across.normalize_or(Vec3::X) / radii).length();
                    let cover = ((wide + size - across.length()) / size).clamp(0.0, 1.0);
                    let strength = fade * o.fill.min(1.0);
                    // Storm towers count first.
                    let score = cover * strength * radii.min_element().max(1.0).sqrt();
                    if score > best[SHADERS - 1].0 {
                        let s = Shade { centre: centre - c.base, strength, radii };
                        best[SHADERS - 1] = (score, s);
                        best.sort_by(|a, b| b.0.total_cmp(&a.0));
                    }
                }
            }
            best.map(|b| b.1)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloud(x: f32, storm: bool) -> Shading {
        let (radius, height) = if storm { (4000.0, 10_000.0) } else { (900.0, 900.0) };
        let form = if storm { Form::Capillatus } else { Form::Mediocris };
        Shading { base: Vec3::new(x, 1000.0, 0.0), radius, height, form, fill: 1.0 }
    }

    #[test]
    fn a_tower_shades_the_cloud_down_sun_only() {
        let sun = Vec3::new(1.0, 0.35, 0.0).normalize();
        let clouds = [cloud(0.0, true), cloud(-9000.0, false), cloud(9000.0, false)];
        let s = shaders(&clouds, sun);
        assert!(s[1][0].strength > 0.5, "down-sun: {:?}", s[1]);
        assert!(s[1][0].centre.x > 0.0);
        assert_eq!(s[2][0].strength, 0.0, "up-sun: {:?}", s[2]);
        // The sun overhead: nothing beside it is shaded.
        assert_eq!(shaders(&clouds, Vec3::Y)[1][0].strength, 0.0);
    }

    #[test]
    fn far_and_faded_clouds_shade_nothing() {
        let sun = Vec3::new(1.0, 0.1, 0.0).normalize();
        let far = [cloud(0.0, false), cloud(40_000.0, true)];
        assert_eq!(shaders(&far, sun)[0][0].strength, 0.0);
        let mut faded = [cloud(0.0, false), cloud(6_000.0, true)];
        faded[1].fill = 0.0;
        assert_eq!(shaders(&faded, sun)[0][0].strength, 0.0);
    }
}
