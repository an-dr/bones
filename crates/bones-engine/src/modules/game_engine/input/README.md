# input

Keys, gamepad buttons, and stick directions bound to named actions, rebinding at run time, and local players ([ADR-060](../../../../../../docs/developer-guide/adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md)).

**Using it:** [Input](../../../../../../docs/user-guide/game-engine/input.md) in the user guide.

## Working on it

- `src/binding.rs` parses one binding (`Space`, `pad:South`, `axis:LeftX:-`); `src/modifier.rs` holds hold, tap, and double tap; `src/bindings` is one action map.
- `src/mapper` combines the shared map with each local player's, and assigns gamepads to players in connection order (`src/device.rs`).
- `Bindings` and `Mapper` are plain types: `bind`, `input`, and `tick` return `Event`s, and tests use them directly. `src/module.rs` is the bus side.

Run `cargo test -p bones-engine --lib --features game-input game_engine::input`.
