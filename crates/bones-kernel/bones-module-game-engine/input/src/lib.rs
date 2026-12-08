//! Input actions: keys, gamepad buttons, and stick directions bound to
//! named actions such as `attack` or `move`, so the code that plays a game
//! reads actions and a player may rebind them.
//!
//! - [`InputActions`] is the native module, endpoint `actions`. Owners
//!   talk to it over `actions/*`.
//! - [`Bindings`] is the same logic with no engine attached: inputs in,
//!   [`Event`]s out.

mod action;
mod binding;
mod bindings;
mod modifier;
mod module;

pub use action::Action;
pub use binding::Binding;
pub use bindings::{Bindings, Event, Input, AXIS_THRESHOLD, DEAD_ZONE};
pub use modifier::Modifier;
pub use module::InputActions;
