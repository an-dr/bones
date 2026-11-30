# Glossary

## Application and kernel

**Application** — a product-owned native executable. It composes `bones-kernel` modules and owns its window, identity, configuration, and release source. New projects get editable source in `app/`.

**Launcher** — a small product-owned executable at a stable installed path. It selects a versioned application and forwards arguments. `bones-launcher` supplies the selection and process start; the app's optional install module handles installation and updates.

**Kernel** — the assembled system an application builds with `bones_kernel::Kernel`: infrastructure, selected native modules, and optional guest hosts. `bones-kernel` is the public Rust composition API.

**Kernel infrastructure** — the bus, platform, logging, persistence, and frame loop that exist without naming a native module. The `bones-kernel` composition root selects modules on top of it.

**Native module** — host-side, optional application capability implementing `Module` and joining the bus and frame loop. Renderer, UI, audio, game-core, web, install, WASM host, and Lua host are examples. A product can inject its own module with `.module(...)`.

**Service** — a typed value one native module publishes in the registry for another to resolve. A module depends on the bus contract instead of the provider's crate ([ADR-031](adr/ADR-031-native-modules-reach-each-other-only-through-services.md)).

## Guest boundary

**Host** — the application process when it enables a guest host. The WASM host provides the imports a guest may call and invokes the guest's exports. The Lua host provides its bus API.

**Guest** — sandboxed product behavior run by an optional host. A WASM extension is a `.wasm` component; a Lua guest is Luau source in a folder. A guest reaches native capabilities through allowed messages, never by linking host crates.

**Extension** — a WASM guest loaded by the kernel's optional `wasm` module. It can publish and receive typed bus messages and be reloaded while the application runs. A product can use bones without any extension.

**Guest library** — Rust code compiled into a WASM guest. `bones-messages` provides the shared vocabulary and, behind its `guest` feature, WIT bindings and bus helpers. Product-specific UI helpers belong with the product.

**ABI surface** — the WIT package, message wire format, and `bones-messages` guest API pinned by an extension author. It has an independent `abi-v*` line from the native engine API ([ADR-029](adr/ADR-029-the-two-version-lines-are-the-two-public-surfaces.md)).

[`wit/extension.wit`](../wit/README.md) defines the WASM host imports and guest exports. `bones-module-wasm` generates host bindings from it; `bones-messages::guest` generates Rust guest bindings.

## Presentation

**Widget tree** — the interface description the `ui` module draws: layout containers and widgets under a Window or Screen root. Guests publish it on `ui/spec`; native modules can use the `ui` service.

**Widget kind** — one entry in the UI module's registry, defining how a widget draws and which events it reports. An application can add its own kinds.

Game menus, HUDs, and similar UI behavior belong to the application or its guest. Bones supplies input, rendering, and widget mechanisms without prescribing a game UI toolkit ([ADR-055](adr/ADR-055-applications-own-executables-and-select-guest-hosts.md)).
