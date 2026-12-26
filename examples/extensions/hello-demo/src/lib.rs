use bones_engine_messages::guest::bindings::bones::extension::host_api::{log, publish, Level};
use bones_engine_messages::guest::{bus, Guest};
use bones_engine_messages::tick::Tick;
use bones_engine_messages::window::CloseRequested;

struct Component;

impl Guest for Component {
    fn shutdown() {
        publish("hello/cleanup", b"complete");
        log(Level::Info, "shutdown");
    }

    fn init() {
        bus::subscribe::<Tick>();
        bus::subscribe::<CloseRequested>();
        log(Level::Info, "init");
    }

    fn on_tick(dt: f32) {
        log(Level::Debug, &format!("tick dt={dt}"));
    }

    fn on_message(topic: String, sender: String, _payload: Vec<u8>) -> Option<Vec<u8>> {
        log(Level::Debug, &format!("message on {topic} from {sender}"));
        publish("hello/received", topic.as_bytes());
        None
    }
}

bones_engine_messages::guest::export!(Component);
