# Use cases: AI setup

An application built on bones can teach its users' AI agents to work with it ([ADR-069](../architecture/adr/ADR-069-ai-setup-is-an-optional-library.md)). The AI tools are Claude Code, Codex, GitHub Copilot CLI, DeepSeek Harness, and Antigravity, on Windows and Linux.

## Setting up

### UC-AI-01: Install a product's skills into the user's AI tools

- **Actor**: application developer.
- **Goal**: let the product's users give their AI tools the skills the product ships.
- **Flow**: name the product's plugins when composing the application; ask which AI tools are present; install the chosen plugins into the chosen tools, as copies or as links.
- **Success**: each chosen tool has the plugins' skills and MCP servers, and the file it loads at every start holds the plugins' instructions; installing again changes nothing.

### UC-AI-02: Set up one folder without changing the machine

- **Actor**: application developer.
- **Goal**: give any agent that opens a folder, whether a repository or not, the product's skills, where changing the user's home folder is not acceptable.
- **Flow**: install the chosen plugins into the folder instead of into a tool.
- **Success**: the skills are in the folder's `.ai/skills/`, and its `AGENTS.md` lists each with when to use it, after the plugin's instructions. Nothing outside the folder changed.

### UC-AI-03: Use AI setup from a program that is not a bones application

- **Actor**: application developer.
- **Goal**: the same setup from an editor extension or a script.
- **Flow**: link `bones-engine-lib-ai` in Rust or call `@bones-engine/lib-ai` (the WebAssembly build) from Node or TypeScript.
- **Success**: the results are those the application gets on the bus.

### UC-AI-04: Add guidance to a folder's agent instructions

- **Actor**: application developer.
- **Goal**: put a section in `AGENTS.md` or `CLAUDE.md`, either to stay or only until some work is finished.
- **Flow**: add a section under an id as permanent or temporary; add it again to change it; remove it by id.
- **Success**: the file holds one section with that id, and everything else in it is untouched. A temporary section tells the agent to remove it when the work is finished.

## Keeping it current

### UC-AI-05: Update installed skills

- **Actor**: application developer.
- **Goal**: bring copies in step with the product after it changed or renamed a skill.
- **Flow**: ask for the state of installed skills; update those reported as outdated or renamed.
- **Success**: each copy matches its source, and a renamed skill is present only under its new name. A copy the user edited is reported and kept, unless overwriting it was asked for.

### UC-AI-06: Find what is broken in an AI setup

- **Actor**: application developer, AI agent.
- **Goal**: learn why an AI tool does not see a skill, or sees a wrong one.
- **Flow**: run the health check on the machine, or on one folder.
- **Success**: a list of broken links, names used twice, invalid skill descriptions, and temporary sections left behind, each with its path and what fixes it.

### UC-AI-07: Remove what was installed

- **Actor**: application developer.
- **Goal**: let the user undo the setup.
- **Flow**: uninstall plugins from the chosen tools or the folder.
- **Success**: everything the setup added is gone, and everything the user added is still there.

## Exclusions

- Gemini CLI and opencode, and `GEMINI.md`.
- Calling a language model.
- Showing what an agent is doing: how agents report it is the product's choice.
- macOS.
