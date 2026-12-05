# bones-game-engine-gameplay

Behaviours most action games share — health, rewards, chasing, and a wind-up melee attack — attached to game-core entities by configuration instead of code ([ADR-057](../../../../docs/developer-guide/adr/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md)).

Every behaviour, built in or written by a game, implements one contract: a component with a registered behaviour name configures one instance for that entity ([ADR-061](../../../../docs/developer-guide/adr/ADR-061-game-engine-extension-contracts.md)).

Actor navigation includes the map's collision rectangles as well as fixed placed bodies. Ranged actors fire only when the line to their target is clear of those obstacles.

## Quick start

Add it to the [game engine](../README.md) (kernel feature `gameplay`):

```rust
use bones_kernel::game_engine::GameEngine;

Kernel::new().game_engine(GameEngine::new().gameplay()).run()?;
```

An owner spawns an entity in game-core, then declares it an actor and names the target:

```rust
use bones_messages::gameplay::{Actor, Target};

bus.publish(&Actor { entity_id: 7, config: r#"{"health": 2, "rewards": {"experience": 1}}"# });
bus.publish(&Target { entity_id: 1 });
```

## The actor format

Every field is optional; `{}` is an actor with one health and no rewards that never moves or attacks.

| Field     | Default    | Meaning                                                                                                            |
| --------- | ---------- | ------------------------------------------------------------------------------------------------------------------ |
| `health`  | `1`        | hits it takes before it is defeated                                                                                |
| `rewards` | `{}`       | counts granted on defeat, such as `{"coins": 2}`                                                                   |
| `half`    | `[16, 16]` | half extents of the box a swing must touch                                                                         |
| `hurt`    | `0`        | seconds in `hurt` after a hit it survives; `0` skips the state                                                     |
| `death`   | `0`        | seconds `death` lasts before the actor is `gone`                                                                   |
| `chase`   | none       | `{speed, awareness, stop}`: walks toward the target within `awareness`, stopping at `stop`                         |
| `melee`   | none       | `{range, hit_range, duration, impact, cooldown, damage}`: a wind-up attack, described below                        |
| `ranged`  | none       | `{range, speed, cooldown, damage, life, radius, kind}`: shoots a projectile at the target within `range`           |
| `patrol`  | none       | `{points, speed, wait}`: walks the points in a loop, waiting `wait` seconds at each, while no target is near       |
| `flee`    | none       | `{speed, distance, health}`: runs from a target closer than `distance`; with `health`, only at that health or less |

A melee attack starts when the target is within `range`. It lands at `impact` (a fraction of `duration`, default `0.5`) only if the target is still within `hit_range`, so the target can step away; hurting the actor during the wind-up cancels it. `cooldown` separates attacks, and `damage` (default `1`) is what the target loses.

An actor without `chase`, `melee`, `patrol`, or `flee` is never sent a velocity, so a pushable box stays pushable.

**Targets.** `gameplay/target` adds an entity to the targets and `gameplay/untarget` removes it; each actor goes for the nearest one.

**Obstacles.** `gameplay/obstacles` sets the boxes actors walk around: when the straight line to where an actor is going crosses one, it follows a grid A* path (16-unit cells) instead. The area module sends the boxes of its fixed bodies.

**Projectiles.** A `ranged` shot is announced as `gameplay/projectile` with an id and the `kind` from the actor's configuration, so an owner can show it. The module moves it; it ends on a target within `radius` (dealing `damage`), at an obstacle, or after `life` seconds (default `2`), announced as `gameplay/projectile-end`.

**Priority.** A free actor flees first, then attacks in melee range, then chases a target within `awareness`, then patrols. A ranged actor shoots whenever its cooldown allows, whatever it does.

## Behaviours

The actor format builds the built-in behaviours `chase`, `melee`, `ranged`, `patrol`, and `flee`. Each is also a component of its own, taking the same parameters, and so is `health` (`{max, rewards, half, hurt, death}`). A component replaces the actor format's behaviour of the same name.

A game registers its own on the engine, and may replace a built-in one:

```rust
GameEngine::new().behaviour("dash", || Box::new(Dash::default()))?
```

