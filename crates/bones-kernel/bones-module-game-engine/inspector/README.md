# bones-game-engine-inspector

Looking into a running game: what any entity carries and what drives it, what just happened to it, and an overlay that says so for the one under the cursor.

## Quick start

Add it to the [game engine](../README.md) (kernel feature `game-inspector`), usually in development builds only:

```rust
use bones_kernel::game_engine::GameEngine;
use bones_kernel::inspector::Inspector;

let engine = GameEngine::new().gameplay().ui().inspector(Inspector::new());
```

## Asking

Direct sends to the `inspector` endpoint, in JSON:

| Request          | Answer                                                                                       |
| ---------------- | -------------------------------------------------------------------------------------------- |
| `{}`             | every entity with its position and component names                                           |
| `{"entity": 7}`  | position, collider, components, gameplay mode, health, and behaviours, and its recent events |
| `{"at": [x, y]}` | the same, for the entity at a world point                                                    |
| `{"events": 0}`  | the last 200 game events and damage, of every entity, or of one when it is not `0`           |

A state machine's behaviour shows the state it is in and for how long. A behaviour of the game's own shows what its `Behaviour::inspect` returns.

## Driving a game from outside

With [devtools](../../bones-module-devtools/README.md) on, a developer or an agent holds the game still, steps it, and asks. `/send` takes the request as hex:

```text
curl -X POST localhost:8642/pause
curl -X POST 'localhost:8642/step?frames=1'
printf '{"entity":100005}' | xxd -p | curl -s --data-binary @- 'localhost:8642/send?endpoint=inspector' | xxd -r -p
curl -s 'localhost:8642/messages?topic=gameplay/&limit=20'
```

The last line is the raw event trace: every message on the bus, whoever sent it.

## Overlay

`F4` (`Inspector::key`) or `inspector/overlay` shows a box around the entity under the cursor and a panel of what the answer above says. The panel is a game-ui screen, so it needs the `ui` part. In a split screen the cursor reads through the main view.
