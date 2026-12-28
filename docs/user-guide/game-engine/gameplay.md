# Gameplay

What entities *do*. A **behaviour** is a small piece of logic that runs for one entity every frame — chase the player, jump when `jump` is pressed, follow a state machine, fade in. You attach one by giving the entity a component with its name; the built-in ones cover common enemies, platformer movement, state machines, tweens, and timers, and your own register the same way.

**Kernel feature:** `gameplay` · **Builder:** `GameEngine::new().gameplay()`, or `.areas(...)`, which adds it · **Example:** [`platformer`](../../../crates/bones-engine/examples/platformer/areas/hills/area.json)

## The idea

### A component switches a behaviour on

```json
"components": {
  "health": {"max": 3},
  "chase": {"speed": 60, "awareness": 200},
  "melee": {"range": 24, "damage": 1}
}
```

`health`, `chase`, and `melee` are behaviour names, so this entity gets three behaviour instances, each configured by its value. A value a behaviour rejects fails the area check with the reason. Remove the component and the behaviour stops.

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

Enemies go for **targets**: entities your game declares with `gameplay/target`, usually the player. Each actor goes for the nearest one. The area module does not choose targets for you.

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

```sh
cargo run -p bones-engine --example platformer --features area,game-input,devtools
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

Then tell gameplay who it chases: `bus::publish(&Target { entity_id: PLAYER })`. The slime walks toward the player when within 160 units, stops at 14, winds up a swing when within 20, and lands it only if the player is still within 24 at the moment of impact, so a quick player can step away. Hurting it during the wind-up cancels the swing.

The player hits enemies by publishing `gameplay/attack`, a swing that strikes the nearest living actor in its lane; gameplay answers `gameplay/hit`, then `gameplay/defeated` with the rewards when health runs out.

### Make it patrol, flee, or shoot

```json
"patrol": {"points": [[0, 0], [120, 0]], "speed": 40, "wait": 1.0},
"flee":   {"speed": 90, "distance": 60, "health": 1},
"ranged": {"range": 220, "speed": 180, "cooldown": 1.5, "damage": 1, "kind": "arrow"}
```

A free actor flees first, then attacks in range, then chases, then patrols. A `ranged` shot is announced as `gameplay/projectile` with its `kind`; the area module spawns the prefab of that name to show it, and gameplay moves it until it hits, meets a wall, or times out. Actors walk around walls with grid pathfinding, and shoot only with a clear line.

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

`tween` changes a value over time: a sprite's `alpha` or `tint`, its `scale` or `offset`, the entity's `position`, the camera's `zoom`, or a named `value` your code reads. `timer` announces `timer.<name>` once or repeatedly. Both take one entry or an array, and both can be attached without a component by `gameplay/tween` and `gameplay/timer`.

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

<!-- generated: snippet examples/guide/app/src/gameplay.rs#dash -->

```rust
use bones_engine::game_engine::gameplay::{Behaviour, BehaviourCtx, VelocityProposal};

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
        self.speed = params["speed"].as_f64().ok_or("dash requires speed")? as f32;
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

Register it on the engine, then use it in data as `"dash": {"speed": 300}`:

<!-- generated: snippet examples/guide/app/src/gameplay.rs#register -->

```rust
let engine = GameEngine::new().behaviour("dash", || Box::new(Dash::default()))?;
```

<!-- /generated -->

Registering a built-in name replaces the built-in. Beyond `tick`, a behaviour may implement `attach`, `on_event` for named events, `on_hit`, `phase`, `priority`, `moves` (stop the entity whenever nothing is proposed), and `inspect`, which is what the [inspector](inspector.md) shows of it: return its state, such as a cooldown, and debugging becomes looking.

### Write a behaviour in Lua

A Lua guest implements a behaviour with the same shape, through `bones.behaviour(name, spec)`; the engine calls it directly for every entity carrying the component ([Lua extensions](../extensions/lua.md)):

```lua
bones.behaviour("circle", {
    moves = true,
    configure = function(params)
        if type(params.speed) ~= "number" then return "speed must be a number" end
    end,
    tick = function(ctx, dt)
        ctx.memory.angle = (ctx.memory.angle or 0) + dt
        ctx:propose(math.cos(ctx.memory.angle) * ctx.params.speed, math.sin(ctx.memory.angle) * ctx.params.speed)
    end,
})
```

A Lua behaviour's parameters are checked when it attaches, not by the area check, which runs without guests.

