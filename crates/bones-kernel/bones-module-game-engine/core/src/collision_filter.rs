//! Named collision component.

use serde::Deserialize;

/// A body's collision membership and allowed memberships.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CollisionFilter {
    /// Membership bits.
    pub layer: u32,
    /// Bits this body can interact with.
    pub mask: u32,
}

impl Default for CollisionFilter {
    fn default() -> Self {
        Self {
            layer: 1,
            mask: u32::MAX,
        }
    }
}
