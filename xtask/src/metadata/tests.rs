use super::*;
use crate::process::repo_root;

/// crates.io refuses an upload without these; `cargo package` only warns.
#[test]
fn every_publishable_crate_says_what_crates_io_requires() {
    let packages = publishable(&repo_root()).unwrap();
    assert!(packages.iter().any(|(dir, _)| dir == "crates/bones-kernel"));
    for (dir, package) in &packages {
        for field in ["description", "license", "repository", "readme"] {
            assert!(
                package[field].is_string(),
                "{dir}/Cargo.toml has no {field}; if the crate is not for crates.io, set \
                 `publish = false`"
            );
        }
    }
}

#[test]
fn the_build_automation_and_the_examples_are_not_publishable() {
    for (dir, _) in publishable(&repo_root()).unwrap() {
        assert!(
            dir != "xtask" && !dir.starts_with("examples/"),
            "{dir} is not for crates.io; set `publish = false`"
        );
    }
}
