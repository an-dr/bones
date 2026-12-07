//! Native extension contract for entity behaviors.

use bones_game_engine_components::{ComponentService, QueryService};
use bones_messages::tick::PhaseKind;
use bones_messages::{EncodeMessage, Message};
use serde_json::Value;

/// A velocity offered by a movement behavior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VelocityProposal {
    /// Higher values take precedence.
    pub priority: i32,
    /// Horizontal world velocity.
    pub vx: f32,
    /// Vertical world velocity.
    pub vy: f32,
}

/// Access available to one behavior invocation.
pub struct BehaviourCtx<'a> {
    /// Entity that owns the behavior.
    pub entity: u32,
    /// Latest known position, if reported by game-core.
    pub position: Option<(f32, f32)>,
    /// Nearest configured target with a known position.
    pub target: Option<(u32, (f32, f32))>,
    /// Latest known velocity.
    pub velocity: Option<(f32, f32)>,
    /// Shared named components, when game-core is present.
    pub components: Option<&'a ComponentService>,
    /// World geometry and physics queries, when game-core is present.
    pub queries: Option<&'a QueryService>,
    pub(crate) proposals: &'a mut Vec<VelocityProposal>,
    pub(crate) events: &'a mut Vec<(String, u32, Value)>,
    pub(crate) commands: &'a mut Vec<(&'static str, Vec<u8>)>,
}

impl BehaviourCtx<'_> {
    /// Offers a velocity for this tick.
    pub fn propose_velocity(&mut self, proposal: VelocityProposal) {
        self.proposals.push(proposal);
    }

    /// Publishes a named event after this invocation.
    pub fn emit(&mut self, name: impl Into<String>, entity: u32, data: Value) {
        self.events.push((name.into(), entity, data));
    }

    /// Sets one of this entity's named components.
    pub fn set_component(&mut self, name: &str, value: &Value) {
        let op = bones_messages::game_core::EntityOpMessage(
            bones_messages::game_core::EntityOp::SetComponent {
                entity_id: self.entity,
                name: name.into(),
                json: value.to_string(),
            },
        );
        self.commands.push((
            bones_messages::game_core::EntityOpMessage::TOPIC,
            op.encode(),
        ));
    }

    /// Plays a registered effect.
    pub fn play_effect(&mut self, name: &str, id: u32, params: &Value) {
        let params = params.to_string();
        let play = bones_messages::effects::Play {
            name,
            id,
            params: &params,
        };
        self.commands
            .push((bones_messages::effects::Play::TOPIC, play.encode()));
    }

    /// Plays a loaded sound.
    pub fn play_sound(&mut self, id: u32, volume: f32) {
        let sound = bones_messages::audio::PlaySound { id, volume };
        self.commands
            .push((bones_messages::audio::PlaySound::TOPIC, sound.encode()));
    }
}

/// An instance attached to one entity by a component of the registered name.
pub trait Behaviour: Send {
    /// Configures the instance; invalid data rejects it.
    fn configure(&mut self, params: &Value) -> Result<(), String>;
    /// Updates the instance once in its chosen phase.
    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32);
    /// Reacts to a named game event.
    fn on_event(
        &mut self,
        _entity: u32,
        _event: &bones_messages::game::Event<'_>,
        _ctx: &mut BehaviourCtx<'_>,
    ) {
    }
    /// Selects the update phase.
    fn phase(&self) -> PhaseKind {
        PhaseKind::PrePhysics
    }
}

/// Creates independent behavior instances.
pub type BehaviourFactory = Box<dyn Fn() -> Box<dyn Behaviour> + Send + Sync>;
