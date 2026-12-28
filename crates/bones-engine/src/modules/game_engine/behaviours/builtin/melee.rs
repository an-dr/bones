use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};
use crate::modules::game_engine::behaviours::body::Mode;
use crate::modules::game_engine::behaviours::config::Melee;

/// A wind-up attack that lands partway through.
#[derive(Default)]
pub(crate) struct MeleeBehaviour {
    config: Option<Melee>,
    cooldown: f32,
    impact_pending: bool,
}

impl MeleeBehaviour {
    pub fn new(config: Melee) -> Self {
        Self {
            config: Some(config),
            ..Self::default()
        }
    }
}

impl Behaviour for MeleeBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        self.config = super::field("melee", params)?.melee;
        Ok(())
    }

    fn attach(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>) {
        if let Some(melee) = self.config {
            ctx.hold_within(melee.range);
        }
    }

    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        let Some(melee) = self.config else { return };
        self.cooldown = (self.cooldown - dt).max(0.0);
        if ctx.body.mode == Mode::Attack {
            let impact_left = melee.duration * (1.0 - melee.impact);
            if self.impact_pending && ctx.body.remaining <= impact_left {
                self.impact_pending = false;
                if let (Some(distance), Some((target, _))) = (ctx.target_distance(), ctx.target) {
                    if distance <= melee.hit_range {
                        ctx.damage(target, melee.damage);
                    }
                }
            }
        }
        if ctx.body.ended == Some(Mode::Attack) {
            self.cooldown = melee.cooldown;
        }
        if ctx.is_busy() {
            return;
        }
        if ctx
            .target_distance()
            .is_some_and(|distance| distance <= melee.range)
            && self.cooldown <= 0.0
        {
            self.impact_pending = true;
            ctx.begin_attack(melee.duration);
        }
    }

    fn on_hit(&mut self, _entity: u32, _ctx: &mut BehaviourCtx<'_>) {
        // Being struck cancels a wind-up.
        self.impact_pending = false;
        if let Some(melee) = self.config {
            self.cooldown = melee.cooldown;
        }
    }

    fn priority(&self) -> i32 {
        40
    }

    fn moves(&self) -> bool {
        true
    }
}
