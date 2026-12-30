//! The binding table and what its actions are doing.

use std::collections::{BTreeMap, BTreeSet};

use crate::modules::game_engine::input::action::DIRECTIONS;
use crate::modules::game_engine::input::{Action, Binding, Modifier};

/// How far an axis must move for its direction to count as held.
pub const AXIS_THRESHOLD: f32 = 0.5;

/// Stick movement this small is rest, for two-way actions.
pub const DEAD_ZONE: f32 = 0.2;

/// One raw input change.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Input {
    /// A key went down or up.
    Key(String, bool),
    /// A gamepad button went down or up.
    Pad(String, bool),
    /// A gamepad axis moved to a value in `-1..=1`.
    Axis(String, f32),
}

/// What the module publishes.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// The action started.
    Pressed(String),
    /// The action stopped.
    Released(String),
    /// A two-way action's vector changed.
    Axis(String, f32, f32),
    /// A capture bound the action to this binding.
    Bound(String, Binding),
}

/// One action's progress.
#[derive(Debug, Default)]
struct State {
    /// Any of its bindings is held.
    down: bool,
    /// It is on, as last announced.
    on: bool,
    /// Seconds since it last went down.
    age: f32,
    /// A first press that a second may still follow.
    primed: bool,
    vector: (f32, f32),
}

/// The binding table, what is held, and a pending capture.
#[derive(Debug, Default)]
pub struct Bindings {
    actions: BTreeMap<String, Action>,
    held: BTreeSet<Binding>,
    /// How far each stick direction is pushed past its dead zone.
    analog: BTreeMap<Binding, f32>,
    states: BTreeMap<String, State>,
    capture: Option<String>,
}

impl Bindings {
    /// Reads a JSON object from action name to an [`Action`].
    pub fn parse(json: &str) -> Result<BTreeMap<String, Action>, String> {
        let table: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(json).map_err(|err| err.to_string())?;
        table
            .into_iter()
            .map(|(name, value)| {
                let action = Action::from_json(&value).map_err(|err| format!("`{name}`: {err}"))?;
                Ok((name, action))
            })
            .collect()
    }

    /// The table as JSON, in the form [`Self::parse`] reads.
    pub fn to_json(&self) -> String {
        let table: BTreeMap<&str, serde_json::Value> = self
            .actions
            .iter()
            .map(|(name, action)| (name.as_str(), action.to_json()))
            .collect();
        serde_json::to_string(&table).expect("a map of values serialises")
    }

    /// The actions bound now.
    pub fn actions(&self) -> &BTreeMap<String, Action> {
        &self.actions
    }

    /// Replaces the table; actions no longer held are released.
    pub fn bind(&mut self, actions: BTreeMap<String, Action>) -> Vec<Event> {
        let mut events = Vec::new();
        for (name, state) in &self.states {
            if actions.get(name) == self.actions.get(name) {
                continue;
            }
            if state.on {
                events.push(Event::Released(name.clone()));
            }
            if state.vector != (0.0, 0.0) {
                events.push(Event::Axis(name.clone(), 0.0, 0.0));
            }
        }
        self.states
            .retain(|name, _| actions.get(name) == self.actions.get(name));
        self.actions = actions;
        events.extend(self.update());
        events
    }

    /// The next input that goes down binds to `action`; `move.left` names
    /// one direction of a two-way action.
    pub fn capture(&mut self, action: &str) {
        self.capture = Some(action.to_string());
    }

    /// Whether the action is on now.
    pub fn is_active(&self, action: &str) -> bool {
        self.states.get(action).is_some_and(|state| state.on)
    }

    /// A two-way action's vector now.
    pub fn vector(&self, action: &str) -> (f32, f32) {
        self.states
            .get(action)
            .map_or((0.0, 0.0), |state| state.vector)
    }

    fn rebind(&mut self, target: &str, binding: Binding) {
        if let Some((name, direction)) = target.rsplit_once('.') {
            let index = DIRECTIONS.iter().position(|known| *known == direction);
            if let (Some(Action::Axis(directions)), Some(index)) =
                (self.actions.get_mut(name), index)
            {
                directions[index] = vec![binding];
                return;
            }
        }
        let modifier = match self.actions.get(target) {
            Some(Action::Button { modifier, .. }) => *modifier,
            _ => None,
        };
        self.actions.insert(
            target.to_string(),
            Action::Button {
                bindings: vec![binding],
                modifier,
            },
        );
    }