### React to what entities do

| To know                                | Hear                                                                |
| -------------------------------------- | ------------------------------------------------------------------- |
| an entity's mode changed               | `gameplay/state`: `idle`, `walk`, `attack`, `hurt`, `death`, `gone` |
| a swing hit an actor                   | `gameplay/hit`                                                      |
| an actor's attack landed on a target   | `gameplay/damage`                                                   |
| an actor was defeated, and its rewards | `gameplay/defeated`                                                 |
| anything a behaviour emitted           | `game/event`, filtered by name                                      |

## Reference

### Built-in behaviours

| Component       | Parameters, with defaults                                                                        |
| --------------- | ------------------------------------------------------------------------------------------------ |
| `health`        | `max` 1, `rewards` `{}`, `half` `[16, 16]` (the box a swing must touch), `hurt` 0 s, `death` 0 s |
| `chase`         | `speed`, `awareness` (start within), `stop` (stop at)                                            |
| `melee`         | `range`, `hit_range`, `duration`, `impact` 0.5 (fraction of `duration`), `cooldown`, `damage` 1  |
| `ranged`        | `range`, `speed`, `cooldown`, `damage`, `life` 2 s, `radius`, `kind`                             |
| `patrol`        | `points`, `speed`, `wait`                                                                        |
| `flee`          | `speed`, `distance`, `health` (flee only at that health or less)                                 |
| `sense`         | `near`, `far`: announces `target.near` and `target.far`                                          |
| `state_machine` | `initial`, `states` (below)                                                                      |
| `tween`         | an entry or an array (below)                                                                     |
| `timer`         | `name`, `after`, `repeat`: announces `timer.<name>`                                              |
| `character`     | `gravity_scale` 1, `max_fall` 600, `max_slope` 46°, `step` 8, `snap` 8                           |
| `run`           | `speed` 120, `factor` 1.8 while `run` is held; hears `move`, or `move_left` … `move_down`        |
| `jump`          | `action` `jump`, `speed` 330, `buffer` 0.1 s, `coyote` 0.1 s, `cut` 0.4                          |
| `dash`          | `action` `dash`, `speed` 380, `duration` 0.18 s, `cooldown` 0.5 s                                |

`controls` (a player number) is a plain component the movement behaviours read.

### State fields

| Field           | Meaning                                                                                                                                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `animation`     | the sprite state to show                                                                                                                                                                                          |
| `enter`, `exit` | actions: `{"animate": state}`, `{"sound": id or name}`, `{"effect": {name, id, params}}`, `{"emit": name}`, `{"enable": behaviour}`, `{"disable": behaviour}`, `{"tint": [r, g, b, a]}`, `{"set": {name, value}}` |
| `move`          | `"stop"`, `{"toward": speed}`, `{"away": speed}`, or `{"charge": speed}`, which keeps its first heading                                                                                                           |
| `strike`        | `{range, damage}`: hurts a target within range, once per visit                                                                                                                                                    |
| `on`            | `"event:<name>"` → state, for events about this entity or about none                                                                                                                                              |
| `after`         | `[seconds, state]`                                                                                                                                                                                                |
| `when`          | `[{near, far, component, field, equals, at_least, at_most, to}]`: taken while all it names holds; the component `health` is the health left                                                                       |

### Tween fields

| Field               | Meaning                                                                                |
| ------------------- | -------------------------------------------------------------------------------------- |
| `property`          | `alpha`, `tint`, `scale`, `offset`, `position`, `zoom`, or `value`                     |
| `from`, `to`        | a number, `[r, g, b, a]`, or `[x, y]`; without `from` it starts from the current value |
| `duration`, `delay` | seconds                                                                                |
| `ease`              | `linear`, or `quad`, `cubic`, `back`, `elastic` with `_in`, `_out`, or `_in_out`       |
| `repeat`            | extra passes, or `"forever"`                                                           |
| `yoyo`              | every second pass runs backwards                                                       |
| `name`              | announces `tween.done` when it ends, and labels a `value`                              |

### What a behaviour can do through `BehaviourCtx`

