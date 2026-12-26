# System overview

bones is a small native core that owns the machine — window, tray, input, audio, rendering, and a message bus — composed with native modules and, optionally, WASM extensions in any language. The core presents; modules and extensions describe what to present. Where extensions are used, that boundary is what makes them sandboxed, hot-reloadable, and language-agnostic.

## Three kinds of part

Everything in a running engine is one of three things, and the difference is about trust and lifetime rather than about what a part does.

|                | Kernel infrastructure | Native module     | Extension                       |
| -------------- | --------------------- | ----------------- | ------------------------------- |
| Always present | yes                   | no                | no                              |
| Written in     | Rust, compiled in     | Rust, compiled in | any language, loaded as `.wasm` |
| Trusted        | yes                   | yes               | no                              |
| Hot-reloadable | no                    | no                | yes                             |
| Reaches the OS | yes                   | yes               | never                           |

The **kernel infrastructure** is what cannot be removed: the bus, the platform layer, logging, persistence, and the frame loop. It names no module and runs with none registered — that is what makes a headless build possible ([ADR-011](../adr/ADR-011-native-core-modules.md), [ADR-014](../adr/ADR-014-headless-runner-skeleton.md)).

**Native modules** are optional and composed by whoever builds the binary. A module owns a native resource — a GPU surface, an egui context, a webview, an audio device — or runs a simulation the engine steps each frame. Modules reach each other only through typed services, never by naming each other's crates ([ADR-031](../adr/ADR-031-native-modules-reach-each-other-only-through-services.md)).

**Extensions** are WASM components the engine loads at runtime, through the opt-in `wasm` module that owns the WIT contract's host side ([ADR-040](../adr/ADR-040-the-wasm-extension-host-is-an-opt-in-module.md)). Without that module there are no extensions, and everything else works unchanged. An extension cannot touch the OS, cannot render, and cannot link a native library; it publishes messages and the engine acts. Everything it is allowed to do is in the contract ([ADR-001](../adr/ADR-001-wasm-component-model.md)).

On the bus these three are indistinguishable. A module and an extension both register a name, both receive messages, both may answer a direct request. Whether `game-core` is native or WASM is a build decision no other part can observe — which is why a capability can move between tiers without a protocol change.

```mermaid
graph TD
    subgraph Kernel infrastructure["Kernel infrastructure — always present"]
        Bus["Message bus"]
        Platform["Platform (SDL)<br/>window · tray · input"]
        Runner["Runner — frame loop"]
        Log["Logging"]
    end

    subgraph Modules["Native modules — optional, composed"]
        Renderer["renderer"]
        UI["ui (egui)"]
        Web["web (wry)"]
        Audio["audio"]
        GameEngine["game engine<br/>core · ui · gameplay · area · …"]
        OS["os"]
        App["instance · install<br/>devtools"]
        Host["wasm — extension host (wasmtime)"]
    end

    subgraph Ext["Extensions — WASM, any language"]
        ExtA["extension A"]
        ExtB["extension B"]
    end

    Platform --> Bus
    Bus <--> Host
    Host <--> ExtA
    Host <--> ExtB
    Bus <--> Renderer
    Bus <--> UI
    Bus <--> Web
    Bus <--> Audio
    Bus <--> GameEngine
    Bus <--> OS
    Bus <--> App
    Runner --> Bus
    Renderer --> Platform
```

## The shipped modules

Sixteen modules ship first-party. Eight of them form the **game engine**, one module that registers its parts together in dependency order with `.game_engine(...)`; each part keeps its own bus endpoint ([ADR-059](../adr/ADR-059-the-game-engine-is-one-composed-module.md)). An embedder may replace any module or add their own.

