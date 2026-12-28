# ADR-057: Gameplay behaviours are a module configured by data

Superseded in part by [ADR-061](ADR-061-game-engine-extension-contracts.md), [ADR-062](ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md), and [ADR-063](ADR-063-characters-are-moved-by-a-built-in-controller.md).

## Problem

game-core simulates bodies but knows nothing of health, rewards, or enemies (ADR-019). Every game therefore writes the same behaviours again: an enemy that walks toward the player, winds up an attack that lands partway through its animation, takes a few hits, drops a reward, and plays a death before it disappears. Written in each level or each guest, the code is repeated per level and per game, and an area that should be data has to be a program.

## Decision

Reusable gameplay behaviours are a native module behind the kernel's opt-in `gameplay` feature, part of the game engine (ADR-059) as `GameEngine::gameplay`, registered after game-core.

- **Actors are configured, not coded.** An owner spawns a game-core entity, then declares it an actor with `gameplay/actor`: health, rewards, the box a swing must touch, hurt and death durations, and optional `chase` and `melee` behaviours. The configuration is JSON in the message, with defaults for every field.
- **One target.** `gameplay/target` names the entity actors pursue and hurt, usually the player. Actors read positions from game-core's authoritative transforms (ADR-026) and steer with velocity commands; an actor without `chase` is never given a velocity, so a pushable stays pushable.
- **Swings are resolved by the module.** The player's code publishes `gameplay/attack`: an origin, a direction, a lane, and damage. The module strikes at most the nearest living actor in the lane and answers with `gameplay/hit`; a repeated sequence is ignored.
- **Outcomes are events.** The module publishes `gameplay/damage` when an actor's attack lands on the target, `gameplay/state` when an actor's state changes (`idle`, `walk`, `attack`, `hurt`, `death`, `gone`), and `gameplay/defeated` with the actor's rewards. What a state looks like, and what a reward means, stay with the owner.
- **Logic without the engine.** The behaviours are a plain type, `Actors`, that takes declarations, positions, ticks, and swings and returns events. The module is a thin adapter around it.

## Rationale

- Engines that ship a gameplay layer split it this way: Unreal's Gameplay Ability System and its attribute sets, Unity's component-per-behaviour model, and Godot's scene-attached scripts all configure shared behaviours per entity instead of writing them per level.
- Events instead of callbacks keep the module free of game rules: one game turns a `death` state into an animation and a reward into coins, another into something else, without the module knowing.
- Keeping steering to velocity commands leaves collision and pushing to game-core's physics, the one owner of motion.

## Consequences

- An area or a guest adds an enemy with one message and no code.
- Behaviours beyond `chase` and `melee` (ranged attacks, patrols, pickups) are new fields of the actor format, added when a game needs them.
- There is one target. Several players, or actors that fight each other, need the target to become a set.

## Rejected alternatives

- **Behaviours in game-core.** game-core is a simulation of bodies, shared by games with no combat; health and rewards are a layer above it.
- **A Rust library linked into each guest.** Each guest would repeat the state of every actor and nothing would arbitrate two guests' swings, the same reason game screens became a module (ADR-056).
