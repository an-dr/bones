# User guide

This guide teaches you to build an application, a tool, or a game on **bones**. To change **bones** itself, read the [developer guide](../developer-guide/index.md).

## Start here

Five commands take you from nothing to a finished product:

```sh
cargo install bones-engine-develop
bones-develop new pong
cd pong
bones-develop run
bones-develop build
```

While **bones** 7 is a pre-release, the first one needs a version: `cargo install bones-engine-develop --version <version>`, with the newest from [crates.io](https://crates.io/crates/bones-engine-develop/versions).

1. [bones-develop](bones-develop/index.md) explains the commands, the project they create, and how to add **bones** to a program you already have.
2. [Concepts](concepts.md) introduces the few ideas that every other page relies on.
3. [Composing an application](app/composing.md) shows how to choose parts and put them together.
4. [Native modules](extensions/modules.md) shows how to write a part of your own, which is where your application's code goes.

Then follow the section for what you are building. Every page has the same shape: the idea, something to try, short recipes, and its limits. A word you do not know is in the [glossary](glossary.md).

## Make a game

Start with the overview, which shows how the parts fit and which ones a game needs.

| Page                                    | Read it to                                                                          |
| --------------------------------------- | ----------------------------------------------------------------------------------- |
| [The game engine](game-engine/index.md) | see how the parts fit, and run a first game                                         |
| [Game core](game-engine/game-core.md)   | create entities, move them, and work with physics, cameras, and tile maps           |
| [Areas](game-engine/area.md)            | write levels as data, with doors, pickups, spawners, and save slots                 |
| [Behaviours](game-engine/behaviours.md) | give characters health, combat, movement, and state machines, or a rule of your own |
| [Input](game-engine/input.md)           | name actions instead of keys, and let players rebind them                           |
| [Effects](game-engine/effects.md)       | add flashes, shakes, particles, and effects of your own                             |
| [Game UI](game-engine/game-ui.md)       | build menus, a heads-up display, and settings screens                               |
| [States](game-engine/states.md)         | move between title, play, and pause                                                 |
| [Inspector](game-engine/inspector.md)   | look inside a running game                                                          |

## Make a desktop application

| Page                                                | Read it to                                                          |
| --------------------------------------------------- | ------------------------------------------------------------------- |
| [Composing an application](app/composing.md)        | choose features and modules, and write a log file                   |
| [Saved state and files](app/saved-state.md)         | keep data between runs, and let extensions read a folder            |
| [Widget UI](app/ui.md)                              | build screens and panels from ready widgets                         |
| [Web panels](app/web.md)                            | use HTML, and exchange data with the page                           |
| [Drawing and input](app/drawing-and-input.md)       | draw pictures, shapes, and text, and read keys, mouse, and gamepads |
| [Audio](app/audio.md)                               | play effects and music, and let the user set volumes                |
| [Desktop capabilities](app/os.md)                   | use the clipboard, the browser, file dialogs, and the network       |
| [Programs and folders](app/programs-and-folders.md) | start other programs, and notice changed files                      |
| [Tray icon](app/tray.md)                            | stay reachable while the window is closed                           |
| [Single instance](app/single-instance.md)           | keep one running copy                                               |
| [Window manager](app/window-manager.md)             | list and move other windows, and register global hotkeys            |
| [Installing and updating](app/deployment.md)        | ship the application and keep it current                            |

## Extend the engine

What **bones** does not have, you add in one of three ways: a native module that is compiled in, a WebAssembly extension, or a Lua script.

| Page                                               | Read it to                                                                |
| -------------------------------------------------- | ------------------------------------------------------------------------- |
| [Extend the engine](extensions/index.md)           | choose between a module, a WASM extension, and a Lua guest                |
| [Native modules](extensions/modules.md)            | add an ability in Rust, with the same access as the parts **bones** ships |
| [WASM extensions](extensions/wasm.md)              | write a sandboxed component in Rust, TypeScript, or another language      |
| [Lua guests](extensions/lua.md)                    | write an extension as a script                                            |
| [Permissions](extensions/permissions.md)           | limit what an extension may do, and ask the user                          |
| [Notes with widgets](extensions/egui-app.md)       | follow one click through an extension                                     |
| [Dashboard with a web page](extensions/web-app.md) | follow two extensions and a page that work together                       |

## Test, debug, and work with AI agents

| Page                                           | Read it to                                                |
| ---------------------------------------------- | --------------------------------------------------------- |
| [Troubleshooting](troubleshooting.md)          | find the cause of a problem                               |
| [Testing an extension](tools/testing.md)       | test the real file without a window                       |
| [Devtools](tools/devtools.md)                  | drive a running application from outside                  |
| [AI support](ai/setup.md)                      | teach your users' AI agents to work with your application |
| [AI support from TypeScript](ai/typescript.md) | do the same from Node.js or a VS Code extension           |

## Come from an older version

[Move to **bones** 7](tools/migrate-to-7.md) lists every renamed package and path, and what to do with a project that has no `app/` folder yet.

## Look something up

- [Glossary](glossary.md): what a word means in these pages.
- [bones-develop commands](bones-develop/commands.md), [the files of a project](bones-develop/project.md), and [MCP tools](bones-develop/mcp.md).
- [Kernel builder](reference/kernel-builder.md): every builder call and every feature.
- [Lua API](reference/lua-api.md), [devtools routes](reference/devtools-api.md), and [AI requests](reference/ai-requests.md).
- [Area format](reference/area-format.md), [screen format](reference/screen-format.md), and [behaviours](reference/behaviours.md): the data a game is made of.
- [Wire format](../../crates/bones-engine-messages/wit/docs/wire-format.md): the fields of every message.
- [Extension contract](../../crates/bones-engine-messages/wit/extension.wit): the calls between a WebAssembly extension and its host.
- [bones-engine on docs.rs](https://docs.rs/bones-engine): the Rust API, with the feature each item needs.
