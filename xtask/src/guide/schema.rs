//! `schema <path>[#<definition>]`: the fields of a data format, from a JSON
//! Schema committed in `schemas/`.
//!
//! - The schemas are made from the Rust types that read the format, with
//!   their doc comments as descriptions, so a field's name, type, and
//!   meaning are written once, beside the code that reads them.
//! - Without `#<definition>` the table is the document's own fields; with
//!   one, a definition's: an object's fields, or an enumeration's values.
//! - A type that names a definition shows its name, which the page heads a
//!   table of its own with.

use std::path::Path;

use serde_json::{Map, Value};

use crate::Result;

use super::table;

pub fn render(root: &Path, arguments: &[&str]) -> Result<String> {
    let [target] = arguments else {
        return Err("`schema` takes one argument, `<path>` or `<path>#<definition>`".to_string());
    };
    let (path, definition) = match target.split_once('#') {
        Some((path, definition)) => (path, Some(definition)),
        None => (*target, None),
    };
    let text = std::fs::read_to_string(root.join(path))
        .map_err(|error| format!("reading {path}: {error}"))?;
    let schema: Value =
        serde_json::from_str(&text).map_err(|error| format!("reading {path}: {error}"))?;
    let node = match definition {
        None => &schema,
        Some(name) => schema
            .get("$defs")
            .and_then(|definitions| definitions.get(name))
            .ok_or_else(|| format!("{path} defines no `{name}`"))?,
    };
    if let Some(values) = node.get("oneOf").and_then(constants) {
        return Ok(table::render(&["Value", "Meaning"], &values));
    }
    let properties = node
        .get("properties")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{target} has no fields"))?;
    let required: Vec<&str> = node
        .get("required")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    Ok(table::render(
        &["Field", "Type", "Meaning"],
        &fields(properties, &required),
    ))
}

/// One row per field, in the order the type declares them.
pub fn fields(properties: &Map<String, Value>, required: &[&str]) -> Vec<Vec<String>> {
    properties
        .iter()
        .map(|(name, property)| {
            let mut kind = type_of(property);
            if required.contains(&name.as_str()) {
                kind.push_str(", required");
            }
            if let Some(default) = property.get("default").filter(|value| shown(value)) {
                kind.push_str(&format!(", default `{}`", compact(default)));
            }
            vec![format!("`{name}`"), kind, description(property)]
        })
        .collect()
}

/// A schema's type in words: `string`, `[number, number]`, `list of View`,
/// `name → Sprite`, or the values of an enumeration.
pub fn type_of(schema: &Value) -> String {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        return reference
            .rsplit('/')
            .next()
            .unwrap_or(reference)
            .to_string();
    }
    if let Some(choices) = schema.get("anyOf").and_then(Value::as_array) {
        let kinds: Vec<String> = choices
            .iter()
            .filter(|c| !is_null(c))
            .map(type_of)
            .collect();
        return kinds.join(" or ");
    }
    if let Some(values) = schema.get("oneOf").and_then(constants) {
        let names: Vec<String> = values.into_iter().map(|row| row[0].clone()).collect();
        return one_of(&names);
    }
    let kind = match schema.get("type") {
        Some(Value::String(kind)) => kind.as_str(),
        Some(Value::Array(kinds)) => kinds
            .iter()
            .filter_map(Value::as_str)
            .find(|kind| *kind != "null")
            .unwrap_or("null"),
        _ => return "any".to_string(),
    };
    match kind {
        "array" => {
            let item = schema
                .get("items")
                .map(type_of)
                .unwrap_or("any".to_string());
            let count = |key| schema.get(key).and_then(Value::as_u64);
            match (count("minItems"), count("maxItems")) {
                (Some(min), Some(max)) if min == max => {
                    format!("[{}]", vec![item; min as usize].join(", "))
                }
                _ => format!("list of {item}"),
            }
        }
        "object" => match schema.get("additionalProperties") {
            Some(value @ Value::Object(_)) => format!("name → {}", type_of(value)),
            _ => "object".to_string(),
        },
        other => other.to_string(),
    }
}

/// `[value, meaning]` rows when every choice is a constant string.
fn constants(choices: &Value) -> Option<Vec<Vec<String>>> {
    choices
        .as_array()?
        .iter()
        .map(|choice| {
            // A variant with a description is a `const`; one without, a
            // one-value `enum`.
            let value = match choice.get("enum").and_then(Value::as_array) {
                Some(values) if values.len() == 1 => values[0].as_str()?,
                _ => choice.get("const")?.as_str()?,
            };
            Some(vec![format!("`{value}`"), description(choice)])
        })
        .collect()
}

fn one_of(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{}, or {last}", first.join(", ")),
    }
}

/// The description as one line, safe inside a table cell.
fn description(schema: &Value) -> String {
    let text = schema
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("");
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', r"\|")
}

fn is_null(schema: &Value) -> bool {
    schema.get("type").and_then(Value::as_str) == Some("null")
}

/// A default as a reader writes it: `[800, 600]`, not `[800.0,600.0]`.
fn compact(value: &Value) -> String {
    match value {
        Value::Number(number) => match number.as_f64() {
            Some(float) if float.fract() == 0.0 && float.abs() < 1e15 => {
                format!("{}", float as i64)
            }
            _ => number.to_string(),
        },
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(compact).collect();
            format!("[{}]", items.join(", "))
        }
        other => other.to_string(),
    }
}

/// Whether a default says more than "empty".
fn shown(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        _ => true,
    }
}
