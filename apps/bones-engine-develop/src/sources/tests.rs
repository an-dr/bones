use std::path::Path;
use std::process::Command;

use super::*;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

#[test]
fn tags_cannot_escape_the_source_cache() {
    for tag in ["", "../v1", "v1/../x", "a/b", "a\\b", "-v1"] {
        assert!(check_tag(tag).is_err(), "{tag:?}");
    }
    for tag in ["v3.1.0", "main", "v3.2.0-rc.1"] {
        assert!(check_tag(tag).is_ok(), "{tag:?}");
    }
}

#[test]
fn versions_sort_numerically() {
    let mut tags = vec!["v3.10.0", "v3.9.1", "v3.9.0", "v10.0.0"];
    tags.sort_by_key(|tag| version_key(tag));
    assert_eq!(tags, ["v3.9.0", "v3.9.1", "v3.10.0", "v10.0.0"]);
}

#[test]
fn a_tag_is_cloned_once_and_reused() {
    let repo = tempfile::tempdir().unwrap();
    git(repo.path(), &["init", "--quiet"]);
    std::fs::write(repo.path().join("Cargo.toml"), "[workspace]\n").unwrap();
    git(repo.path(), &["add", "."]);
    git(repo.path(), &["commit", "--quiet", "-m", "start"]);
    git(repo.path(), &["tag", "v0.0.1"]);

    let home = tempfile::tempdir().unwrap();
    let url = repo.path().to_string_lossy().into_owned();
    let checkout = source(home.path(), &url, "v0.0.1").unwrap();
    std::fs::write(checkout.join("marker"), "kept").unwrap();
    assert_eq!(source(home.path(), &url, "v0.0.1").unwrap(), checkout);
    assert!(checkout.join("marker").is_file());
    assert!(source(home.path(), &url, "v9.9.9").is_err());
}
