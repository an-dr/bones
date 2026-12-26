# crates

The crates bones publishes. A crate exists where somebody depends on it without the rest; everything else is a module inside one of them ([ADR-067](../docs/developer-guide/adr/ADR-067-bones-is-published-as-five-crates.md)).

| Crate                                                                | Holds                                                                                          | Release tag         |
| -------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ------------------- |
| [bones-engine](bones-engine/README.md)                               | The engine: kernel, modules, game engine, and the `build` and `test` features                  | `v*`                |
| [bones-engine-messages](bones-engine-messages/README.md)             | The contract a guest is written against: WIT, wire format, typed messages, Rust guest bindings | `abi-v*`            |
| [bones-engine-lib-deployment](bones-engine-lib-deployment/README.md) | The launcher, version folders, and installing and updating an application                      | `lib-deployment-v*` |
| [bones-engine-lib-ai](bones-engine-lib-ai/README.md)                 | A product's skills in the user's AI tools, and the `bones-ai` command                          | `lib-ai-v*`         |
| [bones-engine-develop](../apps/bones-engine-develop/README.md)       | The `bones-develop` command, in `apps/`                                                        | `develop-v*`        |

## The engine

[bones-engine](bones-engine/README.md) is the one crate an embedder depends on, and its single public library surface (ADR-030). The infrastructure and the modules inside it are private: what the crate root does not export is an implementation detail.

### Infrastructure

[src/infra](bones-engine/src/infra/README.md) holds the bus, logging, platform (SDL), persistence, and the frame loop: everything modules depend *on*, plus everything that runs without naming one (ADR-030, ADR-031). It must build and run with no module registered at all.

### Modules

Each is a folder behind a feature, so a disabled one never compiles. `cargo xtask lint` stops one from naming another. An embedder adds its own the same way (ADR-017).

| Module                                                                | Responsibility                                                                                                                                    |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| [renderer](bones-engine/src/modules/renderer/README.md)               | Executes `gfx/*` draw batches, presents                                                                                                           |
| [ui](bones-engine/src/modules/ui/README.md)                           | egui: widget specs in, draw data and events out                                                                                                   |
| [audio](bones-engine/src/modules/audio/README.md)                     | `audio/*` music and effects, backed by kira                                                                                                       |
| [game-engine](bones-engine/src/modules/game_engine/README.md)         | The game engine: registers the parts below together (ADR-059)                                                                                     |
| [web](bones-engine/src/modules/web/README.md)                         | wry panels and the bus/page JSON bridge                                                                                                           |
| [os](bones-engine/src/modules/os/README.md)                           | Clipboard, browser, native file dialogs, and HTTPS fetch on a guest's behalf                                                                      |
| [single-instance](bones-engine/src/modules/single_instance/README.md) | Single instance per user: the claim an application makes in `main`, and later launches carried onto the bus                                       |
| [install](bones-engine/src/modules/install/README.md)                 | `bones-engine-lib-deployment` on the bus: installation, registration, and self-update over `install/*`                                            |
| [devtools](bones-engine/src/modules/devtools/README.md)               | An opt-in, loopback-only channel that posts page messages and records the bus                                                                     |
| [wasm](bones-engine/src/modules/wasm/README.md)                       | The opt-in extension host: loads `.wasm` components, gives each a bus endpoint, and owns quarantine, hot reload, and runtime activation (ADR-040) |
| [lua](bones-engine/src/modules/lua/README.md)                         | The Lua side of the extension subsystem: extensions as folders of Luau source with the extension contract; the `lua` feature                      |
| [window-manager](bones-engine/src/modules/window_manager/README.md)   | The desktop's windows, monitors, hotkeys, overlays, and menus on the bus; the `window-manager` feature                                            |
| [ai](bones-engine/src/modules/ai/README.md)                           | Teaches the user's AI agents to work with the application, through the skills it ships, and follows their progress; the `ai` feature              |
| [tray](bones-engine/src/modules/tray/README.md)                       | The application's tray icon on SDL's tray API; the `tray` feature                                                                                 |

The parts of the game engine, each also registrable alone:

| Part                                                                    | Responsibility                                                                                         |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| [core](bones-engine/src/modules/game_engine/core/README.md)             | ECS, collision, tilemaps, sprite animation                                                             |
| [input](bones-engine/src/modules/game_engine/input/README.md)           | Input actions: keys, buttons, and sticks bound to named actions, rebindable                            |
| [effects](bones-engine/src/modules/game_engine/effects/README.md)       | Screen fades and particle bursts                                                                       |
| [ui](bones-engine/src/modules/game_engine/ui/README.md)                 | Game screens as data: menus, HUDs, dialogs, images                                                     |
| [gameplay](bones-engine/src/modules/game_engine/gameplay/README.md)     | Gameplay behaviours by configuration: health, rewards, chase, melee, ranged, patrol, flee, pathfinding |
| [area](bones-engine/src/modules/game_engine/area/README.md)             | Areas as data: map, prefabs, sounds, triggers, pickups, spawners, saved flags, optional Lua script     |
| [states](bones-engine/src/modules/game_engine/states/README.md)         | The state stack, and what each state pauses                                                            |
| [inspector](bones-engine/src/modules/game_engine/inspector/README.md)   | What an entity carries and what drives it, as an overlay                                               |
| [components](bones-engine/src/modules/game_engine/components/README.md) | Named component storage and its query service, shared by the other parts                               |

### Support libraries

Plain Rust for an application's native code, with no bus module:

| Library                                               | Responsibility                                                                                          |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| [launch](bones-engine/src/support/launch/README.md)   | Start a program in a folder, detached, or open a terminal there; the `launch` feature                   |
| [watch](bones-engine/src/support/watch/README.md)     | Watch folders and report debounced changes; the `watch` feature                                         |
| [consent](bones-engine/src/support/consent/README.md) | Capabilities a guest requests and the user grants, and settings a guest declares; the `consent` feature |

## Deployment

[bones-engine-lib-deployment](bones-engine-lib-deployment/README.md) is how an application installs and updates itself: the launcher runtime and version folders by default, and placement, updates, rollback, and desktop registration behind its `install` feature (ADR-068). It links no kernel crate; the `install` module puts it on the bus.

## AI setup

[bones-ai](bones-engine-lib-ai/README.md) places a product's skills in the user's AI coding tools or in one folder, keeps the copies current, and removes them (ADR-065). It is a library and the `bones-ai` command, and links no kernel crate; the `ai` module puts it on the bus.

## Application executables

`bones-develop new` generates editable source for a product's app and its launcher. The app composes `bones-engine`; the launcher links `bones-engine-lib-deployment`, never the kernel. `bones-engine`'s [`build` feature](bones-engine/src/build/README.md) builds the two and returns the artifacts Cargo reports. The extension host in [examples/embedding/extension-host](../examples/embedding/extension-host/README.md) is the composition the extension examples run on; it is not distributed.

## Developer tools

[bones-develop](../apps/bones-engine-develop/README.md), in `apps/` as the one binary bones ships, is the tool a user installs: it creates and upgrades product projects, builds an app and launcher, runs the hot-reload loop, and serves the devtools channel to an AI agent over MCP. It depends on `bones-engine-messages` and on `bones-engine`'s `build` feature, and starts no kernel. Using it is in the [manual](../docs/user-guide/tools/bones-develop.md).

## Building an extension

`bones-engine`'s [`build` feature](bones-engine/src/build/README.md) builds extension crates for `wasm32-wasip2` and app/launcher pairs, finding artifacts in Cargo's output. `cargo xtask`, `bones-develop`, and the `test` feature share its build mechanics (ADR-043, ADR-055).

## Testing an extension

`bones-engine`'s [`test` feature](bones-engine/src/test/README.md) runs one built extension on a headless kernel for a product's own tests: it sends input, steps frames at a fixed rate, and returns what the extension published, including its draw commands as text.

## The shared contract

[bones-engine-messages](bones-engine-messages/README.md) is the one crate both the host and WASM guest code depend on — typed core messages and their payload codecs (tick, input, gfx, ui, audio, web, lifecycle, extension control). Its default build stays small for native users; the optional `guest` feature adds WIT bindings, typed bus helpers, and inbound decoding for Rust WASM guests (ADR-055). The contract itself — the WIT package, the wire format, and its conformance vectors — is its folder [wit](bones-engine-messages/wit/README.md) (ADR-067). The crate is the ABI line.

## Rules

- Extensions depend on the ABI only — through the `bones-engine-messages` `guest` feature in Rust — never on the host crates above.
- The infrastructure's bus and contract modules know nothing about presentation — messaging must stay usable headless.
- The infrastructure names no module, so any module may use it.
- A module never names another module; it goes through a service in the registry the bus owns (ADR-031). `src/kernel` is the sole exception, and only because composing them is its job.
- The `bones-engine-lib-*` crates never depend on `bones-engine`.

The dependency graph, and what counts as a violation, is in [docs/developer-guide/architecture/structure.md](../docs/developer-guide/architecture/structure.md). File-layout conventions — one type per file, tests out of line, what a crate README should say — are in [docs/developer-guide/code-style.md](../docs/developer-guide/code-style.md).
