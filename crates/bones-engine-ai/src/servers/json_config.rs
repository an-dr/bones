use std::path::Path;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use serde_json::Value;

use crate::{Error, Result};

/// A JSON file with an `mcpServers` object. Everything else in it is kept as
/// its original text: key order, numbers, and formatting.
pub struct JsonConfig {
    members: Object,
    servers: Object,
}

const SERVERS: &str = "mcpServers";

/// An object's members in file order, with their values unread.
#[derive(Default)]
struct Object(Vec<(String, Box<RawValue>)>);

impl JsonConfig {
    pub fn parse(path: &Path, text: &str) -> Result<Self> {
        let parse = |text: &str| -> Result<Object> {
            serde_json::from_str(text)
                .map_err(|error| Error::new(path, format!("is not valid JSON: {error}")))
        };
        // Tools create the file empty before the first server.
        let members = if text.trim().is_empty() {
            Object::default()
        } else {
            parse(text)?
        };
        let servers = match members.0.iter().find(|(key, _)| key == SERVERS) {
            Some((_, value)) => parse(value.get())?,
            None => Object::default(),
        };
        Ok(Self { members, servers })
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        let (_, value) = self.servers.0.iter().find(|(key, _)| key == name)?;
        serde_json::from_str(value.get()).ok()
    }

    pub fn set(&mut self, name: &str, entry: Option<&Value>) {
        set(&mut self.servers, name, entry.map(|entry| pretty(entry, 2)));
    }

    pub fn render(mut self) -> String {
        let servers = write(&self.servers, 1);
        set(&mut self.members, SERVERS, Some(servers));
        write(&self.members, 0) + "\n"
    }
}

fn set(object: &mut Object, key: &str, text: Option<String>) {
    let value = text.map(|text| RawValue::from_string(text).expect("rendered from JSON"));
    let position = object.0.iter().position(|(name, _)| name == key);
    match (position, value) {
        (Some(at), Some(value)) => object.0[at].1 = value,
        (Some(at), None) => drop(object.0.remove(at)),
        (None, Some(value)) => object.0.push((key.to_string(), value)),
        (None, None) => {}
    }
}

fn pretty(value: &Value, depth: usize) -> String {
    let text = serde_json::to_string_pretty(value).expect("a value is plain data");
    text.replace('\n', &format!("\n{}", "  ".repeat(depth)))
}

fn write(object: &Object, depth: usize) -> String {
    if object.0.is_empty() {
        return "{}".to_string();
    }
    let indent = "  ".repeat(depth);
    let members: Vec<String> = object
        .0
        .iter()
        .map(|(key, value)| format!("{indent}  {}: {}", Value::from(key.as_str()), value.get()))
        .collect();
    format!("{{\n{}\n{indent}}}", members.join(",\n"))
}

impl<'de> Deserialize<'de> for Object {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        // `Members` only builds an `Object` and means nothing outside this.
        struct Members;
        impl<'de> Visitor<'de> for Members {
            type Value = Object;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Object, A::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Object(members))
            }
        }
        deserializer.deserialize_map(Members)
    }
}
