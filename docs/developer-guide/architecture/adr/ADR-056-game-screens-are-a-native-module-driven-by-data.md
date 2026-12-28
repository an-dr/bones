# ADR-056: Game screens are a native module driven by data

Superseded in part by [ADR-064](ADR-064-game-engine-systems-saves-screens-states-and-inspection.md).

## Problem

bones has two ways to draw an interface, and neither fits a game. The `ui` module is egui, built for application UI: desktop widgets, the desktop's look (ADR-049). `gfx/*` draws a game's scene, but a menu built from it has to place every rectangle and glyph itself. [ADR-055](ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md) removed the guest game UI toolkit of [ADR-025](archived/ADR-025-game-ui-is-a-theme-free-guest-toolkit.md) and left nothing in its place.

A game that ships menus, a HUD, and dialogs needs what established engines give it: screens that stack, input that goes to the top screen, keyboard, mouse, and gamepad focus navigation, values bound into text, and styling shared across screens. It needs them from any owner, whether native code, a Rust guest, or a Lua script.

## Decision

Game screens are a native module behind the kernel's opt-in `game-ui` feature, part of the game engine (ADR-059) as `GameEngine::ui`.

- **Screens are data.** A screen is a JSON document: a tree of nodes laid out as CSS flexbox (taffy), with a theme, named styles, bindings, and actions as strings. Text is laid out with the font's real metrics (fontdue). The same document format is a Rust type, with a generated JSON Schema.
- **A bus contract, not a library.** Owners show, replace, and hide screens and set the values they bind over `game-ui/show`, `hide`, and `set`. The module answers with `game-ui/action` and publishes `game-ui/frame`, a text dump of what is on screen, whenever it changes. The topics are typed messages in `wit/wire-format.json`; only the document body and list values are JSON.
- **The sender owns the screen.** Only the owner hides or updates a screen. Actions name the owner and the screen, and the module removes an extension's screens when it stops or faults.
- **One stack.** Screens draw bottom to top by layer, then by when they were shown. Input goes to the top screen that has a focusable button or a Back action, so a HUD never steals a menu's keys.
- **Drawn through the draw-target.** The module shares the renderer's `draw-target` (ADR-031) and draws glyph and rectangle meshes above the gfx scene, like `ui`. `DrawTarget::share` gives every consumer a handle with its own texture namespace, so the two modules draw together.
- **The UI keeps the canvas's scale and fills the window.** It is scaled uniformly by how much the logical canvas would grow to fit the window, and laid out on the window size divided by that scale.

## Rationale

- **Data first** is how game UI is built where it scales: Unity's UI Toolkit (UXML and USS), Unreal's UMG assets, Godot's scenes, and web-based game UI layers. A screen described as data is written and checked without running the game, by people and by agents, and a layout language can later compile to the same model.
- **A module rather than a guest library** gives one owner for what must be shared: the stack, input routing between screens, fonts, and the glyph atlas. A library compiled into each guest duplicates all of them and leaves layering to convention. The bus contract also serves every kind of owner the same way.
- **The draw-target rather than `gfx/*`** keeps the wire format unchanged and puts the UI where application UI already is, above the scene, with a screen-space path the renderer already owns. A `screen_space` flag on `gfx/draw-sprite` was tried first and dropped, because it was a breaking change to every guest for something only one module needs.
- **Strings for actions** keep documents free of code: the owner gives them meaning, and an unknown action is visible in the frame dump instead of failing to compile.

## Consequences

- An application that wants game screens enables `game-ui` and registers one module; an extension shows a screen with one message.
- A headless engine runs the module too: screens take input and `game-ui/frame` reports them, so tests and agents drive menus without a window.
- Images registered by the game cannot be drawn yet: the draw-target reaches its own textures, not the renderer's sprites. Image nodes need a way to share sprites with draw-target consumers.
- Glyphs are rasterised at the UI's logical size and scaled, so text on a window much larger than the canvas is soft. Rasterising at the window's scale is follow-up work.
- Animation, scrolling, text input, and localisation are not part of the document model yet.

## Rejected alternatives

- **The egui `ui` module with a game theme.** Its widgets, focus, and layout follow desktop conventions, and its look follows the desktop (ADR-049). Restyling it into a game UI fights the toolkit.
- **A guest library per extension** (the first version of this work). Simple and engine-agnostic, but each guest repeats fonts, atlases, and input, and nothing arbitrates between two guests' screens.
- **Typed messages for the whole document.** A binary encoding of the node tree would add a large, changing schema to the ABI for no gain over JSON, which the document already is.
