use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};
use crate::modules::game_engine::behaviours::config::Patrol;

const PRIORITY: i32 = -30;

/// Walks a loop of points while nothing else moves the entity.
#[derive(Default)]
pub(crate) struct PatrolBehaviour {
    config: Option<Patrol>,
    index: usize,
    wait: f32,
}

impl PatrolBehaviour {
    pub fn new(config: Patrol) -> Self {
        Self {
            config: Some(config),
            ..Self::default()
        }
    }
}

impl Behaviour for PatrolBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.config = super::field("patrol", params)?.patrol;
        Ok(())
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let Some(patrol) = &self.config else { return };
        let Some(at) = ctx.position else { return };
        if ctx.is_busy() || ctx.movement_claimed(PRIORITY) {
            return;
        }
        let mut velocity = (0.0, 0.0);
        if self.wait > 0.0 {
            self.wait = (self.wait - dt).max(0.0);
        } else {
            let index = self.index % patrol.points.len();
            let [x, y] = patrol.points[index];
            let near = (x - at.0).powi(2) + (y - at.1).powi(2)
                <= (patrol.speed * dt.max(1.0 / 60.0)).powi(2) + 1.0;
            if near {
                self.index = (index + 1) % patrol.points.len();
                self.wait = patrol.wait;
            } else {
                velocity = ctx.steer((x, y), patrol.speed);
            }
        }
        ctx.propose_velocity(VelocityProposal {
            priority: PRIORITY,
            vx: velocity.0,
            vy: velocity.1,
        });
    }

    fn priority(&self) -> i32 {
        PRIORITY
    }

    fn moves(&self) -> bool {
        true
    }
}
