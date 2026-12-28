# ADR-062: Game data composes into prefabs, state machines, and tweens

Superseded by [ADR-074](../ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md) and [ADR-075](../ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md).

Supersedes parts of [ADR-057](ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md) and [ADR-058](ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md).

## Problem

With behaviours open to registration ([ADR-061](ADR-061-game-engine-extension-contracts.md)), content still repeated itself and still needed code. Two enemies that differ in health were two full prefabs. An enemy with a telegraphed attack needed a behaviour written in Rust or Lua, and anything that bobs, fades, or happens after a delay needed its own timing code.

## Decision

- **Prefabs compose.** A prefab may extend another, merging its fields and nested component values over the base, and may list child prefabs that spawn attached at an offset and leave with their parent.
- **State machines are a built-in behaviour.** A `state_machine` component holds states with animations, enter and exit actions, movement, a strike, and transitions on events, elapsed time, or conditions. It proposes velocities and emits events like any other behaviour, through the public contract.
- **Tweens and timers are built-in behaviours.** `tween` changes a drawn property, a position, the camera zoom, or a named value over time; `timer` announces `timer.<name>`. Both can be attached by component or by message.
- **The actor lifecycle stays in the host.** `hurt`, `attack`, and `death` remain states of the gameplay module that hold an entity, rather than a default state machine of a health behaviour. A game's machine runs beside them and waits while the entity is held.

## Rationale

- Inheritance and child entities are what Unity's prefab variants and Godot's inherited scenes give a designer, and merging JSON needs no new format.
- A state machine as data covers the common enemy, door, and boss, and writing it as an ordinary behaviour proves the contract is enough for a feature of that size.
- Swings, damage, and defeat are the engine's contract with every game. Expressing them as a replaceable machine would make that contract depend on content each game could break.

## Consequences

- A telegraphed charge attack, a pickup that fades in, and a child decoration are written in `area.json` alone.
- Two mechanisms hold an entity's state: the host's lifecycle and a machine's own state. The inspector shows both.

## Rejected alternatives

- **A separate scripting format for machines.** Another language to learn and validate, where components and events already say what is needed.
- **Hit-and-death timing as a default machine.** It would remove one concept and make every game's combat rest on data the engine cannot check.
