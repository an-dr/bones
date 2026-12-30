use super::*;
use crate::{DecodeMessage, EncodeMessage};

const RECT: Rect = Rect {
    x: -8,
    y: 2,
    w: 300,
    h: 200,
};

fn round_trips<'a, T>(message: &'a T, bytes: &'a mut Vec<u8>)
where
    T: EncodeMessage + DecodeMessage<'a> + PartialEq + std::fmt::Debug,
{
    *bytes = message.encode();
    assert_eq!(&T::decode(bytes).unwrap(), message);
}

#[test]
fn every_message_round_trips() {
    let window = Window {
        id: 7,
        title: "Notes — draft",
        class: "notes",
        rect: RECT,
        monitor: 1,
        minimized: true,
        maximized: false,
    };
    let monitor = Monitor {
        id: 1,
        rect: RECT,
        work: RECT,
        corner_radius: 8,
    };
    let cursor = Point { x: 5, y: -6 };
    let mut b = Vec::new();
    round_trips(
        &WindowOpened {
            window: window.clone(),
        },
        &mut b,
    );
    round_trips(&WindowClosed { id: 7 }, &mut b);
    round_trips(&WindowFocused { id: 7 }, &mut b);
    round_trips(&WindowMinimized { id: 7 }, &mut b);
    round_trips(&WindowMoved { id: 7, rect: RECT }, &mut b);
    round_trips(
        &WindowSettled {
            id: 7,
            rect: RECT,
            requested: Rect::default(),
        },
        &mut b,
    );
    round_trips(
        &WindowMaximized {
            id: 7,
            maximized: true,
        },
        &mut b,
    );
    round_trips(&DragStarted { id: 7, cursor }, &mut b);
    round_trips(
        &Dragging {
            id: 7,
            rect: RECT,
            cursor,
        },
        &mut b,
    );
    round_trips(
        &DragEnded {
            id: 7,
            rect: RECT,
            cursor,
        },
        &mut b,
    );
    round_trips(
        &MonitorsChanged {
            monitors: vec![monitor, monitor],
        },
        &mut b,
    );
    round_trips(
        &HotkeyPressed {
            owner: "tiler",
            id: "focus_left",
        },
        &mut b,
    );
    round_trips(
        &OverlayClicked {
            owner: "tiler",
            id: "badge:3",
        },
        &mut b,
    );
    round_trips(
        &MenuChosen {
            owner: "tiler",
            id: "m",
            item: None,
        },
        &mut b,
    );
    round_trips(
        &MenuChosen {
            owner: "tiler",
            id: "m",
            item: Some(0),
        },
        &mut b,
    );
    round_trips(&Focus { id: 7 }, &mut b);
    round_trips(&Minimize { id: 7 }, &mut b);
    round_trips(&Restore { id: 7 }, &mut b);
    round_trips(
        &Move {
            id: 7,
            rect: RECT,
            raise: true,
            delay: 40,
        },
        &mut b,
    );
    round_trips(&Trace { on: true }, &mut b);
    round_trips(
        &RegisterHotkey {
            id: "focus_left",
            keys: "alt+left",
        },
        &mut b,
    );
    round_trips(&UnregisterHotkey { id: "focus_left" }, &mut b);
    round_trips(&ClearOverlay { id: "focus" }, &mut b);
    round_trips(
        &SetOverlay {
            id: "focus",
            rect: RECT,
            color: "#00bcd4",
            width: 3,
            fill: 0.25,
            radius: 8,
            badge: "2",
            attach: 7,
            fade_in: 1500,
        },
        &mut b,
    );
    round_trips(
        &Menu {
            id: "m",
            at: cursor,
            accent: "#ff0000",
            items: vec![MenuItem {
                id: 1,
                label: "Notes",
                checked: true,
                window: 7,
            }],
        },
        &mut b,
    );
    let snapshot = Snapshot {
        capabilities: Capabilities {
            list: true,
            focus: true,
            ..Default::default()
        },
        platform: "cosmic",
        windows: vec![window],
        monitors: vec![monitor],
        focused: 7,
    };
    assert_eq!(Snapshot::decode(&snapshot.encode()).unwrap(), snapshot);
}

#[test]
fn a_dismissed_menu_is_told_apart_from_entry_zero() {
    let dismissed = MenuChosen {
        owner: "a",
        id: "m",
        item: None,
    }
    .encode();
    let first = MenuChosen {
        owner: "a",
        id: "m",
        item: Some(0),
    }
    .encode();
    assert_ne!(dismissed, first);
}

#[test]
fn a_truncated_window_is_refused() {
    let bytes = WindowMoved { id: 7, rect: RECT }.encode();
    assert!(WindowMoved::decode(&bytes[..bytes.len() - 1]).is_err());
}
