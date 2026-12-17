//! Registering a plugin's MCP servers in an AI tool's own configuration.

mod config;
mod installed_server;
mod json_config;
mod ledger;
mod register;
mod toml_config;

pub use installed_server::InstalledServer;
pub use register::{inspect_servers, register_servers, unregister_servers};

#[cfg(test)]
mod tests;
