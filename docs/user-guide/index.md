# User guide

For people who build an application, a tool, or a game on bones. If you are changing bones itself, read the [developer guide](../developer-guide/index.md).

Every module has one page here, and every page has the same shape: the idea in plain words, something to try, short recipes for common tasks, then the reference. Read the idea and try it once; come back to the recipes and the reference when you need them.

## Start here

1. [Concepts](concepts.md) — the application, the kernel and its modules, the bus, the frame, and extensions. Every other page assumes them.
2. [bones-develop](tools/bones-develop.md) — install the tools, create a project, run it.
3. [Composing an application](app/composing.md) — choose the modules your application needs.

Then follow the part that matches what you are building.

## Make a game

The game engine is a set of modules that cooperate in one frame. Start with its overview, which shows how the parts fit and which ones a given game needs.

| Page                                    | Covers                                                                       |
| --------------------------------------- | ---------------------------------------------------------------------------- |
| [The game engine](game-engine/index.md) | how the parts fit, a first game, choosing parts, a module of your own        |
| [Game core](game-engine/game-core.md)   | entities, physics, collision, camera, tilemaps                               |
| [Areas](game-engine/area.md)            | levels as data, prefabs, doors, pickups, spawners, flags, save slots         |
| [Gameplay](game-engine/gameplay.md)     | behaviours, enemies, state machines, tweens, characters, your own behaviours |
| [Input](game-engine/input.md)           | actions instead of keys, rebinding, gamepads                                 |
| [Effects](game-engine/effects.md)       | flashes, shakes, particles, your own effects                                 |
| [Game UI](game-engine/game-ui.md)       | menus, HUDs, settings screens, themes                                        |
| [States](game-engine/states.md)         | title, play, pause: the state stack                                          |
| [Inspector](game-engine/inspector.md)   | looking inside a running game in debug builds                                |

## Make a desktop application

| Page                                          | Covers                                                           |
| --------------------------------------------- | ---------------------------------------------------------------- |
| [Composing an application](app/composing.md)  | the builder, features, your own modules                          |
| [Drawing and input](app/drawing-and-input.md) | sprites, shapes, text, the camera; raw keys, mouse, and gamepads |
| [Widget UI](app/ui.md)                        | immediate-mode widgets, from native code or an extension         |
| [Web panels](app/web.md)                      | HTML interfaces in a webview, talking to your code               |
| [Audio](app/audio.md)                         | effects, music, volume buses, sounds in the world                |
| [Desktop capabilities](app/os.md)             | clipboard, browser, file dialogs, HTTPS fetch                    |
| [Tray icon](app/tray.md)                      | a menu in the notification area, keep running when closed        |
| [Window manager](app/window-manager.md)       | the desktop's windows, global hotkeys, overlays                  |
| [Single instance](app/single-instance.md)     | one running copy; later launches hand over their arguments       |
| [Installing and updating](app/deployment.md)  | install, register, self-update, roll back                        |

## Extend an application at run time

| Page                                  | Covers                                                     |
| ------------------------------------- | ---------------------------------------------------------- |
| [Extensions](extensions/index.md)     | what an extension is, and when to choose one over a module |
| [WASM extensions](extensions/wasm.md) | sandboxed components in Rust or TypeScript, hot-reloaded   |
| [Lua guests](extensions/lua.md)       | scripts edited while the application runs                  |
| [notes](extensions/egui-app.md)       | worked example: a widget extension, one interaction traced |
| [dashboard](extensions/web-app.md)    | worked example: a web-panel extension                      |

## Test and debug

| Page                                                                      | Covers                                                           |
| ------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| [Testing an extension](tools/testing.md)                                  | headless tests of the real `.wasm`, frame snapshots, screenshots |
| [Devtools](tools/devtools.md)                                             | drive a running application from outside, for checks and agents  |
| [bones-develop](tools/bones-develop.md)                                   | `dev`, `build`, `screenshot`, `upgrade`, `mcp`                   |
| [Move from bones 6 to bones 7](tools/migrate-to-7.md)                     | new package names, the launcher package, fewer default features  |
| [Migrate to application executables](tools/migrate-to-app-executables.md) | move an older stock-engine project to an application             |

## Work with AI agents

| Page                      | Covers                                                 |
| ------------------------- | ------------------------------------------------------ |
| [AI support](ai/setup.md) | teach your users' agents to work with your application |

## Reference

- [Glossary](glossary.md) — the words the rest of the documentation assumes.
- [Wire format](../../crates/bones-engine-messages/wit/docs/wire-format.md) — every core topic's fields.
- [Extension contract](../../crates/bones-engine-messages/wit/extension.wit) — the WIT world extensions implement.
- [bones-engine-messages](../../crates/bones-engine-messages/README.md) and [bones-engine](../../crates/bones-engine/README.md), with its [`test` feature](../../crates/bones-engine/src/test/README.md) — the libraries a product depends on directly.
