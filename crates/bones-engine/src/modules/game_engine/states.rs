//! The game's state stack: which of menu, play, pause, or cutscene the
//! game is in, and what that pauses.
//!
//! - [`States`] is the native module, endpoint `game-states`. Owners talk to it
//!   over `game-states/*`.
//! - [`Stack`] is the same logic with no engine attached.

mod change;
mod module;
mod stack;

pub use change::Change;
pub use module::States;
pub use stack::Stack;
