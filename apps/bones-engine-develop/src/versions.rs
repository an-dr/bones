//! The two version lines this build of `bones-develop` belongs to (ADR-029).

/// The engine line: this crate's own version.
pub const ENGINE: &str = env!("CARGO_PKG_VERSION");

/// The ABI line: the version of the `bones-engine-messages` it is built with.
pub const ABI: &str = bones_engine_messages::ABI_VERSION;
