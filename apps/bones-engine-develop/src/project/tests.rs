use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bones-develop-test-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("extension/src")).unwrap();
    std::fs::create_dir_all(dir.join("app/src")).unwrap();
    std::fs::write(dir.join("Cargo.toml"), "[workspace]\n").unwrap();
    std::fs::write(
        dir.join("app/Cargo.toml"),
        "[package]\nname = \"pong-game-app\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("extension/Cargo.toml"),
        "[package]\nname = \"pong-game\"\n\n[dependencies]\nbones-engine-messages = { version = \"=3.1.0-pre.2\", features = [\"guest\"] }\n",
    )
    .unwrap();
    dir
}

#[test]
fn a_project_is_found_from_a_directory_inside_it() {
    let root = scratch("find");
    let project = Project::find_from(&root.join("extension/src")).unwrap();
    assert_eq!(project.name, "pong-game");
    assert_eq!(project.pinned_abi().as_deref(), Some("=3.1.0-pre.2"));
    assert!(project
        .installed_wasm()
        .ends_with(".bones/extensions/pong_game.wasm"));
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn outside_a_project_says_how_to_make_one() {
    let error = Project::find_from(Path::new("/")).unwrap_err();
    assert!(error.contains("bones-develop new"), "{error}");
}

#[test]
fn engine_version_is_read_from_table_and_string_dependencies() {
    let root = scratch("pinned-engine");
    let project = Project::find_from(&root).unwrap();
    assert_eq!(project.pinned_engine(), None);

    std::fs::write(
        root.join("app/Cargo.toml"),
        "[package]\nname = \"pong-game-app\"\n\n[dependencies]\nbones-engine = \"7.0.0\"\n",
    )
    .unwrap();
    assert_eq!(project.pinned_engine().as_deref(), Some("7.0.0"));

    std::fs::write(
        root.join("app/Cargo.toml"),
        "[package]\nname = \"pong-game-app\"\n\n[dependencies]\nbones-engine = { version = \"=7.0.0-pre.1\", features = [\"deployment\"] }\n",
    )
    .unwrap();
    assert_eq!(project.pinned_engine().as_deref(), Some("=7.0.0-pre.1"));
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn a_project_on_an_older_engine_is_refused() {
    let root = scratch("older-engine");
    let project = Project::find_from(&root).unwrap();
    let app = |dependency: &str| {
        let manifest = format!("[package]\nname = \"pong-game-app\"\n\n{dependency}\n");
        std::fs::write(root.join("app/Cargo.toml"), manifest).unwrap();
        project.check_supported()
    };
    assert_eq!(app("bones-engine = { version = \"=7.0.0-pre.1\" }"), Ok(()));
    assert_eq!(app("bones-engine = \"7.0.0\""), Ok(()));
    assert!(app("bones-engine = \"6.3.0\"").is_err());
    assert!(app("bones-engine = { git = \"x\", tag = \"v6.3.0\" }").is_err());
    assert!(app("bones-kernel = { path = \"../bones/crates/bones-kernel\" }").is_err());
    std::fs::remove_dir_all(root).ok();
}

#[test]
fn a_native_only_project_needs_no_extension_package() {
    let root = scratch("native-only");
    std::fs::remove_dir_all(root.join("extension")).unwrap();
    let project = Project::find_from(&root.join("app/src")).unwrap();
    assert_eq!(project.name, "pong-game");
    assert!(!project.has_guest());
    assert!(project.build().unwrap().is_none());
    std::fs::remove_dir_all(root).ok();
}
