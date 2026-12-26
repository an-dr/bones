//! docs/user-guide/app/drawing-and-input.md: a rectangle that follows the
//! arrow keys. `examples/guide/app/src/testing.rs` tests it.

// guide: rectangle
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

use bones_engine_messages::gfx::{Clear, DrawRect, DrawText, TextAlign};
use bones_engine_messages::guest::{bus, Guest, Inbound};
use bones_engine_messages::input::KeyDown;
use bones_engine_messages::tick::Tick;

static X: AtomicI32 = AtomicI32::new(100);

struct Extension;

impl Guest for Extension {
    fn init() {
        bus::subscribe::<Tick>();
        bus::subscribe::<KeyDown>();
    }

    fn on_message(topic: String, _sender: String, payload: Vec<u8>) -> Option<Vec<u8>> {
        if let Ok(Inbound::KeyDown(key)) = Inbound::decode(&topic, &payload) {
            let step = match key.key {
                "Left" => -10,
                "Right" => 10,
                _ => 0,
            };
            X.fetch_add(step, Relaxed);
        }
        None
    }

    fn on_tick(_dt: f32) {
        bus::publish(&Clear {
            r: 20,
            g: 20,
            b: 30,
            a: 255,
        });
        let x = X.load(Relaxed);
        bus::publish(&DrawRect {
            x,
            y: 200,
            w: 40,
            h: 40,
            filled: true,
            color: (240, 200, 80, 255),
            layer: 0,
            screen_space: false,
        });
        bus::publish(&DrawText {
            text: "arrows move",
            x: 10,
            y: 10,
            size: 16,
            color: (255, 255, 255, 255),
            layer: 1,
            screen_space: true,
            align: TextAlign::Left,
        });
    }

    fn shutdown() {}
}

bones_engine_messages::guest::export!(Extension);
// guide: end