- **renderer** — owns all drawing. Extensions never draw; they publish batches of draw commands and the renderer executes them against the window ([ADR-002](../adr/ADR-002-engine-owned-rendering.md)).
- **ui** — egui embedded in the core. Extensions and native modules describe the same widget tree; the layer draws it in the desktop's look and reports interaction events back ([ADR-005](../adr/ADR-005-egui-ui-layer.md), [ADR-048](../adr/ADR-048-one-widget-tree-for-native-modules-and-extensions.md), [ADR-049](../adr/ADR-049-the-ui-module-follows-the-desktop-look.md)).
- **web** — wry OS webviews for rich or web-technology UI, exchanging JSON with their pages. A presentation may also attach to a live headless engine and release its window when closed ([ADR-006](../adr/ADR-006-wry-web-panels.md), [ADR-028](../adr/ADR-028-detachable-native-modules-and-wry-presentation.md)).
- **audio** — sound effects and music on `audio/*`, with volume buses, sounds placed in the world, ducking, and pause.
- **game-core** — a 2D simulation: entities with named components, collision with layers and world queries, tilemaps, sprite animation, and the cameras. It publishes authoritative transform snapshots the presentation draws ([ADR-019](../adr/ADR-019-2d-game-core-module-native-bought-dependencies.md), [ADR-026](../adr/ADR-026-game-core-publishes-authoritative-entity-transform-snapshots.md), [ADR-061](../adr/ADR-061-game-engine-extension-contracts.md)).
- **actions** — input actions: keys, gamepad buttons, and stick directions bound to named buttons and two-way vectors, per local player, and rebindable at run time ([ADR-060](../adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md), [ADR-064](../adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md)).
- **effects** — fades, particle bursts, and effects a game registers by name on `effects/*`, drawn above the scene and below game screens ([ADR-060](../adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md), [ADR-061](../adr/ADR-061-game-engine-extension-contracts.md)).
- **game-ui** — game screens as data: menus, HUDs, and dialogs shown over `game-ui/*` as JSON documents, laid out with flexbox, stacked, navigated by keyboard, mouse, or gamepad, with text inputs, scrolling, widgets a game registers, string tables, and transitions ([ADR-056](../adr/ADR-056-game-screens-are-a-native-module-driven-by-data.md), [ADR-064](../adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md)).
- **gameplay** — behaviours attached to game-core entities by their components: health, combat, chasing and patrols with pathfinding, state machines, tweens, timers, and a character controller. A game registers its own natively or from Lua, and they meet through named events and ordered frame phases ([ADR-057](../adr/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md), [ADR-061](../adr/ADR-061-game-engine-extension-contracts.md), [ADR-062](../adr/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md), [ADR-063](../adr/ADR-063-characters-are-moved-by-a-built-in-controller.md)).
- **area** — areas written as data: a Tiled map, sprites, sounds, composable prefabs, triggers, pickups, spawners, and placed entities in a folder, loaded and unloaded whole, with saved flags, save slots, and an optional Lua script behind the versioned `area/*` API ([ADR-058](../adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), [ADR-062](../adr/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md), [ADR-064](../adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md)).
- **states** — the game's state stack, which pauses the world, effects, and sound as the states in it ask ([ADR-064](../adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md)).
- **inspector** — what an entity of a running game carries and what drives it, over direct sends and an on-screen overlay ([ADR-064](../adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md)).
- **os** — the desktop capabilities the sandbox denies a guest: clipboard, browser, native file dialogs, HTTPS fetch. Each request runs off the frame thread, so a dialog waiting on a user cannot stall the engine.
- **instance** — for an application that keeps one window per user: each later launch arrives as `instance/launched` and the window comes to the front ([ADR-035](../adr/ADR-035-single-instance-is-a-per-user-local-socket-claimed-before-the-engine.md)).
- **install** — installs and updates the application, registers it with the desktop, manages autostart, and supports rollback for one application identity ([ADR-068](../adr/ADR-068-deployment-is-a-library.md)).
- **devtools** — an opt-in, loopback-only channel that drives the real application from a test or an agent: post a page message, read back the bus.

