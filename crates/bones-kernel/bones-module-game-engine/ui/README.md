# bones-game-engine-ui

Game screens as data: menus, HUDs, and dialogs described as documents, laid out with flexbox, drawn above the gfx scene, and driven by keyboard, mouse, or gamepad ([ADR-056](../../../../docs/adr/ADR-056-game-screens-are-a-native-module-driven-by-data.md)).

A screen is a **document**: a tree of nodes in JSON. Its owner sets named **values** (`player.lives = 3`) and receives **actions** (`"start"`, `"level:2"`). It never writes coordinates and never draws.

## Quick start

Add it to the [game engine](../README.md), after the window (kernel feature `game-ui`):

```rust
use bones_kernel::game_engine::GameEngine;

Kernel::new().window("My game", 800, 600).game_engine(GameEngine::new().ui()).run()?;
```

Any extension or module then shows a screen and handles its actions:

```rust
use bones_messages::game_ui::{Action, Set, Show, Value};
use bones_messages::guest::bus;

const PAUSE: &str = r#"{
  "back": "resume",
  "root": {
    "type": "column", "align_items": "center", "justify": "center",
    "width": "100%", "height": "100%", "gap": 12,
    "children": [
      { "type": "label", "text": "PAUSED  {lives} lives", "size": 40 },
      { "type": "button", "text": "Resume", "action": "resume" },
      { "type": "button", "text": "Quit", "action": "quit" }
    ]
  }
}"#;

// in init:
bus::subscribe::<Action>();
bus::publish(&Show { screen: "pause", document: PAUSE });
bus::publish(&Set { screen: "pause", name: "lives", value: Value::Number(3.0) });

// in on_message, for game-ui/action:
let action = Action::decode(payload)?;
if action.owner == MY_NAME && action.screen == "pause" {
    match action.action { "resume" => {}, "quit" => {}, _ => {} }
}
```

## Topics

| Topic            | From   | What it does                                                                                                                 |
| ---------------- | ------ | ---------------------------------------------------------------------------------------------------------------------------- |
| `game-ui/show`   | owner  | Shows a screen under a name, or replaces its document. The sender owns it.                                                   |
| `game-ui/hide`   | owner  | Removes one of the sender's screens.                                                                                         |
| `game-ui/image`  | owner  | Gives the sender's screens a PNG image by name; sending a name again replaces it.                                            |
| `game-ui/set`    | owner  | Sets a bound value: bool, number, text, or a list of records as a JSON array. A value may be set before the screen is shown. |
| `game-ui/action` | module | A button was activated, or Back pressed, on a screen; names the owner and the screen.                                        |
| `game-ui/frame`  | module | Every shown screen's layout dump, bottom first, whenever it changes.                                                         |

- Screens stack by their document's `layer`, then by when they were shown. Input goes to the top screen that has a focusable button or a `back` action.
- An extension's screens are removed when it stops or faults.
- Without a window, screens still take input and `game-ui/frame` reports them, so headless runs and tests read the screen the same way.
- The UI keeps the logical canvas's scale and fills the window: a wider window gives the layout more width, not stretched text.

## Document

```json
{
  "theme": { "...": "optional, see Theme" },
  "styles": { "name": { "...": "reusable style fields" } },
  "back": "action sent by Escape / gamepad B, optional",
  "layer": 200,
  "root": { "type": "column", "children": [] }
}
```

