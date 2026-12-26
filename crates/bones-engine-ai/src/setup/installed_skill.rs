use std::path::PathBuf;

use serde::Serialize;

use super::{Method, State};

/// One skill of a plugin as a skills folder has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstalledSkill {
    pub name: String,
    pub path: PathBuf,
    #[serde(flatten)]
    pub state: State,
    /// How it is placed; `None` when it is missing or not ours.
    pub method: Option<Method>,
}
