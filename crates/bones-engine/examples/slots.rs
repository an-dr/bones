//! Two save slots in a menu, over the platformer's area: Escape opens it,
//! and the area module keeps the slots across sessions.
//!
//! Run with:
//! `cargo run -p bones-engine --example slots --features area,game-input,game-ui,devtools`

use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine::game_engine::area::Areas;
use bones_engine::game_engine::input::InputActions;
use bones_engine::game_engine::GameEngine;
use bones_engine::messages::actions::Pressed;
use bones_engine::messages::area::{LoadSlot, SaveSlot, Slots};
use bones_engine::messages::game_ui::{Action, Hide, Set, Show, Value};
use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};
use bones_engine::Kernel;

const NAME: &str = "slots";

const BINDINGS: &str = r#"{
    "move": {"left": ["A", "pad:DPadLeft"], "right": ["D", "pad:DPadRight"]},
    "jump": ["Space", "pad:South"], "dash": ["J", "pad:East"],
    "run": ["Left Shift", "pad:West"], "menu": ["Escape", "pad:Start"]
}"#;

const MENU: &str = r##"{
    "back": "close",
    "theme": {"text_size": 24, "button": {"background": "#2a3a4c", "padding": [8, 16], "focused": {"background": "#3d7f8a"}}},
    "root": {"type": "column", "width": "100%", "height": "100%", "background": "#101822e0",
             "align_items": "center", "justify": "center", "gap": 10, "children": [
        {"type": "label", "text": "Slot 1: {one}"},
        {"type": "row", "gap": 8, "children": [
            {"type": "button", "text": "Save 1", "action": "save:1"},
            {"type": "button", "text": "Load 1", "action": "load:1"}]},
        {"type": "label", "text": "Slot 2: {two}"},
        {"type": "row", "gap": 8, "children": [
            {"type": "button", "text": "Save 2", "action": "save:2"},
            {"type": "button", "text": "Load 2", "action": "load:2"}]},
        {"type": "button", "text": "Close", "action": "close"}
    ]}
}"##;

#[derive(Default)]
struct Menu {
    bus: Option<Bus>,
}

impl Menu {
    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.into(),
                sender: NAME.into(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }

    fn show_slots(&self, list: &str) {
        let slots: serde_json::Value = serde_json::from_str(list).unwrap_or_default();
        for (number, name) in [(1, "one"), (2, "two")] {
            let title = slots
                .as_array()
                .and_then(|all| all.iter().find(|slot| slot["slot"] == number))
                .and_then(|slot| slot["title"].as_str())
                .unwrap_or("empty");
            self.publish(&Set {
                screen: NAME,
                name,
                value: Value::Text(title),
            });
        }
    }
}

impl Handler for Menu {
    fn handle(&mut self, envelope: &Envelope) {
        let payload = envelope.payload.as_slice();
        match envelope.topic.as_str() {
            Slots::TOPIC => {
                if let Ok(slots) = Slots::decode(payload) {
                    self.show_slots(slots.list);
                }
            }
            Pressed::TOPIC => {
                if Pressed::decode(payload).is_ok_and(|pressed| pressed.action == "menu") {
                    self.publish(&Show {
                        screen: NAME,
                        document: MENU,
                    });
                }
            }
            Action::TOPIC => {
                let Ok(action) = Action::decode(payload) else {
                    return;
                };
                let (verb, slot) = action.action.split_once(':').unwrap_or((action.action, ""));
                match (verb, slot.parse()) {
                    ("save", Ok(slot)) => self.publish(&SaveSlot { slot, data: "" }),
                    ("load", Ok(slot)) => self.publish(&LoadSlot { slot }),
                    _ => self.publish(&Hide { screen: NAME }),
                }
            }
            _ => {}
        }
    }
}

impl Module for Menu {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned();
        for topic in [Slots::TOPIC, Pressed::TOPIC, Action::TOPIC] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let areas = Areas::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/platformer/areas"
    ))
    .controller(NAME)
    .start("hills");
    let engine = GameEngine::new()
        .actions(InputActions::new(BINDINGS)?)
        .areas(areas)
        .ui();
    // The menu listens first, so it hears the slots announced at start.
    Kernel::new()
        .window("Save slots", 1280, 720)
        .offscreen_from_env("BONES_OFFSCREEN")
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .module(Menu::default())
        .game_engine(engine)
        .run()?;
    Ok(())
}
