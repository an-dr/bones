//! The files of `wit/` made from others: what `cargo wit update`
//! writes, `cargo wit check` compares, and the tests hold current (ADR-041).
//!
//! Before anything is rendered, the specification is checked against itself
//! and against the conformance vectors.

mod add_vector;
mod check;
#[allow(
    missing_docs,
    reason = "a field is documented where its name does not say it"
)]
pub mod model;
mod render;
mod typescript;
mod vector;

use std::path::Path;

pub use model::Spec;

use crate::json::Catalogue;

/// A failure, as a message the developer can act on.
pub type Result<T = ()> = std::result::Result<T, String>;

/// The specification, relative to `wit/`.
const SPEC: &str = "wire-format.json";
const VECTORS: &str = "vectors/vectors.txt";

/// `wit/`, as it was when the crate was compiled.
pub fn directory() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/wit"))
}

/// The specification in `directory`, parsed but not checked.
pub fn load(directory: &Path) -> Result<Spec> {
    serde_json::from_str(&read(&directory.join(SPEC))?)
        .map_err(|error| format!("parsing {SPEC}: {error}"))
}

/// Every generated file, as its path in `directory` and the text it should
/// have.
pub fn files(directory: &Path) -> Result<Vec<(&'static str, String)>> {
    let spec = load(directory)?;
    let vectors = vector::parse(&read(&directory.join(VECTORS))?);
    check::check(&spec, &vectors)?;
    check::check_coverage(&spec, &vectors)?;
    Ok(vec![
        ("docs/wire-format.md", render::render(&spec)),
        ("wire-format.schema.json", schema()),
        ("typescript/messages.ts", typescript::render(&spec)),
    ])
}

/// The generated files in `directory` that differ from what they should be.
pub fn stale(directory: &Path) -> Result<Vec<(&'static str, String)>> {
    let mut stale = files(directory)?;
    stale.retain(|(path, text)| {
        // A Windows checkout may hold CRLF.
        std::fs::read_to_string(directory.join(path))
            .map_or(true, |now| now.replace("\r\n", "\n") != *text)
    });
    Ok(stale)
}

/// Rewrites every stale file in `directory` and returns their paths.
pub fn update(directory: &Path) -> Result<Vec<&'static str>> {
    let mut updated = Vec::new();
    for (path, text) in stale(directory)? {
        std::fs::write(directory.join(path), text)
            .map_err(|error| format!("writing {path}: {error}"))?;
        updated.push(path);
    }
    Ok(updated)
}

/// Appends a vector for `values`, a JSON object, on `topic` to the vectors in
/// `directory`, and returns its line. No existing line changes: a vector
/// that changes is an ABI change (ADR-029).
pub fn add_vector(directory: &Path, topic: &str, values: &str) -> Result<String> {
    let spec = load(directory)?;
    let catalogue = Catalogue::from_spec(&read(&directory.join(SPEC))?)
        .ok_or_else(|| format!("{SPEC} is not valid JSON"))?;
    let line = add_vector::line(&spec, &catalogue, topic, values)?;
    let path = directory.join(VECTORS);
    let text = read(&path)?;
    let hex = line.split(' ').nth(1).unwrap_or_default();
    if vector::parse(&text)
        .get(topic)
        .is_some_and(|vectors| vectors.iter().any(|existing| existing.hex == hex))
    {
        return Err(format!(
            "{VECTORS} already has a vector for {topic} with bytes {hex}"
        ));
    }
    // A Windows checkout may hold CRLF.
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let text = format!("{text}{end}{line}{end}");
    check::check(&spec, &vector::parse(&text))?;
    std::fs::write(&path, text).map_err(|error| format!("writing {VECTORS}: {error}"))?;
    Ok(line)
}

/// The JSON Schema of `wire-format.json`, pretty-printed.
fn schema() -> String {
    let schema = schemars::schema_for!(Spec);
    let mut text = serde_json::to_string_pretty(&schema).expect("a schema serialises");
    text.push('\n');
    text
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))
}

#[cfg(test)]
mod tests;
