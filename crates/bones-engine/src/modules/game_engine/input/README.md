# input

Keys, gamepad buttons, and stick directions bound to named actions, rebinding at run time, and local players ([ADR-077](../../../../../../docs/developer-guide/architecture/adr/ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md)).

**Using it:** [Input](../../../../../../docs/user-guide/game-engine/input.md) in the user guide.

## Working on it

- `binding.rs` parses one binding (`Space`, `pad:South`, `axis:LeftX:-`); `modifier.rs` holds hold, tap, and double tap; `bindings` is one action map.
- `mapper` combines the shared map with each local player's, and assigns gamepads to players in connection order (`device.rs`).
- `Bindings` and `Mapper` are plain types: `bind`, `input`, and `tick` return `Event`s, and tests use them directly. `module.rs` is the bus side.

Run `cargo test -p bones-engine --lib --features game-input game_engine::input`.
