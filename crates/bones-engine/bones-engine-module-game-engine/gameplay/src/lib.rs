//! The gameplay kit: behaviours that most action games share, attached to
//! game-core entities by configuration instead of code.
//!
//! - [`Gameplay`] is the native module. Register it with `.module(...)`;
//!   owners talk to it over the `gameplay/*` topics.
//! - [`Actors`] is the same logic with no engine attached: it takes
//!   declarations, positions, ticks, and swings, and returns [`Event`]s.
//!   The module runs one; tests use it directly.
//! - [`Behaviour`] is the contract a game's own behaviours implement, the
//!   same one the built-in ones use.
//! - [`ActorConfig`] is the actor format an owner sends in `gameplay/actor`.
//!
//! The README describes the actor format and the behaviours.

mod actions;
mod actors;
mod behaviour;
mod body;
mod builtin;
mod character;
mod config;
mod module;
mod navigation;
mod projectiles;
mod script;
mod swing;

pub use actors::{select_target, Actors, Event, Shot, Swing, Target};
pub use behaviour::{Behaviour, BehaviourCtx, BehaviourFactory, VelocityProposal};
pub use character::Contacts;
pub use config::{ActorConfig, Chase, Flee, Melee, Patrol, Ranged};
pub use module::{BehaviourValidator, Gameplay};
pub use navigation::{next_waypoint, Obstacle};
