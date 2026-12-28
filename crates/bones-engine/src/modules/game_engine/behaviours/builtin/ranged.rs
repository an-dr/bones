use serde_json::Value;

use crate::modules::game_engine::behaviours::actors::Shot;
use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};
use crate::modules::game_engine::behaviours::config::Ranged;

/// Shoots projectiles at the target when it is in range and in sight.
#[derive(Default)]
pub(crate) struct RangedBehaviour {
    config: Option<Ranged>,
    cooldown: f32,
}

impl RangedBehaviour {
    pub fn new(config: Ranged) -> Self {
        Self {
            config: Some(config),
            ..Self::default()
        }
    }
}

impl Behaviour for RangedBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.config = super::field("ranged", params)?.ranged;
        Ok(())
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let Some(ranged) = &self.config else { return };
        self.cooldown = (self.cooldown - dt).max(0.0);
        if ctx.is_busy() {
            return;
        }
        let (Some(at), Some((_, goal)), Some(distance)) =
            (ctx.position, ctx.target, ctx.target_distance())
        else {
            return;
        };
        if distance <= ranged.range
            && distance > f32::EPSILON
            && self.cooldown <= 0.0
            && ctx.clear_shot(goal)
        {
            self.cooldown = ranged.cooldown;
            let scale = ranged.speed / distance;
            ctx.shoot(Shot {
                velocity: ((goal.0 - at.0) * scale, (goal.1 - at.1) * scale),
                kind: ranged.kind.clone(),
                life: ranged.life,
                radius: ranged.radius,
                damage: ranged.damage,
            });
        }
    }

    fn priority(&self) -> i32 {
        50
    }
}
