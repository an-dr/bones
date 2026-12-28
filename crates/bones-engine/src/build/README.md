# Build

Builds **bones** WASM extensions and a product's native application and launcher, returning the artifacts Cargo produced. Reached through `bones-engine`'s `build` feature as `bones_engine::build`: for a build script or a development tool, not for the application itself. `cargo xtask`, `bones-develop`, and the `test` feature share these mechanics (ADR-043, ADR-055).

## Public shape

- `Build::new(dir)` describes a build of the extension crate in `dir`: release mode, target `wasm32-wasip2`.
  - `.package(name)` selects one package of a workspace.
  - `.show_diagnostics()` streams cargo's errors to the terminal; without it they are captured and returned in the error.
  - `.run()` returns the path of the built `.wasm`.
- `wasm_artifact(messages)` finds the last `.wasm` among the JSON messages `cargo build --message-format=json` prints. Reading the path from cargo, rather than assuming `target/`, keeps a `CARGO_TARGET_DIR` elsewhere working.
- `target_installed(target)` asks rustup whether a target is installed. `INSTALL_TARGET` is the command that installs `wasm32-wasip2`.
- `NativeBuild::new(dir, app, launcher)` builds the two packages of a workspace, each with a cargo command of its own, and returns their executable paths. One command would give the launcher's libraries the app's features. It uses Cargo's artifact messages, so a custom target directory does not change the result.

## Constraints

It names no other part of the engine, and the feature adds only `serde_json`. The cargo it runs is `$CARGO` when set, as it is under `cargo test`, and `cargo` from `PATH` otherwise.
