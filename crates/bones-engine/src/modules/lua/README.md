# Lua guest host

A native module that hosts Lua guests on the bus with the contract of the `wasm` module: the same four host operations, lifecycle events on `core/lifecycle`, time budget and quarantine, atomic reload, and deny-lists ([ADR-051](../../../../../docs/developer-guide/architecture/adr/ADR-051-lua-guests-share-the-extension-contract.md)). Reached through `bones-engine`'s `lua` feature as `bones_engine::lua`.

**Using it:** [Lua guests](../../../../../docs/user-guide/extensions/lua.md) in the user guide: a first guest, the `bones` table, behaviours, effects, and permissions.

## Working on it

- Guests are Luau through `mlua`. Luau has no file, process, or network library, so the bus should be a guest's only way out; `require` is a known gap (TD-010 in the technical debt list).
- Each call runs under an interrupt that enforces the call budget; an error or overrun quarantines the guest.
- `LuaControl` is the application's handle: commands it queues are applied by the host between frames. The host does not watch files; reloading is the application's decision.
- `bones.messages` uses the same `bones-engine-messages` codec as every extension, and the conformance vectors check it as they check the Rust and TypeScript codecs.
- `bones.behaviour` and `bones.effect` register through the game engine's extension contracts ([ADR-073](../../../../../docs/developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)); the engine calls the guest directly, within its budget. A direct send reaches `on_message` with an empty topic, and its return value is the reply.
- Pair it with `bones_engine::consent` ([ADR-050](../../../../../docs/developer-guide/architecture/adr/ADR-050-guests-request-capabilities-and-the-user-grants-them.md)) when the user should decide what a guest may do.

Run `cargo test -p bones-engine --features lua --lib modules::lua`.
