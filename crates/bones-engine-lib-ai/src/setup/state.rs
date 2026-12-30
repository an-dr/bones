use serde::Serialize;

/// How far an installed skill or MCP server is from its source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum State {
    /// The plugin has it, the tool does not.
    Missing,
    Current,
    /// The source changed since it was installed.
    Outdated,
    /// The user changed what was installed.
    Edited,
    /// The plugin now has this skill under the name `to`.
    Renamed {
        to: String,
    },
    /// The plugin no longer has it.
    Withdrawn,
    /// The very same skill, placed by something else, such as a link into the
    /// user's checkout of the plugin.
    Provided,
    /// Another version of the same plugin, linked by something else.
    OtherVersion {
        version: Option<String>,
    },
    /// Something else has its name: the user's own, or another plugin's.
    Foreign,
    /// The tool cannot use it.
    Unsupported,
}

impl State {
    /// Whether the tool has this skill, whoever placed it and in whatever version.
    pub(crate) fn is_there(&self) -> bool {
        !matches!(self, Self::Missing | Self::Foreign | Self::Unsupported)
    }
}
