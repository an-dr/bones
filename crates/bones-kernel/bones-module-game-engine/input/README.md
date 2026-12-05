# bones-game-engine-input

Keys, gamepad buttons, and stick directions bound to named actions, and rebinding at run time ([ADR-060](../../../../docs/developer-guide/adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md)). Code that plays the game hears `actions/pressed` and `actions/released` and never reads keys.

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

A table from action name to what drives it, most simply a list of bindings. Any binding of an action holds it.

| Binding             | Example        | Means                                                     |
| ------------------- | -------------- | --------------------------------------------------------- |
| a key name          | `Space`, `A`   | the key, as `input/key-down` names it                     |
| `pad:<button>`      | `pad:South`    | a gamepad button, as `input/gamepad-button-down` names it |
| `axis:<axis>:+`/`-` | `axis:LeftX:-` | a stick past half its travel in that direction            |

## Two-way actions

An action may be a vector, from the bindings of its four directions. It is published as `actions/axis` when it changes: keys and buttons count fully, a stick by how far it is past its dead zone (0.2), and the vector is never longer than 1, with y down the screen.

```json
{"move": {"left": ["A", "axis:LeftX:-"], "right": ["D", "axis:LeftX:+"], "up": ["W", "axis:LeftY:-"], "down": ["S", "axis:LeftY:+"]}}
```

## Hold, tap, and double tap

| Action                               | Pressed                        | Released      |
| ------------------------------------ | ------------------------------ | ------------- |
| `{"keys": ["C"], "hold": 0.5}`       | after 0.5 s held               | when let go   |
| `{"keys": ["C"], "tap": 0.2}`        | on letting go within 0.2 s     | at once after |
| `{"keys": ["C"], "double_tap": 0.3}` | on a second press within 0.3 s | when let go   |

## Local players

The table above is shared: it hears every device. A local player has a map of its own, fed by one device, and its actions are published as `p<number>:<action>`, such as `p2:jump`:

```rust
InputActions::new(BINDINGS)?.player(1, r#"{"device": "pad:1"}"#)?.player(2, r#"{"device": "pad:2"}"#)?
```

`device` is `keyboard`, `any`, or `pad:<n>`: the nth gamepad in the order they connected, so nobody needs to know the platform's gamepad ids. A new gamepad takes the first free place. Without `bindings` of its own, a player follows the shared table. `actions/player` does the same at run time, and an empty config removes the player. In the game engine, an entity with the component `"controls": 2` is driven by player 2.

## Topics

| Topic              | Direction | Meaning                                                         |
| ------------------ | --------- | --------------------------------------------------------------- |
| `actions/bind`     | in        | replace the shared table; actions no longer held are released   |
| `actions/player`   | in        | add, change, or remove a local player                           |
| `actions/capture`  | in        | the next input that goes down becomes the action's only binding |
| `actions/bound`    | out       | a capture bound an action, with the binding as text, for saving |
| `actions/pressed`  | out       | an action started: its first binding went down                  |
| `actions/released` | out       | an action stopped: its last held binding went up                |
| `actions/axis`     | out       | a two-way action's vector changed                               |

An action is pressed once while any of its bindings is held, with no repeat. A captured input is not also a press. `actions/capture` of `move.left` binds one direction, and of `p2:jump` takes the next input of player 2's device. Field layouts are in [wire-format.md](../../../../wit/wire-format.md#actions).

## Rebinding

A settings screen sends `actions/capture` for the action the player chose, shows "press a key", and on `actions/bound` stores the binding. At the next start, the game builds the table from the stored bindings and sends `actions/bind`, or passes it to `InputActions::new`.

## Without the engine

`Bindings` is one action map as a plain type, and `Mapper` is the shared map with the players': `bind`, `input`, and `tick` return `Event`s. Tests use them directly.
