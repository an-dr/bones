# states

The game's state stack: menu, play, pause, cutscene, with hooks when each begins and ends, and one place that decides what is paused.

**Using it:** [States](../../../../../../docs/user-guide/game-engine/states.md) in the user guide.

## Working on it

- `stack` is the stack as a plain type and the pause bits it combines; `module` is the bus side, which sends the pause messages to game-core, the behaviours, effects, and audio.
- Showing a state's screen is not this module's work: the state's owner hears `game-states/changed` and shows it through game-ui.

Run `cargo test -p bones-engine --lib --features game-states game_engine::states`.
