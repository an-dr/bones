//! Typing, scrolling, strings, widgets, and transitions.

use std::collections::BTreeMap;

use crate::modules::game_engine::ui::{
    Canvas, DrawCommand, Input, Key, Rect, Transition, Ui, Value, Widget, Widgets,
};

const NAME: &str = r#"{ "root": { "type": "column", "children": [
    { "type": "input", "value": "hero.name", "text": "Name", "max": 3, "action": "name" },
    { "type": "button", "text": "OK", "action": "ok:{hero.name}" }
] } }"#;

#[test]
fn an_input_takes_typed_text_and_sends_it() {
    let mut ui = Ui::from_json(NAME).unwrap();
    assert!(ui.typing());
    for c in ['A', 'd', '\n', 'a', 'x'] {
        ui.input(Input::Char(c));
    }
    assert_eq!(
        ui.get("hero.name"),
        Some(&Value::from("Ada")),
        "three at most"
    );
    ui.input(Input::Key(Key::Erase));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["name:Ad"]);
    ui.input(Input::Key(Key::Down));
    assert!(!ui.typing());
    ui.input(Input::Char('z'));
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["ok:Ad"]);
}

fn log() -> Ui {
    let lines: Vec<String> = (0..10)
        .map(|n| format!(r#"{{ "type": "label", "text": "line {n}", "height": 20 }}"#))
        .collect();
    Ui::from_json(&format!(
        r#"{{ "root": {{ "type": "column", "children": [
            {{ "type": "scroll", "id": "log", "height": 60, "children": [{}] }},
            {{ "type": "button", "text": "Close", "action": "close" }}
        ] }} }}"#,
        lines.join(",")
    ))
    .unwrap()
}

#[test]
fn a_scroll_container_scrolls_by_key_and_wheel_then_lets_focus_go() {
    let mut ui = log();
    let dump = ui.layout_dump(800, 600);
    assert!(dump.contains("scroll #log [0/140] focused"), "{dump}");
    assert!(dump.contains(r#"label "line 5" hidden"#), "{dump}");
    ui.input(Input::Key(Key::Down));
    assert!(ui.layout_dump(800, 600).contains("[40/140]"));
    ui.input(Input::Wheel {
        x: 5,
        y: 5,
        steps: -2,
    });
    assert!(ui.layout_dump(800, 600).contains("[120/140]"));
    ui.input(Input::Key(Key::Down));
    ui.input(Input::Key(Key::Down));
    assert_eq!(ui.focused().as_deref(), Some("close"));
}

#[test]
fn what_is_scrolled_away_is_not_drawn_outside_the_viewport() {
    let mut ui = log();
    for command in ui.paint(800, 600).commands {
        if let DrawCommand::Sprite { dst, .. } = command {
            // The button's label lies below the log.
            assert!(dst.y + dst.h as i32 <= 60 || dst.y >= 60, "{dst:?}");
        }
    }
}

#[test]
fn focus_scrolls_a_button_into_view() {
    let buttons: Vec<String> = (0..6)
        .map(|n| {
            format!(r#"{{ "type": "button", "text": "b{n}", "action": "b{n}", "height": 20 }}"#)
        })
        .collect();
    let mut ui = Ui::from_json(&format!(
        r#"{{ "root": {{ "type": "scroll", "height": 40, "children": [{}] }} }}"#,
        buttons.join(",")
    ))
    .unwrap();
    for _ in 0..3 {
        ui.input(Input::Key(Key::Down));
    }
    let dump = ui.layout_dump(800, 600);
    assert!(dump.contains("[40/80]"), "{dump}");
    assert!(
        dump.contains(r#"button "b3" [action=b3] focused @"#),
        "{dump}"
    );
}

#[test]
fn strings_follow_the_table_and_hold_bindings() {
    let mut ui =
        Ui::from_json(r#"{ "root": { "type": "label", "text": "{@lives}, {@nope}" } }"#).unwrap();
    ui.set("lives", 3);
    ui.set_strings(BTreeMap::from([("lives".into(), "Lives: {lives}".into())]));
    assert!(ui.layout_dump(800, 600).contains(r#""Lives: 3, nope""#));
    assert!(ui
        .diagnostics()
        .contains(&"string `nope` has no translation".to_owned()));
}

struct Gauge;

impl Widget for Gauge {
    fn measure(&self, _: &serde_json::Value) -> (f32, f32) {
        (50.0, 10.0)
    }

    fn draw(&self, params: &serde_json::Value, canvas: &mut Canvas<'_, '_>) {
        let full: u32 = params["value"]
            .as_str()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        canvas.fill(Rect::new(0, 0, full, canvas.height()), "#ff0000");
    }
}

#[test]
fn a_registered_widget_is_a_node_type_that_draws_inside_its_box() {
    let mut widgets = Widgets::default();
    widgets.register("gauge", Gauge).unwrap();
    assert!(widgets.register("gauge", Gauge).is_err());
    assert!(widgets.register("label", Gauge).is_err());
    let doc = r#"{ "root": { "type": "row", "align_items": "start", "children": [
        { "type": "gauge", "params": { "value": "{hp}" }, "action": "heal" }
    ] } }"#;
    assert!(Ui::from_json(doc).is_err(), "unregistered");
    let mut ui = Ui::with_widgets(doc, widgets).unwrap();
    ui.set("hp", 400);
    let dump = ui.layout_dump(800, 600);
    assert!(
        dump.contains("widget [action=heal] gauge focused @0,0 50x10"),
        "{dump}"
    );
    let red = ui
        .paint(800, 600)
        .commands
        .into_iter()
        .find_map(|command| match command {
            DrawCommand::Rect {
                rect,
                color: [255, 0, 0, 255],
            } => Some(rect),
            _ => None,
        });
    assert_eq!(red, Some(Rect::new(0, 0, 50, 10)), "cut to the box");
    ui.input(Input::Key(Key::Confirm));
    assert_eq!(ui.take_actions(), ["heal"]);
}

#[test]
fn a_transition_starts_at_its_far_end_and_ends_in_place() {
    let mut ui = Ui::from_json(
        r##"{ "root": { "type": "column", "width": 10, "height": 10, "background": "#ffffff" } }"##,
    )
    .unwrap();
    let way = Transition {
        duration: 1.0,
        offset: [0.0, 100.0],
        alpha: 0.0,
    };
    let at = |ui: &mut Ui, shown| {
        let mut frame = ui.paint(800, 600);
        way.apply(&mut frame, shown);
        match frame.commands[0] {
            DrawCommand::Rect { rect, color } => (rect.y, color[3]),
            DrawCommand::Sprite { .. } => panic!("a background"),
        }
    };
    assert_eq!(at(&mut ui, 0.0), (100, 0));
    assert_eq!(at(&mut ui, 0.5), (50, 128));
    assert_eq!(at(&mut ui, 1.0), (0, 255));
}
