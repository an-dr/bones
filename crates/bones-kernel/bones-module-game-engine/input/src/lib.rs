//! Input actions: keys, gamepad buttons, and stick directions bound to
//! named actions such as `attack` or `move_left`, so the code that plays a
//! game reads actions and a player may rebind them.
//!
//! - [`InputActions`] is the native module, endpoint `actions`. Owners
//!   talk to it over `actions/*`.
//! - [`Bindings`] is the same logic with no engine attached: inputs in,
//!   [`Event`]s out.

mod bindings;
mod module;

pub use bindings::{Binding, Bindings, Event, Input};
pub use module::InputActions;
