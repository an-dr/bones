# Agent context

Follow the globally installed base agent policy when available. Two audiences, two skills:

- **Changing bones itself** — its crates, the wire format, the tools, its documentation: load the [bones-dev skill](agent-plugins/bones-dev/skills/bones-dev/SKILL.md). It works from the [developer guide](docs/developer-guide/index.md).
- **Building a product on bones**: use the [bones-user skill](apps/bones-engine-develop/bones-user/skills/bones/SKILL.md). It carries the [user guide](docs/user-guide/index.md) as its references.

Documentation follows the same split ([documentation](docs/developer-guide/contributing/documentation.md)): a change users can see updates its user guide page in the same change.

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
