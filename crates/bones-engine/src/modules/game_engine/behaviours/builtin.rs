//! The built-in behaviours: what the actor format configures, written on the
//! same [`crate::modules::game_engine::behaviours::Behaviour`] contract a game's own behaviours use.

mod character;
mod chase;
mod dash;
mod flee;
mod health;
mod jump;
mod melee;
mod patrol;
mod ranged;
mod run;
mod sense;
mod state_machine;
mod timer;
mod tween;

pub(crate) use character::CharacterBehaviour;
pub(crate) use chase::ChaseBehaviour;
pub(crate) use dash::DashBehaviour;
pub(crate) use flee::FleeBehaviour;
pub(crate) use health::HealthBehaviour;
pub(crate) use jump::JumpBehaviour;
pub(crate) use melee::MeleeBehaviour;
pub(crate) use patrol::PatrolBehaviour;
pub(crate) use ranged::RangedBehaviour;
pub(crate) use run::RunBehaviour;
pub(crate) use sense::SenseBehaviour;
pub(crate) use state_machine::StateMachineBehaviour;
pub(crate) use timer::TimerBehaviour;
pub(crate) use tween::TweenBehaviour;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::modules::game_engine::behaviours::behaviour::BehaviourFactory;
use crate::modules::game_engine::behaviours::config::ActorConfig;

/// Parses one field of the actor format given as a component of its own,
/// with the actor format's checks.
fn field(name: &str, params: &Value) -> Result<ActorConfig, String> {
    let mut actor = serde_json::Map::new();
    actor.insert(name.into(), params.clone());
    ActorConfig::parse(&Value::Object(actor).to_string())
}

/// Parses a component that holds one entry or an array of them.
fn one_or_many<T: DeserializeOwned>(params: &Value) -> Result<Vec<T>, String> {
    let entries = match params {
        Value::Array(entries) => entries.clone(),
        entry => vec![entry.clone()],
    };
    entries
        .into_iter()
        .map(|entry| serde_json::from_value(entry).map_err(|error| error.to_string()))
        .collect()
}

/// Every built-in behaviour, by component name.
pub(crate) fn factories() -> Vec<(&'static str, BehaviourFactory)> {
    vec![
        (
            "character",
            Box::new(|| Box::<CharacterBehaviour>::default()),
        ),
        ("chase", Box::new(|| Box::<ChaseBehaviour>::default())),
        ("dash", Box::new(|| Box::<DashBehaviour>::default())),
        ("jump", Box::new(|| Box::<JumpBehaviour>::default())),
        ("run", Box::new(|| Box::<RunBehaviour>::default())),
        ("flee", Box::new(|| Box::<FleeBehaviour>::default())),
        ("health", Box::new(|| Box::<HealthBehaviour>::default())),
        ("melee", Box::new(|| Box::<MeleeBehaviour>::default())),
        ("patrol", Box::new(|| Box::<PatrolBehaviour>::default())),
        ("ranged", Box::new(|| Box::<RangedBehaviour>::default())),
        ("sense", Box::new(|| Box::<SenseBehaviour>::default())),
        (
            "state_machine",
            Box::new(|| Box::<StateMachineBehaviour>::default()),
        ),
        ("timer", Box::new(|| Box::<TimerBehaviour>::default())),
        ("tween", Box::new(|| Box::<TweenBehaviour>::default())),
    ]
}
