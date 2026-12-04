//! The binding table and which actions are held.

use std::collections::{BTreeMap, BTreeSet};

/// One input an action can be bound to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Binding {
    /// A key, by its `input/key-down` name.
    Key(String),
    /// A gamepad button, by its `input/gamepad-button-down` name.
    Pad(String),
    /// One direction of a gamepad axis: `true` is the positive side.
    Axis(String, bool),
}

/// How far an axis must move for its direction to count as held.
pub const AXIS_THRESHOLD: f32 = 0.5;

impl Binding {
    /// Reads `Space`, `pad:a`, or `axis:leftx:-`.
    pub fn parse(text: &str) -> Result<Self, String> {
        if let Some(button) = text.strip_prefix("pad:") {
            if button.is_empty() {
                return Err(format!("`{text}` names no button"));
            }
            return Ok(Self::Pad(button.to_string()));
        }
        if let Some(rest) = text.strip_prefix("axis:") {
            let (axis, sign) = rest
                .rsplit_once(':')
                .ok_or_else(|| format!("`{text}` needs a direction, `:+` or `:-`"))?;
            let positive = match sign {
                "+" => true,
                "-" => false,
                _ => return Err(format!("`{text}`: the direction is `+` or `-`")),
            };
            if axis.is_empty() {
                return Err(format!("`{text}` names no axis"));
            }
            return Ok(Self::Axis(axis.to_string(), positive));
        }
        if text.is_empty() {
            return Err("an empty binding".to_string());
        }
        Ok(Self::Key(text.to_string()))
    }

    /// The text form [`Self::parse`] reads.
    pub fn text(&self) -> String {
        match self {
            Self::Key(key) => key.clone(),
            Self::Pad(button) => format!("pad:{button}"),
            Self::Axis(axis, true) => format!("axis:{axis}:+"),
            Self::Axis(axis, false) => format!("axis:{axis}:-"),
        }
    }
}

/// One raw input change.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// A key went down or up.
    Key(String, bool),
    /// A gamepad button went down or up.
    Pad(String, bool),
    /// A gamepad axis moved to a value in `-1..=1`.
    Axis(String, f32),
}

/// What the module publishes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The action started.
    Pressed(String),
    /// The action stopped.
    Released(String),
    /// A capture bound the action to this binding.
    Bound(String, Binding),
}

/// The binding table, what is held, and a pending capture.
#[derive(Debug, Default)]
pub struct Bindings {
    actions: BTreeMap<String, Vec<Binding>>,
    held: BTreeSet<Binding>,
    active: BTreeSet<String>,
    capture: Option<String>,
}

impl Bindings {
    /// Reads a JSON object from action name to a list of bindings.
    pub fn parse(json: &str) -> Result<BTreeMap<String, Vec<Binding>>, String> {
        let table: BTreeMap<String, Vec<String>> =
            serde_json::from_str(json).map_err(|err| err.to_string())?;
        table
            .into_iter()
            .map(|(action, bindings)| {
                let bindings = bindings
                    .iter()
                    .map(|text| Binding::parse(text))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|err| format!("`{action}`: {err}"))?;
                Ok((action, bindings))
            })
            .collect()
    }

    /// The table as JSON, in the form [`Self::parse`] reads.
    pub fn to_json(&self) -> String {
        let table: BTreeMap<&str, Vec<String>> = self
            .actions
            .iter()
            .map(|(action, bindings)| {
                (
                    action.as_str(),
                    bindings.iter().map(Binding::text).collect(),
                )
            })
            .collect();
        serde_json::to_string(&table).expect("a map of strings serialises")
    }

    /// Replaces the table; actions no longer held are released.
    pub fn bind(&mut self, actions: BTreeMap<String, Vec<Binding>>) -> Vec<Event> {
        self.actions = actions;
        self.update()
    }

    /// The next input that goes down binds to `action`.
    pub fn capture(&mut self, action: &str) {
        self.capture = Some(action.to_string());
    }

    /// Whether the action is held now.
    pub fn is_active(&self, action: &str) -> bool {
        self.active.contains(action)
    }

    /// Applies one input change.
    pub fn input(&mut self, input: Input) -> Vec<Event> {
        let changes: Vec<(Binding, bool)> = match input {
            Input::Key(key, down) => vec![(Binding::Key(key), down)],
            Input::Pad(button, down) => vec![(Binding::Pad(button), down)],
            Input::Axis(axis, value) => vec![
                (Binding::Axis(axis.clone(), true), value >= AXIS_THRESHOLD),
                (Binding::Axis(axis, false), value <= -AXIS_THRESHOLD),
            ],
        };
        let mut events = Vec::new();
        for (binding, down) in changes {
            if down && !self.held.contains(&binding) {
                if let Some(action) = self.capture.take() {
                    self.actions.insert(action.clone(), vec![binding.clone()]);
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

    /// Releases everything held, as when the window loses focus.
    pub fn release_all(&mut self) -> Vec<Event> {
        self.held.clear();
        self.update()
    }

    fn update(&mut self) -> Vec<Event> {
        let now: BTreeSet<String> = self
            .actions
            .iter()
            .filter(|(_, bindings)| bindings.iter().any(|binding| self.held.contains(binding)))
            .map(|(action, _)| action.clone())
            .collect();
        let mut events: Vec<Event> = self
            .active
            .difference(&now)
            .map(|action| Event::Released(action.clone()))
            .collect();
        events.extend(
            now.difference(&self.active)
                .map(|action| Event::Pressed(action.clone())),
        );
        self.active = now;
        events
    }
}

#[cfg(test)]
mod tests;
