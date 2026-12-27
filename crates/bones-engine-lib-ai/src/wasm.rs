//! WIT Component Model adapter for `wasm32-wasip2` (ADR-071).
//!
//! Exhaustively maps between this crate's Rust types and the WIT types in
//! `wit/world.wit`, so any type change fails to compile until the WIT contract
//! and generated TypeScript definitions are updated together.

use std::path::Path;
use std::sync::Arc;

use crate::host::{DirEntry, EntryKind, Host, HostError, HostErrorKind, HostResult, PathStyle};
use crate::{
    read_sections_with, remove_section_with, set_section_with, Action, Change, Description,
    Finding, FindingKind, FoundSection, InstalledServer, InstalledSkill, Lifetime, Method, Outcome,
    PluginDescription, Request, Response, Section, Setup, State, Target, Tool, ToolDescription,
};

wit_bindgen::generate!({
    world: "lib-ai",
    path: "wit",
});

use bones::lib_ai::host as wit_host;
use exports::bones::lib_ai::api as wit_api;

struct WitHost;

fn map_host_err(error: wit_host::HostError) -> HostError {
    let kind = match error.kind {
        wit_host::HostErrorKind::NotFound => HostErrorKind::NotFound,
        wit_host::HostErrorKind::AlreadyExists => HostErrorKind::AlreadyExists,
        wit_host::HostErrorKind::Unsupported => HostErrorKind::Unsupported,
        wit_host::HostErrorKind::Io => HostErrorKind::Io,
    };
    HostError::new(kind, error.message)
}

fn map_entry_kind(kind: wit_host::EntryKind) -> EntryKind {
    match kind {
        wit_host::EntryKind::File => EntryKind::File,
        wit_host::EntryKind::Dir => EntryKind::Dir,
        wit_host::EntryKind::Link => EntryKind::Link,
    }
}

impl Host for WitHost {
    fn path_style(&self) -> PathStyle {
        match wit_host::get_path_style() {
            wit_host::PathStyle::Posix => PathStyle::Posix,
            wit_host::PathStyle::Windows => PathStyle::Windows,
        }
    }

    fn home_dir(&self) -> Option<String> {
        wit_host::home_dir()
    }

    fn stat(&self, path: &str) -> HostResult<Option<EntryKind>> {
        wit_host::stat(path)
            .map(|opt| opt.map(map_entry_kind))
            .map_err(map_host_err)
    }

    fn symlink_stat(&self, path: &str) -> HostResult<Option<EntryKind>> {
        wit_host::symlink_stat(path)
            .map(|opt| opt.map(map_entry_kind))
            .map_err(map_host_err)
    }

    fn read_bytes(&self, path: &str) -> HostResult<Vec<u8>> {
        wit_host::read_bytes(path).map_err(map_host_err)
    }

    fn write_bytes(&self, path: &str, content: &[u8]) -> HostResult<()> {
        wit_host::write_bytes(path, content).map_err(map_host_err)
    }

    fn copy_permissions(&self, from: &str, to: &str) -> HostResult<()> {
        wit_host::copy_permissions(from, to).map_err(map_host_err)
    }

    fn create_dir_all(&self, path: &str) -> HostResult<()> {
        wit_host::create_dir_all(path).map_err(map_host_err)
    }

    fn read_dir(&self, path: &str) -> HostResult<Vec<DirEntry>> {
        wit_host::read_dir(path)
            .map(|entries| {
                entries
                    .into_iter()
                    .map(|entry| DirEntry {
                        name: entry.name,
                        kind: map_entry_kind(entry.kind),
                    })
                    .collect()
            })
            .map_err(map_host_err)
    }

    fn remove_file(&self, path: &str) -> HostResult<()> {
        wit_host::remove_file(path).map_err(map_host_err)
    }

    fn remove_dir(&self, path: &str) -> HostResult<()> {
        wit_host::remove_dir(path).map_err(map_host_err)
    }

    fn remove_dir_all(&self, path: &str) -> HostResult<()> {
        wit_host::remove_dir_all(path).map_err(map_host_err)
    }

    fn rename(&self, from: &str, to: &str) -> HostResult<()> {
        wit_host::rename(from, to).map_err(map_host_err)
    }

    fn canonicalize(&self, path: &str) -> HostResult<String> {
        wit_host::canonicalize(path).map_err(map_host_err)
    }

    fn absolute(&self, path: &str) -> HostResult<String> {
        wit_host::absolute(path).map_err(map_host_err)
    }

    fn read_link(&self, path: &str) -> HostResult<Option<String>> {
        wit_host::read_link(path).map_err(map_host_err)
    }

    fn create_dir_link(&self, target: &str, link: &str) -> HostResult<()> {
        wit_host::create_dir_link(target, link).map_err(map_host_err)
    }

    fn remove_dir_link(&self, link: &str) -> HostResult<()> {
        wit_host::remove_dir_link(link).map_err(map_host_err)
    }
}

struct Component;

