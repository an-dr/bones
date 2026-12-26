//! docs/user-guide/app/tray.md

use bones_engine_messages::guest::bus;

fn menu() {
    // guide: menu
    use bones_engine_messages::tray::{Item, ItemKind, Menu};

    let entry = |id, label| Item {
        id,
        label,
        kind: ItemKind::Action,
        checked: false,
        enabled: true,
    };
    bus::publish(&Menu {
        tooltip: "App",
        items: vec![entry("show", "Show"), entry("quit", "Quit")],
    });
    // on tray/selected: "show" raises the window, "quit" exits
    // guide: end
}
