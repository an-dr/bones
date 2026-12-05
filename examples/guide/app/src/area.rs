//! docs/user-guide/game-engine/area.md

use bones_kernel::bus::{Envelope, Handler};
use bones_kernel::messages::area::Reward;
use bones_kernel::messages::{DecodeMessage, Message};

struct Wallet {
    coins: u32,
}

impl Handler for Wallet {
    fn handle(&mut self, envelope: &Envelope) {
        // guide: reward
        if envelope.topic == Reward::TOPIC {
            if let Ok(reward) = Reward::decode(&envelope.payload) {
                if reward.kind == "coins" {
                    self.coins += reward.amount;
                }
            }
        }
        // guide: end
    }
}
