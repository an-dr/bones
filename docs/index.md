# bones documentation

The documentation is split by who reads it. Pick the guide for what you are doing.

| You want to                                                                 | Read                                            |
| --------------------------------------------------------------------------- | ----------------------------------------------- |
| build an application, a tool, or a game on bones, or write an extension     | the [user guide](user-guide/index.md)           |
| change bones itself: its crates, the wire format, the tools, or the release | the [developer guide](developer-guide/index.md) |

The two guides share one vocabulary, kept in the [glossary](user-guide/glossary.md).

## Elsewhere in the repository

- [README](../README.md) — what bones is, prerequisites, and the quickstart. Its images are in [README/](README/).
- [examples/](../examples/README.md) — runnable programs; the user guide's pages build on them.
- Crate READMEs — what working on that crate needs. A library a product depends on directly, such as [bones-engine-messages](../crates/bones-engine-messages/README.md) or [bones-engine-test](../crates/bones-engine-test/README.md), also keeps its API reference there.
- [agent-plugins/](../agent-plugins/README.md) — the same two audiences for AI agents: `bones-user` for building on bones, `bones-dev` for changing it.
- [CONTRIBUTING](../CONTRIBUTING.md) — how to build, test, and land a change.

## History

The granular pre-release history — 176 commits from 2026-07-10 to 2026-08-09 — is archived at the tag `compat-main-2026-08-09`. The phase commits on `main` are squashed from it.
