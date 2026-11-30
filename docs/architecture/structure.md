# Static structure

Component inventory, dependency rules, and source layout. Code-agnostic: components are logical units — how they map to crates/modules may change without touching this document.

Since [ADR-011](../adr/ADR-011-native-core-modules.md) the core has two tiers: a fixed **kernel infrastructure** and optional, consumer-injectable **native modules** (detailed in [design/modules.md](../design/modules.md)).

Component names below are logical. The crates implementing them all carry a `bones-` prefix and are private behind `bones-kernel`, the single public library surface ([ADR-030](../adr/ADR-030-package-structure-follows-consumer-use-cases.md)).

## Kernel infrastructure components

| Component   | Responsibility                                                                                                                                                                             | Depends on                                                                                                                                              |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| bus         | Topics, direct request/reply, delivery semantics, the `Module` contract and typed service registry (ADR-017), queue budgets and drop counters                                              | logging                                                                                                                                                 |
| persistence | Save/load of any endpoint's own state, and reads inside an optionally granted directory (`files`); unconditional, so native modules and extensions alike can rely on it (ADR-020, ADR-040) | bus, logging                                                                                                                                            |
| platform    | SDL window, input sources, timing, event pump; headless mode; provides `window-surface` and `window-control`                                                                               | logging                                                                                                                                                 |
| runner      | Frame-phase loop skeleton — module-agnostic, so it sits in the kernel infrastructure (ADR-031); calls the module frame and shutdown hooks without naming any module (ADR-040)              | bus, logging                                                                                                                                            |
| kernel      | The public surface plus the composition root: the builder API (`.module(...)` injection, and the `.renderer()`/`.ui()` sugar over it), and the one crate an embedder depends on            | runner, bus, logging, messages; optional wasm/lua/renderer/ui/audio/game-core/web/os/instance/tray/window-manager/install/devtools/launch/watch/consent |
| logging     | Structured sink and per-extension tagging                                                                                                                                                  | —                                                                                                                                                       |

## Native modules (first-party)

All feature-flagged and individually optional; embedders may add their own.

| Module         | Responsibility                                                                                                                                                                                                                                                 | Uses (kernel infrastructure + services)                                                                                             |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| wasm           | The extension host (ADR-040): loads `.wasm` components against the WIT contract, gives each its own bus endpoint, and owns the watchdog, quarantine, hot reload, runtime activation, and `core/lifecycle` events (ADR-007, ADR-020)                            | bus; `registry` service; contract (`wit/`)                                                                                          |
| lua            | The Lua guest host (ADR-051): guests as folders of Luau source, each on its own bus endpoint, with the wasm host's lifecycle, watchdog, quarantine, hot reload, and deny-lists                                                                                 | bus                                                                                                                                 |
| renderer       | Executes gfx batches, presents; provides `draw-target`                                                                                                                                                                                                         | bus; `window-surface` service                                                                                                       |
| ui             | egui integration: widget specs → draw data, events back                                                                                                                                                                                                        | bus; `draw-target` service                                                                                                          |
| audio          | Plays sound effects and music via `audio/*`, backed by `kira`                                                                                                                                                                                                  | bus                                                                                                                                 |
| game-core      | ECS/collision/tilemap/sprite-animation simulation via `game-core/*`, publishing `gfx/*`, backed by `hecs`/`glam`/`tiled` (ADR-019) and an internal backend-agnostic `PhysicsBackend` trait with `rapier2d` and retro/arcade implementations (ADR-021, ADR-022) | bus; `bus` service (to publish `gfx/*`, since it's injected via the generic `.module(...)` path, not renderer/ui's hardcoded sugar) |
| web            | wry panels, bus ↔ page JSON bridge                                                                                                                                                                                                                             | bus; `window-surface` service                                                                                                       |
| os             | Desktop capabilities the sandbox denies a guest — clipboard, browser, native file dialogs, HTTPS fetch — over `os/request`/`os/result`, each request off the frame thread behind an `OsBackend` seam                                                           | bus                                                                                                                                 |
| instance       | Claims the application's `app_uid` before the kernel starts, or hands the launch to the instance that holds it; publishes each later launch as `instance/launched` and raises the window (ADR-035)                                                             | bus; `window-control` service                                                                                                       |
| window-manager | The desktop's windows, monitors, global hotkeys, overlays, and popup menus on `window-manager/*`, one backend per desktop, each reporting which capabilities it allows (ADR-053)                                                                               | bus; `registry` service                                                                                                             |
| tray           | The application's tray icon on SDL's tray API: shows the menu set over `tray/menu` and publishes the picked entry on `tray/selected`; nothing where the desktop has no tray (ADR-052)                                                                          | bus                                                                                                                                 |
| install        | Places and updates an application, rolls back, registers it with the desktop, and manages autostart for one composition-fixed identity over `install/*` (ADR-054). Download support is optional.                                                               | bus; `registry` service; versioning                                                                                                 |
| devtools       | An opt-in, loopback-only HTTP channel for end-to-end tests and agents driving the real application: injects page messages and any other message, records bus traffic, reports extension states and the log, and issues runtime extension commands              | bus                                                                                                                                 |

