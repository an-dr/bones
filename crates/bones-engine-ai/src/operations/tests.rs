use std::path::Path;

use serde_json::{json, Value};

use super::*;

/// A plugin with a skill and a server, a home where only Claude Code and
/// Codex were used, and a workspace.
fn setup(root: &Path) -> Setup {
    let skill = root.join("plugin/skills/one");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: one\ndescription: Use it.\n---\n",
    )
    .unwrap();
    let manifest = r#"{"name": "demo", "version": "1.0.0", "description": "A demo"}"#;
    std::fs::write(root.join("plugin/plugin.json"), manifest).unwrap();
    let servers = r#"{"mcpServers": {"tool": {"type": "stdio", "command": "tool"}}}"#;
    std::fs::write(root.join("plugin/mcp.json"), servers).unwrap();
    for folder in ["home/.claude", "home/.codex", "workspace"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    Setup::new()
        .plugin(root.join("plugin"))
        .home(root.join("home"))
        .workspace(root.join("workspace"))
}

fn ask(setup: &Setup, request: Value) -> Value {
    serde_json::from_str(&setup.perform_json(&request.to_string()).to_json()).unwrap()
}

#[test]
fn the_choices_are_described() {
    let root = tempfile::tempdir().unwrap();
    let answer = ask(&setup(root.path()), json!({ "action": "describe" }));
    let description = &answer["description"];
    assert_eq!(
        description["plugins"],
        json!([{ "name": "demo", "version": "1.0.0", "description": "A demo", "skills": ["one"], "servers": ["tool"] }])
    );
    assert_eq!(
        description["tools"][1],
        json!({ "id": "claude", "name": "Claude Code", "present": true })
    );
    assert_eq!(description["tools"][3]["present"], false);
}

#[test]
fn a_plugin_goes_in_and_out_of_tools_and_the_workspace() {
    let root = tempfile::tempdir().unwrap();
    let setup = setup(root.path());
    let targets = json!(["claude", "workspace"]);
    let install = json!({ "action": "install", "plugins": ["demo"], "targets": targets });
    assert_eq!(
        ask(&setup, install)["changed"],
        json!([
            { "plugin": "demo", "target": "claude", "skills": [{ "name": "one", "action": "installed" }], "servers": [{ "name": "tool", "action": "installed" }] },
            { "plugin": "demo", "target": "workspace", "skills": [{ "name": "one", "action": "installed" }], "servers": [] },
        ])
    );
    // Left out, the targets are the present tools and the workspace.
    let installed = ask(&setup, json!({ "action": "inspect" }));
    let states: Vec<_> = installed["installed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|outcome| {
            (
                outcome["target"].clone(),
                outcome["skills"][0]["state"].clone(),
            )
        })
        .collect();
    assert_eq!(
        states,
        [
            (json!("claude"), json!("current")),
            (json!("codex"), json!("missing")),
            (json!("workspace"), json!("current"))
        ]
    );
    let uninstall = json!({ "action": "uninstall", "plugins": ["demo"], "targets": targets });
    assert_eq!(
        ask(&setup, uninstall)["changed"][0]["servers"][0]["action"],
        "removed"
    );
    assert!(!root.path().join("workspace/AGENTS.md").exists());
}

#[test]
fn instructions_are_in_the_tools_own_file_while_a_skill_of_ours_is() {
    let root = tempfile::tempdir().unwrap();
    let setup = setup(root.path());
    let source = root.path().join("plugin/instructions.md");
    let long = format!("Use one.\n\n{}", "A long rule. ".repeat(500));
    std::fs::write(&source, &long).unwrap();
    let claude = root.path().join("home/.claude/CLAUDE.md");
    std::fs::write(&claude, "# Mine\n").unwrap();
    let read = || std::fs::read_to_string(&claude).unwrap();
    let request = |action| json!({ "action": action, "plugins": ["demo"], "targets": ["claude"] });

    ask(&setup, request("install"));
    assert!(read().starts_with("# Mine\n") && read().contains(long.trim()));
    std::fs::write(&source, "Use one first.").unwrap();
    ask(&setup, request("install"));
    assert!(read().contains("Use one first.") && !read().contains("A long rule."));
    ask(&setup, request("uninstall"));
    assert_eq!(read(), "# Mine\n");

    // The user's own skill of that name is not the one the text speaks of.
    std::fs::create_dir_all(root.path().join("home/.claude/skills/one")).unwrap();
    ask(&setup, request("install"));
    assert_eq!(read(), "# Mine\n");
}

#[test]
fn one_target_that_fails_does_not_stop_the_next() {
    let root = tempfile::tempdir().unwrap();
    let setup = setup(root.path());
    std::fs::write(root.path().join("home/.claude.json"), "broken").unwrap();
    let request =
        json!({ "action": "install", "plugins": ["demo"], "targets": ["claude", "codex"] });
    let response = setup.perform_json(&request.to_string());
    assert!(!response.is_success());
    let answer: Value = serde_json::from_str(&response.to_json()).unwrap();
    let error = answer["changed"][0]["error"].as_str().unwrap();
    assert!(error.contains(".claude.json"), "{error}");
    assert_eq!(answer["changed"][0]["skills"][0]["action"], "installed");
    assert_eq!(answer["changed"][1]["servers"][0]["action"], "installed");
}

#[test]
fn a_request_cannot_reach_past_what_the_application_offers() {
    let root = tempfile::tempdir().unwrap();
    let setup = setup(root.path());
    for (request, problem) in [
        (
            json!({ "action": "install", "plugins": ["../other"], "targets": ["claude"] }),
            "is no plugin offered here; there is: demo",
        ),
        (
            json!({ "action": "install", "plugins": ["demo"], "targets": ["/etc"] }),
            "unknown target '/etc'",
        ),
        (
            json!({ "action": "check", "workspace": "/elsewhere" }),
            "unknown field",
        ),
        (json!({ "action": "format" }), "unknown variant"),
    ] {
        let answer = ask(&setup, request);
        let error = answer["error"].as_str().unwrap();
        assert!(error.contains(problem), "{error}");
    }
}
