# ADR-074: Gameplay behaviours and characters are configured by data

Supersedes [ADR-057](archived/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md) and [ADR-063](archived/ADR-063-characters-are-moved-by-a-built-in-controller.md); with [ADR-072](ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md), [ADR-075](ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), [ADR-076](ADR-076-game-screens-are-a-native-module-driven-by-data.md), and [ADR-077](ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md), supersedes [ADR-060](archived/ADR-060-game-engine-parts-for-input-effects-and-world-state.md) and [ADR-064](archived/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md); with [ADR-075](ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), supersedes [ADR-062](archived/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md).

## Problem

game-core simulates bodies and knows nothing of health, enemies, or a jump. Every game writes the same behaviours again: an enemy that chases, winds up, strikes, takes hits, drops a reward, and dies; a door with states; a character that runs on slopes. Written in code per level, they are repeated, and an area that should be data has to be a program.

## Decision

- **Actors are configured, not coded.** The `game-behaviours` part runs behaviours attached to entities by their components: health and combat, chasing, melee and ranged attacks, patrol, flight, state machines, tweens, and timers. A game's own behaviours use the same contract ([ADR-073](ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)).
- **Targets are a set.** Actors go for the nearest of the entities named as targets.
- **Swings, projectiles, and defeat are resolved by the part, and reported as events.** What a state looks like and what a reward means stay with the game.
- **The actor lifecycle stays in the host.** `hurt`, `attack`, and `death` hold an entity. A game's own machine runs beside them and waits while the entity is held.
- **State machines, tweens, and timers are built-in behaviours,** written against the public contract. A machine holds states with animations, enter and exit actions, movement, a strike, and transitions on events, time, or conditions.
- **game-core answers world queries:** rays, rectangles, circles, and radii with layer masks, over colliders and map geometry. Line of sight and pathfinding use them. Paths come from an A* on a grid around boxes.
- **A character is moved by a built-in controller.** The `character` behaviour takes what the entity's other behaviours propose and moves a kinematic body itself, one axis at a time, with gravity, steps, slopes on triangle colliders, and ground snapping. It has the final word on the velocity. `run`, `jump`, and `dash` are small replaceable behaviours on top. Physics moves every other body.
- **Gravity belongs to the world.** An area declares it; zero is a world seen from above.
- **The logic is a plain type** that takes declarations, positions, ticks, and swings and returns events; the module is an adapter around it.

## Rationale

- Unreal's Gameplay Ability System, Unity's components, and Godot's attached scripts all configure shared behaviours per entity.
- Events keep the part free of game rules: one game turns a reward into coins, another into something else.
- Swings, damage, and defeat are the engine's contract with every game. A replaceable machine would make that contract depend on content each game can break.
- Godot's `CharacterBody2D` and Unity's character controller are kinematic too: the feel of a jump is a rule the game sets, not a result of forces. One axis at a time is predictable and testable without a physics backend.
- A state machine written as an ordinary behaviour proves the contract is enough for a feature of that size.
- A grid is enough for areas built from boxes, and the area already holds the boxes.

## Rejected alternatives

- **Behaviours in game-core.** It is a simulation of bodies, shared by games without combat.
- **A Rust library in each guest.** Each would hold its own actors, and nothing would arbitrate between two guests' swings.
- **Characters as dynamic bodies.** Jumps and slopes would depend on the backend.
- **A backend's own character controller.** Only one backend has one.
- **Hit and death timing as a default machine.** Every game's combat would rest on data the engine cannot check.
- **A scripting format for machines.** Another language to learn, where components and events already say what is needed.
- **A navigation mesh.** More to author, with the same paths in areas made of boxes.
