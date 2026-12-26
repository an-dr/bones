use super::*;

/// A repository with an engine 7 tag `v7.0.0`, and `old`, whose name says
/// nothing about the engine 6.3 it holds.
fn engine() -> tempfile::TempDir {
    let engine = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| git(engine.path(), args).unwrap();
    run(&["init", "--quiet"]);
    for (tag, version) in [("old", "6.3.0"), ("v7.0.0", "7.0.0")] {
        std::fs::write(
            engine.path().join("Cargo.toml"),
            format!("[workspace.package]\nversion = \"{version}\"\n"),
        )
        .unwrap();
        run(&["add", "--all"]);
        run(&[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "--message",
            tag,
        ]);
        run(&["-c", "tag.gpgsign=false", "tag", tag]);
    }
    engine
}

fn project() -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    ensure_repository(project.path()).unwrap();
    project
}

#[test]
fn a_refused_submodule_leaves_nothing_and_can_be_added_again() {
    let (engine, project) = (engine(), project());
    let url = engine.path().to_str().unwrap();

    for (tag, reason) in [("old", "older than 7.0"), ("missing", "git ")] {
        let error = add(project.path(), "vendor/bones", url, tag).unwrap_err();
        assert!(error.contains(reason), "{error}");
        assert!(!error.contains("could not be removed"), "{error}");
        assert!(!project.path().join("vendor/bones").exists());
        assert!(!project.path().join(".gitmodules").exists());
    }

    let checkout = add(project.path(), "vendor/bones", url, "v7.0.0").unwrap();
    assert!(checkout.join("Cargo.toml").is_file());
}

#[test]
fn a_refused_upgrade_keeps_the_submodule_where_it_was() {
    let (engine, project) = (engine(), project());
    let url = engine.path().to_str().unwrap();
    let checkout = add(project.path(), "bones", url, "v7.0.0").unwrap();
    let before = output(&checkout, &["rev-parse", "HEAD"]).unwrap();

    let error = move_to(&checkout, "old").unwrap_err();
    assert!(error.contains("older than 7.0"), "{error}");
    assert_eq!(output(&checkout, &["rev-parse", "HEAD"]).unwrap(), before);
}
