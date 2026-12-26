//! docs/user-guide/game-engine/effects.md

use bones_engine_messages::guest::bus;

fn built_in() {
    // guide: built-in
    use bones_engine_messages::effects::{Fade, Particles};

    // Black at once, then fade it out over half a second.
    bus::publish(&Fade {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
        duration: 0.0,
    });
    bus::publish(&Fade {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
        duration: 0.5,
    });

    // Fourteen green sparks flying out from (300, 200).
    bus::publish(&Particles {
        x: 300.0,
        y: 200.0,
        count: 14,
        speed: 90.0,
        life: 0.45,
        size: 4.0,
        r: 150,
        g: 230,
        b: 140,
        a: 255,
    });
    // guide: end
}

fn play() {
    // guide: play
    use bones_engine_messages::effects::Play;

    bus::publish(&Play {
        name: "flash",
        id: 1,
        params: r#"{"duration": 0.2}"#,
    });
    // guide: end
}
