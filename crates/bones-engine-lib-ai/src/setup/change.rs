use serde::Serialize;

/// What was done about one skill or MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    pub name: String,
    pub action: Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Action {
    Installed,
    Updated,
    Removed,
    Unchanged,
    /// Left alone because the user edited it.
    KeptEdited,
    /// Left alone because it is not this plugin's.
    KeptForeign,
    /// Skipped because the tool cannot use it.
    Unsupported,
}

impl Action {
    /// Whether anything was written, rather than left as it was.
    pub(crate) fn wrote(self) -> bool {
        matches!(self, Self::Installed | Self::Updated | Self::Removed)
    }
}
