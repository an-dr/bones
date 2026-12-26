# crates

Every crate in the repository. Folder name matches crate name throughout, so a path on disk and a name in `cargo tree` are the same string. The kernel infrastructure and optional modules nest under `bones-engine/`; the launcher and pure versioning crate live beside it.

## The public surface

[bones-engine](bones-engine/README.md) is the one crate an embedder depends on. It holds the composition root — the builder API — directly, and re-exports a curated set of the crates nested beneath it. Everything under `bones-engine/` that it does not re-export is an implementation detail — an embedder reaches all of it through this one crate, which is the single public library surface (ADR-030).

### Kernel infrastructure — always present, names no native module

| Crate                                                           | Responsibility                                                                                                                                                         |
| --------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [bones-engine-kernel-infra](bones-engine/bones-engine-kernel-infra/README.md) | Bus, logging, platform (SDL), persistence, and the frame loop — everything native modules depend *on*, plus everything that runs without naming one (ADR-030, ADR-031) |

The kernel infrastructure must build and run with no native modules registered at all.

### Native modules — optional, consumer-composed

Nested beside `bones-engine-kernel-infra`, not inside it: each is its own crate, so a disabled feature means it never compiles, and Cargo — not discipline — stops one from depending on another (ADR-030). All individually optional; embedders add their own the same way (ADR-017).

| Crate                                                                                  | Responsibility                                                                                                                                    |
| -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| [bones-engine-module-renderer](bones-engine/bones-engine-module-renderer/README.md)                  | Executes `gfx/*` draw batches, presents                                                                                                           |
| [bones-engine-module-ui](bones-engine/bones-engine-module-ui/README.md)                              | egui: widget specs in, draw data and events out                                                                                                   |
| [bones-engine-module-audio](bones-engine/bones-engine-module-audio/README.md)                        | `audio/*` music and effects, backed by kira                                                                                                       |
| [bones-engine-module-game-engine](bones-engine/bones-engine-module-game-engine/README.md)            | The game engine: registers the six parts below together (ADR-059)                                                                                 |
| [bones-engine-game-core](bones-engine/bones-engine-module-game-engine/core/README.md)         | ECS, collision, tilemaps, sprite animation                                                                                                        |
| [bones-engine-game-input](bones-engine/bones-engine-module-game-engine/input/README.md)       | Input actions: keys, buttons, and sticks bound to named actions, rebindable                                                                       |
| [bones-engine-game-effects](bones-engine/bones-engine-module-game-engine/effects/README.md)   | Screen fades and particle bursts                                                                                                                  |
| [bones-engine-game-ui](bones-engine/bones-engine-module-game-engine/ui/README.md)             | Game screens as data: menus, HUDs, dialogs, images                                                                                                |
| [bones-engine-game-gameplay](bones-engine/bones-engine-module-game-engine/gameplay/README.md) | Gameplay behaviours by configuration: health, rewards, chase, melee, ranged, patrol, flee, pathfinding                                            |
| [bones-engine-game-area](bones-engine/bones-engine-module-game-engine/area/README.md)         | Areas as data: map, prefabs, sounds, triggers, pickups, spawners, saved flags, optional Lua script                                                |
| [bones-engine-module-web](bones-engine/bones-engine-module-web/README.md)                            | wry panels and the bus/page JSON bridge                                                                                                           |
| [bones-engine-module-os](bones-engine/bones-engine-module-os/README.md)                              | Clipboard, browser, native file dialogs, and HTTPS fetch on a guest's behalf                                                                      |
| [bones-engine-module-single-instance](bones-engine/bones-engine-module-single-instance/README.md)    | Single instance per user: the claim an application makes in `main`, and later launches carried onto the bus                                       |
| [bones-engine-module-install](bones-engine/bones-engine-module-install/README.md)                    | `bones-engine-lib-deployment` on the bus: installation, registration, and self-update over `install/*`                                      |
| [bones-engine-module-devtools](bones-engine/bones-engine-module-devtools/README.md)                  | An opt-in, loopback-only channel that posts page messages and records the bus                                                                     |
| [bones-engine-module-wasm](bones-engine/bones-engine-module-wasm/README.md)                          | The opt-in extension host: loads `.wasm` components, gives each a bus endpoint, and owns quarantine, hot reload, and runtime activation (ADR-040) |

### Kernel libraries — plain Rust, no bus

