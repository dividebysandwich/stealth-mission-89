//! The players' own insignia: small pictures kept in the livery's file, so that everyone who gets
//! the livery has them.

use std::collections::BTreeMap;
use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::format::Colour;

/// Limits of one (its longer side in pixels, its PNG in bytes) and of a livery's.
pub const MAX_SIDE: u32 = 256;
pub const MAX_PNG: usize = 24 << 10;
pub const MAX_IMAGES: usize = 8;
/// The sizes tried until one's PNG is small enough.
const SIDES: [u32; 7] = [MAX_SIDE, 192, 160, 128, 96, 64, 48];

/// A livery's, by name (`Insignia::id`).
pub type Images = BTreeMap<String, Insignia>;

/// A picture: a PNG, base64 in the JSON.
#[derive(Clone)]
pub struct Insignia {
    png: Arc<[u8]>,
    pub width: u32,
    pub height: u32,
    /// Its rows from the top.
    pub pixels: Arc<[[u8; 4]]>,
}

impl PartialEq for Insignia {
    fn eq(&self, other: &Self) -> bool {
        self.png == other.png
    }
}

impl std::fmt::Debug for Insignia {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Insignia({} x {}, {} bytes)", self.width, self.height, self.png.len())
    }
}

impl Serialize for Insignia {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&BASE64.encode(&self.png))
    }
}

impl<'de> Deserialize<'de> for Insignia {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let read = || Self::from_png(&BASE64.decode(&text)?);
        read().map_err(serde::de::Error::custom)
    }
}

impl Insignia {
    /// Reads a livery's: a PNG within the limits.
    pub fn from_png(data: &[u8]) -> Result<Self> {
        ensure!(data.len() <= MAX_PNG, "an insignia larger than {} KB", MAX_PNG >> 10);
        let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
        decoder.set_limits(png::Limits { bytes: 1 << 20 });
        decoder.set_ignore_text_chunk(true);
        decoder.set_ignore_iccp_chunk(true);
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let (width, height) = decoder.read_header_info()?.size();
        let sides = 1..=MAX_SIDE;
        ensure!(sides.contains(&width) && sides.contains(&height), "an insignia too large");
        let mut reader = decoder.read_info()?;
        let mut buf = vec![0; reader.output_buffer_size().context("an insignia too large")?];
        let info = reader.next_frame(&mut buf)?;
        let buf = &buf[..info.buffer_size()];
        let pixels: Arc<[[u8; 4]]> = match info.color_type.samples() {
            4 => buf.as_chunks::<4>().0.into(),
            3 => buf.as_chunks::<3>().0.iter().map(|&[r, g, b]| [r, g, b, 255]).collect(),
            2 => buf.as_chunks::<2>().0.iter().map(|&[v, a]| [v, v, v, a]).collect(),
            _ => buf.iter().map(|&v| [v, v, v, 255]).collect(),
        };
        ensure!(pixels.len() == (width * height) as usize, "a broken insignia");
        Ok(Self { png: data.into(), width, height, pixels })
    }

    /// Makes one of a picture of any size: without its transparent border, and as large as fits.
    pub fn from_pixels(width: usize, height: usize, pixels: &[[u8; 4]]) -> Result<Self> {
        ensure!(width > 0 && height > 0 && pixels.len() == width * height, "an empty picture");
        let seen = |x: usize, y: usize| pixels[y * width + x][3] >= 8;
        let rows = |y: &usize| (0..width).any(|x| seen(x, *y));
        let columns = |x: &usize| (0..height).any(|y| seen(*x, y));
        let top = (0..height).find(rows).context("a picture all transparent")?;
        let bottom = (0..height).rfind(rows).unwrap_or(top) + 1;
        let left = (0..width).find(columns).unwrap_or(0);
        let right = (0..width).rfind(columns).unwrap_or(left) + 1;
        let size = [right - left, bottom - top];
        let long = size[0].max(size[1]);
        for side in SIDES {
            let share = (side as f32 / long as f32).min(1.0);
            let [w, h] = size.map(|v| ((v as f32 * share).round() as usize).max(1));
            let at = |x: usize, y: usize| pixels[(top + y) * width + left + x];
            let png = encode(w as u32, h as u32, &shrunk(size, [w, h], at))?;
            if png.len() <= MAX_PNG {
                return Self::from_png(&png);
            }
        }
        anyhow::bail!("a picture too large")
    }

    /// Its name in a livery: the same picture's is always the same.
    pub fn id(&self) -> String {
        let hash = self
            .png
            .iter()
            .fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
        format!("own_{hash:016x}")
    }