## Capabilities a module also offers directly

Two modules carry a capability that an application also calls outside the kernel, so their crates export plain functions beside the module:

- **instance** — `claim` runs in `main` before the kernel exists, because a second instance that has opened a window has already failed.
- **install** — registration and autostart functions run from an application's `--install` step, which starts no kernel.

Both stay in the module's crate: every caller is a bones application that links the kernel anyway, so a separate crate would add a second name for one capability and nothing else.

## Kernel libraries

Plain libraries under the kernel, reached through its `launch`, `watch`, and `consent` features, with no bus module:

| Library                          | Responsibility                                                                                                                                                                                  |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| launch (`bones-kernel-launch`)   | Resolve a program on `PATH`, start it detached, open a terminal at a folder                                                                                                                     |
| watch (`bones-kernel-watch`)     | Watch folders and report debounced changes on its own thread                                                                                                                                    |
| consent (`bones-kernel-consent`) | Turn the capabilities a guest manifest requests into the deny-list the user's answer allows, build the approval prompt, and merge stored values over the settings a manifest declares (ADR-050) |

They have no module on purpose: their consumers are an application's native code, and a guest-facing "start any program" action would widen the trust boundary ADR-034 draws with no caller asking for it.

## Distributions

Both are first-class products; the app is the common case.

| Artifact        | Content                                                                                                                                                                  | Audience                                                       |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| app             | `bones`: the engine executable, default modules via the public builder, shipped with the ABI it implements                                                               | Most projects — write WASM extensions only                     |
| library         | `bones-kernel`: the curated builder and module API                                                                                                                       | Embedders needing native modules (subrepo / git dep)           |
| Rust SDK        | `bones-wasm-sdk`: the WIT, its generated bindings, and the message vocabulary                                                                                            | Extension authors writing Rust                                 |
| launcher        | `bones-launcher`: selects and starts an installed application                                                                                                            | Applications shipping version folders                          |
| versioning      | `bones-versioning`: pure version and folder-name semantics                                                                                                               | Launcher and install module                                    |
| developer tools | `bones-develop`: new projects, doctor, build, the hot-reload dev loop, and an MCP server over the devtools channel (ADR-043); built beside `bones` by `cargo xtask dist` | Product developers and their AI agents                         |
| test harness    | `bones-test`: one built extension on a headless kernel, driven frame by frame and recorded                                                                               | Products testing their extensions, and the agents writing them |
| ABI             | `bones:extension` and the message wire format                                                                                                                            | Extension authors in any other language                        |

### How each one is obtained

