use super::{BodyHandle, ColliderHandle, PhysicsWorldKind};

/// Links an entity to its physics body in one world it's registered in —
/// see `Collider` for the (possibly multi-world) whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBody {
    /// Which of the simulation's worlds the body is in.
    pub world: PhysicsWorldKind,
    /// The body in that world.
    pub body: BodyHandle,
    /// The body's collider in that world.
    pub collider: ColliderHandle,
}

#[cfg(test)]
mod tests;
