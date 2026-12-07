//! The gameplay kit: behaviours that most action games share, attached to
//! game-core entities by configuration instead of code.
//!
//! - [`Gameplay`] is the native module. Register it with `.module(...)`;
//!   owners talk to it over the `gameplay/*` topics.
//! - [`Actors`] is the same logic with no engine attached: it takes
//!   declarations, positions, ticks, and swings, and returns [`Event`]s.
//!   The module runs one; tests use it directly.
//! - [`ActorConfig`] is the actor format an owner sends in `gameplay/actor`.
//!
//! The README describes the actor format and the behaviours.

mod actors;
mod behaviour;
mod config;
mod module;
mod navigation;
mod swing;

pub use actors::{select_target, Actors, Event, Swing, Target};
pub use behaviour::{Behaviour, BehaviourCtx, BehaviourFactory, VelocityProposal};
pub use config::{ActorConfig, Chase, Flee, Melee, Patrol, Ranged};
pub use module::Gameplay;
pub use navigation::{next_waypoint, Obstacle};
