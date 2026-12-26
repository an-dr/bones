//! What the user guide must name, checked by the workspace tests: every
//! core topic and endpoint in `wit/wire-format.json`, and every
//! `bones-engine` feature.
//!
//! - A name counts when a guide page writes it in backticks, or writes its
//!   last segment in backticks on a page that also names its prefix, as a
//!   topics table under `audio/` lists `play-sound`. A generated topics
//!   block names every topic it covers, so it counts with no prose.
//! - It catches a topic or feature added without documentation. Whether
//!   the page explains it well is left to review.

use std::path::Path;

use serde_json::Value;

use crate::files::markdown_under;

/// The guide the names must appear in, relative to the repository root.
pub const GUIDE: &str = "docs/user-guide";

/// Names the guide may leave out, each with the reason.
pub const NOT_IN_GUIDE: [(&str, &str); 0] = [];

/// Every topic and endpoint the wire format specifies.
pub fn wire_names(root: &Path) -> Vec<String> {
    let text =
        std::fs::read_to_string(root.join("crates/bones-engine-messages/wit/wire-format.json"))
            .unwrap_or_else(|error| panic!("reading wit/wire-format.json: {error}"));
    let spec: Value = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("parsing wit/wire-format.json: {error}"));
    let mut names = Vec::new();
    for group in spec["groups"].as_array().into_iter().flatten() {
        for entry in group["entries"].as_array().into_iter().flatten() {
            for key in ["topics", "endpoints"] {
                let listed = entry[key].as_array().into_iter().flatten();
                names.extend(listed.filter_map(Value::as_str).map(str::to_string));
            }
        }
    }
    names
}

/// The features `crates/bones-engine/Cargo.toml` declares, `default` aside.
pub fn kernel_features(root: &Path) -> Vec<String> {
    let manifest = std::fs::read_to_string(root.join("crates/bones-engine/Cargo.toml"))
        .unwrap_or_else(|error| panic!("reading the bones-engine manifest: {error}"));
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[features]")
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
        .filter(|name| !name.is_empty() && !name.starts_with('#') && *name != "default")
        .map(str::to_string)
        .collect()
}

/// Whether a page of `pages` names `name`, by the rule in the module docs.
pub fn is_named(name: &str, pages: &[String]) -> bool {
    let quoted = format!("`{name}`");
    if pages.iter().any(|page| page.contains(&quoted)) {
        return true;
    }
    let Some((prefix, last)) = name.rsplit_once('/') else {
        return false;
    };
    let (prefix, last) = (format!("{prefix}/"), format!("`{last}`"));
    pages
        .iter()
        .any(|page| page.contains(&prefix) && page.contains(&last))
}

/// The topics, endpoints, and features no guide page names.
pub fn missing(root: &Path) -> Vec<String> {
    let pages: Vec<String> = markdown_under(root, GUIDE)
        .iter()
        .map(|path| std::fs::read_to_string(root.join(path)).unwrap_or_default())
        .collect();
    let excused = |name: &String| NOT_IN_GUIDE.iter().any(|(listed, _)| listed == name);
    let topics = wire_names(root)
        .into_iter()
        .map(|name| (name, "topic or endpoint"));
    let features = kernel_features(root)
        .into_iter()
        .map(|name| (name, "kernel feature"));
    topics
        .chain(features)
        .filter(|(name, _)| !excused(name) && !is_named(name, &pages))
        .map(|(name, kind)| format!("{name} ({kind})"))
        .collect()
}

#[cfg(test)]
mod tests;
