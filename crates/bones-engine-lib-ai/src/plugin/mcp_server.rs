use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
use crate::{Error, Result};

/// An MCP server a plugin declares in its `mcp.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    pub transport: Transport,
}

/// How an AI tool reaches a server.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Transport {
    Stdio {
        command: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        env: BTreeMap<String, String>,
        cwd: Option<String>,
    },
    StreamableHttp {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
    Sse {
        url: String,
        #[serde(default)]
        headers: BTreeMap<String, String>,
    },
}

// `File` stays here: it is only the shape `mcp.json` is read through.
#[derive(Deserialize)]
struct File {
    #[serde(default, rename = "mcpServers")]
    servers: BTreeMap<String, Transport>,
}

impl McpServer {
    /// The servers of the plugin in `plugin`; none when it has no `mcp.json`.
    pub(crate) fn read_all(host: &dyn Host, plugin: &Path) -> Result<Vec<Self>> {
        let plugin_str = path_str(plugin);
        let style = host.path_style();
        let path_s = portable_path::join(&plugin_str, "mcp.json", style);
        if !host::is_file(host, &path_s) {
            return Ok(Vec::new());
        }
        let path = PathBuf::from(&path_s);
        let text = host::read_to_string(host, &path_s).map_err(Error::host(&path, "reading"))?;
        let file: File = serde_json::from_str(&text)
            .map_err(|error| Error::new(&path, format!("is not a valid mcp.json: {error}")))?;
        Ok(file
            .servers
            .into_iter()
            .map(|(name, mut transport)| {
                // The tool starts the server from a folder of its own.
                if let Transport::Stdio { command, cwd, .. } = &mut transport {
                    for value in [Some(command), cwd.as_mut()].into_iter().flatten() {
                        if let Some(relative) = value.strip_prefix("./") {
                            *value = portable_path::join(&plugin_str, relative, style);
                        }
                    }
                }
                Self { name, transport }
            })
            .collect())
    }
}
