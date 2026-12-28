# Developer guide

For people and agents who change bones itself. If you are building on bones, the [user guide](../user-guide/index.md) is the one you want.

## Two rules

**The documentation is the authority.** It records intent; code only exhibits behaviour, and reading intent is cheaper than reconstructing it. Where code and documentation disagree, the code is wrong. A change in behaviour updates the document first and the code after — revising a decision is expected, a document lagging behind the code is not.

**Each layer has an altitude, and the layers do not overlap.**

- [use-cases/](use-cases/index.md) — goals: who uses bones for what, and what they observe when it works. What must keep working.
- [architecture/](architecture/index.md) — concepts: what the parts are, where the boundaries fall, what the system guarantees.
- [design/](#detailed-design) — behaviour contracts for one subsystem: semantics, guarantees, state machines. Never exact signatures or file layout.
- [architecture/adr/](architecture/adr/) — decisions with rationale. Immutable; superseded by later ADRs, never edited.
- [contributing/](contributing/building.md) — how to build, test, and release the repository.
- [roadmap.md](roadmap.md) — remaining work only; completed work is deleted rather than checked off. A large entry may keep its detailed plan beside it.

The altitude test: **an ordinary refactoring must not require a documentation update.** Documentation changes when observable behaviour, a contract, or a component boundary changes — not when code moves, splits, or is renamed. A page that needs editing during refactorings is written too low; raise it rather than maintain it.

**Stated exception**: [code-style.md](contributing/code-style.md) documents file-layout conventions themselves. It is code-level by definition and changes only when the conventions change, never as a side effect of applying them.

[documentation.md](contributing/documentation.md) says where each kind of fact goes, how a user guide page is built, and where images live.

## Start here

- [architecture/](architecture/index.md) — the system: parts, structure, messaging, upgrading.
- [glossary](../user-guide/glossary.md) — host, guest, embedder, native module, service, and where new code goes.
- [use-cases/](use-cases/index.md) — what bones is used for, starting with [bones-develop](use-cases/bones-develop.md).
- [contributing/building.md](contributing/building.md), [contributing/testing.md](contributing/testing.md), and [contributing/wire-format.md](contributing/wire-format.md) — the toolchain, the gates a change must pass, and maintaining the wire format.
- [agent-plugins/bones-dev](../../agent-plugins/bones-dev/skills/bones-dev/SKILL.md) — the skill an agent loads to work on the engine: the wire format, the gates, and the invariants.
- [tests/agent/](../../tests/agent/README.md) — the benchmark that measures how well agents build on each release.

## Architecture

The chapter to read to understand the current state of the system, or to propose a change to it.

- [architecture/index.md](architecture/index.md) — the chapter map and the rules above.
- [architecture/overview.md](architecture/overview.md) — kernel infrastructure, native modules, extensions; the shipped modules, the three presentation levels, the two public surfaces.
- [architecture/structure.md](architecture/structure.md) — component inventory, dependency rules, source layout, distributions.
- [architecture/messaging.md](architecture/messaging.md) — bus topology, guarantees, the frame loop, shutdown.
- [architecture/upgrading.md](architecture/upgrading.md) — how a shipped application replaces itself.

## Detailed design

One subsystem each, one level below architecture.

- [design/messaging.md](design/messaging.md) — envelope, topic namespace, request/reply, delivery, flow control.
- [design/extensions.md](design/extensions.md) — contract, execution, lifecycle, faults, hot reload.
- [design/modules.md](design/modules.md) — module contract, frame phases, services, composition root, embedding.
- [design/presentation.md](design/presentation.md) — gfx/ui/web backends and input routing.
- [design/platform.md](design/platform.md) — window, tray, input, frame loop, shutdown.
- [design/executables.md](design/executables.md) — generated application and launcher source, identity, and installation defaults.
- [design/game-core.md](design/game-core.md) — entity operations, multi-world physics, what the simulation publishes.
- [design/audio.md](design/audio.md) — effects and music, the volume convention, silent failure.
- [design/os.md](design/os.md) — clipboard, browser, dialogs and fetch for sandboxed guests.

## Decisions

[architecture/adr/](architecture/adr/) lists every ADR with its status, including the two that were reversed. Read one when you need to know why something is the way it is, or when you are about to overturn it.

## Conventions

- [code-style.md](contributing/code-style.md) — file-layout conventions for Rust source.
- [documentation.md](contributing/documentation.md) — the documentation's audiences, layers, page shape, and media.
