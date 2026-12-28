# Game UI

Menus, HUDs, and dialogs described as JSON documents. You say *what* a screen holds — a column of buttons, a health bar bound to `player.hp` — and game-ui lays it out with flexbox, draws it above the game, and drives it with keyboard, mouse, or gamepad. You never write coordinates and never draw.

**Kernel feature:** `game-ui` · **Builder:** `GameEngine::new().ui()` · **Examples:** [`settings.rs`](../../../crates/bones-engine/examples/settings.rs), [`quests.rs`](../../../crates/bones-engine/examples/quests.rs), [`slots.rs`](../../../crates/bones-engine/examples/slots.rs)

## The idea

A screen has three parts, and the split is what keeps game code small:

- The **document** — a tree of nodes in JSON: `column`, `row`, `label`, `button`, `bar`, `slider`, `list`. It describes layout and look, and can live in a file.
- **Values** your code sets by name — `player.lives = 3` — which the document shows through **bindings** like `"LIVES {player.lives}"`.
- **Actions** the screen sends back when a button is activated — `"start"`, `"level:2"`.

```mermaid
flowchart LR
    owner["your code"] -- "game-ui/show document" --> ui["game-ui"]
    owner -- "game-ui/set value" --> ui
    ui -- "game-ui/action" --> owner
```

The code that shows a screen **owns** it: the screen's actions name it as their owner, and its screens disappear when it stops. Screens stack, and input goes to the top one.

game-ui is separate from the desktop [widget UI](../app/ui.md), which draws tool windows in the desktop's look. game-ui is for screens that belong to the game's own art.

## Try it

The settings example is a sound settings screen with three sliders:

```sh
cargo run -p bones-engine --example settings --features audio,game-ui,devtools
```

Arrow keys move between the sliders, left and right change them, and the volumes persist to the next run. The document is the whole look:

```json
{
  "theme": {"colors": {"back": "#101822", "accent": "#68dae8", "track": "#2a3a4c"}, "text_size": 28},
  "styles": {"slider": {"width": 360, "height": 24, "background": "track"}},
  "root": {"type": "column", "width": "100%", "height": "100%", "background": "back",
           "align_items": "center", "justify": "center", "gap": 12, "children": [
      {"type": "label", "text": "Sound", "size": 44},
      {"type": "label", "text": "Music"},
      {"type": "slider", "class": "slider", "fill": "accent", "value": "music", "action": "volume:music"}
  ]}
}
```

The code does three things: it shows the document, it sets each slider's value when audio announces a volume, and when a slider sends `volume:music:0.7`, it tells audio. Read the example's `handle` function: that is the whole pattern every screen follows.

## How to

### Show a screen and handle its buttons

<!-- generated: snippet examples/guide/guest/src/game_ui.rs#show -->

```rust
use bones_engine_messages::game_ui::{Action, Set, Show, Value};

bus::subscribe::<Action>();
bus::publish(&Show {
    screen: "pause",
    document: PAUSE,
});
bus::publish(&Set {
    screen: "pause",
    name: "lives",
    value: Value::Number(3.0),
});

// in on_message, for game-ui/action:
if let Ok(action) = Action::decode(payload) {
    if action.owner == MY_NAME && action.screen == "pause" {
        match action.action {
            "resume" => {}
            "quit" => {}
            _ => {}
        }
    }
}
```

<!-- /generated -->

where `PAUSE` is:

```json
{
  "back": "resume",
  "root": {
    "type": "column", "align_items": "center", "justify": "center",
    "width": "100%", "height": "100%", "gap": 12,
    "children": [
      {"type": "label", "text": "PAUSED  {lives} lives", "size": 40},
      {"type": "button", "text": "Resume", "action": "resume"},
      {"type": "button", "text": "Quit", "action": "quit"}
    ]
  }
}
```

`back` is the action Escape or the gamepad's B sends from anywhere on the screen. `game-ui/hide` removes it.

### Show a list

Set a list value as a JSON array of records, and repeat a template for each:

<!-- generated: snippet examples/guide/guest/src/game_ui.rs#list -->

```rust
bus::publish(&Set {
    screen: "quests",
    name: "quests",
    value: Value::List(r#"[{"title": "Find the key"}, {"title": "Open the gate"}]"#),
});
```

<!-- /generated -->

```json
{"type": "list", "items": "quests", "template": {"type": "button", "text": "{item.title}", "action": "open:{index}"}}
```

Put it in a `scroll` with a height when it can grow past the screen.

### Let the player type

An `input` node edits a value; confirming sends `action:typed text`. The [quests example](../../../crates/bones-engine/examples/quests.rs) has a name entry:

```json
{"type": "input", "value": "player.name", "text": "Your name", "max": 16, "action": "name"}
```

### Share a theme between screens

Show a document with no `root` under a name such as `theme`; it is not drawn. Other documents write `"extends": "theme"` and take its colours, settings, and styles, and follow it when it changes.

### Translate the game

Send each language's strings with `game-ui/strings`, such as `en` and `{"start": "Start", "lives": "Lives: {lives}"}`, and write `{@start}` in documents. `game-ui/language` switches every screen at once, and layouts follow the new text widths. A key missing from a language falls back to `en`.

