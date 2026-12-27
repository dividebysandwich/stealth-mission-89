//! The insignia and flags (`assets/liveries/marks.json`): shapes painted one over the other, in
//! a square -1..1 (x right, y up) that is the mark's height.

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::format::Colour;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shape {
    pub color: Colour,
    #[serde(flatten)]
    pub form: Form,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// Middle x, y and radius.
    Disc([f32; 3]),
    /// Left, bottom, right, top.
    Rect([f32; 4]),
    /// A five-pointed star, a point up: middle x, y and the points' distance.
    Star([f32; 3]),
    Poly(Vec<[f32; 2]>),
}

/// All the marks, by name.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Marks(pub BTreeMap<String, Vec<Shape>>);

impl Marks {
    pub fn from_json(text: &str) -> Result<Self> {
        let m: Self = serde_json::from_str(text)?;
        for (name, shapes) in &m.0 {
            ensure!(!shapes.is_empty(), "mark {name}: no shapes");
            for s in shapes {
                let bad = matches!(&s.form, Form::Poly(p) if p.len() < 3);
                ensure!(!bad, "mark {name}: a polygon of less than three points");
            }
        }
        Ok(m)
    }

    /// How far a mark reaches to either side (1: as wide as high).
    pub fn half_width(&self, id: &str) -> Option<f32> {
        Some(self.0.get(id)?.iter().map(|s| s.form.reach()).fold(0.0, f32::max))
    }
}

/// The corners of a star of radius 1.
fn star() -> [Vec2; 10] {
    std::array::from_fn(|i| {
        let r = if i % 2 == 0 { 1.0 } else { 0.382 };
        let a = i as f32 * std::f32::consts::PI / 5.0;
        Vec2::new(a.sin(), a.cos()) * r
    })
}

impl Form {
    fn reach(&self) -> f32 {
        match self {
            Form::Disc([x, _, r]) | Form::Star([x, _, r]) => x.abs() + r,
            Form::Rect([a, _, b, _]) => a.abs().max(b.abs()),
            Form::Poly(p) => p.iter().map(|p| p[0].abs()).fold(0.0, f32::max),
        }
    }

    /// How far `p` is outside its edge (inside negative).
    pub fn distance(&self, p: Vec2) -> f32 {
        match self {
            Form::Disc([x, y, r]) => p.distance(Vec2::new(*x, *y)) - r,
            Form::Rect([a, b, c, d]) => (a - p.x).max(p.x - c).max((b - p.y).max(p.y - d)),
            Form::Star([x, y, r]) => polygon(&star(), (p - Vec2::new(*x, *y)) / *r) * r,
            Form::Poly(pts) => {
                let pts: Vec<Vec2> = pts.iter().map(|&p| Vec2::from(p)).collect();
                polygon(&pts, p)
            }
        }
    }
}

/// How far `p` is outside a polygon's edge (inside negative).
fn polygon(pts: &[Vec2], p: Vec2) -> f32 {
    let mut inside = false;
    let mut best = f32::MAX;
    for (i, &a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        best = best.min(p.distance(a + d * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    if inside { -best } else { best }
}
