//! Named parent-link component.

use serde::Deserialize;

/// A child entity's parent and world-space offset.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParentLink {
    /// Parent entity id.
    pub entity: u32,
    /// Offset from the parent's center.
    pub offset: [f32; 2],
}
