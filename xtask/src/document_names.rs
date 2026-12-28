//! Code names a document by its ID or title, never by its path (Docs: Code
//! style), so a documentation refactoring changes no code. `cargo xtask
//! lint` reads every tracked source file for the path or file name of a
//! page in `docs/`.

use std::path::Path;
use std::process::Command;

use crate::process::read_output;
use crate::Result;

#[cfg(test)]
mod tests;

/// The files that hold code, scripts, or configuration, by extension.
const SOURCES: [&str; 16] = [
    "css", "html", "js", "json", "lua", "mjs", "ps1", "py", "rs", "sh", "toml", "ts", "txt", "wit",
    "yaml", "yml",
];

/// Pages outside `docs/` whose path is as liable to change.
const OTHER_PAGES: [&str; 1] = ["wire-format.md"];

/// Names too common to tell which document is meant.
const COMMON: [&str; 2] = ["README.md", "index.md"];

/// Paths that need a document's path, each with the reason.
const EXCEPTIONS: [(&str, &str); 10] = [
    ("docs/", "a page's own attachments"),
    (".transparent-agent/", "the record of work in progress"),
    (
        "apps/bones-engine-develop/src/ai_plugin.rs",
        "embeds the bundled plugin's own files",
    ),
    (
        "apps/bones-engine-develop/src/help/tests.rs",
        "compares the page with the help text",
    ),
    (
        "crates/bones-engine-messages/src/catalogue",
        "a decode error links to the page",
    ),
    (
        "crates/bones-engine-messages/src/generate",
        "writes the page",
    ),
    (
        "crates/bones-engine-messages/wit/wire-format.json",
        "is the page's text",
    ),
    (
        "crates/bones-engine/src/modules/wasm/host/diagnostics/tests.rs",
        "checks the link in a decode error",
    ),
    ("xtask/src/guide/", "writes links to the page"),
    ("xtask/src/document_names", "this check and its test data"),
];

pub fn check(root: &Path) -> Result {
    println!("==> Checking how code names documents...");
    let tracked = read_output(Command::new("git").current_dir(root).arg("ls-files"))
        .ok_or("git ls-files failed")?;
    let files: Vec<&str> = tracked.lines().collect();
    let pages: Vec<&str> = files
        .iter()
        .filter(|path| path.starts_with("docs/") && path.ends_with(".md"))
        .filter_map(|path| path.rsplit('/').next())
        .chain(OTHER_PAGES)
        .filter(|name| !COMMON.contains(name))
        .collect();
    let mut found = Vec::new();
    for path in files.iter().filter(|path| is_checked(path)) {
        // A tracked file may be deleted in the working tree.
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        for (line, name) in document_paths(&text, &pages) {
            found.push(format!("{path}:{line}: {name}"));
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{}\n\nCode names a document by its ID (ADR-017) or its title (Docs: Messaging design), \
         never by its path or file name.",
        found.join("\n")
    ))
}

fn is_checked(path: &str) -> bool {
    let extension = path.rsplit('.').next().unwrap_or_default();
    SOURCES.contains(&extension)
        && !EXCEPTIONS
            .iter()
            .any(|(excepted, _)| path.starts_with(excepted))
}

/// Every path or file name of a document in `text`, with its line number.
/// `pages` are the file names of the documents.
fn document_paths<'a>(text: &'a str, pages: &[&str]) -> Vec<(usize, &'a str)> {
    let is_path = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    text.lines()
        .enumerate()
        .flat_map(|(index, line)| {
            line.split(move |c| !is_path(c))
                .map(move |word| (index + 1, word.trim_end_matches('.')))
        })
        .filter(|(_, word)| {
            let name = word.rsplit('/').next().unwrap_or_default();
            let in_docs = word.contains("developer-guide/") || word.contains("user-guide/");
            word.ends_with(".md") && (in_docs || pages.contains(&name))
        })
        .collect()
}
