//! Feedback that is not an entity of the game: a fade of the whole screen
//! and short bursts of particles in the world.
//!
//! - [`Effects`] is the native module, endpoint `game-effects`. Owners talk to
//!   it over `game-effects/*`.
//! - [`EffectsState`] is the same logic with no engine attached: requests
//!   and ticks in, rectangles to draw out.

mod builtin;
mod effect;
mod effects_state;
mod module;
mod script;

pub use effect::{DrawList, Effect, EffectFactory};
pub use effects_state::{EffectsState, Rect};
pub use module::Effects;