    /// Applies one input change.
    pub fn input(&mut self, input: Input) -> Vec<Event> {
        let changes: Vec<(Binding, bool)> = match input {
            Input::Key(key, down) => vec![(Binding::Key(key), down)],
            Input::Pad(button, down) => vec![(Binding::Pad(button), down)],
            Input::Axis(axis, value) => [(true, value), (false, -value)]
                .into_iter()
                .map(|(positive, push)| {
                    let binding = Binding::Axis(axis.clone(), positive);
                    if push > DEAD_ZONE {
                        let strength = ((push - DEAD_ZONE) / (1.0 - DEAD_ZONE)).min(1.0);
                        self.analog.insert(binding.clone(), strength);
                    } else {
                        self.analog.remove(&binding);
                    }
                    (binding, push >= AXIS_THRESHOLD)
                })
                .collect(),
        };
        let mut events = Vec::new();
        for (binding, down) in changes {
            if down && !self.held.contains(&binding) {
                if let Some(action) = self.capture.take() {
                    self.analog.remove(&binding);
                    self.rebind(&action, binding.clone());
                    events.push(Event::Bound(action, binding));
                    // The captured input is not also a press.
                    continue;
                }
                self.held.insert(binding);
            } else if !down {
                self.held.remove(&binding);
            }
        }
        events.extend(self.update());
        events
    }

    /// Lets time pass, for holds and the gap between taps.
    pub fn tick(&mut self, dt: f32) -> Vec<Event> {
        let mut events = Vec::new();
        for (name, state) in &mut self.states {
            state.age += dt;
            let Some(Action::Button {
                modifier: Some(Modifier::Hold(time)),
                ..
            }) = self.actions.get(name)
            else {
                continue;
            };
            if state.down && !state.on && state.age >= *time {
                state.on = true;
                events.push(Event::Pressed(name.clone()));
            }
        }
        events
    }

    /// Releases everything held, as when a device goes away.
    pub fn release_all(&mut self) -> Vec<Event> {
        self.held.clear();
        self.analog.clear();
        self.update()
    }

    fn strength(&self, bindings: &[Binding]) -> f32 {
        bindings
            .iter()
            .map(|binding| match binding {
                Binding::Axis(..) => self.analog.get(binding).copied().unwrap_or(0.0),
                _ => f32::from(u8::from(self.held.contains(binding))),
            })
            .fold(0.0, f32::max)
    }

    /// Announces what changed, releases before presses.
    fn update(&mut self) -> Vec<Event> {
        let mut released = Vec::new();
        let mut started = Vec::new();
        let mut moved = Vec::new();
        for (name, action) in &self.actions {
            match action {
                Action::Axis([left, right, up, down]) => {
                    let x = self.strength(right) - self.strength(left);
                    let y = self.strength(down) - self.strength(up);
                    let length = x.hypot(y).max(1.0);
                    // Coarse enough that a resting stick stays quiet.
                    let round = |v: f32| (v / length * 100.0).round() / 100.0;
                    let vector = (round(x), round(y));
                    let state = self.states.entry(name.clone()).or_default();
                    if state.vector != vector {
                        state.vector = vector;
                        moved.push(Event::Axis(name.clone(), vector.0, vector.1));
                    }
                }
                Action::Button { bindings, modifier } => {
                    let down = bindings.iter().any(|binding| self.held.contains(binding));
                    let state = self.states.entry(name.clone()).or_default();
                    if down == state.down {
                        continue;
                    }
                    state.down = down;
                    let on = match modifier {
                        None => down,
                        // `tick` turns it on.
                        Some(Modifier::Hold(_)) => state.on && down,
                        Some(Modifier::Tap(time)) => {
                            if !down && state.age <= *time {
                                started.push(Event::Pressed(name.clone()));
                                started.push(Event::Released(name.clone()));
                            }
                            false
                        }
                        Some(Modifier::DoubleTap(time)) => {
                            let second = down && state.primed && state.age <= *time;
                            if down {
                                state.primed = !second;
                            }
                            second
                        }
                    };
                    if down {
                        state.age = 0.0;
                    }
                    if on != state.on {
                        state.on = on;
                        if on {
                            started.push(Event::Pressed(name.clone()));
                        } else {
                            released.push(Event::Released(name.clone()));
                        }
                    }
                }
            }
        }
        released.extend(started);
        released.extend(moved);
        released
    }
}

#[cfg(test)]
mod tests;
