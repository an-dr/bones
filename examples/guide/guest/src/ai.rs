//! Snippets of Docs: AI support

use bones_engine_messages::guest::bus;
use bones_engine_messages::DecodeMessage;

const MY_NAME: &str = "settings";

fn install(payload: &[u8]) {
    // guide: install
    use bones_engine_messages::ai::{Request, Result as AiResult};

    bus::subscribe::<AiResult>();
    bus::publish(&Request {
        request_id: 1,
        request: r#"{"action": "install", "plugins": ["my-app"], "targets": ["claude"]}"#,
    });

    // in on_message, for ai/result:
    if let Ok(answer) = AiResult::decode(payload) {
        if answer.requester == MY_NAME && answer.request_id == 1 {
            let json = answer.result; // {"changed": [...]} or {"error": "..."}
        }
    }
    // guide: end
}
