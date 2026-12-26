//! The last game events, kept so a question asked later still finds them.

use std::collections::VecDeque;

use serde_json::{json, Value};

/// How many events are kept.
const KEPT: usize = 200;

#[derive(Default)]
pub(crate) struct Trace {
    /// Seconds since the start.
    pub now: f32,
    events: VecDeque<(f32, u32, String, Value)>,
}

impl Trace {
    pub fn record(&mut self, entity: u32, name: &str, data: Value) {
        if self.events.len() == KEPT {
            self.events.pop_front();
        }
        self.events
            .push_back((self.now, entity, name.to_owned(), data));
    }

    /// An entity's events, or every one when `entity` is 0, oldest first.
    pub fn of(&self, entity: u32) -> Value {
        self.events
            .iter()
            .filter(|(_, id, ..)| entity == 0 || *id == entity)
            .map(|(at, id, name, data)| json!({"at": at, "entity": id, "name": name, "data": data}))
            .collect()
    }
}

#[cfg(test)]
mod tests;
