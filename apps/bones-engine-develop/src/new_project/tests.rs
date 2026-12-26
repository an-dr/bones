use super::*;

fn request(kind: Kind) -> Request {
    Request {
        name: "pong".to_string(),
        kind,
        dependencies: Dependencies::tagged("v7.0.0", "3.1.0"),
        source: None,
        pin: "v7.0.0".to_string(),
        created: false,
        vendored: None,
        cli: "C:/tools/bones-develop.exe".to_string(),
    }
}

#[test]
fn an_older_tag_is_refused() {
    let args = ["pong", "--tag", "v6.3.0"].map(String::from);
    let error = Request::parse(&args).err().unwrap();
    assert!(error.contains("older than 7.0"), "{error}");
}

#[test]
fn a_failure_removes_the_folder_this_command_created() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path().join("pong");
    // A file where the second one needs a folder.
    let files = vec![("app", String::new()), ("app/Cargo.toml", String::new())];
    assert!(or_remove(&root, write_files(&root, files)).is_err());
    assert!(!root.exists());
}

#[test]
fn an_upgrade_moves_every_pin_a_new_project_has() {
    for kind in [Kind::App, Kind::Game, Kind::Egui, Kind::Web, Kind::Embed] {
        let project = tempfile::tempdir().unwrap();
        let files = files(&request(kind));
        write_files(project.path(), files.clone()).unwrap();
        crate::upgrade::repin_manifests(project.path(), "v7.1.0", "3.2.0").unwrap();
        for (path, before) in files {
            let after = std::fs::read_to_string(project.path().join(path)).unwrap();
            let moved = before
                .replace("tag = \"v7.0.0\"", "tag = \"v7.1.0\"")
                .replace("tag = \"abi-v3.1.0\"", "tag = \"abi-v3.2.0\"");
            assert_eq!(after, moved, "{kind:?} {path}");
        }
    }
}

#[test]
fn every_placeholder_is_filled_in_every_kind() {
    for kind in [Kind::App, Kind::Game, Kind::Egui, Kind::Web, Kind::Embed] {
        for (path, contents) in files(&request(kind)) {
            // `{{` alone is ordinary Rust inside format!; a placeholder is a
            // lowercase word between double braces.
            for placeholder in [
                "{{name}}",
                "{{guest_dep}}",
                "{{test_dep}}",
                "{{kernel_dep}}",
                "{{launcher_dep}}",
                "{{install_env}}",
                "{{members}}",
                "{{default_member}}",
                "{{web_module}}",
            ] {
                assert!(
                    !contents.contains(placeholder),
                    "{kind:?} {path} keeps {placeholder}"
                );
            }
        }
    }
}

#[test]
fn every_kind_has_an_app_and_launcher_in_the_workspace() {
    for kind in [Kind::App, Kind::Game, Kind::Egui, Kind::Web, Kind::Embed] {
        let files = files(&request(kind));
        for path in [
            "app/Cargo.toml",
            "app/src/main.rs",
            "app/src/app.rs",
            "launcher/Cargo.toml",
            "launcher/src/main.rs",
        ] {
            assert!(
                files.iter().any(|(candidate, _)| *candidate == path),
                "{kind:?}: {path}"
            );
        }
        let workspace = &files
            .iter()
            .find(|(path, _)| *path == "Cargo.toml")
            .unwrap()
            .1;
        assert!(workspace.contains("\"app\", \"launcher\""));
    }
}

#[test]
fn native_app_is_the_default_and_has_no_guest_or_wasm_runtime() {
    let files = files(&request(Kind::App));
    assert!(!files
        .iter()
        .any(|(path, _)| path.starts_with("extension/") || path.starts_with("checks/")));
    let manifest = &files
        .iter()
        .find(|(path, _)| *path == "app/Cargo.toml")
        .unwrap()
        .1;
    assert!(!manifest.contains("\"wasm\""));
    let workspace = &files
        .iter()
        .find(|(path, _)| *path == "Cargo.toml")
        .unwrap()
        .1;
    assert!(workspace.contains("members = [\"app\", \"launcher\"]"));
}

#[test]
fn the_web_kind_composes_web_panels() {
    let web = files(&request(Kind::Web));
    let manifest = &web
        .iter()
        .find(|(path, _)| *path == "app/Cargo.toml")
        .unwrap()
        .1;
    let app = &web
        .iter()
        .find(|(path, _)| *path == "app/src/app.rs")
        .unwrap()
        .1;
    assert!(manifest.contains("\"web\""));
    assert!(app.contains(".web()"));
}

