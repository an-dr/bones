use std::path::PathBuf;

use super::*;

fn checkout(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bones-develop-source-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("crates/bones-engine-messages")).unwrap();
    std::fs::write(
        dir.join("crates/bones-engine-messages/Cargo.toml"),
        "[package]\nname = \"bones-engine-messages\"\nversion = \"1.2.0\"\n",
    )
    .unwrap();
    dir
}

#[test]
fn the_abi_is_the_messages_version() {
    let root = checkout("abi");
    assert_eq!(Source::at(&root).abi().unwrap(), "1.2.0");
    assert!(Source::at(&root.join("missing")).abi().is_err());
}

#[test]
fn a_checkout_of_an_older_engine_is_refused() {
    let root = checkout("supported");
    let source = Source::at(&root);
    assert!(source.check_supported().is_err(), "no version to read");
    let engine = |version: &str| {
        let manifest = format!("[workspace.package]\nversion = \"{version}\"\n");
        std::fs::write(root.join("Cargo.toml"), manifest).unwrap();
        source.check_supported()
    };
    assert_eq!(engine("7.0.0-pre.1"), Ok(()));
    assert!(engine("6.3.0").is_err());
}

#[test]
fn files_come_from_the_checkout_with_the_compiled_copy_as_fallback() {
    let root = checkout("read");
    let source = Source::at(&root);
    assert_eq!(source.read("AGENTS.md", "compiled"), "compiled");
    std::fs::write(root.join("AGENTS.md"), "from the tag").unwrap();
    assert_eq!(source.read("AGENTS.md", "compiled"), "from the tag");
}

#[test]
fn templates_come_from_the_tools_folder_in_the_checkout() {
    let root = checkout("templates");
    let source = Source::at(&root);
    assert_eq!(source.template("game/lib.rs", "compiled"), "compiled");
    std::fs::create_dir_all(root.join("apps/bones-engine-develop/templates/game")).unwrap();
    std::fs::write(
        root.join("apps/bones-engine-develop/templates/game/lib.rs"),
        "new",
    )
    .unwrap();
    assert_eq!(source.template("game/lib.rs", "compiled"), "new");
}
