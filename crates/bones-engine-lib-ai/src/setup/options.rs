use serde::{Deserialize, Serialize};

/// How a skill is placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Method {
    /// Works after the source is moved or removed; changes only on install.
    #[default]
    Copy,
    /// Follows the source at once; breaks when the source moves.
    Link,
}

/// How [`install`](crate::install) goes about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    pub method: Method,
    /// Replace copies the user edited instead of keeping them.
    pub overwrite_edited: bool,
}
