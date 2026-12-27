use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::config::Config;
use super::*;
use crate::{Action, Plugin, State, Tool};

struct Fixture {
    root: tempfile::TempDir,
}

const EDITABLE: [Tool; 4] = [
    Tool::Antigravity,
    Tool::ClaudeCode,
    Tool::Codex,
    Tool::CopilotCli,
];

impl Fixture {
    fn new(servers: Value) -> Self {
        let root = tempfile::tempdir().unwrap();
        let fixture = Self { root };
        std::fs::create_dir(fixture.path("plugin")).unwrap();
        std::fs::write(fixture.path("plugin/plugin.json"), r#"{"name": "demo"}"#).unwrap();
        fixture.declare(servers);
        fixture
    }

    fn path(&self, path: &str) -> PathBuf {
        self.root.path().join(path)
    }

    fn declare(&self, servers: Value) {
        let text = json!({ "mcpServers": servers }).to_string();
        std::fs::write(self.path("plugin/mcp.json"), text).unwrap();
    }

    fn plugin(&self) -> Plugin {
        Plugin::read(&self.path("plugin")).unwrap()
    }

    fn config(&self, tool: Tool) -> PathBuf {
        Config::path(&crate::NativeHost, tool, self.root.path()).unwrap()
    }

    fn write(&self, tool: Tool, text: &str) {
        let path = self.config(tool);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn text(&self, tool: Tool) -> String {
        std::fs::read_to_string(self.config(tool)).unwrap()
    }

    fn register(&self, tool: Tool) -> Action {
        register_servers(&self.plugin(), tool, self.root.path(), false).unwrap()[0].action
    }

    fn unregister(&self, tool: Tool) -> Action {
        unregister_servers(&self.plugin(), tool, self.root.path(), false).unwrap()[0].action
    }

    fn state(&self, tool: Tool) -> State {
        inspect_servers(&self.plugin(), tool, self.root.path()).unwrap()[0]
            .state
            .clone()
    }
}

fn stdio(argument: &str) -> Value {
    json!({ "demo": { "type": "stdio", "command": "demo", "args": [argument], "env": { "A": "b" } } })
}

#[test]
fn a_server_is_registered_updated_and_removed_in_every_format() {
    for tool in EDITABLE {
        let fixture = Fixture::new(stdio("one"));
        assert_eq!(fixture.state(tool), State::Missing, "{tool:?}");
        assert_eq!(fixture.register(tool), Action::Installed, "{tool:?}");
        assert_eq!(fixture.state(tool), State::Current, "{tool:?}");
        assert_eq!(fixture.register(tool), Action::Unchanged, "{tool:?}");

        fixture.declare(stdio("two"));
        assert_eq!(fixture.state(tool), State::Outdated, "{tool:?}");
        assert_eq!(fixture.register(tool), Action::Updated, "{tool:?}");
        assert!(fixture.text(tool).contains("two"), "{tool:?}");

        assert_eq!(fixture.unregister(tool), Action::Removed, "{tool:?}");
        assert!(!fixture.text(tool).contains("demo"), "{tool:?}");
        assert_eq!(fixture.state(tool), State::Missing, "{tool:?}");
    }
}

#[test]
fn each_tool_gets_the_entry_it_documents() {
    let fixture = Fixture::new(json!({
        "demo": { "type": "stdio", "command": "demo" },
        "remote": { "type": "streamable-http", "url": "https://example.com/mcp", "headers": { "K": "v" } },
    }));
    for tool in EDITABLE {
        register_servers(&fixture.plugin(), tool, fixture.root.path(), false).unwrap();
    }
    let json = |tool| -> Value { serde_json::from_str(&fixture.text(tool)).unwrap() };
    assert_eq!(
        json(Tool::ClaudeCode),
        json!({ "mcpServers": {
            "demo": { "type": "stdio", "command": "demo", "args": [] },
            "remote": { "type": "http", "url": "https://example.com/mcp", "headers": { "K": "v" } },
        }})
    );
    assert_eq!(
        json(Tool::CopilotCli),
        json!({ "mcpServers": {
            "demo": { "type": "local", "command": "demo", "args": [], "tools": ["*"] },
            "remote": { "type": "http", "url": "https://example.com/mcp", "headers": { "K": "v" }, "tools": ["*"] },
        }})
    );
    assert_eq!(
        json(Tool::Antigravity),
        json!({ "mcpServers": {
            "demo": { "command": "demo", "args": [] },
            "remote": { "serverUrl": "https://example.com/mcp", "headers": { "K": "v" } },
        }})
    );
    let codex = fixture.text(Tool::Codex);
    assert!(codex.contains("[mcp_servers.demo]"), "{codex}");
    assert!(codex.contains("http_headers = { K = \"v\" }"), "{codex}");
}

#[test]
fn the_rest_of_the_file_keeps_its_text() {
    let fixture = Fixture::new(stdio("one"));
    // Key order, a number no float holds, and spacing.
    let before = "{\n  \"z\": 12345678901234567890123,\n  \"a\": {\"y\":1,   \"b\": [ ]},\n  \"mcpServers\": {\n    \"mine\": {\"command\":  \"x\"}\n  }\n}\n";
    fixture.write(Tool::ClaudeCode, before);
    fixture.register(Tool::ClaudeCode);
    assert!(fixture.text(Tool::ClaudeCode).contains("\"demo\""));
    fixture.unregister(Tool::ClaudeCode);
    assert_eq!(fixture.text(Tool::ClaudeCode), before);

    let before = "# mine\nmodel = \"x\" # why\n\n[mcp_servers.mine]\ncommand = \"x\"\n";
    fixture.write(Tool::Codex, before);
    fixture.register(Tool::Codex);
    assert!(fixture.text(Tool::Codex).contains("[mcp_servers.demo]"));
    fixture.unregister(Tool::Codex);
    assert_eq!(fixture.text(Tool::Codex), before);
}

#[test]
fn the_users_own_and_edited_entries_are_kept() {
    for tool in EDITABLE {
        let fixture = Fixture::new(stdio("one"));
        fixture.register(tool);
        let edited = fixture.text(tool).replace("one", "mine");
        fixture.write(tool, &edited);
        fixture.declare(stdio("two"));
        assert_eq!(fixture.state(tool), State::Edited, "{tool:?}");
        assert_eq!(fixture.register(tool), Action::KeptEdited, "{tool:?}");
        assert_eq!(fixture.unregister(tool), Action::KeptEdited, "{tool:?}");

        // Without the ledger nothing proves it was ours.
        let home = fixture.root.path();
        let folder = tool.skills_path_with(&crate::NativeHost, home);
        std::fs::remove_file(folder.parent().unwrap().join(".bones-ai-servers.json")).unwrap();
        assert_eq!(fixture.register(tool), Action::KeptForeign, "{tool:?}");
        assert_eq!(fixture.unregister(tool), Action::KeptForeign, "{tool:?}");
        assert_eq!(fixture.text(tool), edited, "{tool:?}");
    }
}

#[test]
fn a_withdrawn_server_is_removed() {
    let fixture = Fixture::new(stdio("one"));
    fixture.register(Tool::Codex);
    fixture.declare(json!({}));
    assert_eq!(fixture.state(Tool::Codex), State::Withdrawn);
    assert_eq!(fixture.register(Tool::Codex), Action::Removed);
}

#[test]
fn what_a_tool_cannot_use_is_reported_and_not_written() {
    let fixture = Fixture::new(json!({ "demo": { "type": "sse", "url": "https://example.com" } }));
    for tool in [Tool::Codex, Tool::Antigravity, Tool::DeepSeekHarness] {
        assert_eq!(fixture.state(tool), State::Unsupported, "{tool:?}");
        assert_eq!(fixture.register(tool), Action::Unsupported, "{tool:?}");
    }
    assert!(!fixture.config(Tool::Codex).exists());
}

#[test]
fn a_file_that_cannot_be_read_is_not_replaced() {
    let fixture = Fixture::new(stdio("one"));
    for (tool, text) in [
        (Tool::ClaudeCode, "{ // comment\n}"),
        (Tool::ClaudeCode, "{\"mcpServers\": []}"),
        (Tool::Codex, "= broken"),
        (Tool::Codex, "mcp_servers = 1"),
    ] {
        fixture.write(tool, text);
        assert!(register_servers(&fixture.plugin(), tool, fixture.root.path(), false).is_err());
        assert_eq!(fixture.text(tool), text);
    }
}

#[test]
fn a_plugins_own_program_is_registered_by_its_full_path() {
    let fixture = Fixture::new(json!({ "demo": { "type": "stdio", "command": "./bin/demo" } }));
    fixture.register(Tool::Antigravity);
    let config: Value = serde_json::from_str(&fixture.text(Tool::Antigravity)).unwrap();
    let command = config["mcpServers"]["demo"]["command"].as_str().unwrap();
    assert!(Path::new(command).is_absolute(), "{command}");
    assert!(command.ends_with("demo"), "{command}");
}

#[cfg(unix)]
#[test]
fn a_private_linked_file_stays_private_and_linked() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new(stdio("one"));
    let real = fixture.path("dotfiles.json");
    std::fs::write(&real, "{}").unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
    let path = fixture.config(Tool::ClaudeCode);
    std::os::unix::fs::symlink(&real, &path).unwrap();
    fixture.register(Tool::ClaudeCode);
    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    let mode = std::fs::metadata(&real).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(std::fs::read_to_string(&real).unwrap().contains("demo"));
}
