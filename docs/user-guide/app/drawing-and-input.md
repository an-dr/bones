# Drawing and input

The lowest layer of what a player sees and does: draw commands for sprites, shapes, and text, a camera over the world, and the raw keyboard, mouse, and gamepad events. A game built on the [game engine](../game-engine/index.md) rarely touches this layer, because game-core draws its entities and [input actions](../game-engine/input.md) name its keys; reach for it when you draw something yourself or need an event the higher layers do not give.

**Kernel feature:** `presentation` (default) · **Builder:** `.window(title, width, height)` · **Examples:** [sprite-demo](../../../examples/extensions/sprite-demo/README.md), [keyecho-demo](../../../examples/extensions/keyecho-demo/README.md)

## The idea

`.window(...)` opens a window and brings the **renderer**. Nobody draws into the window directly: every part publishes **draw commands** on `gfx/*`, and once per frame the renderer composites them.

- **Each sender has a batch.** The commands one sender publishes in a frame are its batch, and a new batch replaces its previous one. A batch stays on screen until replaced, so publish the whole picture every frame you change it, and an extension that stops publishing leaves its last frame visible.
- **Layers order the picture.** Every draw has a `layer` from 0 to 255; the renderer draws layers bottom-up and, within a layer, in arrival order.
- **Coordinates are logical.** They are in the window's size at start, whatever the window is resized to; the renderer scales the picture to fit, and announces that size as `renderer/logical-canvas`.
- **World or screen.** Draws are in world space and move with the camera, unless they are marked `screen_space`, as a HUD is.

Input comes the other way. The platform turns each operating-system event into an `input/*` message, after the layers above the game — web panels, then widgets — had the chance to take it, so a game never receives the keys typed into a settings dialog.

## Try it

A rectangle that follows the arrow keys, in a WASM extension:

```rust
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

use bones_messages::gfx::{Clear, DrawRect, DrawText, TextAlign};
use bones_messages::guest::{bus, Guest, Inbound};
use bones_messages::input::KeyDown;
use bones_messages::tick::Tick;

static X: AtomicI32 = AtomicI32::new(100);

struct Extension;

impl Guest for Extension {
    fn init() {
        bus::subscribe::<Tick>();
        bus::subscribe::<KeyDown>();
    }

    fn on_message(topic: String, _sender: String, payload: Vec<u8>) -> Option<Vec<u8>> {
        if let Ok(Inbound::KeyDown(key)) = Inbound::decode(&topic, &payload) {
            let step = match key.key { "Left" => -10, "Right" => 10, _ => 0 };
            X.fetch_add(step, Relaxed);
        }
        None
    }

    fn on_tick(_dt: f32) {
        bus::publish(&Clear { r: 20, g: 20, b: 30, a: 255 });
        let x = X.load(Relaxed);
        bus::publish(&DrawRect { x, y: 200, w: 40, h: 40, filled: true, color: (240, 200, 80, 255), layer: 0, screen_space: false });
        bus::publish(&DrawText { text: "arrows move", x: 10, y: 10, size: 16, color: (255, 255, 255, 255), layer: 1, screen_space: true, align: TextAlign::Left });
    }

    fn shutdown() {}
}

bones_messages::guest::export!(Extension);
```

The [sprite-demo](../../../examples/extensions/sprite-demo/README.md) adds a sprite, rotation, tint, and layers; the [keyecho-demo](../../../examples/extensions/keyecho-demo/README.md) logs every kind of input event.

## How to

### Draw an image

Publish `gfx/load-sprite` once with an id and the PNG bytes, then `gfx/draw-sprite` with that id every frame. The source rectangle picks a frame out of a strip; `angle`, `flip_h`, `flip_v`, and `tint` rotate, mirror, and colour it.

### Remove what you drew

`gfx/clear-draw-batch` replaces your batch with an empty one. Only your draws go; everyone else's stay.

### Move and zoom the camera

