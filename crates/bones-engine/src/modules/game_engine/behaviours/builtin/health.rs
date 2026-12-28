use serde::Deserialize;
use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::{Behaviour, BehaviourCtx};
use crate::modules::game_engine::behaviours::config::ActorConfig;

/// `{"max", "rewards", "half", "hurt", "death"}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    max: u8,
    #[serde(default)]
    rewards: serde_json::Map<String, Value>,
    #[serde(default)]
    half: Option<[f32; 2]>,
    #[serde(default)]
    hurt: f32,
    #[serde(default)]
    death: f32,
}

/// Makes the entity take hits, as the actor format's health fields do. The
/// `hurt` and `death` states it enters are the host's built-in lifecycle.
#[derive(Default)]
pub(crate) struct HealthBehaviour {
    config: Option<ActorConfig>,
}

impl Behaviour for HealthBehaviour {
    fn configure(&mut self, params: &Value) -> Result<(), String> {
        let params: Params =
            serde_json::from_value(params.clone()).map_err(|err| err.to_string())?;
        let mut actor = serde_json::json!({
            "health": params.max,
            "rewards": params.rewards,
            "hurt": params.hurt,
            "death": params.death,
        });
        if let Some(half) = params.half {
            actor["half"] = serde_json::json!(half);
        }
        self.config = Some(ActorConfig::parse(&actor.to_string())?);
        Ok(())
    }

    fn attach(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>) {
        if let Some(config) = &self.config {
            ctx.body.declare(config);
        }
    }

    fn tick(&mut self, _entity: u32, _ctx: &mut BehaviourCtx<'_>, _dt: f32) {}

    fn priority(&self) -> i32 {
        100
    }
}
