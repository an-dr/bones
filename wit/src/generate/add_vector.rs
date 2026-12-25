//! `cargo wit add-vector`: works out the line a new conformance vector takes
//! in `vectors/vectors.txt` from a topic and its values as JSON.

use serde_json::{Map, Value};

use super::vector::Vector;
use super::{check, Result, Spec};
use crate::json::{hex, Catalogue};

/// The `<topic> <hex> <field>=<value>;…` line for `values` on `topic`.
///
/// Fails when a value is missing, of the wrong type, or not a field of the
/// topic, and when it cannot be written in the format.
pub fn line(spec: &Spec, catalogue: &Catalogue, topic: &str, values: &str) -> Result<String> {
    let given: Map<String, Value> = serde_json::from_str(values)
        .map_err(|error| format!("the values must be one JSON object: {error}"))?;
    let bytes = catalogue.encode(topic, &given)?;
    let decoded = catalogue
        .decode(topic, &bytes)
        .ok_or_else(|| format!("{topic}: the encoded values do not decode again"))?;
    if let Some(unknown) = given.keys().find(|name| decoded.get(name).is_none()) {
        return Err(format!(
            "{topic} has no field '{unknown}' beside these values"
        ));
    }
    let fields = fields(spec, topic, given, &decoded)?;
    let hex = match bytes.is_empty() {
        true => "-".to_string(),
        false => hex::format(&bytes),
    };
    Ok(format!("{topic} {hex} {fields}"))
}

/// The values as `<field>=<value>;…`, in the order they have on the wire.
fn fields(
    spec: &Spec,
    topic: &str,
    mut given: Map<String, Value>,
    decoded: &Value,
) -> Result<String> {
    let entry = spec
        .entries()
        .find(|entry| entry.names().any(|name| name == topic))
        .ok_or_else(|| format!("{topic} is not in the specification"))?;
    // Only a union's tag decides which names follow.
    let vector = Vector {
        hex: String::new(),
        values: given
            .iter()
            .map(|(name, value)| (name.clone(), value.to_string()))
            .collect(),
    };
    let names = check::wire_names(entry, &entry.payload, &vector)?;
    let mut parts = Vec::new();
    let mut shape = None;
    for name in names {
        match given.remove(name) {
            Some(value) => parts.push((name, text(&value, &decoded[name]))),
            // A shape with a union, such as `ui/spec`'s node, has its fields
            // beside the others; they are written together, as JSON.
            None => {
                shape = Some(parts.len());
                parts.push((name, String::new()));
            }
        }
    }
    if let Some(at) = shape {
        parts[at].1 = Value::Object(given).to_string();
    }
    if parts.is_empty() {
        return Ok("(no fields)".to_string());
    }
    for (name, text) in &parts {
        if text.contains([';', '\n', '\r']) {
            return Err(format!(
                "{topic}.{name}: a vector cannot hold a ';' or a line break; use another value"
            ));
        }
    }
    let parts: Vec<String> = parts
        .iter()
        .map(|(name, text)| format!("{name}={text}"))
        .collect();
    Ok(parts.join(";"))
}

/// One value as the vectors write it. A number is written as given, because
/// the decoded one shows the rounding of an `f32`.
fn text(given: &Value, decoded: &Value) -> String {
    match given {
        Value::Number(number) => match number.as_f64() {
            Some(float) if number.is_f64() => float.to_string(),
            _ => number.to_string(),
        },
        Value::String(_) => decoded.as_str().unwrap_or_default().to_string(),
        Value::Array(items) if items.iter().all(Value::is_string) => items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(","),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests;
