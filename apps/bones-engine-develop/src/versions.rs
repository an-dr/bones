//! The versions this build of `bones-develop` reports.

/// This tool's own version line (ADR-067).
pub const TOOL: &str = env!("CARGO_PKG_VERSION");

/// The ABI line: the version of the `bones-engine-messages` it is built with.
pub const ABI: &str = bones_engine_messages::ABI_VERSION;
