# bones-engine-lib-ai

Lets a user's AI agents work with a product: installs the skills and MCP servers it ships in their AI tools ([ADR-087](../../docs/developer-guide/architecture/adr/ADR-087-ai-setup-is-an-optional-library.md), [ADR-071](../../docs/developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)). A portable Rust library with no kernel, bus, or window: all OS access goes through `Host` (`NativeHost` by default on native targets), so the same logic links natively and compiles to `wasm32-wasip2` for the [`@bones-engine/lib-ai`](npm/README.md) TypeScript package. The user guide shows [how to use it](../../docs/user-guide/ai/setup.md) and lists the [requests and their JSON](../../docs/user-guide/reference/ai-requests.md).

```sh
cargo add bones-engine-lib-ai
```

| Tool               | Id            | Skills folder in the user's home |
| ------------------ | ------------- | -------------------------------- |
| Antigravity        | `antigravity` | `.gemini/config/skills`          |
| Claude Code        | `claude`      | `.claude/skills`                 |
| Codex              | `codex`       | `.codex/skills`                  |
| GitHub Copilot CLI | `copilot`     | `.copilot/skills`                |
| DeepSeek Harness   | `deepseek`    | `.dsh/skills`                    |

`SkillsFolder::of_workspace` is `.ai/skills` in one folder instead; installing there changes nothing outside it.

`Plugin::read` takes an [Agent Plugins](https://agent-plugins.org/) package or a single skill folder. `install` makes a skills folder match the plugin, so the same call installs, updates, and finishes a rename; `inspect` reports without changing anything; `uninstall` removes what was placed. An `instructions.md` beside the `plugin.json` is what an agent must know at every start: `Setup` keeps it in the tool's own instructions file, and `install_in_workspace` in the folder's `AGENTS.md`.

| Call                                               | Does                                                                                                                                     |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `install`, `inspect`, `uninstall`                  | skills in one skills folder                                                                                                              |
| `register_servers` and its two companions          | MCP servers in one tool's configuration                                                                                                  |
| `install_in_workspace`, `uninstall_from_workspace` | skills in one folder, listed in its `AGENTS.md`                                                                                          |
| `set_section`, `remove_section`, `read_sections`   | permanent and temporary sections in `AGENTS.md` or `CLAUDE.md`                                                                           |
| `Setup::perform`, `Setup::perform_json`            | any of the above but section edits, as one request with a JSON form; the engine's `ai` bridge module and `@bones-engine/lib-ai` share it |
| `check_tools`, `check_workspace`                   | what keeps a tool from loading what was set up                                                                                           |

## MCP servers

| Tool               | Configuration                    | Transports                  |
| ------------------ | -------------------------------- | --------------------------- |
| Antigravity        | `.gemini/config/mcp_config.json` | stdio, streamable HTTP      |
| Claude Code        | `.claude.json`                   | stdio, streamable HTTP, SSE |
| Codex              | `.codex/config.toml`             | stdio, streamable HTTP      |
| GitHub Copilot CLI | `.copilot/mcp-config.json`       | stdio, streamable HTTP, SSE |
| DeepSeek Harness   | none that can be edited          | none                        |

A server a tool cannot use is reported as unsupported; so is one with a `cwd` for Claude Code and Copilot CLI. Only the server's own entry changes; the rest of the file keeps its text, and a file that does not parse is left alone.

## What counts as ours

- A copy holds a receipt, `.bones-ai.json`, naming the plugin and the hash of what was copied. A copy whose content no longer matches its receipt was edited by the user, and is kept unless overwriting is asked for.
- A link is ours when it points at the plugin's skill. On Windows it is a junction.
- An MCP server is ours when `.bones-ai-servers.json` in the tool's folder lists it with the hash of its entry.
- A section is ours by its begin and end markers. Markers that do not pair up stop every change to the file.
- Anything else under a skill's name is never changed, even when overwriting is asked for. The same skill, line endings aside, is reported as provided; a link into a folder of the same plugin with other content, such as the user's checkout, as another version; the rest as foreign.

A skill that was renamed lists its earlier names in its header, so that an update can say so:

```yaml
metadata:
  previous-names: old-name older-name
```

Without it, the update has the same effect, but reports the old name as withdrawn.

## Limits

- A tool that rewrites its configuration while it runs, as Claude Code does, can overwrite a server registered at the same moment. Register while the tool is closed.
- A tool's folder is the default one; a tool configured to keep its files elsewhere is not found.
- A skill containing a link is refused, since following it could copy files that are no part of the skill.

Run `cargo test -p bones-engine-lib-ai` from the repository root. For the WASM/TypeScript package, run `npm ci && npm run build && npm test && npm run typecheck` in `crates/bones-engine-lib-ai/npm/`.
