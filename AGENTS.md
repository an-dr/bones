# Agent context

Follow the globally installed base agent policy when available. Two audiences, two skills:

- **Changing bones itself** — its crates, the wire format, the tools, its documentation: load the [bones-dev skill](agent-plugins/bones-dev/skills/bones-dev/SKILL.md). It works from the [developer guide](docs/developer-guide/index.md).
- **Building a product on bones**: use the [bones-user skill](apps/bones-engine-develop/bones-user/skills/bones/SKILL.md). It carries the [user guide](docs/user-guide/index.md) as its references.

**Spec-driven development is mandatory: documents first, then code built from them.** The documents are the specification and are always right: no gaps, nothing outdated, no mistakes. For every change, in this order:

1. **Change the documents before any code.** Say what bones will do, with failures and limits, and correct everything else the change makes wrong. If they already describe it correctly, as for many bug fixes and refactorings, name the passage you build from.
2. **Build the code and its tests from the documents,** not from the conversation or from memory. Add nothing that they do not describe.
3. **When the code shows that a document is wrong, stop and change the document first.** Never let the code decide silently.
4. **Compare before you report.** Check each statement the change touches against the code, and run the commands and examples. Name the documents you changed, and anything you could not verify.

The steps in full are in [CONTRIBUTING.md](CONTRIBUTING.md#documents-first-then-code).

Documentation has two audiences, as the skills do, and [documentation](docs/developer-guide/contributing/documentation.md) says where each fact goes.

Visual verification is a cornerstone of how bones is used: every visual feature must be capturable and drivable into each of its states during development, and a visual change is checked by looking at a capture of the running engine, not only by tests. The [invariants](agent-plugins/bones-dev/skills/bones-dev/references/invariants.md) hold the rule.

AI instructions are product behaviour, not documentation: the agent plugins (`agent-plugins/`), the MCP server, `AGENTS.md`, and `CLAUDE.md` change in `feat(ai):` or `fix(ai):` commits, never `docs:`, and their changelog entries go under Added, Changed, or Fixed.

## Commit scopes

- web
- ai
- wit
- messages
- sdk
- examples
- wasm
- kernel
- devtools
- test
- cli
- docs
- bench
- plugins
- xtask
- release
