# Behaviours

This page shows how to decide what entities do. A **behaviour** is a small piece of logic that runs for one entity every frame: chase the player, jump when `jump` is pressed, follow a state machine, fade in. You attach one by giving the entity a component with its name. The built-in ones cover common enemies, platformer movement, state machines, tweens, and timers, and your own work the same way.

**Kernel feature:** `game-behaviours` · **Builder:** `GameEngine::new().behaviours()`, or `.areas(...)`, which adds it · **Example:** [`platformer`](../../../crates/bones-engine/examples/platformer/areas/hills/area.json)

## The idea

### A component switches a behaviour on

```json
"components": {
  "health": {"max": 3},
  "chase": {"speed": 60, "awareness": 200},
  "melee": {"range": 24, "damage": 1}
}
```

`health`, `chase`, and `melee` are behaviour names, so this entity gets three behaviour instances, each configured by its value. All of them, with parameters and defaults, are in the [behaviours reference](../reference/behaviours.md). A value a behaviour rejects fails the area check with the reason. Remove the component and the behaviour stops.

### Behaviours propose; the highest priority wins

Several behaviours on one entity may want to move it: chase toward the player, flee when hurt, dash. Each **proposes** a velocity with a priority, and each frame the highest proposal wins. The built-in movement proposes at negative priorities (`flee` -10, `chase` -20, `patrol` -30), a state machine at 5, and a game's own behaviour usually at 10, so your logic overrides the defaults without disabling them.

Three states **hold** an entity: `hurt` after a hit, `attack` during a swing, and `death`. While one lasts, proposals are ignored. Those three belong to the engine, so every game's combat follows the same rules; everything else is behaviours.

### Behaviours meet through events

Behaviours do not call each other. They emit and hear **named events** — `target.near`, `character.landed`, `timer.cooldown` — about an entity. Your game hears them too, on `game/event`. That is how a sensor and a state machine cooperate without knowing each other:

```mermaid
flowchart LR
    sense["sense"] -- "target.near" --> machine["state_machine"]
    machine -- "proposes velocity" --> character["character / physics"]
    character -- "character.landed" --> machine
```

### Targets

