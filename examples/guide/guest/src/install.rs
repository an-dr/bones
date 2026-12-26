//! docs/user-guide/app/install.md

use bones_engine_messages::guest::bus;

fn update() {
    // guide: request
    use bones_engine_messages::install::{Action, Request};

    bus::publish(&Request {
        request_id: 1,
        action: Action::Check,
    });
    // install/result, id 1: Outcome::Available { version } → ask the player, then
    bus::publish(&Request {
        request_id: 2,
        action: Action::Stage,
    });
    // install/result, id 2: Outcome::Staged { version } → "restart to update"
    // guide: end
}
