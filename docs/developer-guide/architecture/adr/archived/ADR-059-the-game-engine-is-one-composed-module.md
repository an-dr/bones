# ADR-059: The game engine is one composed module

Superseded by [ADR-072](../ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md).

## Problem

A game on bones registers four modules that only make sense together: game-core, gameplay, area, and game-ui. Each is its own crate at the top of the kernel, and the application registers them one by one, in the order they depend on each other. Nothing says which modules form the game engine, a wrong order fails at run time, and each new game repeats the same composition.

## Decision

The game modules live under one crate, `bones-module-game-engine`, as its subcrates: `core` (game-core, ADR-019), `ui` (ADR-056), `gameplay` (ADR-057), and `area` (ADR-058). Their packages are `bones-game-engine-*`.

- **One composition.** `GameEngine` collects the parts an application picks — the simulation always, and `.gameplay()`, `.areas(...)`, and `.ui()` — and the kernel's `.game_engine(...)` registers them in dependency order: the simulation, then gameplay and areas, then screens, which draw above the scene and are offered input first.
- **Parts stay modules.** Each part keeps its own bus endpoint (`game-core`, `gameplay`, `area`, `game-ui`), so messages still name the part that sent them, and an application may still register a part alone with `.module(...)`.
- **Features select parts.** The kernel features `game-core`, `game-ui`, `gameplay`, `area`, and `area-scripts` turn on the matching parts of the one crate; every part beyond the simulation includes it.
- **Paths stay.** `bones_kernel::game_core`, `game_ui`, `gameplay`, and `area` re-export the parts; `bones_kernel::game_engine::GameEngine` is the composition.

## Rationale

- Engines present their game layer as one engine with subsystems: Godot's servers behind one engine, Unity's packages under one runtime, Bevy's `DefaultPlugins` grouping plugins that each stay a plugin. Grouping states what belongs together; keeping each part a module keeps them replaceable.
- A composition that knows the order removes the one mistake every game could make, registering areas before the simulation they act on.
- One bus endpoint per part keeps sender checks meaningful: the area module accepts states only from `gameplay`, and tests read who said what.

## Consequences

- A game composes its engine in one call; adding a part is one method.
- A new game part is a new subcrate and a `GameEngine` method, not a new kernel-level module.
- The Lua host stays outside: it is a guest host any application may use, and the area part only holds its control.

## Rejected alternatives

- **One module with one endpoint.** Every message would come from one sender, and the checks that rely on the sender would lose their meaning.
- **Folder grouping only.** The crates would sit together, but every application would still register and order them by hand.
