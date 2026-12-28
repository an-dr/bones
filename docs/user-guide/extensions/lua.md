# Lua guests

Scripts on the bus: a folder of Luau source that subscribes, publishes, and sends like any extension, and that the application reloads in place while it runs. Edited in any text editor, with nothing to compile: suited to game logic, level scripts, and desktop automation that users change themselves.

**Kernel feature:** `lua` · **Builder:** `.module(LuaHost::new(logger).guests_dir(dir))` · **Used by:** [Cozy Tools](https://github.com/an-dr/cozy-tools), a tiling window manager in Lua

## The idea

A guest is a folder: its name is the guest's name and bus endpoint, `init.lua` holds the code, and an optional `config.lua` returns a table the guest reads as `config`. The host gives every guest the same contract as a [WASM extension](wasm.md): the four callbacks, a time budget per call, quarantine on a fault, and per-name deny-lists.

Luau has no file, process, or network library, so a guest reaches the outside only through the bus, which is what makes it safe to run code a user wrote.

## Try it

```text
guests/
└── greeter/
    ├── init.lua
    └── config.lua      -- return { greeting = "hello" }
```

```lua
-- init.lua
function init()
  bones.subscribe("core/tick")
  bones.info(config.greeting .. " from " .. bones.name)
end

function on_tick(dt) end

function on_message(topic, sender, payload)
  -- payload is a byte string; bones.json.decode reads JSON payloads
end

function shutdown() end
```

<!-- generated: snippet examples/guide/app/src/lua.rs#host -->

```rust
use bones_engine::lua::LuaHost;

let lua = LuaHost::new(logger.clone()).guests_dir("guests");
Kernel::new().module(lua).run()?;
```

<!-- /generated -->

## How to

### Reload after an edit

The host does not watch the files itself; the application decides when to reload. Keep a `LuaControl` before composing the host and call `reload_all` from a key, a menu entry, or your own file watcher:

<!-- generated: snippet examples/guide/app/src/lua.rs#reload -->

```rust
let lua = LuaHost::new(logger.clone()).guests_dir("guests");
let control = lua.control(); // cheap to clone; drives the same host
                             // later, on F5:
control.reload_all();
```

<!-- /generated -->

A guest whose replacement fails to load keeps running as it was. `start`, `stop`, `set_config`, `set_permissions`, and `records` (each guest's state) are on the same handle.

### Read and send core messages

`bones.messages.decode(topic, payload)` turns a core topic's payload into a table of its named fields, and `bones.messages.encode(topic, fields)` does the reverse, with the same codec every extension uses:

```lua
function on_message(topic, sender, payload)
  if topic == "input/key-down" then
    local key = bones.messages.decode(topic, payload)
    bones.info("pressed " .. key.key)
  end
end
```

Your own topics carry whatever you publish: `bones.publish("score/changed", { score = 10 })` sends a table as JSON.

### React to game events

`bones.on_event(pattern, callback)` subscribes to `game/event` and calls back for an exact name or a prefix ending in `.*`:

```lua
bones.on_event("pickup.*", function(event)
  bones.info(event.name .. " by entity " .. event.entity)
end)
```

### Give an entity a scripted behaviour

`bones.behaviour(name, spec)` implements the component named `name` for every entity that has it, inside the game engine's frame. This one moves an entity in a circle:

```lua
bones.behaviour("circle", {
  phase = "pre_physics",
  configure = function(params)
    if type(params.speed) ~= "number" then return "speed must be a number" end
  end,
  tick = function(ctx, dt)
    ctx.memory.angle = (ctx.memory.angle or 0) + dt
    ctx:propose(math.cos(ctx.memory.angle) * ctx.params.speed, math.sin(ctx.memory.angle) * ctx.params.speed)
  end,
})
```

Then `"circle": { "speed": 60 }` on an actor or a prefab uses it. `ctx.memory` is a table kept per entity; [gameplay](../game-engine/gameplay.md#write-a-behaviour-in-lua) lists everything `ctx` holds and does. `bones.effect(name, spec)` does the same for a visual [effect](../game-engine/effects.md). A name the engine or the game already implements natively is refused.

### Ask the game world

`bones.query(request)` sends a component or world query to `game-core` and returns its decoded JSON reply; the requests are in [game core](../game-engine/game-core.md).

### Keep a guest away from the desktop

<!-- generated: snippet examples/guide/app/src/lua.rs#permissions -->

```rust
use bones_engine::lua::Permissions;

let lua = LuaHost::new(logger.clone())
    .guests_dir("guests")
    .permissions("greeter", Permissions::deny(["os/*"]));
```

<!-- /generated -->

To let the user decide what a guest may do, pair it with `bones_engine::consent`, which turns the user's answers into that deny-list.

## Reference

| Callback                             | Called                                                                                    |
| ------------------------------------ | ----------------------------------------------------------------------------------------- |
| `init()`                             | once, at load                                                                             |
| `on_tick(dt)`                        | every frame, when subscribed to `core/tick`                                               |
| `on_message(topic, sender, payload)` | every delivery, and every direct send with an empty `topic`; what it returns is the reply |
| `shutdown()`                         | once, before an orderly unload or reload                                                  |

| `bones.`                                                            | Does                                                                               |
| ------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| `subscribe(pattern)`                                                | a topic, or a prefix ending in `*`                                                 |
| `publish(topic, payload)`                                           | a string, or a table encoded as JSON                                               |
| `send(endpoint, payload)`                                           | calls an endpoint; returns the reply, or `nil` and an error                        |
| `on_event(pattern, callback)`                                       | `game/event` by name or `prefix.*`; the callback gets `{name, entity, data}`       |
| `behaviour(name, spec)`                                             | implements a game engine behaviour; needs `gameplay/script-behaviour`              |
| `effect(name, spec)`                                                | implements a game engine effect; needs `effects/script-effect`                     |
| `query(request)`                                                    | a `game-core` query, decoded                                                       |
| `messages.encode(topic, fields)`, `messages.decode(topic, payload)` | a core topic's payload from a table and back; `decode` returns `nil` on a mismatch |
| `json.encode(value)`, `json.decode(text)`                           | JSON                                                                               |
| `log(level, text)`, `info`, `warn`, `error`, `debug`                | writes to the guest's log                                                          |
| `name`                                                              | the guest's name                                                                   |

## Limits

- No automatic reload on save: the application calls `reload_all`.
- In-memory state, `ctx.memory` included, does not survive a reload.

## Go deeper

- [Extensions](index.md) — the contract shared with WASM extensions.
- Decisions: [ADR-051](../../developer-guide/architecture/adr/ADR-051-lua-guests-share-the-extension-contract.md), [ADR-073](../../developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md), [ADR-050](../../developer-guide/architecture/adr/ADR-050-guests-request-capabilities-and-the-user-grants-them.md).
- [The module](../../../crates/bones-engine/src/modules/lua/README.md) — working on the host.