#[test]
fn names_must_work_as_crate_and_extension_names() {
    assert!(is_crate_name("pong"));
    assert!(is_crate_name("pong-2_d"));
    assert!(!is_crate_name("Pong"));
    assert!(!is_crate_name("2pong"));
    assert!(!is_crate_name("my pong"));
}

#[test]
fn a_verbatim_windows_path_is_stripped() {
    assert_eq!(
        strip_verbatim(Path::new(r"\\?\C:\code\bones")),
        PathBuf::from(r"C:\code\bones")
    );
}

#[test]
fn the_mcp_config_names_the_cli_that_wrote_it() {
    let files = files(&request(Kind::Game));
    let mcp = &files
        .iter()
        .find(|(path, _)| *path == ".mcp.json")
        .unwrap()
        .1;
    assert!(mcp.contains("C:/tools/bones-develop.exe"), "{mcp}");
}

#[test]
fn agents_md_is_the_plugin_rules_with_their_source() {
    let files = files(&request(Kind::Game));
    let agents = &files
        .iter()
        .find(|(path, _)| *path == "AGENTS.md")
        .unwrap()
        .1;
    assert!(agents.starts_with("<!-- Generated by bones-develop from the bones-user agent plugin"));
    assert!(agents.ends_with(RULES));
}

#[test]
fn the_project_mcp_config_is_the_plugin_server_in_project_form() {
    let mcp: serde_json::Value =
        serde_json::from_str(&project_mcp(PLUGIN_MCP, "C:/x/bones-develop.exe")).unwrap();
    assert!(mcp.get("$schema").is_none());
    assert_eq!(
        mcp["mcpServers"]["bones"]["command"],
        "C:/x/bones-develop.exe"
    );
    assert_eq!(mcp["mcpServers"]["bones"]["args"][0], "mcp");
}

#[test]
fn a_submodule_is_excluded_from_the_project_workspace() {
    let workspace = "[workspace]\nmembers = [\"extension\", \"checks\"]\n";
    assert_eq!(excluding(workspace, None), workspace);
    assert_eq!(
        excluding(workspace, Some(r"vendor\bones")),
        "[workspace]\nmembers = [\"extension\", \"checks\"]\nexclude = [\"vendor/bones\"]\n"
    );
}

/// The whole way a product takes: the default project's own files, built as
/// `bones-develop build` builds them, installing itself.
#[test]
fn a_new_project_builds_and_installs_with_a_small_launcher() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let mut request = request(Kind::App);
    request.dependencies = Dependencies::local(repository);
    let project = tempfile::tempdir().unwrap();
    for (path, contents) in files(&request) {
        let destination = project.path().join(path);
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::write(destination, contents).unwrap();
    }

    let tree = std::process::Command::new(env!("CARGO"))
        .args(["tree", "--package", "pong-launcher", "--edges", "normal"])
        .args(["--prefix", "none", "--format", "{p}"])
        .current_dir(project.path())
        .output()
        .unwrap();
    let packages: Vec<String> = String::from_utf8_lossy(&tree.stdout)
        .lines()
        .filter_map(|line| line.split(' ').next().map(str::to_string))
        .collect();
    assert_eq!(
        packages,
        ["pong-launcher", "bones-engine-lib-deployment", "semver"],
        "{}",
        String::from_utf8_lossy(&tree.stderr)
    );

    let artifacts =
        bones_engine::build::NativeBuild::new(project.path(), "pong-app", "pong-launcher")
            .env("CARGO_TARGET_DIR", project.path().join("target"))
            .run()
            .unwrap();
    let app = |argument: &str| {
        std::process::Command::new(&artifacts.app)
            .arg(argument)
            .env("PONG_INSTALL_DIR", project.path().join("installed"))
            .output()
            .unwrap()
    };
    let version = app("--version");
    assert!(String::from_utf8_lossy(&version.stdout).contains("pong 0.1.0"));
    let result = app("--install");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let exe = |stem: &str| format!("{stem}{}", std::env::consts::EXE_SUFFIX);
    let installed = project.path().join("installed");
    assert!(installed.join(exe("pong")).is_file());
    assert!(installed.join("0.1.0").join(exe("pong-app")).is_file());
}
