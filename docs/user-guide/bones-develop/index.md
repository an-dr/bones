# bones-develop

This page shows how to create, run, and package a product with `bones-develop`, and how to add **bones** to a program you already have.

**Install:** `cargo install bones-engine-develop` · **All commands:** [reference](commands.md)

## The idea

`bones-develop` writes a project that is an ordinary Cargo workspace and entirely yours. Your application is a normal Rust program with a `main` function, and **bones** is a dependency of it. The tool then takes over what Cargo alone does not do: build the parts that go together, start them ready for inspection, and look at the running application.

Nothing ties you to the tool. A project builds with `cargo build`, and **bones** works without `bones-develop`.

## Try it

You need Rust, a C compiler, and CMake.

```sh
cargo install bones-engine-develop
bones-develop doctor
```

While **bones** 7 is a pre-release, add `--version <version>` with the newest from [crates.io](https://crates.io/crates/bones-engine-develop/versions). `doctor` names what is missing on your machine and how to install it. Then:

```sh
bones-develop new pong --kind game
cd pong
bones-develop run
```

A window opens with a square that the arrow keys move. Change `SPEED` in `app/src/game.rs`, close the window, and run it again: the square is faster.

## How to

### Choose what to start from

Every kind is a native application in Rust. All but the empty window come with a test for what they show:

| `--kind` | You get                                                                                              |
| -------- | ---------------------------------------------------------------------------------------------------- |
| `app`    | an empty window; the default                                                                         |
| `game`   | the [game engine](../game-engine/index.md) with a key table and a square to move, in `game.rs`       |
| `egui`   | a screen of [widgets](../app/ui.md) that counts clicks, in `screen.rs`                               |
| `web`    | a [web page](../app/web.md) that counts clicks, its logic in `page.rs` and its HTML in `page.html`   |

### Let others extend it

An application or a game needs no extension. Add one when code should run in a sandbox or be replaced while the application runs, such as plugins by your users:

```sh
rustup target add wasm32-wasip2
bones-develop new pong --kind game --extension
```

`--extension` works with every kind. It adds `extension/`, a starter [WASM extension](../extensions/wasm.md), `checks/` with its tests, and the calls in `app.rs` that load it.

### Find your way in the project

`app/src/app.rs` says what the application is made of: this is where you add modules. `app/src/main.rs` holds its name and its command line. `launcher/` holds the small program that users start, and seldom changes. The [reference](project.md) lists every file.

### Test

```sh
cargo test
```

With `--extension` this also runs the built extension [without a window](../tools/testing.md).

### Look into the running application

While the application runs, a second terminal can work on it as a debugger does: hold it, press a key, let an exact number of frames pass, and look.

```sh
bones-develop app pause
bones-develop app press Right --frames 30
bones-develop app screenshot --out moved.png
bones-develop app messages game-core/
bones-develop app resume
```

In an application with widgets, `click` and `type` fill in a form:

```sh
bones-develop app click 120 80
bones-develop app type "Buy milk"
bones-develop app press Return
```

Each command does one thing to the application that is running, and none of them builds or starts it. So you can join at any moment. Inside the project they find the port that `run` used; for an application you started yourself with [devtools](../tools/devtools.md) on, name the port: `bones-develop app 9000 pause`, or once `bones-develop app default 9000`. On a machine without a display, start it with `bones-develop run --offscreen`.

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
bones-develop ai-plugin install            # in the current folder
bones-develop ai-plugin install --global   # in every AI tool on this machine
```

`ai-plugin status` shows what is installed, and `ai-plugin remove` takes it out. Copies you edited stay unless you add `--overwrite`.

### Add bones to a program you have

You do not need a new project:

```sh
cargo add bones-engine
```

While only pre-releases exist, Cargo adds the newest one. Then build a kernel in your `main` as [composing an application](../app/composing.md) shows. `run` and `build` expect the packages of a generated project; the other commands work without them, and those for a running application need [devtools](../tools/devtools.md).

### Update

Install `bones-develop` again with the same command. In a project, change the versions of the **bones** packages in `Cargo.toml`; the [changelog](../../../CHANGELOG.md) says what to adapt. A project from **bones** 6 or older follows [Move to **bones** 7](../tools/migrate-to-7.md).

## Limits

- Nothing is rebuilt by itself. A change in the application needs a new `run`, and the state in memory is lost; only [extensions](../extensions/wasm.md) are replaced while it runs, with `build --extension`.
- `build` builds for the machine it runs on.
- The tool does not publish a release for you.

## Go deeper

- [Commands](commands.md), [the files of a project](project.md), and [MCP tools](mcp.md).
- [Devtools](../tools/devtools.md): the channel that `mcp` and the commands for a running application use.
- [Developer tools design](../../developer-guide/design/developer-tools.md): how the tool works.
