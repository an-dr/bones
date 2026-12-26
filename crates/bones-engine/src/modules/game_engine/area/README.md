# area

Areas written as data: a Tiled map, placed entities with gameplay behaviours, prefabs, saved flags, and an optional Lua script behind a versioned area API ([ADR-058](../../../../../../docs/developer-guide/adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md)).

**Using it:** [Areas](../../../../../../docs/user-guide/game-engine/area.md) in the user guide: the format, prefabs, scripts, and the area API.

## Working on it

- `src/format` reads `area.json` and prefabs; `src/loader` turns an area into game-core entities and gameplay actors; `src/module` is the bus side, including flags and save slots.
- The `area/*` topics a script may use are a versioned contract: change them only by adding, and record the change in the wire format.
- An area's `init.lua` runs as an ordinary Lua guest (ADR-051), so the application's deny-list applies to it.
- `src/sheet` reads sprite-sheet descriptions and asset-pack manifests. When an animation's frames sit left to right in one row, `SpriteSheet::source` gives its position and pivot, and the area loads the sheet once and plays every animation from it with game-core's `SetSpriteSource`; other layouts are cut into a single-row strip. A game's native code uses it for its own characters.

Run `cargo test -p bones-engine --lib --features area game_engine::area`.
