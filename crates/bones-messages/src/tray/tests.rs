use super::{Item, ItemKind, Menu, Selected};
use crate::{DecodeMessage, EncodeMessage};

fn menu() -> Menu<'static> {
    Menu {
        tooltip: "App",
        items: vec![
            Item {
                id: "show",
                label: "Show",
                kind: ItemKind::Action,
                checked: false,
                enabled: true,
            },
            Item {
                id: "",
                label: "",
                kind: ItemKind::Separator,
                checked: false,
                enabled: true,
            },
            Item {
                id: "pause",
                label: "Pause",
                kind: ItemKind::Check,
                checked: true,
                enabled: false,
            },
        ],
    }
}

#[test]
fn menu_round_trips() {
    let message = menu();
    assert_eq!(Menu::decode(&message.encode()).unwrap(), message);
}

#[test]
fn menu_frames_tooltip_then_count_then_items() {
    let bytes = Menu {
        tooltip: "t",
        items: vec![Item {
            id: "a",
            label: "b",
            kind: ItemKind::Check,
            checked: true,
            enabled: false,
        }],
    }
    .encode();
    assert_eq!(bytes, [1, 0, b't', 1, 0, 1, 0, b'a', 1, 0, b'b', 1, 1, 0]);
}

#[test]
fn an_unknown_item_kind_is_refused() {
    let mut bytes = Menu {
        tooltip: "",
        items: vec![Item {
            id: "",
            label: "",
            kind: ItemKind::Action,
            checked: false,
            enabled: true,
        }],
    }
    .encode();
    bytes[8] = 9;
    assert!(Menu::decode(&bytes).is_err());
}

#[test]
fn selected_round_trips() {
    let message = Selected { id: "show" };
    assert_eq!(Selected::decode(&message.encode()).unwrap(), message);
}