| Read                                                                         | Act                                                                           |
| ---------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| `position`, `velocity`, `target`, `health()`, `is_busy()`, `machine_state()` | `propose_velocity`, `launch`, `cut_rise`                                      |
| `component(entity, name)`, `components`, `queries`                           | `set_component`, `set_component_of`                                           |
| `action_axis`, `action_held`, `action_pressed`, `action_released`            | `emit` a named event, `send` a message                                        |
| `contacts()`, `gravity()`, `target_distance()`                               | `damage`, `shoot`, `begin_attack`                                             |
| `clear_shot(to)`, `blocked(at)`, `steer(goal, speed)`                        | `play_effect`, `play_sound`, `animate`, `enable`, `disable` another behaviour |

### The actor format

The older way to give an entity behaviours, still accepted by `gameplay/actor` and a prefab's `actor` field: one object whose `health`, `rewards`, `half`, `hurt`, `death`, `chase`, `melee`, `ranged`, `patrol`, and `flee` fields build the behaviours of the same names. A component of the same name replaces the actor format's.

### Topics

<!-- generated: topics gameplay/ game/ -->

| Topic                       | Fields                                                             | What it does                                                                                                                |
| --------------------------- | ------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------- |
| `game/event`                | `name`, `entity`, `data`                                           | A named game event with optional entity and JSON data.                                                                      |
| `gameplay/actor`            | `entity_id`, `config`                                              | Declares, or replaces, the behaviours of a game-core entity the sender spawned: health, rewards, chasing, and melee.        |
| `gameplay/remove`           | `entity_id`                                                        | Removes an actor's behaviours; the entity stays in game-core.                                                               |
| `gameplay/target`           | `entity_id`                                                        | Adds an entity that actors pursue and hurt, such as a player; each actor goes for the nearest target.                       |
| `gameplay/pause`            | `paused`                                                           | Freezes or resumes every actor.                                                                                             |
| `gameplay/script-behaviour` | `phase`, `priority`, `moves`, `name`                               | The sender implements behaviours for components of this name; gameplay calls it directly for every entity that carries one. |
| `gameplay/tween`            | `entity_id`, `spec`                                                | Attaches tweens to an entity, replacing those this topic set before.                                                        |
| `gameplay/timer`            | `entity_id`, `spec`                                                | Attaches timers to an entity, replacing those this topic set before.                                                        |
| `gameplay/gravity`          | `y`                                                                | The world's gravity for characters, down the screen; zero is a world seen from above.                                       |
| `gameplay/attack`           | `sequence`, `x`, `y`, `direction`, `reach`, `half_width`, `damage` | One melee swing. The module strikes at most the nearest living actor in the swing's lane; a repeated sequence is ignored.   |
| `gameplay/hit`              | `sequence`, `entity_id`, `x`, `y`                                  | The actor a swing struck, where it stood.                                                                                   |
| `gameplay/damage`           | `target`, `amount`, `source_x`, `source_y`                         | An actor's attack landed on the target.                                                                                     |
| `gameplay/state`            | `entity_id`, `state`                                               | What an actor does now, published when it changes, so its owner can animate it.                                             |
| `gameplay/defeated`         | `entity_id`, `x`, `y`, `rewards`                                   | An actor lost its last health.                                                                                              |
| `gameplay/untarget`         | `entity_id`                                                        | Removes an entity from the targets actors pursue and hurt.                                                                  |
| `gameplay/obstacles`        | `rects`                                                            | The static obstacles actors walk around, replacing earlier ones.                                                            |
| `gameplay/projectile`       | `id`, `owner`, `x`, `y`, `vx`, `vy`, `kind`                        | An actor fired a projectile; the module moves it and resolves what it hits.                                                 |
| `gameplay/projectile-end`   | `id`, `x`, `y`                                                     | A projectile stopped: it hit a target or an obstacle, or ran out of range.                                                  |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

A direct send of `{"inspect": id}` to `gameplay` answers that entity's mode, health, and behaviours.

## Limits

- A character does not push dynamic bodies, and there are no moving platforms.
- Pathfinding plans on a grid of 16-unit cells.
- The three holds — `hurt`, `attack`, `death` — cannot be replaced.

## Go deeper

- Decisions: [ADR-057](../../developer-guide/architecture/adr/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md), [ADR-061](../../developer-guide/architecture/adr/ADR-061-game-engine-extension-contracts.md) (the behaviour contract), [ADR-062](../../developer-guide/architecture/adr/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md) (state machines and tweens), [ADR-063](../../developer-guide/architecture/adr/ADR-063-characters-are-moved-by-a-built-in-controller.md) (the character controller).
- [The module](../../../crates/bones-engine/src/modules/game_engine/gameplay/README.md) — working on gameplay, and the plain `Actors` type tests use.
