# Effects

This page covers short-lived visuals: screen fades, particle bursts, and effects of your own such as a damage flash. They draw above the world and below game screens, and finish by themselves.

**Kernel feature:** `game-effects` · **Builder:** `GameEngine::new().effects()`

## The idea

An effect is fire-and-forget. You publish one message — fade to black, burst of sparks here, play `flash` — and the effects module runs it every frame until it is done, then clears its drawing. Nothing in your game has to keep a timer.

Two effects are built in, each with its own topic: a full-screen **fade** and world-space **particles**. Anything else is a **named effect**: a small type you register under a name and start with `game-effects/play`, as many instances at once as you like, each with an id you choose.

Camera shake is not here: game-core owns the camera, so it is game-core's `ShakeCamera` ([game-core](game-core.md#point-the-camera)).

## Try it

Open an area out of black, and throw sparks where an enemy fell:

<!-- generated: snippet examples/guide/guest/src/effects.rs#built-in -->

```rust
use bones_engine_messages::game_effects::{Fade, Particles};

// Black at once, then fade it out over half a second.
bus::publish(&Fade {
    r: 0,
    g: 0,
    b: 0,
    a: 255,
    duration: 0.0,
});
bus::publish(&Fade {
    r: 0,
    g: 0,
    b: 0,
    a: 0,
    duration: 0.5,
});

// Fourteen green sparks flying out from (300, 200).
bus::publish(&Particles {
    x: 300.0,
    y: 200.0,
    count: 14,
    speed: 90.0,
    life: 0.45,
    size: 4.0,
    r: 150,
    g: 230,
    b: 140,
    a: 255,
});
```

<!-- /generated -->

A fade goes from wherever the current fade is to opacity `a`, so fading in after fading out needs no bookkeeping.

## How to

### Write your own effect

An effect implements `Effect`: `start` reads its parameters, `tick` advances it and says whether it is still running, and `draw` adds draw commands. This flash, from a real game, whitens the screen and fades:

<!-- generated: snippet examples/guide/app/src/effects.rs#flash -->

```rust
use bones_engine::game_engine::effects::{DrawList, Effect};
use bones_engine::messages::gfx::DrawRect;

#[derive(Default)]
pub struct Flash {
    remaining: f32,
    duration: f32,
}

impl Effect for Flash {
    fn start(&mut self, params: &serde_json::Value) -> Result<(), String> {
        self.duration = params["duration"]
            .as_f64()
            .ok_or("flash requires a duration")? as f32;
        self.remaining = self.duration;
        Ok(())
    }

    fn tick(&mut self, dt: f32) -> bool {
        self.remaining = (self.remaining - dt).max(0.0);
        self.remaining > 0.0
    }

    fn draw(&self, out: &mut DrawList) {
        let alpha = (100.0 * self.remaining / self.duration) as u8;
        out.rectangles.push(DrawRect {
            x: 0,
            y: 0,
            w: 1 << 16,
            h: 1 << 16,
            filled: true,
            color: (255, 255, 255, alpha),
            layer: 200,
            screen_space: true,
        });
    }
}
```

<!-- /generated -->

Register it, then start it from anywhere, including a state machine's `{"effect": {...}}` action:

<!-- generated: snippet examples/guide/app/src/effects.rs#register -->

```rust
let engine = GameEngine::new()
    .effects()
    .effect("flash", || Box::new(Flash::default()))?;
```

<!-- /generated -->

<!-- generated: snippet examples/guide/guest/src/effects.rs#play -->

```rust
use bones_engine_messages::game_effects::Play;

bus::publish(&Play {
    name: "flash",
    id: 1,
    params: r#"{"duration": 0.2}"#,
});
```

<!-- /generated -->

Playing an id that is already running replaces it; `game-effects/stop` ends one early.

### Write an effect in Lua

A Lua guest implements one with `bones.effect(name, spec)`, with `start`, `tick`, and `draw` that returns rectangles ([Lua API](../reference/lua-api.md#effects)).

### Hold effects still while paused

`game-effects/pause` freezes every effect where it is. The [state stack](states.md) sends it for you when a state pauses effects.

## Reference

<!-- generated: topics game-effects/ -->

| Topic                        | Fields                                                         | What it does                                                                                                                     |
| ---------------------------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `game-effects/pause`         | `paused`                                                       | Freezes or resumes every effect and particle where it is.                                                                        |
| `game-effects/fade`          | `r`, `g`, `b`, `a`, `duration`                                 | Fades a full-screen colour to opacity `a` over `duration` seconds, above the scene and below game screens; `a = 0` fades it out. |
| `game-effects/particles`     | `x`, `y`, `count`, `speed`, `life`, `size`, `r`, `g`, `b`, `a` | A burst of square particles in world space, flying outward and fading over `life` seconds.                                       |
| `game-effects/play`          | `name`, `id`, `params`                                         | Starts or replaces an effect instance.                                                                                           |
| `game-effects/stop`          | `id`                                                           | Stops an effect instance by id.                                                                                                  |
| `game-effects/script-effect` | `name`                                                         | The sender implements the effect of this name; effects calls it directly to start and advance each instance.                     |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

- Fades are drawn in screen space and particles in world space, both on gfx layer 200.
- At most 512 particles live at once; a burst beyond that keeps the newest.
- An `Effect` may draw rectangles and sprites, and advances in the presentation phase unless its `phase` says otherwise.

## Limits

- Each burst's particles are squares of one colour.
- Fades and particles draw under game screens, whatever layer a screen names; for anything above a menu, use a game screen instead.

## Go deeper

- Decisions: [ADR-072](../../developer-guide/architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md) (fades and particles as a part), [ADR-073](../../developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md) (registered effects).
- [The module](../../../crates/bones-engine/src/modules/game_engine/effects/README.md) — working on effects.