- `root` is laid out against the whole canvas. A document without one is theme-only, for sharing (see [Theme](#theme)).
- `layer` is the `gfx` layer everything is drawn on (default `200`). Nodes are painted in tree order within it, so a child always draws over its parent.
- `back` names the action that Back (`Escape`, gamepad B) sends from anywhere on the screen.

The JSON Schema for documents is `bones_game_engine_ui::schema_json()`. Write it to a file and point an editor or validator at it.

## Nodes

Every node has `"type"` and any of the [common fields](#common-fields).

| Type     | Fields                           | What it is                                                                                                                   |
| -------- | -------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `column` | `children`                       | Children top to bottom                                                                                                       |
| `row`    | `children`                       | Children left to right                                                                                                       |
| `stack`  | `children`                       | Children on top of each other, each filling the stack. Use for backgrounds and overlays.                                     |
| `label`  | `text`                           | Text. Supports [bindings](#bindings).                                                                                        |
| `button` | `text`, `action`, `disabled`     | Focusable; sends `action` when activated                                                                                     |
| `bar`    | `value`, `max`, `fill`           | Progress or health bar; `fill` is the filled part's colour                                                                   |
| `slider` | `value`, `max`, `fill`, `action` | A focusable bar: left and right move it by a tenth, a click sets it, and it sends `action:value`, such as `volume:music:0.7` |
| `image`  | `image`, `src`                   | An image the owner sent with `game-ui/image`, optionally a source rectangle `[x, y, w, h]`                                   |
| `spacer` | —                                | Empty space. Give it `grow: 1` to push siblings apart.                                                                       |
| `list`   | `items`, `template`, `direction` | Repeats `template` for every record of the list value `items` (`"column"` or `"row"`)                                        |

### Common fields

Layout follows CSS flexbox (implemented by [taffy](https://github.com/DioxusLabs/taffy)). Sizes are pixels in the logical canvas, a percentage string (`"50%"`), or `"auto"`.

| Field                                                                   | Values                                                                                                 | Default                      |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ---------------------------- |
| `id`                                                                    | string; names the node in `layout_dump` and for `ui.focus(id)`                                         | —                            |
| `class`                                                                 | name of an entry in `styles`, applied before the node's own fields                                     | —                            |
| `visible`                                                               | `true`, `false`, or a binding name holding a bool                                                      | `true`                       |
| `width`, `height`, `min_width`, `min_height`, `max_width`, `max_height` | size                                                                                                   | `auto`                       |
| `padding`, `margin`                                                     | `n`, `[vertical, horizontal]`, or `[top, right, bottom, left]`                                         | `0`                          |
| `gap`                                                                   | pixels between children                                                                                | `0`                          |
| `grow`, `shrink`                                                        | flex factors                                                                                           | `0`, `1`                     |
| `align_items`                                                           | `start`, `center`, `end`, `stretch`                                                                    | `stretch`                    |
| `align_self`                                                            | same, for this node in its parent                                                                      | parent's                     |
| `justify`                                                               | `start`, `center`, `end`, `space_between`, `space_around`, `space_evenly`                              | `start`                      |
| `position`                                                              | `relative`, `absolute` (taken out of the flow, placed by `left`/`top`/`right`/`bottom`)                | `relative`                   |
| `left`, `top`, `right`, `bottom`                                        | size                                                                                                   | —                            |
| `background`                                                            | colour                                                                                                 | none                         |
| `border_color`, `border_width`                                          | colour, pixels                                                                                         | none, `0`                    |
| `color`                                                                 | text colour                                                                                            | theme `text`                 |
| `size`                                                                  | text size in pixels                                                                                    | theme `text_size`            |
| `font`                                                                  | name of a loaded font                                                                                  | `default`                    |
| `text_align`                                                            | `left`, `center`, `right`                                                                              | `left` (`center` in buttons) |
| `focused`, `pressed`, `disabled_style`                                  | object with `background`, `border_color`, `border_width`, `color`; replaces those fields in that state | —                            |

Colours are `"#rrggbb"`, `"#rrggbbaa"`, or the name of a theme colour.

## Theme

```json
"theme": {
  "colors": { "panel": "#081018e0", "accent": "#68dae8", "text": "#ffffff" },
  "text_size": 18,
  "button": { "background": "panel", "padding": [8, 16], "focused": { "background": "accent" } }
}
```

- `colors` names colours used anywhere in the document.
- `text` and `text_size` are the defaults for every text.
- `button`, `label`, and `bar` are default styles for every node of that type, applied before `class` and the node's own fields.
- Screens share a theme through a theme-only document, one without a `root`. Show it like a screen, for example as `theme`; it is not drawn. A document with `"extends": "theme"` takes the colours, settings, and `styles` it does not set itself from the owner's theme of that name, and follows it when it changes.
- Showing a new document under a screen's name replaces it; values stay, and focus returns to the first button.

## Bindings

The owner sets values with `game-ui/set`; the document refers to them by name.

```rust
bus::publish(&Set { screen: "hud", name: "player.lives", value: Value::Number(3.0) });
bus::publish(&Set { screen: "menu", name: "menu.can_resume", value: Value::Bool(false) });
bus::publish(&Set {
    screen: "settings",
    name: "settings.resolutions",
    value: Value::List(r#"[{ "label": "1280 x 720", "current": true }]"#),
});
```

| Where                         | Syntax                                                       | Example                            |
| ----------------------------- | ------------------------------------------------------------ | ---------------------------------- |
| Text (`text`)                 | `{name}` inside the string; `{{` and `}}` for literal braces | `"LIVES {player.lives}"`           |
| Numbers (`value`, `max`)      | a number, or a binding name                                  | `"value": "player.xp", "max": 100` |
| Bools (`visible`, `disabled`) | `true`, `false`, or a binding name                           | `"visible": "menu.can_resume"`     |
| Actions (`action`)            | `{name}` inside the string                                   | `"action": "resolution:{index}"`   |
| Inside a `list` template      | `{item.field}` and `{index}`                                 | `"text": "{item.label}"`           |

- A value can be set at any time, also before the screen is shown; the next frame shows it.
- A binding the owner never set renders as empty text, `0`, or `false`.

## Focus and actions

- Direction keys move focus to the nearest enabled, visible button in that direction. Hovering a button focuses it.
- Confirm activates the focused button, and the module publishes its action as `game-ui/action`.
- Back sends the document's `back` action.
- The first button gets focus when a screen is shown. Focus survives `game-ui/set`.
- Layout units are the logical canvas's pixels; see the window note under [Topics](#topics).

## Fonts and images

- A default font is embedded ([Hack](fonts/Hack-LICENSE.txt), MIT). With `Ui` directly, `ui.load_font("title", ttf_bytes)` adds another, and `"font": "title"` uses it; the module has no topic for fonts yet.
- Glyphs are rasterised into an atlas on first use ([fontdue](https://github.com/mooman219/fontdue)). Layout uses the font's real metrics, so text never overflows its measured box.
- An owner sends `game-ui/image` with a name and PNG bytes; every screen it shows can then use `"image": "coin"`. The module decodes the PNG once and uploads it as its own UI texture, because the draw-target cannot reach the renderer's sprites. An owner's images go when it stops.
- With `Ui` directly, `ui.register_image("coin", ImageInfo { sprite: 42, width: 16, height: 16 })` registers an image by size for layout and `diagnostics`.

## Localisation

Bind every visible string (`"text": "{t.start}"`) and set the values from the game's own string table for the chosen language. Switching language is setting the values again; layouts follow the new text widths.

## Checking a screen without the game

```rust
let dump = ui.layout_dump(800, 600);
assert!(dump.contains(r#"button "Resume" [action=resume] focused"#));
```

In a running game, `game-ui/frame` carries the same text for every shown screen, each after a `screen <owner>/<name>` line. `layout_dump` returns one line per visible node: its type, id, text, rectangle, state, and action. That lets tests, and agents, verify a screen headless. `ui.diagnostics()` lists unknown bindings, unknown classes or fonts, and unknown images.

## Input

- Keys: arrows and WASD move, Enter and Space confirm, Escape is Back.
- Gamepad: D-pad and left stick move, South (A) confirms, East (B) is Back.
- Mouse: hovering focuses a button, and a click activates the button under the pointer at both press and release.

## Using a screen without the module

`Ui` is one screen with no engine attached: `Ui::from_json`, `set`, `input`, `take_actions`, `paint`, and `layout_dump`. Tests use it to check a document headless, and the module runs one per shown screen.

## Not yet

Text rasterised at the window's scale, animation and transitions, rich text, text input, scrolling, a built-in string table, and a layout language. A layout language can compile to the same document model.
