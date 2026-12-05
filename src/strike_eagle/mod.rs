//! The F-15E Strike Eagle's own avionics: its multipurpose displays (`mpd`), green
//! monochrome MPDs and colour MPCDs with the F-15E's pages (`pages`): ADI, HSI, TSD, ENG,
//! the radar's air-to-air and air-to-ground pages, TEWS, the terrain following radar, the
//! targeting pod, the armament, the HUD's repeater; MENU 1 behind each display's M button,
//! three pages a display steps through (its castle switch).

pub mod mpd;
pub mod pages;
pub mod ufc;

use crate::settings::AppState;
use bevy::prelude::*;

pub struct StrikeEaglePlugin;

impl Plugin for StrikeEaglePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ufc::Ufc>()
            .add_message::<ufc::PressKey>()
            .add_systems(OnEnter(AppState::Flight), reset);
    }
}

/// A face of the F-15E's panels drawn on the cockpit's atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// The engine monitor display (`crate::emd`).
    Emd,
}

/// A new flight: the UFC on its main page.
fn reset(mut ufc: ResMut<ufc::Ufc>) {
    *ufc = default();
}
