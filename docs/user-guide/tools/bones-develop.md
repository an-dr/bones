# bones-develop manual

`bones-develop` creates and runs products built on bones. Each new product owns an editable Rust application executable and a launcher. The default project has no guest runtime; game, egui, and web starters add a WASM extension and headless checks. The application can also compose Lua guests.

## Install

Install Rust, Git, a C compiler, and CMake. On Linux, install the packages listed by `cargo xtask linux-packages` in the bones repository. Then run:

```sh
cargo install --git https://github.com/an-dr/bones bones-engine-develop
bones-develop doctor
```

Install the `wasm32-wasip2` target with `rustup target add wasm32-wasip2` for a WASM starter. A release's notes give the same command with `--tag`. `bones-develop self-update [--tag <tag>]` reinstalls the tool later.

`bones-develop` works with bones 7.0 and newer. In a project on an older engine it stops and names the repository, where each release has its own tools and manual. [Move from bones 6 to bones 7](migrate-to-7.md) brings such a project up to date.

## Create and run a project

```sh
bones-develop new pong
cd pong
bones-develop dev
cargo test
```

`new` pins the newest release unless `--tag <tag>` selects another; while bones 7 has only pre-releases, it pins the newest of those. `--submodule [path]` keeps bones in the project; `--bones-path <checkout>` uses a local checkout. The default `app` kind is native. The `game`, `egui`, and `web` kinds add a starter WASM extension and checks; `embed` remains an alias for the game starter. All kinds generate an app and launcher.

```text
pong/
├── app/                  editable application source
├── launcher/             the program users start; rarely edited
├── extension/            optional WASM guest (game, egui, web kinds)
├── checks/               optional native checks of that guest
├── Cargo.toml            workspace containing app and optional guest packages
├── AGENTS.md             product guidance for an AI agent
└── .mcp.json             bones-develop MCP server configuration
```

The app's `main.rs` holds installation identity and commands. `app.rs` composes `bones-engine` modules and, in guest starters, selects the extension folder. The launcher selects an installed app version and forwards its arguments. The starter has local `--install` and `--rollback` commands; configure a release source before offering remote updates.

`bones-develop dev [--devtools <port>]` runs the app with devtools on port 8642 by default. It rebuilds and restarts the app when its Rust source changes. In a guest starter, it also rebuilds and hot-reloads the guest on its edits. `cargo test` runs the project's tests, including the headless guest checks when present.

`bones-develop build` builds the app and launcher as release binaries, plus the optional guest, then assembles them in `dist/`. Run `dist/<name>-app --install` to install the pair locally. The installed entry point is `<name>`; it starts the newest installed version. `bones-engine`'s `build` feature provides the shared Cargo artifact discovery used by this command.

Existing projects with only a stock engine and extensions follow the [manual migration guide](migrate-to-app-executables.md). `bones-develop` does not rewrite their product logic automatically.

## Other commands

| Command                                                                      | Does                                                                                        |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `doctor`                                                                     | Checks the machine and product prerequisites and names fixes.                               |
| `screenshot [--out <file.png>] [--frames <n>] [--press <key>]... [--window]` | Runs the app, drives frames and input, and saves a PNG; `--window` captures web panels too. |
| `upgrade <tag>`                                                              | Moves release pins or a submodule and refreshes the product's agent files.                  |
| `add [--tag <tag>]`                                                          | Adds a `bones-engine` dependency to an existing Rust crate.                                 |
| `mcp`                                                                        | Serves the devtools channel to an AI agent over stdio.                                      |

The generated `.mcp.json` registers `bones-develop mcp`. Its `topics`, `launch`, `stop`, `publish`, `send`, `messages`, `extensions`, `logs`, `frame`, `screenshot`, `pause`, `resume`, and `step` tools let an agent inspect and drive the application. The `topics` tool reads the shared message contract, and `launch` starts the product's own app.

## Release pins

The app and launcher depend on the engine tag (`v*`). A Rust WASM guest depends on `bones-engine-messages` with its `guest` feature at an ABI tag (`abi-v*`). `bones-develop upgrade <tag>` moves both pins together. A local checkout or submodule uses path dependencies instead.

`BONES_REPOSITORY` selects a mirror, fork, or local source repository. A product built with `--submodule` keeps its own source commit and can build offline after its dependencies are cached.
