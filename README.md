<div align="center">

# bones

**A small native application core with a universal message bus, sandboxed WASM extensions in any language — and an engine an AI agent can build products on by itself.**

[![CI](https://github.com/an-dr/bones/actions/workflows/ci.yml/badge.svg)](https://github.com/an-dr/bones/actions/workflows/ci.yml) [![engine](https://img.shields.io/github/v/tag/an-dr/bones?filter=v*&label=engine&color=2f6f5e)](CHANGELOG.md) [![ABI](https://img.shields.io/github/v/tag/an-dr/bones?filter=abi-v*&label=ABI&color=4a6fa5)](wit/README.md) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE) [![AI Level 3](https://ai-level.dev/badge/standard/3.svg)](https://ai-level.dev/level-3)

[Building with an AI agent](#building-with-an-ai-agent) · [How to use it](#how-to-use-bones) · [Building the engine](#building-the-engine) · [Examples](examples/README.md) · [Documentation](docs/index.md) · [Changelog](CHANGELOG.md)

</div>

---

The core owns windows, the tray icon, input (SDL), logging, and a message bus. Everything else is composed onto that bus: native modules in Rust — rendering, UI, audio, web panels, your own — and, when you turn them on, WASM extensions.

Every part talks to every other over that one bus, and none can tell whether the other is native or WASM. Extensions are optional. When used, they never touch the OS and never render directly: they publish draw commands, widget specs, or web-panel JSON, and the engine presents. That boundary is what makes an extension **hot-reloadable**, **sandboxed**, and **language-agnostic**.

The same boundary makes bones **AI-friendly** by design. Every effect is a message an agent can look up, send, record, and replay; an extension's picture is draw commands it can read as text; and every mistake an extension makes is reported with its fix. An agent builds, runs, observes, and tests a product through `bones-develop` and its MCP server, with no window and no engine source. [Building with an AI agent](#building-with-an-ai-agent) says how.

```mermaid
flowchart LR
  subgraph guests["WASM extensions — optional, any language"]
    game["your game"]
    tool["your tool"]
    gui["your GUI"]
  end
  bus(("message bus"))
  subgraph core["bones engine — native"]
    present["renderer · egui · wry panels"]
    io["input · audio · persistence"]
    mine["your native modules"]
  end
  game & tool & gui <--> bus
  bus <--> present & io & mine
```

The kernel infrastructure, renderer, egui UI, audio, game-core, optional web panels, hot reload, orderly shutdown, extension flow-control budgets, and custom native-module injection all work today.

**Web panels** let an extension build its interface in HTML, CSS, and JavaScript instead of native widgets. The engine shows the page inside its own window, using the operating system's web view through [wry](https://github.com/tauri-apps/wry) (WebView2 on Windows, WebKitGTK on Linux), and passes JSON messages between the page and the extension. [docs/examples/web-app.md](docs/examples/web-app.md) builds one.

## Building with an AI agent

bones is designed for AI-assisted product development, as an architectural property rather than an add-on ([ADR-044](docs/adr/ADR-044-bones-is-built-for-ai-assisted-product-development.md)). An agent can take a product from an empty folder to a tested change without the engine's source and without a person watching the window:

- **Context, as plugins.** [agent-plugins/](agent-plugins/README.md) holds everything bones offers an agent as [Agent Plugins](https://agent-plugins.org/): `bones-user` for building a product, with the rules an agent cannot guess, a skill, the documentation, and the MCP server, and `bones-dev` for working on the engine. Every archive carries `bones-user`, and every new project gets an `AGENTS.md` and `.mcp.json` generated from it.
- **A contract to look up.** [wit/wire-format.json](wit/README.md) specifies every core topic and its payload as data, tagged unions and lists included, and is checked against the codec.
- **Eyes on the running engine.** `bones-develop mcp` gives an agent tools to launch the engine, send input, pause and step frames, and read the bus, the log, the frame as text, and a screenshot ([bones-develop](docs/manual/bones-develop.md)).
- **Proof without a window.** [bones-test](crates/bones-test/README.md) runs a built extension headless and records what it drew as text, so a check can show that a change works.
- **Errors that name the fix.** The engine reports misspelt topics, malformed payloads, refused permissions, and the cause of every quarantine, once each, under the extension's name.
- **Guardrails.** A `[deny]` table keeps an extension nobody has reviewed away from topics such as `os/*` ([ADR-042](docs/adr/ADR-042-extension-permissions-are-deny-lists-the-composition-root-declares.md)).

## How to use bones

Three ways in, from least to most code of your own. The first needs no Rust at all; the other two are for applications that own their binary, with or without extensions.

### 1. Write extensions for the stock engine

You ship the [stock engine](docs/glossary.md) — the `bones` executable as built from a release, unmodified — and write your product — a game, a tool, a GUI — as one or more WASM extensions.

1. **Install the tools** once: `cargo install --git https://github.com/an-dr/bones bones-develop`. The [bones-develop manual](docs/manual/bones-develop.md) lists what the machine needs and covers every command.
2. **Create a project** with `bones-develop new my-game --kind game` (or `egui`, `web`, `embed`). It pins the newest release tag and builds and passes its own headless checks from the first command; add `--submodule` to vendor bones in the project instead of the shared cache in `~/.bones`. In a language other than Rust, generate bindings from the [ABI](wit/README.md) in the engine's `wit/` instead.
3. **Run `bones-develop dev`** in the project. It builds the engine for the pinned tag on first use, builds the extension for `wasm32-wasip2`, starts the engine, and hot-reloads on every save. `cargo test` runs the checks.

[examples/README.md](examples/README.md#your-own-extension-project) walks through the project setup and picks the example closest to what you are building: a game, an egui tool, a web-panel app, persistent state. Start with the [hello-demo tutorial](examples/extensions/hello-demo/README.md).

### 2. Embed the engine in your own binary

Your application owns `main` and builds the engine with the `Kernel` builder — choosing the window and the modules in code rather than in `bones.toml`. Product logic can live in native modules, in extensions, or both. This is how [commits](https://github.com/an-dr/commits) and the other projects below use bones.

```toml
[dependencies]
# Drop "wasm" for a purely native application: no extensions, and no WASM runtime in the build.
bones-kernel = { git = "https://github.com/an-dr/bones", tag = "v5.1.0", features = ["wasm"] }
```

`bones-develop add` writes that line into an existing crate, pinned to the newest tag. Distributed by git tag, not crates.io; [docs/architecture/structure.md](docs/architecture/structure.md#how-each-one-is-obtained) says what a tag promises. Opt-in modules cover what a desktop application needs around the engine: single instance, self-update, desktop registration, OS access.

### 3. Extend the engine with native modules

When you need a capability the sandbox cannot reach — a device, a native library, an OS service — or code your application calls on a hot path, write a native module in Rust and inject it with `.module(...)`. It joins the same bus and can define its own message vocabulary, which extensions then reach like any other. [docs/design/extensions.md](docs/design/extensions.md#extension-or-native-module) says when to choose a module over an extension. [custom-engine](examples/embedding/custom-engine/README.md) is the worked example.

## Building the engine

A [release](https://github.com/an-dr/bones/releases) is a tag and its notes; it carries no binaries ([ADR-046](docs/adr/ADR-046-releases-publish-source-not-binary-archives.md)). `bones-develop` builds the engine at a tag and caches it in `~/.bones` ([ADR-047](docs/adr/ADR-047-bones-develop-installs-engines-by-tag.md)); a project's commands do this on first use, and you can do it ahead:

```sh
bones-develop engine install v5.1.0 --web   # or without --web for the plain build
```

It needs `git`, a C compiler, and CMake, and on Linux the packages `cargo xtask linux-packages` prints; [docs/contributing/building.md](docs/contributing/building.md) has the details. Without `bones-develop`, clone the tag with `--recursive` and run `cargo xtask dist [--features web]`: `dist/` then holds the engine, `bones-develop`, an empty `extensions/` folder, the ABI (`wit/`), the `bones-user` agent plugin, a sample `bones.toml` with every default spelled out, the licence, and third-party notices; a zip of it lands beside the repository root. Builds differ by platform and by whether they include [web panels](docs/examples/web-app.md) — HTML interfaces for extensions — which need the operating system's web view at runtime. CI builds each of these with `bones-develop engine install` on every push:

| Build | Web panels | Your machine needs |
| --- | --- | --- |
| `bones-<version>-windows-x64-web.zip` | ✅ | Windows 10 or 11 — WebView2 is part of the OS |
| `bones-<version>-windows-arm64-web.zip` | ✅ | Windows 10 or 11 on ARM |
| `bones-<version>-linux-x64.zip` | — | An X11 or Wayland desktop with ALSA — standard on desktop distributions |
| `bones-<version>-linux-x64-web.zip` | ✅ | The same, plus `libwebkit2gtk-4.1` and GTK 3 |
| `bones-<version>-linux-arm64.zip` | — | As linux-x64, on ARM64 |
| `bones-<version>-linux-arm64-web.zip` | ✅ | As linux-x64-web, on ARM64 |

**Which Linux build?** Take `-web` if your extensions open web panels and you can install webkit2gtk (`sudo apt install libwebkit2gtk-4.1-0` on Debian and Ubuntu). A `-web` build will not start at all where that library is missing; the plain build has no such dependency, and refuses `web = true` in `bones.toml` with an error instead.

## Two version lines

Deliberately independent ([ADR-029](docs/adr/ADR-029-the-two-version-lines-are-the-two-public-surfaces.md)). An extension outlives the engine build that loaded it and may not be written in Rust, so one number cannot promise both audiences.

| Line | What it covers | Moves when |
| --- | --- | --- |
| **engine** — `bones`, `bones-kernel` | the Rust API an embedder links | the library surface changes |
| **ABI** — `bones:extension`, `bones-messages`, `bones-wasm-sdk` | the contract a `.wasm` extension is built against | the guest contract changes |

An extension author in Rust pins the ABI line, not the engine line:

```toml
[dependencies]
bones-wasm-sdk = { git = "https://github.com/an-dr/bones", tag = "abi-v1.3.0" }
```

See [CHANGELOG.md](CHANGELOG.md) for what has moved.

## Platform support

| Platform | Status |
| --- | --- |
| Windows x64 and ARM64 | **Supported.** Tested in CI on every push and pull request, web panels included; released as archives |
| Linux x64 and ARM64 | **Supported.** Tested in CI on every push and pull request; released with and without web panels |
| Android | Planned — see [docs/roadmap.md](docs/roadmap.md) |
| macOS | Not built or tested. The engine is written to be portable and the SDL and wry backends are cross-platform; reports are welcome |

## Building from source

```sh
git clone --recurse-submodules https://github.com/an-dr/bones
cargo xtask doctor   # what is missing, and where to get it
cargo xtask test     # fixtures, gates, and every test
cargo run -p bones   # run the engine you just built
```

It needs a Rust toolchain and a C compiler with CMake, since the kernel infrastructure builds SDL3 from source — plus, on Linux, the development packages `cargo xtask linux-packages` lists. Nothing is installed for you. [docs/contributing/building.md](docs/contributing/building.md) has every command; [docs/contributing/testing.md](docs/contributing/testing.md) what the suite gates.

## Projects using bones

| Project | What it is | Screenshot |
| --- | --- | --- |
| [commits](https://github.com/an-dr/commits) | A desktop Git client. Embeds bones and runs its Git Graph view in a wry web panel | <img src="https://raw.githubusercontent.com/an-dr/commits/main/docs/README/screenshot.jpg" alt="Commits browsing a repository with branches, a commit graph, and changed files" width="320"> |
| [crossWall](https://github.com/an-dr/cross-wall) | A cross-platform wallpaper manager that syncs across devices. Embeds bones as its engine | <img src="https://raw.githubusercontent.com/an-dr/cross-wall/main/docs/media/library.png" alt="The crossWall Library showing wallpapers as a gallery" width="320"> |
| [DevPanel](https://github.com/an-dr/dev-panel) | A desktop dashboard for your git repositories: see which need a pull, push, or commit and fix them in one click. Built on bones | <img src="https://raw.githubusercontent.com/an-dr/dev-panel/main/docs/images/overview.png" alt="DevPanel listing tracked repositories with their branch and sync state" width="320"> |
| [artificial-will-game-v2](https://github.com/an-dr/artificial-will-game-v2) | A game about a robot named Will. Embeds bones and ships its gameplay as extensions | <img src="docs/media/artificial-will-game.png" alt="Will, a TV-head robot, among breakable boxes on Level One, with the lives, level, XP, and coins HUD" width="320"> |
| [copper](https://github.com/an-dr-vibe/an-dr-copper) | A manifest-first automation host for AI-generated extensions. Embeds bones for its settings UI and tray | |
| [Cozy Tools](https://github.com/an-dr/cozy-tools) | Desktop tools for Windows and Linux written as Lua scripts you edit and reload, starting with a tiling window manager. Runs them on bones' Lua host | <img src="https://raw.githubusercontent.com/an-dr/cozy-tools/dev/docs/media/tools-window.png" alt="The Cozy Tools window with the tiler asking for its permissions" width="320"> |

Built something on bones? Add the badge to your README, and open a pull request to list it here:

[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones)

```markdown
[![Powered by bones](https://img.shields.io/badge/powered%20by-bones-e8e2d4?labelColor=2b2b2b)](https://github.com/an-dr/bones)
```

## Documentation

Start at [docs/index.md](docs/index.md) — the architecture, detailed designs, decisions (ADRs), and worked examples. The short version:

- [docs/architecture/](docs/architecture/index.md) — the system: parts, structure, messaging, upgrading.
- [docs/architecture/structure.md](docs/architecture/structure.md) — what lives where and what may depend on what.
- [docs/adr/](docs/adr/) — why the design is the way it is.
- [docs/roadmap.md](docs/roadmap.md) — what comes next.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test, and land a change, and [docs/contributing/releasing.md](docs/contributing/releasing.md) for cutting a release — pushing a `v*` tag is the whole of it.

## Built with AI

This project is developed openly with AI agents, at [AI Level 3](https://ai-level.dev/level-3). The base agent policy — flows, roles, and skills — lives in [an-dr/agents](https://github.com/an-dr/agents); [AGENTS.md](AGENTS.md) holds the rules specific to this repository.

Commits are authored by the person who reviewed and committed them. CI rejects any commit that credits an AI tool as a co-author: the tool is no more an author than the editor or the compiler.

## License

MIT — see [LICENSE](LICENSE).
