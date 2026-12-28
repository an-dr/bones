# AI setup design

This page describes how an application lets its user's AI agents work with it: the library `bones-engine-lib-ai`, its npm package, and the bridge module that puts it on the bus. Using it is described in the [user guide](../../user-guide/ai/setup.md).

Decisions: [ADR-087](../architecture/adr/ADR-087-ai-setup-is-an-optional-library.md), [ADR-071](../architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md).

## Purpose

An application ships skills, instructions, and tool servers that teach an agent to use it. Each AI tool keeps these in a place and format of its own, and the user may have edited them. The library knows the tools, installs and updates what the application ships, and removes it again without touching anything else.

## Behaviour

- **Plugin.** What an application ships: a folder in the Agent Plugins layout, or one skill folder.
- **Target.** One AI tool for all of the user's work, or one folder, called a workspace. The library knows the folders and files of five tools.
- **Install** makes the target match the plugin. The same call installs, updates, and completes a rename.
- **Copy or link.** A copy carries a receipt with its source and a hash of its content. A link points back to the plugin and is never outdated.
- **Instructions** that must hold from the start go into a marked section of the file the tool always reads. The rest of that file is kept.
- **Servers** are registered in the tool's own configuration, by changing only the server's entry.
- **Inspect and check** change nothing: they report whether each skill is current, outdated, edited, or someone else's, and what keeps a tool from loading it.

### Ownership

The library changes or removes only what it can prove it placed: by a receipt, a link to the plugin, a marked section, or an entry in its list of servers. What the user edited is kept unless overwriting was asked for. Something that only has the same name is never touched.

### One implementation for every program

All access to the system goes through one `Host` interface. The library therefore also compiles to WebAssembly, and the npm package `@bones-engine/lib-ai` is this same code with TypeScript types.

### On the bus

The bridge takes a request as JSON, runs requests one after another on a thread of its own, and publishes the answer with the caller's name and id. Two requests never edit a file at the same time. Native code fixed the plugins and the workspace; a message only chooses among them, because a skill can instruct an agent to do anything.

## Interfaces

- The Rust library, with a function for each operation and `Setup` for all of them as one request.
- The npm package, whose types come from the same definition.
- `ai/request` and `ai/result` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md); their JSON is in the [reference](../../user-guide/reference/ai-requests.md).

## Failure cases

| What fails                                   | What happens                                                  |
| -------------------------------------------- | ------------------------------------------------------------- |
| A tool's configuration file cannot be parsed | It is left alone, and the answer names the file               |
| Section markers do not pair up               | The file is not changed                                       |
| A tool cannot use a server of this kind      | It is reported as unsupported; the skills are still installed |
| More than 64 requests are waiting on the bus | The next is answered with an error                            |
| A skill contains a link                      | It is refused, because following it could copy foreign files  |

## Limits

- A tool that writes its configuration while it runs can overwrite an entry made at the same moment.
- A tool configured to use another folder than its default is not found.
- Links need a system that allows them; copies work everywhere.
