use serde::Deserialize;
use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::BehaviourCtx;

/// A transition taken while everything it names holds: the target's
/// distance, or a value of one of the entity's components. `health` reads
/// the health left.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Condition {
    pub to: String,
    #[serde(default)]
    near: Option<f32>,
    #[serde(default)]
    far: Option<f32>,
    #[serde(default)]
    component: Option<String>,
    #[serde(default)]
    field: Option<String>,
    #[serde(default)]
    equals: Option<Value>,
    #[serde(default)]
    at_least: Option<f64>,
    #[serde(default)]
    at_most: Option<f64>,
}

impl Condition {
    /// Refuses a condition that names nothing to test.
    pub fn check(&self) -> Result<(), String> {
        let compares = self.equals.is_some() || self.at_least.is_some() || self.at_most.is_some();
        if self.component.is_some() != compares {
            return Err("`component` needs `equals`, `at_least`, or `at_most`, and they it".into());
        }
        if self.near.is_none() && self.far.is_none() && self.component.is_none() {
            return Err("a `when` entry needs `near`, `far`, or `component`".into());
        }
        Ok(())
    }

    pub fn holds(&self, ctx: &BehaviourCtx<'_>) -> bool {
        let distance = ctx.target_distance().unwrap_or(f32::INFINITY);
        if self.near.is_some_and(|near| distance > near)
            || self.far.is_some_and(|far| distance <= far)
        {
            return false;
        }
        let Some(component) = &self.component else {
            return true;
        };
        let value = if component == "health" {
            ctx.health().map(Value::from)
        } else {
            ctx.component(ctx.entity, component)
        };
        let value = match (&self.field, value) {
            (Some(field), Some(value)) => value.get(field).cloned(),
            (None, value) => value,
            (Some(_), None) => None,
        };
        let Some(value) = value else { return false };
        let number = value.as_f64();
        self.equals
            .as_ref()
            .is_none_or(|wanted| *wanted == value || number.is_some() && wanted.as_f64() == number)
            && self
                .at_least
                .is_none_or(|least| number.is_some_and(|n| n >= least))
            && self
                .at_most
                .is_none_or(|most| number.is_some_and(|n| n <= most))
    }
}
