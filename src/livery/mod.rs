//! Aircraft liveries (the format, the layout, the painting and the game's own:
//! crates/stealth-livery): which aircraft wears which (`wardrobe`), and its model dressed in it
//! (`shop`).
//!
//! An aircraft's model is spawned plain, with a `Wearer` on its root; the rest follows from
//! that.

mod body;
mod shop;
mod wardrobe;

use bevy::prelude::*;

pub use shop::CutFrom;
pub use wardrobe::{Liveries, Pick, Wearer, Who};

pub struct LiveryPlugin;

impl Plugin for LiveryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<shop::Paintshop>().init_resource::<Liveries>().add_systems(
            Update,
            (wardrobe::follow_flight, wardrobe::choose, shop::dress, shop::sweep)
                .chain()
                .run_if(resource_exists::<crate::palette::Palette>),
        );
    }
}
