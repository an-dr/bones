//! Snippets of Docs: Desktop capabilities

use bones_engine_messages::guest::bus;
use bones_engine_messages::DecodeMessage;

const MY_NAME: &str = "editor";

fn ask(payload: &[u8]) {
    // guide: ask
    use bones_engine_messages::os::{DialogAction, DialogRequest, Reply};

    bus::subscribe::<Reply>();
    bus::publish(&DialogRequest {
        request_id: 7,
        action: DialogAction::PickFile,
        value: "Open a level",
    });

    // in on_message, for os/reply:
    if let Ok(reply) = Reply::decode(payload) {
        if reply.requester == MY_NAME && reply.request_id == 7 && reply.accepted {
            let path = reply.value; // the chosen file
        }
    }
    // guide: end
}
