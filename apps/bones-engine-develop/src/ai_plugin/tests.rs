use std::collections::BTreeSet;

use super::*;

#[test]
fn bundled_files_list_matches_every_file_in_bones_user() {
    let plugin_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("bones-user");
    let mut on_disk = BTreeSet::new();
    collect_files(&plugin_root, &plugin_root, &mut on_disk);
    let embedded: BTreeSet<String> = BUNDLED_FILES
        .iter()
        .map(|(path, _)| (*path).to_string())
        .collect();
    assert_eq!(
        embedded, on_disk,
        "BUNDLED_FILES in src/ai_plugin.rs must match apps/bones-engine-develop/bones-user/"
    );
}

fn collect_files(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out);
        } else {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(relative);
        }
    }
}

#[test]
fn parse_defaults_to_workspace_and_rejects_conflicting_scopes() {
    assert_eq!(
        parse(&["install".into()]).unwrap(),
        Options {
            subcommand: Subcommand::Install,
            scope: Scope::Workspace(None),
            overwrite: false,
        }
    );
    assert_eq!(
        parse(&["remove".into(), "--global".into(), "--overwrite".into()]).unwrap(),
        Options {
            subcommand: Subcommand::Remove,
            scope: Scope::Global,
            overwrite: true,
        }
    );
    assert!(parse(&[
        "install".into(),
        "--global".into(),
        "--tool".into(),
        "claude".into()
    ])
    .is_err());
    assert!(parse(&["install".into(), "--tool".into(), "unknown".into()]).is_err());
}

#[test]
fn workspace_install_status_and_remove_round_trip() {
    let workspace = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();

    let installed = execute(
        &Options {
            subcommand: Subcommand::Install,
            scope: Scope::Workspace(None),
            overwrite: false,
        },
        workspace.path(),
        Some(home.path()),
    )
    .unwrap();
    assert!(installed.contains("bones"), "{installed}");
    assert!(workspace.path().join(".ai/skills/bones/SKILL.md").is_file());
    let agents = std::fs::read_to_string(workspace.path().join("AGENTS.md")).unwrap();
    assert!(agents.contains(".ai/skills/bones/SKILL.md"), "{agents}");

    let status = execute(
        &Options {
            subcommand: Subcommand::Status,
            scope: Scope::Workspace(None),
            overwrite: false,
        },
        workspace.path(),
        Some(home.path()),
    )
    .unwrap();
    assert!(status.contains("Current"), "{status}");

    let removed = execute(
        &Options {
            subcommand: Subcommand::Remove,
            scope: Scope::Workspace(None),
            overwrite: false,
        },
        workspace.path(),
        Some(home.path()),
    )
    .unwrap();
    assert!(removed.contains("bones"), "{removed}");
    assert!(!workspace.path().join(".ai/skills/bones").exists());
}

#[test]
fn tool_install_and_remove_in_isolated_home() {
    let workspace = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();

    execute(
        &Options {
            subcommand: Subcommand::Install,
            scope: Scope::Tools(vec![Tool::ClaudeCode]),
            overwrite: false,
        },
        workspace.path(),
        Some(home.path()),
    )
    .unwrap();
    assert!(home.path().join(".claude/skills/bones/SKILL.md").is_file());

    execute(
        &Options {
            subcommand: Subcommand::Remove,
            scope: Scope::Tools(vec![Tool::ClaudeCode]),
            overwrite: false,
        },
        workspace.path(),
        Some(home.path()),
    )
    .unwrap();
    assert!(!home.path().join(".claude/skills/bones").exists());
}
