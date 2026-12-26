use crate::infra::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine_messages::game_core::{EntityOp, EntityOpMessage};
use bones_engine_messages::states::{
    Changed, Entered, Exited, Pop, Push, Replace, Reset, PAUSE_EFFECTS, PAUSE_SOUND, PAUSE_WORLD,
};
use bones_engine_messages::{audio, effects, gameplay, DecodeMessage, EncodeMessage, Message};

use crate::modules::game_engine::states::{Change, Stack};

/// The bus endpoint and the sender of everything the module publishes.
const NAME: &str = "states";

/// The native module. It keeps the [`Stack`], announces its changes, and
/// pauses the engine's parts as the states in it ask.
#[derive(Default)]
pub struct States {
    stack: Stack,
    controller: Option<String>,
    paused: u8,
    bus: Option<Bus>,
}

impl States {
    /// An empty stack.
    pub fn new() -> Self {
        Self::default()
    }

    /// The only sender allowed to change the stack; anyone may by default.
    pub fn controller(mut self, name: impl Into<String>) -> Self {
        self.controller = Some(name.into());
        self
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

    /// Announces what changed and tells the parts whose pause changed.
    fn announce(&mut self, changes: Vec<Change>) {
        if changes.is_empty() {
            return;
        }
        for change in &changes {
            match change {
                Change::Exited(name) => self.publish(&Exited { name }),
                Change::Entered(name) => self.publish(&Entered { name }),
            }
        }
        let paused = self.stack.pauses();
        let turned = paused ^ std::mem::replace(&mut self.paused, paused);
        if turned & PAUSE_WORLD != 0 {
            let paused = paused & PAUSE_WORLD != 0;
            self.publish(&EntityOpMessage(EntityOp::SetPaused { paused }));
            self.publish(&gameplay::Pause { paused });
        }
        if turned & PAUSE_EFFECTS != 0 {
            self.publish(&effects::Pause {
                paused: paused & PAUSE_EFFECTS != 0,
            });
        }
        if turned & PAUSE_SOUND != 0 {
            self.publish(&audio::Pause {
                paused: paused & PAUSE_SOUND != 0,
            });
        }
        let stack: Vec<&str> = self.stack.names().collect();
        self.publish(&Changed {
            paused,
            stack: &stack.join("\n"),
        });
    }

    fn apply(&mut self, topic: &str, payload: &[u8]) -> Vec<Change> {
        match topic {
            Push::TOPIC => Push::decode(payload)
                .map(|state| self.stack.push(state.name, state.pauses))
                .unwrap_or_default(),
            Replace::TOPIC => Replace::decode(payload)
                .map(|state| self.stack.replace(state.name, state.pauses))
                .unwrap_or_default(),
            Reset::TOPIC => Reset::decode(payload)
                .map(|state| self.stack.reset(state.name, state.pauses))
                .unwrap_or_default(),
            Pop::TOPIC => Pop::decode(payload)
                .map(|state| self.stack.pop(state.name))
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }
}

impl Module for States {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = Some(
            ctx.get_service::<Bus>()
                .cloned()
                .ok_or("no Bus service available")?,
        );
        for topic in [Push::TOPIC, Replace::TOPIC, Reset::TOPIC, Pop::TOPIC] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for States {
    fn handle(&mut self, envelope: &Envelope) {
        if self
            .controller
            .as_ref()
            .is_some_and(|name| name != &envelope.sender)
        {
            eprintln!(
                "states: {} from {} ignored: another owns the stack",
                envelope.topic, envelope.sender
            );
            return;
        }
        let changes = self.apply(&envelope.topic, &envelope.payload);
        self.announce(changes);
    }
}

#[cfg(test)]
mod tests;
