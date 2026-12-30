use serde::Serialize;

use super::{Description, Outcome};
use crate::{Change, Finding, InstalledServer, InstalledSkill};

/// What came of a request: an object with one member, named after its kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Response {
    Description(Description),
    /// How things stand.
    Installed(Vec<Outcome<InstalledSkill, InstalledServer>>),
    /// What was done.
    Changed(Vec<Outcome<Change, Change>>),
    Findings(Vec<Finding>),
    Error(String),
}

impl Response {
    /// Whether everything asked for was done.
    pub fn is_success(&self) -> bool {
        match self {
            Self::Error(_) => false,
            Self::Installed(outcomes) => outcomes.iter().all(|outcome| outcome.error.is_none()),
            Self::Changed(outcomes) => outcomes.iter().all(|outcome| outcome.error.is_none()),
            _ => true,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a response is plain data")
    }
}
