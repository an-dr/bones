# bones-module-game-engine

The game engine as one composition: the 2D simulation, game screens, gameplay behaviours, and areas, registered together in the order they depend on each other ([ADR-059](../../../docs/adr/ADR-059-the-game-engine-is-one-composed-module.md)).

## Quick start

```rust
use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;

Kernel::new()
    .window("My game", 800, 600)
    .game_engine(
        GameEngine::new()
            .areas(Areas::new("areas").assets("assets").controller("session"))
            .ui(),
    )
    .run()?;
```

`GameEngine::new()` is the simulation alone; each method adds a part, and `.areas(...)` adds gameplay too. The kernel registers the parts as modules in this order: `game-core`, `gameplay`, `area`, `game-ui`.

## Parts

| Subcrate                           | Part                                                      | Kernel feature           |
| ---------------------------------- | --------------------------------------------------------- | ------------------------ |
| [core](core/README.md)             | ECS, collision, tilemaps, sprite animation (ADR-019)      | `game-core`              |
| [ui](ui/README.md)                 | Game screens as data: menus, HUDs, dialogs (ADR-056)      | `game-ui`                |
| [gameplay](gameplay/README.md)     | Health, rewards, chase, and melee by configuration (ADR-057) | `gameplay`            |
| [area](area/README.md)             | Areas as data, with optional Lua scripts (ADR-058)        | `area`, `area-scripts`   |

Each part keeps its own bus endpoint, and an application may register one alone with `.module(...)`.
