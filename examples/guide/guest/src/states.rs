//! Snippets of Docs: Game states

use bones_engine_messages::guest::bus;

fn flow() {
    // guide: flow
    use bones_engine_messages::game_states::{
        Pop, Push, Reset, PAUSE_EFFECTS, PAUSE_SOUND, PAUSE_WORLD,
    };

    bus::publish(&Reset {
        pauses: PAUSE_WORLD,
        name: "title",
    }); // the world waits behind the title
    bus::publish(&Reset {
        pauses: 0,
        name: "play",
    }); // playing
    bus::publish(&Push {
        pauses: PAUSE_WORLD | PAUSE_EFFECTS | PAUSE_SOUND,
        name: "pause",
    });
    bus::publish(&Pop { name: "pause" }); // back to playing

    // guide: end
}
