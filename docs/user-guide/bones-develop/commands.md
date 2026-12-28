# bones-develop commands

This page lists the commands of `bones-develop` with their options. The [guide](index.md) shows them in use.

`bones-develop --help` lists the commands, `bones-develop <command> --help` shows one of them with its options, and `bones-develop --version` prints the versions of the tool, the engine, and the extension contract.

## Work on a project

`watch`, `build`, and `screenshot` work anywhere inside a project. `new` and `doctor` work everywhere.

### new

Writes a [project](project.md) that builds and passes its tests. It needs no network.

```text
bones-develop new <name> [--kind <kind>] [--extension] [--bones-path <checkout>]
```

| Option                          | Means                                                                     |
| ------------------------------- | ------------------------------------------------------------------------- |
| `--kind <app\|game\|egui\|web>` | what to start from; `app`, the default, is an empty window                |
| `--extension`                   | adds a WASM extension, its tests, and the calls that load it, to any kind |
| `--bones-path <checkout>`       | depends on a local copy of the bones repository instead of crates.io      |

### watch

Builds the application and starts it with devtools on. When its source changes, it is built and started again; when the extension changes, only the extension is replaced.

```text
bones-develop watch [--devtools <port>]
```

| Option              | Means                              |
| ------------------- | ---------------------------------- |
| `--devtools <port>` | the devtools port, 8642 by default |

### build

Builds release versions of the application, the launcher, and the extension, and puts them in `dist/`. It has no options.

```text
bones-develop build
```

### screenshot

Builds the application, runs it without a visible window, and saves one frame as a PNG.

```text
bones-develop screenshot [--out <file.png>] [--frames <n>] [--press <key>]... [--window]
```

| Option             | Means                                                          |
| ------------------ | -------------------------------------------------------------- |
| `--out <file.png>` | where to save the picture; `screenshot.png` by default         |
| `--press <key>`    | presses a key first; may be repeated                           |
| `--frames <n>`     | how many frames to run after the keys; 1 by default            |
| `--window`         | uses a visible window and takes all of it, web panels included |

### doctor

Checks the machine and the project, and says how to fix what is missing. It has no options.

## Work with AI agents

### mcp

Offers the running application to an AI agent over standard input and output, as [MCP tools](mcp.md). It has no options; the agent's own program starts it.

### ai-plugin

Installs, removes, or inspects the instructions that teach an AI agent to build on bones.

```text
bones-develop ai-plugin <install|remove|status> [<where>] [--overwrite]
```

| Option                                                   | Means                                                       |
| -------------------------------------------------------- | ----------------------------------------------------------- |
| `--workspace <dir>`                                      | another folder than the current one, which is the default   |
| `--global`                                               | every AI tool found on this machine                         |
| `--tool <antigravity\|claude\|codex\|copilot\|deepseek>` | one tool; may be repeated                                   |
| `--overwrite`                                            | also replaces or removes copies the user edited             |
