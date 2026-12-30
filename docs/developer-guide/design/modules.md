# Native modules design

This page describes the contract of a native module: what it may do, when it is called, and which services modules share. The modules that ship are listed in [structure](../architecture/structure.md#modules).

Decisions: [ADR-078](../architecture/adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md), [ADR-017](../architecture/adr/ADR-017-native-module-trait-and-typed-service-registry.md), [ADR-031](../architecture/adr/ADR-031-native-modules-reach-each-other-only-through-services.md), [ADR-071](../architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md).

## Purpose

The module is the building block of the engine. Each adds one native ability to a running application, such as a screen to draw on, a simulation, or access to the desktop, and an application adds, leaves out, or replaces it as a whole. The kernel only runs modules and connects them, so most work on **bones** happens inside one, and a new ability is [a new module](../architecture/structure.md#where-a-new-ability-goes) unless it extends an existing one.

An application extends the engine with the same contract. Its modules have the access the engine's have; the builder calls for the renderer, `ui`, and `web` are shorthand for registering one. How to write one is in the [user guide](../../user-guide/extensions/modules.md); this page holds what somebody changing the contract, or adding a module to the engine, needs beyond that.

Choose a module over a guest by cost and trust:

|                                       | Native module                             | Guest                       |
| ------------------------------------- | ----------------------------------------- | --------------------------- |
| Desktop access, threads, native speed | yes                                       | no                          |
| Sandbox, live reload, any language    | no                                        | yes                         |
| Reached by others through             | the bus and services                      | the bus                     |
| Suits                                 | what is called often: simulation, drawing | content, rules, and plugins |

## Behaviour

A module is a bus endpoint first: it has a name and handles messages like a guest. On top of that the runner calls hooks, each of which does nothing unless the module implements it. They are listed in the order of a module's life:

| Hook               | Called                                                            | Used by, for example                                       |
| ------------------ | ----------------------------------------------------------------- | ---------------------------------------------------------- |
| `init`             | once, while the kernel is built                                   | everyone: subscribe, provide, and look up services         |
| `filter_event`     | for each desktop event, topmost module first, until one claims it | `ui` and `game-ui` keep a click from the game below        |
| `before_tick`      | each frame, before the game phases                                | the guest hosts apply reloads, so the tick runs new code   |
| `handle`           | for each delivered message, `core/tick` included                  | everyone                                                   |
| `respond`          | for a direct send                                                 | `persistence`, `files`, `web`                              |
| `after_tick`       | each frame, after the phases                                      | the WASM host quarantines a guest that failed in this tick |
| `render`           | each frame, after all ticks                                       | the renderer draws the scene, then `ui` draws above it     |
| `present`          | each frame, after every module's `render`                         | the renderer shows the frame                               |
| `wants_text_input` | each frame of a window, last                                      | `ui` and `game-ui` turn typing on for a focused text field |
| `begin_shutdown`   | once, while every module can still receive                        | the guest hosts stop their guests                          |
| `shutdown`         | once, last                                                        | everyone: release what it holds                            |

Registration order is layering. `render` and `present` run in that order, so a module registered later draws on top; `filter_event` runs in reverse, so it is also asked first.

### Bridge modules

A module that puts an optional library on the bus implements a narrower contract. It declares one request topic and one result topic under its own name and gets a publisher for the result topic and access to its own saved state. It cannot draw, filter input, hook the tick, share services, or answer sends, so it cannot grow into anything but a bridge.

### A request through a bridge, step by step

**Starts when** a part publishes `ai/request` or `deployment/request`. The `os` module works the same way with its own work behind it.

```mermaid
sequenceDiagram
    participant Caller
    participant Bridge
    participant Worker
    Caller->>Bridge: request
    Bridge->>Worker: queue
    Note over Worker: the library works
    Worker-->>Caller: result
```

1. The caller chooses an id and publishes the request.
2. The **bridge module** decodes it. What a guest must not choose is not in the message: native code fixed the application's identity, the release address, the plugins, and the workspace.
3. The work runs off the frame thread: one worker in order for `ai`, a thread for each request for `deployment`.
4. The result is published with the caller's id. Everyone subscribed receives it, so a caller compares the id, and for `ai` and `os` also the requester's name.

What happens when a step fails is under [failure cases](#failure-cases).

## Interfaces

The Rust contract is `Module` in `bones_engine::bus`; a bridge implements `BridgeModule`. A service is looked up by its type. This is the complete list, and adding to it is a design change:

| Service          | Provided by | Used by                                       | Carries                                                                 |
| ---------------- | ----------- | --------------------------------------------- | ----------------------------------------------------------------------- |
| `window-surface` | builder     | web borrows it, then the renderer takes it    | The window itself                                                       |
| `window-control` | builder     | single instance, tray                         | Showing and raising the window without owning it                        |
| `bus`            | builder     | any module that publishes                     | Publishing                                                              |
| `registry`       | builder     | any module that sends                         | Direct sends                                                            |
| `logger`         | builder     | any module that logs                          | The log of the application                                              |
| `exit-request`   | builder     | tray, devtools, the WASM host                 | Asking the application to close                                         |
| `window-input`   | builder     | devtools                                      | Giving the window input as from the user                                |
| `display-info`   | builder     | the WASM host                                 | The display's resolutions when the application started                  |
| `frame-control`  | builder     | devtools                                      | Pausing and stepping the simulation                                     |
| `draw-target`    | renderer    | ui, game ui, inspector                        | Textures and meshes above the scene; each user keeps a share of its own |
| `ui`             | ui          | any module that shows widgets                 | Showing a tree and taking its events                                    |
| `components`     | game core   | behaviours, area, inspector, a game's modules | The named components of every entity                                    |
| `queries`        | game core   | behaviours, inspector, a game's modules       | Ray and overlap questions about the world                               |

Taking a service removes it; borrowing leaves it for others. Only the window is taken, because one part must own the surface.

### Add a module

Before you start, check that it [belongs in the engine](../architecture/structure.md#where-a-new-ability-goes). It can begin as a module inside one application: the contract is the same, so moving it here later changes its imports and little else.

To ship a new module with the engine:

1. Document it, before any code: a use case, a design page with its messages, failure cases, and limits, a user page, a row in [structure](../architecture/structure.md#modules), and its feature in the [kernel builder](../../user-guide/reference/kernel-builder.md#kernel-features) reference. List each page in its index, and the user page also in [plugin-topics.json](../../user-guide/index/plugin-topics.json).
2. When others talk to it by message, [add its topics](../contributing/wire-format.md#add-a-topic). When native modules need a direct handle, list its service above.
3. Create `crates/bones-engine/src/modules/<name>/` with the type that implements `Module`, its tests, and a README about working on it. It may name `infra` and itself, nothing else. A service is provided in `init` with `provide_service`.
4. Give it a Cargo feature, and export its public type in `src/lib.rs` under that feature. Add a builder call only when registering it needs more than `.module(...)`.
5. Write the user page's examples in [examples/guide/](../../../examples/guide/README.md), then run `cargo xtask guide` and `cargo xtask plugin-docs`.
6. Compare the pages with what was built, then run `cargo xtask test`, whose lint also refuses a forbidden dependency.

## Failure cases

| What fails                                                    | What happens                                                          |
| ------------------------------------------------------------- | --------------------------------------------------------------------- |
| Two endpoints with one name                                   | `build` returns an error naming it                                    |
| `init` returns an error, such as a service not found          | `build` returns it with the module's name                             |
| A second provider of the same service                         | `build` returns an error                                              |
| A module panics or blocks in a hook                           | The application panics or blocks with it: a module is trusted         |
| The library behind a bridge returns an error                  | The error, with its reason, is the result                             |
| 64 `ai` requests are waiting, or 16 `os` requests are running | A further one is answered with an error that says to wait             |
| A request to a bridge cannot be decoded                       | It has no id to answer; the guest host logs it when it is published   |
| A request is published without its bridge                     | Nobody subscribes to the topic, and the guest host says so in the log |

## Limits

- A module looks up only services of modules registered before it: `ui` needs a renderer in front of it.
- A module cannot be added, reloaded, or removed while the kernel runs. The web module has a detachable form for an application without a window ([presentation design](presentation.md#web-panels)).
- `filter_event` exists only in a build with the `presentation` feature.
