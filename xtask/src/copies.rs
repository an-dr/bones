//! `cargo xtask copies`: refreshes the files that must exist twice, because
//! a published crate holds only its own folder.
//!
//! - `bones-develop` ships two files of the `bones-user` agent plugin.
//! - `bones-engine-module-wasm` compiles its host bindings from a copy of
//!   `wit/extension.wit`.
//! - Every crate for crates.io ships the licence text. Cargo can take it from
//!   the root through `license-file`, but then warns on every build that
//!   `license` is set as well.
//!
//! The first of each pair is the original; the workspace tests fail while a
//! copy differs.

use std::path::Path;

use crate::files::{copy_file, create_dir};
use crate::metadata::publishable;
use crate::process::repo_root;
use crate::Result;

/// Files copied into publishable crates, relative to the repository root.
const CHECKED_COPIES: [(&str, &str); 3] = [
    (
        "agent-plugins/bones-user/skills/bones/references/rules.md",
        "apps/bones-engine-develop/templates/plugin/rules.md",
    ),
    (
        "agent-plugins/bones-user/mcp.json",
        "apps/bones-engine-develop/templates/plugin/mcp.json",
    ),
    (
        "crates/bones-engine-messages/wit/extension.wit",
        "crates/bones-engine/bones-engine-module-wasm/wit/extension.wit",
    ),
];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask copies".to_string());
    }
    let root = repo_root();
    let stale = stale(&root)?;
    for (original, copy) in &stale {
        let target = root.join(copy);
        if let Some(parent) = target.parent() {
            create_dir(parent)?;
        }
        copy_file(&root.join(original), &target)?;
        println!("Written {copy}.");
    }
    println!("{} file(s) copied.", stale.len());
    Ok(())
}

/// Every original and its copy, relative to the repository root.
fn copies(root: &Path) -> Result<Vec<(String, String)>> {
    let checked = CHECKED_COPIES.map(|(original, copy)| (original.to_string(), copy.to_string()));
    let licences = publishable(root)?
        .into_iter()
        .map(|(dir, _)| ("LICENSE".to_string(), format!("{dir}/LICENSE")));
    Ok(checked.into_iter().chain(licences).collect())
}

/// The copies that are missing or differ from their original.
fn stale(root: &Path) -> Result<Vec<(String, String)>> {
    let mut stale = Vec::new();
    for (original, copy) in copies(root)? {
        let text = read(&root.join(&original))
            .map_err(|error| format!("could not read {original}: {error}"))?;
        if read(&root.join(&copy)).ok() != Some(text) {
            stale.push((original, copy));
        }
    }
    Ok(stale)
}

/// The text without carriage returns: a Windows checkout may hold CRLF.
fn read(path: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(path).map(|text| text.replace("\r\n", "\n"))
}

#[cfg(test)]
mod tests;
