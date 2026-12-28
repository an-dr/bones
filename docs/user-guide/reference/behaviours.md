# Built-in behaviours

This page lists the behaviours that **bones** ships, with their parameters and defaults, and what a behaviour of your own can read and do. How they work together is explained in [behaviours](../game-engine/behaviours.md).

A behaviour runs for each entity that carries a component of its name, with the component's value as its parameters.

## Built-in behaviours

A parameter in bold is required.

| Component       | Parameters, with defaults                                                                                       |
| --------------- | --------------------------------------------------------------------------------------------------------------- |
| `health`        | `max` 1, `rewards` `{}`, `half` `[16, 16]` (the box a swing must touch), `hurt` 0 s, `death` 0 s                |
| `chase`         | **`speed`**, **`awareness`** (start within), `stop` 0 (stop at)                                                 |
| `melee`         | **`range`**, **`hit_range`**, **`duration`**, `impact` 0.5 (fraction of `duration`), `cooldown` 0 s, `damage` 1 |
| `ranged`        | **`range`**, **`speed`**, `cooldown` 0 s, `damage` 1, `life` 2 s, `radius` 16, `kind` empty                     |
| `patrol`        | **`points`**, **`speed`**, `wait` 0 s                                                                           |
| `flee`          | **`speed`**, **`distance`**, `health` (flee only at that health or less; without it, always)                    |
| `sense`         | **`near`**, `far` (without it, the same as `near`): announces `target.near` and `target.far`                    |
| `state_machine` | **`initial`**, **`states`** (below)                                                                             |
| `tween`         | an entry or an array (below)                                                                                    |
| `timer`         | **`name`**, **`after`**, `repeat` false: announces `timer.<name>`                                               |
| `character`     | `gravity_scale` 1, `max_fall` 600, `max_slope` 46°, `step` 8, `snap` 8                                          |
| `run`           | `speed` 120, `factor` 1.8 while `run` is held; hears `move`, or `move_left` … `move_down`                       |
| `jump`          | `action` `jump`, `speed` 330, `buffer` 0.1 s, `coyote` 0.1 s, `cut` 0.4                                         |
| `dash`          | `action` `dash`, `speed` 380, `duration` 0.18 s, `cooldown` 0.5 s                                               |

`controls` (a player number) is a plain component the movement behaviours read.

## State fields

| Field           | Meaning                                                                                                                                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `animation`     | the sprite state to show                                                                                                                                                                                          |
| `enter`, `exit` | actions: `{"animate": state}`, `{"sound": id or name}`, `{"effect": {name, id, params}}`, `{"emit": name}`, `{"enable": behaviour}`, `{"disable": behaviour}`, `{"tint": [r, g, b, a]}`, `{"set": {name, value}}` |
| `move`          | `"stop"`, `{"toward": speed}`, `{"away": speed}`, or `{"charge": speed}`, which keeps its first heading                                                                                                           |
| `strike`        | `{range, damage}`: hurts a target within range, once per visit                                                                                                                                                    |
| `on`            | `"event:<name>"` → state, for events about this entity or about none                                                                                                                                              |
| `after`         | `[seconds, state]`                                                                                                                                                                                                |
| `when`          | `[{near, far, component, field, equals, at_least, at_most, to}]`: taken while all it names holds; the component `health` is the health left                                                                       |

## Tween fields

| Field               | Meaning                                                                                |
| ------------------- | -------------------------------------------------------------------------------------- |
| `property`          | `alpha`, `tint`, `scale`, `offset`, `position`, `zoom`, or `value`                     |
| `from`, `to`        | a number, `[r, g, b, a]`, or `[x, y]`; without `from` it starts from the current value |
| `duration`, `delay` | seconds                                                                                |
| `ease`              | `linear`, or `quad`, `cubic`, `back`, `elastic` with `_in`, `_out`, or `_in_out`       |
| `repeat`            | extra passes, or `"forever"`                                                           |
| `yoyo`              | every second pass runs backwards                                                       |
| `name`              | announces `tween.done` when it ends, and labels a `value`                              |

## What a behaviour can do through `BehaviourCtx`

| Read                                                                         | Act                                                                           |
| ---------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| `position`, `velocity`, `target`, `health()`, `is_busy()`, `machine_state()` | `propose_velocity`, `launch`, `cut_rise`                                      |
| `component(entity, name)`, `components`, `queries`                           | `set_component`, `set_component_of`                                           |
| `action_axis`, `action_held`, `action_pressed`, `action_released`            | `emit` a named event, `send` a message                                        |
| `contacts()`, `gravity()`, `target_distance()`                               | `damage`, `shoot`, `begin_attack`                                             |
| `clear_shot(to)`, `blocked(at)`, `steer(goal, speed)`                        | `play_effect`, `play_sound`, `animate`, `enable`, `disable` another behaviour |

## The actor format

An older way to give an entity behaviours, still accepted by `game-behaviours/actor` and a prefab's `actor` field: one object whose `health`, `rewards`, `half`, `hurt`, `death`, `chase`, `melee`, `ranged`, `patrol`, and `flee` fields build the behaviours of the same names. A component of the same name replaces the actor format's.
