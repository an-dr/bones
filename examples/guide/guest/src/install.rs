//! Snippets of Docs: Installing and updating

use bones_engine_messages::guest::bus;

fn update() {
    // guide: request
    use bones_engine_messages::deployment::{Action, Request};

    bus::publish(&Request {
        request_id: 1,
        action: Action::Check,
    });
    // deployment/result, id 1: Outcome::Available { version } → ask the player, then
    bus::publish(&Request {
        request_id: 2,
        action: Action::Stage,
    });
    // deployment/result, id 2: Outcome::Staged { version } → "restart to update"
    // guide: end
}
