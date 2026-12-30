use super::*;

fn request(kind: Kind) -> Request {
    Request {
        name: "pong".to_string(),
        kind,
        extension: false,
        dependencies: Dependencies::crates_io("7.0.0-pre.1", "3.1.0-pre.2", "1.0.0-pre.1"),
        pin: "bones-engine 7.0.0-pre.1".to_string(),
        cli: "C:/tools/bones-develop.exe".to_string(),
    }
}

fn with_extension(kind: Kind) -> Request {
    Request {
        extension: true,
        ..request(kind)
    }
}

const KINDS: [Kind; 4] = [Kind::App, Kind::Game, Kind::Egui, Kind::Web];

/// Every project `new` can write.
fn every_request() -> impl Iterator<Item = Request> {
    KINDS
        .into_iter()
        .flat_map(|kind| [request(kind), with_extension(kind)])
}

fn file<'a>(files: &'a [(&'static str, String)], path: &str) -> &'a str {
    let found = files.iter().find(|(candidate, _)| *candidate == path);
    &found.unwrap_or_else(|| panic!("no {path}")).1
}

#[test]
fn parse_defaults_to_crates_io_pins_offline() {
    let parsed = Request::parse(&["pong".to_string()]).unwrap();
    assert_eq!(parsed.name, "pong");
    assert_eq!(parsed.kind, Kind::App);
    assert!(!parsed.extension);
    assert!(parsed.dependencies.kernel.contains("version = \""));
    assert!(!parsed.dependencies.kernel.contains("git = "));
}

#[test]
fn parse_takes_the_options_in_any_order() {
    for args in [
        ["pong", "--extension", "--kind", "game"],
        ["pong", "--kind", "game", "--extension"],
    ] {
        let parsed = Request::parse(&args.map(String::from)).unwrap();
        assert_eq!(parsed.kind, Kind::Game);
        assert!(parsed.extension);
    }
}

#[test]
fn a_name_of_the_engine_is_refused_only_with_an_extension() {
    assert!(Request::parse(&["web".into()]).is_ok());
    assert!(Request::parse(&["web".into(), "--extension".into()]).is_err());
}

#[test]
fn parse_rejects_removed_flags() {
    assert!(Request::parse(&["pong".into(), "--kind".into(), "embed".into()]).is_err());
    assert!(Request::parse(&["pong".into(), "--submodule".into()]).is_err());
    assert!(Request::parse(&["pong".into(), "--tag".into(), "v7.0.0".into()]).is_err());
}

#[test]
fn a_failure_removes_the_folder_this_command_created() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path().join("pong");
    let files = vec![("app", String::new()), ("app/Cargo.toml", String::new())];
    assert!(or_remove(&root, write_files(&root, files)).is_err());
    assert!(!root.exists());
}

#[test]
fn every_placeholder_is_filled_in_every_kind() {
    for request in every_request() {
        for (path, contents) in files(&request) {
            // Rust's own `{{` is always followed by something else.
            assert!(
                !contents.contains("{{name}}") && !has_placeholder(&contents),
                "{:?} {path} keeps a placeholder",
                request.kind
            );
        }
    }
}

/// Whether `text` holds a template's `{{word}}`.
fn has_placeholder(text: &str) -> bool {
    text.split("{{").skip(1).any(|rest| {
        rest.split_once("}}").is_some_and(|(word, _)| {
            !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        })
    })
}

#[test]
fn every_kind_has_an_app_and_launcher_in_the_workspace() {
    for request in every_request() {
        let files = files(&request);
        for path in [
            "app/Cargo.toml",
            "app/src/main.rs",
            "app/src/app.rs",
            "launcher/Cargo.toml",
            "launcher/src/main.rs",
        ] {
            file(&files, path);
        }
        assert!(file(&files, "Cargo.toml").contains("\"app\", \"launcher\""));
    }
}

#[test]
fn no_kind_has_a_guest_or_a_wasm_runtime_by_itself() {
    for kind in KINDS {
        let files = files(&request(kind));
        assert!(!files
            .iter()
            .any(|(path, _)| path.starts_with("extension/") || path.starts_with("checks/")));
        assert!(!file(&files, "app/Cargo.toml").contains("\"wasm\""));
        assert!(!file(&files, "app/src/app.rs").contains("extensions_dir"));
        assert!(file(&files, "Cargo.toml").contains("members = [\"app\", \"launcher\"]"));
    }
}

#[test]
fn an_extension_comes_with_its_checks_and_a_host_in_every_kind() {
    for kind in KINDS {
        let files = files(&with_extension(kind));
        file(&files, "extension/src/lib.rs");
        file(&files, "checks/tests/extension.rs");
        assert!(file(&files, "app/Cargo.toml").contains("\"wasm\""));
        let app = file(&files, "app/src/app.rs");
        assert!(app.contains("extensions_dir"));
        assert!(app.contains(".extension_controller(\"devtools\")"));
        // The application and the checks give the extension the same grants.
        let grants = format!("Permissions::none(){}", kind.extension_grants());
        assert!(app.contains(&grants));
        assert!(file(&files, "checks/tests/extension.rs").contains(&grants));
    }
}

#[test]
fn a_kind_composes_what_it_shows_with_and_without_an_extension() {
    for (kind, source, declared, feature) in [
        (Kind::Game, "app/src/game.rs", "mod game;", "\"game\""),
        (Kind::Egui, "app/src/screen.rs", "mod screen;", ""),
        (Kind::Web, "app/src/page.rs", "mod page;", "\"web\""),
    ] {
        for request in [request(kind), with_extension(kind)] {
            let files = files(&request);
            file(&files, source);
            assert!(file(&files, "app/src/main.rs").contains(declared));
            assert!(file(&files, "app/src/app.rs").contains(".module("));
            assert!(file(&files, "app/Cargo.toml").contains(feature));
        }
    }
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
