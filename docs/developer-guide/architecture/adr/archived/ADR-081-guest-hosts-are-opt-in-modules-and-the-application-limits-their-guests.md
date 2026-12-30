# ADR-081: Guest hosts are opt-in modules, and the application limits their guests

Superseded by [ADR-091](../ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md).

Supersedes [ADR-040](ADR-040-the-wasm-extension-host-is-an-opt-in-module.md) and [ADR-042](ADR-042-extension-permissions-are-deny-lists-the-composition-root-declares.md); replaces what [ADR-020](ADR-020-persistence-is-kernel-tier-host-lifecycle-and-persistence-merge-into-wasm-extensions.md) and [ADR-030](ADR-030-package-structure-follows-consumer-use-cases.md) say of extension hosting.

## Problem

Sandboxed, reloadable extensions suit product logic and plugins, and an application without them should not carry a WASM runtime. The sandbox limits what a guest reaches in the operating system, but not what it says on a bus where topics open dialogs and read granted folders. That is too much for a plugin nobody reviewed.

## Decision

- **Each guest host is a native module behind its own feature,** off by default: `wasm` for components ([ADR-001](../ADR-001-wasm-component-model.md)) and `lua` for scripts ([ADR-051](ADR-051-lua-guests-share-the-extension-contract.md)). It owns loading, dispatch, budgets, quarantine, reload, activation, and lifecycle events of its guests, and its runtime is its own dependency.
- **The bus stays universal.** A host registers one endpoint for each guest. No module is wired for guests, and a guest reaches every module, an application's own included.
- **The kernel names no host.** It calls hooks any module has: before the tick, after it, and at the start of shutdown.
- **The ABI belongs to the bus, not to a host.** The wire format describes every message, native or guest.
- **An application may deny a guest topics and endpoints,** by exact name or prefix. A denied publish is dropped, a denied subscription ignored, also when its pattern could match a denied topic, and a denied send fails as if the endpoint did not exist. Each refusal is logged once per guest and target.
- **Only the composition root declares limits.** A guest may request capabilities for a user to grant ([ADR-050](ADR-050-guests-request-capabilities-and-the-user-grants-them.md)), but never sets its own limits.
- **Hosts enforce limits at the guest's endpoint.** Nothing else knows of them, and a guest without a list is unrestricted.

## Rationale

- An application chooses extensions for what they are good at, instead of every application paying for them.
- Limits belong where a guest meets the bus. A guard written by the guarded code guards nothing.
- Answering a denied send as an unknown endpoint tells the guest nothing and needs no new error in the ABI; the log tells the developer.

## Rejected alternatives

- **A host in the kernel with a switch.** The runtime would still be compiled and linked.
- **A host module on by default.** Every other module is opt-in.
- **Allow-lists.** Every ordinary topic would be listed for each plugin, and nobody would keep those lists correct.
- **Limits in a manifest beside the guest.** Whoever wrote the guest wrote the manifest.
- **A `denied` error.** It breaks every extension to inform the one that should not know.
