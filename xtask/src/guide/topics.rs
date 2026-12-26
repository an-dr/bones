//! `topics <prefix>…`: a table of the topics and endpoints under each
//! prefix, from `wit/wire-format.json`.
//!
//! - A prefix ending in `/` takes a namespace (`audio/`); any other is one
//!   exact name (`persistence`).
//! - Each row names the topics, their fields, and the specification's
//!   description; the byte layouts stay in `wire-format.md`, linked below.

use bones_engine_messages::generate::model::{Entry, FieldType, Payload};
use bones_engine_messages::generate::Spec;

use crate::Result;

use super::table;

pub fn render(spec: &Spec, page: &str, prefixes: &[&str]) -> Result<String> {
    if prefixes.is_empty() {
        return Err("`topics` needs at least one prefix, such as `audio/`".to_string());
    }
    let matches = |name: &String| {
        prefixes.iter().any(|prefix| {
            if prefix.ends_with('/') {
                name.starts_with(prefix)
            } else {
                name == prefix
            }
        })
    };
    let rows: Vec<Vec<String>> = spec
        .entries()
        .filter(|entry| entry.names().any(matches))
        .map(|entry| row(entry, &matches))
        .collect();
    if rows.is_empty() {
        return Err(format!(
            "no topic or endpoint matches {}",
            prefixes.join(" ")
        ));
    }
    let link = relative_link(page, "crates/bones-engine-messages/wit/docs/wire-format.md");
    Ok(format!(
        "{}\n\nByte layouts are in the [wire format]({link}).",
        table::render(&["Topic", "Fields", "What it does"], &rows)
    ))
}

fn row(entry: &Entry, matches: &impl Fn(&String) -> bool) -> Vec<String> {
    let names: Vec<String> = entry
        .names()
        .filter(|name| matches(name))
        .map(|name| format!("`{name}`"))
        .collect();
    let description = entry
        .description
        .as_deref()
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|");
    vec![names.join(", "), fields(&entry.payload), description]
}

/// The payload's field names; a list's count field is left out, and a
/// tagged union is named by its variants.
fn fields(payload: &Payload) -> String {
    let counts: Vec<&str> = payload
        .fields
        .iter()
        .filter_map(|field| match &field.ty {
            FieldType::List(list) => Some(list.count.as_str()),
            FieldType::Named(_) => None,
        })
        .collect();
    let mut parts: Vec<String> = payload
        .fields
        .iter()
        .filter(|field| !counts.contains(&field.name.as_str()))
        .map(|field| format!("`{}`", field.name))
        .collect();
    if let Some(union) = &payload.union {
        let variants: Vec<&str> = union
            .variants
            .iter()
            .map(|variant| variant.name.as_str())
            .collect();
        parts.push(format!("then one of: {}", variants.join(", ")));
    }
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(", ")
    }
}

/// The path from `page` to `target`, both relative to the repository root.
pub fn relative_link(page: &str, target: &str) -> String {
    let depth = page.matches('/').count();
    format!("{}{target}", "../".repeat(depth))
}
