# bones-game-engine-effects

Screen fades and particle bursts, drawn above the scene and below game screens ([ADR-060](../../../../docs/developer-guide/adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md)). Camera shake is game-core's `EntityOp::ShakeCamera`, because game-core owns the camera.

Native games register named effect factories and start instances with `effects/play`, supplying an id and JSON parameters. `effects/stop` stops an instance by id, and `effects/pause` holds them all where they are. Each active effect updates and contributes draw commands until it finishes. A script implements an effect with [`bones.effect`](../../bones-module-lua/README.md#behaviours-and-effects).

## Quick start

Add it to the [game engine](../README.md) (kernel feature `game-effects`):

```rust
use bones_kernel::game_engine::GameEngine;

Kernel::new().window("My game", 800, 600).game_engine(GameEngine::new().effects()).run()?;
```

Then publish effects from anywhere:

```rust
use bones_messages::effects::{Fade, Particles};

// Open the area out of black.
bus.publish(&Fade { r: 0, g: 0, b: 0, a: 255, duration: 0.0 });
bus.publish(&Fade { r: 0, g: 0, b: 0, a: 0, duration: 0.5 });
// Sparks where an enemy fell.
bus.publish(&Particles { x: 300.0, y: 200.0, count: 14, speed: 90.0, life: 0.45, size: 4.0, r: 150, g: 230, b: 140, a: 255 });
```

## Topics

| Topic                   | Meaning                                                                                                                                 |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `effects/fade`          | fade a full-screen colour to opacity `a` over `duration` seconds, from the current opacity; `a = 0` fades it out                        |
| `effects/play`          | start, or replace, the effect `name` as instance `id` with JSON `params`                                                                |
| `effects/stop`          | stop instance `id`                                                                                                                      |
| `effects/pause`         | freeze every effect where it is, or let them go on                                                                                      |
| `effects/script-effect` | the sender implements the effect of this name and is called directly for each instance                                                  |
| `effects/particles`     | a burst of `count` square particles in world space, spread evenly around `(x, y)`, flying out at `speed` and fading over `life` seconds |

- The fade is drawn in screen space and the particles in world space, both on gfx layer 200.
- At most 512 particles live at once; a burst beyond that keeps the newest.
- When nothing is left to draw, the module clears its draw batch.

Field layouts are in [wire-format.md](../../../../wit/wire-format.md#effects).

## Without the engine

`EffectsState` is the same logic as a plain type: `fade`, `burst`, `tick`, and `rects`. Tests use it directly.
