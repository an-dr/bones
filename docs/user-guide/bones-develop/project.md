# A generated project

This page lists the files that `bones-develop new` writes and the versions they name. The [commands page](commands.md#new) shows the options that decide between them.

## Files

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

## Versions

| Package     | Depends on                                       |
| ----------- | ------------------------------------------------ |
| `app`       | `bones-engine`                                   |
| `launcher`  | `bones-engine-lib-deployment`                    |
| `extension` | `bones-engine-messages` with its `guest` feature |
| `checks`    | `bones-engine` with its `test` feature           |

`new` writes the versions that this `bones-develop` was built with. A pre-release is pinned exactly, such as `=7.0.0-pre.2`, because Cargo picks one only when asked; a stable release allows compatible updates. `bones-develop` 1 works with **bones** 7 and newer, and stops with an explanation in an older project.
