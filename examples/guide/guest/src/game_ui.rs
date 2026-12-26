//! docs/user-guide/game-engine/game-ui.md

use bones_engine_messages::game_ui::{Set, Value};
use bones_engine_messages::guest::bus;
use bones_engine_messages::DecodeMessage;

const MY_NAME: &str = "session";
const PAUSE: &str = r#"{"root": {"type": "button", "text": "Resume", "action": "resume"}}"#;

fn show(payload: &[u8]) {
    // guide: show
    use bones_engine_messages::game_ui::{Action, Set, Show, Value};

    bus::subscribe::<Action>();
    bus::publish(&Show {
        screen: "pause",
        document: PAUSE,
    });
    bus::publish(&Set {
        screen: "pause",
        name: "lives",
        value: Value::Number(3.0),
    });

    // in on_message, for game-ui/action:
    if let Ok(action) = Action::decode(payload) {
        if action.owner == MY_NAME && action.screen == "pause" {
            match action.action {
                "resume" => {}
                "quit" => {}
                _ => {}
            }
        }
    }
    // guide: end
}

fn list() {
    // guide: list
    bus::publish(&Set {
        screen: "quests",
        name: "quests",
        value: Value::List(r#"[{"title": "Find the key"}, {"title": "Open the gate"}]"#),
    });
    // guide: end
}
