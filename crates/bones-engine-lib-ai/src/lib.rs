//! Sets up AI coding tools with a product's skills and MCP servers (ADR-069, ADR-071).
//!
//! - A [`Plugin`] is what a product ships; a [`SkillsFolder`] is where a tool
//!   or a workspace looks for skills.
//! - [`install`] makes a folder match a plugin, [`inspect`] says how far it is
//!   from that, and [`uninstall`] takes the plugin out again.
//! - [`register_servers`] does for MCP servers what [`install`] does for
//!   skills; [`install_in_workspace`] sets up one workspace alone.
//! - [`set_section`] keeps guidance in `AGENTS.md`, and the checks find what
//!   is broken.
//! - All OS access goes through [`Host`] (defaulting to [`NativeHost`] on
//!   native targets), so the same logic links natively and compiles to
//!   `wasm32-wasip2`.
//! - What this crate cannot prove it placed, it never changes: a copy is
//!   proven by its receipt, a link by where it points, a server by the ledger
//!   beside the tool's configuration, and a section by its markers.
#![cfg_attr(docsrs, feature(doc_cfg))]
// An enum that may gain variants is `#[non_exhaustive]`; a closed one says so with
// `#[expect(clippy::exhaustive_enums)]`.
#![warn(clippy::exhaustive_enums)]

mod content_hash;
mod directory_link;
mod edit;
mod error;
mod health;
pub mod host;
mod instructions;
mod operations;
mod plugin;
mod portable_path;
mod sections;
mod servers;
mod setup;
mod skills_folder;
mod tool;
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
mod wasm;
mod workspace;

pub use error::{Error, Result};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use health::{check_tools, check_workspace};
pub use health::{check_tools_with, check_workspace_with, Finding, FindingKind};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use host::NativeHost;
pub use host::{DirEntry, EntryKind, Host, HostError, HostErrorKind, HostResult, PathStyle};
pub use operations::{
    Description, Outcome, PluginDescription, Request, Response, Setup, Target, ToolDescription,
};
pub use plugin::{McpServer, Plugin, Skill, Transport};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use sections::{read_sections, remove_section, set_section};
pub use sections::{
    read_sections_with, remove_section_with, set_section_with, FoundSection, Lifetime, Section,
};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use servers::{inspect_servers, register_servers, unregister_servers};
pub use servers::{
    inspect_servers_with, register_servers_with, unregister_servers_with, InstalledServer,
};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use setup::{inspect, install, uninstall};
pub use setup::{
    inspect_with, install_with, uninstall_with, Action, Change, InstalledSkill, Method, Options,
    State,
};
pub use skills_folder::SkillsFolder;
pub use tool::Tool;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use workspace::{install_in_workspace, uninstall_from_workspace};
pub use workspace::{install_in_workspace_with, uninstall_from_workspace_with};
