//! Registering a plugin's MCP servers in an AI tool's own configuration.

mod config;
mod installed_server;
mod json_config;
mod ledger;
mod register;
mod toml_config;

pub use installed_server::InstalledServer;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use register::{inspect_servers, register_servers, unregister_servers};
pub use register::{inspect_servers_with, register_servers_with, unregister_servers_with};

#[cfg(test)]
mod tests;
