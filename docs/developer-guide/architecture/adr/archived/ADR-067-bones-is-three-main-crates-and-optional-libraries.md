# ADR-067: bones is three main crates and optional libraries

Superseded by [ADR-085](../ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md).

Supersedes [ADR-066](ADR-066-the-extension-contract-is-a-self-contained-crate-on-the-abi-line.md). Refines [ADR-029](ADR-029-the-two-version-lines-are-the-two-public-surfaces.md), [ADR-030](ADR-030-package-structure-follows-consumer-use-cases.md), [ADR-031](../ADR-031-native-modules-reach-each-other-only-through-services.md), and [ADR-043](ADR-043-developer-tooling-is-a-separate-bones-cli-binary-shipped-beside-the-engine.md).

## Problem

crates.io requires every crate a published crate depends on to be published too. With each engine module as its own crate, bones is 36 crates, of which 29 are internal: nobody should depend on them, yet each needs a public name, a version, and a page. New crates are also rate-limited, so the first release alone takes hours.

## Decision

bones is three main crates, one for each kind of user:

| Crate                   | For                       | Version line | Tag          | Contains                                                               |
| ----------------------- | ------------------------- | ------------ | ------------ | ---------------------------------------------------------------------- |
| `bones-engine`          | an application            | engine       | `v*`         | the kernel, every module, the game engine, and `build` and `test`      |
| `bones-engine-messages` | an extension              | ABI          | `abi-v*`     | the extension contract, `wit/`, and the typed messages                 |
| `bones-engine-develop`  | a developer's own machine | its own      | `develop-v*` | the `bones-develop` command, its MCP server, and the project generator |

Beside them are optional libraries, named `bones-engine-lib-*`. Each does one job that a program can use without the engine:

| Library                       | Tag                 | Contains                                                                                         |
| ----------------------------- | ------------------- | ------------------------------------------------------------------------------------------------ |
| `bones-engine-lib-deployment` | `lib-deployment-v*` | the launcher and installation ([ADR-068](ADR-068-deployment-is-a-library.md))                    |
| `bones-engine-lib-ai`         | `lib-ai-v*`         | AI tool setup and the `bones-ai` command ([ADR-069](ADR-069-ai-setup-is-an-optional-library.md)) |

- **Engine modules are Rust modules of `bones-engine`, each behind a feature.** The dependency rules of ADR-031 hold between them: a module uses `infra` and never another module, and only the composition root in `kernel` names several.
- **A test enforces those rules.** `cargo xtask test` parses the imports of the crate and rejects a forbidden one, and it compiles every feature alone, so a module that needs another one fails to build.
- **A library is optional.** It never depends on `bones-engine` and has its own version line. The engine reaches it only through a feature that is off by default, whose module puts it on the bus.
- **The set of libraries is open, the set of main crates is not.** A new library needs a use without the engine; anything else is a module of `bones-engine`. A fourth main crate needs a new ADR.
- **Only engine tags start with `v`.** The release job and `bones-develop` read every `v*` tag as an engine version.
- **`bones-develop` 1.0 supports engine 7.0 and newer.** For an older project it stops and links to the repository. It may depend on `bones-engine` without default features, for `build`; it links no window, renderer, or guest runtime.
- **The contract is part of `bones-engine-messages`.** `wit/` stays a folder that other languages can use alone. `wit/wire-format.json` and `wit/vectors/vectors.txt` are source, and every codec, the Rust one included, is tested against the vectors. An existing vector changes only with a breaking ABI release. `cargo wit` generates and checks the derived files. `cargo xtask dist` copies the language-neutral files only.
- **Host bindings stay in the engine's `wasm` module**, generated from a checked copy of `extension.wit`. The ABI line never depends on `wasmtime`.

## Rationale

One crate per audience is what ADR-030 set out to give, and `bones-engine` already was that crate for applications. The crates beneath it existed for isolation, not for users, and publishing turned them into public surface.

ADR-030 rejected modules in one crate for three reasons. Optional compilation is kept: a disabled feature removes the module and its third-party dependencies. The other two were that Cargo enforces isolation and that a manifest edge is visible in review. Rust visibility cannot replace them, because an item `kernel` can reach is reachable from every sibling module as well. A test that fails the build can, and does not rely on a reviewer noticing.

`wit/` and the messages always carried the same version and were released together, so two crates bought nothing.

The developer tool and the libraries have lines of their own because they change for their own reasons. A fix in the launcher or the developer tool is not an engine release.

## Consequences

- Editing one module rechecks all enabled code of the crate, so incremental builds are slower.
- A project that uses internal crate names from 6.x or earlier has to change them.

## Rejected alternatives

- **Publish all 36.** It keeps Cargo's isolation at the cost of 29 public crates that nobody should use.
- **Four crates, with the launcher in `bones-engine`.** The launcher would depend on the engine and stay small only when built with the right features.
- **One version for all crates.** Every fix in a library would release the engine.
- **Name the libraries `bones-lib-*`.** Another project publishes `bones_lib` and related crates.
