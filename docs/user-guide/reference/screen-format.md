# Screen format

This page lists every field of a screen document, the JSON that describes a menu or a heads-up display for [game UI](../game-engine/game-ui.md).

The JSON Schema [`game-engine-ui.schema.json`](../../../schemas/game-engine-ui.schema.json) holds the same format, nodes and styles included, for an editor that checks while you type. `bones_engine::game_engine::ui::schema_json()` returns it in code.

## Document

<!-- generated: schema schemas/game-engine-ui.schema.json -->

| Field     | Type                              | Meaning                                                                                                                    |
| --------- | --------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `back`    | string                            | The action Back (Escape, gamepad B) sends from anywhere on the screen.                                                     |
| `enter`   | Transition                        | How the screen arrives when shown.                                                                                         |
| `exit`    | Transition                        | How the screen leaves when hidden.                                                                                         |
| `extends` | string                            | The name of a theme-only document the same owner showed, whose theme and styles this document inherits where it sets none. |
| `layer`   | integer, default `200`            | Which screen is above which: a higher one is drawn on top. All screens are above the game's own drawing.                   |
| `root`    | Node, default `{"type":"column"}` | The node laid out against the whole canvas; empty when unset, as in a theme-only document.                                 |
| `styles`  | name → Style                      | Reusable styles, applied to a node by its `class`.                                                                         |
| `theme`   | Theme, default `{"colors":{}}`    | Named colours, default text settings, and default styles per node type.                                                    |

<!-- /generated -->

## Transition

<!-- generated: schema schemas/game-engine-ui.schema.json#Transition -->

| Field      | Type                               | Meaning                                  |
| ---------- | ---------------------------------- | ---------------------------------------- |
| `alpha`    | number, default `0`                | Opacity at the far end, `0` to `1`.      |
| `duration` | number, required                   | Seconds it takes.                        |
| `offset`   | [number, number], default `[0, 0]` | Offset at the far end, in canvas pixels. |

<!-- /generated -->

## Nodes

| Type     | Fields                           | What it is                                                                                           |
| -------- | -------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `column` | `children`                       | children top to bottom                                                                               |
| `row`    | `children`                       | children left to right                                                                               |
| `stack`  | `children`                       | children on top of each other, each filling it: backgrounds and overlays                             |
| `label`  | `text`                           | text, with bindings; wraps between words and at `\n` to fit its width                                |
| `button` | `text`, `action`, `disabled`     | focusable; sends `action` when activated                                                             |
| `bar`    | `value`, `max`, `fill`           | a progress or health bar                                                                             |
| `slider` | `value`, `max`, `fill`, `action` | a focusable bar; left and right move it by a tenth, a click sets it; sends `action:value`            |
| `input`  | `value`, `text`, `max`, `action` | a line the player types into; `text` shows while empty; `max` characters (`32`); sends `action:text` |
| `scroll` | `children`                       | children in a viewport that scrolls with the wheel and follows focus; give it a height               |
| `image`  | `image`, `src`                   | an image the owner sent with `game-ui/image`, optionally a source rectangle `[x, y, w, h]`           |
| `spacer` | —                                | empty space; `grow: 1` pushes siblings apart                                                         |
| `list`   | `items`, `template`, `direction` | repeats `template` for every record of a list value                                                  |

## Common fields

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

## Bindings

| Where                         | Syntax                                               | Example                            |
| ----------------------------- | ---------------------------------------------------- | ---------------------------------- |
| text                          | `{name}` inside the string; `{{` and `}}` for braces | `"LIVES {player.lives}"`           |
| numbers (`value`, `max`)      | a number, or a binding name                          | `"value": "player.xp", "max": 100` |
| bools (`visible`, `disabled`) | `true`, `false`, or a binding name                   | `"visible": "menu.can_resume"`     |
| actions                       | `{name}` inside the string                           | `"action": "resolution:{index}"`   |
| translated strings            | `{@key}` inside text or an action                    | `"{@start}"`                       |
| inside a `list` template      | `{item.field}` and `{index}`                         | `"text": "{item.label}"`           |

A value can be set before its screen is shown. One never set shows as empty text, `0`, or `false`.
