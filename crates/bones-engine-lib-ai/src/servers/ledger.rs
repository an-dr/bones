use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::host::{Host, HostErrorKind};
use crate::portable_path::{self, path_str};
use crate::{edit, Error, Result};

/// Which servers in one tool's configuration were registered here, and as
/// what: the receipt of entries that have no room for one.
pub struct Ledger {
    path: PathBuf,
    content: Content,
}

// `Content` and `Record` are the ledger's file format and nothing else.
#[derive(Serialize, Deserialize)]
struct Content {
    format: u32,
    servers: BTreeMap<String, Record>,
}

#[derive(Serialize, Deserialize)]
struct Record {
    plugin: String,
    hash: String,
}

const FORMAT: u32 = 1;

impl Ledger {
    pub fn read(host: &dyn Host, folder: &Path) -> Result<Self> {
        let path = PathBuf::from(portable_path::join(
            &path_str(folder),
            ".bones-ai-servers.json",
            host.path_style(),
        ));
        let content = match edit::read(host, &path)? {
            None => Content {
                format: FORMAT,
                servers: BTreeMap::new(),
            },
            Some(text) => serde_json::from_str(&text)
                .ok()
                .filter(|content: &Content| content.format == FORMAT)
                .ok_or_else(|| {
                    Error::new(
                        &path,
                        "cannot be read by this version; update the application that wrote it",
                    )
                })?,
        };
        Ok(Self { path, content })
    }

    /// The names registered for `plugin`.
    pub fn names(&self, plugin: &str) -> Vec<String> {
        self.content
            .servers
            .iter()
            .filter(|(_, record)| record.plugin == plugin)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Whether `entry` is what was registered under `name`; `None` when that
    /// was not done for `plugin`.
    pub fn is_unedited(&self, plugin: &str, name: &str, entry: &Value) -> Option<bool> {
        let record = self.content.servers.get(name)?;
        (record.plugin == plugin).then(|| record.hash == hash(entry))
    }

    pub fn set(&mut self, plugin: &str, name: &str, entry: Option<&Value>) {
        match entry {
            Some(entry) => {
                let record = Record {
                    plugin: plugin.to_string(),
                    hash: hash(entry),
                };
                self.content.servers.insert(name.to_string(), record);
            }
            None => drop(self.content.servers.remove(name)),
        }
    }

    pub fn write(&self, host: &dyn Host) -> Result<()> {
        if self.content.servers.is_empty() {
            return match host.remove_file(&path_str(&self.path)) {
                Err(error) if error.kind != HostErrorKind::NotFound => {
                    Err(Error::host(&self.path, "removing")(error))
                }
                _ => Ok(()),
            };
        }
        let text = serde_json::to_string_pretty(&self.content).expect("a ledger is plain data");
        edit::write(host, &self.path, &(text + "\n"))
    }
}

/// A hash, not the entry itself, which may come to hold a credential.
fn hash(entry: &Value) -> String {
    // Object keys are sorted here, so their order in the file is no edit.
    fn feed(value: &Value, hasher: &mut Sha256) {
        match value {
            Value::Object(members) => {
                let sorted: BTreeMap<_, _> = members.iter().collect();
                hasher.update(b"{");
                for (key, value) in sorted {
                    hasher.update(Value::from(key.as_str()).to_string());
                    feed(value, hasher);
                }
                hasher.update(b"}");
            }
            Value::Array(items) => {
                hasher.update(b"[");
                items.iter().for_each(|item| feed(item, hasher));
                hasher.update(b"]");
            }
            other => hasher.update(other.to_string()),
        }
    }
    let mut hasher = Sha256::new();
    feed(entry, &mut hasher);
    let digest = hasher.finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
