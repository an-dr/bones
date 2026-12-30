# ADR-051: Lua guests share the extension contract

Superseded by [ADR-091](../ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md).

## Problem

A WASM extension is compiled, so it cannot be changed in a text editor and reloaded in place. Products whose users write their own small automations need guests edited as source. A scripting host with a contract of its own would split the extension model in two, and the engine running it must be stoppable when a script runs too long.

## Decision

- **`bones-module-lua` hosts Lua guests with the contract of the WASM host** (ADR-040): one bus endpoint per guest, the four host operations (subscribe, publish, send, log), `core/lifecycle` events, a time budget and quarantine, reload that keeps the old instance when the new one fails, and ADR-042 deny-lists enforced on the guest's endpoint.
- **A guest is a folder** holding `init.lua` and, optionally, `config.lua`; the folder name is the guest's name and endpoint. The composition root can also hand a guest its `config` table.
- **The engine is Luau**, embedded through `mlua`, with one state per guest, a memory limit, and its interrupt callback enforcing the time budget.
- **Lua guests share the core message codec**: `bones.messages.encode` and `bones.messages.decode` turn a core topic's payload into a table of its named fields and back with `bones-messages`, so core messages mean the same to every guest, checked against the conformance vectors.
- **Both hosts share one `Permissions` type** in `bones-kernel-infra`, so a deny-list means the same in each.
- **An optional module behind the `lua` feature**, off by default; composed with `.module(...)`, controlled from the application through `LuaControl`.

## Rationale

The bus makes guests and native modules indistinguishable, so a Lua guest reaches every module without bindings, and the same boundary gives sandboxing, hot reload, and deny-lists. Matching the WASM host means one model for guest authors and for the tools around guests. Luau's standard library has no file, process, or network access, so the `bones` table is a guest's only way out.

## Rejected alternatives

- **Rust functions bound into Lua**: tied to one application's types, with no sandbox boundary.
- **LuaJIT**: faster, but its standard library and FFI reach files, processes, and native code.
- **piccolo**, a Lua in Rust: pure Rust, but experimental.
- **Rhai**: easy to embed, but less familiar to guest authors than Lua.
- **A separate `Permissions` per host**: two definitions of one rule drift apart.
