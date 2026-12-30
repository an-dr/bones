# Wire format

<!-- Generated from ../wire-format.json by `cargo wit update`. Do not edit. -->

This specification and [extension.wit](../extension.wit) are the two halves of the extension ABI: `extension.wit` defines the calls, this defines the bytes those calls carry on core-owned topics. It describes the ABI line of the `abi-v*` tag or build you took it from; `bones-engine-messages` and `extension.wit` carry the same version number.

Written so an extension author in any language can produce and consume core messages without reading Rust. The Rust implementation lives in `bones-engine-messages`; where the two ever disagree, the [conformance vectors](../vectors/README.md) decide, because both this specification and that crate are checked against them.

## Scope

The bus itself is untyped. A payload is a byte string, and an extension may put anything in one for topics it owns — bones neither inspects nor constrains those (ADR-016). What is specified here is only the set of topics bones itself defines, because those are the ones both sides must agree on.

So there are three kinds of traffic, and only the first is in scope:

- **Core-owned topics** — `core/*`, `window/*`, `input/*`, `gfx/*`, `renderer/*`, `ui/*`, `game-ui/*`, `game/*`, `game-behaviours/*`, `game-area/*`, `game-states/*`, `game-inspector/*`, `game-input/*`, `game-effects/*`, `audio/*`, `game-core/*`, `web/*`, `instance/*`, `tray/*`, `window-manager/*`, `os/*`, `deployment/*`, `ai/*`. Encoded exactly as below.
- **Direct sends to core endpoints** — `game-core`, `persistence`, `files`, `web`, `window-manager`. Their request and reply shapes are in [Direct-send endpoints](#direct-send-endpoints).
- **Everything else** — opaque application payloads between extensions. Not specified, deliberately.

## Versioning

This specification carries the **ABI version line**, not the engine's (ADR-092). It moves with this contract, not when the engine's Rust API changes. A changed encoding of an existing message or a removed core topic breaks every extension built against the previous version, so it is a new major version.

Adding a new core topic does not break a decoder that does not subscribe to it, and adding a new variant to a tagged union does not break a decoder that never receives one. Both are additive and do not force a major bump on their own. Removing or renumbering a tag does.

There is no version field in a payload. The version is established out of band, by the `bones:extension@<version>` import in the component itself: it is this version, and the host refuses a component built for another major version or a newer minor one. See [README.md](../README.md#changing-it) for the rule.

## Primitives

Every multi-byte number is **little-endian**, two's complement where signed. There is no alignment or padding anywhere: a field starts at the byte after the previous field ends.

| Type | Size | Encoding |
| --- | --- | --- |
| `u8` | 1 | unsigned byte |
| `u16` | 2 | unsigned, little-endian |
| `u32` | 4 | unsigned, little-endian |
| `i32` | 4 | signed two's complement, little-endian |
| `f32` | 4 | IEEE 754 binary32, little-endian |
| `bool` | 1 | `0` is false; **any non-zero byte is true**. Encoders write `1` |
| `str` | 2 + n | `u16` byte length, then that many bytes of UTF-8. Not NUL-terminated |
| `blob` | 4 + n | `u32` byte length, then that many raw bytes |
| `rest` | — | every remaining byte of the payload, raw. Only ever the final field |
| `str-rest` | — | every remaining byte, as UTF-8. Only ever the final field |

`str` and `blob` differ only in the width of their length prefix and whether the content is required to be UTF-8. A field is written as `str`/`blob` rather than `rest` precisely when something follows it.

A length prefix counts **bytes, not characters**. A `str` cannot exceed 65535 bytes and a `blob` cannot exceed 4294967295; an encoder that is handed more must fail rather than truncate.

## Framing

A payload is the concatenation of its fields, in the order the topic lists them. There is no envelope, no length prefix on the payload as a whole, no type tag, and no field names — the topic determines the shape completely.

Three rules make that unambiguous:

- **Fixed-shape messages must be consumed exactly.** If any byte remains after the last field, the payload is invalid (`trailing-bytes`). Decoders must check this rather than ignore the tail; it is what catches a version skew that happens to parse.
- **`rest` and `str-rest` may appear only as the final field**, and consume whatever is left, including nothing. A message whose only variable field is last uses `rest`; one with a variable field before another field uses `str` or `blob`.
- **A tagged union leads with a `u8` tag**, and the fields that follow depend on it. An unrecognised tag is invalid (`invalid-tag`), not skippable — a payload does not carry the length of its own variant, so a decoder that does not know the tag cannot find the end of it.

Counted sequences are a `u16` count followed by that many elements back to back, each encoded as its element shape says. There is no separator and no terminator.

## Decoding failures

Five failures are distinguishable, and an implementation should report them separately because they mean different things:

| Failure | Meaning |
| --- | --- |
| `truncated` | the payload ended before a field could be read in full |
| `trailing-bytes` | a fixed-shape payload had bytes left after its final field |
| `invalid-tag` | a tagged union carried a tag the contract does not define |
| `invalid-utf8` | a `str`, `str-rest`, or string field was not valid UTF-8 |
| `too-deep` | a nested structure exceeded its depth limit (a `ui/spec` tree deeper than 64) |

A malformed payload is dropped by the receiver, not reported back to the sender. The bus is at-most-once and has no negative acknowledgement (ADR-009).

The extension host checks every core-topic payload an extension publishes against this specification before delivering it. When one fails, it logs a warning naming the extension, the topic, the failure, the payload's length and leading bytes, and this specification's section for the topic. It warns once per extension and topic, so a malformed message published every frame produces one line. The payload is still delivered, and its receiver drops it as above.

## Core topics

### `core/tick`

Published by the engine each frame to `core/tick` subscribers (ADR-004).

| Field | Type | Meaning |
| --- | --- | --- |
| `dt` | `f32` | seconds since the previous tick |

### `core/phase`

Ordered game frame phase; tick runs during physics.

| Field | Type | Meaning |
| --- | --- | --- |
| `phase` | `u8` | `0` input, `1` pre-physics, `2` physics, `3` post-physics, `4` presentation |
| `dt` | `f32` | |

### `core/lifecycle`

Published by the engine when an extension's state changes.

| Field | Type | Meaning |
| --- | --- | --- |
| `event` | `u8` | what happened: `0` loaded, `1` faulted, `2` reloading, `3` reloaded, `4` stopped |
| `extension` | `str-rest` | the extension's host-stamped name |

### `core/extensions/load`, `core/extensions/unload`, `core/extensions/reload`

Runtime activation commands (ADR-024), honoured only from the sender the embedder authorised as the extension controller.

| Field | Type | Meaning |
| --- | --- | --- |
| `extension` | `str-rest` | catalog name to act on |

All three share one shape; the topic is the verb.

### `window/close-requested`

Published by the kernel when the application starts shutting down, before any module stops: the last moment to save.

Empty payload, zero bytes.

The topic is the whole message.

## `input/*`

### `input/key-down`, `input/key-up`

Published by the platform when a key goes down or up, unless a web panel or widget above the game took it.

| Field | Type | Meaning |
| --- | --- | --- |
| `key` | `str-rest` | key name, e.g. `"A"`, `"Space"`, `"Left"` |

`key` is SDL's name for the key, the same on every platform and layout-independent. Letters are upper case, `A` to `Z`, and digits are `0` to `9`. The arrows are `Left`, `Right`, `Up`, and `Down`. Other common names are `Space`, `Return`, `Escape`, `Backspace`, `Tab`, `Left Shift`, `Left Ctrl`, `F1` to `F12`, and `Keypad Enter`.

### `input/mouse-down`, `input/mouse-up`

Published by the platform when a mouse button goes down or up over the game.

| Field | Type | Meaning |
| --- | --- | --- |
| `button` | `u8` | platform button index; 1 is left |
| `x`, `y` | `f32` each | window coordinate |

### `input/mouse-move`

Published by the platform when the pointer moves over the game.

| Field | Type | Meaning |
| --- | --- | --- |
| `x`, `y` | `f32` each | window coordinate |
| `dx`, `dy` | `f32` each | movement since the previous event |

### `game-states/push`, `game-states/replace`, `game-states/reset`

Changes the game's state stack: puts a state on top, replaces the top one, or leaves them all for this one.

| Field | Type | Meaning |
| --- | --- | --- |
| `pauses` | `u8` | what the state pauses, as bits: 1 the world, 2 effects, 4 sound |
| `name` | `str-rest` | the state's name |

### `game-states/pop`

Removes the top state if it has this name; an empty name removes any.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `game-states/entered`, `game-states/exited`

A state joined or left the stack.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `game-states/changed`

The state stack after a change.

| Field | Type | Meaning |
| --- | --- | --- |
| `paused` | `u8` | what the stack pauses, as bits |
| `stack` | `str-rest` | the names bottom to top, one per line |

### `game-effects/pause`

Freezes or resumes every effect and particle where it is.

| Field | Type |
| --- | --- |
| `paused` | `bool` |

### `audio/pause`

Holds or resumes sound effects and voices; music plays on.

| Field | Type |
| --- | --- |
| `paused` | `bool` |

### `game-inspector/overlay`

Shows or hides the inspector's overlay describing the entity under the cursor.

| Field | Type |
| --- | --- |
| `on` | `bool` |

### `input/text`

Characters the player typed, as the keyboard layout and input method make them.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str-rest` | the typed characters |

### `input/mouse-wheel`

Published by the platform when the wheel or touchpad scrolls over the game.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | horizontal scroll |
| `y` | `f32` | vertical scroll |

### `input/gamepad-connected`, `input/gamepad-disconnected`

Published by the platform when a gamepad is connected or disconnected.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | gamepad instance id |

### `input/gamepad-button-down`, `input/gamepad-button-up`

Published by the platform when a gamepad button goes down or up.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | gamepad instance id |
| `button` | `str` | button name |

`button` is `str`, not `str-rest`, because the fixed-shape check still applies after it — a decoder must find no bytes beyond it.

### `input/gamepad-axis`

Published by the platform when a gamepad stick or trigger moves.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | gamepad instance id |
| `axis` | `str` | axis name |
| `value` | `f32` | normalised position |

## `gfx/*`

Draw commands an extension publishes and the renderer executes (ADR-002). Colors are four `u8` channels in `r`, `g`, `b`, `a` order, straight (non-premultiplied) alpha. `layer` is a `u8`; the renderer draws layers bottom-up and, within a layer, in arrival order.

### `gfx/clear`

Sets the colour the frame is cleared to.

| Field | Type | Meaning |
| --- | --- | --- |
| `r`, `g`, `b`, `a` | `u8` each | the color to clear to |

### `gfx/clear-draw-batch`

Replaces the sender's draws with an empty batch; everyone else's stay.

Empty payload, zero bytes.

### `gfx/load-sprite`

Decodes a PNG once and keeps it under an id for `gfx/draw-sprite`.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | sprite id this image is addressed by afterwards |
| `png_bytes` | `rest` | a PNG image |

### `gfx/draw-sprite`

Draws part of a loaded sprite, scaled, rotated, flipped, and tinted.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | a previously loaded sprite id |
| `dst_x`, `dst_y` | `i32` each | destination rectangle |
| `dst_w`, `dst_h` | `u32` each | destination rectangle |
| `src_x`, `src_y` | `i32` each | source rectangle within the sprite |
| `src_w`, `src_h` | `u32` each | source rectangle within the sprite |
| `layer` | `u8` | |
| `angle` | `f32` | rotation in degrees |
| `flip_h` | `bool` | |
| `flip_v` | `bool` | |
| `tint_r`, `tint_g`, `tint_b`, `tint_a` | `u8` each | tint color, multiplied into the image |

### `gfx/draw-rect`

Draws a rectangle, filled or outlined, in world or screen space.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `i32` | |
| `y` | `i32` | |
| `w` | `u32` | |
| `h` | `u32` | |
| `filled` | `bool` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |
| `screen_space` | `bool` | |

### `gfx/draw-line`

Draws a line in world space.

| Field | Type | Meaning |
| --- | --- | --- |
| `x1` | `i32` | |
| `y1` | `i32` | |
| `x2` | `i32` | |
| `y2` | `i32` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |

### `gfx/draw-circle`

Draws a circle, filled or outlined, in world space.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `i32` | |
| `y` | `i32` | |
| `radius` | `u32` | |
| `filled` | `bool` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |

### `gfx/draw-triangle`

Draws a triangle, filled or outlined, in world space.

| Field | Type | Meaning |
| --- | --- | --- |
| `x1` | `i32` | |
| `y1` | `i32` | |
| `x2` | `i32` | |
| `y2` | `i32` | |
| `x3` | `i32` | |
| `y3` | `i32` | |
| `filled` | `bool` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |

### `gfx/draw-text`

`text` comes **first** and is length-prefixed, because fixed fields follow it.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str` | |
| `x` | `i32` | |
| `y` | `i32` | |
| `size` | `u16` | point size |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |
| `screen_space` | `bool` | |
| `align` | `u8` | `0` left, `1` center, `2` right |

### `gfx/set-camera`

Sets the one camera every world-space draw goes through; kept until changed, and the last sender wins.

| Field | Type |
| --- | --- |
| `x` | `f32` |
| `y` | `f32` |
| `zoom` | `f32` |

### `gfx/set-view`

A viewport onto the world with its own camera; view 0 places the main one, and a zero width removes a view.

| Field | Type |
| --- | --- |
| `view` | `u8` |
| `x` | `u32` |
| `y` | `u32` |
| `w` | `u32` |
| `h` | `u32` |
| `camera_x` | `f32` |
| `camera_y` | `f32` |
| `zoom` | `f32` |

### `gfx/set-display`

Asks for a window size and fullscreen; `renderer/display-changed` reports what the system applied.

| Field | Type |
| --- | --- |
| `width` | `u32` |
| `height` | `u32` |
| `fullscreen` | `bool` |

## `renderer/*`

Published by the renderer, except `renderer/capture`, which asks it for an image.

### `renderer/display-changed`, `renderer/logical-canvas`

Published by the renderer: the window size after `gfx/set-display` (`display-changed`), or the fixed coordinate space every draw uses, announced when an extension loads (`logical-canvas`).

| Field | Type |
| --- | --- |
| `width` | `u32` |
| `height` | `u32` |

### `renderer/capture`

Asks the renderer for an image of the next frame it presents. Published to the renderer, unlike the rest of `renderer/*`.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the reply |
| `scope` | `u8` | what to capture: `0` canvas: what the renderer drew, `gfx/*` and egui; works everywhere, an offscreen window included, `1` window: the whole window once shown, web panels included; needs a visible window on Windows or X11 |

### `renderer/captured`

The reply to `renderer/capture`: for the canvas, published once that frame is drawn and before it is shown; for the window, once it is shown.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | the request this answers |
| `scope` | `u8` | what the image shows, as in `renderer/capture`; a window capture the platform cannot make is answered with the canvas |
| `width` | `u32` | image width in physical pixels; `0` when the capture failed |
| `height` | `u32` | image height in physical pixels; `0` when the capture failed |
| `png` | `rest` | the frame as a PNG file; empty when the capture failed |

## `ui/*`

Widget events are published to the extension that owns the widget, with its name in the topic: a click in `notes_demo` arrives on `ui/notes_demo/clicked`. The headings here leave the name out, `ui/clicked`, and so do the vectors and codecs. An extension learns its own name from the host call `name`. What an extension publishes itself, such as `ui/spec`, has no name in the topic.

### `ui/spec`

One owner's whole interface for one frame: a root and a widget tree, republished every frame it should be visible (ADR-082). Not publishing it this frame draws nothing of the owner's.

| Field | Type | Meaning |
| --- | --- | --- |
| `root` | root | |
| `body` | node | the tree; usually a container |

#### root

Where the tree is drawn.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | window | `title`: `str` — a floating panel's title; each owner may show one |
| 1 | screen | none |
| 2 | modal | `title`: `str` — a dialog above everything, dimming the window, until the owner stops showing it |

A `screen` is the whole window, held by one owner at a time; its direct children are usually `panel` containers. A second owner's `screen` is refused, and windows float above it.

#### node

A layout container or a widget; containers nest, at most 64 deep.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | container | `id`: `u32` — owner-assigned; the ui module keeps scroll position and similar state under it. `0` when unused; layout (below); `count`: `u16` — number of children that follow; `children`: `count` × node |
| 1 | widget | `kind`: `str` — the registered widget kind, e.g. `button`; `id`: `u32` — owner-assigned; events name it; `props`: `blob` — the kind's properties, encoded as that kind specifies below |

A widget names its kind rather than taking a tag, so adding a kind never changes this encoding. A kind the ui module has not registered is reported once by name and drawn as nothing. A tree nested deeper than 64 is malformed.

#### layout

How a container arranges its children.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | vertical | none |
| 1 | horizontal | none |
| 2 | centred | none |
| 3 | scroll | none |
| 4 | frame: a card, the look's faint fill with rounded corners; give it a `strong` first child as its title | none |
| 5 | grid | `columns`: `u16` — children per row |
| 6 | panel | `side`: `u8` — `0` top, `1` bottom, `2` left, `3` right, `4` central: what the other panels leave |
| 7 | draggable: its children drag as one, carrying this container's id | none |
| 8 | drop-target: highlights while a draggable hovers; a drop publishes `ui/dropped` | none |
| 9 | context-menu: the first child is drawn, the rest is the menu a right click opens | none |
| 10 | tooltip: the first child is drawn, the rest appears while the pointer rests on it | none |
| 11 | fade: top to bottom; when anything inside changes, the new content fades in and rises into place (not on first appearance) | none |
| 12 | tile: an uploaded image cover-cropped into the box, pulsing until it arrives; the children appear in a bar along the bottom on hover; a click elsewhere publishes `ui/clicked` with this id | `image`: `u32` — the owner's image handle; `width`, `height`: `u16` — in points; `badge`: `u32` — a Unicode code point shown top-right while not hovered, such as a Lucide glyph; `0` for none |
| 13 | stage: a full-window preview, the image fitted on a dark backdrop with the children in a bottom bar; close publishes `ui/clicked`, previous and next `ui/selected` with index 0 and 1, all with this id | `image`: `u32` — the owner's image handle; `previous`, `next`: `bool` |
| 14 | wrap: left to right, continuing on the next line when the width runs out | none |
| 15 | right-to-left: aligned to the right edge, the first child rightmost | none |
| 16 | submenu: inside a context-menu, named by its first child, a `label`; the others are its items | none |
| 17 | gallery: justified rows; children keep their shape (a tile's width and height give it), full rows fill the width, and only rows on screen are drawn | `row_height`: `u16` — the height rows aim for, in points; `gap`: `u16` — between items and rows, in points |
| 18 | tabs: pages behind a row of tabs; each child is a page whose `strong` or `label` first child names its tab; choosing one reports `ui/selected` with this id and the page index | none |
| 19 | labelled: a settings row, the first child as its caption on the left and the others aligned to the right edge | none |

#### label

`props` of kind `label`: static text, no events.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### text-edit

`props` of kind `text-edit`: a text field; an edit publishes `ui/changed` with the whole text, and Enter `ui/submitted` in a field of one line.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str` | |
| `hint` | `str` | shown while empty; empty for none |
| `disabled` | `bool` | |
| `focused` | `bool` | takes the keyboard focus |
| `error` | `str` | why the text is refused, shown below a red outline; empty while valid |
| `rows` | `u32` | 0 for one line; otherwise several lines, and at least this many high |
| `monospace` | `bool` | every character has one width |

#### button

`props` of kind `button`: a push button; a click publishes `ui/clicked`.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `disabled` | `bool` |

#### heading

`props` of kind `heading`: a section title.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### weak

`props` of kind `weak`: de-emphasised text.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### strong

`props` of kind `strong`: emphasised text.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### selectable

`props` of kind `selectable`: a label drawn as chosen or not; a click publishes `ui/clicked`.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `selected` | `bool` |

#### select

`props` of kind `select`: a drop-down of options; choosing one publishes `ui/selected`.

| Field | Type | Meaning |
| --- | --- | --- |
| `selected` | `u32` | index of the chosen option; `4294967295` when none is |
| `placeholder` | `str` | shown when none is chosen |
| `count` | `u16` | number of options |
| `options` | `count` × `str` | |

#### checkbox

`props` of kind `checkbox`: a labelled on/off box; a click publishes `ui/toggled`.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `checked` | `bool` |

#### slider

`props` of kind `slider`: a value between bounds, with an optional unit after it; a drag publishes `ui/value`.

| Field | Type | Meaning |
| --- | --- | --- |
| `value` | `f32` | |
| `min` | `f32` | |
| `max` | `f32` | |
| `suffix` | `str` | drawn after the value, such as a unit; empty for none |

#### color-picker

`props` of kind `color-picker`: a colour swatch that opens a picker; a change publishes `ui/changed` with the colour as `#rrggbb`, or `#rrggbbaa` when `alpha` is on.

| Field | Type | Meaning |
| --- | --- | --- |
| `color` | `str` | #rrggbb or #rrggbbaa |
| `alpha` | `bool` | offer an opacity slider as well |

#### separator

`props` of kind `separator`: a thin line; empty.

Empty payload, zero bytes.

#### hyperlink

`props` of kind `hyperlink`: a link the ui module opens in the system browser.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `url` | `str` |

#### spinner

`props` of kind `spinner`: a busy indicator; empty.

Empty payload, zero bytes.

#### space

`props` of kind `space`: empty room between neighbours.

| Field | Type | Meaning |
| --- | --- | --- |
| `amount` | `f32` | in points |

#### image

`props` of kind `image`: an image the owner uploaded with `ui/image`; a click publishes `ui/clicked` when the id is not `0`. A handle with no image draws an empty box of the same size.

| Field | Type | Meaning |
| --- | --- | --- |
| `handle` | `u32` | |
| `width` | `f32` | box width in points; `0` takes the image's own |
| `height` | `f32` | box height in points; `0` takes the image's own |
| `fit` | `u8` | `0` fill: stretched to the box, `1` cover: covers the box, the overflow cropped evenly, `2` contain: fits inside the box, centred |
| `corner` | `f32` | corner radius in points |

#### icon

`props` of kind `icon`: one bundled Lucide icon by its lucide.dev name, e.g. `trash-2`; a click publishes `ui/clicked` when the id is not `0`. An unknown name draws nothing.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | |
| `size` | `f32` | height in points; `0` takes the body text size |

#### empty-state

`props` of kind `empty-state`: a centred icon, title, and detail where a screen has nothing to show.

| Field | Type | Meaning |
| --- | --- | --- |
| `icon` | `str` | a lucide.dev name |
| `title` | `str` | |
| `detail` | `str` | |

#### progress

`props` of kind `progress`: a bar with an optional caption.

| Field | Type | Meaning |
| --- | --- | --- |
| `fraction` | `f32` | done, 0 to 1; negative for work of unknown length, drawn as a sweep |
| `text` | `str` | caption; empty for none |

#### icon-button

`props` of kind `icon-button`: a button with a leading icon; a click publishes `ui/clicked`.

| Field | Type | Meaning |
| --- | --- | --- |
| `icon` | `str` | a lucide.dev name; empty for none |
| `label` | `str` | |
| `primary` | `bool` | filled with the accent colour, for the main action |
| `disabled` | `bool` | |

#### toast

`props` of kind `toast`: a message floating at the bottom of the window; its close button publishes `ui/clicked`.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### title-bar

`props` of kind `title-bar`: the window's own title bar with minimise, maximise, and close; place it first in a `screen`'s top panel. The first one drawn removes the system frame, which moving, resizing, and snapping then keep working without; where the platform refuses, the system frame stays and this draws nothing.

| Field | Type | Meaning |
| --- | --- | --- |
| `title` | `str` | |
| `icon` | `u32` | handle of an uploaded image before the title; one with no image shows none |

### `ui/clicked`

Published when a `Button` widget is clicked.

Private: it arrives on `ui/<name>/clicked`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |

### `ui/changed`

Published when a `TextEdit` widget changes, with the full new text.

Private: it arrives on `ui/<name>/changed`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `text` | `str-rest` | the field's new contents |

### `ui/selected`

A `select` widget's option was chosen.

Private: it arrives on `ui/<name>/selected`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `index` | `u32` | the chosen option |

### `ui/toggled`

A `checkbox` widget was clicked.

Private: it arrives on `ui/<name>/toggled`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `on` | `bool` | the new state |

### `ui/value`

A `slider` widget was dragged.

Private: it arrives on `ui/<name>/value`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `value` | `f32` | the new value |

### `ui/image`

Uploads an image the sender's `image` widgets show by handle, so a tree never carries pixels. Handles are per sender; a second upload under a handle replaces the first.

| Field | Type | Meaning |
| --- | --- | --- |
| `handle` | `u32` | |
| `width`, `height` | `u32` each | in pixels |
| `rgba` | `rest` | `width * height` straight RGBA8 pixels, row by row |

### `ui/image-free`

Forgets an image the sender uploaded; widgets still naming it draw an empty box.

| Field | Type |
| --- | --- |
| `handle` | `u32` |

### `ui/dropped`

A `draggable` container was dropped on a `drop-target` container.

Private: it arrives on `ui/<name>/dropped`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the drop target's id |
| `payload` | `u32` | the dropped container's id |

### `ui/submitted`

Enter was pressed in a `text-edit` widget of one line.

Private: it arrives on `ui/<name>/submitted`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |

### `ui/key`

A key no widget uses, published to the owner of the `screen`. While a widget has the focus: function keys, and combinations with Ctrl, Alt, or Command that a text field does not use itself.

Private: it arrives on `ui/<name>/key`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `ctrl` | `bool` | a Ctrl key is held |
| `alt` | `bool` | an Alt key is held; not AltGr, whose characters are text |
| `shift` | `bool` | a Shift key is held |
| `command` | `bool` | a Command key is held, on a Mac only |
| `key` | `str-rest` | the key without its Shift: `S`, `1`, `F5`, `Escape`, `Left`, `Enter`, `Space`, `PageUp`, `Comma`, `Plus` |

### `ui/appeared`

A `tile` container is on screen for the first time: the moment to start loading its image.

Private: it arrives on `ui/<name>/appeared`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the tile's id |

### `ui/reached-end`

A `scroll` container with a non-zero id was scrolled near its end; once each time its content grows.

Private: it arrives on `ui/<name>/reached-end`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the scroll container's id |

## `game-ui/*`

### `game-ui/show`

Shows a screen, or replaces the document of a screen the sender already shows. The sender owns the screen.

| Field | Type | Meaning |
| --- | --- | --- |
| `screen` | `str` | the owner's name for the screen |
| `document` | `str-rest` | the screen document as JSON, in the `game-ui` document format |

### `game-ui/hide`

Removes one of the sender's screens; hiding a screen that is not shown does nothing.

| Field | Type | Meaning |
| --- | --- | --- |
| `screen` | `str-rest` | the name the screen was shown under |

### `game-ui/strings`

Gives the sender's screens their strings in one language; documents insert one with `{@key}`.

| Field | Type | Meaning |
| --- | --- | --- |
| `language` | `str` | the language code, such as `en` |
| `table` | `str-rest` | a JSON object from key to string |

### `game-ui/language`

Switches the language every screen shows its strings in.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | `str-rest` | the language code |

### `game-ui/image`

Gives the sender's screens an image by name, drawn by `image` nodes that name it; sending a name again replaces it.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | the name documents use |
| `png_bytes` | `rest` | a PNG image |

### `game-ui/set`

Sets a value one of the sender's screens binds by name. It may arrive before the screen is shown.

| Field | Type | Meaning |
| --- | --- | --- |
| `screen` | `str` | |
| `name` | `str` | the binding name, such as `player.lives` |
| `tag` | `u8` | which variant follows, below |

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | bool | `flag`: `bool` |
| 1 | number | `number`: `f32` |
| 2 | text | `text`: `str-rest` |
| 3 | list | `records`: `str-rest` — a JSON array of objects whose fields are booleans, numbers, or strings |

### `game-ui/action`

A button was activated, or Back was pressed on a screen whose document names a `back` action. Owners keep the actions of the screens they showed.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the sender that showed the screen |
| `screen` | `str` | |
| `action` | `str-rest` | the document's action string, bindings resolved |

### `game-ui/frame`

What is on screen, published whenever it changes: every shown screen's layout dump, bottom screen first.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str-rest` | one line per visible node |

## `game/*`

### `game/event`

A named game event with optional entity and JSON data.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | |
| `entity` | `u32` | zero when no entity is associated |
| `data` | `str-rest` | JSON event data |

## `game-behaviours/*`

### `game-behaviours/actor`

Declares, or replaces, the behaviours of a game-core entity the sender spawned: health, rewards, chasing, and melee.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `config` | `str-rest` | the behaviours as JSON, in the `game-behaviours` actor format |

### `game-behaviours/remove`

Removes an actor's behaviours; the entity stays in game-core.

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |

### `game-behaviours/target`

Adds an entity that actors pursue and hurt, such as a player; each actor goes for the nearest target.

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |

### `game-behaviours/pause`

Freezes or resumes every actor.

| Field | Type |
| --- | --- |
| `paused` | `bool` |

### `game-behaviours/script-behaviour`

The sender implements behaviours for components of this name; the module calls it directly for every entity that carries one.

| Field | Type | Meaning |
| --- | --- | --- |
| `phase` | `u8` | the frame phase it ticks in, as core/phase numbers them |
| `priority` | `i32` | tick order within the phase: higher runs first |
| `moves` | `bool` | its entities walk: stopped when nothing proposes |
| `name` | `str-rest` | the component name |

### `game-behaviours/tween`

Attaches tweens to an entity, replacing those this topic set before.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | zero for the camera's zoom or a value |
| `spec` | `str-rest` | one tween, or an array of them, as JSON |

### `game-behaviours/timer`

Attaches timers to an entity, replacing those this topic set before.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | zero for none |
| `spec` | `str-rest` | one timer, or an array of them, as JSON |

### `game-behaviours/gravity`

The world's gravity for characters, down the screen; zero is a world seen from above.

| Field | Type | Meaning |
| --- | --- | --- |
| `y` | `f32` | world units per second squared |

### `game-behaviours/attack`

One melee swing. The module strikes at most the nearest living actor in the swing's lane; a repeated sequence is ignored.

| Field | Type | Meaning |
| --- | --- | --- |
| `sequence` | `u32` | |
| `x`, `y` | `f32` each | the swing's origin |
| `direction` | `u8` | `0` up, `1` down, `2` left, `3` right |
| `reach` | `f32` | how far forward the lane reaches |
| `half_width` | `f32` | half the lane's width |
| `damage` | `u8` | health the struck actor loses |

### `game-behaviours/hit`

The actor a swing struck, where it stood.

| Field | Type |
| --- | --- |
| `sequence` | `u32` |
| `entity_id` | `u32` |
| `x` | `f32` |
| `y` | `f32` |

### `game-behaviours/damage`

An actor's attack landed on the target.

| Field | Type | Meaning |
| --- | --- | --- |
| `target` | `u32` | |
| `amount` | `u8` | |
| `source_x`, `source_y` | `f32` each | where the attacker stood |

### `game-behaviours/state`

What an actor does now, published when it changes, so its owner can animate it.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `state` | `str-rest` | `idle`, `walk`, `attack`, `hurt`, `death`, or `gone` once a death has played out |

### `game-behaviours/defeated`

An actor lost its last health.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `x` | `f32` | |
| `y` | `f32` | |
| `rewards` | `str-rest` | a JSON object of counts, such as `{"coins":2}` |

### `game-behaviours/untarget`

Removes an entity from the targets actors pursue and hurt.

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |

### `game-behaviours/obstacles`

The static obstacles actors walk around, replacing earlier ones.

| Field | Type | Meaning |
| --- | --- | --- |
| `rects` | `str-rest` | a JSON list of `[centre_x, centre_y, half_w, half_h]` boxes |

### `game-behaviours/projectile`

An actor fired a projectile; the module moves it and resolves what it hits.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | unique while it flies |
| `owner` | `u32` | the actor that fired it |
| `x` | `f32` | |
| `y` | `f32` | |
| `vx` | `f32` | world pixels per second |
| `vy` | `f32` | |
| `kind` | `str-rest` | what the actor's configuration calls it |

### `game-behaviours/projectile-end`

A projectile stopped: it hit a target or an obstacle, or ran out of range.

| Field | Type |
| --- | --- |
| `id` | `u32` |
| `x` | `f32` |
| `y` | `f32` |

## `game-area/*`

### `game-area/clear-flags`

Forgets every area's saved flags.

Empty payload, zero bytes.

### `game-area/save-slot`

Saves the game into a numbered slot.

| Field | Type | Meaning |
| --- | --- | --- |
| `slot` | `u32` | |
| `data` | `str-rest` | the owner's own |

### `game-area/load-slot`

Brings a saved slot back.

| Field | Type |
| --- | --- |
| `slot` | `u32` |

### `game-area/clear-slot`

Empties a slot.

| Field | Type |
| --- | --- |
| `slot` | `u32` |

### `game-area/slot-loaded`

A slot was brought back.

| Field | Type | Meaning |
| --- | --- | --- |
| `slot` | `u32` | |
| `x` | `f32` | where the followed entity was |
| `y` | `f32` | |
| `area` | `str` | |
| `data` | `str-rest` | |

### `game-area/slots`

The filled slots, at start and after each change.

| Field | Type | Meaning |
| --- | --- | --- |
| `list` | `str-rest` | a JSON array of {slot, area, title, data} |

### `game-area/load`

Loads an area by its folder name, unloading the current one first.

| Field | Type |
| --- | --- |
| `area` | `str-rest` |

### `game-area/unload`

Unloads the current area.

Empty payload, zero bytes.

### `game-area/loaded`

An area finished loading.

| Field | Type | Meaning |
| --- | --- | --- |
| `api` | `u32` | the area API major version the area was written for |
| `spawn_x`, `spawn_y` | `f32` each | where the player enters |
| `area` | `str-rest` | |

### `game-area/unloaded`

The current area was unloaded.

| Field | Type |
| --- | --- |
| `area` | `str-rest` |

### `game-area/spawn`

Area API: spawns one of the area's prefabs under a new name; a name already in use is refused.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | |
| `y` | `f32` | |
| `name` | `str` | |
| `prefab` | `str-rest` | the prefab, as the area file names it |

### `game-area/despawn`

Area API: removes a named entity of the area.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `game-area/reward`

Area API: grants the player a reward.

| Field | Type | Meaning |
| --- | --- | --- |
| `amount` | `u32` | |
| `kind` | `str-rest` | what, such as `coins` or `experience` |

### `game-area/transition`

Area API: asks the game to move the player to another area.

| Field | Type |
| --- | --- |
| `area` | `str-rest` |

### `game-area/interact`

Asks which interactable entity the player faces; the module answers with `game-area/interacted`.

| Field | Type | Meaning |
| --- | --- | --- |
| `x`, `y` | `f32` each | the player's position |
| `reach` | `f32` | |

### `game-area/interacted`

Area API: the player interacted with a named entity that declares `interact`.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `game-area/defeated`

Area API: a named entity with behaviours was defeated.

| Field | Type |
| --- | --- |
| `name` | `str` |
| `prefab` | `str-rest` |

### `game-area/entered`

Area API: the player entered a named trigger region.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `game-area/exited`

Area API: the player left a named trigger region.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `game-area/picked`

Area API: the player picked up a named pickup; its reward follows as `game-area/reward`.

| Field | Type |
| --- | --- |
| `name` | `str` |
| `prefab` | `str-rest` |

### `game-area/set-flag`

Area API: sets one of the current area's saved flags; an empty value clears it. Flags outlive the area and the session.

| Field | Type |
| --- | --- |
| `key` | `str` |
| `value` | `str-rest` |

### `game-area/flags`

Area API: the current area's saved flags, published when its script starts and after each change.

| Field | Type | Meaning |
| --- | --- | --- |
| `area` | `str` | |
| `flags` | `str-rest` | a JSON object from flag to value |

## `game-input/*`

### `game-input/bind`

Replaces every binding of the input part. A binding is a key name as `input/key-down` gives it, `pad:<button>`, or `axis:<axis>:+` / `axis:<axis>:-`.

| Field | Type | Meaning |
| --- | --- | --- |
| `bindings` | `str-rest` | a JSON object from action name to a list of bindings |

### `game-input/capture`

Binds the next key, button, or stick direction pressed to an action, replacing its bindings; answered by `game-input/bound`.

| Field | Type |
| --- | --- |
| `action` | `str-rest` |

### `game-input/bound`

A capture finished: the action and the binding it now has.

| Field | Type |
| --- | --- |
| `action` | `str` |
| `binding` | `str-rest` |

### `game-input/pressed`

An action started: one of its bindings went down while none was held.

| Field | Type |
| --- | --- |
| `action` | `str-rest` |

### `game-input/released`

An action stopped: its last held binding went up.

| Field | Type |
| --- | --- |
| `action` | `str-rest` |

### `game-input/axis`

A two-way action moved: a vector no longer than 1.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | right of 0, in -1..=1 |
| `y` | `f32` | down the screen, in -1..=1 |
| `action` | `str-rest` | |

### `game-input/player`

Gives a local player a device and optionally bindings; its actions are published as p<number>:<action>.

| Field | Type | Meaning |
| --- | --- | --- |
| `player` | `u32` | from 1 |
| `config` | `str-rest` | JSON with device (keyboard, pad:<n>, any) and optional bindings; empty removes the player |

## `game-effects/*`

### `game-effects/fade`

Fades a full-screen colour to opacity `a` over `duration` seconds, above the scene and below game screens; `a = 0` fades it out.

| Field | Type | Meaning |
| --- | --- | --- |
| `r` | `u8` | |
| `g` | `u8` | |
| `b` | `u8` | |
| `a` | `u8` | the opacity to reach |
| `duration` | `f32` | seconds; `0` is immediate |

### `game-effects/particles`

A burst of square particles in world space, flying outward and fading over `life` seconds.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | |
| `y` | `f32` | |
| `count` | `u8` | |
| `speed` | `f32` | world pixels per second |
| `life` | `f32` | seconds |
| `size` | `f32` | world pixels |
| `r` | `u8` | |
| `g` | `u8` | |
| `b` | `u8` | |
| `a` | `u8` | starting opacity |

### `game-effects/play`

Starts or replaces an effect instance.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | |
| `id` | `u32` | |
| `params` | `str-rest` | JSON parameters |

### `game-effects/stop`

Stops an effect instance by id.

| Field | Type |
| --- | --- |
| `id` | `u32` |

### `game-effects/script-effect`

The sender implements the effect of this name; effects calls it directly to start and advance each instance.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

## `audio/*`

### `audio/play-on`

Plays a loaded sound once on a mixer bus.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `volume` | `f32` | |
| `bus` | `str-rest` | sfx, voice, or music |

### `audio/play-at`

Plays a loaded sound from a place in the world, quieter with distance and panned.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `volume` | `f32` | |
| `x` | `f32` | |
| `y` | `f32` | |
| `range` | `f32` | world units |

### `audio/set-listener`

Where the world is heard from.

| Field | Type |
| --- | --- |
| `x` | `f32` |
| `y` | `f32` |

### `audio/set-bus`

Sets a mixer bus, remembered for the next start.

| Field | Type | Meaning |
| --- | --- | --- |
| `volume` | `f32` | 0 to 1 |
| `muted` | `bool` | |
| `bus` | `str-rest` | master, music, sfx, or voice |

### `audio/bus`

A mixer bus as it is: at start and after a change.

| Field | Type |
| --- | --- |
| `volume` | `f32` |
| `muted` | `bool` |
| `bus` | `str-rest` |

### `audio/duck`

Lowers the music for a while.

| Field | Type | Meaning |
| --- | --- | --- |
| `level` | `f32` | 0 to 1 |
| `seconds` | `f32` | |

### `audio/load-sound`

Decodes a WAV, MP3, OGG, or FLAC file and keeps it under an id.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | sound id this clip is addressed by afterwards |
| `bytes` | `rest` | encoded audio |

### `audio/play-sound`, `audio/play-music`

Plays a loaded sound once on the sfx bus (`play-sound`), or loops it as the music (`play-music`).

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | a previously loaded sound id |
| `volume` | `f32` | `0.0` to `1.0` |

### `audio/set-music-volume`

Changes the music's volume.

| Field | Type | Meaning |
| --- | --- | --- |
| `volume` | `f32` | `0.0` to `1.0` |

### `audio/stop-music`

Stops the music.

Empty payload, zero bytes.

## `game-core/*`

### `game-core/entity-op`

One tagged union, the whole payload (ADR-023 — the operation set grows additively, so a decoder must expect tags it does not know).

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | spawn | spawn (below) |
| 1 | set-velocity | `entity_id`: `u32`; `vx`, `vy`: `f32` |
| 2 | despawn | `entity_id`: `u32` |
| 3 | set-color | `entity_id`: `u32`; `r`, `g`, `b`, `a`: `u8` |
| 4 | set-debug-hitboxes | `enabled`: `bool` |
| 5 | set-paused | `paused`: `bool` |
| 6 | set-camera-follow | `entity_id`: `u32`; `viewport_w`, `viewport_h`, `zoom`: `f32` |
| 7 | set-sprite | `entity_id`: `u32`; sprite presentation (below) |
| 8 | set-camera-smoothing | `responsiveness`: `f32` |
| 9 | reset | none |
| 10 | set-sprite-tint | `entity_id`: `u32`; `r`, `g`, `b`, `a`: `u8` |
| 11 | set-sprite-source | `entity_id`, `source_x`, `source_y`: `u32`; `pivot_x`, `pivot_y`: `f32` |
| 12 | shake-camera | `amplitude`, `duration`: `f32` |
| 13 | set-component | `entity_id`: `u32`; `name`: `str`; `json`: `str-rest` |
| 14 | remove-component | `entity_id`: `u32`; `name`: `str-rest` |
| 15 | clear-tilemap | none |
| 16 | remove-collider | `entity_id`: `u32` |
| 17 | set-position | `entity_id`: `u32`; `x`, `y`: `f32` |
| 18 | set-camera-zoom | `zoom`: `f32` — screen pixels per world unit |
| 19 | set-camera-bounds | `min_x`, `min_y`, `max_x`, `max_y`: `f32` |
| 20 | set-camera-look-ahead | `distance`: `f32` — world units shown ahead of a moving target |
| 21 | set-camera-view | `view`: `u8`; `entity_id`, `left`, `top`: `u32`; `width`: `u32` — 0 removes the view; `height`: `u32`; `zoom`: `f32` |

#### spawn

The fields of tag 0.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `x` | `f32` | |
| `y` | `f32` | |
| `has_sprite` | `bool` | whether the sprite fields are meaningful |
| `sprite_id` | `u32` | present regardless; zeroed when `has_sprite` is false |
| `frame_w` | `u32` | |
| `frame_h` | `u32` | |
| `frame_count` | `u32` | |
| `frame_duration` | `f32` | seconds per frame |
| `r`, `g`, `b`, `a` | `u8` each | square color, used when there is no sprite |
| `shape` | `u8` | `0` rect, `1` triangle |
| `collider_half_w` | `f32` | |
| `collider_half_h` | `f32` | |
| `body_kind` | `u8` | `0` dynamic, `1` kinematic, `2` frictionless, `3` fixed |
| `worlds` | `u8` | bit flags: `0b01` rapier2d, `0b10` retro |

The five sprite fields are **always present**, zero-filled when `has_sprite` is false, so the variant has one fixed length rather than two. An encoder must write the zeros; a decoder must read past them.

#### sprite presentation

The fields of tag 7 after `entity_id`.

| Field | Type | Meaning |
| --- | --- | --- |
| `sprite_id` | `u32` | |
| `frame_w` | `u32` | |
| `frame_h` | `u32` | |
| `frame_count` | `u32` | |
| `frame_duration` | `f32` | seconds per frame |
| `frames_per_row` | `u32` | |
| `draw_w` | `u32` | |
| `draw_h` | `u32` | |
| `looping` | `bool` | |
| `advance_while_stopped` | `bool` | |
| `flip_h` | `bool` | |
| `flip_v` | `bool` | |

### `game-core/entity-transform`

Authoritative position, published by game-core each frame (ADR-026).

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |
| `x` | `f32` |
| `y` | `f32` |

### `game-core/collision`

Published by game-core when two spawned colliders start touching; never for the tilemap, never for separating.

| Field | Type |
| --- | --- |
| `entity_id_a` | `u32` |
| `entity_id_b` | `u32` |

### `game-core/load-tilemap`

Loads a Tiled map and its tileset images into game-core, which builds its tiles and colliders.

| Field | Type | Meaning |
| --- | --- | --- |
| `tmx_bytes` | `blob` | a Tiled TMX document |
| `count` | `u16` | number of tileset images that follow |
| `images` | `count` × image | back to back |

#### image

One tileset image.

| Field | Type |
| --- | --- |
| `name` | `str` |
| `sprite_id` | `u32` |
| `png_bytes` | `blob` |

`tmx_bytes` is a `blob` rather than `rest` because the tileset images follow it.

## `web/*`

Published by the web module, not to it — panels are opened by a direct `send` to the `web` endpoint, below.

### `web/panel-opened`, `web/panel-closed`

Published by the web module when one of the owner's panels is ready, or has closed.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the extension that owns the panel |
| `panel` | `str-rest` | owner-local panel id |

### `web/panel-failed`

Published by the web module when opening or operating one of the owner's panels failed.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the extension that owns the panel |
| `panel` | `str` | owner-local panel id |
| `reason` | `str-rest` | human-readable failure |

### `web/page-message`

Published by the web module with JSON a panel's page posted to its owner.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the extension that owns the panel |
| `panel` | `str` | owner-local panel id |
| `json` | `str-rest` | the page's message, as JSON text |

The JSON is not parsed by the engine. It is carried verbatim between the page and the owning extension.

## `instance/*`

Published by the instance module when a later launch of a single-instance application hands its arguments to the running one (ADR-035). The application's own startup arguments are never published here.

### `instance/launched`

Published by the running instance when a later launch handed over its arguments and working directory.

| Field | Type | Meaning |
| --- | --- | --- |
| `cwd` | `str` | the launching process's working directory |
| `count` | `u16` | number of arguments that follow |
| `args` | `count` × `str` | the arguments, without the program name, in order |

## `tray/*`

The application's tray icon menu (ADR-052). Whoever owns the menu publishes `tray/menu`; the tray module shows it and publishes `tray/selected` when the user picks an entry. The icon is fixed when the module is built.

### `tray/menu`

Replaces the tray icon's tooltip and every menu entry, in order.

| Field | Type | Meaning |
| --- | --- | --- |
| `tooltip` | `str` | shown when the pointer rests on the icon |
| `count` | `u16` | number of entries that follow |
| `items` | `count` × item | the entries, top to bottom; each message replaces the whole menu |

#### item

One menu entry.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | echoed by `tray/selected` |
| `label` | `str` | |
| `kind` | `u8` | 0 an action, 1 an entry with a check mark, 2 a separator, whose other fields are ignored |
| `checked` | `bool` | the check mark, for kind 1 |
| `enabled` | `bool` | a disabled entry is greyed and cannot be picked |

### `tray/selected`

Published by the tray module when the user picks a menu entry.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the picked entry's id |

## `window-manager/*`

The desktop's windows, monitors, global hotkeys, overlays, and popup menus, as the `window-manager` module reports and controls them (ADR-053). Ids are `u32`, and 0 means none. A request the desktop does not allow is ignored; the snapshot's capabilities say which.

### `window-manager/window-opened`

A window appeared, or came back from being minimized.

| Field | Type |
| --- | --- |
| `window` | window |

#### window

One top-level window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | stable while the window exists |
| `title` | `str` | |
| `class` | `str` | the program's window class, or app id on Wayland |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `monitor` | `u32` | the monitor holding most of it |
| `minimized` | `bool` | |
| `maximized` | `bool` | |

### `window-manager/window-closed`, `window-manager/window-focused`, `window-manager/window-minimized`

A window closed, took the focus, or was minimized.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |

### `window-manager/window-moved`

A window's position or size changed, for any reason.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |

### `window-manager/window-settled`

The frame a window took after a requested move, sent whether or not it matches: a window may refuse a size.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `requested_x` | `i32` | the frame it was asked to take: left edge, in screen pixels |
| `requested_y` | `i32` | top edge |
| `requested_w` | `i32` | width |
| `requested_h` | `i32` | height |

### `window-manager/window-maximized`

A window was maximized or restored from maximized.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `maximized` | `bool` | |

### `window-manager/drag-started`

The user started dragging or resizing a window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `cursor_x` | `i32` | the pointer, in screen pixels |
| `cursor_y` | `i32` | |

### `window-manager/dragging`, `window-manager/drag-ended`

A drag or resize in progress, at most once a frame, and its end.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `cursor_x` | `i32` | the pointer, in screen pixels |
| `cursor_y` | `i32` | |

### `window-manager/monitors-changed`

A monitor was connected, removed, moved, or rescaled.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | `u16` | number of monitors that follow |
| `monitors` | `count` × monitor | every monitor now |

#### monitor

One monitor.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `x` | `i32` | the whole monitor: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `work_x` | `i32` | the part panels and taskbars leave free |
| `work_y` | `i32` | |
| `work_w` | `i32` | |
| `work_h` | `i32` | |
| `corner_radius` | `i32` | how round the desktop draws window corners here, in pixels; 0 where square |

### `window-manager/hotkey-pressed`, `window-manager/overlay-clicked`

A registered hotkey was pressed, or an overlay's badge clicked.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the endpoint that registered it |
| `id` | `str` | the id it chose |

### `window-manager/menu-chosen`

A popup menu closed.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the endpoint that opened it |
| `id` | `str` | the id it gave the menu |
| `chosen` | `bool` | false when the menu was dismissed |
| `item` | `u32` | the picked entry's id; 0 when dismissed |

### `window-manager/focus`, `window-manager/minimize`, `window-manager/restore`

Gives a window the focus, bringing it to the front; minimizes it; or shows it at its normal size without the focus.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |

### `window-manager/move`

Moves and resizes a window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame to give it: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `raise` | `bool` | also bring it to the front |
| `delay` | `u32` | milliseconds to wait first; 0 moves it at once |

### `window-manager/trace`

Turns the module's trace file on or off for the sender; it records what it sees and does while any sender has it on.

| Field | Type |
| --- | --- |
| `on` | `bool` |

### `window-manager/register-hotkey`

Registers a global hotkey for the sender, or replaces its keys.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's name for it |
| `keys` | `str` | such as alt+shift+left or capslock |

### `window-manager/unregister-hotkey`, `window-manager/clear-overlay`

Removes one of the sender's hotkeys or overlays.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's id for it |

### `window-manager/set-overlay`

Draws or replaces one of the sender's overlays: a border, optionally filled, or a round badge, above the windows, taking no input but a badge's click.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's id for it |
| `x` | `i32` | where; a height of 0 draws a horizontal line: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `color` | `str` | #rrggbb |
| `width` | `i32` | border thickness in pixels |
| `fill` | `f32` | opacity of a fill inside the border, 0 to 1; 0 draws none |
| `radius` | `i32` | corner radius of the border's inner edge; 0 is square |
| `badge` | `str` | text in a filled circle that takes clicks; empty draws a border |
| `attach` | `u32` | the window it sits just above, so windows in front of it cover it too; 0 floats it above every window |
| `fade_in` | `u32` | fades a new border in over this many milliseconds; 0 shows it at once |

### `window-manager/menu`

Opens a popup menu for the sender at a screen position.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's id for it |
| `at_x` | `i32` | where its top-left corner goes |
| `at_y` | `i32` | |
| `accent` | `str` | #rrggbb marking the checked entry and the one under the pointer; empty for the desktop's own |
| `count` | `u16` | number of entries that follow |
| `items` | `count` × item | the entries, top to bottom |

#### item

One menu entry.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | echoed by window-manager/menu-chosen |
| `label` | `str` | |
| `checked` | `bool` | marked as the current choice |
| `window` | `u32` | the window it stands for, whose icon and program it shows; 0 for none |

## `os/*`

Desktop OS capabilities, each with a request topic of its own. The answer goes only to the one who asked, with its name in the topic: `notes_demo` hears `os/notes_demo/reply`. The heading here leaves the name out, `os/reply`, and so do the vectors and codecs. The request_id is chosen by the caller and tells its own requests apart. Replies may arrive out of order. At most 16 requests run at once, with no queue; excess requests receive an actionable busy error. Shutdown suppresses late replies without waiting for native operations.

### `os/clipboard`

Asks the os module to read or replace the text on the clipboard; answered on `os/<name>/reply` with the same id.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the reply |
| `action` | `u8` | `0` read, `1` write |
| `value` | `str` | the text to copy; empty to read |

### `os/open`

Asks the os module to open a URL in the browser or a directory in the file manager; answered on `os/<name>/reply` with the same id.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the reply |
| `action` | `u8` | `2` open URL, `5` open directory |
| `value` | `str` | the URL, or the directory |

### `os/dialog`

Asks the os module to let the user choose in a dialog; answered on `os/<name>/reply` with the same id.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the reply |
| `action` | `u8` | `3` pick file, `4` pick folder, `7` save file |
| `value` | `str` | the dialog's title; for `save file`, the suggested file name |

### `os/fetch`

Asks the os module to fetch a URL over HTTPS; answered on `os/<name>/reply` with the same id.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the reply |
| `action` | `u8` | `6` fetch URL |
| `value` | `str` | the URL |

### `os/reply`

Published by the os module: the answer to a request, on the topic of the one who asked, `os/<name>/reply`.

Private: it arrives on `os/<name>/reply`, where `<name>` is the extension it is for. Nothing is published on the short topic.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | the request this answers |
| `accepted` | `bool` | whether the action produced an answer; a cancelled dialog is `false` with an empty `error` |
| `value` | `str` | the answer: clipboard text, a chosen path, or for a fetch `{content-type};base64,{data}` |
| `error` | `str` | why the action failed; empty unless it did |

## `deployment/*`

Request and result for the application's deployment on this machine: placing it, keeping it updated, and registering it with the desktop (ADR-086, ADR-071). What is installed, where releases come from, and the names it registers under are fixed by whoever composed the engine; a request only chooses the action. Replies arrive in the order the work finishes, so `request_id` pairs each result with its request.

### `deployment/request`

Asks the deployment bridge module to act on the application it runs in; answered on `deployment/result` with the same id.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the result |
| `action` | `u8` | `0` check, `1` stage, `2` install, `3` last-applied, `4` register, `5` unregister, `6` registration-status |

- **check** reads the release manifest and reports whether it is newer than the running version.
- **stage** downloads and verifies a newer release into its own version folder; the launcher starts it next time.
- **install** copies the running build into the install location — the "install this portable copy" action.
- **last-applied** reports the version that ran before this one, so an application can say it was just updated.
- **register** writes the application's desktop registration: its entry in the application list and, when configured, its folder action.
- **unregister** removes every part of it.
- **registration-status** reports whether every part is present.

### `deployment/result`

Published by the deployment bridge module: how one request ended, with its id.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | the request this answers |
| `tag` | `u8` | which variant follows, below |

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | available | `version`: `str-rest` — a newer release exists |
| 1 | up-to-date | none |
| 2 | staged | `version`: `str-rest` — staged for the next start |
| 3 | installed | `fresh`: `bool` — true when nothing was installed before, so the files went straight to the install location |
| 4 | last-applied | `has_previous`: `bool`; `previous`: `str`; `current`: `str-rest` |
| 5 | failed | `reason`: `str-rest` |
| 6 | registered | `registered`: `bool` — whether every part of the registration is now present |

`has_previous` is false on the first run of an installed application and on every run outside an install; `previous` is then empty. An application shows "updated" only when `has_previous` is true and `previous` differs from `current`.

## `ai/*`

Letting the user's AI agents work with the application: installing the instructions it ships (ADR-087). Each payload ends in a JSON document, whose members the user guide's AI support page describes. A request chooses only among the plugins and the workspace the application fixed.

### `ai/request`

Asks the ai module for one operation; answered on `ai/result`.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the result |
| `request` | `str-rest` | a JSON object whose `action` is `describe`, `inspect`, `install`, `uninstall`, or `check` |

### `ai/result`

Published by the ai module: the answer to an `ai/request`, naming who asked and its id.

| Field | Type | Meaning |
| --- | --- | --- |
| `requester` | `str` | host-stamped sender of the request; match this and request_id |
| `request_id` | `u32` | the request this answers |
| `result` | `str-rest` | a JSON object with one member: `description`, `installed`, `changed`, `findings`, or `error` |

## Direct-send endpoints

A direct `send` (ADR-088) names an endpoint rather than a topic, and completes within the call with a reply. A reply has a name of its own here, such as `persistence/reply`, for the vectors and codecs; it is not a topic, and nothing is published under it.

### `game-core`

Asks about the components of entities and about the geometry of the world.

| Field | Type | Meaning |
| --- | --- | --- |
| `query` | `str-rest` | JSON query object |

The object has one member: `{"entity": 7}` for an entity's components, `{"component": "health"}` for the entities that have one, or one of the geometry queries `raycast`, `overlap_rect`, `overlap_circle`, and `entities_in_radius`. The user guide describes their members.

### `game-core/reply`

The reply of `game-core`: an object of components, a sorted array of entity ids, or what the geometry query found.

| Field | Type | Meaning |
| --- | --- | --- |
| `result` | `str-rest` | JSON; an object with the one member `error` when the query is not valid |

### `persistence`

Loads or replaces the sender's own saved state, which is kept across runs.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | load | none |
| 1 | save | `bytes`: `rest` — the whole state to keep, opaque to the engine |

The sender's own name selects the state; an extension can neither read nor write another's.

### `persistence/reply`

The reply of `persistence`.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | state: the answer to `load` | `bytes`: `rest` — what was saved; empty when nothing was |
| 1 | saved: the answer to `save` | none |
| 2 | failed: the state could not be read or written, or the application made the store read-only | `reason`: `str-rest` |

### `files`

`send` to `files` with a path.

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | `str-rest` | relative to a directory the embedder granted |

### `files/reply`

The reply of `files`: the file as it is.

| Field | Type |
| --- | --- |
| `bytes` | `rest` |

Empty covers every failure — no such file, not a file, over the size limit, or a path that resolved outside the granted root. The extension is never told the root and cannot escape it.

### `web`

Commands to the web module, by direct send with a tagged-union payload: open, close, or navigate one of the sender's panels, or send its page JSON. Panels report back on `web/*`.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | open | `panel`: `str`; `source_kind`: `u8` — `0` inline HTML, `1` URL; `source`: `str-rest` — the HTML text or the URL, as `source_kind` says |
| 1 | close | `panel`: `str-rest` |
| 2 | navigate | `panel`: `str`; `url`: `str-rest` |
| 3 | send-json | `panel`: `str`; `json`: `str-rest` |

### `web/reply`

The reply of `web`: it carries nothing, and a failure is published on `web/panel-failed`.

Empty payload, zero bytes.

### `window-manager`

Asks for every window and monitor, and for what the module can do on this desktop.

Empty payload, zero bytes.

### `window-manager/snapshot`

The reply of `window-manager`: everything at once, for a guest starting up.

| Field | Type | Meaning |
| --- | --- | --- |
| `list` | `bool` | capability: reports windows |
| `move_windows` | `bool` | capability: moves and resizes windows |
| `focus` | `bool` | capability: gives a window the focus |
| `minimize` | `bool` | capability: minimizes and restores |
| `hotkeys` | `bool` | capability: global hotkeys |
| `overlays` | `bool` | capability: overlays |
| `menus` | `bool` | capability: popup menus |
| `platform` | `str` | the backend, such as windows, x11, kde, or cosmic; none with every capability off |
| `window_count` | `u16` | |
| `windows` | `window_count` × window | every top-level window |
| `monitor_count` | `u16` | |
| `monitors` | `monitor_count` × monitor | every monitor |
| `focused` | `u32` | the focused window; 0 for none |

#### window

One top-level window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | stable while the window exists |
| `title` | `str` | |
| `class` | `str` | the program's window class, or app id on Wayland |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `monitor` | `u32` | the monitor holding most of it |
| `minimized` | `bool` | |
| `maximized` | `bool` | |

#### monitor

One monitor.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `x` | `i32` | the whole monitor: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `work_x` | `i32` | the part panels and taskbars leave free |
| `work_y` | `i32` | |
| `work_w` | `i32` | |
| `work_h` | `i32` | |
| `corner_radius` | `i32` | how round the desktop draws window corners here, in pixels; 0 where square |

## Conformance

[vectors/](../vectors/README.md) holds machine-readable test vectors: for each topic, a payload as hex and the field values it decodes to. An implementation is conformant when it decodes every vector to the stated values and re-encodes those values to the identical bytes.

The test suite of `bones-engine-messages`, the codec the engine uses, checks it against every vector, so the engine cannot drift from them. Check against the vectors rather than against this prose — the prose is here to be understood, the vectors to be executed.
