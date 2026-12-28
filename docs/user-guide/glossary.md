# Glossary

## Application and kernel

**Application** — a product-owned native executable. It composes `bones-engine` modules and owns its window, identity, configuration, and release source. New projects get editable source in `app/`.

**Launcher** — a small product-owned executable at a stable installed path. It selects a versioned application and forwards arguments. `bones_engine_lib_deployment::launcher` supplies the selection and process start; the app's optional deployment bridge module handles installation and updates.

**Kernel** — the assembled system an application builds with `bones_engine::Kernel`: infrastructure, selected native modules, and the optional extension subsystem. `bones-engine` is the public Rust composition API.

**Kernel infrastructure** — the bus, platform, logging, persistence, and frame loop that exist without naming a native module. The `bones-engine` composition root selects modules on top of it.

**Native module** — host-side, optional application capability implementing `Module` and joining the bus and frame loop. Renderer, UI, audio, game-core, web, deployment, WASM host, and Lua host are examples. A product can inject its own module with `.module(...)`.

**Bridge module** — a native module inside `bones-engine` (`modules/bridge_<name>`) whose sole job is connecting an optional `bones-engine-lib-<name>` library to the bus (translation, worker-thread execution, and the guest trust boundary), with no domain logic of its own ([ADR-071](../developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)).

**Portable library** — an optional `bones-engine-lib-*` Rust library with product-independent logic that works the same in a bones application and in a program that does not run the kernel, such as a VS Code extension. It reaches the system only through a host interface, so it can be linked natively or compiled to WASM and consumed from TypeScript (`@bones-engine/lib-*`) ([ADR-071](../developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)).

**Service** — a typed value one native module publishes in the registry for another to resolve. A module depends on the bus contract instead of the provider's crate ([ADR-031](../developer-guide/architecture/adr/ADR-031-native-modules-reach-each-other-only-through-services.md)).

## Guest boundary

**Extension subsystem** — the optional `wasm` and `lua` modules that load extensions, sandbox them, give each its own bus endpoint, and reload them while the application runs. An application enables either, both, or neither.

**Host** — the application process when it enables the extension subsystem. The WASM host provides the imports an extension may call and invokes its exports; the Lua host provides its bus API.

**Guest** — the code inside an extension, as the host sees it; contracts such as the WIT package and deny-lists use the word.

**Extension** — product behavior loaded at run time by the extension subsystem: a WASM extension is a `.wasm` component, a Lua extension is Luau source in a folder. It reaches native capabilities only through allowed bus messages, never by linking host crates, and can be reloaded while the application runs. A product can use bones without any extension.

**Guest library** — Rust code compiled into a WASM guest. `bones-engine-messages` provides the shared vocabulary and, behind its `guest` feature, WIT bindings and bus helpers. Product-specific UI helpers belong with the product.

**ABI surface** — the WIT package, message wire format, and `bones-engine-messages` guest API pinned by an extension author. It has an independent `abi-v*` line from the native engine API ([ADR-085](../developer-guide/architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)).

[`wit/extension.wit`](../../crates/bones-engine-messages/wit/README.md) defines the WASM host imports and guest exports. The `wasm` module generates host bindings from it; `bones-engine-messages::guest` generates Rust guest bindings.

## Presentation

**Widget tree** — the interface description the `ui` module draws: layout containers and widgets under a Window or Screen root. Guests publish it on `ui/spec`; native modules can use the `ui` service.

**Widget kind** — one entry in the UI module's registry, defining how a widget draws and which events it reports. An application can add its own kinds.

Game menus, HUDs, and similar UI behavior belong to the application or its guest. Bones supplies input, rendering, and widget mechanisms without prescribing a game UI toolkit ([ADR-086](../developer-guide/architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md)).
