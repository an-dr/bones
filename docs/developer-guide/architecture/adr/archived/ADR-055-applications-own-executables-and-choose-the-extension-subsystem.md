# ADR-055: Applications own executables and choose the extension subsystem

Superseded by [ADR-086](../ADR-086-applications-own-their-executables-and-their-deployment.md).

Supersedes the stock-app distribution in [ADR-011](ADR-011-native-core-modules.md), the guest game UI decision in [ADR-025](ADR-025-game-ui-is-a-theme-free-guest-toolkit.md), the package distribution in [ADR-030](ADR-030-package-structure-follows-consumer-use-cases.md), stock-engine installation in [ADR-047](ADR-047-bones-develop-installs-engines-by-tag.md), and the separate `bones-launcher` crate in [ADR-039](ADR-039-versioning-is-pure-the-launcher-launches-and-the-upgrade-module-owns-installation.md), whose boundary otherwise stands.

## Problem

The stock `bones` executable makes extensions the default way to build an application. An application that needs native code, its own identity, or a tailored set of modules instead builds its own executable. Maintaining both paths duplicates development and distribution work. The Rust guest SDK re-exports `bones-messages`, giving one ABI line two public Rust packages.

## Decision

Every bones application owns a native executable that composes the kernel and its modules. The extension subsystem, which loads WASM and Lua extensions, is an optional capability chosen by that application; no extension is required to implement its main behavior. Bones does not distribute a stock application executable.

`bones-execs` provides the application scaffold and build support for the application executable and its branded launcher. The scaffold owns the application identity, module choices, and release configuration. The launcher selects an installed version and forwards arguments, through the runtime in `bones_execs::launcher`, so the generated launcher and the code it runs come from one crate; it links no kernel. The optional install module performs installation, upgrade, and rollback. An application can use the kernel without either installation component.

The guest ABI remains independent of the engine's Rust API. `bones-messages` owns the typed bus vocabulary and, behind an optional `guest` feature, the Rust WASM guest bindings and bus helpers. The separate `bones-wasm-sdk` package ends. Non-Rust WASM guests continue to use WIT and the wire specification directly. Lua guests continue to use the Lua host's bus API and message codec.

Game UI is application behavior by default. Bones keeps rendering and input mechanisms available to native modules and guests, but does not require or prescribe a guest-side game UI toolkit.

## Rationale

One application-owned composition path makes module selection, permissions, branding, and packaging explicit where their consequences belong. A generated starting point removes repetitive executable and launcher setup without hiding those decisions in the engine. Keeping guest bindings optional inside the ABI-line package preserves the separate version promises for embedders and guests and avoids pulling guest code into native builds.

## Rejected alternatives

- Keep the stock executable as an equal product path: it requires the developer tools, examples, and release process to support two forms of application.
- Put guest bindings in `bones-kernel`: a WASM guest cannot depend on the native host, and engine API releases would become coupled to the guest ABI.
- Keep the launcher runtime as its own crate: it exists only for the launcher `bones-execs` generates, and a second crate made a product track two dependency lines and the workspace ship a stock launcher binary.
- Make game UI an engine module: menus and HUD policy vary by application, while rendering and input already provide the mechanisms they need.
