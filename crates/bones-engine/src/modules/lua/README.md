# Lua guest host

A native module that hosts Lua guests on the bus with the contract of the `wasm` module: the same four host operations, lifecycle events on `core/lifecycle`, time budget and quarantine, atomic reload, and permissions ([ADR-091](../../../../../docs/developer-guide/architecture/adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md)). Reached through `bones-engine`'s `lua` feature as `bones_engine::lua`.

**Using it:** [Lua guests](../../../../../docs/user-guide/extensions/lua.md) in the user guide: a first guest, the `bones` table, behaviours, effects, and permissions.

## Working on it

- Guests are Luau through `mlua`. Luau has no file, process, or network library, and the host removes `package` and confines `require` to the guest's own folder, so the bus is a guest's only way out.
- Each call runs under an interrupt that enforces the call budget; an error or overrun quarantines the guest.
- `LuaControl` is the application's handle: commands it queues are applied by the host between frames. The host does not watch files; reloading is the application's decision.
- `bones.messages` uses the same `bones-engine-messages` codec as every extension, and the conformance vectors check it as they check the Rust and TypeScript codecs.
- `bones.behaviour` and `bones.effect` register through the game engine's extension contracts ([ADR-073](../../../../../docs/developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)); the engine calls the guest directly, within its budget. A direct send reaches `on_message` with an empty topic, and its return value is the reply.
- Pair it with `bones_engine::consent` ([ADR-089](../../../../../docs/developer-guide/architecture/adr/ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md)) when the user should decide what a guest may do.

Run `cargo test -p bones-engine --features lua --lib modules::lua`.
