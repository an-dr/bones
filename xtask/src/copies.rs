//! `cargo xtask copies`: refreshes the files `bones-develop` ships that
//! belong to the `bones-user` agent plugin.
//!
//! The plugin and the published crate each need the file inside their own
//! folder, so one copy cannot be avoided. The plugin holds the original;
//! the workspace tests fail while a copy differs.

use std::path::Path;

use crate::files::copy_file;
use crate::process::repo_root;
use crate::Result;

/// Each original and its copy, relative to the repository root.
const COPIES: [(&str, &str); 2] = [
    (
        "agent-plugins/bones-user/skills/bones/references/rules.md",
        "apps/bones-develop/templates/plugin/rules.md",
    ),
    (
        "agent-plugins/bones-user/mcp.json",
        "apps/bones-develop/templates/plugin/mcp.json",
    ),
];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask copies".to_string());
    }
    let root = repo_root();
    let stale = stale(&root)?;
    for (original, copy) in &stale {
        copy_file(&root.join(original), &root.join(copy))?;
        println!("Written {copy}.");
    }
    println!("{} file(s) copied.", stale.len());
    Ok(())
}

/// The copies that are missing or differ from their original.
fn stale(root: &Path) -> Result<Vec<(&'static str, &'static str)>> {
    let mut stale = Vec::new();
    for (original, copy) in COPIES {
        let text = read(&root.join(original))
            .map_err(|error| format!("could not read {original}: {error}"))?;
        if read(&root.join(copy)).ok() != Some(text) {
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
