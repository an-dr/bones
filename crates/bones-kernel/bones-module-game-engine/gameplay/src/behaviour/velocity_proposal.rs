/// A velocity offered by a movement behaviour. Each tick the proposal with
/// the highest priority wins; a tie goes to the behaviour that ran first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VelocityProposal {
    /// Higher values take precedence. The built-in movement behaviours use
    /// negative priorities, so a game's proposal at `0` or above overrides them.
    pub priority: i32,
    /// Horizontal world velocity.
    pub vx: f32,
    /// Vertical world velocity.
    pub vy: f32,
}
