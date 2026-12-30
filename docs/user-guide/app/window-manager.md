# Window manager

This page shows how to work with the desktop's own windows and monitors over the bus: which windows are open, where they are, and requests to move, focus, minimise, or restore them, plus global hotkeys, on-screen overlays, and popup menus. Mechanism only — what to do with it, such as how to tile, is your code's decision.

**Kernel feature:** `window-manager` · **Builder:** `.module(WindowManager::new(logger, native_backend()))` · **Used by:** [Cozy Tools](https://github.com/an-dr/cozy-tools), a tiling window manager in Lua

## The idea

The module watches the desktop and publishes what changes — a window opened, moved, gained focus; the monitors changed — and acts on requests. Your code, often a Lua guest edited while it runs, holds the policy.

Desktops differ in what they allow. A direct send to `window-manager` returns a **snapshot** of every window and monitor, the backend's name, and its **capabilities**: listing, moving, focusing, minimising, hotkeys, overlays, and menus are separate, so your code can tell a desktop that reports windows but places them itself.

Hotkeys, overlays, and menus belong to the guest that asked for them, and are released when it stops, faults, or reloads without asking again.

## Try it

Compose it before the guest host, so guests can query it during their own `init`:

<!-- generated: snippet examples/guide/app/src/window_manager.rs#compose -->

```rust
use bones_engine::window_manager::{native_backend, WindowManager};

let kernel =
    bones_engine::Kernel::new().module(WindowManager::new(logger.clone(), native_backend()));
```

<!-- /generated -->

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

<!-- generated: topics window-manager/ window-manager -->

| Topic                                                                                              | Fields                                                                                                                    | What it does                                                                                                                                           |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `window-manager/window-opened`                                                                     | `window`                                                                                                                  | A window appeared, or came back from being minimized.                                                                                                  |
| `window-manager/window-closed`, `window-manager/window-focused`, `window-manager/window-minimized` | `id`                                                                                                                      | A window closed, took the focus, or was minimized.                                                                                                     |
| `window-manager/window-moved`                                                                      | `id`, `x`, `y`, `w`, `h`                                                                                                  | A window's position or size changed, for any reason.                                                                                                   |
| `window-manager/window-settled`                                                                    | `id`, `x`, `y`, `w`, `h`, `requested_x`, `requested_y`, `requested_w`, `requested_h`                                      | The frame a window took after a requested move, sent whether or not it matches: a window may refuse a size.                                            |
| `window-manager/window-maximized`                                                                  | `id`, `maximized`                                                                                                         | A window was maximized or restored from maximized.                                                                                                     |
| `window-manager/drag-started`                                                                      | `id`, `cursor_x`, `cursor_y`                                                                                              | The user started dragging or resizing a window.                                                                                                        |
| `window-manager/dragging`, `window-manager/drag-ended`                                             | `id`, `x`, `y`, `w`, `h`, `cursor_x`, `cursor_y`                                                                          | A drag or resize in progress, at most once a frame, and its end.                                                                                       |
| `window-manager/monitors-changed`                                                                  | `monitors`                                                                                                                | A monitor was connected, removed, moved, or rescaled.                                                                                                  |
| `window-manager/hotkey-pressed`, `window-manager/overlay-clicked`                                  | `owner`, `id`                                                                                                             | A registered hotkey was pressed, or an overlay's badge clicked.                                                                                        |
| `window-manager/menu-chosen`                                                                       | `owner`, `id`, `chosen`, `item`                                                                                           | A popup menu closed.                                                                                                                                   |
| `window-manager/focus`, `window-manager/minimize`, `window-manager/restore`                        | `id`                                                                                                                      | Gives a window the focus, bringing it to the front; minimizes it; or shows it at its normal size without the focus.                                    |
| `window-manager/move`                                                                              | `id`, `x`, `y`, `w`, `h`, `raise`, `delay`                                                                                | Moves and resizes a window.                                                                                                                            |
| `window-manager/trace`                                                                             | `on`                                                                                                                      | Turns the module's trace file on or off for the sender; it records what it sees and does while any sender has it on.                                   |
| `window-manager/register-hotkey`                                                                   | `id`, `keys`                                                                                                              | Registers a global hotkey for the sender, or replaces its keys.                                                                                        |
| `window-manager/unregister-hotkey`, `window-manager/clear-overlay`                                 | `id`                                                                                                                      | Removes one of the sender's hotkeys or overlays.                                                                                                       |
| `window-manager/set-overlay`                                                                       | `id`, `x`, `y`, `w`, `h`, `color`, `width`, `fill`, `radius`, `badge`, `attach`, `fade_in`                                | Draws or replaces one of the sender's overlays: a border, optionally filled, or a round badge, above the windows, taking no input but a badge's click. |
| `window-manager/menu`                                                                              | `id`, `at_x`, `at_y`, `accent`, `items`                                                                                   | Opens a popup menu for the sender at a screen position.                                                                                                |
| `window-manager`                                                                                   | none                                                                                                                      | Asks for every window and monitor, and for what the module can do on this desktop.                                                                     |
| `window-manager/snapshot`                                                                          | `list`, `move_windows`, `focus`, `minimize`, `hotkeys`, `overlays`, `menus`, `platform`, `windows`, `monitors`, `focused` | The reply of `window-manager`: everything at once, for a guest starting up.                                                                            |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

| Desktop               | What works                                                                                                                                            |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Windows               | everything                                                                                                                                            |
| Linux, X11            | windows, moving, monitors, hotkeys, and overlays, through any EWMH window manager; no popup menus, translucent fills, rounded borders, or drag events |
| KDE Plasma 6, Wayland | windows, focus, moving, and hotkeys through KWin scripting; no overlays, popup menus, or drag events                                                  |
| COSMIC                | windows, activating, minimising, and restoring; COSMIC places windows itself, so no moving, hotkeys, overlays, menus, or drag events                  |

`native_backend()` picks the desktop's backend; on another Wayland desktop every capability reports off. The environment variable `BONES_WINDOW_MANAGER` forces `x11`, `kde`, or `cosmic`.

## Limits

- What works depends on the desktop, as the table shows. Read the capabilities in the snapshot before you offer something.
- A window may refuse the size you ask for. `window-manager/window-settled` says what it took.
- Windows does not let an ordinary program move the windows of one that runs as administrator.
- macOS has no backend: every capability reports off.

## Go deeper

- Decision: [ADR-053](../../developer-guide/architecture/adr/ADR-053-window-management-is-mechanism-in-a-module.md).
- [The module](../../../crates/bones-engine/src/modules/window_manager/README.md) — working on the module and its backends.
