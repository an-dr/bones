# Lua guests

This page shows how to write an extension as a script: a folder of Luau source that uses the bus like any extension, and that the application reloads while it runs. There is nothing to compile, which suits game logic, level scripts, and automation that users change themselves.

**Kernel feature:** `lua` · **Builder:** `.module(LuaHost::new(logger).guests_dir(dir))` · **Every call:** [Lua API](../reference/lua-api.md) · **Used by:** [Cozy Tools](https://github.com/an-dr/cozy-tools), a tiling window manager in Lua

## The idea

A guest is a folder: its name is the guest's name and bus endpoint, under the [rules every extension's name follows](index.md#what-wasm-and-lua-extensions-share), `init.lua` holds the code, and an optional `config.lua` returns a table the guest reads as `config`. The host gives every guest the same contract as a [WASM extension](wasm.md): the four callbacks, a time budget per call, quarantine on a fault, and [permissions](permissions.md) by name.

Luau has no library for files, processes, or the network, so a guest does its work through the bus. `require` loads `.lua` modules only from inside the guest's own folder (rejecting `..`, absolute paths, and links outside it), and `package` is not exposed.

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
use bones_engine::lua::{LuaHost, Permissions};

let lua = LuaHost::new(logger.clone())
    .guests_dir("guests")
    .default_permissions(Permissions::all()); // guests you wrote yourself
Kernel::new().module(lua).run()?;
```

<!-- /generated -->

## How to

### Reload after an edit

The host does not watch the files itself; the application decides when to reload. Keep a `LuaControl` before composing the host and call `reload_all` from a key, a menu entry, or a [folder watcher](../app/programs-and-folders.md#react-to-changes-in-a-folder):

<!-- generated: snippet examples/guide/app/src/lua.rs#reload -->

```rust
let lua = LuaHost::new(logger.clone()).guests_dir("guests"); // and its permissions
let control = lua.control(); // cheap to clone; drives the same host
                             // later, on F5:
control.reload_all();
```

<!-- /generated -->

A guest whose replacement fails to load keeps running as it was, except after `set_permissions`: then it stops, so that it cannot go on with permissions you took away. `start`, `stop`, `set_config`, `set_permissions`, and `records` (each guest's state) are on the same handle.

### Read and send core messages

`bones.messages.decode(topic, payload)` turns a core topic's payload into a table of its named fields, and `bones.messages.encode(topic, fields)` does the reverse, with the same codec every extension uses. A topic with the guest's name in it, such as `ui/greeter/clicked`, decodes as well:

```lua
function on_message(topic, sender, payload)
  if topic == "input/key-down" then
    local key = bones.messages.decode(topic, payload)
    bones.info("pressed " .. key.key)
  end
end
```

Your own topics carry whatever you publish: `bones.publish("score/changed", { score = 10 })` sends a table as JSON.

### Keep state between runs

`bones.load_state()` gives what was saved, and `bones.save_state(text)` replaces it. Load in `init`:

```lua
local count = 0

function init()
  bones.subscribe("input/key-down")
  count = tonumber(bones.load_state()) or 0 -- "" when nothing was saved
end

function on_message(topic, sender, payload)
  if topic == "input/key-down" and bones.messages.decode(topic, payload).key == "Space" then
    count = count + 1
    local saved, reason = bones.save_state(tostring(count))
    if not saved then bones.warn("the count is not saved: " .. reason) end
  end
end
```

A key that is held down reports `input/key-down` again and again, as in a text field.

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
  moves = true, -- it stands still when nothing proposes a velocity
  configure = function(params)
    if type(params.speed) ~= "number" then return "speed must be a number" end
  end,
  tick = function(ctx, dt)
    ctx.memory.angle = (ctx.memory.angle or 0) + dt
    ctx:propose(math.cos(ctx.memory.angle) * ctx.params.speed, math.sin(ctx.memory.angle) * ctx.params.speed)
  end,
})
```

Then `"circle": { "speed": 60 }` on an actor or a prefab uses it. `ctx.memory` is a table kept per entity; the [Lua API](../reference/lua-api.md#behaviours) lists everything `ctx` holds and does. `bones.effect(name, spec)` does the same for a visual [effect](../game-engine/effects.md). A name the engine or the game already implements natively is refused.

### Ask the game world

`bones.query(request)` sends a component or world query to `game-core` and returns its decoded JSON reply; the requests are in [game core](../game-engine/game-core.md).

### Say what each guest may do

<!-- generated: snippet examples/guide/app/src/lua.rs#permissions -->

```rust
use bones_engine::lua::Permissions;

let lua = LuaHost::new(logger.clone())
    .guests_dir("guests")
    .permissions("greeter", Permissions::none().ui().saved_state());
```

<!-- /generated -->

[Permissions](permissions.md) lists the grants, and shows how to let the user decide.

## Limits

- No automatic reload on save: the application calls `reload_all`.
- State in memory, `ctx.memory` included, does not survive a reload. Keep what must as [saved state](#keep-state-between-runs).
- A guest gets 50 ms for a call, 500 ms to load, 1,024 messages in each direction for a frame, and 64 MiB of memory. The application can change all but the last.

## Go deeper

- [Extensions](index.md) — the contract shared with WASM extensions.
- Decisions: [ADR-091](../../developer-guide/architecture/adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md), [ADR-073](../../developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md), [ADR-089](../../developer-guide/architecture/adr/ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md).
- [The module](../../../crates/bones-engine/src/modules/lua/README.md) — working on the host.
