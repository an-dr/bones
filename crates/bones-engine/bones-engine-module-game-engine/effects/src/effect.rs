//! Contract for game-defined effects.

use bones_engine_messages::gfx::{DrawRect, DrawSprite};
use bones_engine_messages::tick::PhaseKind;
use serde_json::Value;

/// Commands contributed by an effect to the frame.
#[derive(Default)]
pub struct DrawList {
    /// Rectangle commands, including screen-space rectangles.
    pub rectangles: Vec<DrawRect>,
    /// World-space sprite commands.
    pub sprites: Vec<DrawSprite>,
}

/// One configured, independently running effect.
pub trait Effect: Send {
    /// Configures and starts the effect.
    fn start(&mut self, params: &Value) -> Result<(), String>;
    /// Advances the effect; false means it has finished.
    fn tick(&mut self, dt: f32) -> bool;
    /// Adds this frame's draw commands.
    fn draw(&self, out: &mut DrawList);
    /// The frame phase in which this effect advances.
    fn phase(&self) -> PhaseKind {
        PhaseKind::Presentation
    }
}

/// Creates independent effect instances.
pub type EffectFactory = Box<dyn Fn() -> Box<dyn Effect> + Send + Sync>;
