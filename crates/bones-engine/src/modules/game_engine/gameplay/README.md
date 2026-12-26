# gameplay

Behaviours most action games share — health, rewards, chasing, melee, ranged attacks, patrols, state machines, tweens, characters — attached to game-core entities by configuration instead of code ([ADR-057](../../../../../../docs/developer-guide/adr/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md)).

**Using it:** [Gameplay](../../../../../../docs/user-guide/game-engine/gameplay.md) in the user guide, including writing a behaviour of your own.

## Working on it

- Every behaviour, built in or written by a game, implements one contract: a component with a registered behaviour name configures one instance for that entity ([ADR-061](../../../../../../docs/developer-guide/adr/ADR-061-game-engine-extension-contracts.md)). The contract is `src/behaviour`; the built-in behaviours are `src/builtin`; a Lua guest's are called through `src/script`.
- `src/actors` is the actor model as a plain type: declare, update positions, `tick`, and `attack` return `Event`s, and tests and tools use it directly.
- `src/navigation.rs` includes the map's collision rectangles and fixed placed bodies; ranged actors fire only when the line to their target is clear of those obstacles (`src/projectiles.rs`).
- `src/character` is the `character` behaviour's move-and-slide against solid colliders, with no engine attached; `src/swing.rs` is a melee swing and the box it strikes.

Run `cargo test -p bones-engine --lib --features gameplay game_engine::gameplay`.
