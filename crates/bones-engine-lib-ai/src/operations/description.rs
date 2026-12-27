use std::path::PathBuf;

use serde::Serialize;

use crate::host::Host;
use crate::Tool;

/// What there is to choose from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Description {
    pub plugins: Vec<PluginDescription>,
    pub tools: Vec<ToolDescription>,
    pub workspace: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PluginDescription {
    pub name: String,
    pub version: Option<String>,
    pub description: String,
    pub skills: Vec<String>,
    pub servers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolDescription {
    pub id: &'static str,
    pub name: &'static str,
    /// Whether the user has run the tool.
    pub present: bool,
}

impl ToolDescription {
    pub(super) fn of(host: &dyn Host, tool: Tool, home: &std::path::Path) -> Self {
        Self {
            id: tool.id(),
            name: tool.name(),
            present: tool.is_present_with(host, home),
        }
    }
}
