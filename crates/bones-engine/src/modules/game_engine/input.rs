//! Input actions: keys, gamepad buttons, and stick directions bound to
//! named actions such as `attack` or `move`, so the code that plays a game
//! reads actions and a player may rebind them.
//!
//! - [`InputActions`] is the native module, endpoint `game-input`. Owners
//!   talk to it over `game-input/*`.
//! - [`Mapper`] holds the shared action map and one per local player;
//!   [`Bindings`] is one map. Both work with no engine attached: inputs in,
//!   [`Event`]s out.

mod action;
mod binding;
mod bindings;
mod device;
mod mapper;
mod modifier;
mod module;

pub use action::Action;
pub use binding::Binding;
pub use bindings::{Bindings, Event, Input, AXIS_THRESHOLD, DEAD_ZONE};
pub use device::Device;
pub use mapper::Mapper;
pub use modifier::Modifier;
pub use module::InputActions;
