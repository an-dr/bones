//! docs/user-guide/game-engine/input.md

use bones_kernel::bus::{Envelope, Handler};
use bones_kernel::game_engine::GameEngine;
use bones_kernel::input_actions::InputActions;
use bones_kernel::messages::{DecodeMessage, Message};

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
        use bones_kernel::messages::actions::Pressed;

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
