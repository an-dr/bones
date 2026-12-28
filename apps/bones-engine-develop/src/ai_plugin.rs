//! `bones-develop ai-plugin`: installs, removes, or checks the bundled
//! `bones-user` AI plugin using `bones-engine-lib-ai` (ADR-069, ADR-070).
//!
//! By default it targets the current workspace (`.ai/skills` and `AGENTS.md`).
//! Pass `--global` for all detected AI tools on this machine, or `--tool <id>`
//! for specific tools (`antigravity`, `claude`, `codex`, `copilot`, `deepseek`).

use std::path::{Path, PathBuf};

use bones_engine_lib_ai::{Method, Request, Response, Setup, Target, Tool};

use crate::Result;

const USAGE: &str = "\
usage: bones-develop ai-plugin <install|remove|status> [--global | --tool <id>... | --workspace <dir>] [--overwrite]

targets (default: current workspace):
  --workspace <dir>  install into <dir>/.ai/skills and <dir>/AGENTS.md
  --global           all detected local AI tools (skills + MCP server)
  --tool <id>        one AI tool (antigravity, claude, codex, copilot, deepseek); repeatable
  --overwrite        overwrite or remove user-edited copies";

const PLUGIN_NAME: &str = "bones-user";

/// Every file of the bundled `bones-user` Agent Plugins package.
const BUNDLED_FILES: &[(&str, &str)] = &[
    ("plugin.json", include_str!("../bones-user/plugin.json")),
    ("mcp.json", include_str!("../bones-user/mcp.json")),
    (
        "skills/bones/SKILL.md",
        include_str!("../bones-user/skills/bones/SKILL.md"),
    ),
    (
        "skills/bones/references/ai.md",
        include_str!("../bones-user/skills/bones/references/ai.md"),
    ),
    (
        "skills/bones/references/app.md",
        include_str!("../bones-user/skills/bones/references/app.md"),
    ),
    (
        "skills/bones/references/extensions.md",
        include_str!("../bones-user/skills/bones/references/extensions.md"),
    ),
    (
        "skills/bones/references/game-engine.md",
        include_str!("../bones-user/skills/bones/references/game-engine.md"),
    ),
    (
        "skills/bones/references/rules.md",
        include_str!("../bones-user/skills/bones/references/rules.md"),
    ),
    (
        "skills/bones/references/start.md",
        include_str!("../bones-user/skills/bones/references/start.md"),
    ),
    (
        "skills/bones/references/testing.md",
        include_str!("../bones-user/skills/bones/references/testing.md"),
    ),
    (
        "skills/bones/references/wire-format.md",
        include_str!("../bones-user/skills/bones/references/wire-format.md"),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Subcommand {
    Install,
    Remove,
    Status,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Scope {
    Workspace(Option<PathBuf>),
    Global,
    Tools(Vec<Tool>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Options {
    subcommand: Subcommand,
    scope: Scope,
    overwrite: bool,
}

pub fn run(args: &[String]) -> Result {
    let options = parse(args)?;
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    let report = execute(&options, &cwd, None)?;
    print!("{report}");
    Ok(())
}

/// Runs the plugin operation with an explicit working directory and optional
/// override home directory (for isolated tests).
fn execute(options: &Options, cwd: &Path, home_override: Option<&Path>) -> Result<String> {
    let staging = unpack_bundled()?;
    let plugin_dir = staging.path().join(PLUGIN_NAME);
    let mut setup = Setup::new().plugin(&plugin_dir);
    if let Some(home) = home_override {
        setup = setup.home(home);
    }

    let targets = match &options.scope {
        Scope::Workspace(dir) => {
            let root = dir.clone().unwrap_or_else(|| cwd.to_path_buf());
            setup = setup.workspace(root);
            vec![Target::Workspace]
        }
        Scope::Global => {
            let targets = detected_tools(&setup)?;
            if targets.is_empty() {
                return Ok(
                    "No supported AI tools detected in your home directory. \
                     Use --tool <antigravity|claude|codex|copilot|deepseek> or omit --global to install into the current workspace.\n"
                        .to_string(),
                );
            }
            targets
        }
        Scope::Tools(tools) => tools.iter().copied().map(Target::Tool).collect(),
    };

    let request = match options.subcommand {
        Subcommand::Install => Request::Install {
            plugins: vec![PLUGIN_NAME.to_string()],
            targets,
            // Always copy from the temporary staging folder so installed files
            // persist after this command exits.
            method: Method::Copy,
            overwrite_edited: options.overwrite,
        },
        Subcommand::Remove => Request::Uninstall {
            plugins: vec![PLUGIN_NAME.to_string()],
            targets,
            remove_edited: options.overwrite,
        },
        Subcommand::Status => Request::Inspect {
            plugins: Some(vec![PLUGIN_NAME.to_string()]),
            targets: Some(targets),
        },
    };

    format_response(setup.perform(&request))
}

fn detected_tools(setup: &Setup) -> Result<Vec<Target>> {
    match setup.perform(&Request::Describe {}) {
        Response::Description(desc) => Ok(desc
            .tools
            .into_iter()
            .filter(|tool| tool.present)
            .filter_map(|tool| Tool::from_id(tool.id).map(Target::Tool))
            .collect()),
        Response::Error(error) => Err(error),
        _ => Err("unexpected response while detecting AI tools".into()),
    }
}

fn format_response(response: Response) -> Result<String> {
    let mut out = String::new();
    match response {
        Response::Changed(outcomes) => {
            let mut failed = Vec::new();
            for outcome in outcomes {
                if let Some(error) = outcome.error {
                    failed.push(format!("{}: {error}", outcome.target.id()));
                    continue;
                }
                for change in outcome.skills {
                    out.push_str(&format!(
                        "{:<12} skill  {}: {:?}\n",
                        outcome.target.id(),
                        change.name,
                        change.action
                    ));
                }
                for change in outcome.servers {
                    out.push_str(&format!(
                        "{:<12} server {}: {:?}\n",
                        outcome.target.id(),
                        change.name,
                        change.action
                    ));
                }
            }
            if !failed.is_empty() {
                return Err(failed.join("; "));
            }
            Ok(out)
        }
        Response::Installed(outcomes) => {
            let mut failed = Vec::new();
            for outcome in outcomes {
                if let Some(error) = outcome.error {
                    failed.push(format!("{}: {error}", outcome.target.id()));
                    continue;
                }
                for skill in outcome.skills {
                    out.push_str(&format!(
                        "{:<12} skill  {}: {:?}\n",
                        outcome.target.id(),
                        skill.name,
                        skill.state
                    ));
                }
                for server in outcome.servers {
                    out.push_str(&format!(
                        "{:<12} server {}: {:?}\n",
                        outcome.target.id(),
                        server.name,
                        server.state
                    ));
                }
            }
            if !failed.is_empty() {
                return Err(failed.join("; "));
            }
            Ok(out)
        }
        Response::Error(error) => Err(error),
        _ => Err("unexpected response from bones-engine-lib-ai".into()),
    }
}

fn unpack_bundled() -> Result<tempfile::TempDir> {
    let dir = tempfile::tempdir().map_err(|error| format!("creating temp folder: {error}"))?;
    let root = dir.path().join(PLUGIN_NAME);
    for (relative, contents) in BUNDLED_FILES {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("creating {}: {error}", parent.display()))?;
        }
        std::fs::write(&path, contents)
            .map_err(|error| format!("writing {}: {error}", path.display()))?;
    }
    Ok(dir)
}

fn parse(args: &[String]) -> Result<Options> {
    let mut args = args.iter();
    let subcommand = match args.next().map(String::as_str) {
        Some("install") => Subcommand::Install,
        Some("remove" | "uninstall") => Subcommand::Remove,
        Some("status") => Subcommand::Status,
        _ => return Err(USAGE.to_string()),
    };
    let mut global = false;
    let mut tools = Vec::new();
    let mut workspace: Option<PathBuf> = None;
    let mut overwrite = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--global" => global = true,
            "--overwrite" => overwrite = true,
            "--workspace" => {
                let value = args.next().ok_or_else(|| USAGE.to_string())?;
                workspace = Some(PathBuf::from(value));
            }
            "--tool" => {
                let value = args.next().ok_or_else(|| USAGE.to_string())?;
                let tool = Tool::from_id(value).ok_or_else(|| {
                    let known: Vec<_> = Tool::ALL.into_iter().map(Tool::id).collect();
                    format!("unknown tool '{value}'; use one of: {}", known.join(", "))
                })?;
                tools.push(tool);
            }
            _ => return Err(USAGE.to_string()),
        }
    }
    let scope = match (global, !tools.is_empty(), workspace) {
        (true, false, None) => Scope::Global,
        (false, true, None) => Scope::Tools(tools),
        (false, false, dir) => Scope::Workspace(dir),
        _ => return Err("--global, --tool, and --workspace cannot be combined".into()),
    };
    Ok(Options {
        subcommand,
        scope,
        overwrite,
    })
}

#[cfg(test)]
mod tests;
