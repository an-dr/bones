use bones_engine_messages::game_behaviours::ScriptBehaviour as Registration;
use bones_engine_messages::tick::PhaseKind;

/// What an endpoint declared about the behaviour it implements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScriptSpec {
    pub owner: String,
    pub phase: PhaseKind,
    pub priority: i32,
    pub moves: bool,
}

impl ScriptSpec {
    pub fn from_registration(owner: &str, registration: &Registration<'_>) -> Result<Self, String> {
        let phase = [
            PhaseKind::Input,
            PhaseKind::PrePhysics,
            PhaseKind::Physics,
            PhaseKind::PostPhysics,
            PhaseKind::Presentation,
        ]
        .into_iter()
        .find(|&phase| phase as u8 == registration.phase)
        .ok_or_else(|| format!("unknown phase {}", registration.phase))?;
        Ok(Self {
            owner: owner.into(),
            phase,
            priority: registration.priority,
            moves: registration.moves,
        })
    }
}
