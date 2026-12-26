//! docs/user-guide/game-engine/area.md

use bones_engine_messages::guest::bus;

fn slots() {
    // guide: slots
    use bones_engine_messages::area::{LoadSlot, SaveSlot};

    bus::publish(&SaveSlot {
        slot: 1,
        data: r#"{"coins": 12}"#,
    });
    bus::publish(&LoadSlot { slot: 1 });
    // guide: end
}
