# bones-develop manual

`bones-develop` creates, runs, packages, and debugs products built on bones ([ADR-085](../../developer-guide/architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). Each new product owns an editable Rust application executable and a launcher. The default project has no guest runtime; game, egui, and web starters add a WASM extension and headless checks. The application can also compose Lua guests.

## Install

Install Rust, a C compiler, and CMake. On Linux, install the development packages reported by `bones-develop doctor`. Then run:

```sh
cargo install bones-engine-develop
bones-develop doctor
```

While only pre-releases are published, pass `--version <version>` to `cargo install`. Install the `wasm32-wasip2` target with `rustup target add wasm32-wasip2` for a WASM starter. To update `bones-develop` later, run `cargo install bones-engine-develop` again.

`bones-develop` works with bones 7.0 and newer. In a project on an older engine it stops and names the repository, where each release has its own tools and manual. [Move from bones 6 to bones 7](migrate-to-7.md) brings such a project up to date.

## Create and run a project

```sh
bones-develop new pong
cd pong
bones-develop watch
cargo test
```

`new` works completely offline using its built-in templates and pins the crates.io versions of `bones-engine`, `bones-engine-messages`, and `bones-engine-lib-deployment` that this build of `bones-develop` matches (exact `=` for pre-releases, compatible versions for stable releases). Pass `--bones-path <checkout>` to point at a local bones checkout instead.

The default `app` kind is native. The `game`, `egui`, and `web` kinds add a starter WASM extension and checks; `embed` remains an alias for the game starter. All kinds generate an app and launcher.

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

`bones-develop watch [--devtools <port>]` runs the app with devtools on port 8642 by default. It rebuilds and restarts the app when its Rust source changes. In a guest starter, it also rebuilds and hot-reloads the guest on its edits. `cargo test` runs the project's tests, including the headless guest checks when present.

`bones-develop build` builds the app and launcher as release binaries, plus the optional guest, then assembles them in `dist/`. Run `dist/<name>-app --install` to install the pair locally. The installed entry point is `<name>`; it starts the newest installed version.

For an existing Rust application, add `bones-engine` directly with Cargo (`cargo add bones-engine`), and upgrade dependencies with `cargo update` or `Cargo.toml`. Existing projects with only a stock engine and extensions follow the [manual migration guide](migrate-to-app-executables.md).

## AI plugin

`bones-develop` bundles the `bones-user` Agent Plugins package (the `bones` skill, the user guide split by topic, and the `bones-develop mcp` server):

```sh
bones-develop plugin install              # current workspace (.ai/skills and AGENTS.md)
bones-develop plugin install --global     # all detected local AI tools (skills + MCP server)
bones-develop plugin status               # inspect current workspace (or --global / --tool <id>)
bones-develop plugin remove               # remove without touching user-edited copies
```

Pass `--tool <antigravity|claude|codex|copilot|deepseek>` (repeatable) to target specific tools, `--workspace <dir>` to name another folder, or `--overwrite` to replace or remove user-edited copies.

When working on a product that depends on a local bones checkout (`--bones-path`, `path = "..."`, or `[patch.crates-io]`), ignore any globally installed `bones-user` plugin and read `apps/bones-engine-develop/bones-user/` directly from that local checkout instead.

## Other commands

| Command                                                                                            | Does                                                                                         |
| -------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `doctor`                                                                                           | Checks the machine (Cargo, C compiler, CMake, Linux packages, WASM target) and project pins. |
| `screenshot [--out <file.png>] [--frames <n>] [--press <key>]... [--window]`                       | Runs the app, drives frames and input, and saves a PNG; `--window` captures web panels too.  |
| `mcp`                                                                                              | Serves the devtools channel to an AI agent over stdio.                                       |
| `plugin <install\|remove\|status> [--global \| --tool <id>... \| --workspace <dir>] [--overwrite]` | Installs, checks, or removes the bundled `bones-user` AI plugin.                             |

The generated `.mcp.json` registers `bones-develop mcp`. Its `topics`, `launch`, `stop`, `publish`, `send`, `messages`, `extensions`, `logs`, `frame`, `screenshot`, `pause`, `resume`, and `step` tools let an agent inspect and drive the application. The `topics` tool reads the shared message contract, and `launch` starts the product's own app.

## Crate versions

The app depends on `bones-engine`, the launcher on `bones-engine-lib-deployment`, and an optional Rust WASM guest on `bones-engine-messages` with its `guest` feature — all from crates.io. Pre-releases are pinned with `=` (such as `=7.0.0-pre.1`); stable releases use compatible versions (such as `7.0.0`). A project created with `--bones-path <checkout>` uses path dependencies into that checkout instead.
