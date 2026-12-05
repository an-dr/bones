# bones-module-lua

A native module that hosts Lua guests on the bus with the contract of `bones-module-wasm`: the same four host operations, lifecycle events on `core/lifecycle`, time budget and quarantine, atomic reload, and ADR-042 deny-lists ([ADR-051](../../../docs/developer-guide/adr/ADR-051-lua-guests-share-the-extension-contract.md)). Reached through `bones-kernel`'s `lua` feature as `bones_kernel::lua`. A guest is a folder of Luau source, so it is edited in any text editor and reloaded in place, where a `.wasm` extension is compiled.

## A guest

A guest is a folder holding `init.lua` and, optionally, `config.lua`, which returns a table. The folder name is the guest's name and bus endpoint.

```lua
-- init.lua
function init()
  bones.subscribe("core/tick")
  bones.info("started with gap " .. tostring(config.gap))
end

function on_message(topic, sender, payload)
  -- payload is a byte string; bones.json.decode reads JSON payloads
end

function on_tick(dt) end
function shutdown() end
```

| `bones.`                                                            | Does                                                                                                                                                                                                                                                         |
| ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `subscribe(pattern)`                                                | Subscribes to a topic or `prefix/*`                                                                                                                                                                                                                          |
| `on_event(pattern, callback)`                                       | Subscribes to `game/event` and calls the callback for an exact name or a dot-delimited prefix ending in `.*`; the callback receives `{name, entity, data}` with decoded JSON data                                                                            |
| `behaviour(name, spec)`                                             | Implements the game engine behaviour of a component name; see below. Needs `gameplay/script-behaviour`                                                                                                                                                       |
| `effect(name, spec)`                                                | Implements a game engine effect; see below. Needs `effects/script-effect`                                                                                                                                                                                    |
| `query(request)`                                                    | Sends a component or world query to `game-core` and decodes its JSON reply; subject to the guest's `game-core` permission                                                                                                                                    |
| `publish(topic, payload)`                                           | Publishes a string, or a table encoded as JSON                                                                                                                                                                                                               |
| `send(endpoint, payload)`                                           | Calls an endpoint directly; returns the reply, or `nil` and an error                                                                                                                                                                                         |
| `log(level, text)`, `info`, `warn`, `error`, `debug`                | Writes to the guest's log                                                                                                                                                                                                                                    |
| `json.encode(value)`, `json.decode(text)`                           | JSON helpers                                                                                                                                                                                                                                                 |
| `messages.encode(topic, fields)`, `messages.decode(topic, payload)` | A core topic's payload from a table of its named fields, and back, with the `bones-messages` codec every extension shares; `decode` returns `nil` for bytes that do not match. The conformance vectors check it as they check the Rust and TypeScript codecs |
| `name`                                                              | The guest's name                                                                                                                                                                                                                                             |

Luau has no file, process, or network library, so a guest reaches the outside only through the bus.

### Behaviours and effects

A guest extends the [game engine](../bones-module-game-engine/README.md) through the contract native code uses (ADR-061). The engine calls the guest directly, within the guest's call budget, so an error or an overrun quarantines it like any other callback.

```lua
bones.behaviour("circle", {
    moves = true,          -- stopped whenever nothing is proposed
    phase = "pre_physics", -- or input, physics, post_physics, presentation
    priority = 0,          -- tick order among the entity's behaviours
    configure = function(params)
        if type(params.speed) ~= "number" then return "speed must be a number" end
    end,
    tick = function(ctx, dt)
        ctx.memory.angle = (ctx.memory.angle or 0) + dt
        ctx:propose(math.cos(ctx.memory.angle) * ctx.params.speed, math.sin(ctx.memory.angle) * ctx.params.speed)
    end,
    event = function(ctx, event) end,
})
```

`attach(ctx)` and `hit(ctx)` are optional too. `ctx` holds `entity`, `params`, `position`, `velocity`, `target`, `health`, `busy`, `machine_state`, the entity's `components`, and `memory`, a table kept per entity. It acts through `propose(vx, vy, priority)`, `emit(name, entity, data)`, `set(component, value, entity)`, `effect(name, id, params)`, `sound(id, volume)`, `damage(target, amount)`, `shoot{vx, vy, kind, life, radius, damage}`, `attack(seconds)`, `animate(state)`, `disable(behaviour)`, and `enable(behaviour)`.

```lua
bones.effect("blink", {
    start = function(params, memory) memory.left = params.seconds or 1 end,
    tick = function(memory, dt) memory.left -= dt; return memory.left > 0 end,
    draw = function(memory)
        return { { x = 0, y = 0, w = 32, h = 32, color = { 255, 255, 255, 120 }, layer = 200, screen = true } }
    end,
})
```

A name the engine or the game already implements natively is refused.

## Composing it

```rust
use bones_kernel::lua::{LuaHost, Permissions};

let lua = LuaHost::new(logger.clone())
    .guests_dir(guests_dir)
    .startup(["greeter".to_string()])
    .permissions("greeter", Permissions::deny(["os/*"]));
let control = lua.control(); // reload, enable, set config, statuses, from the app
let kernel = bones_kernel::Kernel::new().module(lua);
```

Pair it with `bones_kernel::consent` (ADR-050) when the user should decide what a guest may do: the consent library produces the deny-list for `permissions`.

Run the tests with `cargo test -p bones-module-lua`.
