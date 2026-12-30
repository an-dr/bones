# Game engine design

This page describes the eight parts of the game engine: what each owns, when it acts in a frame, and what they promise each other. How to build a game with them is in the [user guide](../../user-guide/game-engine/index.md).

Decisions: [ADR-072](../architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md) to [ADR-077](../architecture/adr/ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md), [ADR-083](../architecture/adr/ADR-083-physics-is-internal-to-game-core-with-several-worlds-per-entity.md), [ADR-019](../architecture/adr/ADR-019-2d-game-core-module-native-bought-dependencies.md), [ADR-023](../architecture/adr/ADR-023-evolve-game-core-entity-operations-additively.md), [ADR-026](../architecture/adr/ADR-026-game-core-publishes-authoritative-entity-transform-snapshots.md).

## Purpose

The game engine lets most of a 2D game be data: an area file, a table of keys, screen documents. The engine owns time, movement, and presentation; the game owns meaning. No part knows what a player is or when a game is won.

## Behaviour

### One composition, eight parts

`GameEngine` collects the parts an application wants and registers them in the order they depend on each other. Each stays a module with its own endpoint, so a message says which part sent it, and a part can be used alone.

```mermaid
flowchart LR
    Input["input"] --> Behaviours["behaviours"]
    Area["area"] -->|components| Behaviours
    Area -->|entities| Core["game core"]
    Behaviours -->|velocities| Core
```

A part owns its data completely, including pausing and saving it. Nothing copies another part's data in order to pause, save, or describe it.

| Part       | Owns                                             | Publishes, among others                                     |
| ---------- | ------------------------------------------------ | ----------------------------------------------------------- |
| game core  | Entities, components, physics, maps, cameras     | Each entity's position; new contacts; drawing commands      |
| states     | The stack of game states                         | Which states began and ended; pause messages to the others  |
| input      | Bindings per player, and gamepad assignment      | Pressed, released, and direction values of named actions    |
| effects    | Running fades, particles, and registered effects | Drawing commands above the scene                            |
| behaviours | Behaviour instances, health, projectiles         | Modes, hits, defeats, and named game events                 |
| area       | The loaded area, flags, save slots               | What was entered, picked up, or changed; the slots          |
| inspector  | A trace of recent events                         | Answers to direct sends, and an overlay                     |
| game ui    | Screens shown, focus, strings                    | Actions the player chose; its picture through `draw-target` |

### A frame

| Phase        | Who acts                                                                                                               |
| ------------ | ---------------------------------------------------------------------------------------------------------------------- |
| input        | Input: the keys of this frame are published as named actions; then behaviours that must act before all others          |
| pre-physics  | Most behaviours: each proposes a velocity with a priority, and the highest proposal for an entity is sent to game core |
| physics      | Game core applies operations, steps every world, publishes contacts and positions; areas advance on the same tick      |
| post-physics | Behaviours that react to the result                                                                                    |
| presentation | Tweens and effects                                                                                                     |

Because the bus is emptied between phases, a velocity proposed in pre-physics moves the entity in the same frame.

### Game core

- **Entities** are addressed by ids the caller chooses, so a caller can use an entity right after spawning it. An operation on an unknown id does nothing, which makes repeated removal harmless.
- **Operations** share one topic as a tagged union. New operations are added at its end; existing ones never change.
- **Components** are named JSON values. Any name is allowed. A name with a registered Rust type is checked when it is set and read natively without parsing again.
- **Collision** is decided by a membership layer and a mask on each collider: both must match. A contact is reported once, when it begins, and never for map walls, which have no id.
- **Physics** is internal. An entity lives in one or both of two worlds, a rigid-body simulation and one that resolves overlaps like older games. Worlds never interact. When an entity is in both, a fixed order decides whose position counts, retro first, and the other copy is moved to match.
- **Positions** are published every tick for every entity in id order, after physics, also while paused.
- **Parents** move their children, never in a cycle. Removing a parent leaves its children.
- **The camera** follows one entity with smoothing, look-ahead, bounds, and shake, and can be split into views.

