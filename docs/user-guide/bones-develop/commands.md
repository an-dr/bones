# bones-develop commands

This page lists the commands of `bones-develop` with their options. The [guide](index.md) shows them in use.

## Commands

The commands `watch`, `build`, and `screenshot` run inside a project. The others run anywhere, though the tool of `mcp` that starts the application needs one too. `--help` prints the usage, `--version` the version.

| Command                            | Does                                                                                                               |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `new <name>`                       | writes a project that builds and passes its checks; needs no network                                               |
| `watch`                            | runs the application with devtools on, restarts it when its source changes, and reloads the extension on its edits |
| `build`                            | builds release versions of the application, the launcher, and the extension, and puts them in `dist/`              |
| `screenshot`                       | builds the application, runs it without a visible window, and saves one frame as a PNG                             |
| `mcp`                              | serves the running application to an AI agent over standard input and output                                       |
| `ai-plugin <install\|remove\|status>` | installs, removes, or inspects the instructions for AI agents                                                      |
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
| `--global`                                               | `ai-plugin`  | every AI tool found on this machine, instead of the current folder        |
| `--tool <antigravity\|claude\|codex\|copilot\|deepseek>` | `ai-plugin`  | one tool; may be repeated                                                 |
| `--workspace <dir>`                                      | `ai-plugin`  | another folder                                                            |
| `--overwrite`                                            | `ai-plugin`  | also replaces or removes copies the user edited                           |
