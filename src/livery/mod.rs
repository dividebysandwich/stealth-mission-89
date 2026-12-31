//! Aircraft liveries (the format, the layout, the painting and the game's own:
//! crates/stealth-livery): which aircraft wears which (`wardrobe`), and its model dressed in it
//! (`shop`).
//!
//! An aircraft's model is spawned plain, with a `Wearer` on its root; the rest follows from
//! that.

mod body;
mod editor;
mod others;
mod row;
mod shop;
mod store;
mod wardrobe;

use bevy::prelude::*;

pub use editor::{EditorCamera, LiveryEditor};
pub use row::{livery_dropdown, livery_row};
pub use shop::CutFrom;
pub use wardrobe::{Liveries, Pick, Wearer, Who, choose_place};

pub struct LiveryPlugin;

impl Plugin for LiveryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<shop::Paintshop>()
            .init_resource::<Liveries>()
            .insert_resource(LiveryEditor::from_args())
            .add_systems(
                Update,
                (
                    others::share.after(crate::net::NetSystems),
                    wardrobe::follow_flight,
                    wardrobe::choose,
                    editor::view::update,
                    shop::dress,
                    shop::sweep,
                )
                    .chain()
                    .run_if(resource_exists::<crate::palette::Palette>),
            )
            // No menu music while painting.
            .add_systems(
                Update,
                |editor: Res<LiveryEditor>, mut muted: ResMut<crate::sound::MusicMuted>| {
                    if muted.0 != editor.open() {
                        muted.0 = editor.open();
                    }
                },
            )
            .add_systems(
                bevy_egui::EguiPrimaryContextPass,
                editor::ui::window
                    .after(crate::menu::menu_ui)
                    .after(crate::campaign::ops::ops_ui)
                    .run_if(|e: Res<LiveryEditor>| e.open()),
            );
    }
}
