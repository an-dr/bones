# Testing

`cargo xtask test` is the whole suite, and it must be green before a pull request. [CI](../../../.github/workflows/ci.yml) runs the same command on Windows x64 and ARM64 and on Linux x64 and ARM64 for every pull request, every push to `main`, and every engine release tag, so a gate lives here or nowhere. A branch without a pull request is not tested, and a newer push to a pull request cancels the older run. On Linux it runs under `xvfb-run`, because the SDL tests open real windows and need a display.

## What the command runs

It first checks the prerequisites (see [building.md](building.md#checking-prerequisites)) and stops with install hints if one is missing. Then, in order:

1. Builds the `.wasm` fixtures the integration tests load by path.
2. Checks formatting with `cargo fmt --all`.
3. Checks what each part of `bones-engine` names, and that no `bones-engine-lib-*` crate depends on it ([xtask/src/boundaries.rs](../../../xtask/src/boundaries.rs)). Rust does not keep sibling modules apart, so this reads the source.
4. Runs `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
5. Runs the tests **twice**, with default features and with `--all-features`. Only the second compiles and exercises the optional wry web panels.
6. Tests `bones-engine` **on its own, without the `wasm` feature**, and fails if wasmtime is in its dependency tree. Workspace examples can enable WASM, so only this proves guests stay optional (ADR-081).
7. Compiles `bones-engine` with each of its features alone, because a build with many features hides a part that needs one it does not name.
8. Runs the same checks for the custom-engine message crate, which has a workspace of its own.
9. Creates a project with each starter extension, as `bones-develop new --extension` does, and runs the checks it comes with.
10. Compiles portable libraries (starting with `bones-engine-lib-ai`) for `wasm32-wasip2` with clippy warnings denied.
11. Builds the documentation with warnings denied.

The fixtures are listed in [xtask/src/fixtures.rs](../../../xtask/src/fixtures.rs), and the standalone crates in [xtask/src/standalone.rs](../../../xtask/src/standalone.rs).

To test the `@bones-engine/lib-ai` WebAssembly/TypeScript package locally (which CI runs on Windows and Linux with Node.js 22+):

```sh
cd crates/bones-engine-lib-ai/npm
npm ci && npm run build && npm test && npm run typecheck
```

To run a part of it: `cargo xtask fixtures` is step 1, `cargo xtask lint` is steps 2 to 4, `cargo xtask starters` is step 9, and `cargo test -p <crate>` tests one crate. `just test-crate <crate>` is the short form of the last.

## Can every crate be published?

`cargo xtask check-packages` packs each crate meant for crates.io and compiles it from its archive. It fails on what the workspace hides: a file read from outside the crate's folder, a dependency without a version, or a feature that only a neighbour enables. CI runs it on Linux x64. It uploads nothing and is not part of `cargo xtask test`, because it compiles every crate again.

A new crate needs an entry with its version under `[workspace.dependencies]` in the root `Cargo.toml`, a description, and its copy of the licence, which `cargo xtask copies` writes. One that is not for crates.io says `publish = false` instead.

## Test coverage in CI

The `coverage` job of [CI](../../../.github/workflows/ci.yml) measures line coverage of the workspace on Linux x64. The table is in the summary of the run, and `lcov.info` is an artifact of it. No threshold fails the job.

## The SDL main-thread trap

Some tests open a real SDL window or drive a wry panel. **Declare those with the `sdl_test!` macro, never a bare `#[test]`.**

SDL treats whichever thread first calls `SDL_Init` as its main thread and asserts on every later pump from a different one. libtest gives each test a freshly spawned thread. So a new SDL-touching test written with `#[test]` **passes when run alone and aborts the whole suite when run with the others** — a failure that looks like flakiness and is not. The macro routes every such test onto one dedicated thread that owns SDL for the binary's lifetime. It is in [src/sdl_test.rs](../../../crates/bones-engine/src/sdl_test.rs), which the unit tests and `tests/engine.rs` share.
