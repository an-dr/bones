# ADR-083: Physics is internal to game-core, with several worlds per entity

Supersedes [ADR-022](archived/ADR-022-physics-stays-inside-game-core-internal-physics-tiles-graphics-grouping-no-separate-crates.md).

## Problem

Some entities need rigid bodies, others the feel of an arcade game: no mass, immediate stops, boxes against boxes. Both must live in one scene, and one entity must be able to live in both simulations. The seam between them must not look like a component other modules may depend on.

## Decision

- **Physics is a set of internal modules of game-core.** A `PhysicsBackend` trait has two implementations: `Rapier2dBackend` for rigid bodies and `RetroBackend` for boxes that stop at boxes. No other module depends on them; they ask game-core's world queries instead.
- **An entity is registered in any subset of the worlds,** named when it spawns.
- **Every world steps fully and independently** under its own rules.
- **One world is authoritative.** The entity's position is read from the highest-priority world it is in. The order is fixed: retro, then rapier2d.
- **Every other world's copy is snapped to the winner** before the next tick, so worlds never drift apart, and bodies that live in one world collide with the entity where it is drawn.

## Rationale

- Independent worlds leave rapier2d's tuned solver and contacts untouched.
- A moving copy, rather than a frozen one, gives a body of the losing world a real contact response.
- A fixed order makes conflicts deterministic and easy to reason about.
- A trait with two implementations is as swappable inside a crate as across crates, without packages nobody else uses.

## Rejected alternatives

- **Physics as crates of its own.** Built and moved back: no second consumer appeared.
- **A shared contact model for both backends.** It would replace rapier2d's narrow phase, for an ability nobody needs: worlds only have to agree on a position.
- **Each backend sees the other's bodies as static obstacles.** One entity could not be simulated in both.
- **One backend per simulation.** The same limit.