fn build_setup(config: wit_api::SetupConfig) -> Setup {
    let mut setup = Setup::with_host(Arc::new(WitHost));
    for plugin in config.plugins {
        setup = setup.plugin(plugin);
    }
    if let Some(home) = config.home {
        setup = setup.home(home);
    }
    if let Some(workspace) = config.workspace {
        setup = setup.workspace(workspace);
    }
    setup
}

fn from_wit_tool(tool: wit_api::Tool) -> Tool {
    match tool {
        wit_api::Tool::Antigravity => Tool::Antigravity,
        wit_api::Tool::Claude => Tool::ClaudeCode,
        wit_api::Tool::Codex => Tool::Codex,
        wit_api::Tool::Copilot => Tool::CopilotCli,
        wit_api::Tool::Deepseek => Tool::DeepSeekHarness,
    }
}

fn to_wit_tool(tool: Tool) -> wit_api::Tool {
    match tool {
        Tool::Antigravity => wit_api::Tool::Antigravity,
        Tool::ClaudeCode => wit_api::Tool::Claude,
        Tool::Codex => wit_api::Tool::Codex,
        Tool::CopilotCli => wit_api::Tool::Copilot,
        Tool::DeepSeekHarness => wit_api::Tool::Deepseek,
    }
}

fn from_wit_target(target: wit_api::Target) -> Target {
    match target {
        wit_api::Target::Tool(tool) => Target::Tool(from_wit_tool(tool)),
        wit_api::Target::Workspace => Target::Workspace,
    }
}

fn to_wit_target(target: Target) -> wit_api::Target {
    match target {
        Target::Tool(tool) => wit_api::Target::Tool(to_wit_tool(tool)),
        Target::Workspace => wit_api::Target::Workspace,
    }
}

fn from_wit_method(method: wit_api::Method) -> Method {
    match method {
        wit_api::Method::Copy => Method::Copy,
        wit_api::Method::Link => Method::Link,
    }
}

fn to_wit_method(method: Method) -> wit_api::Method {
    match method {
        Method::Copy => wit_api::Method::Copy,
        Method::Link => wit_api::Method::Link,
    }
}

fn to_wit_action(action: Action) -> wit_api::Action {
    match action {
        Action::Installed => wit_api::Action::Installed,
        Action::Updated => wit_api::Action::Updated,
        Action::Removed => wit_api::Action::Removed,
        Action::Unchanged => wit_api::Action::Unchanged,
        Action::KeptEdited => wit_api::Action::KeptEdited,
        Action::KeptForeign => wit_api::Action::KeptForeign,
        Action::Unsupported => wit_api::Action::Unsupported,
    }
}

fn to_wit_state(state: State) -> wit_api::State {
    match state {
        State::Missing => wit_api::State::Missing,
        State::Current => wit_api::State::Current,
        State::Outdated => wit_api::State::Outdated,
        State::Edited => wit_api::State::Edited,
        State::Renamed { to } => wit_api::State::Renamed(to),
        State::Withdrawn => wit_api::State::Withdrawn,
        State::Provided => wit_api::State::Provided,
        State::OtherVersion { version } => wit_api::State::OtherVersion(version),
        State::Foreign => wit_api::State::Foreign,
        State::Unsupported => wit_api::State::Unsupported,
    }
}

fn to_wit_change(change: Change) -> wit_api::Change {
    let Change { name, action } = change;
    wit_api::Change {
        name,
        action: to_wit_action(action),
    }
}

fn to_wit_installed_skill(skill: InstalledSkill) -> wit_api::InstalledSkill {
    let InstalledSkill {
        name,
        path,
        state,
        method,
    } = skill;
    wit_api::InstalledSkill {
        name,
        path: path.to_string_lossy().into_owned(),
        state: to_wit_state(state),
        method: method.map(to_wit_method),
    }
}

fn to_wit_installed_server(server: InstalledServer) -> wit_api::InstalledServer {
    let InstalledServer { name, state } = server;
    wit_api::InstalledServer {
        name,
        state: to_wit_state(state),
    }
}

fn to_wit_installed_outcome(
    outcome: Outcome<InstalledSkill, InstalledServer>,
) -> wit_api::InstalledOutcome {
    let Outcome {
        plugin,
        target,
        skills,
        servers,
        error,
    } = outcome;
    wit_api::InstalledOutcome {
        plugin,
        target: to_wit_target(target),
        skills: skills.into_iter().map(to_wit_installed_skill).collect(),
        servers: servers.into_iter().map(to_wit_installed_server).collect(),
        error,
    }
}

fn to_wit_changed_outcome(outcome: Outcome<Change, Change>) -> wit_api::ChangedOutcome {
    let Outcome {
        plugin,
        target,
        skills,
        servers,
        error,
    } = outcome;
    wit_api::ChangedOutcome {
        plugin,
        target: to_wit_target(target),
        skills: skills.into_iter().map(to_wit_change).collect(),
        servers: servers.into_iter().map(to_wit_change).collect(),
        error,
    }
}

