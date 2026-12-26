# inspector

Looking into a running game: what any entity carries and what drives it, what just happened to it, and an overlay for the one under the cursor.

**Using it:** [Inspector](../../../../../../docs/user-guide/game-engine/inspector.md) in the user guide, including driving it from devtools.

## Working on it

- `src/module.rs` answers the `inspector` endpoint from game-core's component service and gameplay's state; a behaviour of the game's own contributes through `Behaviour::inspect`.
- `src/view` turns a window point into a world point, through the main view of a split screen.
- `src/trace` keeps the last 200 game events and damage.
- `src/overlay` draws the box and the panel; the panel is a game-ui screen, so it needs the `ui` part.

Run `cargo test -p bones-engine --lib --features game-inspector game_engine::inspector`.
