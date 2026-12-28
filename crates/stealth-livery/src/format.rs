//! A livery's JSON.

use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::font::Font;
use crate::insignia::{Images, MAX_IMAGES};

/// The `format` of every livery file, and the version written.
pub const FORMAT: &str = "sm89-livery";
pub const VERSION: u32 = 1;
/// Limits of a livery (files, imports and the network's alike).
pub const MAX_BYTES: usize = 256 << 10;
pub const MAX_LAYERS: usize = 2000;
pub const MAX_POINTS: usize = 20_000;
pub const MAX_COLOURS: usize = 6;
pub const MAX_TEXT: usize = 24;
pub const MAX_NAME: usize = 40;
/// Coordinates and sizes (metres).
const REACH: f32 = 60.0;
/// The place a stripe was drawn from.
const EYE: f32 = 1000.0;

/// A colour, `"#rrggbb"` in the JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Colour(pub [u8; 3]);

impl std::fmt::Display for Colour {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

impl std::str::FromStr for Colour {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let hex = s.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii());
        let Some(n) = hex.and_then(|h| u32::from_str_radix(h, 16).ok()) else {
            bail!("{s:?} is no colour (#rrggbb)");
        };
        Ok(Self([(n >> 16) as u8, (n >> 8) as u8, n as u8]))
    }
}

impl Serialize for Colour {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Colour {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Livery {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub name: String,
    /// The aircraft it is for (`f16`), empty for any.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub aircraft: String,
    /// The player's own insignia its marks use.
    #[serde(default, skip_serializing_if = "Images::is_empty")]
    pub images: Images,
    /// Painted one over the other; what none covers keeps the model's own colour.
    pub layers: Vec<Layer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    /// One colour all over, over what faces one way, or over one panel.
    Fill(Fill),
    /// A camouflage pattern's colours over what is there.
    Camo(Camo),
    /// An insignia or flag: one of the livery's own (`Livery::images`), else the game's
    /// (`marks.json`).
    Mark(Mark),
    /// Letters and numbers.
    Text(Text),
    /// A stroke of the brush.
    Brush(Stroke),
    /// A stroke that takes off what is painted on the coats (`is_coat`).
    Erase(Stroke),
    /// A straight stripe.
    Stripe(Stripe),
}

impl Layer {
    /// Whether it is a coat: a colour or a camouflage over all of the aircraft or a side of it.
    /// The eraser leaves them.
    pub fn is_coat(&self) -> bool {
        matches!(self, Layer::Camo(_) | Layer::Fill(Fill { panel: None, .. }))
    }
}

/// A side of the aircraft.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    Left,
    Right,
    Up,
    Down,
    Front,
    Back,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fill {
    pub color: Colour,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facing: Option<Facing>,
    /// Only the panel at this point (the faces of the model joined there).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel: Option<[f32; 3]>,
    /// The panel on the other side too.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirror: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    /// Soft, wavy patches.
    Blotch,
    /// Straight-edged patches.
    Splinter,
    /// Patches of small squares.
    Digital,
    /// Wavy stripes across the aircraft.
    Stripes,
    /// Straight bands across the aircraft.
    Bands,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Camo {
    pub pattern: Pattern,
    /// Each colour's patches, one over the other.
    pub colors: Vec<Colour>,
    /// The patches' size (metres).
    pub scale: f32,
    /// The share each colour covers, 0..1.
    pub cover: f32,
    #[serde(default)]
    pub seed: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facing: Option<Facing>,
    /// The left side as the right side's mirror picture.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirror: bool,
}

/// Where a mark or text goes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Place {
    /// A named place of the aircraft (`anchor::NAMES`).
    Anchor(String),
    Point([f32; 3]),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub id: String,
    pub at: Place,
    /// The side it is on (an anchor has its own).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facing: Option<Facing>,
    /// Its height (metres); at an anchor no more than fits there.
    pub size: f32,
    /// Turned to the right (degrees).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turn: f32,
    /// On the other side too.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirror: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub text: String,
    #[serde(default, skip_serializing_if = "is_block")]
    pub font: Font,
    pub at: Place,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facing: Option<Facing>,
    /// The capitals' height (metres); at an anchor no more than fits there.
    pub height: f32,
    pub color: Colour,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turn: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirror: bool,
    /// Moved from the place, in letter heights: to the right and up as it is read.
    #[serde(default, skip_serializing_if = "is_origin")]
    pub shift: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    /// None for `erase`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Colour>,
    pub radius: f32,
    pub points: Vec<[f32; 3]>,
    /// The surface's direction at each point (hundredths): the paint stays on faces turned about
    /// the same way, not on a wing's other side. Without them it goes wherever it reaches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub normals: Vec<[i8; 3]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirror: bool,
}

/// A straight stripe as it was drawn in the editor, seen from `eye`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stripe {
    pub color: Colour,
    /// Its thickness (metres), measured where `from` is.
    pub width: f32,
    /// The ends of its middle line, in a plane across the view.
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub eye: [f32; 3],
    /// Past both ends right across the aircraft.
    #[serde(default, skip_serializing_if = "is_false")]
    pub whole: bool,
    /// As thick everywhere on the hull, and a `whole` one right round it; else projected from the
    /// eye on what is seen from there.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hull: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub mirror: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

fn is_block(f: &Font) -> bool {
    *f == Font::Block
}

fn is_origin(v: &[f32; 2]) -> bool {
    *v == [0.0; 2]
}

/// A text a player reads: no control characters, not too long.
fn check_text(s: &str, max: usize) -> Result<()> {
    ensure!(s.chars().count() <= max, "text longer than {max} characters");
    ensure!(!s.chars().any(char::is_control), "control characters in a text");
    Ok(())
}

fn check_id(s: &str) -> Result<()> {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    ensure!(s.len() <= 32 && s.chars().all(ok), "{s:?} is no name");
    Ok(())
}

fn within(what: &str, v: f32, lo: f32, hi: f32) -> Result<()> {
    // (Not a number is outside too.)
    ensure!((lo..=hi).contains(&v), "{what} {v} is not in {lo}..{hi}");
    Ok(())
}

fn point(p: &[f32; 3]) -> Result<()> {
    p.iter().try_for_each(|&v| within("coordinate", v, -REACH, REACH))
}

fn place(p: &Place) -> Result<()> {
    match p {
        Place::Anchor(name) => check_id(name),
        Place::Point(p) => point(p),
    }
}

impl Livery {
    pub fn new(name: &str, aircraft: &str, layers: Vec<Layer>) -> Self {
        Self {
            format: FORMAT.into(),
            version: VERSION,
            name: name.into(),
            aircraft: aircraft.into(),
            images: Images::new(),
            layers,
        }
    }