fn to_wit_description(description: Description) -> wit_api::Description {
    let Description {
        plugins,
        tools,
        workspace,
    } = description;
    wit_api::Description {
        plugins: plugins
            .into_iter()
            .map(
                |PluginDescription {
                     name,
                     version,
                     description,
                     skills,
                     servers,
                 }| wit_api::PluginDescription {
                    name,
                    version,
                    description,
                    skills,
                    servers,
                },
            )
            .collect(),
        tools: tools
            .into_iter()
            .map(
                |ToolDescription { id, name, present }| wit_api::ToolDescription {
                    id: id.to_string(),
                    name: name.to_string(),
                    present,
                },
            )
            .collect(),
        workspace: workspace.map(|path| path.to_string_lossy().into_owned()),
    }
}

fn to_wit_finding_kind(kind: FindingKind) -> wit_api::FindingKind {
    match kind {
        FindingKind::BrokenLink => wit_api::FindingKind::BrokenLink,
        FindingKind::DifferingSkill => wit_api::FindingKind::DifferingSkill,
        FindingKind::InvalidSkill => wit_api::FindingKind::InvalidSkill,
        FindingKind::LeftoverSection => wit_api::FindingKind::LeftoverSection,
        FindingKind::BrokenSection => wit_api::FindingKind::BrokenSection,
    }
}

fn to_wit_finding(finding: Finding) -> wit_api::Finding {
    let Finding {
        kind,
        path,
        problem,
        fix,
        section,
    } = finding;
    wit_api::Finding {
        kind: to_wit_finding_kind(kind),
        path: path.to_string_lossy().into_owned(),
        problem,
        fix,
        section,
    }
}

fn from_wit_lifetime(lifetime: wit_api::Lifetime) -> Lifetime {
    match lifetime {
        wit_api::Lifetime::Permanent => Lifetime::Permanent,
        wit_api::Lifetime::Temporary => Lifetime::Temporary,
    }
}

fn to_wit_lifetime(lifetime: Lifetime) -> wit_api::Lifetime {
    match lifetime {
        Lifetime::Permanent => wit_api::Lifetime::Permanent,
        Lifetime::Temporary => wit_api::Lifetime::Temporary,
    }
}

fn to_wit_found_section(section: FoundSection) -> wit_api::FoundSection {
    let FoundSection {
        id,
        lifetime,
        line,
        // Byte range is internal to Rust section rewriting and omitted from the WIT surface.
        range: _,
    } = section;
    wit_api::FoundSection {
        id,
        lifetime: to_wit_lifetime(lifetime),
        line: line as u32,
    }
}

fn from_wit_request(request: wit_api::Request) -> Request {
    match request {
        wit_api::Request::Describe => Request::Describe {},
        wit_api::Request::Inspect(opts) => Request::Inspect {
            plugins: opts.plugins,
            targets: opts
                .targets
                .map(|targets| targets.into_iter().map(from_wit_target).collect()),
        },
        wit_api::Request::Install(opts) => Request::Install {
            plugins: opts.plugins,
            targets: opts.targets.into_iter().map(from_wit_target).collect(),
            method: from_wit_method(opts.method),
            overwrite_edited: opts.overwrite_edited,
        },
        wit_api::Request::Uninstall(opts) => Request::Uninstall {
            plugins: opts.plugins,
            targets: opts.targets.into_iter().map(from_wit_target).collect(),
            remove_edited: opts.remove_edited,
        },
        wit_api::Request::Check => Request::Check {},
    }
}

fn to_wit_response(response: Response) -> wit_api::Response {
    match response {
        Response::Description(desc) => wit_api::Response::Description(to_wit_description(desc)),
        Response::Installed(outcomes) => wit_api::Response::Installed(
            outcomes.into_iter().map(to_wit_installed_outcome).collect(),
        ),
        Response::Changed(outcomes) => {
            wit_api::Response::Changed(outcomes.into_iter().map(to_wit_changed_outcome).collect())
        }
        Response::Findings(findings) => {
            wit_api::Response::Findings(findings.into_iter().map(to_wit_finding).collect())
        }
        Response::Error(message) => wit_api::Response::Error(message),
    }
}

impl wit_api::Guest for Component {
    fn perform(config: wit_api::SetupConfig, request: wit_api::Request) -> wit_api::Response {
        let setup = build_setup(config);
        to_wit_response(setup.perform(&from_wit_request(request)))
    }

    fn perform_json(config: wit_api::SetupConfig, request_json: String) -> String {
        let setup = build_setup(config);
        setup.perform_json(&request_json).to_json()
    }

    fn read_sections(path: String) -> Result<Vec<wit_api::FoundSection>, String> {
        read_sections_with(&WitHost, Path::new(&path))
            .map(|sections| sections.into_iter().map(to_wit_found_section).collect())
            .map_err(|error| error.to_string())
    }

    fn set_section(path: String, section: wit_api::Section) -> Result<wit_api::Action, String> {
        let section = Section {
            id: section.id,
            lifetime: from_wit_lifetime(section.lifetime),
            text: section.text,
        };
        set_section_with(&WitHost, Path::new(&path), &section)
            .map(to_wit_action)
            .map_err(|error| error.to_string())
    }

    fn remove_section(path: String, id: String) -> Result<wit_api::Action, String> {
        remove_section_with(&WitHost, Path::new(&path), &id)
            .map(to_wit_action)
            .map_err(|error| error.to_string())
    }
}

export!(Component);
