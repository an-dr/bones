//! Snippets of Docs: Areas

use bones_engine_messages::guest::bus;

fn slots() {
    // guide: slots
    use bones_engine_messages::game_area::{LoadSlot, SaveSlot};

    bus::publish(&SaveSlot {
        slot: 1,
        data: r#"{"coins": 12}"#,
    });
    bus::publish(&LoadSlot { slot: 1 });
    // guide: end
}
