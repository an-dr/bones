# components

Shared named component storage and its direct-query service, a library rather than a module. Game-core owns the service, and area loading validates registered types before loading.

**Using it:** [Game core](../../../../../../docs/user-guide/game-engine/game-core.md#read-and-change-components) in the user guide describes the queries.

## Working on it

The query service's collider snapshots mark as `solid` what a character cannot pass: map geometry and fixed bodies, which keep their declared shape. Run `cargo test -p bones-engine --lib --features game-core game_engine::components`.
