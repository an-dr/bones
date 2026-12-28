//! Snippets of Docs: Input actions

use bones_engine::bus::{Envelope, Handler};
use bones_engine::game_engine::input::InputActions;
use bones_engine::game_engine::GameEngine;
use bones_engine::messages::{DecodeMessage, Message};

use crate::BINDINGS;

fn engine() -> Result<GameEngine, String> {
    // guide: actions
    let engine = GameEngine::new().actions(InputActions::new(BINDINGS)?);
    // guide: end
    Ok(engine)
}

struct Session;

impl Session {
    fn open_menu(&mut self) {}
}

impl Handler for Session {
    // guide: pressed
    fn handle(&mut self, envelope: &Envelope) {
        use bones_engine::messages::game_input::Pressed;

        if envelope.topic == Pressed::TOPIC
            && Pressed::decode(&envelope.payload).is_ok_and(|pressed| pressed.action == "menu")
        {
            self.open_menu();
        }
    }
    // guide: end
}

fn players() -> Result<InputActions, String> {
    // guide: players
    let actions = InputActions::new(BINDINGS)?
        .player(1, r#"{"device": "pad:1"}"#)?
        .player(2, r#"{"device": "pad:2"}"#)?;
    // guide: end
    Ok(actions)
}
