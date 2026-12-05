//! docs/user-guide/game-engine/states.md

use bones_kernel::bus::{Envelope, Handler};
use bones_kernel::messages::states::Changed;
use bones_kernel::messages::{DecodeMessage, Message};

struct PauseMenu;

impl Handler for PauseMenu {
    fn handle(&mut self, envelope: &Envelope) {
        // guide: changed
        if envelope.topic == Changed::TOPIC {
            if let Ok(changed) = Changed::decode(&envelope.payload) {
                let top = changed.stack.lines().last().unwrap_or("");
                // show the pause menu when top == "pause", hide it otherwise
            }
        }
        // guide: end
    }
}