`gfx/set-camera { x, y, zoom }` sets the one camera every world-space draw goes through. It is kept until changed, and the last sender wins. With the game engine, let game-core own it: `SetCameraFollow` and its siblings in [game core](../game-engine/game-core.md#point-the-camera).

### Split the screen or add a minimap

`gfx/set-view` places a viewport onto the world with a camera of its own: view 0 is the main one, others draw on top, and a zero width removes a view.

### Go fullscreen or change the window size

`gfx/set-display { width, height, fullscreen }` asks for it; the renderer answers with `renderer/display-changed` and the size the system actually gave, which is not always the one asked for. Draw coordinates do not change: the picture is scaled.

### Read keys, the mouse, and gamepads

Subscribe to the `input/*` topics you need. Keys arrive by SDL's name — `A`, `Space`, `Left`, `Return` — the same on every layout. A game should listen to [input actions](../game-engine/input.md) instead, so players can rebind them.

### Let the player type

`input/text` carries the characters the keyboard layout and input method produce, `é` and `Ж` included, separately from the keys. Use it for text fields, and `input/key-down` for `Backspace` and `Return`.

### Save before the window closes

`window/close-requested` is published when the application starts shutting down, before any module stops: the last moment to save.

### Capture a frame

Publish `renderer/capture` with your own id; `renderer/captured` answers with a PNG of the next frame. Scope `0` is the canvas, which works everywhere; scope `1` is the whole window, web panels included. [Devtools](../tools/devtools.md) and `bones-develop screenshot` use this.

### Run without a display

`.offscreen()` draws into memory instead of a window, for tests, CI, and screenshots; `.offscreen_from_env(variable)` does so only when the variable is set. A web panel needs a visible window, so it cannot be combined with `.web()`.

## Reference

| Topic                  | Fields                                                                                           |
| ---------------------- | ------------------------------------------------------------------------------------------------ |
| `gfx/clear`            | `r`, `g`, `b`, `a`: the background colour                                                        |
| `gfx/clear-draw-batch` | none: empties your batch                                                                         |
| `gfx/load-sprite`      | `id`, `png_bytes`                                                                                |
| `gfx/draw-sprite`      | `id`, destination and source rectangles, `layer`, `angle` in degrees, `flip_h`, `flip_v`, `tint` |
| `gfx/draw-rect`        | `x`, `y`, `w`, `h`, `filled`, colour, `layer`, `screen_space`                                    |
| `gfx/draw-line`        | `x1`, `y1`, `x2`, `y2`, colour, `layer`                                                          |
| `gfx/draw-circle`      | `x`, `y`, `radius`, `filled`, colour, `layer`                                                    |
| `gfx/draw-triangle`    | three corners, `filled`, colour, `layer`                                                         |
| `gfx/draw-text`        | `text`, `x`, `y`, `size` in points, colour, `layer`, `screen_space`, `align`                     |
| `gfx/set-camera`       | `x`, `y`, `zoom`                                                                                 |
| `gfx/set-view`         | `view`, its rectangle `x`, `y`, `w`, `h`, and its camera `camera_x`, `camera_y`, `zoom`          |
| `gfx/set-display`      | `width`, `height`, `fullscreen`                                                                  |

Colours are straight-alpha RGBA; the Rust types group them as one `color: (u8, u8, u8, u8)`, and the sprite's as `tint`.

| Topic                                                   | Published by | Carries                                                            |
| ------------------------------------------------------- | ------------ | ------------------------------------------------------------------ |
| `input/key-down`, `input/key-up`                        | platform     | `key`                                                              |
| `input/text`                                            | platform     | `text`                                                             |
| `input/mouse-down`, `input/mouse-up`                    | platform     | `button` (1 is left), `x`, `y` in window coordinates               |
| `input/mouse-move`                                      | platform     | `x`, `y`, and the movement `dx`, `dy`                              |
| `input/mouse-wheel`                                     | platform     | `x`, `y` scroll                                                    |
| `input/gamepad-connected`, `input/gamepad-disconnected` | platform     | `id`                                                               |
| `input/gamepad-button-down`, `input/gamepad-button-up`  | platform     | `id`, `button` by name, such as `South`                            |
| `input/gamepad-axis`                                    | platform     | `id`, `axis` by name, such as `LeftX`, and its `value`             |
| `window/close-requested`                                | kernel       | nothing: shutdown has begun                                        |
| `renderer/logical-canvas`                               | renderer     | `width`, `height` of the coordinate space, when an extension loads |
| `renderer/display-changed`                              | renderer     | `width`, `height` the window actually has after `gfx/set-display`  |
| `renderer/capture`                                      | you          | `request_id`, `scope`                                              |
| `renderer/captured`                                     | renderer     | `request_id`, `scope`, `width`, `height`, `png`; empty on failure  |

Byte layouts are in the [wire format](../../../wit/wire-format.md#gfx).

## Limits

- One camera for the whole scene, plus views; no per-layer camera.
- Text is drawn in one built-in font; game screens in [game UI](../game-engine/game-ui.md) load their own.
- No shaders or custom blend modes.
- Mouse coordinates are window coordinates; turning them into world coordinates is your code's work, or the inspector's through its view.

## Go deeper

- [Design: presentation](../../developer-guide/design/presentation.md) — batches, layers, capture, and input routing.
- Decisions: [ADR-002](../../developer-guide/adr/ADR-002-engine-owned-rendering.md), [ADR-008](../../developer-guide/adr/ADR-008-layered-input-focus.md).
- [The renderer crate](../../../crates/bones-kernel/bones-module-renderer/README.md) — working on the renderer.
