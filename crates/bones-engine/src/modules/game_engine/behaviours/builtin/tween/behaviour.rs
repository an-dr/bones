use bones_engine_messages::tick::PhaseKind;
use serde_json::Value;

use super::spec::Spec;
use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};
use crate::modules::game_engine::behaviours::builtin::one_or_many;

struct Running {
    spec: Spec,
    from: Option<Vec<f32>>,
    to: Vec<f32>,
    elapsed: f32,
    done: bool,
}

impl Running {
    fn advance(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        self.elapsed += dt;
        let time = self.elapsed - self.spec.delay;
        let from = self
            .from
            .get_or_insert_with(|| self.spec.property.rest(ctx.position))
            .clone();
        let passes = (time / self.spec.duration).max(0.0);
        let mut pass = passes.floor() as u32;
        let mut progress = passes.fract();
        if !self.spec.repeat.allows(pass) {
            self.done = true;
            // Rest exactly on the end the last pass reached.
            while pass > 0 && !self.spec.repeat.allows(pass) {
                pass -= 1;
            }
            progress = 1.0;
        }
        if self.spec.yoyo && pass % 2 == 1 {
            progress = 1.0 - progress;
        }
        let eased = self.spec.ease.apply(progress);
        let value: Vec<f32> = from
            .iter()
            .zip(&self.to)
            .map(|(from, to)| from + (to - from) * eased)
            .collect();
        let name = self.spec.name.as_deref();
        self.spec.property.write(entity, &value, name, ctx);
        if self.done {
            if let Some(name) = name {
                ctx.emit("tween.done", entity, serde_json::json!({ "name": name }));
            }
        }
    }
}

/// One or several tweens of an entity, all running together.
#[derive(Default)]
pub(crate) struct TweenBehaviour {
    tweens: Vec<Running>,
}

impl Behaviour for TweenBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        let specs: Vec<Spec> = one_or_many(params)?;
        self.tweens = specs
            .into_iter()
            .map(|spec| {
                let (from, to) = spec.ends()?;
                Ok(Running {
                    spec,
                    from,
                    to,
                    elapsed: 0.0,
                    done: false,
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        for tween in self.tweens.iter_mut().filter(|tween| !tween.done) {
            tween.advance(entity, ctx, dt);
        }
    }

    fn phase(&self) -> PhaseKind {
        PhaseKind::Presentation
    }
}
