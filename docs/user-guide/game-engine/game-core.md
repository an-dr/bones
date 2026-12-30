# Game core

This page covers the simulation under every game: entities with positions, sprites, colliders, and named components, together with physics, tile maps, and the camera. It owns where things are and how they collide. What they mean is up to your game.

**Kernel feature:** `game-core` · **Builder:** `GameEngine::new()` · **Example:** [game-core-demo](../../../examples/extensions/game-core-demo/README.md)

## The idea

game-core keeps a world of **entities**. Each one has an id you choose, a position, something to draw (a sprite or a coloured square), optionally a **collider** that physics moves, and any number of named **components**.

You change the world by publishing **entity operations** on one topic, `game-core/entity-op`: spawn, move, recolour, despawn, point the camera. Every frame game-core steps physics, draws every entity, and tells you what happened:

```mermaid
flowchart LR
    you["your game, areas, behaviours"] -->|operations| core["game-core"]
    core -->|positions, collisions| you
    core -->|draws| renderer["renderer"]
```

Three things make this easy to drive:

- **You pick the ids.** Spawn entity `7`, then move entity `7` at once; you never wait for a reply. An operation on an id that does not exist does nothing, so removing something twice is harmless.
- **Body kinds instead of physics tuning.** A collider is `Dynamic` (pushed, carries momentum), `Kinematic` (moves exactly as told, never pushed), `Fixed` (never moves), or `Frictionless` (pushed, but stops the moment nothing pushes it).
- **Collision layers.** Each collider is a member of some layers and collides with others, as two 32-bit masks, so "player shots ignore the player" is data instead of an `if`.

Most games never send entity operations themselves: the [area](area.md) module spawns what `area.json` describes, and [behaviours](behaviours.md) move it. You use game-core directly for what those do not cover, and to ask it questions.

## Try it

The game-core demo spawns a controllable sprite, pushable boxes, and walls from a tilemap, and moves the sprite from the keyboard:

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo xtask example game-core-demo
examples/extensions/game-core-demo/dist/extension-host
```

Press H to outline every collider. The heart of it is one spawn and a velocity every frame, in Rust from an extension:

<!-- generated: snippet examples/guide/guest/src/game_core.rs#spawn -->

```rust
use bones_engine_messages::game_core::{
    BodyKind, EntityOp, EntityOpMessage, PhysicsWorlds, Shape,
};
use bones_engine_messages::guest::bus;

// A 32 x 32 red box that physics pushes around.
bus::publish(&EntityOpMessage(EntityOp::Spawn {
    entity_id: 1,
    x: 100.0,
    y: 100.0,
    sprite: None,
    square_color: (220, 60, 60, 255),
    shape: Shape::Rect,
    collider_half_w: 16.0,
    collider_half_h: 16.0,
    body_kind: BodyKind::Dynamic,
    worlds: PhysicsWorlds::RAPIER2D,
}));

