//! `cargo xtask copies`: refreshes the files that must exist twice, because
//! a published crate holds only its own folder, and the contract's version
//! where a file outside Cargo repeats it.
//!
//! - The WIT package `bones:extension` carries the version of
//!   `bones-engine-messages` (ADR-085), and a JavaScript import names it.
//! - `bones-engine`'s `wasm` module compiles its host bindings from a copy of
//!   `wit/extension.wit`.
//! - Every crate for crates.io ships the licence text. Cargo can take it from
//!   the root through `license-file`, but then warns on every build that
//!   `license` is set as well.
//!
//! The first of each pair is the original; the workspace tests fail while a
//! copy differs.

use std::path::Path;

use crate::files::{copy_file, create_dir};
use crate::metadata::{package_version, publishable};
use crate::process::repo_root;
use crate::Result;

/// Files copied into publishable crates, relative to the repository root.
const CHECKED_COPIES: [(&str, &str); 1] = [(
    "crates/bones-engine-messages/wit/extension.wit",
    "crates/bones-engine/src/modules/wasm/wit/extension.wit",
)];

/// Files that repeat the contract's version, each with the text before it and
/// the character after it.
const CONTRACT_VERSIONS: [(&str, &str, char); 2] = [
    (
        "crates/bones-engine-messages/wit/extension.wit",
        "package bones:extension@",
        ';',
    ),
    (
        "examples/extensions/ts-demo/src/extension.ts",
        "bones:extension/host-api@",
        '"',
    ),
];

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask copies".to_string());
    }
    let root = repo_root();
    // Before the copies, which hold one of these files.
    for (file, text) in stale_versions(&root)? {
        std::fs::write(root.join(file), text)
            .map_err(|error| format!("could not write {file}: {error}"))?;
        println!("Written the contract's version into {file}.");
    }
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

/// The files with another version than `bones-engine-messages`, each with its
/// corrected text.
fn stale_versions(root: &Path) -> Result<Vec<(&'static str, String)>> {
    let version = package_version(root, "bones-engine-messages")?;
    let mut stale = Vec::new();
    for (file, before, after) in CONTRACT_VERSIONS {
        let text = std::fs::read_to_string(root.join(file))
            .map_err(|error| format!("could not read {file}: {error}"))?;
        let current = with_version(&text, before, after, &version)
            .ok_or_else(|| format!("{file} has no '{before}<version>{after}'"))?;
        if current != text {
            stale.push((file, current));
        }
    }
    Ok(stale)
}

/// `text` with `version` between the first `before` and the next `after`.
fn with_version(text: &str, before: &str, after: char, version: &str) -> Option<String> {
    let start = text.find(before)? + before.len();
    let end = start + text[start..].find(after)?;
    Some(format!("{}{version}{}", &text[..start], &text[end..]))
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
