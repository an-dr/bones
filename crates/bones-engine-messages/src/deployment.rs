//! `deployment/*`: the application's deployment on this machine, on a page's
//! or guest's behalf (ADR-068, ADR-071): placing it, keeping it updated, and
//! registering it with the desktop.
//!
//! What is installed, from where releases come, and under which names it is
//! registered are fixed by whoever composed the engine. A request only
//! chooses the action: a guest that could name the manifest URL could make
//! the host stage any binary, and one that could name the executable could
//! register any program as a folder action the shell runs for the user.
//!
//! Every request carries a caller-chosen id and the result repeats it. The
//! native module works off the frame thread, so results arrive in the order
//! the work finishes.

mod action;
mod outcome;
mod request;
mod result;

pub use action::Action;
pub use outcome::Outcome;
pub use request::Request;
pub use result::Result;

/// The bus endpoint name the `deployment` bridge module registers under, and
/// the sender of every `deployment/result`.
pub const ENDPOINT: &str = "deployment";

#[cfg(test)]
mod tests;
