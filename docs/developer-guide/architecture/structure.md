# Structure

Component inventory, dependency rules, and source layout. Code-agnostic: components are logical units — how they map to crates/modules may change without touching this document.

Since [ADR-078](adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md) the core has two tiers: a fixed **kernel infrastructure** and optional, consumer-injectable **native modules** (detailed in [design/modules.md](../design/modules.md)).

Component names below are logical. They are private modules of `bones-engine`, the single public library surface ([ADR-078](adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md)).

## Kernel infrastructure components

| Component   | Responsibility                                                                                                                                                                                           | Depends on                                                                                                                                                                          |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| bus         | Topics, direct request/reply, delivery semantics, the `Module` contract and typed service registry (ADR-017), queue budgets and drop counters                                                            | logging                                                                                                                                                                             |
| persistence | Save/load of any endpoint's own state, and reads inside an optionally granted directory (`files`); unconditional, so native modules and extensions alike can rely on it (ADR-020, ADR-040)               | bus, logging                                                                                                                                                                        |
| platform    | SDL window, input sources, timing, event pump; headless mode; provides `window-surface` and `window-control`                                                                                             | logging                                                                                                                                                                             |
| runner      | Frame-phase loop skeleton — module-agnostic, so it sits in the kernel infrastructure (ADR-031); calls the module frame and shutdown hooks without naming any module (ADR-040)                            | bus, logging                                                                                                                                                                        |
| kernel      | The public surface plus the composition root: the builder API (`.module(...)` injection, and the renderer `.window(...)` brings and the `.ui()` sugar over it), and the one crate an embedder depends on | runner, bus, logging, messages; optional wasm/lua/renderer/ui/audio/game-core/game-ui/gameplay/area/web/os/instance/ai/tray/window-manager/deployment/devtools/launch/watch/consent |
| logging     | Structured sink and per-extension tagging                                                                                                                                                                | —                                                                                                                                                                                   |

## Native modules (first-party)

All feature-flagged and individually optional; embedders may add their own.

| Module              | Responsibility                                                                                                                                                                                                                                                                                                          | Uses (kernel infrastructure + services)                                                                                             |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| wasm                | The extension host (ADR-040): loads `.wasm` components against the WIT contract, gives each its own bus endpoint, and owns the watchdog, quarantine, hot reload, runtime activation, and `core/lifecycle` events (ADR-007, ADR-020)                                                                                     | bus; `registry` service; contract (`bones-engine-messages`)                                                                         |
| lua                 | The Lua guest host (ADR-051): guests as folders of Luau source, each on its own bus endpoint, with the wasm host's lifecycle, watchdog, quarantine, hot reload, and deny-lists                                                                                                                                          | bus                                                                                                                                 |
| renderer            | Executes gfx batches, presents; provides `draw-target`                                                                                                                                                                                                                                                                  | bus; `window-surface` service                                                                                                       |
| ui                  | egui integration: widget specs → draw data, events back                                                                                                                                                                                                                                                                 | bus; `draw-target` service                                                                                                          |
| audio               | Plays sound effects and music via `audio/*` on volume buses it persists, places sounds around a listener, ducks and pauses, backed by `kira`                                                                                                                                                                            | bus                                                                                                                                 |
| game-engine         | Composes the game parts below as one unit: `GameEngine` registers the simulation, input actions, effects, gameplay, areas, screens, the state stack, and the inspector in dependency order, each on its own endpoint (ADR-059)                                                                                          | the parts below                                                                                                                     |
| game-core           | ECS/collision/tilemap/sprite-animation simulation via `game-core/*`, publishing `gfx/*`, backed by `hecs`/`glam`/`tiled` (ADR-019) and an internal backend-agnostic `PhysicsBackend` trait with `rapier2d` and retro/arcade implementations (ADR-021, ADR-022)                                                          | bus; `bus` service (to publish `gfx/*`, since it's injected via the generic `.module(...)` path, not renderer/ui's hardcoded sugar) |
| actions             | Input actions over `actions/*`: a binding table from keys, gamepad buttons, and stick directions to buttons and two-way vectors, with hold and tap rules, a map per local player, and run-time capture (ADR-060, ADR-064)                                                                                               | bus; `bus` service                                                                                                                  |
| effects             | Fades, particle bursts, and effects registered by name over `effects/*`, drawn as `gfx/*` rectangles above the scene (ADR-060, ADR-061)                                                                                                                                                                                 | bus; `bus` service                                                                                                                  |
| game-ui             | Game screens over `game-ui/*`: JSON documents laid out with taffy, text with fontdue, a screen stack with input routing, registered widgets, text inputs, scrolling, string tables, and transitions, drawn through a shared `draw-target` (ADR-056, ADR-064)                                                            | bus; `bus` and `draw-target` services                                                                                               |
| gameplay            | Behaviours registered by name over `gameplay/*` — health, combat, movement, state machines, tweens, timers, and a character controller — attached to game-core entities by their components, run in ordered frame phases, with scripted behaviours and generic game events (ADR-057, ADR-061 to ADR-063)                | bus; `bus` and `registry` services                                                                                                  |
| area                | Areas as data over `area/*`: reads an area folder, composes its prefabs, spawns its map and entities through game-core and gameplay, plays its sounds, reports triggers and pickups, saves flags and save slots through persistence, runs its optional Lua script, and serves the area list (ADR-058, ADR-062, ADR-064) | bus; `bus` and `registry` services; optional Lua host control                                                                       |
| states              | The game's state stack over `states/*`: pushes, pops, replaces, and resets states and pauses the world, effects, and sound as they ask (ADR-064)                                                                                                                                                                        | bus; `bus` service                                                                                                                  |
| inspector           | What an entity of a running game carries and what drives it, answered over direct sends and drawn as an overlay (ADR-064)                                                                                                                                                                                               | bus; `bus` and `registry` services                                                                                                  |
| web                 | wry panels, bus ↔ page JSON bridge                                                                                                                                                                                                                                                                                      | bus; `window-surface` service                                                                                                       |
| os                  | Desktop capabilities the sandbox denies a guest — clipboard, browser, native file dialogs, HTTPS fetch — over `os/request`/`os/result`, each request off the frame thread behind an `OsBackend` seam                                                                                                                    | bus                                                                                                                                 |
| instance            | Claims the application's `app_uid` before the kernel starts, or hands the launch to the instance that holds it; publishes each later launch as `instance/launched` and raises the window (ADR-035)                                                                                                                      | bus; `window-control` service                                                                                                       |
| window-manager      | The desktop's windows, monitors, global hotkeys, overlays, and popup menus on `window-manager/*`, one backend per desktop, each reporting which capabilities it allows (ADR-053)                                                                                                                                        | bus; `registry` service                                                                                                             |
| ai (bridge)         | Bridge module (`modules/bridge_ai`) putting `bones-engine-lib-ai` on `ai/request` and `ai/result`, run in order on one worker thread; native code fixes the plugins and the workspace (ADR-069, ADR-071)                                                                                                                | bus; `bones-engine-lib-ai`                                                                                                          |
| tray                | The application's tray icon on SDL's tray API: shows the menu set over `tray/menu` and publishes the picked entry on `tray/selected`; nothing where the desktop has no tray (ADR-052)                                                                                                                                   | bus                                                                                                                                 |
| deployment (bridge) | Bridge module (`modules/bridge_deployment`) putting `bones-engine-lib-deployment` on `deployment/request` and `deployment/result` for one composition-fixed identity (ADR-068, ADR-071). Download support is optional (`deployment-download`).                                                                          | bus; `registry` service; `bones-engine-lib-deployment`                                                                              |
| devtools            | An opt-in, loopback-only HTTP channel for end-to-end tests and agents driving the real application: injects page messages and any other message, records bus traffic, reports extension states and the log, and issues runtime extension commands                                                                       | bus                                                                                                                                 |

