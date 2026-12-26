//! The native extension contract for entity behaviours (ADR-061). The
//! built-in behaviours use the same contract a game does.

mod contract;
mod ctx;
mod velocity_proposal;

pub use contract::{Behaviour, BehaviourFactory};
pub use ctx::BehaviourCtx;
pub use velocity_proposal::VelocityProposal;
