use serde::Deserialize;
use serde_json::{json, Value};

use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};

/// `{"action": "jump", "speed": 330, "buffer": 0.1, "coyote": 0.1, "cut": 0.4}`.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Params {
    action: String,
    /// Upward speed at take-off.
    speed: f32,
    /// How long before landing a press still counts.
    buffer: f32,
    /// How long after leaving the floor a jump is still allowed.
    coyote: f32,
    /// What is left of the rise when the action is let go early.
    cut: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            action: "jump".into(),
            speed: 330.0,
            buffer: 0.1,
            coyote: 0.1,
            cut: 0.4,
        }
    }
}

/// Jumps a character, forgiving a press a little early or late.
#[derive(Default)]
pub(crate) struct JumpBehaviour {
    params: Params,
    /// Time left in which the last press counts.
    wanted: f32,
    /// Time left in which the floor last stood on counts.
    footing: f32,
}

impl Behaviour for JumpBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.params = serde_json::from_value(params.clone()).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        // A window of `0` still covers the frame itself.
        const FRAME: f32 = 1e-4;
        self.wanted = (self.wanted - dt).max(0.0);
        self.footing = (self.footing - dt).max(0.0);
        if ctx.action_pressed(&self.params.action) {
            self.wanted = self.params.buffer.max(FRAME);
        }
        if ctx.contacts().floor {
            self.footing = self.params.coyote.max(FRAME);
        }
        if ctx.action_released(&self.params.action) {
            ctx.cut_rise(self.params.cut);
        }
        if ctx.is_busy() || self.wanted <= 0.0 || self.footing <= 0.0 {
            return;
        }
        self.wanted = 0.0;
        self.footing = 0.0;
        ctx.launch(-self.params.speed);
        ctx.emit("character.jumped", entity, json!({}));
    }

    fn priority(&self) -> i32 {
        79
    }
}