## Capabilities a module also offers directly

Two modules carry a capability that an application also calls outside the kernel, so `bones-engine` exports it beside the module:

- **instance** — `claim` runs in `main` before the kernel exists, because a second instance that has opened a window has already failed.
- **deployment** — `Installation` runs an application's `--install` step, which starts no kernel. It belongs to `bones-engine-lib-deployment`, and `bones_engine::deployment` re-exports it.

`claim` stays in its module, because every caller is a bones application that links the kernel anyway. Installation is a library of its own, because the launcher shares its version folders and must not link the engine (ADR-068).

## Kernel libraries

Plain libraries in `bones-engine`'s `src/support/`, reached through its `launch`, `watch`, and `consent` features, with no bus module:

| Library | Responsibility                                                                                                                                                                                  |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| launch  | Resolve a program on `PATH`, start it detached, open a terminal at a folder                                                                                                                     |
| watch   | Watch folders and report debounced changes on its own thread                                                                                                                                    |
| consent | Turn the capabilities a guest manifest requests into the deny-list the user's answer allows, build the approval prompt, and merge stored values over the settings a manifest declares (ADR-050) |

They have no module on purpose: their consumers are an application's native code, and a guest-facing "start any program" action would widen the trust boundary ADR-034 draws with no caller asking for it.

## Optional and portable libraries