### Behaviours

A component whose name is a registered **behaviour** creates an instance for that entity, configured by the value. Behaviours never call each other: they propose velocities and emit named events. Three modes, `hurt`, `attack`, and `death`, hold an entity, and proposals are ignored while one lasts. Projectiles, health, and pathfinding belong to this part. A character's movement through solid ground does too; it computes the move itself and hands the result to game core.

### Areas

An area is loaded whole or not at all: every reference and component is checked before the first message is sent. The part remembers what it placed, so unloading removes exactly that. Flags and slots are its own data and are saved as one block. Commands that load, save, or clear are accepted only from the controller, when one is named.

### Loading and saving an area, step by step

**Starts when** the game's controller publishes `game-area/load`, the player enters an exit, or a watched area's file changes. Saving starts with `game-area/save-slot`.

1. The **area** module reads the whole area: its data, map, sprites, and sounds. It checks every reference and component before publishing anything.
2. It stops the running area's script and publishes commands that remove what the old area placed.
3. It publishes the new area's sprites, sounds, map, and entities. **Game core** creates the entities, **behaviours** attaches the behaviours their components name, and **audio** loads the sounds.
4. It starts the area's script, if there is one, and on a later tick publishes the saved flags, once the script can hear them.
5. To save, the module stores in the numbered slot the area's name, the followed entity's position, the flags, the components each prefab marks as saved, and the game's own data. It hands everything to **persistence** as one block.
6. Loading a slot restores its flags first, because they decide what the area places, and then loads the area as above.

What happens when a step fails is under [failure cases](#failure-cases).

### Screens and states

A screen is a JSON document of nodes laid out with flexbox. Screens stack; the topmost receives input first and may leave the rest to those below. Text in it comes from string tables, so a language change needs no new document. The state stack decides what is paused: each state names what it holds, and the part combines them into one pause message for each owner. Showing a state's screen is left to the state's owner.

### What a game adds

A game registers its own behaviours, effects, screen widgets, and component types under names, and data uses the names. Registering a built-in name replaces the built-in. A Lua guest can provide a behaviour or an effect: it announces the name, and the part calls it for each instance by direct send, within the guest's limits.

## Interfaces

- Topics `game-core/*`, `game-behaviours/*`, `game/event`, `game-area/*`, `game-input/*`, `game-effects/*`, `game-states/*`, `game-inspector/*`, and `game-ui/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).
- Direct sends: `game-core` answers component and world queries, `game-area` lists areas, `game-behaviours` describes an entity, `game-inspector` combines all of it.
- The services `components` and `queries`, for native modules ([modules design](modules.md#interfaces)).
- Contracts in Rust for behaviours, effects, and widgets, in `bones_engine::game_engine`.
- Two JSON formats, areas and screens, each with a generated [schema](../../../schemas/README.md).

## Failure cases

| What fails                                                       | What happens                                                                                                         |
| ---------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| An area file has an unknown name, a bad value, or a missing file | The area is refused with the place and the reason; the running one stays                                             |
| A scripted behaviour rejects its parameters                      | It is reported when it attaches: the area check runs without guests                                                  |
| A guest that provides a behaviour or effect is quarantined       | Its instances do nothing until it returns                                                                            |
| A screen document has an error                                   | It is not shown, and the error is reported                                                                           |
| A map lacks its ground or collision layer                        | It loads without that part                                                                                           |
| Someone other than the controller commands an area               | Refused, with a message naming the sender                                                                            |
| A slot is empty, or its area no longer loads                     | Nothing changes, and the flags return to what they were                                                              |
| A save cannot be written                                         | The game continues, and the save is missing after a restart; the log names the reason, but no message tells the game |

## Limits

- Two dimensions, with rectangles and triangles as colliders. The retro world treats a triangle as its box.
- One area is loaded at a time.
- A map's walls are rectangles; slopes come from placed triangles.
- A character neither pushes bodies nor rides moving platforms.
- Paths are planned on a grid of 16 units.
- There is no networking.
