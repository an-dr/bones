# Window manager design

This page describes the `window-manager` module, which lets a guest or module observe and arrange the desktop's windows. Using it is described in the [user guide](../../user-guide/app/window-manager.md).

Decision: [ADR-053](../architecture/adr/ADR-053-window-management-is-mechanism-in-a-module.md).

## Purpose

A tiling tool or a window switcher needs system calls on every desktop and rules of its own. The module supplies only the mechanism; the rules, such as how to tile, stay with the caller, often a Lua guest that is edited while it runs.

## Behaviour

- **Reporting.** The module publishes when a window opens, closes, moves, or gets the focus, and when monitors change. A direct send returns a snapshot of all windows and monitors.
- **Acting.** A message moves, focuses, minimises, or restores a window.
- **Hotkeys, overlays, and menus.** Each belongs to whoever asked for it. When that guest stops, is quarantined, or reloads without asking again, the module removes it.
- **Capabilities.** Desktops allow different things, so the snapshot names the backend and lists what it can do. A caller checks the list instead of the desktop's name.
- **Tracing.** While a guest asks for it, everything the module publishes and receives is written as JSON lines, for finding out why a rule acted as it did.

## Interfaces

Topics `window-manager/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md), and a direct send for the snapshot. Each desktop is a backend behind one interface; their system calls are described in the [module's README](../../../crates/bones-engine/src/modules/window_manager/README.md).

| Desktop               | List | Move | Focus, minimise | Hotkeys | Overlays | Menus |
| --------------------- | ---- | ---- | --------------- | ------- | -------- | ----- |
| Windows               | yes  | yes  | yes             | yes     | yes      | yes   |
| Linux, X11 session    | yes  | yes  | yes             | yes     | yes      | no    |
| KDE Plasma 6, Wayland | yes  | yes  | yes             | yes     | no       | no    |
| COSMIC                | yes  | no   | yes             | no      | no       | no    |

Supporting another desktop means implementing that interface, choosing it from the session's environment variables, and reporting as off what the desktop cannot do. The variable `BONES_WINDOW_MANAGER` forces a backend while you try it. Its tests run without a desktop, and one that needs a real desktop is ignored by default.

## Failure cases

| What fails                                      | What happens                                                                           |
| ----------------------------------------------- | -------------------------------------------------------------------------------------- |
| The desktop has no backend                      | Every capability is reported off; the module does not pretend with half of the windows |
| A request needs a capability the desktop lacks  | It has no effect                                                                       |
| A window disappears before a request reaches it | The request has no effect                                                              |

## Limits

- On Wayland only KDE Plasma and COSMIC are supported.
- Only Windows reports dragging, and only Windows has popup menus.
- macOS has no backend.
