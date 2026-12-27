//! The `bones-ai` command as another program runs it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

fn run(arguments: &[&str], input: &str) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bones-ai"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that takes no input may have ended already.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    let answer = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    (output.status.code().unwrap(), answer)
}

fn plugin() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/bones-engine-develop/bones-user");
    path.to_str().unwrap().to_string()
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn the_bones_plugin_goes_into_a_tool_and_out_again() {
    let home = tempfile::tempdir().unwrap();
    let plugin = plugin();
    let options = [
        "--plugin",
        &plugin,
        "--home",
        text(home.path()),
        "--target",
        "codex",
    ];
    let with = |command| [&[command], &options[..]].concat();

    let (code, answer) = run(&with("install"), "");
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["changed"][0]["skills"][0]["action"], "installed");
    assert_eq!(answer["changed"][0]["servers"][0]["action"], "installed");
    assert!(home.path().join(".codex/skills/bones/SKILL.md").exists());

    let (_, answer) = run(&with("inspect"), "");
    assert_eq!(answer["installed"][0]["skills"][0]["state"], "current");
    let (code, _) = run(&with("uninstall"), "");
    assert_eq!(code, 0);
    assert!(!home.path().join(".codex/skills/bones").exists());
}

#[test]
fn a_section_is_set_from_standard_input_and_removed() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("AGENTS.md");
    let options = ["--file", text(&file), "--id", "demo"];
    let set = [&["section", "set", "--temporary"], &options[..]].concat();
    assert_eq!(
        run(&set, "## Demo\n"),
        (0, json!({ "section": "installed" }))
    );
    let written = std::fs::read_to_string(&file).unwrap();
    assert!(written.contains("This section is temporary."), "{written}");
    let remove = [&["section", "remove"], &options[..]].concat();
    assert_eq!(run(&remove, ""), (0, json!({ "section": "removed" })));
    assert!(!file.exists());
    assert_eq!(run(&set, "  ").0, 1);
}

#[test]
fn failures_and_wrong_usage_are_told_apart() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing");
    let (code, answer) = run(&["inspect", "--plugin", text(&missing)], "");
    assert_eq!(code, 1);
    assert!(answer["error"].as_str().unwrap().contains("plugin.json"));
    for wrong in [
        &["fly"][..],
        &["install", "--target", "codex"],
        &["install", "--plugin", "x"],
        &["check", "--link"],
        &["check", "--workspace"],
        &["inspect", "--target", "emacs"],
        &["section", "set", "--id", "x"],
    ] {
        assert_eq!(run(wrong, ""), (2, Value::Null), "{wrong:?}");
    }
}
