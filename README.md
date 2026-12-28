<div align="center">

# bones

**A native application core for desktop apps and games: a message bus, native modules, native and web UI, a 2D game engine, an optional WASM- and Lua-based extension subsystem, tools for building and shipping self-updating applications, and AI readiness on both sides: agents build your app, and your app sets up its users' AI tools.**

[![CI](https://github.com/an-dr/bones/actions/workflows/ci.yml/badge.svg)](https://github.com/an-dr/bones/actions/workflows/ci.yml) [![engine](https://img.shields.io/github/v/tag/an-dr/bones?filter=v*&label=engine&color=2f6f5e)](CHANGELOG.md) [![ABI](https://img.shields.io/github/v/tag/an-dr/bones?filter=abi-v*&label=ABI&color=4a6fa5)](crates/bones-engine-messages/wit/README.md) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE) [![AI Level 3](https://ai-level.dev/badge/standard/3.svg)](https://ai-level.dev/level-3)

[AI ready](#ai-ready) · [How to use it](#how-to-use-bones) · [Developer tools](#developer-tools) · [Examples](examples/README.md) · [Documentation](docs/index.md) · [Changelog](CHANGELOG.md)

</div>

---

## AI ready

Your application can teach its users' AI agents to work with it, and an AI agent can build the application. A wallpaper manager can ship instructions for sorting new downloads by colour, a file organizer for cleaning up a folder its user's way, a dashboard for generating widgets. The application installs them, and the user's own agent does the work.

| For your users, with the [`ai` module](docs/user-guide/ai/setup.md) |                                                                                                                   |
| ------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| **Skills and MCP servers**                                          | install what you ship in Claude Code, Codex, GitHub Copilot CLI, Antigravity, and DeepSeek Harness                |
| **Always current**                                                  | an update replaces outdated skills, follows renames, and keeps what the user edited                               |
| **One folder only**                                                 | the skills go into the folder being worked on, listed in its `AGENTS.md`, and nothing else on the machine changes |
| **Instructions for agents**                                         | permanent or temporary sections in `AGENTS.md` and `CLAUDE.md`, without disturbing the rest of the file           |
| **Health check**                                                    | finds broken links, invalid skills, and leftovers, each with its fix                                              |

The portable library [`bones-engine-lib-ai`](crates/bones-engine-lib-ai/README.md) (and its WebAssembly npm package `@bones-engine/lib-ai`) does the same for editor extensions, scripts, and other programs without the kernel.

### Building with an AI agent

bones is designed for AI-assisted product development ([ADR-084](docs/developer-guide/architecture/adr/ADR-084-bones-is-built-for-ai-assisted-product-development.md)). [agent-plugins/](agent-plugins/README.md) supplies product guidance and the `bones-develop` MCP server. Every new project gets `AGENTS.md` and `.mcp.json` from that plugin. The MCP tools can launch the product app, send input, pause and step frames, inspect bus traffic and logs, and capture screenshots. The engine's [`test` feature](crates/bones-engine/src/test/README.md) runs a WASM extension headless and records draw commands as text.

## What bones is

An application owns its executable and composes `bones-engine` in Rust. The kernel supplies windows, input, logging, persistence, and a message bus. The application chooses rendering, UI, audio, web panels, native modules, and, optionally, the extension subsystem, which runs WASM and Lua extensions. Extensions communicate with the application through the bus; bones does not distribute a stock application executable ([ADR-086](docs/developer-guide/architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md)).

Applications built with bones upgrade themselves. `bones-develop new` generates editable source for two programs with one product identity: the application and a small launcher, the program users start, which runs the newest installed version and forwards its arguments. The optional deployment bridge module downloads and installs new versions in the background and can roll back, so the next start through the launcher picks up the upgrade. Both come from the library [`bones-engine-lib-deployment`](crates/bones-engine-lib-deployment/README.md), which also works without bones. A product can also use the kernel without the launcher or deployment module.

```mermaid
flowchart LR
  app["product app"] --> kernel["bones-engine"]
  app --> launcher["product launcher"]
  kernel --> bus(("message bus"))
  bus <--> native["native modules"]
  bus <--> guests["optional WASM / Lua guests"]
```

The shared [wire format](crates/bones-engine-messages/wit/README.md) describes every core topic. Rust WASM guests use `bones-engine-messages` with its optional `guest` feature; guests in other languages use the WIT package and wire format. Lua guests use the Lua host's bus API and message codec. The application decides which hosts and permissions it enables.

## How to use bones

Install the tools and create a project:

```sh
cargo install bones-engine-develop
bones-develop doctor
bones-develop new my-app
cd my-app
bones-develop watch
cargo test
```

The default `app` kind creates a native application and launcher with no guest runtime. The `game`, `egui`, and `web` kinds add a starter WASM extension and checks; install their target with `rustup target add wasm32-wasip2`. `embed` remains an alias for the game starter. `bones-develop watch` runs the application, restarting it when app source changes and hot-reloading a guest on guest edits. `bones-develop build` packages the app, launcher, and optional extension in `dist/`; the app there supports local `--install` and `--rollback`. Configure a release source in `app/src/main.rs` before offering remote updates. See the [manual](docs/user-guide/tools/bones-develop.md) and [migration guide](docs/user-guide/tools/migrate-to-app-executables.md).

For an existing Rust application, add `bones-engine` directly with `cargo add bones-engine`. The application composes its own modules in `main`; it can omit WASM and Lua entirely. [Examples](examples/README.md) show native composition and optional guests.

## Developer tools

A [release](https://github.com/an-dr/bones/releases) is a source tag and notes ([ADR-085](docs/developer-guide/architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). `cargo xtask dist` builds a local developer-tool bundle containing `bones-develop`, WIT, and product agent guidance. It does not create an engine executable. Products build their own binaries through `bones-develop build` or Cargo.

```sh
git clone https://github.com/an-dr/bones
cargo xtask doctor
cargo xtask test
cargo xtask dist --no-archive
```

The toolchain needs Rust, a C compiler, and CMake; on Linux, `cargo xtask linux-packages` lists development packages. [Build instructions](docs/developer-guide/contributing/building.md) and [test gates](docs/developer-guide/contributing/testing.md) cover the repository workflow.

## Three crates and optional libraries

bones is three main crates: the engine, the messages for extensions, and the developer tool. An application depends on [`bones-engine`](crates/bones-engine/README.md) alone and turns on the modules it needs as features ([ADR-085](docs/developer-guide/architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). Each crate is released on a version line of its own:

| Crate                                                             | What it is                                                             | Tags         |
| ----------------------------------------------------------------- | ---------------------------------------------------------------------- | ------------ |
| [`bones-engine`](crates/bones-engine/README.md)                   | the engine line: kernel, modules, game engine, and the test harness    | `v*`         |
| [`bones-engine-messages`](crates/bones-engine-messages/README.md) | the ABI line: the contract of WASM guests, moving only when it changes | `abi-v*`     |
| [`bones-engine-develop`](apps/bones-engine-develop/README.md)     | the `bones-develop` command, for engine 7.0 and newer                  | `develop-v*` |

The libraries are optional and work without the engine. The engine's `deployment` and `ai` bridge modules expose them on the bus:

| Library                                                                       | What it is                                                   | Tags                |
| ----------------------------------------------------------------------------- | ------------------------------------------------------------ | ------------------- |
| [`bones-engine-lib-deployment`](crates/bones-engine-lib-deployment/README.md) | the launcher, installation, and updates                      | `lib-deployment-v*` |
| [`bones-engine-lib-ai`](crates/bones-engine-lib-ai/README.md)                 | portable AI tool setup (Rust crate + `@bones-engine/lib-ai`) | `lib-ai-v*`         |

An engine upgrade does not break a guest unless the ABI line moved too. A Rust guest depends on:

```toml
[dependencies]
bones-engine-messages = { git = "https://github.com/an-dr/bones", tag = "abi-v3.1.0-pre.2", features = ["guest"] }
```

See [CHANGELOG.md](CHANGELOG.md) for what has moved.

## Platform support

Windows x64 and ARM64 and Linux x64 and ARM64 are tested in CI. The optional web backend needs the platform's web view; Linux needs WebKitGTK 4.1 and GTK 3. Android is planned, and macOS is not part of the current test matrix.

## Projects using bones

| Project                                                                     | What it is                                                                                                                                          | Screenshot                                                                                                                                                             |
| --------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [commits](https://github.com/an-dr/commits)                                 | A desktop Git client. Embeds bones and runs its Git Graph view in a wry web panel                                                                   | <img src="docs/README/commits.jpg" alt="Commits browsing a repository with branches, a commit graph, and changed files" width="320">                                   |
| [crossWall](https://github.com/an-dr/cross-wall)                            | A cross-platform wallpaper manager that syncs across devices. Embeds bones as its engine                                                            | <img src="docs/README/crosswall.png" alt="The crossWall Library showing wallpapers as a gallery" width="320">                                                          |
| [DevPanel](https://github.com/an-dr/dev-panel)                              | A desktop dashboard for your git repositories: see which need a pull, push, or commit and fix them in one click. Built on bones                     | <img src="docs/README/dev-panel.png" alt="DevPanel listing tracked repositories with their branch and sync state" width="320">                                         |
| [artificial-will-game-v2](https://github.com/an-dr/artificial-will-game-v2) | A game about a robot named Will. Embeds bones and ships its gameplay as extensions                                                                  | <img src="docs/README/artificial-will-game.png" alt="Will, a TV-head robot, among breakable boxes on Level One, with the lives, level, XP, and coins HUD" width="320"> |
| [copper](https://github.com/an-dr-vibe/an-dr-copper)                        | A manifest-first automation host for AI-generated extensions. Embeds bones for its settings UI and tray                                             |                                                                                                                                                                        |
| [Cozy Tools](https://github.com/an-dr/cozy-tools)                           | Desktop tools for Windows and Linux written as Lua scripts you edit and reload, starting with a tiling window manager. Runs them on bones' Lua host | <img src="docs/README/cozy-tools.png" alt="The Cozy Tools window with the tiler asking for its permissions" width="320">                                               |

Built something on bones? Add the badge to your README, and open a pull request to list it here:

[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones)

```markdown
[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones)
```

## Documentation

The documentation is split by who reads it ([docs/index.md](docs/index.md)):

- [User guide](docs/user-guide/index.md) — for building on bones: the concepts, the tools, every module and the game engine, each taught with a runnable example.
- [Developer guide](docs/developer-guide/index.md) — for changing bones: the architecture, detailed designs, decisions (ADRs), and how to build, test, and release.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test, and land a change, and [docs/developer-guide/contributing/releasing.md](docs/developer-guide/contributing/releasing.md) for cutting a release.

## Built with AI

This project is developed openly with AI agents, at [AI Level 3](https://ai-level.dev/level-3). The base agent policy — flows, roles, and skills — lives in [an-dr/agents](https://github.com/an-dr/agents); [AGENTS.md](AGENTS.md) holds the rules specific to this repository.

Commits are authored by the person who reviewed and committed them. CI rejects any commit that credits an AI tool as a co-author: the tool is no more an author than the editor or the compiler.

## License

MIT — see [LICENSE](LICENSE).
