//! docs/user-guide/app/audio.md

use bones_engine_messages::guest::bus;

fn play() {
    // guide: play
    use bones_engine_messages::audio::{LoadSound, PlaySound};

    bus::publish(&LoadSound {
        id: 1,
        bytes: include_bytes!("hit.wav"),
    });
    bus::publish(&PlaySound { id: 1, volume: 0.8 });
    // guide: end
}
