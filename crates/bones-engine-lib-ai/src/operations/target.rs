use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Tool;

/// Where a plugin goes: a tool, by its id, or `workspace`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    Tool(Tool),
    /// The one the application chose; a request cannot name a path.
    Workspace,
}

const WORKSPACE: &str = "workspace";

impl Target {
    pub fn id(self) -> &'static str {
        match self {
            Self::Tool(tool) => tool.id(),
            Self::Workspace => WORKSPACE,
        }
    }

    pub fn from_id(id: &str) -> Result<Self, String> {
        if id == WORKSPACE {
            return Ok(Self::Workspace);
        }
        Tool::from_id(id).map(Self::Tool).ok_or_else(|| {
            let known: Vec<_> = Tool::ALL.into_iter().map(Tool::id).collect();
            format!(
                "unknown target '{id}'; use {WORKSPACE} or {}",
                known.join(", ")
            )
        })
    }
}

impl Serialize for Target {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for Target {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        Self::from_id(&id).map_err(serde::de::Error::custom)
    }
}
