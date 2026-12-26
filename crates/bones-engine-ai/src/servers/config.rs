use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::json_config::JsonConfig;
use super::toml_config::TomlConfig;
use crate::{edit, McpServer, Result, Tool, Transport};

/// One tool's configuration file, in its own format.
pub struct Config {
    path: PathBuf,
    format: Format,
}

// `Format` only says which editor `Config` holds.
enum Format {
    Json(JsonConfig),
    Toml(TomlConfig),
}

impl Config {
    /// Where `tool` keeps its MCP servers, or `None` when it has no file this
    /// crate can edit.
    pub fn path(tool: Tool, home: &Path) -> Option<PathBuf> {
        Some(home.join(match tool {
            Tool::Antigravity => ".gemini/config/mcp_config.json",
            Tool::ClaudeCode => ".claude.json",
            Tool::Codex => ".codex/config.toml",
            Tool::CopilotCli => ".copilot/mcp-config.json",
            // Servers are plugins in its composition; there is no list of them.
            Tool::DeepSeekHarness => return None,
        }))
    }

    pub fn read(path: PathBuf) -> Result<Self> {
        let text = edit::read(&path)?.unwrap_or_default();
        let format = if path
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            Format::Toml(TomlConfig::parse(&path, &text)?)
        } else {
            Format::Json(JsonConfig::parse(&path, &text)?)
        };
        Ok(Self { path, format })
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        match &self.format {
            Format::Json(config) => config.get(name),
            Format::Toml(config) => config.get(name),
        }
    }

    pub fn set(&mut self, name: &str, entry: Option<&Value>) {
        match &mut self.format {
            Format::Json(config) => config.set(name, entry),
            Format::Toml(config) => config.set(name, entry),
        }
    }

    pub fn write(self) -> Result<()> {
        let text = match self.format {
            Format::Json(config) => config.render(),
            Format::Toml(config) => config.render(),
        };
        edit::write(&self.path, &text)
    }
}

/// `server` as `tool` writes it, or `None` when the tool cannot express it.
pub fn entry(tool: Tool, server: &McpServer) -> Option<Value> {
    let mut entry = Map::new();
    let kind = match (&server.transport, tool) {
        (Transport::Stdio { .. }, Tool::CopilotCli) => "local",
        (Transport::Stdio { .. }, _) => "stdio",
        (Transport::StreamableHttp { .. }, _) => "http",
        (Transport::Sse { .. }, Tool::ClaudeCode | Tool::CopilotCli) => "sse",
        (Transport::Sse { .. }, _) => return None,
    };
    // Codex and Antigravity tell the transport from the fields present.
    if matches!(tool, Tool::ClaudeCode | Tool::CopilotCli) {
        entry.insert("type".into(), kind.into());
    }
    match &server.transport {
        Transport::Stdio {
            command,
            args,
            env,
            cwd,
        } => {
            entry.insert("command".into(), command.as_str().into());
            entry.insert("args".into(), json!(args));
            if !env.is_empty() {
                entry.insert("env".into(), json!(env));
            }
            if let Some(cwd) = cwd {
                if !matches!(tool, Tool::Codex | Tool::Antigravity) {
                    return None;
                }
                entry.insert("cwd".into(), cwd.as_str().into());
            }
        }
        Transport::StreamableHttp { url, headers } | Transport::Sse { url, headers } => {
            let (url_key, headers_key) = match tool {
                Tool::Antigravity => ("serverUrl", "headers"),
                Tool::Codex => ("url", "http_headers"),
                _ => ("url", "headers"),
            };
            entry.insert(url_key.into(), url.as_str().into());
            if !headers.is_empty() {
                entry.insert(headers_key.into(), json!(headers));
            }
        }
    }
    if tool == Tool::CopilotCli {
        entry.insert("tools".into(), json!(["*"]));
    }
    Some(entry.into())
}
