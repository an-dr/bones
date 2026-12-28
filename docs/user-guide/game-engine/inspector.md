# Inspector

A window into a running game. Point at an entity and see what it carries, what drives it, and what just happened to it: its components, its gameplay mode and health, each behaviour's own state, and its recent events. For finding out *why* an enemy does what it does by looking instead of logging.

**Kernel feature:** `game-inspector` · **Builder:** `GameEngine::new().inspector(Inspector::new())`, usually in development builds only

## The idea

The inspector asks the parts that own the data: game-core for components and colliders, gameplay for modes and behaviours. Each behaviour describes itself through `Behaviour::inspect`, so a state machine reports its state and how long it has been in it, and a behaviour you wrote reports whatever you return.

You reach it two ways: an **overlay** you toggle in the game, and **direct sends** that tools, tests, and agents use.

## Try it

Add it with game-ui, which draws its panel:

<!-- generated: snippet examples/guide/app/src/inspector.rs#compose -->

```rust
let engine = GameEngine::new()
    .areas(areas)
    .ui()
    .inspector(Inspector::new());
```

<!-- /generated -->

Run the game, press F4, and move the cursor over an entity: a box marks it and a panel lists what it carries and what drives it. Press F4 again to hide it.

## How to

### Show your own behaviour's state

Return it from `inspect`:

<!-- generated: snippet examples/guide/app/src/gameplay.rs#inspect -->

```rust
// What the inspector shows for this entity.
fn inspect(&self) -> serde_json::Value {
    serde_json::json!({"cooldown": self.wait, "dashing": self.remaining > 0.0})
}
```

<!-- /generated -->

### Ask from a test or a tool

Send JSON to the endpoint `inspector`:

| Request          | Answer                                                                                   |
| ---------------- | ---------------------------------------------------------------------------------------- |
| `{}`             | every entity with its position and component names                                       |
| `{"entity": 7}`  | position, collider, components, gameplay mode, health, behaviours, and its recent events |
| `{"at": [x, y]}` | the same, for the entity at a world point                                                |
| `{"events": 0}`  | the last 200 game events and damage of every entity, or of one when not `0`              |

### Hold the game still and look

With [devtools](../tools/devtools.md) on, pause the game, step it a frame at a time, and ask the inspector between steps. `/send` takes the request as hex:

```sh
curl -X POST localhost:8642/pause
curl -X POST 'localhost:8642/step?frames=1'
printf '{"entity":100005}' | xxd -p | curl -s --data-binary @- 'localhost:8642/send?endpoint=inspector' | xxd -r -p
curl -s 'localhost:8642/messages?topic=gameplay/&limit=20'
```

The last line is the raw event trace: every message on the bus, whoever sent it.

## Reference

| Control                   | Does                                  |
| ------------------------- | ------------------------------------- |
| `F4`, or `Inspector::key` | toggles the overlay                   |
| `inspector/overlay`       | shows or hides the overlay by message |

In a split screen the cursor reads through the main view.

<!-- generated: topics inspector/ -->

| Topic               | Fields | What it does                                                                   |
| ------------------- | ------ | ------------------------------------------------------------------------------ |
| `inspector/overlay` | `on`   | Shows or hides the inspector's overlay describing the entity under the cursor. |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

## Limits

- The overlay needs the `ui` part.
- Only the last 200 events are kept.

## Go deeper

- Decision: [ADR-072](../../developer-guide/architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md) — why the inspector is an opt-in part that costs a release build nothing.
- [The module](../../../crates/bones-engine/src/modules/game_engine/inspector/README.md) — working on the inspector.
