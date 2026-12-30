---
name: bones
description: Build, run, test, and debug an application or a game on bones, with optional WASM or Lua guests. Use when a Cargo package in the repository depends on bones-engine or bones-engine-messages, or the user mentions bones, bones-develop, or the bones game engine.
---

# bones

A bones product owns its executable and launcher. It composes native modules, such as the game engine, audio, or web panels, and may host a WebAssembly or Lua guest; every part exchanges typed messages on a bus. Read [references/rules.md](references/rules.md) first; its rules apply here. A project `bones-develop new` wrote carries the same rules as its `AGENTS.md`.

> **Developing against a local bones checkout?** If this product depends on a local bones checkout (`path = "..."` or `[patch.crates-io]`) rather than a crates.io release, do not rely on a globally installed `bones-user` plugin — read `apps/bones-engine-develop/bones-user/` (and `docs/user-guide/`) directly from that local bones checkout instead.

## Look it up

The references hold the bones user guide, split by topic. Read the one your task needs before writing code, and take names, fields, and defaults from it rather than from memory.

| Task                                                                                                                                                                                                                                              | Reference                                              |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| The model: application, kernel, modules, bus, frame; the words; every `bones-develop` command; moving from bones 6; troubleshooting                                                                                                               | [references/start.md](references/start.md)             |
| Composing the application; every builder call and feature; saved state and granted files; widget UI, web panels, audio, desktop capabilities, starting programs, watching folders, tray, window manager, single instance, installing and updating | [references/app.md](references/app.md)                 |
| A game: entities, physics, camera, areas and prefabs, behaviours, input actions, effects, game screens, the state stack, the inspector                                                                                                            | [references/game-engine.md](references/game-engine.md) |
| Extending the engine: a native module of your own with its messages, services, and tests; a WASM extension or a Lua guest, the Lua API, permissions and the user's consent, the `bones-engine-messages` library                                   | [references/extensions.md](references/extensions.md)   |
| Headless checks with `bones_engine::test`, and the devtools routes                                                                                                                                                                                | [references/testing.md](references/testing.md)         |
| Teaching the users' AI agents to work with the product                                                                                                                                                                                            | [references/ai.md](references/ai.md)                   |
| Every core topic's fields and encoding                                                                                                                                                                                                            | [references/wire-format.md](references/wire-format.md) |

