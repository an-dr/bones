//! The overlay: a box around the entity under the cursor, and a panel of
//! what is known about it.

use serde_json::{json, Value};

/// The game-ui screen the panel is.
pub(crate) const SCREEN: &str = "inspector";

/// The gfx layer of the box, above the scene.
pub(crate) const LAYER: u8 = 250;

/// The longest line of the panel, in characters.
const WIDEST: usize = 64;

pub(crate) const DOCUMENT: &str = r##"{
    "layer": 255,
    "root": {"type": "column", "width": "100%", "height": "100%", "align_items": "end", "children": [
        {"type": "list", "items": "lines", "margin": 8, "padding": 8, "gap": 2,
         "background": "#000000d0",
         "template": {"type": "label", "text": "{item.text}", "size": 13, "color": "#d8f0ff"}}
    ]}
}"##;

fn line(text: String) -> Value {
    let text = if text.chars().count() > WIDEST {
        text.chars().take(WIDEST - 3).chain("...".chars()).collect()
    } else {
        text
    };
    json!({ "text": text })
}

/// The panel's lines for a description, as a game-ui list.
pub(crate) fn lines(seen: &Value) -> String {
    let mut out = Vec::new();
    match seen.get("entity").and_then(Value::as_u64) {
        None => out.push(line("inspector: nothing under the cursor".into())),
        Some(entity) => {
            out.push(line(format!(
                "entity {entity} at {:.0}, {:.0}",
                seen["position"][0].as_f64().unwrap_or(0.0),
                seen["position"][1].as_f64().unwrap_or(0.0)
            )));
            let gameplay = &seen["gameplay"];
            if let Some(mode) = gameplay["mode"].as_str() {
                out.push(line(format!("mode {mode}, health {}", gameplay["health"])));
            }
            for behaviour in gameplay["behaviours"].as_array().into_iter().flatten() {
                let name = behaviour["name"].as_str().unwrap_or("?");
                out.push(line(match &behaviour["detail"] {
                    Value::Null => format!("> {name}"),
                    detail => format!("> {name} {detail}"),
                }));
            }
            for (name, value) in seen["components"].as_object().into_iter().flatten() {
                out.push(line(format!("{name} {value}")));
            }
            let events = seen["events"].as_array().cloned().unwrap_or_default();
            for event in events.iter().rev().take(4).rev() {
                let data = match &event["data"] {
                    Value::Null => String::new(),
                    data => format!(" {data}"),
                };
                out.push(line(format!(
                    "{:.1}s {}{data}",
                    event["at"].as_f64().unwrap_or(0.0),
                    event["name"].as_str().unwrap_or("?")
                )));
            }
        }
    }
    Value::Array(out).to_string()
}

#[cfg(test)]
mod tests;
