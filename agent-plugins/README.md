# agent-plugins

Everything bones offers an AI agent for bones itself, as [Agent Plugins](https://agent-plugins.org/) 1.0.0 packages: one directory per plugin, a `plugin.json`, skills, and an optional `mcp.json`. Any client that implements the standard loads them. Other files that agents read are generated from these.

| Plugin                               | For                                   | Holds                                                                                                                                                                                                 |
| ------------------------------------ | ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [bones-user](../apps/bones-engine-develop/bones-user/plugin.json) | an agent building a product on bones  | the `bones` skill, the product rules and the [user guide](../docs/user-guide/index.md) split by topic as its references, and the `bones` MCP server (`bones-develop mcp`)                             |
| [bones-dev](bones-dev/plugin.json)   | an agent working on the engine itself | the `bones-dev` skill: the wire format, the gates, the invariants a change is judged against, and how to document a change; it reads the [developer guide](../docs/developer-guide/index.md) in place |

## Use

- **A client that loads Agent Plugins** — install the plugin directory the way the client does; every `cargo xtask dist` build carries `bones-user`.
- **With `bones-develop`** — `bones-develop plugin install` installs `bones-user` into the current workspace (`.ai/skills` and `AGENTS.md`), or into local AI tools with `--global`; `bones-develop plugin remove` removes it.
- **A tool [bones-ai](../crates/bones-engine-lib-ai/README.md) supports** — `bones-ai install --plugin apps/bones-engine-develop/bones-user --target claude` installs the skills and the MCP server, and updates them when run again.
- **A client that only reads skills** — copy a plugin's `skills/<name>/` folder into the client's skills directory, such as `~/.claude/skills/` for Claude Code.
- **A client that reads `AGENTS.md` and `.mcp.json`** — `bones-develop new` writes both into every project, generated from `bones-user`: `AGENTS.md` is its rules reference, and `.mcp.json` its MCP server with the path of the `bones-develop` that wrote it.

The packages hold only the portable core: skills and MCP servers. A client-specific extra would go in a reverse-domain folder inside its plugin, and there are none yet.

## Changing them

- `cargo xtask plugins` checks every `plugin.json` and `mcp.json` (in `agent-plugins/` and `apps/bones-engine-develop/bones-user/`) against the 1.0.0 rules, and every skill's frontmatter; the workspace tests run the same check.
- A plugin's `version` follows the engine line, since `bones-user` describes the engine and the tools of that release.
- A rule an agent building a product would get wrong goes into `apps/bones-engine-develop/bones-user/skills/bones/references/rules.md` (ADR-044). `bones-develop` embeds it directly from there.
- The other `bones-user` references are generated from the user guide by `cargo xtask plugin-docs`; edit the guide, never them. A new guide page joins a topic in `xtask/src/plugin_docs.rs`.
