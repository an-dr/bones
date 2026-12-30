//! Snippets of Docs: Widget UI

use std::cell::RefCell;

use bones_engine_messages::guest::{bus, Inbound};

#[derive(Default)]
struct State {
    input: String,
    notes: Vec<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

// guide: notes
use bones_engine_messages::ui::kinds::{Button, Label, TextEdit};
use bones_engine_messages::ui::{Changed, Clicked, Layout, Node, Root, Spec, WidgetProps};

const INPUT_ID: u32 = 1;
const ADD_ID: u32 = 2;

fn init() {
    // Events arrive under the name of the extension's .wasm file.
    bus::subscribe::<Changed>();
    bus::subscribe::<Clicked>();
}

fn on_tick(state: &State) {
    let mut widgets = vec![
        TextEdit::new(state.input.clone()).node(INPUT_ID),
        Button::new("Add").node(ADD_ID),
    ];
    for note in &state.notes {
        widgets.push(Label { text: note.clone() }.node(0));
    }
    bus::publish(&Spec {
        root: Root::Window {
            title: "notes".into(),
        },
        body: Node::container(Layout::Vertical, widgets),
    });
}

fn on_message(state: &mut State, topic: &str, payload: &[u8]) {
    match Inbound::decode(topic, payload) {
        Ok(Inbound::Changed(changed)) if changed.id == INPUT_ID => {
            state.input = changed.text.to_string()
        }
        Ok(Inbound::Clicked(clicked)) if clicked.id == ADD_ID => {
            state.notes.push(std::mem::take(&mut state.input))
        }
        _ => {}
    }
}
// guide: end

fn shortcut(topic: &str, payload: &[u8]) {
    // guide: shortcut
    // in init: bus::subscribe::<KeyPressed>();
    if let Ok(Inbound::KeyPressed(pressed)) = Inbound::decode(topic, payload) {
        match pressed.key {
            "S" if pressed.modifiers.primary() => save(),
            "F5" => refresh(),
            _ => {}
        }
    }
    // guide: end
}

fn save() {}

fn refresh() {}
