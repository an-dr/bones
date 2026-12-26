use bones_engine_messages::guest::bindings::bones::extension::host_api::{log, publish, Level};
use bones_engine_messages::guest::{bus, Guest};
use bones_engine_messages::tick::Tick;

const PUBLISHES_PER_TICK: u32 = 64;

struct Component;

impl Guest for Component {
    fn shutdown() {}

    fn init() {
        bus::subscribe::<Tick>();
        log(Level::Info, "publishes 64 messages on every tick");
    }

    fn on_tick(_dt: f32) {
        for sequence in 0..PUBLISHES_PER_TICK {
            publish("flood/message", &sequence.to_le_bytes());
        }
    }

    fn on_message(_topic: String, _sender: String, _payload: Vec<u8>) -> Option<Vec<u8>> {
        None
    }
}

bones_engine_messages::guest::export!(Component);
