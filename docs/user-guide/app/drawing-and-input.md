# Drawing and input

This page shows how to draw sprites, shapes, and text yourself, move the camera, and read the keyboard, mouse, and gamepads. A game built on the [game engine](../game-engine/index.md) rarely touches this layer, because game-core draws its entities and [input actions](../game-engine/input.md) name its keys; reach for it when you draw something yourself or need an event the higher layers do not give.

**Kernel feature:** `presentation` (default) · **Builder:** `.window(title, width, height)` · **Examples:** [sprite-demo](../../../examples/extensions/sprite-demo/README.md), [keyecho-demo](../../../examples/extensions/keyecho-demo/README.md)

## The idea

`.window(...)` opens a window and brings the **renderer**. Nobody draws into the window directly: every part publishes **draw commands** on `gfx/*`, and once per frame the renderer composites them.

- **Each sender has a batch.** The commands one sender publishes in a frame are its batch, and a new batch replaces its previous one. A batch stays on screen until replaced, so publish the whole picture every frame you change it, and an extension that stops publishing leaves its last frame visible.
- **Layers order the picture.** Every draw has a `layer` from 0 to 255; the renderer draws layers bottom-up and, within a layer, senders in the order they first drew, and each sender's draws in the order it published them.
- **Coordinates are logical.** They are in the window's size at start, whatever the window is resized to; the renderer scales the picture to fit, and announces that size as `renderer/logical-canvas`.
- **World or screen.** Draws are in world space and move with the camera, unless they are marked `screen_space`, as a HUD is.

Input comes the other way. The platform turns each operating-system event into an `input/*` message, after the layers above the game — web panels, then widgets — had the chance to take it, so a game never receives the keys typed into a settings dialog.

## Try it

A rectangle that follows the arrow keys, in a WASM extension:

<!-- generated: snippet examples/guide/extension/src/lib.rs#rectangle -->

```rust
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

use bones_engine_messages::gfx::{Clear, DrawRect, DrawText, TextAlign};
use bones_engine_messages::guest::{bus, Guest, Inbound};
use bones_engine_messages::input::KeyDown;
use bones_engine_messages::tick::Tick;

static X: AtomicI32 = AtomicI32::new(100);

struct Extension;

impl Guest for Extension {
    fn init() {
        bus::subscribe::<Tick>();
        bus::subscribe::<KeyDown>();
    }

    fn on_message(topic: String, _sender: String, payload: Vec<u8>) -> Option<Vec<u8>> {
        if let Ok(Inbound::KeyDown(key)) = Inbound::decode(&topic, &payload) {
            let step = match key.key {
                "Left" => -10,
                "Right" => 10,
                _ => 0,
            };
            X.fetch_add(step, Relaxed);
        }
        None
    }

    fn on_tick(_dt: f32) {
        bus::publish(&Clear {
            r: 20,
            g: 20,
            b: 30,
            a: 255,
        });
        let x = X.load(Relaxed);
        bus::publish(&DrawRect {
            x,
            y: 200,
            w: 40,
            h: 40,
            filled: true,
            color: (240, 200, 80, 255),
            layer: 0,
            screen_space: false,
        });
        bus::publish(&DrawText {
            text: "arrows move",
            x: 10,
            y: 10,
            size: 16,
            color: (255, 255, 255, 255),
            layer: 1,
            screen_space: true,
            align: TextAlign::Left,
        });
    }

    fn shutdown() {}
}

bones_engine_messages::guest::export!(Extension);
```

<!-- /generated -->

