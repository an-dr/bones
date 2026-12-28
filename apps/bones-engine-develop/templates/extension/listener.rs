//! An extension beside a web page. The page covers the whole window, so this
//! shows nothing: it hears what the page sends and counts it in the log.

use std::cell::Cell;

use bones_engine_messages::guest::bindings::bones::extension::host_api::{log, Level};
use bones_engine_messages::guest::{bus, Guest, Inbound};
use bones_engine_messages::web::PageMessage;

thread_local! {
    static HEARD: Cell<u32> = const { Cell::new(0) };
}

struct Component;

impl Guest for Component {
    fn init() {
        bus::subscribe::<PageMessage>();
        log(Level::Info, "ready");
    }

    fn shutdown() {}

    fn on_tick(_dt: f32) {}

    fn on_message(topic: String, _sender: String, payload: Vec<u8>) -> Option<Vec<u8>> {
        match Inbound::decode(&topic, &payload) {
            Ok(Inbound::PageMessage(message)) => {
                HEARD.set(HEARD.get() + 1);
                log(
                    Level::Info,
                    &format!("message {} from the page: {}", HEARD.get(), message.json),
                );
            }
            Ok(_) => {}
            Err(error) => log(Level::Warn, &format!("bad {topic}: {error}")),
        }
        None
    }
}

bones_engine_messages::guest::export!(Component);
