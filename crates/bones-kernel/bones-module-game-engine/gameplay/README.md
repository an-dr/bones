# bones-game-engine-gameplay

Behaviours most action games share — health, rewards, chasing, and a wind-up melee attack — attached to game-core entities by configuration instead of code ([ADR-057](../../../../docs/adr/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md)).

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

| Field     | Default    | Meaning                                                                                       |
| --------- | ---------- | --------------------------------------------------------------------------------------------- |
| `health`  | `1`        | hits it takes before it is defeated                                                           |
| `rewards` | `{}`       | counts granted on defeat, such as `{"coins": 2}`                                              |
| `half`    | `[16, 16]` | half extents of the box a swing must touch                                                    |
| `hurt`    | `0`        | seconds in `hurt` after a hit it survives; `0` skips the state                                |
| `death`   | `0`        | seconds `death` lasts before the actor is `gone`                                              |
| `chase`   | none       | `{speed, awareness, stop}`: walks toward the target within `awareness`, stopping at `stop`    |
| `melee`   | none       | `{range, hit_range, duration, impact, cooldown, damage}`: a wind-up attack, described below   |

A melee attack starts when the target is within `range`. It lands at `impact` (a fraction of `duration`, default `0.5`) only if the target is still within `hit_range`, so the target can step away; hurting the actor during the wind-up cancels it. `cooldown` separates attacks, and `damage` (default `1`) is what the target loses.

An actor without `chase` is never sent a velocity, so a pushable box stays pushable.

## Topics

| Topic               | Direction | Meaning                                                                        |
| ------------------- | --------- | ------------------------------------------------------------------------------ |
| `gameplay/actor`    | in        | declare or replace an entity's behaviours                                      |
| `gameplay/remove`   | in        | drop an actor; the entity stays                                                |
| `gameplay/target`   | in        | the entity actors pursue and hurt                                              |
| `gameplay/pause`    | in        | freeze or resume every actor                                                   |
| `gameplay/attack`   | in        | a swing; strikes at most the nearest living actor in its lane                  |
| `gameplay/hit`      | out       | the actor a swing struck                                                       |
| `gameplay/damage`   | out       | an actor's attack landed on the target                                         |
| `gameplay/state`    | out       | `idle`, `walk`, `attack`, `hurt`, `death`, or `gone`, when it changes          |
| `gameplay/defeated` | out       | an actor lost its last health, with its rewards                                |

Field layouts are in [wire-format.md](../../../../wit/wire-format.md#gameplay).

## Without the engine

`Actors` is the same logic as a plain type: declare, update positions, `tick`, and `attack` return `Event`s. Tests and tools use it directly.