Enemies go for **targets**: entities your game declares with `game-behaviours/target`, usually the player. Each actor goes for the nearest one. The area module does not choose targets for you: [the first game](index.md#start-your-own-game) shows how to find the player it spawned. An actor's blow at a target is announced as `game-behaviours/damage`, and what the target loses is up to your code.

## Try it

Make a coin that fades in once and then bobs forever, with no code. In the platformer's [`hills/area.json`](../../../crates/bones-engine/examples/platformer/areas/hills/area.json), add a prefab:

```json
"coin": {
  "sprite": "stone", "draw": [12, 12],
  "components": {
    "tween": [
      {"property": "alpha", "from": 0, "to": 255, "duration": 0.5},
      {"property": "offset", "to": [0, -6], "duration": 0.6, "ease": "quad_in_out", "repeat": "forever", "yoyo": true}
    ]
  }
}
```

and place it in `entities`: `{"prefab": "coin", "at": [140, 110]}`. Run the example:

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo run -p bones-engine --example platformer --features game-area,game-input,devtools
```

The coin above the ledge fades in over half a second, then floats up and down. Two tween entries ran side by side; `yoyo` made every second pass run backwards. Now add `"timer": {"name": "sparkle", "after": 2, "repeat": true}` to its components: every two seconds it announces `timer.sparkle` on `game/event`, ready for your code or a state machine to react.

## How to

### Make an enemy that chases and strikes

```json
"slime": {
  "sprite": "slime", "collider": [10, 8], "body": "kinematic",
  "components": {
    "health": {"max": 2, "hurt": 0.3, "death": 0.5, "rewards": {"coins": 1}},
    "chase": {"speed": 50, "awareness": 160, "stop": 14},
    "melee": {"range": 20, "hit_range": 24, "duration": 0.6, "cooldown": 1.0, "damage": 1}
  }
}
```

Then tell the behaviours who it chases: publish `game-behaviours/target` with the player's entity id. The slime walks toward the player when within 160 units, stops at 14, winds up a swing when within 20, and lands it only if the player is still within 24 at the moment of impact, so a quick player can step away. Hurting it during the wind-up cancels the swing.

The player hits enemies by publishing `game-behaviours/attack`, a swing that strikes the nearest living **actor**, an entity with behaviours, inside the blow's lane, the strip that starts at `x`, `y`, runs `reach` far in its `direction`, and is `half_width` wide to each side; gameplay answers `game-behaviours/hit`, then `game-behaviours/defeated` with the rewards when health runs out.

### Make it patrol, flee, or shoot

```json
"patrol": {"points": [[0, 0], [120, 0]], "speed": 40, "wait": 1.0},
"flee":   {"speed": 90, "distance": 60, "health": 1},
"ranged": {"range": 220, "speed": 180, "cooldown": 1.5, "damage": 1, "kind": "arrow"}
```

A free actor flees first, then attacks in range, then chases, then patrols. A `ranged` shot is announced as `game-behaviours/projectile` with its `kind`; the area module spawns the prefab of that name to show it, and gameplay moves it until it hits, meets a wall, or times out. Actors walk around walls with grid pathfinding, and shoot only with a clear line.

### State machines

For anything with phases — an enemy that warns before charging, a door, a boss — write a `state_machine`:

```json
"sense": {"near": 150},
"state_machine": {
  "initial": "watch",
  "states": {
    "watch":  {"animation": "idle", "move": "stop", "on": {"event:target.near": "windup"}},
    "windup": {"animation": "windup", "move": "stop", "enter": [{"tint": [255, 90, 90, 255]}], "exit": [{"tint": [255, 255, 255, 255]}], "after": [0.5, "charge"]},
    "charge": {"animation": "walk", "move": {"charge": 200}, "strike": {"range": 30, "damage": 1}, "after": [0.4, "rest"]},
    "rest":   {"animation": "idle", "move": "stop", "after": [1.0, "watch"]}
  }
}
```

Read it as a story: it *watches* until `sense` reports the target near, *winds up* for half a second glowing red, *charges* in a straight line hurting what it touches, *rests*, and watches again. A state changes on an event (`on`), after a time (`after`), or while conditions hold (`when`). The machine waits while the engine holds the entity in `hurt`, `attack`, or `death`.

### Animate anything with tweens and timers

`tween` changes a value over time: a sprite's `alpha` or `tint`, its `scale` or `offset`, the entity's `position`, the camera's `zoom`, or a named `value` your code reads. `timer` announces `timer.<name>` once or repeatedly. Both take one entry or an array, and both can be attached without a component by `game-behaviours/tween` and `game-behaviours/timer`.

A `value` tween is how you animate your own numbers, such as a health bar draining on a game screen: each frame announces `tween.value` with `{name, value}`.

### Move a character

The `character` behaviour is a movement controller for anything that walks or jumps. It collects what the entity's other behaviours propose and moves the body through solid ground itself, with gravity, steps, slopes, and snapping to the floor. `run`, `jump`, and `dash` drive it from [input actions](input.md):

```json
"hero": {"collider": [6, 12], "body": "kinematic", "components": {"character": {}, "run": {}, "jump": {"speed": 360}, "dash": {}}}
```

With the area's `gravity` above zero it is a platformer; with zero, a top-down game where `run` moves in four directions. `jump` forgives a press slightly before landing (`buffer`) and slightly after running off a ledge (`coyote`), and releasing early cuts the jump short (`cut`). The controller keeps a `contacts` component and announces `character.landed`, `character.left_floor`, `character.hit_wall`, and `character.hit_ceiling`.

An entity with `"controls": 2` hears local player 2's actions instead of the shared ones ([local players](input.md#play-with-two-players-on-one-screen)).

### Write your own behaviour

A behaviour is a Rust type that implements `Behaviour`. This one, from a real game, dashes toward the target now and then:

<!-- generated: snippet examples/guide/app/src/behaviours.rs#dash -->

```rust
use bones_engine::game_engine::behaviours::{Behaviour, BehaviourCtx, VelocityProposal};

#[derive(Default)]
pub struct Dash {
    speed: f32,
    cooldown: f32,
    wait: f32,
    remaining: f32,
    direction: (f32, f32),
}

impl Behaviour for Dash {
    // The component's value; an error fails the area check.
    fn configure(&mut self, params: &serde_json::Value) -> Result<(), String> {
        self.speed = params["speed"].as_f64().ok_or("lunge requires speed")? as f32;
        self.cooldown = params["cooldown"].as_f64().unwrap_or(1.0) as f32;
        Ok(())
    }

    // Every frame, in the pre-physics phase unless `phase` says otherwise.
    fn tick(&mut self, _entity: u32, ctx: &mut BehaviourCtx<'_>, dt: f32) {
        self.wait = (self.wait - dt).max(0.0);
        if self.remaining <= 0.0 && self.wait <= 0.0 {
            if let (Some((x, y)), Some((_, (tx, ty)))) = (ctx.position, ctx.target) {
                let length = (tx - x).hypot(ty - y).max(1.0);
                self.direction = ((tx - x) / length, (ty - y) / length);
                self.remaining = 0.2;
                self.wait = self.cooldown;
            }
        }
        if self.remaining > 0.0 {
            self.remaining -= dt;
            ctx.propose_velocity(VelocityProposal {
                priority: 10,
                vx: self.direction.0 * self.speed,
                vy: self.direction.1 * self.speed,
            });
        }
    }

    // What the inspector shows for this entity.
    fn inspect(&self) -> serde_json::Value {
        serde_json::json!({"cooldown": self.wait, "dashing": self.remaining > 0.0})
    }
}
```

<!-- /generated -->

Register it on the engine, then use it in data as `"lunge": {"speed": 300}`:

<!-- generated: snippet examples/guide/app/src/behaviours.rs#register -->

```rust
let engine = GameEngine::new().behaviour("lunge", || Box::new(Dash::default()))?;
```

<!-- /generated -->

Registering a built-in name replaces the built-in. Beyond `tick`, a behaviour may implement `attach`, `on_event` for named events, `on_hit`, `phase`, `priority`, `moves` (stop the entity whenever nothing is proposed), and `inspect`, which is what the [inspector](inspector.md) shows of it: return its state, such as a cooldown, and debugging becomes looking.

### Write a behaviour in Lua

A Lua guest implements a behaviour of the same shape with `bones.behaviour(name, spec)`, and the engine calls it directly for every entity with that component. The [Lua guide](../extensions/lua.md#give-an-entity-a-scripted-behaviour) has an example, and the [Lua API](../reference/lua-api.md#behaviours) lists what it can see and do.

Its parameters are checked when it attaches, not by the area check, which runs without guests.

### React to what entities do

| To know                                | Hear                                                                       |
| -------------------------------------- | -------------------------------------------------------------------------- |
| an entity's mode changed               | `game-behaviours/state`: `idle`, `walk`, `attack`, `hurt`, `death`, `gone` |
| a swing hit an actor                   | `game-behaviours/hit`                                                      |
| an actor's attack landed on a target   | `game-behaviours/damage`                                                   |
| an actor was defeated, and its rewards | `game-behaviours/defeated`                                                 |
| anything a behaviour emitted           | `game/event`, filtered by name                                             |

## Reference

### Topics

<!-- generated: topics game-behaviours/ game/ -->

| Topic                              | Fields                                                             | What it does                                                                                                                  |
| ---------------------------------- | ------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `game/event`                       | `name`, `entity`, `data`                                           | A named game event with optional entity and JSON data.                                                                        |
| `game-behaviours/actor`            | `entity_id`, `config`                                              | Declares, or replaces, the behaviours of a game-core entity the sender spawned: health, rewards, chasing, and melee.          |
| `game-behaviours/remove`           | `entity_id`                                                        | Removes an actor's behaviours; the entity stays in game-core.                                                                 |
| `game-behaviours/target`           | `entity_id`                                                        | Adds an entity that actors pursue and hurt, such as a player; each actor goes for the nearest target.                         |
| `game-behaviours/pause`            | `paused`                                                           | Freezes or resumes every actor.                                                                                               |
| `game-behaviours/script-behaviour` | `phase`, `priority`, `moves`, `name`                               | The sender implements behaviours for components of this name; the module calls it directly for every entity that carries one. |
| `game-behaviours/tween`            | `entity_id`, `spec`                                                | Attaches tweens to an entity, replacing those this topic set before.                                                          |
| `game-behaviours/timer`            | `entity_id`, `spec`                                                | Attaches timers to an entity, replacing those this topic set before.                                                          |
| `game-behaviours/gravity`          | `y`                                                                | The world's gravity for characters, down the screen; zero is a world seen from above.                                         |
| `game-behaviours/attack`           | `sequence`, `x`, `y`, `direction`, `reach`, `half_width`, `damage` | One melee swing. The module strikes at most the nearest living actor in the swing's lane; a repeated sequence is ignored.     |
| `game-behaviours/hit`              | `sequence`, `entity_id`, `x`, `y`                                  | The actor a swing struck, where it stood.                                                                                     |
| `game-behaviours/damage`           | `target`, `amount`, `source_x`, `source_y`                         | An actor's attack landed on the target.                                                                                       |
| `game-behaviours/state`            | `entity_id`, `state`                                               | What an actor does now, published when it changes, so its owner can animate it.                                               |
| `game-behaviours/defeated`         | `entity_id`, `x`, `y`, `rewards`                                   | An actor lost its last health.                                                                                                |
| `game-behaviours/untarget`         | `entity_id`                                                        | Removes an entity from the targets actors pursue and hurt.                                                                    |
| `game-behaviours/obstacles`        | `rects`                                                            | The static obstacles actors walk around, replacing earlier ones.                                                              |
| `game-behaviours/projectile`       | `id`, `owner`, `x`, `y`, `vx`, `vy`, `kind`                        | An actor fired a projectile; the module moves it and resolves what it hits.                                                   |
| `game-behaviours/projectile-end`   | `id`, `x`, `y`                                                     | A projectile stopped: it hit a target or an obstacle, or ran out of range.                                                    |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

A direct send of `{"inspect": id}` to `game-behaviours` answers that entity's mode, health, and behaviours.

## Limits

- A character does not push dynamic bodies, and there are no moving platforms.
- Pathfinding plans on a grid of 16-unit cells.
- The three holds — `hurt`, `attack`, `death` — cannot be replaced.

## Go deeper

- Decisions: [ADR-073](../../developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md) (the behaviour contract), [ADR-074](../../developer-guide/architecture/adr/ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md) (actors, state machines, tweens, and the character controller).
- [The module](../../../crates/bones-engine/src/modules/game_engine/behaviours/README.md) — working on the behaviours, and the plain `Actors` type tests use.
