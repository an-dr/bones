# custom-engine

An application with a module and messages of its own, and a WASM extension that uses them. It shows the whole path from an ability that **bones** does not have to an extension that calls it.

Writing a module is explained step by step in [native modules](../../../docs/user-guide/extensions/modules.md); whether you need a module, an extension, or both is in [extend the engine](../../../docs/user-guide/extensions/index.md).

## Run it

```sh
cargo xtask example custom-engine
```

This builds the application and two extensions into `dist/`; run `dist/custom-engine`. It needs a C compiler and CMake ([building](../../../docs/developer-guide/contributing/building.md)).

The log shows `host_probe` asking the module for each fact, and a panel shows two of them. `hello_demo` runs beside it: an ordinary extension and one that speaks the application's own messages, in one process.

## What is in it

| Crate                             | Runs                | Holds                                                          |
| --------------------------------- | ------------------- | -------------------------------------------------------------- |
| [messages](messages/src/lib.rs)   | on both sides       | the request and the reply, with their bytes                    |
| [engine](engine/src/main.rs)      | natively            | the application: a window, widgets, extensions, and the module |
| [extension](extension/src/lib.rs) | in the WASM sandbox | an extension that asks for facts and shows them                |

The module, [host_facts.rs](engine/src/host_facts.rs), answers what a sandboxed extension cannot find out: the name of the computer, the working directory, and an environment variable. One line adds it to the application:

```rust
.module(HostFacts::default())
```

## What to take from it

- **The messages are a crate of their own,** because they must compile for the application and for `wasm32-wasip2`. `bones-engine-messages` is its only dependency and has none itself, so it does.
- **An extension in another language** needs no Rust crate. It writes the same bytes, by the rules of the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).
- **A question is a direct send, not a published message.** The extension calls `send("host-facts", …)`, the module answers in `respond`, and the reply is there when the call returns.
- **The answer can be missing.** Without the module, the send fails with an unknown endpoint, and the extension shows that instead of stopping. An extension meets this whenever an application does not have the module it asks.
- **The messages are a contract.** Changed bytes break every extension built before, so change it by adding, and test it: [these tests](messages/src/tests.rs) check that every message is read as it was written.
- **The module decides what it gives away.** This one answers any extension that asks, for any variable. An application that runs extensions of others should answer less, or grant the endpoint only to some with [permissions](../../../docs/user-guide/extensions/permissions.md).
