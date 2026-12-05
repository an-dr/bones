//! docs/user-guide/game-engine/area.md

use bones_messages::guest::bus;

fn slots() {
    // guide: slots
    use bones_messages::area::{LoadSlot, SaveSlot};

    bus::publish(&SaveSlot {
        slot: 1,
        data: r#"{"coins": 12}"#,
    });
    bus::publish(&LoadSlot { slot: 1 });
    // guide: end
}
