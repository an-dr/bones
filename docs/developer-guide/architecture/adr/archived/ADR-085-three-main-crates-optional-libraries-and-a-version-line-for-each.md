# ADR-085: Three main crates, optional libraries, and a version line for each

Superseded by [ADR-092](../ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md).

Supersedes [ADR-029](ADR-029-the-two-version-lines-are-the-two-public-surfaces.md), [ADR-043](ADR-043-developer-tooling-is-a-separate-bones-cli-binary-shipped-beside-the-engine.md), [ADR-046](ADR-046-releases-publish-source-not-binary-archives.md), [ADR-067](ADR-067-bones-is-three-main-crates-and-optional-libraries.md), and [ADR-070](ADR-070-bones-is-distributed-through-crates-io.md); replaces what [ADR-030](ADR-030-package-structure-follows-consumer-use-cases.md) says of packages.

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

- A module is a Rust module of `bones-engine` behind a feature, not a crate. `cargo xtask lint` rejects a forbidden import between them ([ADR-031](../ADR-031-native-modules-reach-each-other-only-through-services.md)), and tests compile each feature alone.
- An optional library has a use without the engine, never depends on it, and is reached by it only through a bridge module ([ADR-071](../ADR-071-portable-libraries-and-bridge-modules.md)). A new library needs such a use; a fourth main crate needs a new ADR.
- `bones-engine-messages` holds the whole guest contract: the typed messages, the guest bindings, and `wit/`, a folder other languages use alone. `wit/wire-format.json` and the vectors are source, every codec is tested against the vectors, and generated files are checked. An existing vector changes only in a breaking ABI release. The crate never depends on a WASM runtime; the host's bindings are in the engine.

**Versions.** The five lines move independently. The ABI line moves only with the guest contract. A host matches the ABI version of the WIT package exactly, so any change of it breaks every extension: a new topic is preferred to a new WIT function. Only engine tags start with `v`.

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
- Cargo already downloads, caches, verifies, and upgrades. A second cache or wrapped commands would repeat it and bring Git and the network into the tool.
- A source release has no contents to choose, so no change raises the question of what to rebuild.
- A test of imports replaces the isolation separate crates gave, because Rust visibility cannot keep sibling modules apart.

## Rejected alternatives

- **A crate per module.** Isolation by Cargo, at the cost of public names, pages, and uploads for internals.
- **One version for everything.** An ABI break would look like a renderer fix, and every library fix would release the engine.
- **A version per module.** Nobody uses modules apart.
- **Binary archives.** They need rules for their contents, and their users have Cargo anyway.
- **Tools as subcommands of an application.** Every product would ship them, and a windowed program has no clean standard streams.
- **A tool that wraps `cargo add` and `cargo update`.** More to maintain, for commands that exist.
