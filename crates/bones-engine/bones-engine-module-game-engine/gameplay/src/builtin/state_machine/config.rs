use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::state::State;

/// `{"initial": "idle", "states": {"idle": {...}}}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MachineConfig {
    pub initial: String,
    pub states: BTreeMap<String, State>,
}

impl MachineConfig {
    /// Parses a machine and checks that every transition leads somewhere.
    pub fn parse(params: &Value) -> Result<Self, String> {
        let config: Self =
            serde_json::from_value(params.clone()).map_err(|error| error.to_string())?;
        config.known(&config.initial, "initial")?;
        for (name, state) in &config.states {
            for (trigger, to) in &state.on {
                if trigger.strip_prefix("event:").is_none_or(str::is_empty) {
                    return Err(format!("state `{name}`: `{trigger}` is not `event:<name>`"));
                }
                config.known(to, name)?;
            }
            if let Some((seconds, to)) = &state.after {
                if seconds.is_nan() || *seconds < 0.0 {
                    return Err(format!(
                        "state `{name}`: `after` needs seconds of 0 or more"
                    ));
                }
                config.known(to, name)?;
            }
            for condition in &state.when {
                condition
                    .check()
                    .map_err(|error| format!("state `{name}`: {error}"))?;
                config.known(&condition.to, name)?;
            }
        }
        Ok(config)
    }

    fn known(&self, state: &str, from: &str) -> Result<(), String> {
        if self.states.contains_key(state) {
            Ok(())
        } else {
            Err(format!("`{from}` leads to unknown state `{state}`"))
        }
    }
}
