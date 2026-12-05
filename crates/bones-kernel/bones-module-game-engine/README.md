# bones-module-game-engine

The game engine as one composition: the 2D simulation, the state stack, input actions, effects, game screens, gameplay behaviours, and areas, registered together in the order they depend on each other ([ADR-059](../../../docs/developer-guide/adr/ADR-059-the-game-engine-is-one-composed-module.md)).

## Quick start

```rust
use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;
use bones_kernel::input_actions::InputActions;

Kernel::new()
    .window("My game", 800, 600)
    .game_engine(
        GameEngine::new()
            .areas(Areas::new("areas").assets("assets").controller("session"))
            .actions(InputActions::new(r#"{"attack": ["Space", "pad:West"]}"#)?)
            .effects()
            .ui(),
    )
    .run()?;
```

`GameEngine::new()` is the simulation alone; each method adds a part, and `.areas(...)` adds gameplay too. The kernel registers the parts as modules in this order: `game-core`, `states`, `actions`, `effects`, `gameplay`, `area`, `inspector`, `game-ui`.

## Parts

| Subcrate                         | Part                                                                                                     | Kernel feature         |
| -------------------------------- | -------------------------------------------------------------------------------------------------------- | ---------------------- |
| [core](core/README.md)           | ECS, collision, tilemaps, sprite animation (ADR-019)                                                     | `game-core`            |
| [states](states/README.md)       | The game's state stack: menu, play, pause, and what each pauses                                          | `game-states`          |
| [inspector](inspector/README.md) | Entities, behaviours, and events of a running game, and an overlay                                       | `game-inspector`       |
| [input](input/README.md)         | Keys, buttons, and sticks bound to named actions, rebindable (ADR-060)                                   | `game-input`           |
| [effects](effects/README.md)     | Screen fades and particle bursts (ADR-060)                                                               | `game-effects`         |
| [ui](ui/README.md)               | Game screens as data: menus, HUDs, dialogs, images (ADR-056, ADR-060)                                    | `game-ui`              |
| [gameplay](gameplay/README.md)   | Health, rewards, chase, melee, ranged, patrol, flee, pathfinding by configuration (ADR-057, ADR-060)     | `gameplay`             |
| [area](area/README.md)           | Areas as data: sounds, triggers, pickups, spawners, saved flags, optional Lua scripts (ADR-058, ADR-060) | `area`, `area-scripts` |

Each part keeps its own bus endpoint, and an application may register one alone with `.module(...)`.

The shared component contract is a library rather than a module. Game-core owns its service; area loading and native extensions use that service without depending on the game-core module.
