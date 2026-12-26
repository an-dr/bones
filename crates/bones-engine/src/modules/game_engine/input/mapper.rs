//! The shared table and each local player's, fed from their devices.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::modules::game_engine::input::{Action, Bindings, Device, Event, Input};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerConfig {
    device: String,
    bindings: Option<serde_json::Value>,
}

struct Player {
    device: Device,
    bindings: Bindings,
    /// Has a table of its own, and ignores changes to the shared one.
    own: bool,
}

/// Every action map: the shared one, which hears every device, and one per
/// local player, whose events are named `p<number>:<action>`.
#[derive(Default)]
pub struct Mapper {
    shared: Bindings,
    players: BTreeMap<u32, Player>,
    /// Connected gamepad ids by slot.
    pads: Vec<Option<u32>>,
}

fn scoped(player: u32, events: Vec<Event>) -> impl Iterator<Item = Event> {
    let name = move |action: String| format!("p{player}:{action}");
    events.into_iter().map(move |event| match event {
        Event::Pressed(action) => Event::Pressed(name(action)),
        Event::Released(action) => Event::Released(name(action)),
        Event::Axis(action, x, y) => Event::Axis(name(action), x, y),
        Event::Bound(action, binding) => Event::Bound(name(action), binding),
    })
}

/// `p2:jump` as `(2, "jump")`.
fn player_of(action: &str) -> Option<(u32, &str)> {
    let (player, action) = action.strip_prefix('p')?.split_once(':')?;
    Some((player.parse().ok()?, action))
}

impl Mapper {
    /// Replaces the shared table.
    pub fn bind(&mut self, actions: BTreeMap<String, Action>) -> Vec<Event> {
        let mut events = self.shared.bind(actions.clone());
        for (&number, player) in &mut self.players {
            if !player.own {
                events.extend(scoped(number, player.bindings.bind(actions.clone())));
            }
        }
        events
    }

    /// Adds, changes, or with an empty config removes a player.
    pub fn player(&mut self, number: u32, config: &str) -> Result<Vec<Event>, String> {
        if number == 0 {
            return Err("players are numbered from 1".into());
        }
        let parsed = if config.is_empty() {
            None
        } else {
            let config: PlayerConfig =
                serde_json::from_str(config).map_err(|error| error.to_string())?;
            let device = Device::parse(&config.device)?;
            let own = config
                .bindings
                .map(|table| Bindings::parse(&table.to_string()))
                .transpose()?;
            Some((device, own))
        };
        let mut events = Vec::new();
        if let Some(mut old) = self.players.remove(&number) {
            events.extend(scoped(number, old.bindings.bind(BTreeMap::new())));
        }
        if let Some((device, own)) = parsed {
            let mut bindings = Bindings::default();
            let is_own = own.is_some();
            let table = own.unwrap_or_else(|| self.shared.actions().clone());
            events.extend(scoped(number, bindings.bind(table)));
            self.players.insert(
                number,
                Player {
                    device,
                    bindings,
                    own: is_own,
                },
            );
        }
        Ok(events)
    }

    /// The next input binds to `action`; `p2:jump` takes it from player 2's
    /// device.
    pub fn capture(&mut self, action: &str) {
        if let Some((number, action)) = player_of(action) {
            if let Some(player) = self.players.get_mut(&number) {
                player.own = true;
                player.bindings.capture(action);
            }
            return;
        }
        self.shared.capture(action);
    }

    /// A gamepad's slot, from 1, giving it the first free one if new.
    pub fn connect(&mut self, pad: u32) -> usize {
        if let Some(index) = self.pads.iter().position(|&known| known == Some(pad)) {
            return index + 1;
        }
        if let Some(index) = self.pads.iter().position(Option::is_none) {
            self.pads[index] = Some(pad);
            return index + 1;
        }
        self.pads.push(Some(pad));
        self.pads.len()
    }

    /// Frees a gamepad's slot, letting go of what its player held.
    pub fn disconnect(&mut self, pad: u32) -> Vec<Event> {
        let Some(index) = self.pads.iter().position(|&known| known == Some(pad)) else {
            return Vec::new();
        };
        self.pads[index] = None;
        let mut events = Vec::new();
        for (&number, player) in &mut self.players {
            if player.device == Device::Pad(index + 1) {
                events.extend(scoped(number, player.bindings.release_all()));
            }
        }
        events
    }

    /// Applies one input change from the keyboard (`pad` is `None`) or a
    /// gamepad.
    pub fn input(&mut self, pad: Option<u32>, input: Input) -> Vec<Event> {
        let from = match pad {
            Some(pad) => Device::Pad(self.connect(pad)),
            None => Device::Keyboard,
        };
        let mut events = Vec::new();
        for (&number, player) in &mut self.players {
            if player.device == Device::Any || player.device == from {
                events.extend(scoped(number, player.bindings.input(input.clone())));
            }
        }
        // An input a player's capture took is nobody's press.
        if !events.iter().any(|e| matches!(e, Event::Bound(..))) {
            events.extend(self.shared.input(input));
        }
        events
    }

    /// Advances the time that holds and taps are measured by.
    pub fn tick(&mut self, dt: f32) -> Vec<Event> {
        let mut events = self.shared.tick(dt);
        for (&number, player) in &mut self.players {
            events.extend(scoped(number, player.bindings.tick(dt)));
        }
        events
    }
}

#[cfg(test)]
mod tests;
