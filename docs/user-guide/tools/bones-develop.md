# bones-develop

This page shows how to create, run, and package a product with `bones-develop`, and how to add bones to a program you already have.

**Install:** `cargo install bones-engine-develop` · **All commands:** [reference](../reference/bones-develop.md)

## The idea

`bones-develop` writes a project that is an ordinary Cargo workspace and entirely yours. Your application is a normal Rust program with a `main` function, and bones is a dependency of it. The tool then takes over what Cargo alone does not do: rebuild and restart while you edit, build the parts that go together, and look at the running application.

Nothing ties you to the tool. A project builds with `cargo build`, and bones works without `bones-develop`.

## Try it

You need Rust, a C compiler, and CMake.

```sh
cargo install bones-engine-develop
bones-develop doctor
```

While bones 7 is a pre-release, add `--version <version>` with the newest from [crates.io](https://crates.io/crates/bones-engine-develop/versions). `doctor` names what is missing on your machine and how to install it. Then:

```sh
bones-develop new pong --kind game
cd pong
bones-develop watch
```

A window opens. Change something in `extension/src/lib.rs` and save: the running game shows it.

## How to

### Choose what to start from

| `--kind` | You get                                                                |
| -------- | ---------------------------------------------------------------------- |
| `app`    | a native application with a window and widgets; the default            |
| `game`   | the same with a WASM extension that draws, and tests for it            |
| `egui`   | the same with a WASM extension that shows widgets, and tests for it    |
| `web`    | the same with a WASM extension that shows a web page, and tests for it |

The last three need `rustup target add wasm32-wasip2`. To write the game itself as native code, start from `app` and follow [the game engine](../game-engine/index.md).

### Find your way in the project

`app/src/app.rs` says what the application is made of: this is where you add modules. `app/src/main.rs` holds its name and its command line. `launcher/` holds the small program that users start, and seldom changes. The [reference](../reference/bones-develop.md#project-files) lists every file.

### Test

```sh
cargo test
```

In the kinds with an extension this also runs the built extension [without a window](testing.md).

### Take a picture

```sh
bones-develop screenshot --press Space --frames 30 --out jump.png
```

It runs the application in memory, presses the key, lets 30 frames pass, and saves the picture. No display is needed.

### Build and install it

```sh
bones-develop build
dist/pong-app --install
```

`dist/` holds the release build of everything. `--install` copies the whole folder of the application into `~/.pong` for the current user. The launcher `~/.pong/pong` then starts the newest installed version. It is not on the `PATH`; [registering](../app/deployment.md#install-and-register) puts the application into the desktop's list.

`build` empties nothing you add and copies nothing it does not know: put the areas, sounds, or Lua guests your application reads into `dist/` yourself before you install or archive it. Before you offer updates, choose where your releases come from: [installing and updating](../app/deployment.md).

### Let an AI agent work on it

A new project has an `AGENTS.md` and registers the tool's MCP server in `.mcp.json`, so an agent can start the application, send input, and look at the result. To also give it this guide as a skill:

```sh
bones-develop plugin install            # in the current folder
bones-develop plugin install --global   # in every AI tool on this machine
```

`plugin status` shows what is installed, and `plugin remove` takes it out. Copies you edited stay unless you add `--overwrite`.

### Add bones to a program you have

You do not need a new project:

```sh
cargo add bones-engine
```

While only pre-releases exist, Cargo adds the newest one. Then build a kernel in your `main` as [composing an application](../app/composing.md) shows. `watch`, `build`, and `screenshot` expect the packages of a generated project; `mcp` and `doctor` are useful without them.

### Update

Install `bones-develop` again with the same command. In a project, change the versions of the bones packages in `Cargo.toml`; the [changelog](../../../CHANGELOG.md) says what to adapt. A project from bones 6 or older follows [Move to bones 7](migrate-to-7.md).

## Limits

- `watch` restarts the application when its own source changes, so the state in memory is lost. Only extensions are replaced while it runs.
- `build` builds for the machine it runs on.
- The tool does not publish a release for you.

## Go deeper

- [Devtools](devtools.md): the channel that `watch`, `screenshot`, and `mcp` use.
- [Developer tools design](../../developer-guide/design/developer-tools.md): how the tool works.
