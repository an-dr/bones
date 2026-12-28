# Window manager

The desktop's windows, monitors, global hotkeys, overlays, and popup menus on the bus ([ADR-053](../../../../../docs/developer-guide/architecture/adr/ADR-053-window-management-is-mechanism-in-a-module.md)): mechanisms only, so a guest decides the policy, such as how to tile. Reached through `bones-engine`'s `window-manager` feature as `bones_engine::window_manager`.

**Using it:** [Window manager](../../../../../docs/user-guide/app/window-manager.md) in the user guide: composing it, the topics, and what each desktop supports.

## Working on it

The module owns the bus contract and guest ownership of hotkeys, overlays, and menus — released when the guest stops, faults, or reloads without asking again. Each desktop is a backend behind one trait, and the snapshot's capabilities say what a backend can do.

### Backends

| Desktop               | Backend                                                                                                                                                                                                                                                                                                                                     |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Windows               | Win32: window events through WinEvent hooks, placement through `SetWindowPos`, hotkeys through `RegisterHotKey` and a low-level keyboard hook for Caps Lock, overlays and menus as layered windows that take no focus                                                                                                                       |
| Linux, X11 session    | EWMH, so any compliant window manager: windows from `_NET_CLIENT_LIST`, moves through `_NET_MOVERESIZE_WINDOW`, monitors from RandR, hotkeys as key grabs, overlays as shaped override-redirect windows that take no input. No popup menus, translucent fills, rounded borders, or drag events                                              |
| KDE Plasma 6, Wayland | KWin scripting over the session bus: a watcher script reports windows, focus, geometry, state, and outputs to a D-Bus object the module registers; each move, focus, minimize, or restore runs as a short script; each hotkey keeps a KWin shortcut. No overlays, popup menus, or drag events                                               |
| COSMIC                | Its Wayland protocols: windows from `ext_foreign_toplevel_list_v1` with state and geometry from `zcosmic_toplevel_info_v1`, outputs from `xdg-output`, and activate, minimize, and restore through `zcosmic_toplevel_manager_v1`. COSMIC places windows itself, so moving is unsupported; no hotkeys, overlays, popup menus, or drag events |

`native_backend()` picks X11 in an X11 session, KDE's in a Plasma Wayland session, and COSMIC's on COSMIC. Another Wayland desktop reports every capability off rather than reaching only the windows XWayland runs; the `BONES_WINDOW_MANAGER` environment variable names a backend to use instead: `x11`, `kde`, or `cosmic`.

The optional `Trace` runs while any guest has asked for it with `window-manager/trace`, and stops when the last one turns it off, stops, or faults.

Run `cargo test -p bones-engine --features window-manager --lib modules::window_manager`. `-- --ignored` also checks the Windows backend against the real desktop and briefly draws a red rectangle.
