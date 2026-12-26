//! `cargo xtask guide`: fills the generated blocks of the user guide from
//! the sources that own their facts.
//!
//! - A page says what to generate with a comment, and the generator owns
//!   everything up to the closing comment:
//!   `<!-- generated: topics audio/ -->` … `<!-- /generated -->`.
//! - `topics <prefix>…` tabulates topics from `wit/wire-format.json`;
//!   `snippet <path>#<region>` shows lines of a source file that compiles;
//!   `schema <path>#<definition>` tabulates a data format's fields from its
//!   JSON Schema in `schemas/`.
//! - Why: a field, a type, a default, or a topic list is stated once, where
//!   the code or the specification defines it. The page keeps what only a
//!   person can say — the idea, the recipes, the limits — and shows the
//!   facts without copying them by hand.
//! - The workspace tests regenerate every page in memory and fail when a
//!   committed block differs.

use std::path::Path;

use crate::files::write_file;
use crate::metadata::CONTRACT;
use crate::process::repo_root;
use crate::Result;
use bones_engine_messages::generate::{self, Spec};

mod blocks;
mod schema;
mod snippet;
mod table;
mod topics;

#[cfg(test)]
mod tests;

/// The guide, relative to the repository root.
pub const GUIDE: &str = "docs/user-guide";

pub fn run(args: &[String]) -> Result {
    if !args.is_empty() {
        return Err("usage: cargo xtask guide".to_string());
    }
    let root = repo_root();
    let sources = Sources::load(&root)?;
    let mut written = 0;
    for page in pages(&root)? {
        let path = root.join(&page);
        let text = read(&path)?;
        let generated = blocks::regenerate(&text, |directive| render(&sources, &page, directive))
            .map_err(|error| format!("{page}: {error}"))?;
        if generated != text.replace("\r\n", "\n") {
            write_file(&path, &generated)?;
            println!("Written {page}.");
            written += 1;
        }
    }
    println!("{written} page(s) regenerated.");
    Ok(())
}

/// Everything a block may be generated from, read once.
pub struct Sources {
    pub root: std::path::PathBuf,
    pub spec: Spec,
}

impl Sources {
    pub fn load(root: &Path) -> Result<Self> {
        Ok(Self {
            root: root.to_path_buf(),
            spec: generate::load(&root.join(CONTRACT))?,
        })
    }
}

/// The content of one block, from its directive such as `topics audio/`.
pub fn render(sources: &Sources, page: &str, directive: &str) -> Result<String> {
    let (kind, arguments) = directive.split_once(' ').unwrap_or((directive, ""));
    let arguments: Vec<&str> = arguments.split_whitespace().collect();
    match kind {
        "topics" => topics::render(&sources.spec, page, &arguments),
        "snippet" => snippet::render(&sources.root, &arguments),
        "schema" => schema::render(&sources.root, &arguments),
        _ => Err(format!(
            "unknown generated block `{kind}`; known: topics, snippet, schema"
        )),
    }
}

/// Every Markdown page of the guide, relative to the repository root.
pub fn pages(root: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    let mut pending = vec![GUIDE.to_string()];
    while let Some(dir) = pending.pop() {
        let entries = std::fs::read_dir(root.join(&dir))
            .map_err(|error| format!("reading {dir}: {error}"))?;
        for entry in entries.flatten() {
            let path = format!("{dir}/{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                pending.push(path);
            } else if path.ends_with(".md") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))
}
