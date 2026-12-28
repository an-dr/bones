# ADR-069: AI setup is an optional library

Superseded by [ADR-087](../ADR-087-ai-setup-is-an-optional-library.md).

Supersedes [ADR-065](ADR-065-ai-setup-is-a-library-behind-a-module-and-a-command.md).

## Problem

An application whose users work with AI agents has to place skills in each agent's own folder, register MCP servers in each agent's own configuration, keep copies current, and undo all of it. None of this depends on the product, and every product that writes it alone finds the same traps: an overwritten local edit, a skill left under its old name, a removed file that was the user's.

Some of the programs that need it do not run the engine. A VS Code extension runs in Node and can only start a process.

ADR-065 answered this with a library and two callers, but as crates of the engine: they shared its version, and the module was a crate of its own. [ADR-067](ADR-067-bones-is-three-main-crates-and-optional-libraries.md) separates optional libraries from the main crates.

## Decision

- **`bones-engine-lib-ai` owns the whole mechanism**: the list of agent tools, plugin and skill installation, sections in `AGENTS.md` and `CLAUDE.md`, MCP registration, and the health check. It is an optional library of ADR-067: it never depends on `bones-engine`, and it has its own version line.
- **It has two thin callers, and neither holds behaviour of its own.** The `bones-ai` command is part of the crate and prints JSON. The engine's `ai` feature holds the module that serves `ai/request` and `ai/result`, and re-exports the library's types.
- **What it installs is an [Agent Plugins](https://agent-plugins.org/) package, or a single skill folder.**
- **An install is a copy or a link.** A copy carries a receipt with its source, name, and content hash. The receipt is how an outdated, renamed, or locally edited copy is recognised, and it is the proof of ownership: what has no receipt, link, or marker of ours is never changed or removed.
- **The application fixes the plugin sources when it composes the module.** A guest chooses among them by name on the bus. It cannot supply a path, a command, or a server.
- **bones knows no convention that an agent or a product follows**, such as a format for reporting progress. A product picks one, installs its plugin like any other, and reads what it needs itself.
- **A workspace is any folder.** Nothing assumes Git.

## Rationale

An installed skill instructs an agent and a registered MCP server is a command it runs, so choosing their source is as powerful as running a program. Fixing it at composition draws the line where [ADR-068](ADR-068-deployment-is-a-library.md) draws it for updates.

Agent tools change their folders and configuration on their own schedule. With its own version line, the library can follow them without an engine release.

Plugins are already how bones packages agent material ([ADR-044](ADR-044-bones-is-built-for-ai-assisted-product-development.md)), so its own plugins install without a second format.

A receipt beside the copy stays true when the user moves, copies, or deletes a folder; a central register would not.

Placing a skill is the same for every product; what the skill says, and what a product does with the outcome, is not. A format read here would tie its every change to a release of the library.

## Rejected alternatives

- **Everything inside the engine's module.** Some callers cannot link the engine, and the command would build SDL to copy a folder.
- **A second implementation for programs outside bones.** Two programs editing the same files under the same markers must agree exactly, and would drift.
- **Links only.** A link breaks when the application moves or updates, and a shipped application has no checkout to link to.
- **Reading an agent's progress here**, by the [Transparent Agent standard](https://github.com/an-dr/transparent-agent). It saves a product one small reader, and decides for all of them which standard they follow.
