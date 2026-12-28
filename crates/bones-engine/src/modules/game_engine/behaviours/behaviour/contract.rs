use bones_engine_messages::game::Event as GameEvent;
use bones_engine_messages::tick::PhaseKind;
use serde_json::Value;

use super::BehaviourCtx;

/// An instance attached to one entity by a component of its registered name.
pub trait Behaviour: Send {
    /// Parses its parameters from the component JSON; an error rejects the
    /// value when an area loads.
    fn configure(&mut self, params: &Value) -> Result<(), String>;
    /// Runs once when the instance is attached to its entity.
    fn attach(&mut self, _entity: u32, _ctx: &mut BehaviourCtx<'_>) {}
    /// Runs every frame, in the phase [`Behaviour::phase`] declares.
    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32);
    /// Reacts to a named game event; filter by `event.entity` and name.
    fn on_event(&mut self, _entity: u32, _event: &GameEvent<'_>, _ctx: &mut BehaviourCtx<'_>) {}
    /// What an inspector shows of the instance, such as the state it is in.
    fn inspect(&self) -> Value {
        Value::Null
    }
    /// A swing struck the entity and cost it health.
    fn on_hit(&mut self, _entity: u32, _ctx: &mut BehaviourCtx<'_>) {}
    /// The frame phase it ticks in.
    fn phase(&self) -> PhaseKind {
        PhaseKind::PrePhysics
    }
    /// Tick order within a phase: higher runs first.
    fn priority(&self) -> i32 {
        0
    }
    /// Whether the entity walks: such an entity is stopped whenever no
    /// behaviour proposes a velocity, and reports `idle` and `walk`.
    fn moves(&self) -> bool {
        false
    }
}

/// Creates independent behaviour instances.
pub type BehaviourFactory = Box<dyn Fn() -> Box<dyn Behaviour> + Send + Sync>;
