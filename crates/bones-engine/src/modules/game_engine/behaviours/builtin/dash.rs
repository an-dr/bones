use serde::Deserialize;
use serde_json::{json, Value};

use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};

/// `{"action": "dash", "speed": 380, "duration": 0.18, "cooldown": 0.5,
/// "axis": "move", "left": "move_left", "right": "move_right"}`.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Params {
    action: String,
    speed: f32,
    duration: f32,
    cooldown: f32,
    left: String,
    right: String,
    axis: String,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            action: "dash".into(),
            speed: 380.0,
            duration: 0.18,
            cooldown: 0.5,
            left: "move_left".into(),
            right: "move_right".into(),
            axis: "move".into(),
        }
    }
}

/// A short burst of speed the way the entity last faced, level in the air.
#[derive(Default)]
pub(crate) struct DashBehaviour {
    params: Params,
    /// `-1` or `1`; `0` until a movement action is held, which is right.
    facing: f32,
    left: f32,
    rest: f32,
}

impl Behaviour for DashBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.params = serde_json::from_value(params.clone()).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let stick = ctx.action_axis(&self.params.axis).0;
        if ctx.action_held(&self.params.left) || stick < 0.0 {
            self.facing = -1.0;
        } else if ctx.action_held(&self.params.right) || stick > 0.0 {
            self.facing = 1.0;
        }
        self.rest = (self.rest - dt).max(0.0);
        if ctx.action_pressed(&self.params.action) && self.rest <= 0.0 && !ctx.is_busy() {
            self.left = self.params.duration;
            self.rest = self.params.duration + self.params.cooldown;
            ctx.emit("character.dashed", entity, json!({}));
        }
        if self.left <= 0.0 {
            return;
        }
        self.left -= dt;
        let way = if self.facing < 0.0 { -1.0 } else { 1.0 };
        // Level flight: gravity adds from nothing again each frame.
        ctx.launch(0.0);
        ctx.propose_velocity(VelocityProposal {
            priority: 20,
            vx: way * self.params.speed,
            vy: 0.0,
        });
    }

    fn priority(&self) -> i32 {
        78
    }

    fn moves(&self) -> bool {
        true
    }
}
