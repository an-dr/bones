//! Snippets of Docs: Areas

use bones_engine::bus::{Envelope, Handler};
use bones_engine::messages::game_area::Reward;
use bones_engine::messages::{DecodeMessage, Message};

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
