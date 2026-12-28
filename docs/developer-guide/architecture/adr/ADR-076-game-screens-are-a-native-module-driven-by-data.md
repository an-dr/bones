# ADR-076: Game screens are a native module driven by data

Supersedes [ADR-056](archived/ADR-056-game-screens-are-a-native-module-driven-by-data.md); with [ADR-072](ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md), [ADR-074](ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), [ADR-075](ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), and [ADR-077](ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md), supersedes [ADR-060](archived/ADR-060-game-engine-parts-for-input-effects-and-world-state.md) and [ADR-064](archived/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md).

## Problem

The `ui` module is egui with the desktop's look, and `gfx/*` places every rectangle by hand. A game needs what engines give it: screens that stack, input that goes to the top one, focus by keyboard, mouse, and gamepad, values bound into text, and shared styling, for any owner, native, Rust guest, or Lua script.

## Decision

- **Screens are data.** A screen is a JSON document: nodes laid out as flexbox, with a theme, named styles, bindings, scrolling, text inputs, transitions, string tables per language, and actions as strings. The format is a Rust type with a generated JSON Schema.
- **A bus contract, not a library.** Owners show, replace, hide, and set values over `game-ui/*`. The part answers with actions and publishes a text dump of what is on screen whenever it changes, also on a headless kernel. Only the document body and list values are JSON; the topics are typed.
- **The sender owns the screen.** Only the owner hides or updates it, and an extension's screens go when it stops or faults.
- **One stack.** Screens draw by layer, then by when they were shown. Input goes to the top screen with something to focus or a Back action, so a HUD never takes a menu's keys.
- **Drawn through the `draw-target`** ([ADR-031](ADR-031-native-modules-reach-each-other-only-through-services.md)), above the scene. Each consumer has its own texture namespace, so `ui` and `game-ui` draw together. An owner gives its screens images by name, uploaded as the part's own textures.
- **The canvas scales uniformly and fills the window.**
- **A game registers widgets of its own** in Rust, named in documents like built-in nodes.

## Rationale

- Unity's UI Toolkit, Unreal's UMG, and Godot's scenes describe screens as data, which people and agents write and check without running the game.
- One module owns what must be shared: the stack, input routing, fonts, and the glyph atlas. A library in each guest duplicates them and leaves layering to convention.
- The draw-target leaves the wire format unchanged and puts game screens where application UI already is.
- Strings for actions keep documents free of code, and an unknown one shows in the dump.
- Textures of its own keep the part independent of the renderer's sprite cache.

## Rejected alternatives

- **egui with a game theme.** Its widgets, focus, and look follow the desktop ([ADR-049](ADR-049-the-ui-module-follows-the-desktop-look.md)).
- **A guest library per extension.** Nothing arbitrates between two guests' screens.
- **Typed messages for the whole document.** A large changing schema in the ABI, for no gain over JSON.
- **A `screen_space` flag on `gfx/draw-sprite`.** It broke every guest for something one module needs.
- **Images through the renderer's sprite cache.** The draw-target cannot sample it.
