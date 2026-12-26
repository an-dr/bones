use std::path::Path;

use serde_json::Value;
use toml_edit::{DocumentMut, InlineTable, Item, Table};

use crate::{Error, Result};

/// Codex's `config.toml`, with a table per server under `mcp_servers`.
/// Comments and formatting elsewhere are kept.
pub struct TomlConfig {
    document: DocumentMut,
}

const SERVERS: &str = "mcp_servers";

impl TomlConfig {
    pub fn parse(path: &Path, text: &str) -> Result<Self> {
        let document: DocumentMut = text
            .parse()
            .map_err(|error| Error::new(path, format!("is not valid TOML: {error}")))?;
        if document
            .get(SERVERS)
            .is_some_and(|item| !item.is_table_like())
        {
            return Err(Error::new(path, "its mcp_servers is not a table"));
        }
        Ok(Self { document })
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        Some(to_json(self.document.get(SERVERS)?.get(name)?))
    }

    pub fn set(&mut self, name: &str, entry: Option<&Value>) {
        let servers = self.document.entry(SERVERS).or_insert_with(|| {
            let mut table = Table::new();
            // No `[mcp_servers]` line above `[mcp_servers.name]`.
            table.set_implicit(true);
            Item::Table(table)
        });
        let servers = servers.as_table_like_mut().expect("checked when parsed");
        match entry.and_then(Value::as_object) {
            Some(entry) => {
                let mut table = Table::new();
                for (key, value) in entry {
                    if let Some(value) = to_toml(value) {
                        table.insert(key, Item::Value(value));
                    }
                }
                servers.insert(name, Item::Table(table));
            }
            None => drop(servers.remove(name)),
        }
    }

    pub fn render(self) -> String {
        self.document.to_string()
    }
}

fn to_toml(value: &Value) -> Option<toml_edit::Value> {
    Some(match value {
        Value::String(text) => text.as_str().into(),
        Value::Array(items) => toml_edit::Value::Array(items.iter().filter_map(to_toml).collect()),
        Value::Object(members) => toml_edit::Value::InlineTable(
            members
                .iter()
                .filter_map(|(key, value)| Some((key.as_str(), to_toml(value)?)))
                .collect::<InlineTable>(),
        ),
        // Server entries hold nothing else.
        _ => return None,
    })
}

/// For comparing, so what has no JSON form only has to differ.
fn to_json(item: &Item) -> Value {
    if let Some(table) = item.as_table_like() {
        return table
            .iter()
            .map(|(key, value)| (key.to_string(), to_json(value)))
            .collect();
    }
    if let Some(array) = item.as_array() {
        return array
            .iter()
            .map(|value| to_json(&Item::Value(value.clone())))
            .collect();
    }
    match item.as_str() {
        Some(text) => text.into(),
        None => item.to_string().trim().into(),
    }
}