    /// How far it reaches to either side (1: as wide as high).
    pub fn half_width(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// Its colour and how much of it in a square `size` wide round `p` (as a mark's: x right, y
    /// up, 1 half its height).
    pub fn sample(&self, p: Vec2, size: f32) -> (Colour, f32) {
        // In pixels.
        let scale = self.height as f32 / 2.0;
        let at = Vec2::new((p.x + self.half_width()) * scale, (1.0 - p.y) * scale);
        let wide = size * scale;
        let n = (wide.ceil() as usize).clamp(1, 8);
        let mut sum = [0.0f32; 4];
        for i in 0..n * n {
            let off = |i: usize| ((i as f32 + 0.5) / n as f32 - 0.5) * wide;
            self.add(at + Vec2::new(off(i % n), off(i / n)), &mut sum);
        }
        let much = sum[3].max(1e-6);
        let colour = [0, 1, 2].map(|k| (sum[k] / much).round() as u8);
        (Colour(colour), sum[3] / (n * n) as f32)
    }

    /// Adds what is at `p` (pixels), between the middles of the four nearest: the colours times
    /// their share, the share (0..1).
    fn add(&self, p: Vec2, sum: &mut [f32; 4]) {
        let p = p - 0.5;
        let (i, f) = (p.floor(), p - p.floor());
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (x, y) = (i.x as i64 + dx, i.y as i64 + dy);
            if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
                continue;
            }
            let part = |d: i64, f: f32| if d == 1 { f } else { 1.0 - f };
            let c = self.pixels[(y * self.width as i64 + x) as usize];
            let much = part(dx, f.x) * part(dy, f.y) * c[3] as f32 / 255.0;
            (0..3).for_each(|k| sum[k] += c[k] as f32 * much);
            sum[3] += much;
        }
    }
}

/// A picture of `from` pixels made smaller: each pixel the mean of those it stands for.
fn shrunk(from: [usize; 2], to: [usize; 2], at: impl Fn(usize, usize) -> [u8; 4]) -> Vec<[u8; 4]> {
    let range = |i: usize, k: usize| {
        let a = i * from[k] / to[k];
        a..((i + 1) * from[k]).div_ceil(to[k]).max(a + 1)
    };
    let mut out = Vec::with_capacity(to[0] * to[1]);
    for y in 0..to[1] {
        for x in 0..to[0] {
            let (mut sum, mut much, mut count) = ([0u64; 3], 0u64, 0u64);
            for v in range(y, 1) {
                for u in range(x, 0) {
                    let c = at(u, v);
                    (0..3).for_each(|k| sum[k] += c[k] as u64 * c[3] as u64);
                    much += c[3] as u64;
                    count += 1;
                }
            }
            // (Nothing's colour is black: it packs best.)
            let c = sum.map(|s| (s / much.max(1)) as u8);
            out.push([c[0], c[1], c[2], (much / count) as u8]);
        }
    }
    out
}

fn encode(width: u32, height: u32, pixels: &[[u8; 4]]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels.as_flattened())?;
    writer.finish()?;
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Red left, blue right, in a transparent frame 10 wide.
    pub fn flag(w: usize, h: usize) -> Insignia {
        let (all_w, all_h) = (w + 20, h + 20);
        let pixels: Vec<[u8; 4]> = (0..all_w * all_h)
            .map(|i| match (i % all_w, i / all_w) {
                (x, y) if x < 10 || y < 10 || x >= w + 10 || y >= h + 10 => [9, 9, 9, 0],
                (x, _) if x < 10 + w / 2 => [255, 0, 0, 255],
                _ => [0, 0, 255, 255],
            })
            .collect();
        Insignia::from_pixels(all_w, all_h, &pixels).unwrap()
    }

    #[test]
    fn a_picture_is_cropped_shrunk_and_reads_back() {
        let small = flag(40, 20);
        assert_eq!((small.width, small.height), (40, 20));
        let large = flag(1000, 500);
        assert_eq!((large.width, large.height), (256, 128));
        let json = serde_json::to_string(&large).unwrap();
        let back: Insignia = serde_json::from_str(&json).unwrap();
        assert!(back == large && back.pixels == large.pixels && back.id() == large.id());
        assert_ne!(small.id(), large.id());
        for p in [&small, &large] {
            for (x, y, colour) in [(-1.0, 0.5, [255, 0, 0]), (1.0, -0.5, [0, 0, 255])] {
                let (c, much) = p.sample(Vec2::new(x, y), 0.1);
                assert!(c == Colour(colour) && much > 0.999, "{c:?} {much}");
            }
            assert_eq!(p.sample(Vec2::new(2.3, 0.0), 0.1).1, 0.0);
        }
    }

    /// Noise packs badly: it is made smaller until it fits.
    #[test]
    fn any_picture_fits() {
        let mut n = 1u32;
        let pixels: Vec<[u8; 4]> = (0..600 * 600)
            .map(|_| {
                n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                [(n >> 8) as u8, (n >> 16) as u8, (n >> 24) as u8, 255]
            })
            .collect();
        let p = Insignia::from_pixels(600, 600, &pixels).unwrap();
        assert!(p.png.len() <= MAX_PNG && p.width >= 48);
        assert!(Insignia::from_pixels(2, 2, &[[1, 2, 3, 0]; 4]).is_err());
        assert!(Insignia::from_pixels(2, 2, &[]).is_err());
    }

    #[test]
    fn bad_pictures_are_refused() {
        let good = flag(40, 20);
        assert!(Insignia::from_png(&good.png[..good.png.len() / 2]).is_err());
        assert!(Insignia::from_png(&vec![0; MAX_PNG + 1]).is_err());
        // Small as a file, large as a picture.
        let bomb = encode(2000, 2000, &vec![[0; 4]; 2000 * 2000]).unwrap();
        assert!(Insignia::from_png(&bomb).is_err());
        let thin = encode(1000, 1, &vec![[0; 4]; 1000]).unwrap();
        assert!(thin.len() < MAX_PNG && Insignia::from_png(&thin).is_err());
        for bad in ["\"\"", "\"%%\"", "\"AAAA\"", "7"] {
            assert!(serde_json::from_str::<Insignia>(bad).is_err(), "{bad}");
        }
    }
}
