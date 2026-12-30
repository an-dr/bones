# Lua API

This page lists the callbacks a Lua guest defines, everything in its `bones` table, what a scripted behaviour or effect receives, and the calls of the host that runs the guests. The [Lua guide](../extensions/lua.md) shows them in use.

## Callbacks

Every one is optional.

| Callback                             | Called                                                                                                                     |
| ------------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| `init()`                             | once, when the guest loads; the place to subscribe and to [load saved state](../extensions/lua.md#keep-state-between-runs) |
| `on_tick(dt)`                        | every frame, when the guest subscribed to `core/tick`; `dt` is in seconds                                                  |
| `on_message(topic, sender, payload)` | for every message, and for every direct send with an empty `topic`; what it returns is the reply                           |
| `shutdown()`                         | once, before an orderly unload or reload                                                                                   |

The global `config` holds what `config.lua` returned, with the settings the application gave on top.

## The bones table

| `bones.`                                                                     | Does                                                                                                                |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `name`                                                                       | the guest's name                                                                                                    |
| `subscribe(pattern)`                                                         | a topic, or a prefix ending in `*`                                                                                  |
| `publish(topic, payload)`                                                    | publishes a string, or a table as JSON                                                                              |
| `send(endpoint, payload)`                                                    | asks an endpoint; returns the reply, or `nil` and `unknown-endpoint` or `cycle`                                     |
| `load_state()`                                                               | the guest's [saved state](../app/saved-state.md), `""` when nothing was saved; or `nil` and the reason              |
| `save_state(state)`                                                          | replaces it with a string, or a table as JSON; returns `true`, or `nil` and the reason                              |
| `on_event(pattern, callback)`                                                | calls back for `game/event` by exact name or `prefix.*`, with `{ name, entity, data }`                              |
| `query(request)`                                                             | sends a [game core](../game-engine/game-core.md) query and returns the decoded reply; raises an error when it fails |
| `behaviour(name, spec)`                                                      | implements a [behaviour](#behaviours)                                                                               |
| `effect(name, spec)`                                                         | implements an [effect](#effects)                                                                                    |
| `messages.encode(topic, fields)`                                             | a core message's payload from a table of its named fields                                                           |
| `messages.decode(topic, payload)`                                            | the reverse; `nil` when the payload does not fit the topic                                                          |
| `json.encode(value)`, `json.decode(text)`                                    | JSON                                                                                                                |
| `info(text)`, `warn(text)`, `error(text)`, `debug(text)`, `log(level, text)` | writes to the application's log under the guest's name                                                              |

A topic or endpoint the application did not [grant](../extensions/permissions.md) behaves as if nobody were there: `publish` does nothing, and `send` returns `unknown-endpoint`. The log names the missing grant once.

## Behaviours

`bones.behaviour(name, spec)` implements the component called `name`. Every field of `spec` is optional:

| Field               | Holds                                                                                                                   |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `moves`             | `true` for an entity that walks: it stands still whenever no behaviour proposes a velocity, and shows `idle` and `walk` |
| `phase`             | when `tick` runs: `input`, `pre_physics` (the default), `physics`, `post_physics`, or `presentation`                    |
| `priority`          | order within the phase, highest first; 0 by default                                                                     |
| `configure(params)` | checks the parameters; returns a text to refuse them                                                                    |
| `attach(ctx)`       | runs once for each entity that gets the component                                                                       |
| `tick(ctx, dt)`     | runs every frame                                                                                                        |
| `event(ctx, event)` | runs for a game event, `{ name, entity, data }`                                                                         |
| `hit(ctx)`          | runs when a blow cost the entity health                                                                                 |

What `ctx` holds:

| Field                  | Is                                                                |
| ---------------------- | ----------------------------------------------------------------- |
| `entity`               | the entity's id                                                   |
| `params`               | the component's parameters                                        |
| `memory`               | a table of your own, kept for this entity until the guest reloads |
| `position`, `velocity` | `{ x, y }`, or `nil` when unknown                                 |
| `target`               | the entity it is after, `{ entity, x, y }`, or `nil`              |
| `health`               | its health, or `nil`                                              |
| `machine_state`        | the state of its state machine, or `nil`                          |
| `busy`                 | `true` while an attack, a hurt, or a death holds it               |
| `components`           | all its components by name                                        |

What `ctx` does:

| Call                                    | Does                                                                                             |
| --------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `ctx:propose(vx, vy, priority)`         | asks for a velocity; the highest priority wins                                                   |
| `ctx:emit(name, entity, data)`          | publishes a game event                                                                           |
| `ctx:set(name, value, entity)`          | sets a component, on this entity unless another is given                                         |
| `ctx:enable(name)`, `ctx:disable(name)` | lets one of the entity's behaviours tick again, or stops it                                      |
| `ctx:damage(target, amount)`            | hurts another entity; 1 by default                                                               |
| `ctx:shoot(shot)`                       | fires a projectile: `vx`, `vy`, `kind`, and optionally `life` (2 s), `radius` (12), `damage` (1) |
| `ctx:attack(seconds)`                   | starts an attack that lasts this long                                                            |
| `ctx:animate(state)`                    | plays an animation state                                                                         |
| `ctx:effect(name, id, params)`          | plays an effect                                                                                  |
| `ctx:sound(id, volume)`                 | plays a loaded sound; full volume by default                                                     |

## Effects

`bones.effect(name, spec)` implements the effect called `name`. The table `memory` belongs to one running effect:

| Field                   | Does                                                                                                                                          |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `start(params, memory)` | prepares it; returns a text to refuse the parameters                                                                                          |
| `tick(memory, dt)`      | advances it; returns `false` when it is over                                                                                                  |
| `draw(memory)`          | returns a list of rectangles: `x`, `y`, `w`, `h`, `color = { r, g, b, a }`, and optionally `layer` and `screen = true` for screen coordinates |

## Host

The host is a module of the `lua` feature: `.module(LuaHost::new(logger).guests_dir(dir))`.

| `LuaHost` call                     | Does                                                                                                                             | Default           |
| ---------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ----------------- |
| `guests_dir(dir)`                  | every folder in it with an `init.lua` is a guest, named after the folder; a relative path starts at the folder of the executable | no guests         |
| `startup(names)`                   | starts only these; an empty list starts none                                                                                     | all start         |
| `permissions(name, permissions)`   | [what a guest may do](../extensions/permissions.md)                                                                              | the default below |
| `default_permissions(permissions)` | the same for every guest without an entry of its own                                                                             | nothing           |
| `config(name, json)`               | settings laid over the guest's `config.lua`                                                                                      | none              |
| `budgets(load, call)`              | how long loading and each later call may take                                                                                    | 500 ms and 50 ms  |
| `budget_limits(limits)`            | messages a guest may receive and publish in a frame                                                                              | 1,024 each        |
| `control()`                        | a handle to the running host, below                                                                                              | —                 |

| `LuaControl` call                                              | Does                                                                                                 |
| -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `reload_all()`                                                 | searches the folder again and reloads every guest that runs or has faulted                           |
| `start(name)`, `stop(name)`                                    | starts or stops one                                                                                  |
| `set_config(name, json)`, `set_permissions(name, permissions)` | changes one; a running guest reloads with it, and stops when it cannot load with its new permissions |
| `records()`                                                    | every guest with its state                                                                           |

A guest may use 64 MiB of memory.
