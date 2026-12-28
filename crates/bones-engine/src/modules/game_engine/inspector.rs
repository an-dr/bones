//! Looking into a running game.
//!
//! - [`Inspector`] is the native module, endpoint `game-inspector`. Direct sends
//!   ask it about entities and recent game events; `game-inspector/overlay`, or
//!   its key, shows the entity under the cursor on screen.

mod module;
mod overlay;
mod trace;
mod view;

pub use module::Inspector;
