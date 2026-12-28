# ADR-087: AI setup is an optional library

Supersedes [ADR-069](archived/ADR-069-ai-setup-is-an-optional-library.md).

## Problem

An application whose users work with AI agents has to place skills in each agent's folder, register MCP servers in each agent's configuration, keep copies current, and undo all of it. None of it depends on the product, and each product that writes it alone finds the same traps: an overwritten local edit, a skill left under its old name, a removed file that was the user's. Some of these programs cannot run the engine.

## Decision

- **`bones-engine-lib-ai` owns the whole mechanism:** the list of agent tools, plugin and skill installation, sections in `AGENTS.md` and `CLAUDE.md`, MCP registration, and the health check. It is a portable library ([ADR-071](ADR-071-portable-libraries-and-bridge-modules.md)).
- **Its callers add no behaviour:** the engine's `ai` bridge, Rust programs, and `@bones-engine/lib-ai` for TypeScript.
- **It installs an [Agent Plugins](https://agent-plugins.org/) package or a single skill folder,** as a copy or a link.
- **A copy carries a receipt** with its source, name, and content hash. By it an outdated, renamed, or locally edited copy is known, and it proves ownership: what has no receipt, link, or marker of ours is never changed or removed.
- **The application fixes the sources when it composes.** A guest chooses among them by name, and supplies no path, command, or server.
- **bones follows no convention of an agent or a product,** such as a format for progress. A product installs the plugin it chose and reads what it needs itself.
- **A workspace is any folder.** Nothing assumes Git.

## Rationale

- A skill instructs an agent and an MCP server is a command it runs, so choosing their source is as powerful as running a program. [ADR-086](ADR-086-applications-own-their-executables-and-their-deployment.md) draws the same line for updates.
- Agent tools change on their own schedule; with a version line of its own the library follows without an engine release.
- A receipt beside the copy stays true when the user moves, copies, or deletes the folder. A central register would not.

## Rejected alternatives

- **Everything in the engine's module.** Some callers cannot link the engine.
- **A second implementation for other programs.** Two programs editing the same files under the same markers would drift.
- **Links only.** A link breaks when the application moves or updates.
- **Reading an agent's progress here.** It would decide for every product which standard it follows.