Two modules also offer capabilities for code before or without a running kernel: the single-instance claim in `main`, and installation or registration commands. Kernel libraries provide program launching, folder watching, and consent without a bus module. The launcher selects and starts an installed version without linking the kernel ([structure.md](structure.md#kernel-libraries)).

Two levels of optional apply, and they are independent. A module is **compiled in** by a Cargo feature, then **registered** by the product application's composition root. WASM, Lua, web, OS, game-ui, input actions, effects, gameplay, area, states, inspector, instance, install, and devtools are feature gated. A module compiled in but never registered costs nothing at runtime.

Implementation detail for each module lives in its README; the module system itself is in [design/modules.md](../design/modules.md).

## Three ways to present

[ADR-002](../adr/ADR-002-engine-owned-rendering.md)'s principle — the engine presents, extensions send commands — is offered at three levels. They coexist in one window, and an extension picks per need rather than once: a game on `gfx/*` may put its settings dialog on `ui/*`.

| Level   | Backend      | Suits                                            |
| ------- | ------------ | ------------------------------------------------ |
| `gfx/*` | SDL renderer | games, custom drawing                            |
| `ui/*`  | egui widgets | application screens, tools, inspectors, settings |
| `web/*` | wry webview  | rich or web-technology UI                        |

None of them leaks toolkit types across the sandbox boundary. An extension names shapes, widgets, or JSON — never an egui or SDL object. That is what lets the backend behind a level change without touching a single extension. Routing between the levels, and how input finds the right one, is in [design/presentation.md](../design/presentation.md).

## Two public surfaces

bones is consumed two ways, and they version independently because their audiences are different ([ADR-029](../adr/ADR-029-the-two-version-lines-are-the-two-public-surfaces.md)).

| Surface    | Is                                     | Pinned by                            | Moves when                  |
| ---------- | -------------------------------------- | ------------------------------------ | --------------------------- |
| **engine** | the Rust API of `bones-engine`         | an embedder                          | the library surface changes |
| **ABI**    | `bones:extension` plus the wire format | an extension author, in any language | the guest contract changes  |

The split exists because a `.wasm` file outlives the engine build that loaded it and need not be written in Rust. One number cannot promise both audiences: a renderer fix must not invalidate every extension, and a contract break must stay visible even when no Rust API moved.

The ABI is enforced structurally, not by semver range — a guest built against a different version of the contract is refused at instantiation, and so is one whose shape differs without a version change. What that costs and how to avoid paying it is in [wit/README.md](../../../crates/bones-engine-messages/wit/README.md); the payload encoding, specified for every language rather than only Rust, is in [wit/docs/wire-format.md](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

## Built for AI-assisted development

Products on bones are written more and more by AI agents working without the engine's source, so the system guarantees what such an agent needs ([ADR-044](../adr/ADR-044-bones-is-built-for-ai-assisted-product-development.md)):

- the message contract is data;
- the running engine is observable from outside the process without pixels;
- an extension's behaviour can be proven headless and repeatably;
- every mistake an extension makes is reported with its cause and fix;
- the rules an agent cannot infer ship with every release and project;
- untrusted code can be bounded by the composition root.

These hold across components. The wire format as data, the devtools channel, the test harness, the extension host's diagnostics and permissions, `bones-develop`, and the agent plugins are their parts, and a change to any component keeps them true.

## What an extension gets

The contract is small on purpose. An extension exports lifecycle and message handlers and imports a handful of host calls — publish, send, subscribe, log, and the capabilities a module grants over the bus. It owns no thread and no loop: the engine calls it ([ADR-004](../adr/ADR-004-event-driven-execution.md)).

Because an extension is reached only through the bus, **hot reload is a lifecycle transition rather than a mechanism**. The host drops the instance, loads the new binary, and re-registers subscriptions; other parts observe nothing but a pause. The same isolation makes a misbehaving extension survivable — it is faulted and quarantined while everything else continues ([ADR-007](../adr/ADR-007-watchdog-quarantine.md)).

The exact contract is [design/extensions.md](../design/extensions.md) and the WIT package itself.
