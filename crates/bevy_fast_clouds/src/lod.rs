//! How the clouds are drawn and how finely.

use bevy::prelude::*;

/// How the clouds are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CloudMode {
    /// Each [`crate::CloudVolume`] marched within its box, from the baked shapes.
    #[default]
    Hulls,
    /// One march through the whole sky ([`crate::layered`]): the deck and the storm
    /// cells of [`crate::layered::LayeredClouds`]; of the volumes only the cumulus are drawn.
    Layered,
}

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct CloudRenderSettings {
    pub mode: CloudMode,
    /// March steps within the cloud at most.
    pub step_count: u32,
    /// A second read of the density towards the sun at every step: the billows' own shade.
    pub relief: bool,
    /// The noise folded once more near the eye: finer grain.
    pub fine: bool,
    /// Classic look: whole ramp colours and screen-door coverage with a 4x4 ordered dither
    /// instead of blending.
    pub dither: bool,
    /// View pixels per marched pixel along each axis (1: full resolution; 2 marches a quarter
    /// of the pixels and upsamples them).
    pub resolution_scale: u32,
}

impl Default for CloudRenderSettings {
    fn default() -> Self {
        Self {
            mode: CloudMode::Hulls,
            step_count: 48,
            relief: true,
            fine: true,
            dither: false,
            resolution_scale: 1,
        }
    }
}