// Each tick: move it right at 80 pixels per second.
bus::publish(&EntityOpMessage(EntityOp::SetVelocity {
    entity_id: 1,
    vx: 80.0,
    vy: 0.0,
}));
```

<!-- /generated -->

## How to

### Read and change components

Components are JSON values by name. Set one with an operation, and remove it the same way:

<!-- generated: snippet examples/guide/guest/src/game_core.rs#component -->

```rust
bus::publish(&EntityOpMessage(EntityOp::SetComponent {
    entity_id: 7,
    name: "stamina".into(),
    json: r#"{"max": 100}"#.into(),
}));
```

<!-- /generated -->

Ask game-core with a direct send of JSON to the endpoint `game-core`:

| Request                  | Answer                                          |
| ------------------------ | ----------------------------------------------- |
| `{"entity": 7}`          | entity 7's components, as a JSON object         |
| `{"component": "score"}` | the ids of every entity that has one, ascending |

A malformed request answers `{"error": "..."}`. A Lua guest asks with `bones.query(request)`; a behaviour reads components through its context instead ([behaviours](behaviours.md)).

### Ask what is where

The same endpoint answers world queries. Each takes an optional `mask`, the layers to look at (all by default):

```json
{"raycast": {"from": [0, 0], "to": [200, 0], "mask": 1}}
{"overlap_rect": {"center": [50, 50], "half": [16, 16]}}
{"overlap_circle": {"center": [50, 50], "radius": 40}}
{"entities_in_radius": {"center": [50, 50], "radius": 120}}
```

A raycast answers its first hit or `null`; overlaps answer the colliders they touch, including map walls, which have a `null` entity. Native code and behaviours query the same data without the bus, through the shared query service.

### Keep two kinds of thing from colliding

Give each collider a `collision` component. A pair collides only when each one's `layer` shares a bit with the other's `mask`:

```json
"player":      {"collision": {"layer": 1, "mask": 6}},
"enemy":       {"collision": {"layer": 2, "mask": 5}},
"player-shot": {"collision": {"layer": 4, "mask": 2}}
```

Here shots hit enemies but never the player who fired them. Both fields default to all bits, so an entity without the component collides with everything.

### Attach one entity to another

A `parent` component makes an entity follow another at an offset; removing the parent leaves its children where they are. In data, [prefab children](area.md#compose-prefabs) do this for you.

### Point the camera

| Operation            | Does                                                                                                       |
| -------------------- | ---------------------------------------------------------------------------------------------------------- |
| `SetCameraFollow`    | follows an entity at a zoom                                                                                |
| `SetCameraSmoothing` | eases toward it instead of snapping                                                                        |
| `SetCameraLookAhead` | shows more of the world in the direction it moves                                                          |
| `SetCameraBounds`    | never shows beyond a rectangle; without one, the loaded map's edges                                        |
| `SetCameraZoom`      | changes the zoom                                                                                           |
| `ShakeCamera`        | shakes the view, easing out                                                                                |
| `SetCameraView`      | places the main view in part of the screen, or adds a view following another entity: split screen, minimap |

Areas set all of these from their `camera` and `views` fields.

### Load a tilemap

`game-core/load-tilemap` loads a [Tiled](https://www.mapeditor.org/) `.tmx` map with its tileset images: ground tiles from its tile layer and walls from its collision object layer. A new map replaces the old one; `ClearTilemap` removes it. Areas do this from their `map` field.

## Reference

### Entity operations

All on `game-core/entity-op`, as `EntityOpMessage(EntityOp::...)`:

| Concern    | Operations                                                                                                                        |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Existence  | `Spawn`, `Despawn`, `Reset` (everything), `RemoveCollider`                                                                        |
| Motion     | `SetVelocity`, `SetPosition`                                                                                                      |
| Appearance | `SetColor`, `SetSprite`, `SetSpriteTint`, `SetSpriteSource` (an animation from a shared sheet)                                    |
| Components | `SetComponent`, `RemoveComponent`                                                                                                 |
| Camera     | `SetCameraFollow`, `SetCameraSmoothing`, `SetCameraZoom`, `SetCameraBounds`, `SetCameraLookAhead`, `SetCameraView`, `ShakeCamera` |
| World      | `ClearTilemap`, `SetPaused`, `SetDebugHitboxes`                                                                                   |

### Components game-core reads

| Component   | Value                        | Effect                                    |
| ----------- | ---------------------------- | ----------------------------------------- |
| `collision` | `{layer, mask}`, 32-bit each | which colliders it interacts with         |
| `parent`    | `{entity, offset: [x, y]}`   | follows that entity at the offset         |
| `scale`     | a factor, or `[x, y]`        | draws the sprite scaled around the entity |
| `offset`    | `[x, y]`                     | draws the sprite moved from its position  |

### Topics

<!-- generated: topics game-core/ game-core -->

| Topic                        | Fields                                                                                                                                                                                                                                                                                                                                                        | What it does                                                                                                                        |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `game-core/entity-op`        | then one of: spawn, set-velocity, despawn, set-color, set-debug-hitboxes, set-paused, set-camera-follow, set-sprite, set-camera-smoothing, reset, set-sprite-tint, set-sprite-source, shake-camera, set-component, remove-component, clear-tilemap, remove-collider, set-position, set-camera-zoom, set-camera-bounds, set-camera-look-ahead, set-camera-view | One tagged union, the whole payload (ADR-023 — the operation set grows additively, so a decoder must expect tags it does not know). |
| `game-core/entity-transform` | `entity_id`, `x`, `y`                                                                                                                                                                                                                                                                                                                                         | Authoritative position, published by game-core each frame (ADR-026).                                                                |
| `game-core/collision`        | `entity_id_a`, `entity_id_b`                                                                                                                                                                                                                                                                                                                                  | Published by game-core when two spawned colliders start touching; never for the tilemap, never for separating.                      |
| `game-core/load-tilemap`     | `tmx_bytes`, `images`                                                                                                                                                                                                                                                                                                                                         | Loads a Tiled map and its tileset images into game-core, which builds its tiles and colliders.                                      |
| `game-core`                  | `query`                                                                                                                                                                                                                                                                                                                                                       | Asks about the components of entities and about the geometry of the world.                                                          |
| `game-core/reply`            | `result`                                                                                                                                                                                                                                                                                                                                                      | The reply of `game-core`: an object of components, a sorted array of entity ids, or what the geometry query found.                  |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

### Physics worlds

A spawn chooses its physics world: `RAPIER2D`, a full rigid-body simulation, `RETRO`, which resolves overlaps by moving positions the way older games did, or `BOTH`. Entities in different worlds never collide. Triangles are exact in rapier2d and a bounding box in retro.

## Limits

- Box and triangle colliders only; no arbitrary polygons.
- No collision events for map walls: they have no entity id.
- While paused, nothing moves and nothing collides, but everything is still drawn.

## Go deeper

- [Game engine design](../../developer-guide/design/game-engine.md) — what it guarantees, multi-world physics, pausing.
- Decisions: [ADR-019](../../developer-guide/architecture/adr/ADR-019-2d-game-core-module-native-bought-dependencies.md) (a native simulation), [ADR-073](../../developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md) (named components), [ADR-083](../../developer-guide/architecture/adr/ADR-083-physics-is-internal-to-game-core-with-several-worlds-per-entity.md) (several physics worlds).
- [The module](../../../crates/bones-engine/src/modules/game_engine/core/README.md) — working on game-core.
