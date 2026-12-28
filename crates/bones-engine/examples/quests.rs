//! A name-entry screen and a scrolling quest log, in two languages: typing
//! into an input, a scroll container, a string table, a widget of the
//! example's own, and screens that slide in and out.
//!
//! Run with:
//! `cargo run -p bones-engine --example quests --features game-ui,devtools`

use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine::game_engine::ui::{Canvas, Rect, Widget};
use bones_engine::game_engine::GameEngine;
use bones_engine::messages::game_ui::{Action, Hide, Language, Set, Show, Strings, Value};
use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};
use bones_engine::Kernel;

const NAME: &str = "quests";

const THEME: &str = r##"{
    "theme": {"text_size": 22,
        "button": {"background": "#2a3a4c", "padding": [8, 16], "focused": {"background": "#3d7f8a"}}}
}"##;

const ENTRY: &str = r##"{
    "extends": "theme", "exit": {"duration": 0.25, "offset": [0, -60]},
    "root": {"type": "column", "width": "100%", "height": "100%", "background": "#101822",
             "align_items": "center", "justify": "center", "gap": 14, "children": [
        {"type": "label", "text": "{@ask}", "size": 28},
        {"type": "input", "value": "hero", "text": "{@placeholder}", "max": 16,
         "action": "name", "width": 320, "background": "#05090e"},
        {"type": "button", "text": "{@begin}", "action": "name:{hero}"}
    ]}
}"##;

const LOG: &str = r##"{
    "extends": "theme", "enter": {"duration": 0.3, "offset": [0, 80]},
    "root": {"type": "column", "width": "100%", "height": "100%", "background": "#101822",
             "align_items": "center", "justify": "center", "gap": 12, "children": [
        {"type": "label", "text": "{@title}", "size": 28},
        {"type": "scroll", "id": "log", "width": 520, "height": 220, "padding": 10, "gap": 8,
         "background": "#05090e", "children": [
            {"type": "list", "items": "quests", "template":
                {"type": "row", "gap": 12, "align_items": "center", "children": [
                    {"type": "stars", "params": {"count": "{item.stars}"}},
                    {"type": "label", "text": "{item.title}"}
                ]}}
        ]},
        {"type": "button", "text": "{@language}", "action": "language"}
    ]}
}"##;

const ENGLISH: &str = r#"{"ask": "What is your name?", "placeholder": "type here",
    "begin": "Begin", "title": "{hero}'s quests", "language": "Auf Deutsch"}"#;
const GERMAN: &str = r#"{"ask": "Wie heißt du?", "placeholder": "hier tippen",
    "begin": "Beginnen", "title": "Aufgaben von {hero}", "language": "In English"}"#;

const QUESTS: [(&str, u32); 9] = [
    ("Find the smith's hammer", 1),
    ("Cross the grass field", 1),
    ("Calm the slimes", 2),
    ("Read the ruined tablet", 2),
    ("Light the keep's braziers", 1),
    ("Bring herbs to the healer", 1),
    ("Open the northern gate", 3),
    ("Win the harvest race", 2),
    ("Face your own will", 3),
];

/// A quest's difficulty as up to three pips.
struct Stars;

impl Widget for Stars {
    fn measure(&self, _: &serde_json::Value) -> (f32, f32) {
        (48.0, 12.0)
    }

    fn draw(&self, params: &serde_json::Value, canvas: &mut Canvas<'_, '_>) {
        let count: u32 = params["count"]
            .as_str()
            .and_then(|count| count.parse().ok())
            .unwrap_or(0);
        for pip in 0..3 {
            let color = if pip < count { "#ffd35a" } else { "#33404f" };
            canvas.fill(Rect::new(pip as i32 * 18, 0, 12, 12), color);
        }
    }
}

#[derive(Default)]
struct Quests {
    bus: Option<Bus>,
    german: bool,
    shown: bool,
}

impl Quests {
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

    fn start(&self) {
        for (language, table) in [("en", ENGLISH), ("de", GERMAN)] {
            self.publish(&Strings { language, table });
        }
        self.publish(&Show {
            screen: "theme",
            document: THEME,
        });
        self.publish(&Show {
            screen: "entry",
            document: ENTRY,
        });
    }

    fn open_log(&self, hero: &str) {
        let list: Vec<serde_json::Value> = QUESTS
            .iter()
            .map(|(title, stars)| serde_json::json!({"title": title, "stars": stars}))
            .collect();
        for (name, value) in [
            ("hero", Value::Text(hero)),
            (
                "quests",
                Value::List(&serde_json::Value::Array(list).to_string()),
            ),
        ] {
            self.publish(&Set {
                screen: "log",
                name,
                value,
            });
        }
        self.publish(&Hide { screen: "entry" });
        self.publish(&Show {
            screen: "log",
            document: LOG,
        });
    }
}

impl Handler for Quests {
    fn handle(&mut self, envelope: &Envelope) {
        let Ok(action) = Action::decode(&envelope.payload) else {
            return;
        };
        if action.owner != NAME {
            return;
        }
        match action.action.split_once(':') {
            Some(("name", hero)) if !hero.is_empty() => self.open_log(hero),
            _ if action.action == "language" => {
                self.german = !self.german;
                self.publish(&Language {
                    code: if self.german { "de" } else { "en" },
                });
            }
            _ => {}
        }
    }
}

impl Module for Quests {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned();
        ctx.subscribe(Action::TOPIC);
        Ok(())
    }

    fn before_tick(&mut self) {
        if !std::mem::replace(&mut self.shown, true) {
            self.start();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = GameEngine::new().widget("stars", Stars)?;
    Kernel::new()
        .window("Quest log", 800, 600)
        .offscreen_from_env("BONES_OFFSCREEN")
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .game_engine(engine)
        .module(Quests::default())
        .run()?;
    Ok(())
}
