use std::sync::{Arc, Mutex};

use crate::infra::bus::{Bus, Envelope, Module, ModuleContext, ServiceRegistry};
use crate::infra::draw_target::{DrawTarget, DrawTargetService, UiMesh};
use bones_engine_messages::game_ui::{
    Action, Frame, Hide, Language, Set, Show, Strings, Value as WireValue,
};
use bones_engine_messages::input::{KeyDown, Text};
use bones_engine_messages::lifecycle::{Event, LifecycleEvent};
use bones_engine_messages::tick::Tick;
use bones_engine_messages::{DecodeMessage, EncodeMessage, Message};

use super::*;

#[derive(Default)]
struct Recorded {
    textures: Vec<u64>,
    freed: Vec<u64>,
    meshes: Vec<UiMesh>,
}

#[derive(Clone, Default)]
struct Target(Arc<Mutex<Recorded>>);

impl DrawTarget for Target {
    fn size(&self) -> (u32, u32) {
        (800, 600)
    }
    fn set_ui_texture(&mut self, id: u64, _: u32, _: u32, _: &[u8]) -> Result<(), String> {
        self.0.lock().unwrap().textures.push(id);
        Ok(())
    }
    fn update_ui_texture_region(
        &mut self,
        _: u64,
        _: u32,
        _: u32,
        _: u32,
        _: u32,
        _: &[u8],
    ) -> Result<(), String> {
        Ok(())
    }
    fn free_ui_texture(&mut self, id: u64) {
        self.0.lock().unwrap().freed.push(id);
    }
    fn share(&self) -> DrawTargetService {
        Box::new(self.clone())
    }
    fn draw_ui_mesh(&mut self, mesh: &UiMesh) -> Result<(), String> {
        self.0.lock().unwrap().meshes.push(mesh.clone());
        Ok(())
    }
}

struct Harness {
    module: GameUi,
    target: Target,
    bus: Bus,
    heard: Arc<Mutex<Vec<Envelope>>>,
    _listener: crate::infra::bus::Endpoint,
}

fn harness() -> Harness {
    let bus = Bus::new();
    let target = Target::default();
    let mut services = ServiceRegistry::new();
    services
        .provide::<DrawTargetService>(Box::new(target.clone()))
        .unwrap();
    services.provide(bus.clone()).unwrap();
    let mut module = GameUi::new();
    let mut ctx = ModuleContext::new(&mut services);
    module.init(&mut ctx).unwrap();
    assert!(
        services.get::<DrawTargetService>().is_some(),
        "the draw-target stays registered"
    );
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = bus.register("listener", move |e: &Envelope| {
        sink.lock().unwrap().push(e.clone())
    });
    listener.subscribe("game-ui/*");
    Harness {
        module,
        target,
        bus,
        heard,
        _listener: listener,
    }
}

fn envelope<M: EncodeMessage + Message>(sender: &str, message: &M) -> Envelope {
    Envelope {
        topic: M::TOPIC.into(),
        sender: sender.into(),
        payload: message.encode(),
    }
}

impl Harness {
    fn send<M: EncodeMessage + Message>(&mut self, sender: &str, message: &M) {
        self.module.handle(&envelope(sender, message));
    }
    fn heard(&self, topic: &str) -> Vec<Vec<u8>> {
        self.bus.dispatch();
        self.heard
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.topic == topic)
            .map(|e| e.payload.clone())
            .collect()
    }
}

const PAUSE: &str = r#"{ "back": "resume", "root": { "type": "column", "children": [
    { "type": "label", "text": "{title}" },
    { "type": "button", "text": "Resume", "action": "resume" }
] } }"#;

#[test]
fn an_owner_shows_a_screen_sets_values_and_hears_its_actions() {
    let mut h = harness();
    h.send(
        "menu",
        &Show {
            screen: "pause",
            document: PAUSE,
        },
    );
    h.send(
        "menu",
        &Set {
            screen: "pause",
            name: "title",
            value: WireValue::Text("PAUSED"),
        },
    );
    h.send("platform", &KeyDown { key: "Return" });
    let actions = h.heard(Action::TOPIC);
    let action = Action::decode(&actions[0]).unwrap();
    assert_eq!(
        (action.owner, action.screen, action.action),
        ("menu", "pause", "resume")
    );

    h.module.after_tick();
    h.module.render();
    let frames = h.heard(Frame::TOPIC);
    let frame = Frame::decode(frames.last().unwrap()).unwrap();
    assert!(
        frame.text.contains("PAUSED") && frame.text.contains("Resume"),
        "{}",
        frame.text
    );
    let recorded = h.target.0.lock().unwrap();
    assert!(recorded.textures.contains(&mesh::WHITE));
    assert!(!recorded.meshes.is_empty());
}

