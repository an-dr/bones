//! Holds the version-folder layout to a stored copy (ADR-068): a launcher
//! installed years ago starts what a newer application installs, and the
//! reverse. A change that fails here strands installed applications; add a
//! new layout beside `v1.txt` rather than editing it.
//!
//! In the listing, a program has no extension; on Windows it gains `.exe`.

use std::path::Path;

use bones_engine_lib_deployment::{folders, launcher};

const LAYOUT: &str = include_str!("layouts/v1.txt");

fn on_this_platform(path: &str) -> String {
    let is_program = !path.ends_with(".json");
    if cfg!(windows) && is_program {
        format!("{path}.exe")
    } else {
        path.to_string()
    }
}

fn create_stored_layout(root: &Path) {
    for path in LAYOUT.lines() {
        let path = root.join(on_this_platform(path));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }
}

#[test]
fn the_stored_layout_is_read_newest_first() {
    let root = tempfile::tempdir().unwrap();
    create_stored_layout(root.path());

    let names: Vec<String> = folders::ordered_version_dirs(root.path())
        .iter()
        .map(|dir| dir.file_name().unwrap().to_string_lossy().into_owned())
        .collect();

    assert_eq!(names, ["1.5.0~3f2a9c1b", "1.5.0-rc.1", "1.4.0"]);
}

#[test]
fn the_launcher_starts_the_application_inside_the_newest_folder() {
    let root = tempfile::tempdir().unwrap();
    create_stored_layout(root.path());

    // The stored programs are empty, so starting one fails and names it.
    let error = launcher::run(&on_this_platform("demo-app"), root.path(), &[]).unwrap_err();

    let started = Path::new("1.5.0~3f2a9c1b").join(on_this_platform("demo-app"));
    assert!(error.contains(&*started.to_string_lossy()), "{error}");
}

/// What the `install` feature writes has the shape of the stored layout.
#[cfg(feature = "install")]
#[test]
fn a_new_version_is_written_in_the_stored_layout() {
    use bones_engine_lib_deployment::install::{
        AppIdentity, CompanionPolicy, InstallConfig, Installation, ReleaseSource,
    };
    use std::io::Write;

    let identity = AppIdentity {
        install_dir_name: ".unused",
        install_env_var: "BONES_STORED_LAYOUT_TEST_DIR",
        launcher_stem: "demo",
        app_stem: "demo-app",
    };
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("app");
    std::env::set_var(identity.install_env_var, &root);
    let archive = scratch.path().join("release.zip");
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
    let options: zip::write::FileOptions<'_, ()> = zip::write::FileOptions::default();
    for name in ["demo-app", "demo-launcher"] {
        writer.start_file(on_this_platform(name), options).unwrap();
        writer.write_all(name.as_bytes()).unwrap();
    }
    writer.finish().unwrap();

    Installation::new(InstallConfig::new(
        identity,
        ReleaseSource::Url(String::new()),
        "1.0.0",
    ))
    .install_companion(
        &identity,
        &archive,
        "1.4.0",
        None,
        CompanionPolicy::IfAbsent,
    )
    .unwrap();

    let stored = LAYOUT
        .lines()
        .filter(|path| !path.contains('/') || path.starts_with("1.4.0/"));
    for path in stored {
        assert!(root.join(on_this_platform(path)).is_file(), "{path}");
    }
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 2);
}
