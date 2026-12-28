# effects

Screen fades, particle bursts, and named effects, drawn above the scene and below game screens ([ADR-072](../../../../../../docs/developer-guide/architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md)).

**Using it:** [Effects](../../../../../../docs/user-guide/game-engine/effects.md) in the user guide.

## Working on it

- `builtin.rs` holds the fade and particles; `effect.rs` is the `Effect` contract native games implement ([ADR-073](../../../../../../docs/developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)); `script.rs` calls an effect a Lua guest implements; `module.rs` is the bus side.
- Camera shake is game-core's `EntityOp::ShakeCamera`, because game-core owns the camera.
- `EffectsState` is the same logic as a plain type — `fade`, `burst`, `tick`, and `rects` — and tests use it directly.

Run `cargo test -p bones-engine --lib --features game-effects game_engine::effects`.
