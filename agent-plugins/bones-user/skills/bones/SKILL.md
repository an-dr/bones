---
name: bones
description: Build, run, test, and debug an application on bones, with optional WASM or Lua guests. Use when the repository has bones.toml or an app/ package depending on bones-kernel, or the user mentions bones or bones-develop.
---

# bones

A bones product owns its executable and launcher. It may host a WebAssembly or Lua guest; a guest publishes and receives typed messages on a bus while the application composes native modules. Read [references/rules.md](references/rules.md) first; its rules apply here. [references/docs.md](references/docs.md) holds the tools' and the contract's full documentation in one file. A project `bones-develop new` wrote carries the same rules as its `AGENTS.md`.

## Start or find the project

- No project yet: `bones-develop new <name>` for a native app, or add `--kind game|egui|web` for a WASM starter, then work inside it.
- Existing project: `app/` contains the product executable and launcher, beside `extension/` and `checks/` when it hosts a WASM guest.
- Toolchain trouble: `bones-develop doctor` names what is missing and the command that fixes it.

## Change something

For native behavior, edit `app/src/app.rs` and add a focused check in the app package. Run `cargo test` and `bones-develop dev`. For a WASM guest, follow the message and headless-check steps below:

1. Look up the messages you need with the MCP `topics` tool, or in `wit/wire-format.json`. Use the exact topic and field names.
2. Edit `extension/src/lib.rs` with the typed calls: `bus::subscribe::<T>()` in `init`, `bus::publish(&message)`, and `Inbound::decode` in `on_message`.
3. Add or extend a check in `checks/tests/` with `bones_test::App`:
   - `app.send(&message).step(frames)` drives it;
   - `app.published::<T>()` and `app.frame_text()` show what it did;
   - `app.logs()` holds the engine's diagnostics.
4. Run `cargo test`. Fix every failure and every warning the logs show before going on.

## Build an interface

Every frame the interface should show, publish one `ui/spec`: a `Root` (`Window` for a floating panel, `Screen` for the whole window with `Panel` containers) over a tree of `Node`s. Never draw widgets yourself.

- Widgets are `bones_messages::ui::kinds::*` (`Label`, `Button`, `TextEdit`, `Select`, `Checkbox`, `ColorPicker`, `Image`, `IconButton`, `Progress`, `Toast`, `TitleBar`, …), placed with `.node(id)`; containers are `Node::container(Layout::…, children)`.
- Events come back as `ui/clicked`, `ui/changed`, `ui/selected`, `ui/toggled`, `ui/value`, `ui/submitted`, `ui/dropped`, `ui/appeared`, `ui/reached-end`, and `ui/key`, each naming the widget id you gave.
- Long lists: a `Scroll` with an id reports `ui/reached-end` to load more; a `Gallery` of `Tile`s draws only what is on screen, and each tile reports `ui/appeared` once, the moment to load its image.
- Pages: a `Tabs` container shows one child at a time behind a row of tabs, each named by its page's first `Strong`; bones keeps the chosen page and reports a change as `ui/selected` with the container's id and the page index.
- Icons are Lucide, by lucide.dev name: the `Icon` and `IconButton` kinds take the name, and `ui::icons::TRASH_2` and its siblings go straight into any text.
- Images are uploaded once with `ui/image` and shown by handle.
- In a check, `spec.body.widgets_of::<Label>()` lists what a frame showed.

## See it run

With the MCP server (`.mcp.json` registers it):

1. `launch` builds and starts the engine with devtools open; `"offscreen": true` keeps it off the screen.
2. `publish` sends input, such as `{"topic":"input/key-down","fields":{"key":"Left"}}`.
3. `pause` holds the simulation, and `step` advances it a set number of frames, so what you read next is repeatable.
4. `frame` returns the draw commands as text, `screenshot` returns the picture, `messages` the decoded traffic, and `logs` the warnings.
5. `stop` closes the engine.

Without MCP, `bones-develop dev` runs the same engine with the devtools channel on port 8642. Its routes are in the `bones-module-devtools` README.

## Look at it

- `bones-develop screenshot --press Space --frames 60 --out shot.png` saves a frame with no window on screen. Open the PNG to judge a layout, or commit it as a documentation image.
- Web panels are child windows, so only a window capture shows them: `bones-develop screenshot --window`, or the MCP `screenshot` tool with `"scope": "window"` on an engine `launch`ed without `offscreen`.
- In a check, enable `bones-test`'s `render` feature: `App::rendered(&wasm, 800, 600)`, then `app.screenshot()?.pixel(x, y)` asserts on what the player sees, and `save(path)` keeps the image.

## When something is wrong

| Symptom | Look at |
| --- | --- |
| Nothing arrives in `on_message` | The subscription in `init`; `logs` for a refused or misspelt topic |
| Nothing is drawn | `frame`: no batch for your extension means `on_tick` did not publish |
| The extension stopped | `extensions` says `faulted`; `logs` names the budget, trap, or timeout |
| A payload is ignored | `logs` for a malformed core payload, which names the topic's section of `wit/wire-format.md` |
| It does not load | `bones-develop doctor` for an ABI mismatch between the extension's pin and the engine |
