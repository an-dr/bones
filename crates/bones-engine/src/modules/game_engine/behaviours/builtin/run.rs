use serde::Deserialize;
use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};

/// `{"speed": 120, "factor": 1.8, "action": "run", "axis": "move",
/// "left": "move_left", "right": "move_right", "up": "move_up", "down":
/// "move_down"}`.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Params {
    speed: f32,
    factor: f32,
    action: String,
    /// A two-way action, added to the four direction actions.
    axis: String,
    left: String,
    right: String,
    up: String,
    down: String,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            speed: 120.0,
            factor: 1.8,
            action: "run".into(),
            axis: "move".into(),
            left: "move_left".into(),
            right: "move_right".into(),
            up: "move_up".into(),
            down: "move_down".into(),
        }
    }
}

/// Walks by the movement actions, faster while the run action is held.
#[derive(Default)]
pub(crate) struct RunBehaviour {
    params: Params,
}

impl Behaviour for RunBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.params = serde_json::from_value(params.clone()).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, _dt: f32) {
        let p = &self.params;
        let axis = |negative: &str, positive: &str| {
            f32::from(u8::from(ctx.action_held(positive)))
                - f32::from(u8::from(ctx.action_held(negative)))
        };
        let stick = ctx.action_axis(&p.axis);
        let x = (axis(&p.left, &p.right) + stick.0).clamp(-1.0, 1.0);
        let y = (axis(&p.up, &p.down) + stick.1).clamp(-1.0, 1.0);
        let length = x.hypot(y).max(1.0);
        let speed = if ctx.action_held(&p.action) {
            p.speed * p.factor
        } else {
            p.speed
        };
        ctx.propose_velocity(VelocityProposal {
            priority: 0,
            vx: x / length * speed,
            vy: y / length * speed,
        });
    }

    fn priority(&self) -> i32 {
        80
    }

    fn moves(&self) -> bool {
        true
    }
}
