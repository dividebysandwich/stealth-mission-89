//! Voice orders: the radio menu's calls said instead of picked, the wingman's, the AWACS's,
//! the ATC's, the ground crew's and the other seat's, and the cockpit's commands said instead
//! of their keys. Hold the voice order key (U by default, or a HOTAS or VR button mapped to
//! it), say the menu's line, alone or after who is called ("Two, cover me"), and let go; or,
//! set to automatic, just say it. The speech is recognized on the player's computer by Whisper
//! (`whisper.rs`), its model downloaded from the options (`model.rs`); the radio menu then
//! makes the call as if picked, or presses the command's key (`radio_menu.rs`). Not in the
//! browser build.

#[cfg(not(target_arch = "wasm32"))]
mod ear;
#[cfg(not(target_arch = "wasm32"))]
mod listen;
#[cfg(not(target_arch = "wasm32"))]
pub mod model;
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
mod orders;
#[cfg(not(target_arch = "wasm32"))]
mod whisper;

#[cfg(not(target_arch = "wasm32"))]
pub use ear::VoiceCommandPlugin;
pub use orders::{Order, spoken};
#[cfg(not(target_arch = "wasm32"))]
pub use orders::{listed, spoken_language};
