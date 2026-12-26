# game ui

Game screens as data: documents of nodes laid out with flexbox, drawn above the gfx scene, and driven by keyboard, mouse, or gamepad ([ADR-056](../../../../../../docs/developer-guide/adr/ADR-056-game-screens-are-a-native-module-driven-by-data.md)).

**Using it:** [Game UI](../../../../../../docs/user-guide/game-engine/game-ui.md) in the user guide: documents, nodes, bindings, themes, and the topics.

## Working on it

- `src/model.rs` is the document model; `src/layout.rs` lays it out with flexbox; `src/paint.rs`, `src/mesh.rs`, and `src/clip.rs` turn it into draw commands; `src/fonts.rs` and `src/images.rs` load assets.
- `src/widget` is the `Widget` contract for node types a game adds ([ADR-061](../../../../../../docs/developer-guide/adr/ADR-061-game-engine-extension-contracts.md)); `src/value.rs` resolves bindings; `src/transition.rs` animates screens in and out.
- `Ui` is one screen with no engine attached — `Ui::from_json`, `set`, `input`, `take_actions`, `paint`, `layout_dump` — and the module (`src/module`) runs one per shown screen. Tests in `src/tests` check documents headless through `layout_dump`.

Not yet: text rasterised at the window's scale, per-node animation, rich text, a text cursor inside an input, horizontal scrolling, and a layout language. A layout language can compile to the same document model.

Run `cargo test -p bones-engine --lib --features game-ui game_engine::ui`.