### Animate a screen in and out

`"enter": {"duration": 0.2, "offset": [0, 40]}` slides and fades the screen in; `exit` does the reverse when it is hidden. A leaving screen takes no input.

### Add a node type of your own

A minimap or a radial gauge is a `Widget`: it measures itself and draws with fills, text, and images inside its own box.

<!-- generated: snippet examples/guide/app/src/game_ui.rs#gauge -->

```rust
use bones_engine::game_engine::ui::{Canvas, Rect, Widget};

struct Gauge;

impl Widget for Gauge {
    fn measure(&self, _params: &serde_json::Value) -> (f32, f32) {
        (100.0, 12.0)
    }

    fn draw(&self, params: &serde_json::Value, canvas: &mut Canvas<'_, '_>) {
        let full = params["value"]
            .as_str()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        canvas.fill(Rect::new(0, 0, full, canvas.height()), "accent");
    }
}
```

<!-- /generated -->

Register it by name:

<!-- generated: snippet examples/guide/app/src/game_ui.rs#register -->

```rust
let engine = GameEngine::new().ui().widget("gauge", Gauge)?;
```

<!-- /generated -->

A document then writes `{"type": "gauge", "params": {"value": "{hp}"}}`; strings in `params` take bindings. With an `action` the widget is focusable like a button.

### Check a screen in a test

Every shown screen's layout is published as text on `game-ui/frame`, one line per visible node with its type, text, rectangle, state, and action, so tests and agents read a screen headless:

<!-- generated: snippet examples/guide/app/src/game_ui.rs#test -->

```rust
use bones_engine::game_engine::ui::Ui;

#[test]
fn the_pause_menu_focuses_resume() {
    let mut ui = Ui::from_json(PAUSE).unwrap();
    let dump = ui.layout_dump(800, 600);
    assert!(dump.contains(r#"button "Resume" [action=resume] focused"#));
}
```

<!-- /generated -->

`Ui::from_json` builds one screen with no engine for such a test, and `ui.diagnostics()` lists unknown bindings, classes, fonts, and images.

## Reference

### Document

<!-- generated: schema schemas/game-engine-ui.schema.json -->

| Field     | Type                              | Meaning                                                                                                                    |
| --------- | --------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `back`    | string                            | The action Back (Escape, gamepad B) sends from anywhere on the screen.                                                     |
| `enter`   | Transition                        | How the screen arrives when shown.                                                                                         |
| `exit`    | Transition                        | How the screen leaves when hidden.                                                                                         |
| `extends` | string                            | The name of a theme-only document the same owner showed, whose theme and styles this document inherits where it sets none. |
| `layer`   | integer, default `200`            | The `gfx` layer everything is drawn on; nodes paint in tree order within it.                                               |
| `root`    | Node, default `{"type":"column"}` | The node laid out against the whole canvas; empty when unset, as in a theme-only document.                                 |
| `styles`  | name → Style                      | Reusable styles, applied to a node by its `class`.                                                                         |
| `theme`   | Theme, default `{"colors":{}}`    | Named colours, default text settings, and default styles per node type.                                                    |

<!-- /generated -->

[`schemas/game-engine-ui.schema.json`](../../../schemas/game-engine-ui.schema.json) is the whole format, nodes and styles included, as a JSON Schema for an editor or validator; `bones_engine::game_engine::ui::schema_json()` returns the same.

#### Transition

<!-- generated: schema schemas/game-engine-ui.schema.json#Transition -->

| Field      | Type                               | Meaning                                  |
| ---------- | ---------------------------------- | ---------------------------------------- |
| `alpha`    | number, default `0`                | Opacity at the far end, `0` to `1`.      |
| `duration` | number, required                   | Seconds it takes.                        |
| `offset`   | [number, number], default `[0, 0]` | Offset at the far end, in canvas pixels. |

<!-- /generated -->

### Nodes

| Type     | Fields                           | What it is                                                                                           |
| -------- | -------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `column` | `children`                       | children top to bottom                                                                               |
| `row`    | `children`                       | children left to right                                                                               |
| `stack`  | `children`                       | children on top of each other, each filling it: backgrounds and overlays                             |
| `label`  | `text`                           | text, with bindings                                                                                  |
| `button` | `text`, `action`, `disabled`     | focusable; sends `action` when activated                                                             |
| `bar`    | `value`, `max`, `fill`           | a progress or health bar                                                                             |
| `slider` | `value`, `max`, `fill`, `action` | a focusable bar; left and right move it by a tenth, a click sets it; sends `action:value`            |
| `input`  | `value`, `text`, `max`, `action` | a line the player types into; `text` shows while empty; `max` characters (`32`); sends `action:text` |
| `scroll` | `children`                       | children in a viewport that scrolls with the wheel and follows focus; give it a height               |
| `image`  | `image`, `src`                   | an image the owner sent with `game-ui/image`, optionally a source rectangle `[x, y, w, h]`           |
| `spacer` | —                                | empty space; `grow: 1` pushes siblings apart                                                         |
| `list`   | `items`, `template`, `direction` | repeats `template` for every record of a list value                                                  |