Optional libraries (`bones-engine-lib-*`) live in their own crates outside `bones-engine` and never depend on it ([ADR-085](adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). Each is wired into `bones-engine` only through a **bridge module** (`modules/bridge_<name>`, exposed publicly as feature and module `<name>`) that translates bus messages, offloads work off the frame thread, and enforces the guest trust boundary without adding domain logic ([ADR-071](adr/ADR-071-portable-libraries-and-bridge-modules.md)).

A **portable library** goes one step further: it reaches the system only through a `Host` interface, compiles natively and to `wasm32-wasip2`, and ships a WIT-backed TypeScript/WASM npm package (`@bones-engine/lib-<name>`) with types generated via `jco`. `bones-engine-lib-ai` (`@bones-engine/lib-ai`) is the first portable library; `bones-engine-lib-deployment` is native-only.

## Distributions

The engine distributes libraries, developer tools, and a guest contract. Each product builds its own executable and launcher ([ADR-086](adr/ADR-086-applications-own-their-executables-and-their-deployment.md)).

| Artifact        | Content                                                                                               | Audience                                 |
| --------------- | ----------------------------------------------------------------------------------------------------- | ---------------------------------------- |
| Application     | Product-owned executable composing `bones-engine` modules.                                            | Product users.                           |
| Launcher        | Product-owned stable entry point, built from generated source.                                        | Installed product users.                 |
| Kernel          | `bones-engine`, the public Rust composition and module API.                                           | Application authors.                     |
| Deployment      | `bones-engine-lib-deployment`, the launcher runtime, and installing and updating an application.      | Application authors, and other programs. |
| Build mechanics | `bones-engine`'s `build` feature, Cargo artifact discovery for native pairs and WASM guests.          | Developer tools.                         |
| Guest API       | `bones-engine-messages`: typed messages, the WIT and wire format, and optional Rust `guest` bindings. | WASM guest authors.                      |
| Developer tools | `bones-develop`, product creation, build, dev loop, checks, and MCP tools.                            | Product developers and agents.           |
| Test harness    | `bones-engine`'s `test` feature, a built WASM guest on a headless kernel.                             | Guest authors.                           |

### How each one is obtained

Every crate has immutable Git tags of its version line; the engine's and the ABI's are the two an application meets ([ADR-085](adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). The engine tag pins the Rust API and application tooling. The ABI tag pins the guest contract. The published crates are also made for crates.io: each reads nothing outside its folder, and the root `Cargo.toml` gives every dependency between them a version. `xtask` and the examples are `publish = false`.

```toml
[dependencies]
bones-engine = { git = "https://github.com/an-dr/bones", tag = "v7.0.0-pre.1" }
```

```toml
# In a Rust WASM guest, on the separate ABI line.
bones-engine-messages = { git = "https://github.com/an-dr/bones", tag = "abi-v3.1.0-pre.2", features = ["guest"] }
```

`bones-develop new` writes the matching app and launcher dependencies, adding guest and check dependencies for a WASM starter. Its `build` command puts the product artifacts in `dist/`. `cargo xtask dist` bundles developer tools, WIT, and product agent guidance; it does not produce a stock application binary.

## Dependency rules

```mermaid
graph TD
  Product["product app"] --> Kernel["bones-engine"]
  Launcher["product launcher"] --> Deployment["bones-engine-lib-deployment"]
  Kernel --> Deployment
  Develop["bones-develop"] -->|build feature| Kernel
  Guest["WASM guest"] --> Messages["bones-engine-messages"]
  Kernel --> Messages
```

- Native modules depend on kernel infrastructure and services, not on another module ([ADR-031](adr/ADR-031-native-modules-reach-each-other-only-through-services.md)). The kernel composes them; an application selects which ones to enable.
- The bus and guest contract know nothing about presentation. The WASM and Lua hosts are optional kernel features, and a headless build needs neither.
- Inside `bones-engine`, a module names itself and the infrastructure, a support library and `build` name only themselves, and `kernel` alone joins them. `cargo xtask lint` reads the source and refuses anything else.
- `bones-develop` uses only `bones-engine`'s `build` feature: it starts no kernel.
- The `bones-engine-lib-*` crates never depend on `bones-engine`, and inside `bones-engine` only a matching `modules/bridge_<name>` module may import `bones-engine-lib-<name>`; `cargo xtask lint` checks both ([ADR-071](adr/ADR-071-portable-libraries-and-bridge-modules.md)). The launcher depends on `bones-engine-lib-deployment` and never on the kernel.
- `bones-engine-lib-ai` links no kernel crate and reaches the OS only through its `Host` interface, so both native programs and WASM/TypeScript hosts (`@bones-engine/lib-ai`) can use it ([ADR-087](adr/ADR-087-ai-setup-is-an-optional-library.md), [ADR-071](adr/ADR-071-portable-libraries-and-bridge-modules.md)).
- A WASM guest depends on the ABI only, through WIT and `bones-engine-messages::guest` in Rust. It never links a native host crate.
- The extension host (`examples/embedding/extension-host`) is the example composition the extension examples run on. No product or release depends on it.

## Source layout

```text
bones/
├── apps/
│   └── bones-engine-develop/  the one shipped binary: product creation, build, dev loop, and MCP tools
├── crates/
│   ├── bones-engine/          public composition API, infrastructure, and optional modules
│   ├── bones-engine-messages/        the contract: typed messages, WIT package and wire format in wit/, Rust guest bindings
│   ├── bones-engine-lib-ai/          AI support: skills, servers, and instructions in each tool or folder
│   └── bones-engine-lib-deployment/  the launcher and version folders, and installing and updating an application
└── examples/                  runnable products and guests; embedding/extension-host runs the extension examples
```

The module boundaries are described above. Exact crate features and paths are implementation details unless they define a public dependency or build contract.
