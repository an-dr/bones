use serde::Serialize;

use crate::State;

/// One MCP server of a plugin as an AI tool has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstalledServer {
    pub name: String,
    #[serde(flatten)]
    pub state: State,
}
