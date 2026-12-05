# game-core

A native 2D game simulation module ([ADR-019](../../../../docs/developer-guide/adr/ADR-019-2d-game-core-module-native-bought-dependencies.md)): entity/component store, physics and collision, tilemap loading, and sprite-animation timing. It renders by publishing `gfx/*` draw commands like anything else — it has no rendering authority of its own.

- What it simulates, how a caller drives it, and what it publishes back: [docs/developer-guide/design/game-core.md](../../../../docs/developer-guide/design/game-core.md).
- Message field layouts: [wit/wire-format.md](../../../../wit/wire-format.md).

Built from bought, engine-agnostic crates rather than from scratch — `hecs`, `rapier2d`, `glam`, `tiled` — for the reasons in ADR-019. Physics, graphics, and tiles are internal submodules rather than separate crates ([ADR-022](../../../../docs/developer-guide/adr/ADR-022-physics-stays-inside-game-core-internal-physics-tiles-graphics-grouping-no-separate-crates.md)); their implementation notes, including how the rapier2d contact solver is tuned and why velocities are clamped against contact normals, are in the source doc comments beside the code that does it.

Named component values may be stored as JSON and queried by entity or component name. Registering a Rust type for a name validates values at insertion and retains a typed copy for native access. Unregistered names remain available as JSON.

A direct send to `game-core` with `{"entity": 7}` returns that entity's components as a JSON object; `{"component": "score"}` returns an ascending JSON array of entity ids. Malformed queries return a JSON object with an `error` string.

World queries use `{"raycast":{"from":[x,y],"to":[x,y],"mask":1}}`, `{"overlap_rect":{"center":[x,y],"half":[w,h],"mask":1}}`, `{"overlap_circle":{"center":[x,y],"radius":r,"mask":1}}`, or `{"entities_in_radius":{"center":[x,y],"radius":r}}`. The optional mask defaults to all layers. Raycasts return a hit or `null`; overlaps return collider records, including map geometry with a null entity.

The camera follows an entity (`SetCameraFollow`), eases toward it (`SetCameraSmoothing`), shows more of the world ahead as it moves (`SetCameraLookAhead`), and stays inside the loaded map or inside `SetCameraBounds`. `SetCameraView` places the main camera in part of the screen and adds further viewports, each following an entity at its own zoom: the halves of a split screen, or a minimap.

`examples/extensions/game-core-demo` is a runnable example: a tilemap, a gamepad-controlled sprite, colliding obstacles, and sound driven from the demo's own collision handling.