    /// Reads a file's or an import's text.
    pub fn from_json(text: &str) -> Result<Self> {
        ensure!(text.len() <= MAX_BYTES, "larger than {} KB", MAX_BYTES >> 10);
        let l: Self = serde_json::from_str(text)?;
        l.check()?;
        Ok(l)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a livery is plain data")
    }

    /// Whether it may be written, sent and painted: the right format, within the limits.
    pub fn check(&self) -> Result<()> {
        ensure!(self.format == FORMAT, "not a livery");
        ensure!(self.version <= VERSION, "made by a newer version of the game");
        check_text(&self.name, MAX_NAME)?;
        check_id(&self.aircraft)?;
        ensure!(self.images.len() <= MAX_IMAGES, "more than {MAX_IMAGES} insignia");
        self.images.keys().try_for_each(|id| check_id(id))?;
        ensure!(self.layers.len() <= MAX_LAYERS, "more than {MAX_LAYERS} layers");
        let mut points = 0;
        for l in &self.layers {
            match l {
                Layer::Fill(f) => f.panel.iter().try_for_each(point)?,
                Layer::Camo(c) => {
                    ensure!(c.colors.len() <= MAX_COLOURS, "more than {MAX_COLOURS} colours");
                    within("scale", c.scale, 0.05, REACH)?;
                    within("cover", c.cover, 0.0, 1.0)?;
                }
                Layer::Mark(m) => {
                    check_id(&m.id)?;
                    place(&m.at)?;
                    within("size", m.size, 0.02, REACH)?;
                    within("turn", m.turn, -360.0, 360.0)?;
                }
                Layer::Text(t) => {
                    check_text(&t.text, MAX_TEXT)?;
                    place(&t.at)?;
                    within("height", t.height, 0.02, REACH)?;
                    within("turn", t.turn, -360.0, 360.0)?;
                    t.shift.iter().try_for_each(|&v| within("shift", v, -REACH, REACH))?;
                }
                Layer::Brush(s) | Layer::Erase(s) => {
                    ensure!(
                        s.color.is_some() == matches!(l, Layer::Brush(_)),
                        "a brush has a colour, an eraser none"
                    );
                    within("radius", s.radius, 0.005, 10.0)?;
                    s.points.iter().try_for_each(point)?;
                    ensure!(
                        s.normals.is_empty() || s.normals.len() == s.points.len(),
                        "as many normals as points"
                    );
                    points += s.points.len();
                }
                Layer::Stripe(s) => {
                    within("width", s.width, 0.005, 10.0)?;
                    point(&s.from)?;
                    point(&s.to)?;
                    s.eye.iter().try_for_each(|&v| within("eye", v, -EYE, EYE))?;
                }
            }
        }
        ensure!(points <= MAX_POINTS, "more than {MAX_POINTS} brush points");
        ensure!(self.to_json().len() <= MAX_BYTES, "larger than {} KB", MAX_BYTES >> 10);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r##"{ "format": "sm89-livery", "version": 1, "name": "Two-tone", "aircraft": "f16",
      "layers": [
        { "fill": { "color": "#b9a27c" } },
        { "fill": { "color": "#9fb0ba", "facing": "down" } },
        { "camo": { "pattern": "blotch", "colors": ["#7d6a4a"], "scale": 3.5, "cover": 0.45, "seed": 7 } },
        { "mark": { "id": "us", "at": "wing_top_left", "size": 1.1 } },
        { "text": { "text": "AF 89", "font": "stencil", "at": [0.0, 2.9, 5.6], "facing": "left", "height": 0.45, "color": "#20242a" } },
        { "brush": { "color": "#4d5a3c", "radius": 0.3, "points": [[1.2, 0.3, -2.0]], "mirror": true } },
        { "erase": { "radius": 0.3, "points": [[1.2, 0.3, -2.0]], "normals": [[0, 100, 0]] } },
        { "stripe": { "color": "#ffffff", "width": 0.25, "from": [0, 1, 0], "to": [0, 1, 2], "eye": [-30, 5, 0], "hull": true } } ] }"##;

