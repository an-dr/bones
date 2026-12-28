# ADR-063: Characters are moved by a built-in controller

Superseded by [ADR-074](../ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md).

Supersedes parts of [ADR-057](ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md) and [ADR-060](ADR-060-game-engine-parts-for-input-effects-and-world-state.md).

## Problem

[ADR-057](ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md) left all motion to game-core's physics and gameplay only sent velocities. That serves a top-down enemy and not a character: running and jumping need to know what the body stands on, to climb steps and slopes, and to forgive a late jump. Ranged actors shot through walls, and map collision did not feed pathfinding.

## Decision

- **game-core answers world queries.** Ray, rectangle, circle, and radius queries with collision layer masks, over placed colliders and map geometry, asked by direct send or through a behaviour's context. Navigation and line of sight use them.
- **A `character` behaviour is the movement controller.** It takes what the entity's other behaviours propose and moves a kinematic body through solid colliders itself, one axis at a time, with gravity, steps, slopes on triangle colliders, and ground snapping. It has the final word on the velocity and publishes contacts as a component and as events.
- **`run`, `jump`, and `dash` are small behaviours on top.** They hear input actions and steer the controller through the same context a game's own behaviour has, so a game replaces any of them.
- **Gravity belongs to the world.** An area declares it; zero is a world seen from above.

## Rationale

- Godot's `CharacterBody2D` and Unity's character controller move characters kinematically rather than as simulated bodies, because the feel of a jump is a rule the game sets, not a result of forces.
- Resolving one axis at a time is predictable, testable without a physics backend, and enough for boxes and triangle slopes.
- Keeping the controller a behaviour keeps physics as the owner of every other body.

## Consequences

- A platformer is an area and a key table, with no game code.
- Motion has two owners: physics for ordinary bodies and the controller for characters. A character does not push dynamic bodies.
- Slopes are triangle colliders; arbitrary polygons and moving platforms are not covered.

## Rejected alternatives

- **Characters as dynamic bodies.** Forces and restitution make jumps and slopes depend on the backend, and the retro and rapier backends would feel different.
- **The backend's own character controller.** Only one backend has one, and the behaviour must work on both.
