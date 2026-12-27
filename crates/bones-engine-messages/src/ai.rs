//! `ai/*`: setting up the user's AI coding tools with the application's
//! plugins (ADR-069).
//!
//! - The payloads carry JSON documents, the same ones `bones-engine-lib-ai`
//!   accepts and returns; the user guide's AI setup page describes them.
//! - A request chooses among the plugins and the workspace the application
//!   fixed. It cannot name a path, a command, or a server: an installed skill
//!   instructs an agent, so choosing its source is as powerful as running a
//!   program.

mod request;
mod result;

pub use request::Request;
pub use result::Result;

/// The bus endpoint name the `ai` native module registers under, and the
/// sender of every `ai/result`.
pub const ENDPOINT: &str = "ai";

#[cfg(test)]
mod tests;
