use serde::Deserialize;
use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};

/// `{"near": 120, "far": 160}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    near: f32,
    #[serde(default)]
    far: Option<f32>,
}

/// Announces the target coming within `near` as `target.near`, and leaving
/// `far` (default `near`) as `target.far`.
#[derive(Default)]
pub(crate) struct SenseBehaviour {
    params: Option<Params>,
    close: bool,
}

impl Behaviour for SenseBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        let params: Params =
            serde_json::from_value(params.clone()).map_err(|error| error.to_string())?;
        let far = params.far.unwrap_or(params.near);
        if !(params.near > 0.0 && far >= params.near) {
            return Err("`near` must be above 0, and `far` at least `near`".into());
        }
        self.params = Some(params);
        Ok(())
    }

    fn tick(&mut self, entity: u32, ctx: &mut BehaviourCtx<'_>, _dt: f32) {
        let Some(params) = &self.params else { return };
        let distance = ctx.target_distance().unwrap_or(f32::INFINITY);
        let limit = if self.close {
            params.far.unwrap_or(params.near)
        } else {
            params.near
        };
        let close = distance <= limit;
        if close != self.close {
            self.close = close;
            let target = ctx.target.map_or(0, |(id, _)| id);
            let name = if close { "target.near" } else { "target.far" };
            ctx.emit(name, entity, serde_json::json!({ "target": target }));
        }
    }

    fn priority(&self) -> i32 {
        95
    }
}
