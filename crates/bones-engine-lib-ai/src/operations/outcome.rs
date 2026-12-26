use serde::Serialize;

use super::Target;

/// One plugin at one target. One that fails does not stop the others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome<Skill, Server> {
    pub plugin: String,
    pub target: Target,
    pub skills: Vec<Skill>,
    pub servers: Vec<Server>,
    /// What failed. The skills may then be done and the servers or the
    /// instructions not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