| Crate                                                                             | Responsibility                                                                                                                                |
| --------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| [bones-engine-module-lua](bones-engine/bones-engine-module-lua/README.md)                       | The Lua side of the extension subsystem: extensions as folders of Luau source with the extension contract; the kernel's `lua` feature         |
| [bones-engine-module-window-manager](bones-engine/bones-engine-module-window-manager/README.md) | The desktop's windows, monitors, hotkeys, overlays, and menus on the bus; the kernel's `window-manager` feature                               |
| [bones-engine-module-ai](bones-engine/bones-engine-module-ai/README.md)                         | Teaches the user's AI agents to work with the application, through the skills it ships, and follows their progress; the kernel's `ai` feature |
| [bones-engine-module-tray](bones-engine/bones-engine-module-tray/README.md)                     | The application's tray icon on SDL's tray API; the kernel's `tray` feature                                                                    |
| [bones-engine-kernel-launch](bones-engine/bones-engine-kernel-launch/README.md)                 | Start a program in a folder, detached, or open a terminal there; the kernel's `launch` feature                                                |
| [bones-engine-kernel-watch](bones-engine/bones-engine-kernel-watch/README.md)                   | Watch folders and report debounced changes; the kernel's `watch` feature                                                                      |
| [bones-engine-kernel-consent](bones-engine/bones-engine-kernel-consent/README.md)               | Capabilities a guest requests and the user grants, and settings a guest declares; the kernel's `consent` feature                              |

## Deployment

[bones-engine-lib-deployment](bones-engine-lib-deployment/README.md) is how an application installs and updates itself: the launcher runtime and version folders by default, and placement, updates, rollback, and desktop registration behind its `install` feature (ADR-068). It links no kernel crate; `bones-engine-module-install` puts it on the bus.

## AI setup

[bones-ai](bones-engine-lib-ai/README.md) places a product's skills in the user's AI coding tools or in one folder, keeps the copies current, and removes them (ADR-065). It is a library and the `bones-ai` command, and links no kernel crate; `bones-engine-module-ai` puts it on the bus.

## Application executables

[bones-engine-execs](bones-engine-execs/README.md) generates editable source for one product app and launcher, and holds the launcher's runtime. The app composes `bones-engine`; the launcher links `bones-engine-execs`, never the kernel. [bones-engine-build](bones-engine-build/README.md) builds the two binaries together and returns the artifacts Cargo reports. The extension host in [examples/embedding/extension-host](../examples/embedding/extension-host/README.md) is the composition the extension examples run on; it is not distributed.

## Developer tools

[bones-develop](../apps/bones-engine-develop/README.md), in `apps/` as the one binary bones ships, is the tool a user installs: it creates and upgrades product projects, builds an app and launcher, runs the hot-reload loop, and serves the devtools channel to an AI agent over MCP. It depends on `bones-engine-messages`, `bones-engine-build`, and `bones-engine-execs`, never on the kernel. Using it is in the [manual](../docs/user-guide/tools/bones-develop.md).

## Building an extension

[bones-engine-build](bones-engine-build/README.md) builds extension crates for `wasm32-wasip2` and app/launcher pairs, finding artifacts in Cargo's output. `cargo xtask`, `bones-develop`, and `bones-engine-test` share its build mechanics (ADR-043, ADR-055). It depends on no bones crate.

## Testing an extension

[bones-engine-test](bones-engine-test/README.md) runs one built extension on a headless kernel for a product's own tests: it sends input, steps frames at a fixed rate, and returns what the extension published, including its draw commands as text. It depends on `bones-engine` and `bones-engine-messages` only.

## The shared contract

[bones-engine-messages](bones-engine-messages/README.md) is the one crate both the host and WASM guest code depend on — typed core messages and their payload codecs (tick, input, gfx, ui, audio, web, lifecycle, extension control). Its default build stays small for native users; the optional `guest` feature adds WIT bindings, typed bus helpers, and inbound decoding for Rust WASM guests (ADR-055). The contract itself — the WIT package, the wire format, and its conformance vectors — is its folder [wit](bones-engine-messages/wit/README.md) (ADR-067). The crate is the ABI line.

## Rules

- Extensions depend on the ABI only — through the `bones-engine-messages` `guest` feature in Rust — never on the host crates above.
- `bones-engine-kernel-infra`'s bus and contract modules know nothing about presentation — messaging must stay usable headless.
- `bones-engine-kernel-infra`'s logging module is a universal leaf: anyone may depend on the crate for it, and the crate itself depends on no other crate here.
- A native module never depends on another module's crate; it goes through a service in the registry `bones-engine-kernel-infra`'s bus owns (ADR-031). `bones-engine` is the sole exception, and only because composing them is its job.
- Nothing depends on `bones`, and nothing outside `bones-engine/` depends on `bones-engine-kernel-infra` or a `bones-module-*` crate except `bones-engine` itself.

The dependency graph, and what counts as a violation, is in [docs/developer-guide/architecture/structure.md](../docs/developer-guide/architecture/structure.md). File-layout conventions — one type per file, tests out of line, what a crate README should say — are in [docs/developer-guide/code-style.md](../docs/developer-guide/code-style.md).
