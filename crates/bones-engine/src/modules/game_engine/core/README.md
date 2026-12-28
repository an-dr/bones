# game core

The 2D simulation module, `game-core` ([ADR-019](../../../../../../docs/developer-guide/architecture/adr/ADR-019-2d-game-core-module-native-bought-dependencies.md)): entity and component store, physics and collision, tilemap loading, the camera, and sprite-animation timing. It renders by publishing `gfx/*` draw commands like anything else; it has no rendering authority of its own.

**Using it:** [Game core](../../../../../../docs/user-guide/game-engine/game-core.md) in the user guide.

## Working on it

- What it simulates, how a caller drives it, and what it publishes back: [design: game-core](../../../../../../docs/developer-guide/design/game-core.md).
- Built from bought, engine-agnostic crates — `hecs`, `rapier2d`, `glam`, `tiled` — for the reasons in ADR-019.
- Physics, graphics, and tiles are internal submodules (`physics`, `graphics`, `tiles`), not separate crates ([ADR-022](../../../../../../docs/developer-guide/architecture/adr/ADR-022-physics-stays-inside-game-core-internal-physics-tiles-graphics-grouping-no-separate-crates.md)). Their implementation notes, including how the rapier2d contact solver is tuned and why velocities are clamped against contact normals, are in the doc comments beside the code.
- Named components are stored as JSON; a registered Rust type validates values at insertion and keeps a typed copy for native access. The store and its direct-query service are the [components](../components/README.md) library.
- `camera` owns follow, smoothing, look-ahead, bounds, and extra views; `parent_link.rs` keeps attached entities in step.
- Message layouts: [wire-format.md](../../../../../bones-engine-messages/wit/docs/wire-format.md). New behaviour arrives as new `EntityOp` tags; existing tags and payloads stay stable (ADR-023).

`examples/extensions/game-core-demo` exercises it from an extension. Run `cargo test -p bones-engine --lib --features game-core game_engine::core`.
