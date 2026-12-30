use std::path::PathBuf;

use serde::Serialize;

/// One thing that is wrong, and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub kind: FindingKind,
    pub path: PathBuf,
    pub problem: String,
    pub fix: String,
    /// The id of the section it is about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum FindingKind {
    /// A link whose target is gone.
    BrokenLink,
    /// Two tools have different skills under one name.
    DifferingSkill,
    /// A skill no tool can load.
    InvalidSkill,
    /// A temporary section, which the work it is about should have removed.
    /// Whether that work still runs is for the caller to know.
    LeftoverSection,
    /// Section markers that do not pair up.
    BrokenSection,
}
