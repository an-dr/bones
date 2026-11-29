# bones-module-tray

The application's tray icon, on SDL's own tray API ([ADR-052](../../../docs/adr/ADR-052-the-tray-is-an-optional-module-on-sdl.md)). Reached through `bones-kernel`'s `tray` feature as `bones_kernel::tray::Tray`.

| Platform | Where the icon appears |
| --- | --- |
| Windows | The notification area |
| macOS | The menu bar |
| Linux | The StatusNotifierItem tray, through AppIndicator, which SDL loads at run time: KDE Plasma and COSMIC show it; GNOME needs an AppIndicator extension |

Where the desktop has no tray, the module logs one warning and does nothing.

## Composing it

```rust
use bones_kernel::tray::Tray;

let kernel = bones_kernel::Kernel::new()
    .window("App", 900, 600)
    .renderer()
    .module(Tray::new(logger.clone(), include_bytes!("icon.png").to_vec(), "App"));
```

The icon is a PNG of any size; the platform scales it. The tooltip shows until the first menu sets another.

## Running in the tray

| Option | Does |
| --- | --- |
| `.close_to_tray(true)` | Closing the window hides it instead of quitting. A quit the session asks for, such as logging out, still quits |
| `.start_hidden(true)` | The window opens hidden, as for an application started with the session |

Both apply only when the icon exists, so on a desktop without a tray the window still closes and opens as usual and is never lost. The `window-control` service shows the window again, and the `exit-request` service quits; an application wires those to its "Show" and "Quit" entries.

## The menu

The menu is set over the bus, by a native module or an extension:

| Topic | Direction | Payload |
| --- | --- | --- |
| `tray/menu` | to the module | `Menu { tooltip, items }`: each `Item` has an `id`, a `label`, a `kind` (action, check, or separator), `checked`, and `enabled`. Each message replaces the whole menu |
| `tray/selected` | from the module | `Selected { id }`: the entry the user picked. A check entry does not flip itself; the owner sends a new menu |

SDL's tray reports no click on the icon itself, so the menu is the only way in: offer "Show" as an entry.

Run the tests with `cargo test -p bones-module-tray`.
