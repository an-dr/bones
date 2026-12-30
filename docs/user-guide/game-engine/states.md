# Game states

This page shows how to move a game between title, play, pause, and a dialog over the pause menu. These states form a stack. Each one says what it pauses, which can be the world, effects, or sound, and the stack pauses exactly that, so nothing keeps moving behind a menu.

**Kernel feature:** `game-states` · **Builder:** `GameEngine::new().states(States::new().controller("session"))`

## The idea

A game is always *in* something: the title screen, playing, paused, in a cutscene. Those situations nest — the pause menu sits *on top of* play, and an "are you sure?" dialog on top of the pause menu — so they form a **stack**. Each box below is the whole stack at one moment:

```mermaid
flowchart LR
    title["title"] -->|reset play| play["play"]
    play -->|push pause| pause["play, pause"]
    pause -->|pop| play
```

A dialog pushed while paused makes the stack `play, pause, confirm`, and popping it returns to the pause menu.

Each state carries **pause bits**: `PAUSE_WORLD`, `PAUSE_EFFECTS`, `PAUSE_SOUND`. The stack pauses whatever any state in it asks for, so the confirm dialog needs no bits of its own: the pause menu under it already holds the world.

States are names, not code. Changing the stack is a message, and each change is announced, so whatever should happen when a state begins or ends — showing its screen, saving — is a subscription.

## Try it

Drive a whole game's flow with four messages from the controller:

<!-- generated: snippet examples/guide/guest/src/states.rs#flow -->

```rust
use bones_engine_messages::game_states::{
    Pop, Push, Reset, PAUSE_EFFECTS, PAUSE_SOUND, PAUSE_WORLD,
};

bus::publish(&Reset {
    pauses: PAUSE_WORLD,
    name: "title",
}); // the world waits behind the title
bus::publish(&Reset {
    pauses: 0,
    name: "play",
}); // playing
bus::publish(&Push {
    pauses: PAUSE_WORLD | PAUSE_EFFECTS | PAUSE_SOUND,
    name: "pause",
});
bus::publish(&Pop { name: "pause" }); // back to playing
```

<!-- /generated -->

After each one the module publishes `game-states/changed` with the stack, bottom to top, and what it pauses. Hear it and show the top state's screen with [game-ui](game-ui.md):

<!-- generated: snippet examples/guide/app/src/states.rs#changed -->

```rust
if envelope.topic == Changed::TOPIC {
    if let Ok(changed) = Changed::decode(&envelope.payload) {
        let top = changed.stack.lines().last().unwrap_or("");
        // show the pause menu when top == "pause", hide it otherwise
    }
}
```

<!-- /generated -->

## How to

### Decide who may change the stack

`States::new().controller("session")` lets only the endpoint `session` change it. Without a controller every module may, and every extension with a [grant](../extensions/permissions.md) for `game-states/*`.

### Run code when a state begins or ends

Subscribe to `game-states/entered` and `game-states/exited`; each names the state. That is the whole hook mechanism, and it works the same for native code, extensions, and tests.

### Keep the music playing in the pause menu

Leave `PAUSE_SOUND` out of the pause state's bits. `PAUSE_SOUND` holds sound effects and voices only; music always plays on.

## Reference

<!-- generated: topics game-states/ -->

| Topic                                                          | Fields            | What it does                                                                                                |
| -------------------------------------------------------------- | ----------------- | ----------------------------------------------------------------------------------------------------------- |
| `game-states/push`, `game-states/replace`, `game-states/reset` | `pauses`, `name`  | Changes the game's state stack: puts a state on top, replaces the top one, or leaves them all for this one. |
| `game-states/pop`                                              | `name`            | Removes the top state if it has this name; an empty name removes any.                                       |
| `game-states/entered`, `game-states/exited`                    | `name`            | A state joined or left the stack.                                                                           |
| `game-states/changed`                                          | `paused`, `stack` | The state stack after a change.                                                                             |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

| Bit             | Pauses                                                               |
| --------------- | -------------------------------------------------------------------- |
| `PAUSE_WORLD`   | game-core (`SetPaused`) and the behaviours (`game-behaviours/pause`) |
| `PAUSE_EFFECTS` | effects and particles hold still (`game-effects/pause`)              |
| `PAUSE_SOUND`   | sound effects and voices are held; music plays (`audio/pause`)       |

## Limits

- Showing each state's screen is your code's work; the stack only says which state is on top.

## Go deeper

- Decision: [ADR-077](../../developer-guide/architecture/adr/ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md) — why states are a module of names rather than registered code, and pausing as bits.
- [The module](../../../crates/bones-engine/src/modules/game_engine/states/README.md) — working on the state stack.
