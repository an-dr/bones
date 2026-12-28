# ADR-065: AI setup is a library behind a module and a command

Superseded by [ADR-069](../ADR-069-ai-setup-is-an-optional-library.md).

## Problem

An application whose users work with AI agents has to place skills in each agent's own folder, register MCP servers in each agent's own configuration, keep copies current, and undo all of it. None of this depends on the product, and every product that writes it alone finds the same traps: an overwritten local edit, a skill left under its old name, a removed file that was the user's.

Some of the programs that need it do not run the kernel. A VS Code extension runs in Node and can only start a process.

## Decision

- `bones-ai` is a library crate with no kernel, bus, or window. It owns the list of agent tools, plugin and skill installation, sections in `AGENTS.md` and `CLAUDE.md`, MCP registration, and the health check.
- Two thin callers sit on it: `bones-module-ai`, the kernel's optional `ai` feature, and the `bones-ai` command, which prints JSON. Neither holds behaviour of its own.
- What it installs is an [Agent Plugins](https://agent-plugins.org/) package, or a single skill folder.
- An install is a copy or a link. A copy carries a receipt with its source, name, and content hash. The receipt is how an outdated, renamed, or locally edited copy is recognised, and it is the proof of ownership: what has no receipt, link, or marker of ours is never changed or removed.
- The application fixes the plugin sources at composition. A guest chooses among them by name on the bus, and cannot supply a path, a command, or a server.
- bones knows no convention that an agent or a product follows, such as a format for reporting progress. A product picks one, installs its plugin like any other, and reads what it needs itself.
- A workspace is any folder; nothing assumes Git.

## Rationale

- An installed skill instructs an agent and a registered MCP server is a command it runs, so choosing their source is as powerful as running a program. Fixing it at composition draws the line where [ADR-054](ADR-054-installation-is-one-optional-module.md) draws it for updates.
- Plugins are already how bones packages agent material ([ADR-044](../ADR-044-bones-is-built-for-ai-assisted-product-development.md)), so its own plugins install without a second format.
- A receipt beside the copy stays true when the user moves, copies, or deletes a folder; a central register would not.
- Placing a skill is the same for every product; what the skill says, and what a product does with the outcome, is not. A format read here would tie its every change to an engine release.

## Rejected alternatives

- **Everything inside the module's crate**, as install and single-instance do. Their callers all link the kernel; this one has callers that cannot, and the command would build SDL to copy a folder.
- **A second implementation for programs outside bones.** Two programs editing the same files under the same markers must agree exactly, and would drift.
- **Links only.** A link breaks when the application moves or updates, and a shipped application has no checkout to link to.
- **Reading an agent's progress here**, by the [Transparent Agent standard](https://github.com/an-dr/transparent-agent). It saves a product one small reader, and decides for all of them which standard they follow.
