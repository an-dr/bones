# Window manager

The desktop's own windows and monitors on the bus: which windows are open, where they are, and requests to move, focus, minimise, or restore them, plus global hotkeys, on-screen overlays, and popup menus. Mechanism only — what to do with it, such as how to tile, is your code's decision.

**Kernel feature:** `window-manager` · **Builder:** `.module(WindowManager::new(logger, native_backend()))` · **Used by:** [Cozy Tools](https://github.com/an-dr/cozy-tools), a tiling window manager in Lua

## The idea

The module watches the desktop and publishes what changes — a window opened, moved, gained focus; the monitors changed — and acts on requests. Your code, often a Lua guest edited while it runs, holds the policy.

Desktops differ in what they allow. A direct send to `window-manager` returns a **snapshot** of every window and monitor, the backend's name, and its **capabilities**: listing, moving, focusing, minimising, hotkeys, overlays, and menus are separate, so your code can tell a desktop that reports windows but places them itself.

Hotkeys, overlays, and menus belong to the guest that asked for them, and are released when it stops, faults, or reloads without asking again.

## Try it

Compose it before the guest host, so guests can query it during their own `init`:

```rust
use bones_kernel::window_manager::{native_backend, WindowManager};

let kernel = bones_kernel::Kernel::new()
    .module(WindowManager::new(logger.clone(), native_backend()));
```

Then, from a Lua guest, ask what is open:

```lua
function init()
  local snapshot = bones.messages.decode("window-manager/snapshot", bones.send("window-manager", ""))
  for _, window in ipairs(snapshot.windows) do bones.info(window.title) end
  bones.subscribe("window-manager/*")
end
```

## How to

### React to windows opening and moving

Subscribe to `window-manager/window-opened`, `window-moved`, `window-focused`, and the rest, and send `window-manager/move` to place a window. A Lua guest reads and writes them as tables with `bones.messages.decode` and `bones.messages.encode`.

### Register a global hotkey

Send `window-manager/register-hotkey`; presses arrive as `window-manager/hotkey-pressed`.

### Draw an outline over the screen

`window-manager/set-overlay` draws a shape that takes no focus, such as where a window will snap; `clear-overlay` removes it.

### Record what happened

Give the module a `Trace` with `WindowManager::trace`, and a guest turns it on with `window-manager/trace`: every message the module publishes and every request it receives is recorded as JSON lines, decoded into named fields, with a snapshot at the start.

## Reference

| Direction   | Topics under `window-manager/`                                                                                                                                                                                                                 |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Published   | `window-opened`, `window-closed`, `window-focused`, `window-minimized`, `window-moved`, `window-settled`, `window-maximized`, `drag-started`, `dragging`, `drag-ended`, `monitors-changed`, `hotkey-pressed`, `overlay-clicked`, `menu-chosen` |
| Acted on    | `move`, `focus`, `minimize`, `restore`, `register-hotkey`, `unregister-hotkey`, `set-overlay`, `clear-overlay`, `menu`, `trace`                                                                                                                |
| Direct send | to `window-manager`, an empty payload: the reply is a `window-manager/snapshot`                                                                                                                                                                |

| Desktop               | What works                                                                                                                                            |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Windows               | everything                                                                                                                                            |
| Linux, X11            | windows, moving, monitors, hotkeys, and overlays, through any EWMH window manager; no popup menus, translucent fills, rounded borders, or drag events |
| KDE Plasma 6, Wayland | windows, focus, moving, and hotkeys through KWin scripting; no overlays, popup menus, or drag events                                                  |
| COSMIC                | windows, activating, minimising, and restoring; COSMIC places windows itself, so no moving, hotkeys, overlays, menus, or drag events                  |

`native_backend()` picks the desktop's backend; on another Wayland desktop every capability reports off. The environment variable `BONES_WINDOW_MANAGER` forces `x11`, `kde`, or `cosmic`.

Field layouts are in the [wire format](../../../wit/wire-format.md).

## Go deeper

- Decision: [ADR-053](../../developer-guide/adr/ADR-053-window-management-is-mechanism-in-a-module.md).
- [The crate](../../../crates/bones-kernel/bones-module-window-manager/README.md) — working on the module and its backends.
