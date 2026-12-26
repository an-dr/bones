//! The `actions` native module: runs [`Bindings`] on the bus.

use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use crate::infra::runner::read_tick_dt;
use bones_engine_messages::actions::{Axis, Bind, Bound, Capture, Player, Pressed, Released};
use bones_engine_messages::input::{
    GamepadAxis, GamepadButtonDown, GamepadButtonUp, GamepadConnected, GamepadDisconnected,
    KeyDown, KeyUp,
};
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use crate::modules::game_engine::input::{Bindings, Event, Input, Mapper};

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "actions";

/// The native module. Give it the starting bindings as JSON, from action
/// name to what drives it; `actions/bind` replaces them later.
pub struct InputActions {
    mapper: Mapper,
    bus: Option<Bus>,
}

impl InputActions {
    /// Starts with `json` as the bindings; a malformed table is refused.
    pub fn new(json: &str) -> Result<Self, String> {
        let mut mapper = Mapper::default();
        mapper.bind(Bindings::parse(json)?);
        Ok(Self { mapper, bus: None })
    }

    /// Adds a local player, as `actions/player` would.
    pub fn player(mut self, number: u32, config: &str) -> Result<Self, String> {
        self.mapper.player(number, config)?;
        Ok(self)
    }

    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.to_string(),
                sender: NAME.to_string(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }

    fn publish_events(&self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Pressed(action) => self.publish(&Pressed { action: &action }),
                Event::Released(action) => self.publish(&Released { action: &action }),
                Event::Axis(action, x, y) => self.publish(&Axis {
                    x,
                    y,
                    action: &action,
                }),
                Event::Bound(action, binding) => self.publish(&Bound {
                    action: &action,
                    binding: &binding.text(),
                }),
            }
        }
    }

    /// A raw input and the gamepad it came from, if one did.
    fn input(envelope: &Envelope) -> Option<(Option<u32>, Input)> {
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            KeyDown::TOPIC => KeyDown::decode(payload)
                .ok()
                .map(|key| (None, Input::Key(key.key.to_string(), true))),
            KeyUp::TOPIC => KeyUp::decode(payload)
                .ok()
                .map(|key| (None, Input::Key(key.key.to_string(), false))),
            GamepadButtonDown::TOPIC => GamepadButtonDown::decode(payload)
                .ok()
                .map(|pad| (Some(pad.id), Input::Pad(pad.button.to_string(), true))),
            GamepadButtonUp::TOPIC => GamepadButtonUp::decode(payload)
                .ok()
                .map(|pad| (Some(pad.id), Input::Pad(pad.button.to_string(), false))),
            GamepadAxis::TOPIC => GamepadAxis::decode(payload)
                .ok()
                .map(|pad| (Some(pad.id), Input::Axis(pad.axis.to_string(), pad.value))),
            _ => None,
        }
    }
}

impl Module for InputActions {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        for topic in [
            KeyDown::TOPIC,
            KeyUp::TOPIC,
            GamepadButtonDown::TOPIC,
            GamepadButtonUp::TOPIC,
            GamepadAxis::TOPIC,
            GamepadConnected::TOPIC,
            GamepadDisconnected::TOPIC,
            Player::TOPIC,
            "core/tick",
            Bind::TOPIC,
            Capture::TOPIC,
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for InputActions {
    fn handle(&mut self, envelope: &Envelope) {
        if let Some(dt) = read_tick_dt(envelope) {
            let events = self.mapper.tick(dt);
            self.publish_events(events);
            return;
        }
        let payload = envelope.payload.as_slice();
        let events = match envelope.topic.as_str() {
            Bind::TOPIC => {
                let Ok(bind) = Bind::decode(payload) else {
                    return;
                };
                match Bindings::parse(bind.bindings) {
                    Ok(table) => self.mapper.bind(table),
                    Err(err) => {
                        eprintln!("actions: bindings from {}: {err}", envelope.sender);
                        return;
                    }
                }
            }
            Player::TOPIC => {
                let Ok(player) = Player::decode(payload) else {
                    return;
                };
                match self.mapper.player(player.player, player.config) {
                    Ok(events) => events,
                    Err(err) => {
                        eprintln!("actions: player from {}: {err}", envelope.sender);
                        return;
                    }
                }
            }
            Capture::TOPIC => {
                if let Ok(capture) = Capture::decode(payload) {
                    self.mapper.capture(capture.action);
                }
                return;
            }
            GamepadConnected::TOPIC => {
                if let Ok(pad) = GamepadConnected::decode(payload) {
                    self.mapper.connect(pad.id);
                }
                return;
            }
            GamepadDisconnected::TOPIC => match GamepadDisconnected::decode(payload) {
                Ok(pad) => self.mapper.disconnect(pad.id),
                Err(_) => return,
            },
            _ => match Self::input(envelope) {
                Some((pad, input)) => self.mapper.input(pad, input),
                None => return,
            },
        };
        self.publish_events(events);
    }
}
