# Examples

Working code you can build and run. Each proves one engine capability end to end; none is part of a bones distribution.

Two groups show guest behavior and native application composition:

- [extensions/](extensions/) — WASM components loaded by a repository example host.
- [embedding/](embedding/) — applications that link `bones-engine` and choose their own modules.

The user guide's own code blocks are compiled in [guide/](guide/README.md).

Start with [hello-demo](extensions/hello-demo/README.md): the smallest complete extension, and the place to start if you are writing your own.

## Extensions

| Example                                                                                                   | Proves                                                                                                                                                                                  |
| --------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [hello-demo](extensions/hello-demo/README.md)                                                             | The whole extension contract in one file: subscribe in `init`, react to ticks and messages, publish, and clean up in `shutdown`. Also the extension-host test fixture                   |
| [sprite-demo](extensions/sprite-demo/README.md)                                                           | An extension drives the renderer: loads a sprite, draws it every tick                                                                                                                   |
| [notes-demo](extensions/notes-demo/README.md)                                                             | An extension drives the egui `ui/*` backend (ADR-005) — the worked example in [docs/user-guide/extensions/egui-app.md](../docs/user-guide/extensions/egui-app.md)                       |
| [dashboard-demo](extensions/dashboard-demo/README.md) + [metrics-demo](extensions/metrics-demo/README.md) | Two extensions exchange pushed updates and direct history requests through a real wry web panel — see [docs/user-guide/extensions/web-app.md](../docs/user-guide/extensions/web-app.md) |
| [keyecho-demo](extensions/keyecho-demo/README.md)                                                         | SDL keyboard, mouse, and gamepad input reaches an extension                                                                                                                             |
| [audio-demo](extensions/audio-demo/README.md)                                                             | The audio module plays looping music and one-shot effects                                                                                                                               |
| [game-core-demo](extensions/game-core-demo/README.md)                                                     | The game-core module: a Tiled level, ECS entities, collision, and a controllable sprite                                                                                                 |
| [level-demo](extensions/level-demo/README.md)                                                             | Hot reload — the Reloading state in [docs/developer-guide/design/extensions.md](../docs/developer-guide/design/extensions.md)                                                           |
| [persistence-demo](extensions/persistence-demo/README.md)                                                 | Extension state survives a reload because a real file backs it                                                                                                                          |
| [runaway-demo](extensions/runaway-demo/README.md)                                                         | The time half of the watchdog (ADR-007): a hung `on-tick` is trapped and quarantined                                                                                                    |
| [flood-demo](extensions/flood-demo/README.md)                                                             | The queue half of the watchdog: a publish flood is dropped, counted, and faulted                                                                                                        |

## Embedding

| Example                                                        | Proves                                                                                                                                             |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| [custom-engine](embedding/custom-engine/README.md)             | An application executable with a native module and its own message vocabulary, spoken by a WASM guest                                              |
| [self-updating-app](embedding/self-updating-app/README.md)     | An application that replaces itself through the kernel's `install` module and a launcher that starts the current version, including rollback       |
| [single-instance-app](embedding/single-instance-app/README.md) | One window per user: a second start hands its arguments to the running instance, which receives them as `instance/launched` and comes to the front |

`custom-engine` is three crates rather than one, and that is the lesson rather than an accident: the vocabulary has to compile for the native host *and* for `wasm32-wasip2`, so it cannot live in either the binary or the guest. `self-updating-app` is two packages, an application and its launcher, so the launcher carries none of the application's features.

## Your own extension project

An example here builds against the guest API by path. Your own WASM guest pins the ABI tag instead:

```toml
[package]
name = "my-extension"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
bones-engine-messages = { git = "https://github.com/an-dr/bones", tag = "abi-v3.1.0-pre.2", features = ["guest"] }
```

Build it with `cargo build --target wasm32-wasip2 --release` (after `rustup target add wasm32-wasip2` once), and copy `target/wasm32-wasip2/release/my_extension.wasm` into the application's configured extension folder. The file's stem is the extension's bus name, so choose one no native module uses.

Then copy from the example closest to what you are building:

| You are building                           | Start from                                                                                                     |
| ------------------------------------------ | -------------------------------------------------------------------------------------------------------------- |
| Anything — the smallest complete extension | [hello-demo](extensions/hello-demo/README.md)                                                                  |
| A game                                     | [sprite-demo](extensions/sprite-demo/README.md), then [game-core-demo](extensions/game-core-demo/README.md)    |
| A tool with native widgets                 | [notes-demo](extensions/notes-demo/README.md)                                                                  |
| An app with an HTML interface              | [dashboard-demo](extensions/dashboard-demo/README.md) — enable the kernel's `web` feature and compose `.web()` |
| Something that remembers state             | [persistence-demo](extensions/persistence-demo/README.md)                                                      |

## Why every name ends in -demo

An extension's bus endpoint name is the stem of its built `.wasm` file, and that namespace is shared with the native modules: `audio`, `game-core`, and `persistence` are already taken. The suffix keeps an example from colliding with the very module it demonstrates. It is not decoration, so do not drop it when adding one.

## Building one

Each extension example builds from the repository root with one command, which builds the extension for `wasm32-wasip2`, builds the repository's example host, and assembles a runnable `dist/` beside the example. Products created by `bones-develop` build their own executable pair. `cargo xtask example` with no name lists the examples:

```sh
cargo xtask example sprite-demo
```

Run the example's `dist/extension-host(.exe)`. To build only an extension's `.wasm`, run `cargo build --target wasm32-wasip2 --release` in its directory.

Two things to know before you copy this pattern:

- **`dashboard-demo` and `metrics-demo` are a bound pair.** Building `dashboard-demo` reaches sideways for `metrics-demo` and packages both; building `metrics-demo` alone produces an extension with nothing to talk to.
- **Examples are not in the developer-tool bundle.** `cargo xtask dist` ships the tool, ABI, and product agent guidance; use `cargo xtask example <name>` to run an example.

## Running the whole test suite

Several of these double as fixtures for the integration tests, which load their built `.wasm` by path. `cargo xtask test` builds every fixture it needs and then runs everything:

```sh
cargo xtask test
```
