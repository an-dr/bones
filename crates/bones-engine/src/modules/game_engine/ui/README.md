# game ui

Game screens as data: documents of nodes laid out with flexbox, drawn above the gfx scene, and driven by keyboard, mouse, or gamepad ([ADR-076](../../../../../../docs/developer-guide/architecture/adr/ADR-076-game-screens-are-a-native-module-driven-by-data.md)).

**Using it:** [Game UI](../../../../../../docs/user-guide/game-engine/game-ui.md) in the user guide: documents, nodes, bindings, themes, and the topics.

## Working on it

- `model.rs` is the document model; `layout.rs` lays it out with flexbox; `paint.rs`, `mesh.rs`, and `clip.rs` turn it into draw commands; `fonts.rs` and `images.rs` load assets.
- `widget` is the `Widget` contract for node types a game adds ([ADR-073](../../../../../../docs/developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)); `value.rs` resolves bindings; `transition.rs` animates screens in and out.
- `Ui` is one screen with no engine attached — `Ui::from_json`, `set`, `input`, `take_actions`, `paint`, `layout_dump` — and the module (`module`) runs one per shown screen. Tests in `tests` check documents headless through `layout_dump`.

Not yet: text rasterised at the window's scale, per-node animation, rich text, a text cursor inside an input, horizontal scrolling, and a layout language. A layout language can compile to the same document model.

Run `cargo test -p bones-engine --lib --features game-ui game_engine::ui`.
