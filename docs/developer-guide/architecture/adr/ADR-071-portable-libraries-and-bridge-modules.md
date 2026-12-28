# ADR-071: Portable libraries and bridge modules

Refines [ADR-067](archived/ADR-067-bones-is-three-main-crates-and-optional-libraries.md); supersedes the `install` feature/topic naming in [ADR-068](archived/ADR-068-deployment-is-a-library.md) and the `bones-ai` command in [ADR-069](archived/ADR-069-ai-setup-is-an-optional-library.md).

## Problem

Some products built on **bones** have a companion program that cannot run the **bones** kernel — such as a VS Code extension running in Node, or a tool on a platform **bones** does not support — yet needs the exact same product-independent logic as the **bones** application beside it. Duplicating the logic in TypeScript creates two implementations that drift apart, and shipping per-platform native CLI binaries (`bones-ai`) leaves platforms without a binary unable to run the feature.

At the same time, optional libraries (`bones-engine-lib-*`) wired into `bones-engine` had no explicit structural rule separating them from self-contained engine modules, and `bones-engine-lib-deployment` was wired under the mismatched feature and module name `install`.

## Decision

### Portable libraries

A **portable library** is an optional `bones-engine-lib-*` Rust crate whose product-independent logic works identically in a **bones** application and in a program that does not run the kernel, linked natively or compiled to WebAssembly (`wasm32-wasip2`).

- **No kernel dependencies.** A portable library never depends on `bones-engine`, a native module, or bus messages.
- **Host interface boundary.** It reaches files, directories, links, processes, the network, the clock, and the environment only through a host interface (`Host` trait) its caller supplies. A native implementation (`NativeHost`) may ship behind the default `native` feature and is left out of the WASM build.
- **Portable paths and optional capabilities.** Because Rust's `std::path::Path` assumes POSIX semantics on `wasm32-wasip2`, path operations follow the host's path style (`Posix` or `Windows`) explicitly. Capabilities that not every host can provide, such as folder links (junctions or symlinks), are optional on the host interface: a host without them reports `Unsupported`, while portable fallbacks such as copying work everywhere.
- **Equal verification.** The library's tests pass natively and against the WASM build with the same behaviour.
- **Thin callers only.** Callers only translate: a bridge module in `bones-engine`, a Rust library caller, or a TypeScript package. `bones-engine-lib-ai` drops its standalone `bones-ai` CLI binary in favour of the Rust library, the `ai` bridge module, and `@bones-engine/lib-ai`.
- **Create one only when a real program without the kernel needs it.** `bones-engine-lib-ai` is the first portable library; `bones-engine-lib-deployment` remains native-only because launching executables and desktop registration are OS-native concerns.

### How TypeScript gets a portable library

- **WIT contract and `jco`.** Each portable library defines a language-neutral WIT package (for example `bones:lib-ai@1.0.0` in `crates/bones-engine-lib-ai/wit/world.wit`) importing its host interface and exporting its API.
- **Compile-time type sync.** An optional `wasm` feature adapts the crate's Rust types to the WIT types with exhaustive matching, so any new variant or field fails to compile until the WIT contract is updated. `@bytecodealliance/jco transpile` generates the JavaScript glue and TypeScript `.d.ts` definitions directly from the compiled `wasm32-wasip2` component.
- **Zero-dependency npm package.** The npm package lives under the crate's `npm/` folder (excluded from the crates.io archive) and is named `@bones-engine/lib-<name>` (starting with `@bones-engine/lib-ai`). It bundles the transpiled WASM component, a default Node host implementation, a minimal built-in WASI shim with zero runtime npm dependencies, and the generated `.d.ts` types.
- **No general Rust-to-TypeScript bridge in v7.** WIT + `jco` is already the language-neutral boundary. Products with asynchronous host requirements, such as Commits' Git bridge, keep their own until a second portable library needs shared tooling.

### Bridge modules

A **bridge module** is a native module inside `bones-engine` whose sole responsibility is bridging an optional `bones-engine-lib-<name>` crate onto the kernel bus.

