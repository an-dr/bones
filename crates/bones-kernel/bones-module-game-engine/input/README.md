# bones-game-engine-input

Keys, gamepad buttons, and stick directions bound to named actions, and rebinding at run time ([ADR-060](../../../../docs/adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md)). Code that plays the game hears `actions/pressed` and `actions/released` and never reads keys.

## Quick start

Add it to the [game engine](../README.md) with a binding table (kernel feature `game-input`):

```rust
use bones_kernel::game_engine::GameEngine;
use bones_kernel::input_actions::InputActions;

const BINDINGS: &str = r#"{
    "up": ["W", "Up", "pad:DPadUp", "axis:LeftY:-"],
    "attack": ["Space", "pad:West"],
    "pause": ["Escape", "pad:Start"]
}"#;

Kernel::new().window("My game", 800, 600).game_engine(GameEngine::new().actions(InputActions::new(BINDINGS)?)).run()?;
```

Then subscribe to `actions/pressed` and `actions/released` from the sender `actions`.

## Bindings

A table from action name to a list of bindings. Any binding of an action holds it.

| Binding            | Example         | Means                                                     |
| ------------------ | --------------- | --------------------------------------------------------- |
| a key name         | `Space`, `A`    | the key, as `input/key-down` names it                     |
| `pad:<button>`     | `pad:South`     | a gamepad button, as `input/gamepad-button-down` names it |
| `axis:<axis>:+`/`-` | `axis:LeftX:-` | a stick past half its travel in that direction            |

## Topics

| Topic              | Direction | Meaning                                                                 |
| ------------------ | --------- | ----------------------------------------------------------------------- |
| `actions/bind`     | in        | replace the whole table; actions no longer held are released            |
| `actions/capture`  | in        | the next input that goes down becomes the action's only binding         |
| `actions/bound`    | out       | a capture bound an action, with the binding as text, for saving         |
| `actions/pressed`  | out       | an action started: its first binding went down                          |
| `actions/released` | out       | an action stopped: its last held binding went up                        |

An action is pressed once while any of its bindings is held, with no repeat. A captured input is not also a press. Field layouts are in [wire-format.md](../../../../wit/wire-format.md#actions).

## Rebinding

A settings screen sends `actions/capture` for the action the player chose, shows "press a key", and on `actions/bound` stores the binding. At the next start, the game builds the table from the stored bindings and sends `actions/bind`, or passes it to `InputActions::new`.

## Without the engine

`Bindings` is the same logic as a plain type: `bind`, `capture`, and `input` return `Event`s. Tests use it directly.
