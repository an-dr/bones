//! Looking into a running game.
//!
//! - [`Inspector`] is the native module, endpoint `inspector`. Direct sends
//!   ask it about entities and recent game events; `inspector/overlay`, or
//!   its key, shows the entity under the cursor on screen.

mod module;
mod overlay;
mod trace;
mod view;

pub use module::Inspector;
