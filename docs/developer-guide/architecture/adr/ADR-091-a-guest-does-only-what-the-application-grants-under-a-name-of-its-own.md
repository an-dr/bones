# ADR-091: A guest does only what the application grants, under a name of its own

Supersedes [ADR-081](archived/ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md) and [ADR-051](archived/ADR-051-lua-guests-share-the-extension-contract.md).

## Problem

An application loads extensions that other people wrote, as compiled WASM components and as Lua scripts a user edits in place. The sandbox limits what a guest reaches in the operating system, but not what it says on a bus where topics open dialogs and read granted folders. A list of what is denied leaves every module added later open. A name that a guest chooses freely is a way around any list: `persistence.wasm` answers in the place of the engine.

## Decision

- **Each guest host is a native module behind its own feature,** off by default: `wasm` for components ([ADR-001](ADR-001-wasm-component-model.md)) and `lua` for scripts. It owns loading, dispatch, budgets, quarantine, reload, activation, and lifecycle events of its guests, and its runtime is its own dependency.
- **Lua guests share the contract of WASM extensions:** one endpoint for each guest, the same operations on the bus, the same limits, the same permissions, and the same message codec, checked against the conformance vectors. A Lua guest is a folder with an `init.lua`. The language is Luau, embedded through `mlua`, with one state for each guest.
- **The bus stays universal.** A host registers one endpoint for each guest. No module is wired for guests, and a guest reaches every module, an application's own included.
- **The kernel names no host.** It calls hooks any module has: before the tick, after it, and at the start of shutdown.
- **The ABI belongs to the bus, not to a host.** The wire format describes every message, native or guest.
- **A guest may do only what the application grants.** Publishing, subscribing, sending, and asking the application to close are granted separately, by exact name or prefix, and named sets such as `ui` hold what one module needs. An application can grant everything to a guest it wrote.
- **Without a grant a guest runs, logs, hears the tick, and uses the topics under its own name.** It hears what the engine addresses to it on `ui/<name>/*` and `os/<name>/*`, and cannot publish there.
- **A guest is loaded only under a name of its own:** plain lower-case characters, no name of the engine, also of a part the application leaves out, no name of a Windows device, and no name in use. Two names that differ only in case count as one.
- **A permission that was taken away ends with the running instance.** When a guest cannot reload with changed permissions, it is quarantined instead of kept.
- **What was not granted does not happen.** The publish is dropped, the subscription ignored, also when its pattern is wider than the grant, and the send fails as if the endpoint did not exist. The log names the missing grant once for each guest and call.
- **Only the composition root declares limits.** A guest may request capabilities for a user to grant ([ADR-089](ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md)), but never sets its own limits.
- **Hosts enforce limits at the guest's endpoint.** Nothing else knows of them.

## Rationale

- An application chooses extensions for what they are good at, instead of every application paying for them.
- A module added later is closed to every guest until someone opens it, which a list of what is denied cannot promise.
- A guest that may hear a topic must not be able to forge it, so each verb has its own grant.
- Limits belong where a guest meets the bus. A guard written by the guarded code guards nothing.
- The name is the guest's address, the key of its grants, and the file of its saved state, so whoever takes a name takes all three. Some file systems ignore case.
- One contract for both hosts means one model for authors and for the tools around guests. Luau has no file, process, or network library, so the bus is a guest's only way out.
- Answering a denied send as an unknown endpoint tells the guest nothing and needs no new error in the ABI; the log tells the developer.

## Rejected alternatives

- **A host in the kernel with a switch.** The runtime would still be compiled and linked.
- **A host module on by default.** Every other module is opt-in.
- **A list of what is denied.** It is short, but every new module is open to every guest until the list is extended, and nobody notices that it was not.
- **One list of names for all verbs.** Hearing `core/lifecycle` would allow forging it.
- **Limits in a manifest beside the guest.** Whoever wrote the guest wrote the manifest.
- **A `denied` error.** It breaks every extension to inform the one that should not know.
- **Letting the last one with a name win.** It makes a file name a permission.
- **A Lua contract of its own, or Rust functions bound into Lua.** Both split the model in two, and the second has no boundary to enforce limits at.
- **LuaJIT, piccolo, or Rhai.** LuaJIT reaches files and native code, piccolo is experimental, and Rhai is less familiar to authors.