### Common fields

Layout follows CSS flexbox. Sizes are canvas pixels, a percentage string (`"50%"`), or `"auto"`. Colours are `"#rrggbb"`, `"#rrggbbaa"`, or a theme colour's name.

| Field                                                                   | Values                                                                    | Default     |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------- | ----------- |
| `id`                                                                    | names the node in the layout dump                                         | —           |
| `class`                                                                 | a style from `styles`, applied before the node's own fields               | —           |
| `visible`                                                               | `true`, `false`, or a binding holding a bool                              | `true`      |
| `width`, `height`, `min_width`, `min_height`, `max_width`, `max_height` | size                                                                      | `auto`      |
| `padding`, `margin`                                                     | `n`, `[vertical, horizontal]`, or `[top, right, bottom, left]`            | `0`         |
| `gap`                                                                   | pixels between children                                                   | `0`         |
| `grow`, `shrink`                                                        | flex factors                                                              | `0`, `1`    |
| `align_items`, `align_self`                                             | `start`, `center`, `end`, `stretch`                                       | `stretch`   |
| `justify`                                                               | `start`, `center`, `end`, `space_between`, `space_around`, `space_evenly` | `start`     |
| `position`                                                              | `relative`, or `absolute` placed by `left`, `top`, `right`, `bottom`      | `relative`  |
| `background`, `border_color`, `border_width`                            | colour, colour, pixels                                                    | none        |
| `color`, `size`, `font`, `text_align`                                   | text colour, size, a loaded font, `left` `center` `right`                 | the theme's |
| `focused`, `pressed`, `disabled_style`                                  | `background`, `border_color`, `border_width`, `color` for that state      | —           |

### Bindings

| Where                         | Syntax                                               | Example                            |
| ----------------------------- | ---------------------------------------------------- | ---------------------------------- |
| text                          | `{name}` inside the string; `{{` and `}}` for braces | `"LIVES {player.lives}"`           |
| numbers (`value`, `max`)      | a number, or a binding name                          | `"value": "player.xp", "max": 100` |
| bools (`visible`, `disabled`) | `true`, `false`, or a binding name                   | `"visible": "menu.can_resume"`     |
| actions                       | `{name}` inside the string                           | `"action": "resolution:{index}"`   |
| translated strings            | `{@key}` inside text or an action                    | `"{@start}"`                       |
| inside a `list` template      | `{item.field}` and `{index}`                         | `"text": "{item.label}"`           |

A value can be set before its screen is shown. One never set shows as empty text, `0`, or `false`.

### Input

| Device   | Moves focus       | Confirms     | Back     |
| -------- | ----------------- | ------------ | -------- |
| keyboard | arrows, WASD      | Enter, Space | Escape   |
| gamepad  | D-pad, left stick | South (A)    | East (B) |
| mouse    | hovering a button | click        | —        |

The first button is focused when a screen appears, and focus survives `game-ui/set`. While an `input` is focused, letters, digits, and Space type into it and Backspace erases. The wheel scrolls the `scroll` under the pointer.

### Topics

<!-- generated: topics game-ui/ -->

| Topic              | Fields                                                  | What it does                                                                                                                                      |
| ------------------ | ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `game-ui/show`     | `screen`, `document`                                    | Shows a screen, or replaces the document of a screen the sender already shows. The sender owns the screen.                                        |
| `game-ui/hide`     | `screen`                                                | Removes one of the sender's screens; hiding a screen that is not shown does nothing.                                                              |
| `game-ui/strings`  | `language`, `table`                                     | Gives the sender's screens their strings in one language; documents insert one with `{@key}`.                                                     |
| `game-ui/language` | `code`                                                  | Switches the language every screen shows its strings in.                                                                                          |
| `game-ui/image`    | `name`, `png_bytes`                                     | Gives the sender's screens an image by name, drawn by `image` nodes that name it; sending a name again replaces it.                               |
| `game-ui/set`      | `screen`, `name`, then one of: bool, number, text, list | Sets a value one of the sender's screens binds by name. It may arrive before the screen is shown.                                                 |
| `game-ui/action`   | `owner`, `screen`, `action`                             | A button was activated, or Back was pressed on a screen whose document names a `back` action. Owners keep the actions of the screens they showed. |
| `game-ui/frame`    | `text`                                                  | What is on screen, published whenever it changes: every shown screen's layout dump, bottom screen first.                                          |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->


## Limits

- Text is rasterised at the canvas's scale; an `input` has no visible cursor; scrolling is vertical only.
- No per-node animation, rich text, or layout language.
- The module has no topic for fonts: add one with `Ui::load_font` in native code.

## Go deeper

- Decisions: [ADR-056](../../developer-guide/architecture/adr/ADR-056-game-screens-are-a-native-module-driven-by-data.md) (screens as data), [ADR-064](../../developer-guide/architecture/adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md) (widgets, inputs, strings, transitions).
- [The module](../../../crates/bones-engine/src/modules/game_engine/ui/README.md) — working on game-ui: fonts, images, and the plain `Ui` type.
