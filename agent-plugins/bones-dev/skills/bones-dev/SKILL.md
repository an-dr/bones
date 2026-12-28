---
name: bones-dev
description: Change or review the bones engine itself — its crates, the wire format, the extension host, the developer tools, its documentation, or the release. Use in the bones repository (a Cargo workspace with crates/bones-engine, crates/bones-engine-messages, and xtask/), not in a product built on bones; for that, use the bones skill.
---

# bones-dev

bones is a kernel with a message bus, native modules that hold nearly every ability, and optional sandboxed WebAssembly and Lua guests. This skill is for working on the engine. The repository's `AGENTS.md` lists commit scopes, and [docs/developer-guide/index.md](../../../../docs/developer-guide/index.md) maps the documentation. The documents are the specification: every change starts in them, and the code is built from them.

## Find your way

| Path                                                                               | Holds                                                                                                                                   |
| ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/bones-engine/`                                                             | the embedder's one crate: `src/kernel`, `src/infra` (bus, runner, platform, logging), `src/modules`, `src/support`, `build`, `test`     |
| `crates/bones-engine-messages/`                                                    | the ABI line: the typed message codec and Rust guest API, which must also build for `wasm32-wasip2`                                     |
| `crates/bones-engine-lib-deployment/`                                              | the launcher runtime, version folders, and installing and updating an application, without the engine                                   |
| `apps/bones-engine-develop/`, and `test` and `build` in `crates/bones-engine/src/` | the developer tools, test harness, and shared WASM/native build mechanics                                                               |
| `crates/bones-engine-lib-ai/`                                                      | setting up AI coding tools, as a portable Rust/WASM library (`npm/` for `@bones-engine/lib-ai`); `modules/bridge_ai` puts it on the bus |
| `crates/bones-engine-messages/wit/`                                                | the extension ABI: `extension.wit`, `wire-format.json`, the vectors, and the TypeScript codec                                           |
| `xtask/`                                                                           | every build, gate, and generator, as `cargo xtask <command>`                                                                            |
| `examples/`, `tests/agent/`                                                        | runnable examples, and the agent benchmark                                                                                              |
| `agent-plugins/`                                                                   | engine-development AI plugin (`bones-dev`); `bones-user` lives in `apps/bones-engine-develop/bones-user/`                               |

## Documents first, then code

Spec-driven development is mandatory, for every change. The steps are in [CONTRIBUTING.md](../../../../CONTRIBUTING.md#documents-first-then-code); in short:

1. Find every document that describes what you will change, by searching both guides, READMEs, doc comments, examples, the agent plugins, and the changelog. Change them first, with failures and limits. If they already describe it correctly, name the passage you build from.
2. Read the result as somebody who will write the code from it alone. Fill each gap in the document, or ask; do not fill it in the code.
3. Write the tests, then the code, from the documents. Add nothing that they do not describe.
4. When the code shows that a document is wrong, stop, change the document, and go on from it.
5. Compare each statement with the finished code, and say in your summary which documents you changed and what you could not verify.

Only generated blocks and compiled examples follow the code, because they are made from it.

## Place a change

Most work is work in one module of `crates/bones-engine/src/modules/`. Before adding an ability, choose its place with [where a new ability goes](../../../../docs/developer-guide/architecture/structure.md#where-a-new-ability-goes): it is a new module unless it extends what one already owns, and the kernel's infrastructure grows only by a decision of its own. Then follow [add a module](../../../../docs/developer-guide/design/modules.md#add-a-module). A module names `infra` and itself, never another module or the kernel; `cargo xtask lint` refuses the rest.

## Check a change

- `cargo xtask doctor` names a missing prerequisite and how to install it. SDL builds from source, so cmake and a C compiler are needed.
- For code or build changes, run focused tests while working, then `cargo xtask test` once at the end: formatting, clippy with warnings denied, both feature sets, the kernel without `wasm`, the standalone crates, and the rustdoc build ([docs/developer-guide/contributing/testing.md](../../../../docs/developer-guide/contributing/testing.md)).
- For a change a user of bones can see — a builder call, a component, a field, a default, a topic, a behaviour — its user guide page was changed first. Compare the page with the result, then run `cargo xtask plugin-docs`. A change is not done while a page and the code differ ([Document a change](#document-a-change)).
- For a change anyone can see, look before you report: drive each state it touches with input, capture it (`bones-develop app screenshot`, the MCP `screenshot` tool, or the `test-render` feature's rendered `App`), and open the image. A passing test does not replace looking. If a state cannot be driven or captured, that gap is part of the change to fix ([references/invariants.md](references/invariants.md)).
- For documentation-only changes, run the relevant Markdown and link checks; skip the workspace unit tests. Agent instructions are not documentation: a change to `agent-plugins/` also runs `cargo xtask plugins` and, when it changes the rules or MCP configuration a new project receives, the `bones-develop` tests.
- Generated files are checked for staleness by tests. After changing a source, run its generator and commit both: `cargo wit update` for the contract, and these commands of `cargo xtask`: `copies`, which keeps `extension.wit` and crate `LICENSE` copies current, `schemas`, which writes `schemas/` from the data formats' types, `guide`, which refills the user guide's generated blocks, and `plugin-docs`, which copies the user guide into `apps/bones-engine-develop/bones-user/`. `cargo xtask plugins` checks the agent plugins.

## Document a change

The documentation has two audiences, and a page has one ([docs/developer-guide/contributing/documentation.md](../../../../docs/developer-guide/contributing/documentation.md)): the user guide for people building on bones, the developer guide for people changing it. Read that page before writing documentation.

- A change a user can see starts on its user guide page and lands with it. The page's reference tables, or its page in `reference/`, are the only place a module's fields, defaults, and topics appear; the crate README keeps what working on the crate needs and links to the page.
- A new module, tool, or extension host gets a user guide page in the shape that page describes — the idea, try it, how to, reference, limits, go deeper — a row in `docs/user-guide/index.md`, and a place in a topic of `docs/user-guide/index/plugin-topics.json`. A long list of calls, fields, or routes is a page of its own in `docs/user-guide/reference/`.
- The workspace tests fail when a core topic, endpoint, or `bones-engine` feature is named on no guide page, and when the plugin's copy of the guide is stale. CI warns when commits change user-facing code but no guide page (`cargo xtask check-docs <range>`); answer the warning with the page, or with the reason no page changes.
- In your summary of the change, name the guide pages you changed, or say why none needed to.
- Write by hand only what the code cannot say: the idea, why, recipes, limits. A topic's fields and meaning come from a generated block (`<!-- generated: topics … -->`); to change what it shows, change the entry's `description` in `crates/bones-engine-messages/wit/wire-format.json`, then run `cargo wit update` and `cargo xtask guide`. A code block comes from a region of a compiled crate in `examples/guide/` (`<!-- generated: snippet <path>#<region> -->`); write the example there, between `// guide: <region>` and `// guide: end`, never as a hand-written Rust block. A data format's field table comes from its schema (`<!-- generated: schema schemas/<file>#<definition> -->`); a field's meaning is the doc comment of the field that reads it, so change that, then run `cargo xtask schemas` and `cargo xtask guide`. Never edit inside a block.
- Take every code block from an example or a test that runs, and check every name in it against the code.
- How the engine works, and why, goes in the developer guide: architecture, a design document, or an ADR.
- An image sits beside its page in a folder named after it; only the root README's images are in `docs/README/`.

