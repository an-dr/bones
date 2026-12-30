# WASM extensions

This page shows how to write an extension as a WebAssembly component: compiled code in a sandbox, reloaded when its file changes. You can write it in Rust, TypeScript, or any language that targets the component model.

**Kernel feature:** `wasm` · **Builder:** `.extensions_dir(dir)` · **Guest crate:** [`bones-engine-messages`](../../../crates/bones-engine-messages/README.md) with `guest` · **Example:** [hello-demo](../../../examples/extensions/hello-demo/README.md)

## The idea

An extension is a `.wasm` file in the application's extensions folder. The host loads it, gives it the bus endpoint named after its file stem, and calls its four exports. It has no file system, network, or process access of its own: it reaches anything outside through messages to native modules, such as [`os`](../app/os.md) for the clipboard or a dialog.

Because every exchange is a message, an extension can be killed, reloaded, or replaced without touching the rest of the application, and a bug in it cannot crash the application.

## Try it

`bones-develop` makes a project with an extension, its checks, and the application that hosts it:

```sh
bones-develop new pong --extension
cd pong
bones-develop run
```

Edit `extension/src/lib.rs`, then run `bones-develop build --extension` in a second terminal. It builds only the extension, and the running application replaces the old one without a restart. The smallest extension looks like this:

<!-- generated: snippet examples/guide/guest/src/lib.rs#minimal -->

```rust
use bones_engine_messages::guest::{bus, Guest};
use bones_engine_messages::tick::Tick;

struct Extension;

impl Guest for Extension {
    fn init() {
        bus::subscribe::<Tick>(); // on_tick runs only when subscribed
    }

    fn on_tick(_dt: f32) {
        // runs every frame
    }

    fn on_message(_topic: String, _sender: String, _payload: Vec<u8>) -> Option<Vec<u8>> {
        None
    }

    fn shutdown() {}
}

bones_engine_messages::guest::export!(Extension);
```

<!-- /generated -->

## How to

### Build one by hand

An extension is a `cdylib` built for `wasm32-wasip2`:

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

Always pass the target: plain `cargo build` quietly builds a native library instead. The [hello-demo](../../../examples/extensions/hello-demo/README.md) walks through the whole contract line by line.

### Read and send typed messages

`bus::subscribe::<M>()` and `bus::publish(&message)` take the typed messages of `bones-engine-messages`; `Inbound` decodes what arrives in `on_message`. Topics your product invents carry whatever bytes you choose, usually JSON. To keep data between runs, use [saved state](../app/saved-state.md).

### Answer a direct send

Return `Some(reply)` from `on_message`: a direct `send` from another extension or module gets it as its reply. A broadcast ignores the return value.

### Host extensions in your application

<!-- generated: snippet examples/guide/app/src/wasm.rs#host -->

```rust
use bones_engine::wasm::Permissions;

Kernel::new()
    .window("App", 800, 600)
    .extensions_dir("extensions")
    .startup_extension("pong")
    .extension_permissions("pong", Permissions::all()) // written by you
    .run()?;
```

<!-- /generated -->

The folder is scanned recursively; each `.wasm` is one extension named by its file stem. Without `startup_extension`, every extension found starts. `required_extension` fails the build when an extension is missing or does not start, for an application that is nothing without it.

### Say what each extension may do

<!-- generated: snippet examples/guide/app/src/wasm.rs#permissions -->

```rust
use bones_engine::wasm::Permissions;

let kernel = Kernel::new()
    .extensions_dir("extensions")
    .extension_permissions("notes", Permissions::none().ui().saved_state())
    .extension_permissions(
        "pong",
        Permissions::none()
            .graphics()
            .subscribe(["input/key-down"])
            .exit(),
    )
    // Every other extension in the folder, such as a plugin you do not know.
    .default_extension_permissions(Permissions::none().ui());
```

<!-- /generated -->

[Permissions](permissions.md) lists the grants, and shows how to let the user decide.

### Raise a budget

`extension_call_timeout`, `extension_load_timeout`, and `extension_budget` set how long a call may run and how many messages an extension may send per frame. The log line that reports a quarantine names the limit that was hit and the setting that raises it.

### Load, unload, and reload while running

Name one extension as the controller with `extension_controller(name)`: its `core/extensions/load`, `unload`, and `reload` commands are applied, and every other sender's are refused. Name `devtools` to control extensions through [devtools](../tools/devtools.md#reload-an-extension), as a project of `bones-develop` does.

### Write one in TypeScript

The [ts-demo](../../../examples/extensions/ts-demo/README.md) builds a component from TypeScript with the same contract.

## Reference

| Export                               | Called                                           |
| ------------------------------------ | ------------------------------------------------ |
| `init`                               | once, at load                                    |
| `on-tick(dt)`                        | every frame, only when subscribed to `core/tick` |
| `on-message(topic, sender, payload)` | every delivery and every direct send             |
| `shutdown`                           | once, before an orderly unload or reload         |

| Host import                                     | Does                                                                          |
| ----------------------------------------------- | ----------------------------------------------------------------------------- |
| `subscribe(topic)`                              | a topic, or a prefix ending in `*`                                            |
| `publish(topic, payload)`                       | broadcasts to every subscriber                                                |
| `send(endpoint, payload)`                       | calls one endpoint and returns its reply or an error                          |
| `log(level, text)`                              | writes to the application's log under your name                               |
| `name()`                                        | the name this extension runs under                                            |
| `request_exit()`                                | asks the application to close, in the usual order                             |
| `list_display_modes()`, `native_display_mode()` | the display's resolutions when the application started, and the desktop's own |

The exact signatures are in [`wit/extension.wit`](../../../crates/bones-engine-messages/wit/extension.wit), and every core topic's fields in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

## Limits

- An extension's name comes from its file name, where Cargo writes `_` for `-`. A file with [any other character or a name in use](index.md#what-wasm-and-lua-extensions-share) is not loaded. **bones** reads no version from it.
- By default a call may take 50 ms, loading 1 s, and a frame 1,024 messages in each direction. An extension over a limit is stopped until it is reloaded.
- An extension must be built for the contract version the application uses. One that does not fit is refused at load, and the log says to rebuild it. That version is the version of `bones-engine-messages`: any 4.x fits an application with 4.x, while a pre-release fits only itself.
- Messages to an extension being replaced may be dropped; nothing is replayed into the replacement.

## Go deeper

- [Extensions](index.md) — the contract shared with Lua guests.
- [Testing an extension](../tools/testing.md) — headless tests of the real `.wasm`.
- [Design: extensions](../../developer-guide/design/extensions.md); decisions [ADR-001](../../developer-guide/architecture/adr/ADR-001-wasm-component-model.md), [ADR-007](../../developer-guide/architecture/adr/ADR-007-watchdog-quarantine.md), [ADR-091](../../developer-guide/architecture/adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md).
- [The module](../../../crates/bones-engine/src/modules/wasm/README.md) — working on the host.