#[test]
fn hiding_or_unloading_removes_screens_and_frees_their_textures() {
    let mut h = harness();
    h.send(
        "menu",
        &Show {
            screen: "pause",
            document: PAUSE,
        },
    );
    h.module.render();
    h.send("menu", &Hide { screen: "pause" });
    assert!(
        !h.target.0.lock().unwrap().freed.is_empty(),
        "atlas textures are freed"
    );

    h.send(
        "level",
        &Show {
            screen: "sign",
            document: PAUSE,
        },
    );
    h.module.after_tick();
    h.send(
        "platform",
        &LifecycleEvent {
            event: Event::Stopped,
            extension: "level",
        },
    );
    h.module.after_tick();
    h.module.render();
    let frames = h.heard(Frame::TOPIC);
    let frame = Frame::decode(frames.last().unwrap()).unwrap();
    assert!(!frame.text.contains("level/sign"), "{}", frame.text);
}

#[test]
fn a_list_value_arrives_as_json_records() {
    let value =
        value_from_wire(WireValue::List(r#"[{"label":"800 x 600","current":true}]"#)).unwrap();
    assert!(matches!(value, Value::List(ref rows) if rows.len() == 1));
    assert!(value_from_wire(WireValue::List(r#"[{"nested":[1]}]"#)).is_err());
    assert!(value_from_wire(WireValue::List("not json")).is_err());
}

#[test]
fn without_a_window_screens_still_take_input_and_report_frames() {
    let bus = Bus::new();
    let mut services = ServiceRegistry::new();
    services.provide(bus.clone()).unwrap();
    let mut module = GameUi::new();
    module.init(&mut ModuleContext::new(&mut services)).unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = bus.register("listener", move |e: &Envelope| {
        sink.lock().unwrap().push(e.clone())
    });
    listener.subscribe("game-ui/*");

    module.handle(&envelope(
        "menu",
        &Show {
            screen: "pause",
            document: PAUSE,
        },
    ));
    module.handle(&envelope("platform", &KeyDown { key: "Escape" }));
    module.after_tick();
    module.render();
    bus.dispatch();
    let topics: Vec<String> = heard
        .lock()
        .unwrap()
        .iter()
        .map(|e| e.topic.clone())
        .collect();
    assert!(topics.contains(&Action::TOPIC.to_string()), "{topics:?}");
    assert!(topics.contains(&Frame::TOPIC.to_string()), "{topics:?}");
}

#[test]
fn a_screen_with_a_way_out_leaves_over_ticks() {
    let mut h = harness();
    let document = r#"{ "exit": {"duration": 0.2},
        "root": { "type": "button", "text": "Bye", "action": "bye" } }"#;
    h.send(
        "menu",
        &Show {
            screen: "bye",
            document,
        },
    );
    h.module.render();
    h.send("menu", &Hide { screen: "bye" });
    h.send("platform", &KeyDown { key: "Return" });
    assert!(
        h.heard(Action::TOPIC).is_empty(),
        "a leaving screen is deaf"
    );
    h.send("kernel", &Tick { dt: 0.1 });
    assert!(h.target.0.lock().unwrap().freed.is_empty());
    h.send("kernel", &Tick { dt: 0.15 });
    assert!(!h.target.0.lock().unwrap().freed.is_empty());
}

#[test]
fn letters_go_into_an_input_and_strings_follow_the_language() {
    let mut h = harness();
    let document = r#"{ "root": { "type": "column", "children": [
        { "type": "input", "value": "name", "action": "name" },
        { "type": "button", "text": "{@ok}", "action": "ok" } ] } }"#;
    h.send(
        "menu",
        &Show {
            screen: "hero",
            document,
        },
    );
    h.send(
        "menu",
        &Strings {
            language: "en",
            table: r#"{"ok": "Accept"}"#,
        },
    );
    h.send(
        "menu",
        &Strings {
            language: "ru",
            table: r#"{"ok": "Da"}"#,
        },
    );
    // S would move down if the input did not take it.
    h.send("platform", &KeyDown { key: "S" });
    h.send("platform", &Text { text: "s" });
    h.send("platform", &KeyDown { key: "Return" });
    let actions = h.heard(Action::TOPIC);
    assert_eq!(Action::decode(&actions[0]).unwrap().action, "name:s");
    h.module.after_tick();
    h.send("settings", &Language { code: "ru" });
    h.module.after_tick();
    let frames = h.heard(Frame::TOPIC);
    let text = |at: usize| Frame::decode(&frames[at]).unwrap().text.to_owned();
    assert!(text(0).contains("Accept"), "{}", text(0));
    assert!(
        text(frames.len() - 1).contains("\"Da\""),
        "{}",
        text(frames.len() - 1)
    );
}

#[test]
fn a_focused_input_asks_for_typed_text_and_a_button_does_not() {
    let mut h = harness();
    assert_eq!(h.module.wants_text_input(), Some(false));
    for (document, typing) in [
        (
            r#"{"root":{"type":"button","text":"Play","action":"play"}}"#,
            false,
        ),
        (r#"{"root":{"type":"input","value":"name"}}"#, true),
    ] {
        h.module.handle(&Envelope {
            topic: Show::TOPIC.into(),
            sender: "game".into(),
            payload: Show {
                screen: "s",
                document,
            }
            .encode(),
        });
        h.module.render();
        assert_eq!(h.module.wants_text_input(), Some(typing), "{document}");
    }
}
