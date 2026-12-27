//! The versions this build of `bones-develop` reports and pins.

/// This tool's own version line (ADR-067).
pub const TOOL: &str = env!("CARGO_PKG_VERSION");

/// The engine line: the version of `bones-engine` this tool is built with.
pub const ENGINE: &str = bones_engine::ENGINE_VERSION;

/// The ABI line: the version of `bones-engine-messages` this tool is built with.
pub const ABI: &str = bones_engine_messages::ABI_VERSION;

/// The deployment library version this tool is built with (ADR-068).
pub const DEPLOYMENT: &str = bones_engine_lib_deployment::DEPLOYMENT_VERSION;
