use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};
use crate::modules::game_engine::behaviours::config::Chase;

const PRIORITY: i32 = -20;

/// Walks toward the target while it is near.
#[derive(Default)]
pub(crate) struct ChaseBehaviour {
    config: Option<Chase>,
}

impl ChaseBehaviour {
    pub fn new(config: Chase) -> Self {
        Self {
            config: Some(config),
        }
    }
}

impl Behaviour for ChaseBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.config = super::field("chase", params)?.chase;
        Ok(())
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, _dt: f32) {
        let Some(chase) = self.config else { return };
        if ctx.is_busy() {
            return;
        }
        let (Some((_, goal)), Some(distance)) = (ctx.target, ctx.target_distance()) else {
            return;
        };
        if distance > chase.awareness {
            return;
        }
        let close = ctx.held_range().is_some_and(|range| distance <= range);
        let (vx, vy) = if close || distance <= chase.stop.max(f32::EPSILON) {
            (0.0, 0.0)
        } else {
            ctx.steer(goal, chase.speed)
        };
        ctx.propose_velocity(VelocityProposal {
            priority: PRIORITY,
            vx,
            vy,
        });
    }

    fn priority(&self) -> i32 {
        PRIORITY
    }

    fn moves(&self) -> bool {
        true
    }
}