An instance runs in the frame phase it declares, receives named events, and acts through its `BehaviourCtx`: it proposes velocities, reads and writes components, queries the world, emits events, damages, shoots, animates, and enables or disables the entity's other behaviours. Parameters it rejects fail the area check.

A script implements one with [`bones.behaviour`](../../bones-module-lua/README.md#behaviours-and-effects): it announces the name with `gameplay/script-behaviour`, and the module calls it directly for every entity carrying that component, including entities spawned before it loaded. Its parameters are checked when it attaches, not by the area check, which runs without guests.

**Arbitration.** The velocity proposal with the highest priority wins each tick; a tie goes to the behaviour that ran first, and `Behaviour::priority` sets the run order. The built-in movement proposes at negative priorities (`flee` -10, `chase` -20, `patrol` -30), so a game's proposal at `0` or above overrides it. `hurt`, `attack`, and `death` hold the entity: proposals are ignored while one lasts. An entity with a behaviour that `moves` is stopped whenever nothing is proposed.

**Inspecting.** `{"inspect": id}` sent to `gameplay` answers an entity's mode, health, and behaviours in tick order, each with what its `Behaviour::inspect` returns; a state machine names its state. The [inspector](../inspector/README.md) asks it.

## State machines

`state_machine` writes an enemy, a door, or a boss as data. This one notices its target, warns, charges, and rests:

```json
"components": {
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
}
```

| State field     | Meaning                                                                                                                                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `animation`     | the sprite state to show                                                                                                                                                                                          |
| `enter`, `exit` | actions: `{"animate": state}`, `{"sound": id or name}`, `{"effect": {name, id, params}}`, `{"emit": name}`, `{"enable": behaviour}`, `{"disable": behaviour}`, `{"tint": [r, g, b, a]}`, `{"set": {name, value}}` |
| `move`          | `"stop"`, `{"toward": speed}`, `{"away": speed}`, or `{"charge": speed}`, which keeps its first heading                                                                                                           |
| `strike`        | `{range, damage}`: hurts a target within range, once per visit                                                                                                                                                    |
| `on`            | `"event:<name>"` to a state, for events about this entity or about none                                                                                                                                           |
| `after`         | `[seconds, state]`                                                                                                                                                                                                |
| `when`          | `[{near, far, component, field, equals, at_least, at_most, to}]`: taken while all it names holds; the component `health` is the health left                                                                       |

A machine's movement proposes at priority `5`: above the built-in movement, below a game's `10`. It waits while the entity is held in `hurt`, `attack`, or `death`, though events still move it. A state's sound name plays the area's sound of that name.

`sense` (`{near, far}`) announces `target.near` and `target.far` about its entity.

## Characters

The `character` behaviour is the movement controller. It takes what the entity's other behaviours propose, moves its kinematic body through the world's solid colliders — map tiles and fixed bodies — one axis at a time, and has the final word on the velocity. Gravity comes from the world (`gameplay/gravity`, an area's `gravity`): with none the world is seen from above, and proposals move the entity both ways; with some, they move it across and the controller does the falling.

| Behaviour   | Parameters and their defaults                                                              |
| ----------- | ------------------------------------------------------------------------------------------ |
| `character` | `gravity_scale` 1, `max_fall` 600, `max_slope` 46 degrees, `step` 8, `snap` 8              |
| `run`       | `speed` 120, `factor` 1.8 while `action` `run` is held; actions `left` `right` `up` `down` |
| `jump`      | `action` `jump`, `speed` 330, `buffer` 0.1 s, `coyote` 0.1 s, `cut` 0.4                    |
| `dash`      | `action` `dash`, `speed` 380, `duration` 0.18 s, `cooldown` 0.5 s                          |

`run`, `jump`, and `dash` hear [input actions](../input/README.md): the two-way action `move` (their `axis` parameter) and the buttons `move_left`, `move_right`, `move_up`, and `move_down`, whichever the table has. An entity with the component `"controls": 2` hears local player 2's actions instead. `jump` accepts a press up to `buffer` before landing and `coyote` after leaving a ledge, and letting go early keeps `cut` of the rise. A character walks up ledges no taller than `step`, stays on ground that drops no more than `snap`, and walks the sides of a triangle collider no steeper than `max_slope`; steeper ones are walls.

The controller keeps the `contacts` component (`{floor, ceiling, left, right}`) and announces `character.landed`, `character.left_floor`, `character.hit_wall`, and `character.hit_ceiling`; `jump` and `dash` announce `character.jumped` and `character.dashed`. A behaviour of the game's own steers the same controller: it proposes velocities and reads `contacts`, `gravity`, and the actions from its `BehaviourCtx`, and `launch` and `cut_rise` shape the fall. The [platformer example](../../examples/platformer.rs) is a whole game of this: an area and a key table.

## Tweens and timers

`tween` changes values over time and `timer` announces `timer.<name>`; each takes one entry or an array. This pickup fades in once and bobs for good:

```json
"components": {
  "tween": [
    {"property": "alpha", "from": 0, "to": 255, "duration": 0.5},
    {"property": "offset", "to": [0, -6], "duration": 0.6, "ease": "quad_in_out", "repeat": "forever", "yoyo": true}
  ],
  "timer": {"name": "sparkle", "after": 2, "repeat": true}
}
```

| Tween field         | Meaning                                                                                                                                                             |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `property`          | `alpha` and `tint` (the sprite's), `scale` and `offset` (components game-core draws by), `position` (moves the entity), `zoom` (the following camera's), or `value` |
| `from`, `to`        | a number, or `[r, g, b, a]` or `[x, y]`; without `from` it starts from the property's untouched value, a position from where the entity is                          |
| `duration`, `delay` | seconds                                                                                                                                                             |
| `ease`              | `linear`, or `quad`, `cubic`, `back`, `elastic` with `_in`, `_out`, or `_in_out`                                                                                    |
| `repeat`            | extra passes, or `"forever"`                                                                                                                                        |
| `yoyo`              | every second pass runs backwards                                                                                                                                    |
| `name`              | announces `tween.done`, and labels `value`                                                                                                                          |

A `value` tween is how an owner animates its own numbers, such as a game screen's: each frame announces `tween.value` with `{name, value}`. `gameplay/tween` and `gameplay/timer` attach the same without a component.

## Topics

| Topic                       | Direction | Meaning                                                               |
| --------------------------- | --------- | --------------------------------------------------------------------- |
| `gameplay/script-behaviour` | in        | the sender implements the behaviours of a component name              |
| `gameplay/tween`            | in        | attach tweens to an entity                                            |
| `gameplay/gravity`          | in        | the gravity characters fall under                                     |
| `gameplay/timer`            | in        | attach timers to an entity                                            |
| `gameplay/actor`            | in        | declare or replace an entity's behaviours                             |
| `gameplay/remove`           | in        | drop an actor; the entity stays                                       |
| `gameplay/target`           | in        | add an entity actors pursue and hurt                                  |
| `gameplay/untarget`         | in        | remove a target                                                       |
| `gameplay/obstacles`        | in        | the boxes actors path around and projectiles stop at                  |
| `gameplay/pause`            | in        | freeze or resume every actor                                          |
| `gameplay/attack`           | in        | a swing; strikes at most the nearest living actor in its lane         |
| `gameplay/hit`              | out       | the actor a swing struck                                              |
| `gameplay/damage`           | out       | an actor's attack landed on the target                                |
| `gameplay/state`            | out       | `idle`, `walk`, `attack`, `hurt`, `death`, or `gone`, when it changes |
| `gameplay/defeated`         | out       | an actor lost its last health, with its rewards                       |
| `gameplay/projectile`       | out       | a ranged actor fired; the module moves the shot                       |
| `gameplay/projectile-end`   | out       | a shot hit, struck an obstacle, or ran out of time                    |

Field layouts are in [wire-format.md](../../../../wit/wire-format.md#gameplay).

## Without the engine

`Actors` is the same logic as a plain type: declare, update positions, `tick`, and `attack` return `Event`s. Tests and tools use it directly.
