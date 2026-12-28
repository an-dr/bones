//! `cargo xtask lint`: the formatting, boundary, document name, and
//! lint gates of `cargo xtask test`, alone.

use std::path::Path;

use crate::boundaries;
use crate::document_names;
use crate::prereq::{self, Check};
use crate::process::{cargo, repo_root, run_step};
use crate::standalone::run_in_standalone_crates;
use crate::Result;

const CLIPPY_OPTIONS: [&str; 5] = ["--all-targets", "--all-features", "--", "-D", "warnings"];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask lint".to_string());
    }
    // Clippy compiles everything, SDL included.
    prereq::require(&Check::ALL)?;
    check(&repo_root())
}

pub fn check(root: &Path) -> Result {
    run_step(
        "Checking formatting",
        &mut cargo(root, &["fmt", "--all", "--", "--check"]),
    )?;
    run_in_standalone_crates(root, "Checking formatting", &["fmt", "--", "--check"])?;
    boundaries::check(root)?;
    document_names::check(root)?;

    run_step(
        "Linting the workspace",
        cargo(root, &["clippy", "--workspace"]).args(CLIPPY_OPTIONS),
    )?;
    run_in_standalone_crates(
        root,
        "Linting",
        &[&["clippy"], &CLIPPY_OPTIONS[..]].concat(),
    )
}
