use bones_engine_messages::guest::bindings::bones::extension::host_api::{log, Level};
use bones_engine_messages::guest::{bus, Guest};
use bones_engine_messages::tick::Tick;

struct Component;

impl Guest for Component {
    fn shutdown() {}

    fn init() {
        bus::subscribe::<Tick>();
        log(Level::Info, "init, about to hang on its first tick");
    }

    fn on_tick(_dt: f32) {
        // Deliberately never returns — proves the host's time budget
        // (ADR-007) traps and quarantines it instead of stalling the
        // engine forever. black_box keeps the optimizer from proving this
        // loop has no observable effect and eliminating it.
        let mut i: u64 = 0;
        loop {
            i = i.wrapping_add(1);
            std::hint::black_box(i);
        }
    }

    fn on_message(_topic: String, _sender: String, _payload: Vec<u8>) -> Option<Vec<u8>> {
        None
    }
}

bones_engine_messages::guest::export!(Component);
