use serde::{Deserialize, Serialize};

use super::Target;
use crate::Method;

/// What to do. A plugin is chosen by name among those the application offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
#[non_exhaustive]
pub enum Request {
    /// The plugins offered, the tools present, and the workspace.
    Describe {},
    /// How far each target is from each plugin. Left out, `plugins` is every
    /// plugin and `targets` every present tool and the workspace.
    Inspect {
        #[serde(default)]
        plugins: Option<Vec<String>>,
        #[serde(default)]
        targets: Option<Vec<Target>>,
    },
    /// Installs, updates, and finishes renames.
    Install {
        plugins: Vec<String>,
        targets: Vec<Target>,
        /// A workspace always gets copies.
        #[serde(default)]
        method: Method,
        #[serde(default)]
        overwrite_edited: bool,
    },
    Uninstall {
        plugins: Vec<String>,
        targets: Vec<Target>,
        #[serde(default)]
        remove_edited: bool,
    },
    /// What is broken in the user's tools and in the workspace.
    Check {},
}
