use serde::Deserialize;
use serde_json::Value;

use super::one_or_many;
use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};

/// `{"name": "spawn", "after": 2, "repeat": true}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    name: String,
    after: f32,
    #[serde(default)]
    repeat: bool,
}

struct Running {
    spec: Spec,
    elapsed: f32,
    done: bool,
}

/// One or several timers, each announcing `timer.<name>` about its entity.
#[derive(Default)]
pub(crate) struct TimerBehaviour {
    timers: Vec<Running>,
}

impl Behaviour for TimerBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        let specs: Vec<Spec> = one_or_many(params)?;
        for spec in &specs {
            let usable = spec.after.is_finite() && spec.after >= 0.0;
            if spec.name.is_empty() || !usable || spec.repeat && spec.after == 0.0 {
                return Err("a timer needs a `name` and `after` seconds, above 0 to repeat".into());
            }
        }
        self.timers = specs
            .into_iter()
            .map(|spec| Running {
                spec,
                elapsed: 0.0,
                done: false,
            })
            .collect();
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        for timer in self.timers.iter_mut().filter(|timer| !timer.done) {
            timer.elapsed += dt;
            if timer.elapsed < timer.spec.after {
                continue;
            }
            ctx.emit(
                format!("timer.{}", timer.spec.name),
                entity,
                Value::Object(Default::default()),
            );
            if timer.spec.repeat {
                // One firing per frame: a long frame does not queue a burst.
                timer.elapsed = (timer.elapsed - timer.spec.after).min(timer.spec.after);
            } else {
                timer.done = true;
            }
        }
    }

    // Ahead of state machines, so they hear a timer the frame it fires.
    fn priority(&self) -> i32 {
        98
    }
}
