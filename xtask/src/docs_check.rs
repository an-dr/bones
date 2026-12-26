//! `cargo xtask check-docs <git-log-args>`: warns when commits change what a
//! user of bones sees but leave the user guide alone.
//!
//! - What: lists the files the commits touch; when one is user-facing code
//!   or contract and none is under `docs/user-guide/`, prints a warning that
//!   CI shows as an annotation.
//! - Why a warning and not a failure: a refactor, a fix, or a test changes
//!   those paths without changing what a user does. The hard checks are the
//!   workspace tests: every topic and kernel feature named in the guide
//!   (`docs_coverage`), and the plugin's copy of the guide current.

use std::process::Command;

use crate::process::{read_output, repo_root};
use crate::Result;

#[cfg(test)]
mod tests;

/// Where what a user sees is defined: the kernel and its modules, the
/// message types, the libraries, the developer tool, and the wire format.
const USER_FACING: [&str; 6] = [
    "crates/bones-engine/",
    "crates/bones-engine-messages/src/",
    "crates/bones-engine-lib-ai/src/",
    "crates/bones-engine-lib-deployment/src/",
    "apps/bones-engine-develop/src/",
    "crates/bones-engine-messages/wit/wire-format.json",
];

/// The user guide.
const GUIDE: &str = "docs/user-guide/";

pub fn run(args: &[String]) -> Result {
    if args.is_empty() {
        return Err(
            "usage: cargo xtask check-docs <git-log-args>  (e.g. origin/main..HEAD)".to_string(),
        );
    }
    let mut command = Command::new("git");
    command
        .current_dir(repo_root())
        .args(["log", "--name-only", "--format="])
        .args(args);
    let log =
        read_output(&mut command).ok_or_else(|| format!("git log {} failed", args.join(" ")))?;
    let changed: Vec<&str> = log
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let unexplained = unexplained_changes(&changed);
    if unexplained.is_empty() {
        println!(
            "{} changed file(s) checked; the user guide keeps up.",
            changed.len()
        );
        return Ok(());
    }
    println!(
        "::warning title=User guide not updated::These commits change what users of bones see, \
         but nothing under {GUIDE}. Update the page of each module they touch, or say in the \
         pull request why no page changes: {}",
        unexplained.join(", ")
    );
    Ok(())
}

/// The user-facing files in `changed`, unless `changed` also touches the
/// guide. Tests and READMEs are not user-facing.
pub fn unexplained_changes<'a>(changed: &[&'a str]) -> Vec<&'a str> {
    if changed.iter().any(|path| path.starts_with(GUIDE)) {
        return Vec::new();
    }
    let mut found: Vec<&str> = changed
        .iter()
        .copied()
        .filter(|path| USER_FACING.iter().any(|prefix| path.starts_with(prefix)))
        .filter(|path| !is_test_or_readme(path))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

fn is_test_or_readme(path: &str) -> bool {
    path.ends_with("README.md")
        || path.ends_with("tests.rs")
        || path.contains("/tests/")
        || path.contains("/examples/")
}