[Testing an extension](../tools/testing.md#try-it) checks this one without a window. The [sprite-demo](../../../examples/extensions/sprite-demo/README.md) adds a sprite, rotation, tint, and layers; the [keyecho-demo](../../../examples/extensions/keyecho-demo/README.md) logs every kind of input event.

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

`input/text` carries the characters the keyboard layout and input method produce, `é` and `Ж` included, separately from the keys. Use it for text fields, and `input/key-down` for `Backspace` and `Return`. Subscribe while the player types and not all the time: the subscription turns on the system's text input, which can open an input method or an on-screen keyboard. A subscription to `*` alone does not turn it on.

### Save before the window closes

`window/close-requested` is published when the application starts shutting down, before any module stops: the last moment to save.

### Capture a frame

Publish `renderer/capture` with your own id; `renderer/captured` answers with a PNG of the next frame. Scope `0` is the canvas, which works everywhere; scope `1` is the whole window, web panels included. [Devtools](../tools/devtools.md) and `bones-develop app screenshot` use this.

### Run without a display

`.offscreen()` draws into memory instead of a window, for tests, CI, and screenshots; `.offscreen_from_env(variable)` does so only when the variable is set. A web panel needs a visible window, so it cannot be combined with `.web()`.

## Reference

<!-- generated: topics gfx/ -->

| Topic                  | Fields                                                                                                                                                     | What it does                                                                                                |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `gfx/clear`            | `r`, `g`, `b`, `a`                                                                                                                                         | Sets the colour the frame is cleared to.                                                                    |
| `gfx/clear-draw-batch` | none                                                                                                                                                       | Replaces the sender's draws with an empty batch; everyone else's stay.                                      |
| `gfx/load-sprite`      | `id`, `png_bytes`                                                                                                                                          | Decodes a PNG once and keeps it under an id for `gfx/draw-sprite`.                                          |
| `gfx/draw-sprite`      | `id`, `dst_x`, `dst_y`, `dst_w`, `dst_h`, `src_x`, `src_y`, `src_w`, `src_h`, `layer`, `angle`, `flip_h`, `flip_v`, `tint_r`, `tint_g`, `tint_b`, `tint_a` | Draws part of a loaded sprite, scaled, rotated, flipped, and tinted.                                        |
| `gfx/draw-rect`        | `x`, `y`, `w`, `h`, `filled`, `r`, `g`, `b`, `a`, `layer`, `screen_space`                                                                                  | Draws a rectangle, filled or outlined, in world or screen space.                                            |
| `gfx/draw-line`        | `x1`, `y1`, `x2`, `y2`, `r`, `g`, `b`, `a`, `layer`                                                                                                        | Draws a line in world space.                                                                                |
| `gfx/draw-circle`      | `x`, `y`, `radius`, `filled`, `r`, `g`, `b`, `a`, `layer`                                                                                                  | Draws a circle, filled or outlined, in world space.                                                         |
| `gfx/draw-triangle`    | `x1`, `y1`, `x2`, `y2`, `x3`, `y3`, `filled`, `r`, `g`, `b`, `a`, `layer`                                                                                  | Draws a triangle, filled or outlined, in world space.                                                       |
| `gfx/draw-text`        | `text`, `x`, `y`, `size`, `r`, `g`, `b`, `a`, `layer`, `screen_space`, `align`                                                                             | `text` comes **first** and is length-prefixed, because fixed fields follow it.                              |
| `gfx/set-camera`       | `x`, `y`, `zoom`                                                                                                                                           | Sets the one camera every world-space draw goes through; kept until changed, and the last sender wins.      |
| `gfx/set-view`         | `view`, `x`, `y`, `w`, `h`, `camera_x`, `camera_y`, `zoom`                                                                                                 | A viewport onto the world with its own camera; view 0 places the main one, and a zero width removes a view. |
| `gfx/set-display`      | `width`, `height`, `fullscreen`                                                                                                                            | Asks for a window size and fullscreen; `renderer/display-changed` reports what the system applied.          |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

Colours are straight-alpha RGBA; the Rust types group them as one `color: (u8, u8, u8, u8)`, and the sprite's as `tint`.

<!-- generated: topics input/ window/ renderer/ -->

| Topic                                                   | Fields                                          | What it does                                                                                                                                                                                 |
| ------------------------------------------------------- | ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `window/close-requested`                                | none                                            | Published by the kernel when the application starts shutting down, before any module stops: the last moment to save.                                                                         |
| `input/key-down`, `input/key-up`                        | `key`                                           | Published by the platform when a key goes down or up, unless a web panel or widget above the game took it.                                                                                   |
| `input/mouse-down`, `input/mouse-up`                    | `button`, `x`, `y`                              | Published by the platform when a mouse button goes down or up over the game.                                                                                                                 |
| `input/mouse-move`                                      | `x`, `y`, `dx`, `dy`                            | Published by the platform when the pointer moves over the game.                                                                                                                              |
| `input/text`                                            | `text`                                          | Characters the player typed, as the keyboard layout and input method make them.                                                                                                              |
| `input/mouse-wheel`                                     | `x`, `y`                                        | Published by the platform when the wheel or touchpad scrolls over the game.                                                                                                                  |
| `input/gamepad-connected`, `input/gamepad-disconnected` | `id`                                            | Published by the platform when a gamepad is connected or disconnected.                                                                                                                       |
| `input/gamepad-button-down`, `input/gamepad-button-up`  | `id`, `button`                                  | Published by the platform when a gamepad button goes down or up.                                                                                                                             |
| `input/gamepad-axis`                                    | `id`, `axis`, `value`                           | Published by the platform when a gamepad stick or trigger moves.                                                                                                                             |
| `renderer/display-changed`, `renderer/logical-canvas`   | `width`, `height`                               | Published by the renderer: the window size after `gfx/set-display` (`display-changed`), or the fixed coordinate space every draw uses, announced when an extension loads (`logical-canvas`). |
| `renderer/capture`                                      | `request_id`, `scope`                           | Asks the renderer for an image of the next frame it presents. Published to the renderer, unlike the rest of `renderer/*`.                                                                    |
| `renderer/captured`                                     | `request_id`, `scope`, `width`, `height`, `png` | The reply to `renderer/capture`: for the canvas, published once that frame is drawn and before it is shown; for the window, once it is shown.                                                |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

## Limits

- One camera for the whole scene, plus views; no per-layer camera.
- Text is drawn in one built-in font; game screens in [game UI](../game-engine/game-ui.md) load their own.
- No shaders or custom blend modes.
- Mouse coordinates are window coordinates; turning them into world coordinates is your code's work, or the inspector's through its view.

## Go deeper

- [Design: presentation](../../developer-guide/design/presentation.md) — batches, layers, capture, and input routing.
- Decisions: [ADR-002](../../developer-guide/architecture/adr/ADR-002-engine-owned-rendering.md), [ADR-008](../../developer-guide/architecture/adr/ADR-008-layered-input-focus.md).
- [The renderer module](../../../crates/bones-engine/src/modules/renderer/README.md) — working on the renderer.