    #[test]
    fn a_livery_reads_back() {
        let l = Livery::from_json(SAMPLE).unwrap();
        assert_eq!(l.layers.len(), 8);
        assert_eq!(Livery::from_json(&l.to_json()).unwrap(), l);
    }

    /// The player's own insignia are in the file, whole.
    #[test]
    fn insignia_travel_with_the_livery() {
        let mut l = Livery::from_json(SAMPLE).unwrap();
        assert!(!l.to_json().contains("images"));
        let flag = crate::insignia::tests::flag(60, 40);
        l.images.insert(flag.id(), flag.clone());
        l.check().unwrap();
        let back = Livery::from_json(&l.to_json()).unwrap();
        assert!(back == l && back.images[&flag.id()].pixels == flag.pixels);
        for i in 0..MAX_IMAGES {
            l.images.insert(format!("own_{i}"), flag.clone());
        }
        assert!(l.check().is_err(), "too many");
        l.images = [("../flag".into(), flag)].into();
        assert!(l.check().is_err(), "no name");
    }

    #[test]
    fn bad_liveries_are_refused() {
        for (from, to) in [
            ("sm89-livery", "a mission"),
            ("\"version\": 1", "\"version\": 99"),
            ("#b9a27c", "red"),
            ("#b9a27c", "#ééé"),
            ("\"scale\": 3.5", "\"scale\": 0"),
            ("\"cover\": 0.45", "\"cover\": 1e40"),
            ("\"size\": 1.1", "\"size\": 1000"),
            ("\"id\": \"us\"", "\"id\": \"../us\""),
            ("AF 89", "AF\\n89"),
            ("\"stencil\"", "\"comic\""),
            ("AF 89", "far too long a text for the side of any aircraft"),
            ("[[0, 100, 0]]", "[[0, 100, 0], [0, 100, 0]]"),
            ("\"color\": \"#4d5a3c\", ", ""),
            ("\"blotch\"", "\"spots\""),
            ("\"width\": 0.25", "\"width\": 0"),
            ("[-30, 5, 0]", "[-3000, 5, 0]"),
        ] {
            let text = SAMPLE.replacen(from, to, 1);
            assert_ne!(text, SAMPLE);
            assert!(Livery::from_json(&text).is_err(), "{to}");
        }
        for bad in ["", "[]", "{}"] {
            assert!(Livery::from_json(bad).is_err());
        }
        let mut l = Livery::from_json(SAMPLE).unwrap();
        l.layers = vec![l.layers[0].clone(); MAX_LAYERS + 1];
        assert!(l.check().is_err());
        // Within every count, but too large a file.
        let dots = Stroke {
            color: Some(Colour([1, 2, 3])),
            radius: 0.123,
            points: vec![[1.234, 5.678, -9.012]; 18_000],
            normals: vec![],
            mirror: false,
        };
        l.layers = vec![Layer::Brush(dots)];
        assert!(l.check().is_err());
    }
}
