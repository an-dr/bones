# Documentation

How bones documents itself: who each part is for, where a fact goes, how a user guide page is built, and where its images live. Writing documentation is engine work, so this page is in the developer guide.

## Two audiences

| Audience                                                               | Reads                                       | Wants                                                                                |
| ---------------------------------------------------------------------- | ------------------------------------------- | ------------------------------------------------------------------------------------ |
| **Users**: people who build an application, a tool, or a game on bones | [the user guide](../../user-guide/index.md) | to get something working, then to understand it well enough to do it themselves      |
| **Developers**: people who change bones itself                         | [this guide](../index.md)                   | to know the current system, its contracts, and why it is that way before changing it |

A page has one audience. When both need a fact, it lives with the audience that acts on it and the other links to it: the user guide says how a game screen's `slider` behaves, and the game-ui design document links there instead of repeating it.

The AI instructions follow the same split: the `bones-user` plugin carries the user guide as references split by topic, and the `bones-dev` plugin points at this guide and says how to document a change ([agent-plugins/](../../../agent-plugins/README.md)). They are product behaviour, not documentation, and change in `feat(ai):` or `fix(ai):` commits.

## Where a fact goes

| Fact                                                                              | Home                                                                                                               |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| How to use a module, a tool, or an extension host, with examples                  | a [user guide](../../user-guide/index.md) page                                                                     |
| A message's fields and their encoding                                             | [wit/wire-format.json](../../../crates/bones-engine-messages/wit/README.md), rendered as `docs/wire-format.md`     |
| The API of a library a product depends on directly                                | that crate's README: `bones-engine`, `bones-engine-messages`, `bones-engine-lib-ai`, `bones-engine-lib-deployment` |
| What working on a crate needs: internals, tests, plain types it exposes for tests | the crate's README                                                                                                 |
| What must keep working for whom                                                   | a [use case](../use-cases/index.md)                                                                                |
| What the parts are and where the boundaries fall                                  | [architecture/](../architecture/index.md)                                                                          |
| One subsystem's behaviour contract                                                | a [design](../index.md#detailed-design) document                                                                   |
| Why a lasting architectural choice was made                                       | an [ADR](../architecture/adr/)                                                                                     |
| Why one piece of code is written the way it is                                    | a doc comment beside it                                                                                            |

A module reached through `bones-engine`, such as gameplay or the tray, has no API reference of its own outside its user guide page: the page shows its fields, defaults, and topics, and the crate README links to it.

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
├── gameplay.md
└── gameplay/
    └── charge-attack.png
```

The one exception is the repository's root `README.md`, whose images are in `docs/README/` so the root stays clean. There is no shared media folder: an image that two pages show belongs to one of them, and the other links to that page.

Capture images from the running engine (`bones-develop screenshot`, or the `test-render` feature's rendered `App`), so they can be taken again when the look changes.

## Checks

- Every relative link resolves, and every image sits beside the page that shows it.
- Markdown follows one paragraph per line, sentence-case headings, and fenced code with a language.
- A change users can see updates its user guide page in the same change.
- The workspace tests fail when a core topic or endpoint of the wire format, or a `bones-engine` feature, is named on no user guide page (`xtask/src/docs_coverage.rs`). A name that truly needs no page is excused there, with the reason.
- CI warns when commits change user-facing code — the kernel and its modules, the message types, the test harness, `bones-develop`, the wire format — but no user guide page (`cargo xtask check-docs <range>`). It is a warning because a refactor changes code without changing what users do.
- `cargo xtask guide` refills the generated blocks; the workspace tests fail while one is stale. `cargo xtask test` builds the snippet crates, so a code block that stops compiling fails it.
- `cargo xtask plugin-docs` regenerates the `bones-user` plugin's copy of the user guide, one reference per topic. The workspace tests fail while a copy is stale or a guide page belongs to no topic in the guide's [plugin-topics.json](../../user-guide/index/plugin-topics.json).
