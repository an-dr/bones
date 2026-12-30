# ADR-092: Three main crates, optional libraries, and one version for the extension contract

Supersedes [ADR-085](archived/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md) and [ADR-032](archived/ADR-032-the-extension-abi-is-bones-extension-with-qualified-exports.md).

## Problem

An application, an extension, and a developer's machine need different things from **bones** and break for different reasons: an application on a changed Rust API, an extension on a changed guest contract, possibly in a language without crates. Each needs one thing to depend on, a version that predicts its breakage, and a place to get it.

## Decision

**Crates.** One main crate for each kind of user, and optional libraries that work without the engine:

| Crate                         | For                     | Version line   | Tag                 |
| ----------------------------- | ----------------------- | -------------- | ------------------- |
| `bones-engine`                | an application          | engine         | `v*`                |
| `bones-engine-messages`       | an extension            | ABI            | `abi-v*`            |
| `bones-engine-develop`        | a developer's machine   | develop        | `develop-v*`        |
| `bones-engine-lib-deployment` | deploying any program   | lib-deployment | `lib-deployment-v*` |
| `bones-engine-lib-ai`         | AI setup in any program | lib-ai         | `lib-ai-v*`         |

- A module is a Rust module of `bones-engine` behind a feature, not a crate. `cargo xtask lint` rejects a forbidden import between them ([ADR-031](ADR-031-native-modules-reach-each-other-only-through-services.md)), and tests compile each feature alone.
- An optional library has a use without the engine, never depends on it, and is reached by it only through a bridge module ([ADR-071](ADR-071-portable-libraries-and-bridge-modules.md)). A new library needs such a use; a fourth main crate needs a new ADR.
- `bones-engine-messages` holds the whole guest contract: the typed messages, the guest bindings, and `wit/`, a folder other languages use alone. `wit/wire-format.json` and the vectors are source, every codec is tested against the vectors, and generated files are checked. An existing vector changes only in a breaking ABI release. The crate never depends on a WASM runtime; the host's bindings are in the engine.

**The WIT package** is `bones:extension`. An extension exports its functions through the interface `extension-api`, and the host offers `host-api`, so no exported name can meet one of the C library.

**Versions.** The five lines move independently. Only engine tags start with `v`.

The ABI line moves with the guest contract, and it has one number: the WIT package `bones:extension` carries the exact version of `bones-engine-messages`, its pre-release part included.

- A changed call or changed bytes of an existing message is a new major version. The host then refuses an older extension at load, before it can misread a message, and the log says to rebuild it.
- A new call, topic, or message is a new minor version. An extension built for 4.0 runs on a host with 4.1.
- Pre-releases match only exactly, so each one asks for a rebuild.

**Distribution.** crates.io is how every consumer gets **bones**, and `@bones-engine/lib-ai` comes from npm. A pre-release is pinned exactly; a release takes any compatible version. A Git tag marks each release, and an engine tag publishes its changelog section as a GitHub release, without binaries. CI builds every platform as a check.

**The developer tool.** `bones-develop` does what Cargo does not: create, build, run, and inspect a project, serve devtools over MCP, manage the agent plugin it carries, and diagnose the machine. It is separate from every application, wraps no Cargo command, and needs no network. It supports engine 7 and newer, and uses the engine only for `build`, without a window or a guest runtime. What it, the test harness, and the repository's automation share is the engine's `build` feature.

**Old names.** Older ADRs keep the names of their time:

| Older name                                                                                   | Now                                             |
| -------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| `bones-kernel`, `bones-kernel-infra`, an earlier `bones-engine`                              | `bones-engine`                                  |
| `bones-module-*`, `bones-game-engine-*`, `core/*`                                            | modules of `bones-engine`                       |
| `bones-build`, `bones-test`                                                                  | features `build` and `test` of `bones-engine`   |
| `bones-messages`, `bones-wasm-sdk`, `bones-engine-wit`, `wit/`                               | `bones-engine-messages`                         |
| `bones-upgrader`, `bones-versioning`, `bones-desktop`, `bones-execs`, `bones-module-install` | `bones-engine-lib-deployment` and its bridge    |
| `bones-ai`                                                                                   | `bones-engine-lib-ai`                           |
| `bones-cli`                                                                                  | `bones-engine-develop`                          |
| `bones`, the stock executable; `bones.toml`                                                  | removed: each application is its own executable |
| `Engine`, `BuiltEngine`                                                                      | `Kernel`, `BuiltKernel`                         |

## Rationale

- crates.io requires every dependency of a published crate to be published. A crate per module gave 29 public crates nobody should use.
- A version is useful only if it predicts a failure, and these surfaces fail independently. An extension outlives the engine build it was made for.
- The host can check only the version of the WIT package. With a number of its own, that version stayed the same while messages changed, so an old extension loaded and then misread them.
- Cargo already downloads, caches, verifies, and upgrades. A second cache or wrapped commands would repeat it and bring Git and the network into the tool.
- A source release has no contents to choose, so no change raises the question of what to rebuild.
- A test of imports replaces the isolation separate crates gave, because Rust visibility cannot keep sibling modules apart.

## Rejected alternatives

- **A crate per module.** Isolation by Cargo, at the cost of public names, pages, and uploads for internals.
- **One version for everything.** An ABI break would look like a renderer fix, and every library fix would release the engine.
- **A version per module.** Nobody uses modules apart.
- **A number of its own for the WIT package.** Two numbers for one contract, of which the host sees only the one that says less.
- **Functions exported by the world itself.** Their plain names share one namespace with the C library: `shutdown` met the function for sockets.
- **Binary archives.** They need rules for their contents, and their users have Cargo anyway.
- **Tools as subcommands of an application.** Every product would ship them, and a windowed program has no clean standard streams.
- **A tool that wraps `cargo add` and `cargo update`.** More to maintain, for commands that exist.
