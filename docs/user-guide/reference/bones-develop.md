# bones-develop commands

This page lists the commands of `bones-develop`, their options, the files of a generated project, and the tools its MCP server offers. The [bones-develop guide](../tools/bones-develop.md) shows them in use.

## Commands

The commands `watch`, `build`, and `screenshot` run inside a project. The others run anywhere, though the tool of `mcp` that starts the application needs one too. `--help` prints the usage, `--version` the version.

| Command                            | Does                                                                                                               |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `new <name>`                       | writes a project that builds and passes its checks; needs no network                                               |
| `watch`                            | runs the application with devtools on, restarts it when its source changes, and reloads the extension on its edits |
| `build`                            | builds release versions of the application, the launcher, and the extension, and puts them in `dist/`              |
| `screenshot`                       | builds the application, runs it without a visible window, and saves one frame as a PNG                             |
| `mcp`                              | serves the running application to an AI agent over standard input and output                                       |
| `plugin <install\|remove\|status>` | installs, removes, or inspects the instructions for AI agents                                                      |
| `doctor`                           | checks the machine and the project, and says how to fix what is missing                                            |

| Option                                                   | Of           | Means                                                                     |
| -------------------------------------------------------- | ------------ | ------------------------------------------------------------------------- |
| `--kind <app\|game\|egui\|web>`                          | `new`        | what to start from; `app`, the default, is an empty window                |
| `--extension`                                            | `new`        | adds a WASM extension, its tests, and the calls that load it, to any kind |
| `--bones-path <checkout>`                                | `new`        | depends on a local copy of the bones repository instead of crates.io      |
| `--devtools <port>`                                      | `watch`      | the devtools port, 8642 by default                                        |
| `--out <file.png>`                                       | `screenshot` | where to save the picture; `screenshot.png` by default                    |
| `--press <key>`                                          | `screenshot` | presses a key first; may be repeated                                      |
| `--frames <n>`                                           | `screenshot` | how many frames to run after the keys; 1 by default                       |
| `--window`                                               | `screenshot` | takes the whole visible window, web panels included                       |
| `--global`                                               | `plugin`     | every AI tool found on this machine, instead of the current folder        |
| `--tool <antigravity\|claude\|codex\|copilot\|deepseek>` | `plugin`     | one tool; may be repeated                                                 |
| `--workspace <dir>`                                      | `plugin`     | another folder                                                            |
| `--overwrite`                                            | `plugin`     | also replaces or removes copies the user edited                           |

## Project files

| Path                           | Holds                                                                                         | Written       |
| ------------------------------ | --------------------------------------------------------------------------------------------- | ------------- |
| `app/`                         | your application: `main.rs` with its identity and command line, `app.rs` with its composition | always        |
| `app/src/game.rs`              | the game, with its tests                                                                      | `--kind game` |
| `app/src/screen.rs`            | the widget screen, with its tests                                                             | `--kind egui` |
| `app/src/page.rs`, `page.html` | the web page and the module that answers it, with its tests                                   | `--kind web`  |
| `launcher/`                    | the program users start, which runs the newest installed version; rarely edited               | always        |
| `extension/`                   | a starter WASM extension                                                                      | `--extension` |
| `checks/`                      | tests that run the built extension without a window                                           | `--extension` |
| `Cargo.toml`                   | the workspace                                                                                 | always        |
| `AGENTS.md`                    | what an AI agent should know about the product                                                | always        |
| `.mcp.json`                    | registers `bones-develop mcp` for AI tools                                                    | always        |

The packages are named `<name>-app` and `<name>-launcher`; `bones-develop` finds them by these names. The generated application understands `--install`, `--rollback`, and `--version`.

## Versions in a project

| Package     | Depends on                                       |
| ----------- | ------------------------------------------------ |
| `app`       | `bones-engine`                                   |
| `launcher`  | `bones-engine-lib-deployment`                    |
| `extension` | `bones-engine-messages` with its `guest` feature |
| `checks`    | `bones-engine` with its `test` feature           |

`new` writes the versions that this `bones-develop` was built with. A pre-release is pinned exactly, such as `=7.0.0-pre.2`, because Cargo picks one only when asked; a stable release allows compatible updates. `bones-develop` 1 works with bones 7 and newer, and stops with an explanation in an older project.

## MCP tools

| Tool                                     | Does                                                                           |
| ---------------------------------------- | ------------------------------------------------------------------------------ |
| `topics`                                 | lists the core topics with their fields, without a running application         |
| `launch`, `stop`                         | builds and starts the project's application, in a window or in memory; ends it |
| `publish`, `send`                        | publishes a message; asks an endpoint and returns its reply                    |
| `messages`, `logs`                       | the recorded messages, decoded where possible; the log                         |
| `extensions`, `load`, `unload`, `reload` | the state of each extension; changes it                                        |
| `frame`, `screenshot`                    | the last frame's draw commands as text; a picture                              |
| `pause`, `resume`, `step`                | holds the simulation, lets it run, or runs an exact number of frames           |

The tools connect to the port in `BONES_DEVTOOLS_PORT`, or 8642.
