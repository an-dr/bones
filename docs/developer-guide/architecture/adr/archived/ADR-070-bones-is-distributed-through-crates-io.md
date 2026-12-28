# ADR-070: bones is distributed through crates.io

Superseded by [ADR-085](../ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md).

Replaces the Git-tag distribution in [ADR-046](ADR-046-releases-publish-source-not-binary-archives.md), whose source-not-binary-archives rule otherwise stands. Completes [ADR-055](ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md) and [ADR-067](ADR-067-bones-is-three-main-crates-and-optional-libraries.md).

## Problem

[ADR-047](ADR-047-bones-develop-installs-engines-by-tag.md) distributed bones by cloning Git tags into a per-user `~/.bones` cache and pinning `git = "..."` + `tag = "..."` dependencies in every project. [ADR-055](ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md) replaced stock engine installation with application-owned executables, and [ADR-067](ADR-067-bones-is-three-main-crates-and-optional-libraries.md) collapsed the workspace into three main crates and optional libraries so they can be published, but no ADR named crates.io as the distribution channel or defined the boundary of `bones-develop` once Cargo owns package fetching.

## Decision

- **crates.io is how consumers get bones.** Applications depend on `bones-engine` (and `bones-engine-lib-deployment` for launchers) from crates.io; Rust WASM extensions depend on `bones-engine-messages` from crates.io; programs without the kernel depend on optional `bones-engine-lib-*` crates from crates.io; developers install `bones-develop` with `cargo install bones-engine-develop`.
- **Version requirements follow Cargo conventions.** Stable releases use standard compatible version requirements (`"7.0.0"`). Pre-releases are pinned exactly (`"=7.0.0-pre.1"`), because Cargo does not resolve pre-releases automatically and consecutive pre-releases may break compatibility.
- **Git tags remain for source history and release notes.** `v*`, `abi-v*`, `develop-v*`, `lib-ai-v*`, and `lib-deployment-v*` tags mark releases in Git, and `v*` tags publish GitHub Releases with changelog notes (without binary archives, as in ADR-046), but consumers no longer depend on Git tags.
- **`bones-develop` is an offline user and AI-agent developer tool.** It performs only what Cargo cannot: project scaffolding (`new`), file-watching and hot-reload (`watch`), release packaging (`build`), visual captures (`screenshot`), the devtools MCP server (`mcp`), AI plugin installation and removal (`plugin`), and prerequisite diagnosis (`doctor`). It does not wrap `cargo install`, `cargo add`, or `cargo update`, does not manage Git submodules (`--submodule` is removed), does not clone bones into `~/.bones`, and makes no network requests.
- **`bones-user` lives inside `bones-engine-develop`.** The user-facing agent plugin sits at `apps/bones-engine-develop/bones-user/` so the published crate carries one authoritative copy with no duplicated files, and `bones-develop plugin install|remove|status` manages it through `bones-engine-lib-ai`.
- **Local engine development uses path overrides.** Building a product against an unreleased local checkout uses `bones-develop new --bones-path <checkout>` or Cargo path / `[patch.crates-io]` overrides. When a product depends on a local checkout instead of crates.io, agents read `apps/bones-engine-develop/bones-user/` from that checkout rather than a globally installed plugin.

## Rationale

Cargo already downloads, caches, checksums, and upgrades crates from crates.io. Keeping a second cache in `~/.bones/sources/`, cloning Git tags for templates, or wrapping `cargo add` / `cargo update` / `cargo install` duplicated Cargo's job and forced `git` and network logic into `bones-develop`. Placing `bones-user` directly inside `bones-engine-develop` removes copy drift between the repository and the published crate while letting users install and remove the full skill and MCP server locally from one tool.

## Consequences

- `bones-develop new` works completely offline and pins the exact crate versions the installed `bones-develop` was built with.
- Updating a project's bones dependencies uses standard Cargo workflows (`Cargo.toml` and `cargo update`), and updating `bones-develop` uses `cargo install bones-engine-develop`.
- Existing projects that used `--submodule` or Git tag pins switch to crates.io versions or `--bones-path`.

## Rejected alternatives

- **Keep `~/.bones/sources/` and Git cloning for other engine versions:** keeps `git` as a runtime dependency and duplicates Cargo's cache for a rare case that editing `Cargo.toml` already covers.
- **Keep `bones-develop add`, `upgrade`, `self-update`, and shell install scripts:** duplicates standard Cargo commands and adds maintenance surface outside `bones-develop`'s core job.
- **Mirror `agent-plugins/bones-user/` into `bones-engine-develop` via `xtask copies`:** commits two copies of every plugin file in Git and adds a synchronisation failure mode that moving the folder eliminates.
