# ADR-079: Drawing, input, and sound belong to the engine, not to the game parts

Supersedes [ADR-018](archived/ADR-018-core-2d-presentation-input-and-persistence-gaps.md). Its persistence module is part of the kernel by [ADR-078](ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md).

## Problem

A map viewer or a media tool needs a scrollable view, layers, shapes, text, a mouse, a gamepad, and sound as much as a game does. Placed in the game engine, they would be missing from every other application and tie the simulation to presentation.

## Decision

- **The camera is the renderer's.** Senders submit world coordinates and the renderer applies the active view. Layers, rotation, scale, flip, tint, shapes, and text are parts of `gfx/*`.
- **Mouse and gamepad are on `input/*`** beside the keyboard, raw. Meaning is added above them, by input actions in a game.
- **Sound is a module of its own,** `audio`, over a bought backend that knows nothing of **bones**.
- **What an extension saves crosses the bus.** A guest gets no file access of its own.

## Rationale

- None of this is specific to games, and it extends the contract that the engine draws and others send commands ([ADR-002](ADR-002-engine-owned-rendering.md)).
- game-core stays free of what is not simulation ([ADR-019](ADR-019-2d-game-core-module-native-bought-dependencies.md)).
- A trusted module over an operating system facility is the pattern the other modules follow.

## Rejected alternatives

- **These abilities inside game-core.** Drawing text would need a simulation.
- **A mixer of our own.** Nothing in **bones** needs more than what existing backends do.
- **A file system grant for each extension.** It opens the sandbox one extension at a time.