**1.0 is a git-tag distribution, not a registry one.** Every package in this repository carries `publish = false`, and each manifest states why it cannot produce a self-contained archive: `bindgen!` and `generate!` read `wit/` from outside their own package roots, `pubsub-bus` is a submodule rather than a registry dependency, and the internal crates depend on each other by path with no versions. Adding versions alone would not fix it — the archives would still be missing the WIT they generate from. Publishing to crates.io stays open as a later 1.x decision; what it is not is a 1.0 promise made by omission.

A consumer therefore pins a tag:

```toml
[dependencies]
bones-kernel = { git = "https://github.com/an-dr/bones", tag = "v2.0.0" }
```

```toml
# An extension author writing Rust, on the ABI line rather than the engine line.
bones-wasm-sdk = { git = "https://github.com/an-dr/bones", tag = "abi-v1.0.0" }
```

Both need `--recurse-submodules` on clone, since `vendor/pubsub-bus` is one.

What the tag promises:

- **The two version lines mean what ADR-029 says.** An engine tag moves when the Rust API changes; an ABI tag moves only when the guest contract does. They start equal at 1.0.0 (ADR-029) and are expected to diverge.
- **A tag is immutable.** Fixes arrive as a new tag, never by moving an old one, because a git dependency has no checksum a consumer can verify against.
- **`bones-kernel` is the supported library surface.** Reaching past it into `bones-kernel-infra` or a `bones-module-*` crate is possible in a git dependency in a way it would not be on a registry, and is not covered by the version line.
- **Support covers the platforms CI tests.** The root [README](../../README.md#platform-support) lists them and which build each gets.

## Dependency rules

```mermaid
graph TD
    App["bones (engine executable)"] --> Facade["bones-kernel (public surface)"]
    Facade --> Runner["runner (builder)"]
    Runner --> Bus["bus"]
    Runner --> Persistence["persistence"]
    Runner --> Platform["platform"]
    Persistence --> Bus
    subgraph Modules["native modules (optional, consumer-injectable)"]
        Wasm["wasm (extension host)"]
        Lua["lua (Lua guest host)"]
        Renderer["renderer"]
        UI["ui"]
        Audio["audio"]
        GameCore["game-core"]
        Web["web"]
        OS["os"]
        Instance["instance"]
        Tray["tray"]
        WindowManager["window-manager"]
        Desktop["desktop"]
        Upgrader["upgrade"]
        Devtools["devtools"]
    end
    subgraph Libraries["kernel libraries (no bus)"]
        Launch["launch"]
        Watch["watch"]
        Consent["consent"]
    end
    Versioning["versioning (pure)"]
    Launcher["bones-launcher"] --> Versioning
    TestHarness["bones-test"] --> Facade
    Cli["bones-develop"] --> Messages["bones-messages"]
    Cli --> Build["bones-build"]
    TestHarness --> Build
    Facade --> Launch
    Facade --> Watch
    Facade --> Consent
    Consent --> Messages
    Wasm --> Bus
    Lua --> Bus
    Wasm --> Contract["contract (WIT)"]
    Renderer --> Bus
    UI --> Bus
    Audio --> Bus
    GameCore --> Bus
    Web --> Bus
    OS --> Bus
    Instance --> Bus
    Tray --> Bus
    WindowManager --> Bus
    Desktop --> Bus
    Upgrader --> Bus
    Devtools --> Bus
    Upgrader --> Versioning
    Instance -. "window-control" .-> Platform
    Renderer -. "window-surface" .-> Platform
    UI -. "draw-target" .-> Renderer
    GameCore -. "bus service" .-> Bus
    Web -. "window-surface" .-> Platform
```

- Solid arrows are crate dependencies; dashed arrows are **services** (typed values in the registry `bus::Module` defines, listed in design/ modules.md) — the consumer depends on `bus`, not on the provider's crate.
- Anything not drawn is a design violation (e.g. bus depending on host, platform depending on renderer, module depending on another module's crate). There are no exceptions: since [ADR-031](../adr/ADR-031-native-modules-reach-each-other-only-through-services.md) no native module names another's crate, and `renderer`/`ui` reach the composition through the same `.module(...)` path an embedder uses.
- **bus and contract know nothing about presentation** — messaging must stay usable in a headless build. Only the `wasm` module depends on the contract, so a kernel without it carries no WASM runtime (ADR-040).
- **logging is a universal leaf**: anyone may depend on it (edges omitted above for readability); it depends on nothing.
- **Every module in the optional, consumer-composed set is optional**; the kernel infrastructure must build and run with zero of them registered (headless configuration). `persistence` is `Module`-shaped but kernel-infrastructure-tier, not a member of that set — see ADR-020.
- **`bones-build` depends on no bones crate**; `bones-develop`, `bones-test`, and `xtask` depend on it.
- **Kernel libraries depend on no bones crate** other than the `bones-messages` vocabulary, and nothing but the kernel crate depends on them. `bones-launcher` depends only on `bones-versioning`, which contains pure version semantics and depends on no bones crate (ADR-039).
- **Nothing depends on app**, and app has no access embedders lack. This is now a graph constraint rather than a convention: `bones` depends on `bones-kernel` and nothing else among these crates.
- Extensions depend only on the **ABI** — `wit/` and the message vocabulary, reached through `bones-wasm-sdk` in Rust — never on core internals.

## Source layout

```text
bones/
├── crates/
│   ├── bones-kernel/                  # the public surface embedders depend on; holds the composition root — the builder (ADR-030, ADR-031)
│   │   ├── bones-kernel-infra/        #  bus, logging, platform, persistence, runner: always-present and module-agnostic
│   │   ├── bones-module-wasm/         #  the opt-in extension host: wasmtime, the WIT host side, supervision (ADR-040)
│   │   ├── bones-module-lua/          #  the opt-in Lua guest host: Luau, the same contract (ADR-051)
│   │   ├── bones-module-renderer/     #  first-party native modules, each its own crate (ADR-030)
│   │   ├── bones-module-ui/           #
│   │   ├── bones-module-audio/        #
│   │   ├── bones-module-game-core/    #  ECS/physics/tiles/graphics, see docs/code-style.md
│   │   ├── bones-module-web/          #  optional wry presentation module
│   │   ├── bones-module-os/           #  optional desktop capabilities for guests
│   │   ├── bones-module-single-instance/ #  the single-instance claim, and later launches on the bus
│   │   ├── bones-module-window-manager/ # windows, hotkeys, overlays, menus on the bus (ADR-053)
│   │   ├── bones-module-tray/         #  the tray icon on SDL's tray API (ADR-052)
│   │   ├── bones-module-install/      #  installation, updates, and desktop registration
│   │   ├── bones-module-devtools/      #  opt-in loopback devtools channel
│   │   ├── bones-kernel-launch/       #  start programs and terminals; no bus
│   │   ├── bones-kernel-watch/        #  debounced folder watching; no bus
│   │   └── bones-kernel-consent/      #  guest capability consent and manifest settings; no bus
│   ├── bones/                         #  the engine executable (default composition)
│   ├── bones-messages/                #  crate both host and WASM guest code depend on
│   ├── bones-launcher/                #  selects and starts an installed application
│   ├── bones-build/                   #  builds an extension for wasm32-wasip2; shared by xtask, bones-develop, bones-test
│   ├── bones-develop/                     #  developer tools beside the engine (ADR-043)
│   ├── bones-test/                    #  headless harness for testing a built extension
│   ├── bones-versioning/              #  pure version semantics
│   └── bones-wasm-sdk/                #  the Rust extension SDK, incl. the optional game_ui
├── wit/                       # the ABI: the WIT contract (used by the wasm module) and the wire format of every bus message
├── vendor/                    # tracked upstream dependencies (submodules)
│   └── pubsub-bus/            #  the bus's underlying pub/sub primitive
└── examples/                  # runnable examples, incl. embedding-demo (see its README)
```

How crates map to build units (workspace members, features) is an implementation concern and may change freely as long as the component boundaries and dependency rules above hold. Embedding bones in a parent project is covered in [design/modules.md](../design/modules.md).
