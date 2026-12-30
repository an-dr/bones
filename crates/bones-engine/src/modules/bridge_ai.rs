//! The `ai` bridge module: `bones-engine-lib-ai`'s operations on the bus (ADR-069, ADR-071).
//!
//! - It answers `ai/request` on `ai/result`.
//! - What may be installed and which workspace is meant are the
//!   application's to say, never a request's.

mod ai_module;
mod worker;
mod workspace;

pub use ai_module::AiModule;
pub use workspace::Workspace;

// By name, so the library can grow without changing the engine's API.
pub use bones_engine_lib_ai::{
    check_tools, check_tools_with, check_workspace, check_workspace_with, host, inspect,
    inspect_servers, inspect_servers_with, inspect_with, install, install_in_workspace,
    install_in_workspace_with, install_with, read_sections, read_sections_with, register_servers,
    register_servers_with, remove_section, remove_section_with, set_section, set_section_with,
    uninstall, uninstall_from_workspace, uninstall_from_workspace_with, uninstall_with,
    unregister_servers, unregister_servers_with, Action, Change, Description, DirEntry, EntryKind,
    Error, Finding, FindingKind, FoundSection, Host, HostError, HostErrorKind, HostResult,
    InstalledServer, InstalledSkill, Lifetime, McpServer, Method, NativeHost, Options, Outcome,
    PathStyle, Plugin, PluginDescription, Request, Response, Result, Section, Setup, Skill,
    SkillsFolder, State, Target, Tool, ToolDescription, Transport,
};

#[cfg(test)]
mod tests;
