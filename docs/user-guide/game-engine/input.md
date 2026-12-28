# Input actions

This page shows how to use named actions instead of keys. You write a table — `jump` is Space or the gamepad's South button — and the rest of the game hears `jump` pressed and released, never a key code. Players can rebind any action while the game runs, and each local player can have a device of their own.

**Kernel feature:** `game-input` · **Builder:** `GameEngine::new().actions(InputActions::new(table)?)` · **Example:** [`platformer.rs`](../../../crates/bones-engine/examples/platformer.rs)

## The idea

Code that plays the game should ask *"is the player jumping?"*, not *"is Space down, or South, or W?"*. The `game-input` module sits between the two:

```mermaid
flowchart LR
    keys["keys, buttons, sticks"] --> actions["actions<br/>binding table"]
    actions -- "game-input/pressed jump" --> game["your game, behaviours"]
    actions -- "game-input/axis move" --> game
```

An action is one of two kinds:

- A **button** — pressed or not. Any of its bindings holds it: `"jump": ["Space", "pad:South"]`.
- A **two-way action** — a vector built from four directions, such as `move`. Keys count fully, a stick by how far it is pushed, and the vector never gets longer than 1, so diagonals are not faster.

The built-in [movement behaviours](behaviours.md#move-a-character) read actions directly; your own code subscribes to the topics.

## Try it

The platformer's table is the whole input layer of a game:

<!-- generated: snippet examples/guide/app/src/lib.rs#bindings -->

```rust
const BINDINGS: &str = r#"{
    "move": {
        "left": ["A", "Left", "pad:DPadLeft", "axis:LeftX:-"],
        "right": ["D", "Right", "pad:DPadRight", "axis:LeftX:+"]
    },
    "run": ["Left Shift", "pad:West"],
    "jump": ["Space", "pad:South"],
    "dash": ["J", "pad:East"]
}"#;
```

<!-- /generated -->

One call hands it to the engine:

<!-- generated: snippet examples/guide/app/src/input.rs#actions -->

```rust
let engine = GameEngine::new().actions(InputActions::new(BINDINGS)?);
```

<!-- /generated -->

Run the platformer with a gamepad connected: the stick and the D-pad move the hero exactly like A and D, because the hero's `run` behaviour hears `move` and nothing else.

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo run -p bones-engine --example platformer --features game-area,game-input,devtools
```

## How to

### Hear actions in your code

Subscribe to `game-input/pressed`, `game-input/released`, and `game-input/axis` from the sender `game-input`:

<!-- generated: snippet examples/guide/app/src/input.rs#pressed -->

```rust
fn handle(&mut self, envelope: &Envelope) {
    use bones_engine::messages::game_input::Pressed;

    if envelope.topic == Pressed::TOPIC
        && Pressed::decode(&envelope.payload).is_ok_and(|pressed| pressed.action == "menu")
    {
        self.open_menu();
    }
}
```

<!-- /generated -->

An action is pressed once while any of its bindings is held; holding it does not repeat.

### Require a hold, a tap, or a double tap

Give the action an object instead of a list:

| Action                               | Pressed                        | Released      |
| ------------------------------------ | ------------------------------ | ------------- |
| `{"keys": ["C"], "hold": 0.5}`       | after 0.5 s held               | when let go   |
| `{"keys": ["C"], "tap": 0.2}`        | on letting go within 0.2 s     | at once after |
| `{"keys": ["C"], "double_tap": 0.3}` | on a second press within 0.3 s | when let go   |

### Let the player rebind a key

A settings screen sends `game-input/capture` for the action the player chose and shows "press a key". The next input that goes down becomes that action's only binding, and the module answers `game-input/bound` with it as text. Store that text; at the next start, build the table from what you stored, or send it with `game-input/bind`. `game-input/capture` of `move.left` rebinds one direction.

### Play with two players on one screen

The shared table hears every device. A **local player** has a map of its own, fed by one device, and its actions arrive prefixed, as `p2:jump`:

<!-- generated: snippet examples/guide/app/src/input.rs#players -->

```rust
let actions = InputActions::new(BINDINGS)?
    .player(1, r#"{"device": "pad:1"}"#)?
    .player(2, r#"{"device": "pad:2"}"#)?;
```

<!-- /generated -->

`pad:<n>` is the nth gamepad in the order they connected, so you never handle platform gamepad ids. A player without `bindings` of its own uses the shared table. In the game engine, an entity with the component `"controls": 2` is driven by player 2. Run `cargo run -p bones-engine --example platformer --features game-area,game-input,devtools -- duo` with two gamepads to see it.

## Reference

### Bindings

| Binding             | Example        | Means                                                     |
| ------------------- | -------------- | --------------------------------------------------------- |
| a key name          | `Space`, `A`   | the key, as `input/key-down` names it                     |
| `pad:<button>`      | `pad:South`    | a gamepad button, as `input/gamepad-button-down` names it |
| `axis:<axis>:+`/`-` | `axis:LeftX:-` | a stick past half its travel in that direction            |

A two-way action is `{"left": [...], "right": [...], "up": [...], "down": [...]}`; y points down the screen, and a stick counts beyond a dead zone of 0.2.

### Local player config

| Field      | Meaning                                        |
| ---------- | ---------------------------------------------- |
| `device`   | `keyboard`, `any`, or `pad:<n>`                |
| `bindings` | a table of its own; the shared one when absent |

`game-input/player` adds or changes a player at run time, and an empty config removes it.

### Topics

<!-- generated: topics game-input/ -->

| Topic                 | Fields              | What it does                                                                                                                                          |
| --------------------- | ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `game-input/bind`     | `bindings`          | Replaces every binding of the input part. A binding is a key name as `input/key-down` gives it, `pad:<button>`, or `axis:<axis>:+` / `axis:<axis>:-`. |
| `game-input/capture`  | `action`            | Binds the next key, button, or stick direction pressed to an action, replacing its bindings; answered by `game-input/bound`.                          |
| `game-input/bound`    | `action`, `binding` | A capture finished: the action and the binding it now has.                                                                                            |
| `game-input/pressed`  | `action`            | An action started: one of its bindings went down while none was held.                                                                                 |
| `game-input/released` | `action`            | An action stopped: its last held binding went up.                                                                                                     |
| `game-input/axis`     | `x`, `y`, `action`  | A two-way action moved: a vector no longer than 1.                                                                                                    |
| `game-input/player`   | `player`, `config`  | Gives a local player a device and optionally bindings; its actions are published as p<number>:<action>.                                               |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

## Limits

- A captured input is not also a press, so the key the player chose does not fire the action on the same frame.
- Mouse buttons are not bindings.

## Go deeper

- Decision: [ADR-077](../../developer-guide/architecture/adr/ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md) (named actions, rebinding, and local players).
- [The module](../../../crates/bones-engine/src/modules/game_engine/input/README.md) — working on input, and the plain `Bindings` and `Mapper` types tests use.