- **No extra domain logic.** All domain behaviour lives in `bones-engine-lib-<name>`. The bridge module owns only bus message translation, off-thread execution and queueing, and the guest trust boundary (composition-fixed inputs that a guest cannot override).
- **Compile-time `BridgeModule` contract.** Every bridge module implements `bones_engine::bus::BridgeModule` (declaring `CAPABILITY`, `REQUEST_TOPIC`, and `RESULT_TOPIC`, and receiving a restricted `BridgeContext` with only a fixed-topic `BridgePublisher` and capability-scoped `BridgePersistence`, never raw `Bus` or `Registry`) and is adapted to `Module` through `Bridge<B>`. `Bridge<B>` seals away `filter_event`, `before_tick`, `after_tick`, `present`, `begin_shutdown`, and `respond`, enforces that its topics live under `<capability>/*`, and auto-subscribes `REQUEST_TOPIC`. `cargo xtask lint` rejects any `impl Module` or `impl Handler` directly inside `modules/bridge_*`.
- **Explicit internal naming.** Inside `crates/bones-engine/src/modules/`, every bridge module is named `bridge_<name>` (`bridge_ai`, `bridge_deployment`), making the boundary visible in the source tree and enforceable by `cargo xtask lint`.
- **1:1 public capability naming.** Publicly, the `bones-engine` feature, re-exported module path, and core bus topic namespace match `<name>` directly: `bones-engine-lib-ai` → feature `ai`, `bones_engine::ai`, `ai/*`; `bones-engine-lib-deployment` → feature `deployment` (and `deployment-download`), `bones_engine::deployment`, `deployment/*`.

## Rationale

A trial of a real `bones-engine-lib-ai` skill-install operation on `win32-arm64` with `wit-bindgen 0.59` and `jco 1.40` produced a 207 KiB release WASM component (`192 KiB` core module, `280 KiB` transpiled JS, zero runtime npm dependencies), 6.2 ms cold instantiation, 1.7 ms warm call latency, clean generated `.d.ts` files, preserved Windows paths, and working Windows junctions alongside clean `Unsupported` errors when links are disabled.

Naming bridge modules `bridge_<name>` internally while exposing `<name>` publicly gives engine developers an unmistakable structural boundary without leaking packaging details into application `Cargo.toml` features or bus topics. Dropping `bones-ai` removes an unused binary surface that only existed before WASM delivery was available.

## Consequences

- `bones-engine`'s `install` and `install-download` features, `InstallModule`, and `install/*` bus topics become `deployment`, `deployment-download`, `DeploymentModule`, and `deployment/*` (`bones-engine-messages` `4.0.0-pre.1`, a major ABI bump because `install/*` shipped in `abi-v3.0.0`).
- `bones-engine-lib-ai` no longer ships a `bones-ai` executable; callers use the Rust crate, `bones-engine`'s `ai` feature, or `@bones-engine/lib-ai`.
- `xtask/src/boundaries.rs` checks that `bones-engine-lib-*` crates are imported only by their matching `modules/bridge_<name>` module.
- CI builds the `bones-engine-lib-ai` WASM component and runs the `@bones-engine/lib-ai` Node test suite on Windows and Linux.

## Rejected alternatives

- **A manual JSON-over-WASM boundary.** Works, but requires maintaining TypeScript types by hand alongside Rust types, reintroducing drift.
- **A separate `bones-engine-lib-ai-wasm` workspace crate.** Adds another crate under `crates/`, working against ADR-067's four-crate layout when an optional `wasm` feature compiled with `--crate-type cdylib` produces the component cleanly.
- **Prefixing public engine features as `lib-ai` / `lib-deployment`.** Leaks internal crate packaging into application manifests; `bridge_*` belongs inside `bones-engine/src/modules/`, while public features stay capability names.
- **Keeping the `bones-ai` CLI.** Nothing in **bones** calls it, and its sole non-Rust consumer moves to `@bones-engine/lib-ai`.
