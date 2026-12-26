//! Sets up AI coding tools with a product's skills and MCP servers (ADR-065).
//!
//! - A [`Plugin`] is what a product ships; a [`SkillsFolder`] is where a tool
//!   or a workspace looks for skills.
//! - [`install`] makes a folder match a plugin, [`inspect`] says how far it is
//!   from that, and [`uninstall`] takes the plugin out again.
//! - [`register_servers`] does for MCP servers what [`install`] does for
//!   skills; [`install_in_workspace`] sets up one workspace alone.
//! - [`set_section`] keeps guidance in `AGENTS.md`, and the checks find what
//!   is broken.
//! - What this crate cannot prove it placed, it never changes: a copy is
//!   proven by its receipt, a link by where it points, a server by the ledger
//!   beside the tool's configuration, and a section by its markers.

mod content_hash;
mod directory_link;
mod edit;
mod error;
mod health;
mod instructions;
mod operations;
mod plugin;
mod sections;
mod servers;
mod setup;
mod skills_folder;
mod tool;
mod workspace;

pub use error::{Error, Result};
pub use health::{check_tools, check_workspace, Finding, FindingKind};
pub use operations::{
    Description, Outcome, PluginDescription, Request, Response, Setup, Target, ToolDescription,
};
pub use plugin::{McpServer, Plugin, Skill, Transport};
pub use sections::{read_sections, remove_section, set_section, FoundSection, Lifetime, Section};
pub use servers::{inspect_servers, register_servers, unregister_servers, InstalledServer};
pub use setup::{
    inspect, install, uninstall, Action, Change, InstalledSkill, Method, Options, State,
};
pub use skills_folder::SkillsFolder;
pub use tool::Tool;
pub use workspace::{install_in_workspace, uninstall_from_workspace};