## Change a message

The steps are in [references/wire-format.md](references/wire-format.md). In short: specify it in `crates/bones-engine-messages/wit/wire-format.json`, add a conformance vector with `cargo wit add-vector`, regenerate with `cargo wit update`, then implement it in `bones-engine-messages`. Whether it moves the ABI line decides everything else.

## Review a change

For a code review, of your own change before it is committed or of someone else's, follow [references/review.md](references/review.md).

## Keep the invariants

bones is built for AI-assisted product development (ADR-044). Read [references/invariants.md](references/invariants.md) before adding a topic, a failure path, a capability, or a tool, and say in your summary how the change keeps each invariant it touches.

## Code conventions

- Follow [docs/developer-guide/contributing/code-style.md](../../../../docs/developer-guide/contributing/code-style.md) for one type per file, tests in their own files, and a README in every crate. Apply its file-layout rules to new code and code being substantially touched; leave untouched files alone.
- Write doc comments as short bullets or a couple of tight sentences. Separate what a piece does from why when both need explaining.

## Traps

- **SDL's main thread.** SDL owns the thread that first initialised it. A repository test that opens a window uses `sdl_test!`, never a bare `#[test]` ([testing.md](../../../../docs/developer-guide/contributing/testing.md)). The `test-render` feature's rendered Apps take turns under one lock and quit SDL between them instead, because product tests cannot use the macro.
- **Version lines.** The engine line and the ABI line move independently ([docs/developer-guide/contributing/releasing.md](../../../../docs/developer-guide/contributing/releasing.md)). A changed byte in an existing message breaks every extension; prefer a new topic.
- **ADRs.** An integrated ADR is immutable and is superseded by a new one. An ADR written on the current branch is a draft, and is edited in place.
- **Local bones checkouts.** When testing or developing a product against a local bones checkout (a `path` dependency or `[patch.crates-io]`, rather than crates.io), do not rely on a globally installed `bones-user` plugin; read `apps/bones-engine-develop/bones-user/` and `docs/user-guide/` from that local bones checkout instead.
