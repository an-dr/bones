use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{
    Behaviour, BehaviourCtx, VelocityProposal,
};
use crate::modules::game_engine::behaviours::config::Flee;

const PRIORITY: i32 = -10;

/// Runs from the target when it is close, optionally only when hurt.
#[derive(Default)]
pub(crate) struct FleeBehaviour {
    config: Option<Flee>,
}

impl FleeBehaviour {
    pub fn new(config: Flee) -> Self {
        Self {
            config: Some(config),
        }
    }
}

impl Behaviour for FleeBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.config = super::field("flee", params)?.flee;
        Ok(())
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, _dt: f32) {
        let Some(flee) = self.config else { return };
        if ctx.is_busy() {
            return;
        }
        let (Some(at), Some((_, from)), Some(distance)) =
            (ctx.position, ctx.target, ctx.target_distance())
        else {
            return;
        };
        let hurt_enough = flee
            .health
            .is_none_or(|limit| ctx.health().is_some_and(|health| health <= limit));
        if !hurt_enough || distance >= flee.distance || distance <= f32::EPSILON {
            return;
        }
        let away = ((at.0 - from.0) / distance, (at.1 - from.1) / distance);
        let reach = ctx.margin() * 2.0;
        // Straight away, else, when cornered, along whichever axis is open.
        let (vx, vy) = [away, (away.0.signum(), 0.0), (0.0, away.1.signum())]
            .into_iter()
            .find(|side| {
                *side != (0.0, 0.0) && !ctx.blocked((at.0 + side.0 * reach, at.1 + side.1 * reach))
            })
            .map_or((0.0, 0.0), |side| {
                (side.0 * flee.speed, side.1 * flee.speed)
            });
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
