use std::collections::BTreeMap;

use serde::Deserialize;

use super::action::Action;
use super::condition::Condition;
use super::movement::Movement;
use super::strike::Strike;

/// One state of a machine. Every field is optional.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct State {
    /// The sprite state shown while here.
    pub animation: Option<String>,
    pub enter: Vec<Action>,
    pub exit: Vec<Action>,
    #[serde(rename = "move")]
    pub movement: Option<Movement>,
    pub strike: Option<Strike>,
    /// `"event:<name>"` to the state it leads to.
    pub on: BTreeMap<String, String>,
    /// Leaves for the state after so many seconds.
    pub after: Option<(f32, String)>,
    pub when: Vec<Condition>,
}
