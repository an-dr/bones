# bones-module-window-manager

The desktop's windows, monitors, global hotkeys, overlays, and popup menus on the bus ([ADR-053](../../../docs/developer-guide/adr/ADR-053-window-management-is-mechanism-in-a-module.md)): mechanisms only, so a guest decides the policy, such as how to tile. Reached through `bones-kernel`'s `window-manager` feature as `bones_kernel::window_manager`.

## Composing it

```rust
use bones_kernel::window_manager::{native_backend, WindowManager};

let kernel = bones_kernel::Kernel::new()
    // Before the guest host, so guests can query it during their own `init`.
    .module(WindowManager::new(logger.clone(), native_backend()));
```

`native_backend()` picks this desktop's backend. Where none applies, every capability reports off and requests are ignored.

## The bus

The messages are `window-manager/*` in `bones_messages::window_manager`, with their layouts in `wit/wire-format.md`. A Lua guest reads and writes them as tables with `bones.messages.decode` and `bones.messages.encode`.

| Direction | Topics |
| --- | --- |
| Published | `window-opened`, `window-closed`, `window-focused`, `window-minimized`, `window-moved`, `window-settled`, `window-maximized`, `drag-started`, `dragging`, `drag-ended`, `monitors-changed`, `hotkey-pressed`, `overlay-clicked`, `menu-chosen` |
| Acted on | `move`, `focus`, `minimize`, `restore`, `register-hotkey`, `unregister-hotkey`, `set-overlay`, `clear-overlay`, `menu`, `trace` |
| Direct send | to `window-manager`, with an empty payload: the reply is a `window-manager/snapshot` of every window and monitor, the focused window, the backend's name, and its capabilities |

The snapshot's capabilities say which requests this desktop allows: list, move, focus, minimize, hotkeys, overlays, and menus are separate, so a guest can tell a desktop that reports windows but keeps their placement to itself.

Hotkeys, overlays, and menus belong to the guest that asked for them. They are released when it stops or faults, and on reload, those its replacement does not ask for again.

## Backends

| Desktop | Backend |
| --- | --- |
| Windows | Win32: window events through WinEvent hooks, placement through `SetWindowPos`, hotkeys through `RegisterHotKey` and a low-level keyboard hook for Caps Lock, overlays and menus as layered windows that take no focus |
| Linux, X11 session | EWMH, so any compliant window manager: windows from `_NET_CLIENT_LIST`, moves through `_NET_MOVERESIZE_WINDOW`, monitors from RandR, hotkeys as key grabs, overlays as shaped override-redirect windows that take no input. No popup menus, translucent fills, rounded borders, or drag events |
| KDE Plasma 6, Wayland | KWin scripting over the session bus: a watcher script reports windows, focus, geometry, state, and outputs to a D-Bus object the module registers; each move, focus, minimize, or restore runs as a short script; each hotkey keeps a KWin shortcut. No overlays, popup menus, or drag events |
| COSMIC | Its Wayland protocols: windows from `ext_foreign_toplevel_list_v1` with state and geometry from `zcosmic_toplevel_info_v1`, outputs from `xdg-output`, and activate, minimize, and restore through `zcosmic_toplevel_manager_v1`. COSMIC places windows itself, so moving is unsupported; no hotkeys, overlays, popup menus, or drag events |

`native_backend()` picks X11 in an X11 session, KDE's in a Plasma Wayland session, and COSMIC's on COSMIC. Another Wayland desktop reports every capability off rather than reaching only the windows XWayland runs; the `BONES_WINDOW_MANAGER` environment variable names a backend to use instead: `x11`, `kde`, or `cosmic`.

## Tracing

An optional `Trace`, given with `WindowManager::trace`, records every message the module publishes and every request it receives, decoded into named fields, failed requests, and a snapshot when it starts, as JSON lines. It runs while any guest has asked for it with `window-manager/trace`, and stops when the last one turns it off, stops, or faults.

Run the tests with `cargo test -p bones-module-window-manager`. `-- --ignored` also checks the Windows backend against the real desktop and briefly draws a red rectangle.
