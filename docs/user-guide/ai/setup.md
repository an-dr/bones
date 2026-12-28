# AI support

Let your users' AI agents work with your application. You ship instructions for what an agent can do with it, the application installs them in Claude Code, Codex, GitHub Copilot CLI, Antigravity, and DeepSeek Harness, and keeps them current.

What the instructions say is up to you:

| Application    | An agent could                                                                         |
| -------------- | -------------------------------------------------------------------------------------- |
| wallpapers     | sort new downloads into collections, by colour or by subject                           |
| file organizer | clean up a folder by rules the user describes, and report what it moved                |
| dashboard      | generate a widget in the application's own format, and check that it loads             |
| Git client     | review a change the way the client expects, and leave the comments where it reads them |

**Kernel feature:** `ai` · **Builder:** `.module(AiModule::new(setup))` · **Libraries:** `bones-engine-lib-ai` (Rust), `@bones-engine/lib-ai` (TypeScript/WASM)

## The idea

You ship a plugin: a folder with skills and, optionally, MCP servers, in the [Agent Plugins](https://agent-plugins.org/) layout. A skill is a document that tells an agent how to do something with your application: its files, its commands, its rules. The user picks where it goes, and the module does the rest: it finds each tool's folder, places the skills, and registers the servers.

| Word   | Means                                                                                      |
| ------ | ------------------------------------------------------------------------------------------ |
| Plugin | what you ship; a single skill folder counts as one                                         |
| Target | where it goes: one AI tool, for all of the user's work, or `workspace`, for one folder     |
| Copy   | the default; the module remembers what it copied, so it can tell outdated from edited      |
| Link   | the skill stays in your folder, so it is never outdated; for people who develop the skills |

A **workspace** is the folder the work is in: a repository, a folder of pictures, or any other.

Your native code fixes the plugins and the workspace. A message only chooses among them, because a skill instructs an agent: an extension that could name any folder could take over the user's AI tools.

An extension you do not trust should not reach the module at all: deny it `ai/*`, as [extension permissions](../extensions/wasm.md) describe.

The module changes only what it placed. A skill the user edited is kept until they ask to overwrite it, and one that merely has the same name is never touched.

## Try it

Compose the module with the plugin you ship:

<!-- generated: snippet examples/guide/app/src/ai.rs#compose -->

```rust
use bones_engine::ai::{AiModule, Setup};

let module = AiModule::new(Setup::new().plugin(install_dir.join("plugins/my-app")));
let workspace = module.workspace(); // keep this handle
let kernel = Kernel::new().window("App", 900, 600).module(module);

// whenever the user opens a folder
workspace.set(Some(opened));
```

<!-- /generated -->

Then install it from an extension, or from any native module:

<!-- generated: snippet examples/guide/guest/src/ai.rs#install -->

```rust
use bones_engine_messages::ai::{Request, Result as AiResult};

bus::subscribe::<AiResult>();
bus::publish(&Request {
    request_id: 1,
    request: r#"{"action": "install", "plugins": ["my-app"], "targets": ["claude"]}"#,
});

// in on_message, for ai/result:
if let Ok(answer) = AiResult::decode(payload) {
    if answer.requester == MY_NAME && answer.request_id == 1 {
        let json = answer.result; // {"changed": [...]} or {"error": "..."}
    }
}
```

<!-- /generated -->

Claude Code now has the plugin's skills under `~/.claude/skills/`.

## How to

### Offer a choice of plugins and tools

Ask `{"action": "describe"}`. The answer lists the plugins with their skills and servers, and every tool with whether it is present, so a setup window can offer the tools this user has:

```json
{
  "description": {
    "plugins": [
      { "name": "my-app", "version": "1.2.0", "description": "Work with My App.", "skills": ["my-app"], "servers": [] }
    ],
    "tools": [
      { "id": "claude", "name": "Claude Code", "present": true },
      { "id": "codex", "name": "Codex", "present": false }
    ],
    "workspace": "C:/Users/me/Pictures"
  }
}
```

Call `.plugin(path)` once for each plugin you ship, to let the user choose among them.

### Keep the skills current

Ask `{"action": "inspect"}` when the application starts, and offer an update when a skill is not `current`. The same `install` request installs, updates, and finishes a rename.

To rename a skill, list its earlier names in its header. An update then moves the user's copy to the new name:

```yaml
---
name: my-app-review
description: Review a change in My App.
metadata:
  previous-names: review
---
```

### Say what an agent must know at every start

A tool reads a skill only when its description matches the task. What must hold from the first message, such as "Never move a picture without asking.", goes into an `instructions.md` beside the `plugin.json`, at any length. Every session of the tool loads all of it, so leave to a skill what only some tasks need.

Installing puts the text into a section of the file the tool always loads, and the rest of that file stays as it is. Updating replaces it, and uninstalling takes it out.

| Tool               | File in the user's home            |
| ------------------ | ---------------------------------- |
| Antigravity        | `.gemini/config/AGENTS.md`         |
| Claude Code        | `.claude/CLAUDE.md`                |
| Codex              | `.codex/AGENTS.md`                 |
| GitHub Copilot CLI | `.copilot/copilot-instructions.md` |
| DeepSeek Harness   | `.dsh/AGENTS.md`                   |

With the target `workspace`, the text opens the section in the folder's `AGENTS.md`.

### Set up one folder only

Use the target `workspace`. The skills are copied to `.ai/skills/`, and a section in the folder's `AGENTS.md` lists them, so any agent that reads that file finds them. Nothing outside the folder changes, and the plugin's MCP servers are left out.

### Offer a plugin that is not yours

Any plugin folder you ship can be installed next to your own. The one of [Transparent Agent](https://github.com/an-dr/transparent-agent), for example, teaches agents to report their work in a file, which your application can read to show how far they are. Which such conventions your product follows is your choice; the module knows none of them.

### Tell agents something

Native code can place a section in `AGENTS.md` or `CLAUDE.md`. The rest of the file stays as it is, and a missing file is created. A `Permanent` section stays; a `Temporary` one also tells the agent to remove it when its work is finished:

<!-- generated: snippet examples/guide/app/src/ai.rs#section -->

```rust
use bones_engine::ai::{remove_section, set_section, Lifetime, Section};

let section = Section {
    id: "my-app-review".into(),
    lifetime: Lifetime::Temporary,
    text: "A review is open in My App. Read `.my-app/review.md` first.".into(),
};
set_section(&root.join("AGENTS.md"), &section)?;

// when the review is closed
remove_section(&root.join("AGENTS.md"), "my-app-review")?;
```

<!-- /generated -->

### Use it without the kernel

A Rust program without the kernel depends on `bones-engine-lib-ai` directly and uses `Setup::new()` (backed by `NativeHost`) or `Setup::with_host(...)` for custom hosts.

A TypeScript or Node.js program — such as a VS Code extension — uses the WebAssembly package `@bones-engine/lib-ai`, which ships zero runtime dependencies and TypeScript types generated directly from the WIT contract ([ADR-071](../../developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)). Until it is published to npm, build it from `crates/bones-engine-lib-ai/npm/` with `npm ci && npm run build` (requires Rust's `wasm32-wasip2` target and Node.js 22+):

```ts
import { createLibAi } from "@bones-engine/lib-ai";

const ai = await createLibAi();
const result = ai.perform(
  { plugins: ["/path/to/plugins/my-app"], workspace: process.cwd() },
  {
    tag: "install",
    val: {
      plugins: ["my-app"],
      targets: [{ tag: "workspace" }],
      method: "copy",
      overwriteEdited: false,
    },
  },
);
```

Pass `{ allowLinks: false }` to `createLibAi()` on hosts that should not create folder links; `method: "link"` then reports unsupported while `method: "copy"` works everywhere.

## Reference

### Requests

| `action`    | Takes                                             | Answers with  |
| ----------- | ------------------------------------------------- | ------------- |
| `describe`  | —                                                 | `description` |
| `inspect`   | optional `plugins`, `targets`                     | `installed`   |
| `install`   | `plugins`, `targets`, `method`, `overwriteEdited` | `changed`     |
| `uninstall` | `plugins`, `targets`, `removeEdited`              | `changed`     |
| `check`     | —                                                 | `findings`    |

- `targets` holds `antigravity`, `claude`, `codex`, `copilot`, `deepseek`, or `workspace`.
- `method` is `copy`, the default, or `link`. A workspace always gets copies.
- A request that cannot be read, or names something unknown, is answered with `error`, a text that says what to change.

### Answers

`installed` and `changed` hold one entry for each plugin at each target: `plugin`, `target`, `skills`, `servers`, and `error` when that entry failed. One failed entry does not stop the others.

| `state` of a skill or server | Means                                             |
| ---------------------------- | ------------------------------------------------- |
| `missing`                    | not installed                                     |
| `current`                    | the same as in the plugin                         |
| `outdated`                   | the plugin changed                                |
| `edited`                     | the user changed it                               |
| `renamed`                    | the plugin now calls it by the name in `to`       |
| `withdrawn`                  | the plugin no longer has it                       |
| `provided`                   | the same skill, placed by something else          |
| `other-version`              | another `version` of it, linked by something else |
| `foreign`                    | something else has this name                      |
| `unsupported`                | this tool cannot use it                           |

The `action` of a change is `installed`, `updated`, `removed`, `unchanged`, `kept-edited`, `kept-foreign`, or `unsupported`.

`findings` lists what keeps a tool from loading what was set up, each with `kind`, `path`, `problem`, and `fix`. The kinds are `broken-link`, `differing-skill`, `invalid-skill`, `leftover-section`, and `broken-section`. A `leftover-section` is any temporary section, named in `section`; leave out the ones whose work you know to be running.

### Topics

<!-- generated: topics ai/ -->

| Topic        | Fields                              | What it does                                                                            |
| ------------ | ----------------------------------- | --------------------------------------------------------------------------------------- |
| `ai/request` | `request_id`, `request`             | Asks the ai module for one operation; answered on `ai/result`.                          |
| `ai/result`  | `requester`, `request_id`, `result` | Published by the ai module: the answer to an `ai/request`, naming who asked and its id. |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

## Limits

- Register MCP servers while the tool is closed: a tool that rewrites its configuration as it runs, as Claude Code does, can undo the change.
- DeepSeek Harness has no configuration file to register a server in, so a server there is `unsupported`.
- A tool is looked for in its default folder.
- Requests run one at a time, in order. At most 64 wait; a further one is answered with an error.

## Go deeper

- [bones-engine-lib-ai](../../../crates/bones-engine-lib-ai/README.md) — where each tool keeps its files, how ownership is decided, and the `Host` interface.
- [ADR-087](../../developer-guide/architecture/adr/ADR-087-ai-setup-is-an-optional-library.md) and [ADR-071](../../developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md) — why it is built as a portable library behind a bridge module.
