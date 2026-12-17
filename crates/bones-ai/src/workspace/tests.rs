use super::*;
use crate::Action;

fn plugin(root: &Path) -> Plugin {
    for name in ["one", "two"] {
        let skill = root.join("plugin/skills").join(name);
        std::fs::create_dir_all(&skill).unwrap();
        let text = format!("---\nname: {name}\ndescription: Use {name}.\n---\n");
        std::fs::write(skill.join("SKILL.md"), text).unwrap();
    }
    std::fs::write(root.join("plugin/instructions.md"), "Use one first.\n").unwrap();
    let manifest = r#"{"name": "demo.kit"}"#;
    std::fs::write(root.join("plugin/plugin.json"), manifest).unwrap();
    Plugin::read(&root.join("plugin")).unwrap()
}

#[test]
fn skills_are_listed_while_installed_and_leave_no_trace_after() {
    let home = tempfile::tempdir().unwrap();
    let plugin = plugin(home.path());
    let root = home.path().join("workspace");
    std::fs::create_dir_all(root.join(".ai/skills/two")).unwrap();
    std::fs::write(root.join("AGENTS.md"), "# Mine\n").unwrap();

    let changes = install_in_workspace(&plugin, &root, false).unwrap();
    assert_eq!(changes[1].action, Action::KeptForeign);
    let agents = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert!(agents.contains("## Skills from demo.kit\n\nUse one first.\n\nRead a skill"));
    assert!(agents.contains("- [one](.ai/skills/one/SKILL.md): Use one."));
    assert!(
        !agents.contains("[two]"),
        "the user's own is not ours to list"
    );

    std::fs::remove_dir(root.join(".ai/skills/two")).unwrap();
    install_in_workspace(&plugin, &root, false).unwrap();
    uninstall_from_workspace(&plugin, &root, false).unwrap();
    let agents = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert_eq!(agents, "# Mine\n");
    assert!(!root.join(".ai").exists());
}

#[cfg(unix)]
#[test]
fn an_agents_file_linked_from_outside_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let plugin = plugin(home.path());
    let root = home.path().join("workspace");
    std::fs::create_dir(&root).unwrap();
    let outside = home.path().join("outside.md");
    std::fs::write(&outside, "mine").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("AGENTS.md")).unwrap();
    assert!(install_in_workspace(&plugin, &root, false).is_err());
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "mine");
    assert!(!root.join(".ai").exists());
}
