# behaviours

Behaviours most action games share — health, rewards, chasing, melee, ranged attacks, patrols, state machines, tweens, characters — attached to game-core entities by configuration instead of code ([ADR-074](../../../../../../docs/developer-guide/architecture/adr/ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md)).

**Using it:** [Behaviours](../../../../../../docs/user-guide/game-engine/behaviours.md) in the user guide, including writing a behaviour of your own.

## Working on it

- Every behaviour, built in or written by a game, implements one contract: a component with a registered behaviour name configures one instance for that entity ([ADR-073](../../../../../../docs/developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)). The contract is `behaviour`; the built-in behaviours are `builtin`; a Lua guest's are called through `script`.
- `actors` is the actor model as a plain type: declare, update positions, `tick`, and `attack` return `Event`s, and tests and tools use it directly.
- `navigation.rs` includes the map's collision rectangles and fixed placed bodies; ranged actors fire only when the line to their target is clear of those obstacles (`projectiles.rs`).
- `character` is the `character` behaviour's move-and-slide against solid colliders, with no engine attached; `swing.rs` is a melee swing and the box it strikes.

Run `cargo test -p bones-engine --lib --features game-behaviours game_engine::behaviours`.
