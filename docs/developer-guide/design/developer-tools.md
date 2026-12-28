# Developer tools design

This page describes `bones-develop`, the build library it shares with the engine, and the agent plugins it installs. Using the tool is described in the [user guide](../../user-guide/bones-develop/index.md). The repository's own tool, `xtask`, is described in [building](../contributing/building.md).

Decisions: [ADR-085](../architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md), [ADR-086](../architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md), [ADR-084](../architecture/adr/ADR-084-bones-is-built-for-ai-assisted-product-development.md).

## Purpose

A product should start as a working application its team owns completely, and stay easy to build, run, and inspect. The tool writes that first version and then only runs Cargo and talks to the application. Nothing generated depends on the tool.

## Behaviour

### Creating a project

`new` writes a workspace from templates inside the tool, so it works offline. It contains two packages: `app`, with `main`, the composition, and what the chosen kind starts with, and `launcher`. Every kind is native, because an application or a game needs no guest. `--extension` adds `extension` and `checks` to any kind. The starter extension stands beside what the kind shows and never replaces it: a floating panel, or for `web`, where a page covers the whole window, a listener to the page's messages. The composition names `devtools` as the extension controller, so the developer can reload the extension; without devtools nobody can.

**The application and the launcher are separate packages because Cargo merges features.** Built together, the deployment library would be compiled once with the application's features, and the launcher would carry download code. The tool therefore builds each with its own command, and a test of a generated project checks what the launcher depends on.

One name gives the executables, the install folder, and the variable that moves it. A name that cannot be a package or an executable is refused before any file is written. The generated versions are those this build of the tool matches.

### Building and running

`build` compiles both executables and the guest and puts them in `dist/`. `run` compiles, starts the application with devtools, and waits for its end.

**The tool never watches the sources.** A save in the middle of an edit would start a long build that fails, and a restart would lose the state of the application. So the developer says when to build. `build --extension` compiles only the guest and puts it where the running application loads it from; the engine sees the new file and replaces the guest alive. After a failed build nothing is replaced.

### Observing

The tool works on a running application as a debugger does, over the [devtools channel](observation.md). Building and starting belong to `run`; the commands under `app` attach to an application that runs already, do one thing each, and leave it running. Input, time, and pictures are separate commands, so any sequence can be composed from them and none hides a step. A long step goes out in portions, so a slow application does not run into the time limit of one request.

An application is named by its port alone, because devtools answers only on its own machine. `run` writes the port into the project's `.bones/` folder, so the commands find the application without being told; a port in the command or in the environment comes first.

There are two ways in, as gdb has its commands and gdb/mi: a command for each operation, for people and scripts, and `mcp`, which offers the same operations to an AI agent as tools. Both run the same code. It describes every core topic from the message library, so nobody has to know a message's bytes.

### Checking

`doctor` checks the machine and the project's versions and says how to fix each problem. It installs nothing.

### Agent plugins

The tool carries the `bones-user` plugin: a skill with rules and the user guide split by topic. `ai-plugin` installs it into a project or into the user's AI tools with the [AI setup library](ai-setup.md). The guide in the plugin is generated from these docs, so it matches the version of the tool.

## Interfaces

- The command line and its MCP tools.
- `bones_engine::build`, the library behind `build` and the test harness: it runs Cargo and returns the paths of what was built.
- The templates. A generated project is an example of the public API and is compiled by the tests.

Each command is one module of the tool, and `main` only picks one and prints its error. `help` holds the usage texts. A new command therefore needs its module, a text in `help`, and a section in the [commands page](../../user-guide/bones-develop/commands.md).

## Failure cases

| What fails                                | What happens                                                                     |
| ----------------------------------------- | -------------------------------------------------------------------------------- |
| A project uses an engine before 7.0       | The command stops and names the repository, where that version has its own tools |
| Cargo, a compiler, or a target is missing | The command says what is missing and how to get it                               |
| The build of an extension fails           | The error is shown, and the running application keeps the old one                |
| The application does not open devtools    | A command says that nothing answers on the port, and how to start or name one    |

## Limits

- The tool never rewrites a project after it was created. Moving to a new major version is [manual](../../user-guide/tools/migrate-to-7.md).
- It builds for the machine it runs on.