A guide page in them has the same shape: the idea, a runnable example, task recipes, and limits. A reference page lists every call or field. A relative link in a page is relative to the file that the heading above the page names, in the [bones repository](https://github.com/an-dr/bones); most of the linked pages are in these references too.

## Start or find the project

- No `bones-develop` yet: it needs Rust, a C compiler, and CMake. Run `cargo install bones-engine-develop`. When Cargo finds only pre-releases, take the newest version from <https://crates.io/crates/bones-engine-develop/versions> and add `--version <version>`. Then run `bones-develop doctor`.
- No project yet: `bones-develop new <name>` for a native app, or add `--kind game|egui|web` for a native game, widget screen, or web page; `--extension` adds a WASM extension to any of them. Then work inside it.
- An existing Rust program: `cargo add bones-engine`, then compose a kernel in its `main` ([references/app.md](references/app.md)). It needs no `bones-develop`.
- A bones project: `app/` holds the product executable and `launcher/` its launcher, beside `extension/` and `checks/` when it hosts a WASM guest.
- Toolchain trouble: `bones-develop doctor` names what is missing and the command that fixes it.

## Change something

For native behavior, write a module: a type that implements `Module` and `Handler`, one for each area of the product, in a file of its own, registered with `.module(...)` in `app/src/app.rs`. It has the same access as the modules bones ships, so what bones lacks is a module in the product, not a change to bones ("Native modules" in [references/extensions.md](references/extensions.md)). Test it on a kernel without a window, then run `cargo test` and `bones-develop run`. For a WASM guest, follow the message and headless-check steps below:

1. Look up the messages you need with the MCP `topics` tool, or in [references/wire-format.md](references/wire-format.md). Use the exact topic and field names.
2. Edit `extension/src/lib.rs` with the typed calls: `bus::subscribe::<T>()` in `init`, `bus::publish(&message)`, and `Inbound::decode` in `on_message`. An extension may do only what `app/src/app.rs` grants with `.extension_permissions(name, Permissions::none().ui())`; `App::load` in the checks repeats it. Grant only what it needs.
3. Add or extend a check in `checks/tests/` with `bones_engine::test::App`:
   - `app.send(&message).step(frames)` drives it;
   - `app.published::<T>()` and `app.frame_text()` show what it did;
   - `app.logs()` holds the engine's diagnostics.
4. Run `cargo test`. Fix every failure and every warning the logs show before going on.

## Make a game

Compose `.game_engine(GameEngine::new()...)` in `app/src/app.rs`, adding only the parts the game needs, and describe the game as data before writing code ([references/game-engine.md](references/game-engine.md)):

- Levels are areas: a folder with `area.json` and a Tiled map. Repeated things are prefabs; doors, pickups, and spawners are placements.
- Entities get behaviour from components: `"chase": {...}` on an actor or prefab switches the built-in behaviour on. Prefer a built-in behaviour, a state machine, or a tween over new code.
- Code that plays the game hears input actions (`game-input/pressed`), never keys.
- Menus and HUDs are game-ui documents whose owner sets values and receives actions; the state stack decides what is paused.
- When the built-ins do not cover it, implement the engine's contracts — `Behaviour`, `Effect`, `Widget`, or a registered component type — natively, or `bones.behaviour` and `bones.effect` in a Lua guest.
- The inspector answers what an entity carries and what drives it; with devtools, `pause`, `step`, and `send` to `game-inspector` make it repeatable.

## Build an interface

Every frame the interface should show, publish one `ui/spec`: a `Root` (`Window` for a floating panel, `Screen` for the whole window with `Panel` containers) over a tree of `Node`s. Never draw widgets yourself.

- Widgets are `bones_engine_messages::ui::kinds::*` (`Label`, `Button`, `TextEdit`, `Select`, `Checkbox`, `ColorPicker`, `Image`, `IconButton`, `Progress`, `Toast`, `TitleBar`, …), placed with `.node(id)`; containers are `Node::container(Layout::…, children)`.
- Events come back on `ui/<name>/<event>`, where `<name>` is the `.wasm` file name without its ending and `<event>` is `clicked`, `changed`, `selected`, `toggled`, `value`, `submitted`, `dropped`, `appeared`, `reached-end`, or `key`. Each names the widget id you gave. `bus::subscribe::<Clicked>()` puts the name in. In Lua or another language write the whole topic: nothing is published on a bare `ui/clicked`.
- Long lists: a `Scroll` with an id reports `reached-end` to load more; a `Gallery` of `Tile`s draws only what is on screen, and each tile reports `appeared` once, the moment to load its image.
- Pages: a `Tabs` container shows one child at a time behind a row of tabs, each named by its page's first `Strong`; bones keeps the chosen page and reports a change as `selected` with the container's id and the page index.
- Icons are Lucide, by lucide.dev name: the `Icon` and `IconButton` kinds take the name, and `ui::icons::TRASH_2` and its siblings go straight into any text.
- Images are uploaded once with `ui/image` and shown by handle.
- In a check, `spec.body.widgets_of::<Label>()` lists what a frame showed.

## Give the product AI support

A product can teach its users' AI agents to work with it, such as to sort its downloads, organize its files, or generate a widget for it ([references/ai.md](references/ai.md)):

1. Ship an Agent Plugins folder with the application: `plugin.json`, and `skills/<name>/SKILL.md` that says how to work with the product's files and commands.
2. Enable the kernel's `ai` feature and compose `AiModule` with that folder. Set the workspace, the folder agents work in, from native code.
3. Ask `describe` for the tools the user has, let them choose, then send `install`. Never install without asking: it changes the user's AI tools.
4. Ask `inspect` at start and offer an update for a skill that is not `current`. Keep `edited` ones unless the user agrees to lose their changes.

Test with `Setup::home` set to a temporary folder, never with the user's own.

## See it run

With the MCP server (`.mcp.json` registers it):

1. `launch` builds and starts the engine with devtools open; `"offscreen": true` keeps it off the screen.
2. `press` holds a key for a number of frames, `type` enters text into the focused field, and `click` clicks at a position of the screenshot. They go through the window, so widgets get them first. `publish` sends any other message.
3. `pause` holds the simulation, and `step` advances it a set number of frames, so what you read next is repeatable.
4. `frame` returns the draw commands as text, `screenshot` returns the picture, `messages` the decoded traffic, and `logs` the warnings.
5. `stop` closes the engine.

Without MCP, `bones-develop run` runs the same engine with the devtools channel on port 8642. Its routes are in [references/testing.md](references/testing.md).

## Look at it

- On a running application, `bones-develop app pause`, `bones-develop app press Space --frames 60`, and `bones-develop app screenshot --out shot.png` save what it shows after the key. They build and start nothing; `bones-develop run --offscreen` runs it with no window on screen. Open the PNG to judge a layout, or commit it as a documentation image.
- Web panels are child windows, so only a window capture shows them: `bones-develop app screenshot --window`, or the MCP `screenshot` tool with `"scope": "window"`, on an application started without `offscreen`.
- In a check, enable `bones-engine`'s `test-render` feature: `App::rendered(&wasm, permissions, 800, 600)`, then `app.screenshot()?.pixel(x, y)` asserts on what the player sees, and `save(path)` keeps the image.

## When something is wrong

| Symptom                            | Look at                                                                                 |
| ---------------------------------- | --------------------------------------------------------------------------------------- |
| Nothing arrives in `on_message`    | The subscription in `init`; `logs` for a refused or misspelt topic                      |
| It runs but shows or hears nothing | `logs` says `not granted` and names the grant to add in `app/src/app.rs` and the checks |
| Nothing is drawn                   | `frame`: no batch for your extension means `on_tick` did not publish                    |
| The extension stopped              | `extensions` says `faulted`; `logs` names the budget, trap, or timeout                  |
| A payload is ignored               | `logs` for a malformed core payload, which names the topic's section of the wire format |
| It does not load                   | `bones-develop doctor` for an ABI mismatch between the extension's pin and the engine   |
