use serde::Deserialize;

/// How a state moves its entity; the numbers are world units per second.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Movement {
    /// Stands still.
    Stop,
    /// Walks toward the target, around obstacles.
    Toward(f32),
    /// Walks straight away from the target.
    Away(f32),
    /// Runs in the direction the target was in when the charge began.
    Charge(f32),
}
