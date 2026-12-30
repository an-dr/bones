# Extend the engine

This page helps you choose how to add an ability or behaviour that **bones** does not have. There are three ways, and all three meet on the same bus, so parts written in different ways work together and one can be moved to another way later.

| Way                         | Written in                                  | Runs                                            | Changed by                                                 |
| --------------------------- | ------------------------------------------- | ----------------------------------------------- | ---------------------------------------------------------- |
| [Native module](modules.md) | Rust, and any library Rust can link         | as part of the application, with all its rights | rebuilding the application                                 |
| [WASM extension](wasm.md)   | Rust, TypeScript, or any language with WASM | in a sandbox                                    | rebuilding the `.wasm` file, while the application runs    |
| [Lua guest](lua.md)         | Luau, a folder of source files              | in a sandbox                                    | editing the source, then a reload the application triggers |

"Extension" in this guide means the last two: code that the application loads while it runs instead of compiling it in.

## Which one to choose

**Start with a native module** for your application's own code. It is how **bones** itself is built: the renderer, sound, the game engine, and the hosts that run extensions are all modules, and yours has the same access as they do.

**Choose an extension** when you need what a module cannot give: code that others write, that you do not trust, or that changes without rebuilding the application.

| You want to                                                | Native module | WASM extension | Lua guest |
| ---------------------------------------------------------- | ------------- | -------------- | --------- |
| use a system call, a device, or a native library           | yes           | no             | no        |
| share typed values and functions with other modules        | yes           | no             | no        |
| draw with a library of your own                            | yes           | no             | no        |
| draw shapes, show widgets, play sound, use the game engine | yes           | yes            | yes       |
| do slow work on a thread                                   | yes           | no             | no        |
| replace it while the application runs                      | no            | yes            | yes       |
| keep a crash or an endless loop away from the application  | no            | yes            | yes       |
| limit which messages it may use                            | no            | yes            | yes       |
| let users add it to an installed application               | no            | yes            | yes       |

An extension is reached only by messages: every call is encoded, queued, and delivered at the next dispatch. That is the price of the sandbox, and the wrong price for a library called in a loop.

**Use both** when an extension needs what its sandbox refuses: a small module does the trusted part and answers messages, and the extension keeps the behaviour. [custom-engine](../../../examples/embedding/custom-engine/README.md) is a complete example.

To add a rule, an effect, or a component type to the game engine, you may not need any of the three: it has [contracts of its own](../game-engine/behaviours.md).

## What WASM and Lua extensions share

- **Four callbacks:** `init` once at load, `on_message` for every delivery and direct send, `on_tick(dt)` each frame if subscribed to `core/tick`, `shutdown` before unload. The host calls them; an extension never owns a thread or a loop, and its calls never overlap.
- **Four host operations:** `subscribe`, `publish`, `send`, `log`. A WASM extension can also ask the application to close, and list the display's resolutions.
- **Its name is its address.** The file stem or folder name is the extension's bus endpoint, unique in the application. It holds only `a` to `z`, `0` to `9`, `_`, and `-`. An extension named like a part of the engine, a module of the application, another extension, or a Windows device such as `con` is not loaded, and the log says why.
- **Faults stay contained.** A call that runs too long, a flood of messages, or a crash quarantines the extension: it stops, the application runs on, the log says why, and `core/lifecycle` tells the other parts. Nothing retries automatically; saving a repaired `.wasm`, or a reload, brings it back.
- **Reload replaces it whole.** The replacement starts first; if it fails, the old one keeps running. In-memory state does not survive: keep what must as [saved state](../app/saved-state.md).
- **It may do only what it was granted.** Without a grant from the application an extension runs but shows, hears, and saves nothing, and the log names each missing grant ([permissions](permissions.md)).

## Worked examples

- [Notes with widgets](egui-app.md): one click followed through the engine.
- [Dashboard with a web page](web-app.md): two extensions and a page that work together.

## Reference

### Topics

<!-- generated: topics core/ -->

| Topic                                                                      | Fields               | What it does                                                                                                              |
| -------------------------------------------------------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `core/tick`                                                                | `dt`                 | Published by the engine each frame to `core/tick` subscribers (ADR-004).                                                  |
| `core/phase`                                                               | `phase`, `dt`        | Ordered game frame phase; tick runs during physics.                                                                       |
| `core/lifecycle`                                                           | `event`, `extension` | Published by the engine when an extension's state changes.                                                                |
| `core/extensions/load`, `core/extensions/unload`, `core/extensions/reload` | `extension`          | Runtime activation commands (ADR-024), honoured only from the sender the embedder authorised as the extension controller. |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

The `event` of `core/lifecycle` is `loaded`, `faulted`, `reloading`, `reloaded`, or `stopped`. Subscribe to it to tell the user that a plugin stopped; the reason is in the log only. The frame phases are explained in [the game engine's design](../../developer-guide/design/game-engine.md#a-frame).

Only the sender named with [`.extension_controller(name)`](../reference/kernel-builder.md#wasm-extensions) may use `core/extensions/*`. Lua guests are controlled by native code through [`LuaControl`](../reference/lua-api.md#host).

## Limits

These are the limits of the two sandboxed kinds. Those of a module are on [its page](modules.md#limits).

- An extension cannot call a function of your application, only exchange messages with it.
- It runs on the application's main thread, so the time it takes is part of the frame.
- An extension has no window of its own; it draws or shows widgets in the application's.

## Go deeper

- [Design: native modules](../../developer-guide/design/modules.md) — the contract of a module, and the phases of a frame.
- [Design: extensions](../../developer-guide/design/extensions.md) — the state machine, quarantine, diagnostics, and reload sequence.
