# bones-game-engine-states

The game's state stack: menu, play, pause, cutscene, and whatever else the game is in, with hooks when each begins and ends, and one place that decides what is paused.

## Quick start

Add it to the [game engine](../README.md) (kernel feature `game-states`):

```rust
use bones_kernel::game_engine::GameEngine;
use bones_kernel::states::States;

let engine = GameEngine::new().states(States::new().controller("session"));
```

The controller then drives it over the bus:

```rust
use bones_messages::guest::bus;
use bones_messages::states::{Pop, Push, Reset, PAUSE_EFFECTS, PAUSE_SOUND, PAUSE_WORLD};

bus::publish(&Reset { pauses: PAUSE_WORLD, name: "start" });
bus::publish(&Reset { pauses: 0, name: "play" });
bus::publish(&Push { pauses: PAUSE_WORLD | PAUSE_EFFECTS | PAUSE_SOUND, name: "pause" });
bus::publish(&Pop { name: "pause" });
```

## Topics

| Topic            | Direction | What it does                                                   |
| ---------------- | --------- | -------------------------------------------------------------- |
| `states/push`    | in        | puts a state on top; the one already there stays               |
| `states/pop`     | in        | removes the top state if it has this name, or any when empty   |
| `states/replace` | in        | swaps the top state                                            |
| `states/reset`   | in        | leaves every state and enters one                              |
| `states/exited`  | out       | a state left the stack: its exit hook                          |
| `states/entered` | out       | a state joined the stack: its enter hook                       |
| `states/changed` | out       | the stack bottom to top, one name per line, and what it pauses |

Without a controller anyone may change the stack; an application with scripts should name one, or deny them `states/*`.

## Pausing

A state says what it pauses as bits, and the stack pauses what any of its states does, so a menu opened over the pause menu keeps the game paused.

| Bit             | Pauses                                                         |
| --------------- | -------------------------------------------------------------- |
| `PAUSE_WORLD`   | game-core (`SetPaused`) and gameplay (`gameplay/pause`)        |
| `PAUSE_EFFECTS` | effects and particles hold still (`effects/pause`)             |
| `PAUSE_SOUND`   | sound effects and voices are held; music plays (`audio/pause`) |

Showing a state's screen is its owner's work: it hears `states/changed` and shows what belongs to the top state through [game-ui](../ui/README.md).
