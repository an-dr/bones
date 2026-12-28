# ADR-078: A kernel, optional native modules, and one public facade

Supersedes [ADR-011](archived/ADR-011-native-core-modules.md), [ADR-020](archived/ADR-020-persistence-is-kernel-tier-host-lifecycle-and-persistence-merge-into-wasm-extensions.md), [ADR-030](archived/ADR-030-package-structure-follows-consumer-use-cases.md), and [ADR-038](archived/ADR-038-the-assembled-system-is-the-kernel-built-on-kernel-infrastructure.md). What ADR-011, ADR-020, and ADR-030 say of extension hosting and of packages is in [ADR-081](ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md) and [ADR-085](ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md).

## Problem

An application needs native-speed capabilities the engine does not have, and wants to leave out the ones it does not use, without forking. That needs a part that is always there, parts that are not, and a boundary between what an application may name and what may change underneath it.

## Decision

- **Two tiers.** The **kernel infrastructure** is always present: the bus, services, logging, the platform layer, persistence and granted files, and the frame loop. **Native modules** are everything else, and every one is optional.
- **A new ability is a module.** The infrastructure holds only what modules need to exist and to reach each other, and it brings no dependency or hardware that an application may lack. Adding to it needs a decision of its own; adding a module does not.
- **The assembled system is the kernel.** `Kernel` is the builder an application composes and `BuiltKernel` what it runs: the infrastructure, the modules in it, and the guests a host module runs. "Engine" is the product and its version line.
- **An application owns the composition root.** It selects modules with Cargo features and registers them on the builder, its own with `.module(...)`. A disabled feature compiles nothing of the module and none of its dependencies.
- **A module is a bus endpoint like an extension,** in one namespace, and indistinguishable on the bus. It is trusted: no budget, no quarantine, no hot reload. What cannot be a message, such as a window surface, goes through typed services ([ADR-017](ADR-017-native-module-trait-and-typed-service-registry.md), [ADR-031](ADR-031-native-modules-reach-each-other-only-through-services.md)).
- **The infrastructure names no module.** The frame loop and shutdown call hooks any module may implement, and run with none registered.
- **Persistence is infrastructure.** It always runs, because it needs nothing but a writable folder, and native modules use it too. The policy an application may set is read-only mode: saved state loads, and new saves are dropped.
- **Linking is static.** No module is loaded at run time.
- **`bones-engine` is the one public surface.** It re-exports a curated set. Infrastructure and module internals are private, first-party modules have no access an application's own lack, and what an application must be able to write down is public.

## Rationale

- Symmetry on the bus gives a path from a WASM prototype to a native module, and lets any module that speaks a vocabulary replace the one that ships.
- The picture of an operating system fits and readers know it: a trusted core that loads modules and serves sandboxed programs through a narrow interface.
- A module is optional when it brings dependencies or needs hardware that may be missing. Persistence does neither, and a switch for it only made state silently disappear.
- With one place for new abilities, the part that everything depends on stays small and changes rarely, and each ability can be left out, tested, and replaced alone. An ability that starts as a module in one application moves into the engine unchanged, because the contract is the same.
- One facade converts "no privileged access" from a convention into a rule the compiler keeps, and lets internals move without a breaking change.

## Rejected alternatives

- **Dynamic loading.** Rust has no stable ABI, and static composition already gives the choice.
- **Everything as a WASM extension.** The sandbox and copying rule out renderers, webviews, and audio devices.
- **A fixed core with feature flags only.** An application could remove capabilities and never add one.
- **A switch to turn persistence off.** It saves nothing.
- **Re-exporting everything.** Every internal rename would break applications.
