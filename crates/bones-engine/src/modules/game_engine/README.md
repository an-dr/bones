# game engine

The game engine as one composition: the 2D simulation, the state stack, input actions, effects, game screens, behaviours, and areas, registered together in the order they depend on each other ([ADR-072](../../../../../docs/developer-guide/architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md)).

**Using it:** [The game engine](../../../../../docs/user-guide/game-engine/index.md) in the user guide: how the parts fit, a first game, and a page per part.

## Working on it

`GameEngine` is a builder that collects the parts; the kernel registers them as modules in this order: `game-core`, `game-states`, `game-input`, `game-effects`, `game-behaviours`, `game-area`, `game-inspector`, `game-ui`. Each part keeps its own bus endpoint, so an application may still register one alone with `.module(...)`.

| Part                               | Covers                                                    | Kernel feature                   | User guide                                                             |
| ---------------------------------- | --------------------------------------------------------- | -------------------------------- | ---------------------------------------------------------------------- |
| [core](core/README.md)             | entities, physics, collision, tilemaps, camera            | `game-core`                      | [Game core](../../../../../docs/user-guide/game-engine/game-core.md)   |
| [components](components/README.md) | named component storage and its query service (a library) | —                                | [Game core](../../../../../docs/user-guide/game-engine/game-core.md)   |
| [states](states/README.md)         | the state stack and what each state pauses                | `game-states`                    | [States](../../../../../docs/user-guide/game-engine/states.md)         |
| [input](input/README.md)           | bindings to named actions, rebinding, local players       | `game-input`                     | [Input](../../../../../docs/user-guide/game-engine/input.md)           |
| [effects](effects/README.md)       | fades, particles, named effects                           | `game-effects`                   | [Effects](../../../../../docs/user-guide/game-engine/effects.md)       |
| [behaviours](behaviours/README.md) | behaviours, actors, state machines, tweens, characters    | `game-behaviours`                | [Behaviours](../../../../../docs/user-guide/game-engine/behaviours.md) |
| [area](area/README.md)             | areas as data, prefabs, flags, save slots, scripts        | `game-area`, `game-area-scripts` | [Areas](../../../../../docs/user-guide/game-engine/area.md)            |
| [inspector](inspector/README.md)   | entity inspection and its overlay                         | `game-inspector`                 | [Inspector](../../../../../docs/user-guide/game-engine/inspector.md)   |
| [ui](ui/README.md)                 | game screens as data                                      | `game-ui`                        | [Game UI](../../../../../docs/user-guide/game-engine/game-ui.md)       |

The shared component contract is a library rather than a module: game-core owns its service, and area loading and native extensions use that service without depending on the game-core module. The extension contracts a game implements — `Behaviour`, `Effect`, `Widget`, and registered component types — are [ADR-073](../../../../../docs/developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md).

Run `cargo test -p bones-engine --lib --all-features game_engine` for every part, or add the part, as in `game_engine::area`, for one.
