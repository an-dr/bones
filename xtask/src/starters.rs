//! `cargo xtask starters`: creates a project with an extension of each
//! starter, as a user does, and runs the checks it comes with.

use std::path::Path;

use crate::prereq::{self, Check};
use crate::process::{cargo, repo_root, run_step};
use crate::Result;

/// A project's name, which has a hyphen because its `.wasm` file does not,
/// and its kind. One kind for each starter extension.
const PROJECTS: [(&str, &str); 2] = [("starter-panel", "app"), ("starter-listener", "web")];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask starters".to_string());
    }
    prereq::require(&Check::ALL)?;
    check(&repo_root())
}

pub fn check(root: &Path) -> Result {
    let folder = root.join("target/starters");
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("creating {}: {error}", folder.display()))?;
    for (name, kind) in PROJECTS {
        let project = folder.join(name);
        if project.exists() {
            std::fs::remove_dir_all(&project)
                .map_err(|error| format!("removing {}: {error}", project.display()))?;
        }
        run_step(
            &format!("Creating the starter project '{name}'"),
            cargo(root, &["run", "-q", "-p", "bones-engine-develop", "--"])
                .args(["new", name, "--kind", kind, "--extension", "--bones-path"])
                .arg(root)
                .current_dir(&folder),
        )?;
        // Shared, so the engine is compiled once for both.
        run_step(
            &format!("Running the checks of '{name}'"),
            cargo(&project, &["test", "-p", &format!("{name}-checks")])
                .env("CARGO_TARGET_DIR", folder.join("target")),
        )?;
    }
    Ok(())
}
