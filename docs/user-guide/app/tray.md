# Tray icon

This page shows how to put an icon with a menu into the notification area or menu bar, and how to keep running there when the window closes. It suits applications that live in the background: sync tools, launchers, monitors.

**Kernel feature:** `tray` · **Builder:** `.module(Tray::new(logger, icon_png, tooltip))`, after `.window(...)`

## The idea

The tray module owns one icon. Its menu is set over the bus by whoever owns the application's behaviour — native code or an extension — and the module reports which entry the user picked. Each new menu replaces the whole menu, so the owner never patches entries; it just describes the menu again.

Two options change what closing does: `close_to_tray` hides the window instead of quitting, and `start_hidden` opens it hidden, as for an application started with the session. Both apply only when the icon actually exists, so on a desktop without a tray the window behaves normally and is never lost.

## Try it

<!-- generated: snippet examples/guide/app/src/tray.rs#compose -->

```rust
use bones_engine::tray::Tray;

Kernel::new()
    .window("App", 900, 600)
    .module(
        Tray::new(logger.clone(), include_bytes!("icon.png").to_vec(), "App")
            .close_to_tray(true),
    )
    .run()?;
```

<!-- /generated -->

Then publish a menu and handle the choice:

<!-- generated: snippet examples/guide/guest/src/tray.rs#menu -->

```rust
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
```

<!-- /generated -->

## How to

### Show the window again, or quit, from the menu

A native module does both with [two services](../extensions/modules.md#use-what-other-modules-offer): `WindowControl` raises the window, and `ExitRequest` closes the application. SDL's tray reports no click on the icon itself, so the menu is the only way in: always offer "Show".

### Show a checkbox entry

Give the item the check kind and `checked`. Clicking it does not flip it by itself: on `tray/selected`, update your state and send a new menu.

## Reference

| Option                 | Does                                                                                     |
| ---------------------- | ---------------------------------------------------------------------------------------- |
| `.close_to_tray(true)` | closing the window hides it instead of quitting; a quit the session asks for still quits |
| `.start_hidden(true)`  | the window opens hidden                                                                  |

<!-- generated: topics tray/ -->

| Topic           | Fields             | What it does                                                     |
| --------------- | ------------------ | ---------------------------------------------------------------- |
| `tray/menu`     | `tooltip`, `items` | Replaces the tray icon's tooltip and every menu entry, in order. |
| `tray/selected` | `id`               | Published by the tray module when the user picks a menu entry.   |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

The icon is a PNG of any size; the platform scales it.

| Platform | Where the icon appears                                                                                                 |
| -------- | ---------------------------------------------------------------------------------------------------------------------- |
| Windows  | the notification area                                                                                                  |
| macOS    | the menu bar                                                                                                           |
| Linux    | the StatusNotifierItem tray through AppIndicator: KDE Plasma and COSMIC show it; GNOME needs an AppIndicator extension |

## Limits

- Where the desktop has no tray, the module logs one warning and does nothing.
- No click events on the icon itself.

## Go deeper

- Decision: [ADR-052](../../developer-guide/architecture/adr/ADR-052-the-tray-is-an-optional-module-on-sdl.md).
- [The module](../../../crates/bones-engine/src/modules/tray/README.md) — working on the tray module.
