# Documentation

This page says how **bones** documents itself: the rules a page follows, where each fact goes, what is generated, and which checks hold it all together.

## Rules

- **The documentation is the specification.** Every change starts with it, and the code is built from it; [CONTRIBUTING.md](../../../CONTRIBUTING.md#documents-first-then-code) has the steps. Where the two disagree, find out which is wrong, and settle it in the document before touching the code.
- **It is always right:** no gaps, nothing outdated, no mistakes. A change that leaves a page wrong is not finished.
- **A page describes the present.** It is written before the code and lands with it. Only the [roadmap](../roadmap.md) looks ahead, and only the changelog and archived decisions look back.
- **A refactoring needs no change to a page.** Pages change with behaviour, a contract, or the border of a part, not when code moves or is renamed. A page that keeps needing edits says too much: raise it. [Code style](code-style.md) is the exception, because file layout is its subject.
- **The product's name is bold:** `**bones**`, wherever running text names it, so a reader sees at once that it is a name. Headings, link addresses, code, generated blocks, and the names of its packages, such as `bones-engine`, stay as they are. So do the changelog, archived decisions, and AI instructions.
- **Every page opens with what it covers**, has a title no other page has, and is listed in the `index.md` of its folder with when to read it. Decisions are the exception: there are many, their file names say what was decided, and the pages in force link them.
- **Code never names a file under `docs/`.** A comment names a decision by its number (`ADR-010`) or a page by its title (`Docs: Messaging design`), so a page can move without touching code. `cargo xtask lint` checks this.
- **A decision that is integrated is superseded, not edited.** A new ADR replaces it, and the old one moves to `archived/` with a status line that names its successor.

## Two audiences

| Audience                                                                   | Reads                                       | Wants                                                                                |
| -------------------------------------------------------------------------- | ------------------------------------------- | ------------------------------------------------------------------------------------ |
| **Users**: people who build an application, a tool, or a game on **bones** | [the user guide](../../user-guide/index.md) | to get something working, then to understand it well enough to do it themselves      |
| **Developers**: people who change **bones** itself                         | [this guide](../index.md)                   | to know the current system, its contracts, and why it is that way before changing it |

A page has one audience. When both need a fact, it lives with the audience that acts on it, and the other links to it.

The AI instructions follow the same split: the `bones-user` plugin carries the user guide as references, and the `bones-dev` plugin points at this guide. They are product behaviour, so they change in `feat(ai):` or `fix(ai):` commits.

## Where a fact goes

| Fact                                                 | Home                                                                                                           |
| ---------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| How to use a module, a tool, or an extension host    | A [user guide](../../user-guide/index.md) page                                                                 |
| A message's fields and their encoding                | [wire-format.json](../../../crates/bones-engine-messages/wit/README.md), rendered as `wit/docs/wire-format.md` |
| The Rust API of a crate a product depends on         | Its documentation comments, shown on docs.rs, and the crate's README as the way in                             |
| What working on a crate needs: internals, its tests  | The crate's README                                                                                             |
| What must keep working, and for whom                 | A [use case](../use-cases/index.md)                                                                            |
| What the parts are and the rules between them        | [Architecture](../architecture/index.md)                                                                       |
| How one part behaves, fails, and what it does not do | A [design page](../design/index.md)                                                                            |
| Why a lasting architectural choice was made          | An [ADR](../architecture/adr/)                                                                                 |
| A known problem                                      | [Technical debt](../techdebt.md)                                                                               |
| Why one piece of code is written the way it is       | A comment beside it                                                                                            |

A design page keeps one order: purpose, behaviour, interfaces, failure cases, limits.

## Written by hand or generated

A page shows two kinds of fact, and they are maintained differently:

- **What only a person can say** — the idea, why it works that way, when to reach for it, how parts combine, what it does not do — is written by hand on the page.
- **What the code or the specification already states** — topics and their fields, a format's fields, types, and defaults — is generated onto the page from that source, never copied by hand. A copy drifts the first time its source changes; a generated block cannot.

A generated block is an HTML comment naming what to generate, then the content, then a closing comment:

```markdown
<!-- generated: topics audio/ -->

| Topic | Fields | What it does |
…

<!-- /generated -->
```

Three kinds of block exist:

| Block                        | Shows                                                                               | Its source                                                                                |
| ---------------------------- | ----------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `topics <prefix>…`           | a table of the topics under each prefix: fields and meaning                         | each entry's `description` in `wit/wire-format.json`                                      |
| `snippet <path>#<region>`    | the lines of a source file between `// guide: <region>` and its `// guide: end`     | `examples/guide/`: compiled crates whose code is the guide's code                         |
| `schema <path>#<definition>` | the fields of a data format: type, default, and meaning, or an enumeration's values | a JSON Schema in `schemas/`, made from the doc comments of the types that read the format |

Every Rust block on a guide page is a snippet, so it compiles and a renamed type or field breaks the build rather than the reader's copy. The crates in [examples/guide/](../../../examples/guide/README.md) hold them: `app` for native code, `guest` for what an extension writes, and `extension` for the drawing page's extension, which the testing page's test runs. A region reads on its own: the code around it gives it only the names it uses. Regions nest, so one page can show a type and another a method of it.

A data format's reference is its schema's tables, one per definition, under headings named like the definitions, so a type that names one leads the reader to its table. The [schemas](../../../schemas/README.md) are written by `cargo xtask schemas` from the types' doc comments: a field's meaning is the doc comment of the field that reads it, and its default is the one the code applies.

`cargo xtask guide` refills every block, and the workspace tests fail while one is stale. Never edit inside a block: change its source — the entry's `description` for a topic, the region for a snippet, the doc comment for a schema field, then `cargo xtask schemas` — and regenerate.

### The generators

| Generated                                                          | From                                                                               | Run                       |
| ------------------------------------------------------------------ | ---------------------------------------------------------------------------------- | ------------------------- |
| Topic tables, format tables, and code on guide pages               | The three sources above                                                            | `cargo xtask guide`       |
| `schemas/`                                                         | The Rust types that read each format                                               | `cargo xtask schemas`     |
| `wit/docs/wire-format.md`, its schema, and the TypeScript messages | `wit/wire-format.json`                                                             | `cargo wit update`        |
| The user guide inside the `bones-user` plugin                      | The user guide and [plugin-topics.json](../../user-guide/index/plugin-topics.json) | `cargo xtask plugin-docs` |
| The licence, contract, and plugin files that crates ship           | Their one original in the repository                                               | `cargo xtask copies`      |

`just update-all` runs them all.

## A user guide page

One page per module, tool, or extension host, in the section that matches what the reader is building. Every page has the same shape, so a reader always knows where to look:

1. **Title and opening** — what it gives you and when you would reach for it, in two or three sentences, then a line naming the kernel feature, the builder call, and the runnable example.
2. **The idea** — the mental model: the few concepts the rest of the page relies on, with a diagram when the parts move. No API yet.
3. **Try it** — the smallest complete thing that works, built step by step from a runnable example, ending with what the reader sees.
4. **How to** — task recipes, each heading a task (`Pause the game`, `Save the player's health`). Short, and each one works on its own.
5. **Reference** — tables of fields, defaults, and topics, generated from their source where one exists. Complete, and the only place on the page they appear.
6. **Limits** — what it does not do, so nobody searches for it.
7. **Go deeper** — the design document, the ADRs, and the crate README.

A page may drop a section it has nothing for, never reorder them. The first three sections teach and the last four look things up: [Diátaxis](https://diataxis.fr/) names the four kinds of documentation this mixes, and the order keeps them apart on the page.

Write for someone who has read [concepts](../../user-guide/concepts.md) and nothing else. Introduce a word before using it, show before explaining, and prefer one complete example over three fragments. Every code block must be correct for the current engine: take it from an example or a test that runs, and name that file.

## Images

An image belongs to the page that shows it and sits in a folder named after that page, beside it:

```text
docs/user-guide/game-engine/
├── behaviours.md
└── behaviours/
    └── charge-attack.png
```

The one exception is the repository's root `README.md`, whose images are in `docs/README/` so the root stays clean. There is no shared media folder: an image that two pages show belongs to one of them, and the other links to that page.

Capture images from the running engine (`bones-develop app screenshot` on a running application, or the `test-render` feature's rendered `App`), so they can be taken again when the look changes.

## Checks

- Every relative link resolves, and every image sits beside the page that shows it.
- Markdown follows one paragraph per line, sentence-case headings, and fenced code with a language.
- A change begins with its pages, and lands together with every page it makes wrong. No check proves that a sentence is true, so its author does.
- The workspace tests fail when a core topic or endpoint of the wire format, or a `bones-engine` feature, is named on no user guide page (`xtask/src/docs_coverage.rs`). A name that truly needs no page is excused there, with the reason.
- CI warns when commits change user-facing code — the kernel and its modules, the message types, the test harness, `bones-develop`, the wire format — but no user guide page (`cargo xtask check-docs <range>`). It is a warning because a refactor changes code without changing what users do.
- `cargo xtask guide` refills the generated blocks; the workspace tests fail while one is stale. `cargo xtask test` builds the snippet crates, so a code block that stops compiling fails it.
- `cargo xtask plugin-docs` regenerates the `bones-user` plugin's copy of the user guide, one reference per topic. The workspace tests fail while a copy is stale or a guide page belongs to no topic in the guide's [plugin-topics.json](../../user-guide/index/plugin-topics.json).
