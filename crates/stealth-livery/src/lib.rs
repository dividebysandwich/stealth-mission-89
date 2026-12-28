//! Aircraft liveries: what a livery is (its JSON), how an aircraft's faces are laid out on its
//! livery's texture, and the painting of that texture. Without Bevy: the server checks the
//! players' liveries with it too.
//!
//! Everything is in the aircraft's frame as its model has it, in metres: x right, y up, the nose
//! towards -z. A livery is a list of layers painted one over the other in that space; the texture
//! is only made from them (`bake`), at whatever size is wanted.

pub mod anchor;
pub mod bake;
pub mod catalogue;
pub mod font;
pub mod format;
pub mod insignia;
pub mod marks;
pub mod ramps;
pub mod stripe;
pub mod unwrap;

pub use anchor::Anchors;
pub use bake::{Canvas, Picture, Texels, Tools, bake};
pub use catalogue::{Catalogue, Side};
pub use format::{Colour, Livery};
pub use insignia::{Images, Insignia};
pub use marks::Marks;
pub use unwrap::{Atlas, Face, unwrap};
