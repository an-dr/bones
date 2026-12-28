<div align="center">

# bones

**Build desktop applications and 2D games in Rust. bones gives you the window, widgets, web panels, sound, a game engine, sandboxed extensions, and self-updating, and you choose which of them your application contains.**

[![CI](https://github.com/an-dr/bones/actions/workflows/ci.yml/badge.svg)](https://github.com/an-dr/bones/actions/workflows/ci.yml) [![engine](https://img.shields.io/github/v/tag/an-dr/bones?filter=v*&label=engine&color=2f6f5e)](CHANGELOG.md) [![ABI](https://img.shields.io/github/v/tag/an-dr/bones?filter=abi-v*&label=ABI&color=4a6fa5)](crates/bones-engine-messages/wit/README.md) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE) [![AI Level 3](https://ai-level.dev/badge/standard/3.svg)](https://ai-level.dev/level-3)

[Quickstart](#quickstart) · [What is inside](#what-is-inside) · [AI ready](#ai-ready) · [Examples](examples/README.md) · [Documentation](docs/index.md) · [Changelog](CHANGELOG.md)

</div>

---

Your application owns its executable. It links `bones-engine`, turns on the parts it needs as Cargo features, and everything it does not use stays out of the binary. The parts talk over one message bus, and so do your own modules and any extension you let in.

```mermaid
flowchart LR
  app["your application"] --> kernel["bones-engine"]
  kernel --> bus(("message bus"))
  bus <--> native["native modules"]
  bus <--> guests["optional extensions"]
```

[What **bones** is for, and when it is the wrong choice](docs/index.md#what-bones-is-for) helps you decide in a minute.

## Quickstart

You need Rust, a C compiler, and CMake. `bones-develop doctor` names what is missing and where to get it.

```sh
cargo install bones-engine-develop
bones-develop doctor
bones-develop new pong
cd pong
cargo run -p pong-app   # runs it
bones-develop build     # the finished product, in dist/
```

`new` writes an ordinary Cargo project: a small native application and its launcher, both yours to edit. Add `--kind game`, `--kind egui`, or `--kind web` to start from a game, a widget screen, or a web page. `bones-develop run` builds the application and starts it. While it runs, `bones-develop app` works on it like a debugger: it can pause it, press keys, and save a picture. The [bones-develop guide](docs/user-guide/bones-develop/index.md) goes on from here.

### In an existing Rust project

Add the engine alone, with the features you want:

```toml
[dependencies]
bones-engine = { version = "7", features = ["web", "deployment"] }
```

```rust
fn main() -> bones_engine::Result<()> {
    bones_engine::Kernel::new()
        .window("Hello", 800, 600)
        .ui()
        .run()
}
```

[Composing an application](docs/user-guide/app/composing.md) shows every part you can add.

## What is inside

| You get                     | What it does                                                                                                                                                                                                                                                             |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Interfaces**              | [Widgets](docs/user-guide/app/ui.md) that follow the desktop's look, [web panels](docs/user-guide/app/web.md), and [drawing](docs/user-guide/app/drawing-and-input.md)                                                                                                   |
| **A 2D game engine**        | You describe levels, characters, menus, and controls in JSON files, and [the engine](docs/user-guide/game-engine/index.md) runs them, physics included. Code is needed only for the rules special to your game                                                           |
| **The desktop**             | [Tray](docs/user-guide/app/tray.md), [one running copy](docs/user-guide/app/single-instance.md), [clipboard, dialogs, and network](docs/user-guide/app/os.md), [other windows and hotkeys](docs/user-guide/app/window-manager.md), [sound](docs/user-guide/app/audio.md) |
| **Installing and updating** | [A launcher and version folders](docs/user-guide/app/deployment.md): updates arrive in the background, and a broken one can be undone                                                                                                                                    |
| **Extensions**              | [WebAssembly and Lua](docs/user-guide/extensions/index.md), sandboxed, limited, and reloaded while the application runs                                                                                                                                                  |
| **Developer tools**         | [Pause, step, screenshots, and an MCP server](docs/user-guide/bones-develop/index.md), and [tests without a window](docs/user-guide/tools/testing.md)                                                                                                                          |

## AI ready

**An agent can build your application.** A new project carries instructions and an MCP server for AI tools. With them an agent starts the application, sends input, steps frames, reads messages and logs, and looks at screenshots ([bones-develop](docs/user-guide/bones-develop/index.md)).

**Your application can teach its users' agents.** You ship instructions, and the agent follows them when its user asks for something they cover: a code editor with built-in agents teaches them to show their changes in the editor, and a scriptable tool to write a working script. The [`ai` module](docs/user-guide/ai/setup.md) installs these skills, and the MCP servers you ship with them, in Claude Code, Codex, GitHub Copilot CLI, Antigravity, and DeepSeek Harness, or the skills alone in one folder. It keeps them current and never touches what the user edited. The same library works without the engine, in Rust and as [`@bones-engine/lib-ai`](crates/bones-engine-lib-ai/npm/README.md) for TypeScript.

## Crates

An application depends on `bones-engine` alone. Each crate has its own version line, so an engine upgrade does not break an extension.

| Crate                                                                         | For                                                                     |
| ----------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| [`bones-engine`](crates/bones-engine/README.md)                               | every application                                                       |
| [`bones-engine-messages`](crates/bones-engine-messages/README.md)             | authors of extensions, in Rust or through its language-neutral contract |
| [`bones-engine-develop`](apps/bones-engine-develop/README.md)                 | the `bones-develop` command                                             |
| [`bones-engine-lib-deployment`](crates/bones-engine-lib-deployment/README.md) | launchers, installing, and updating, also without the engine            |
| [`bones-engine-lib-ai`](crates/bones-engine-lib-ai/README.md)                 | setting up AI tools, also without the engine and on npm                 |

## Platform support

Windows and Linux, x64 and ARM64, are tested in CI. Web panels need the system's web view: WebView2 on Windows, WebKitGTK 4.1 and GTK 3 on Linux. macOS is untested, and Android is [planned](docs/developer-guide/roadmap.md).

## Projects using bones

| Project                                                                     | What it is                                                                                                                                              | Screenshot                                                                                                                                                             |
| --------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [commits](https://github.com/an-dr/commits)                                 | A desktop Git client. Embeds **bones** and runs its Git Graph view in a wry web panel                                                                   | <img src="docs/README/commits.jpg" alt="Commits browsing a repository with branches, a commit graph, and changed files" width="320">                                   |
| [crossWall](https://github.com/an-dr/cross-wall)                            | A cross-platform wallpaper manager that syncs across devices. Embeds **bones** as its engine                                                            | <img src="docs/README/crosswall.png" alt="The crossWall Library showing wallpapers as a gallery" width="320">                                                          |
| [DevPanel](https://github.com/an-dr/dev-panel)                              | A desktop dashboard for your git repositories: see which need a pull, push, or commit and fix them in one click. Built on **bones**                     | <img src="docs/README/dev-panel.png" alt="DevPanel listing tracked repositories with their branch and sync state" width="320">                                         |
| [artificial-will-game-v2](https://github.com/an-dr/artificial-will-game-v2) | A game about a robot named Will. Embeds **bones** and ships its gameplay as extensions                                                                  | <img src="docs/README/artificial-will-game.png" alt="Will, a TV-head robot, among breakable boxes on Level One, with the lives, level, XP, and coins HUD" width="320"> |
| [copper](https://github.com/an-dr-vibe/an-dr-copper)                        | A manifest-first automation host for AI-generated extensions. Embeds **bones** for its settings UI and tray                                             |                                                                                                                                                                        |
| [Cozy Tools](https://github.com/an-dr/cozy-tools)                           | Desktop tools for Windows and Linux written as Lua scripts you edit and reload, starting with a tiling window manager. Runs them on **bones**' Lua host | <img src="docs/README/cozy-tools.png" alt="The Cozy Tools window with the tiler asking for its permissions" width="320">                                               |

Built something on **bones**? Add the badge to your README, and open a pull request to list it here:

[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones)

```markdown
[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones)
```

## Documentation

- The [user guide](docs/user-guide/index.md) is for building on **bones**: the ideas, the tools, and every module with an example that runs.
- The [developer guide](docs/developer-guide/index.md) is for changing **bones**: architecture, design, decisions, and how to build and release.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test, and land a change. In a clone of this repository, `cargo xtask doctor` checks the machine and `cargo xtask test` runs every check.

## Built with AI

This project is developed openly with AI agents, at [AI Level 3](https://ai-level.dev/level-3). The base agent policy — flows, roles, and skills — lives in [an-dr/agents](https://github.com/an-dr/agents); [AGENTS.md](AGENTS.md) holds the rules specific to this repository.

Commits are authored by the person who reviewed and committed them. CI rejects any commit that credits an AI tool as a co-author: the tool is no more an author than the editor or the compiler.

## License

MIT — see [LICENSE](LICENSE).
