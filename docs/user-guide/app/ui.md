# Widget UI

This page shows how to build a desktop interface from the widgets **bones** ships: labels, buttons, text fields, lists, image galleries, tabs, dialogs, and a title bar, drawn in the desktop's own look. You describe the screen from your state every frame; **bones** draws it and tells you what the user did.

**Kernel feature:** `presentation` (default) · **Builder:** `.window(...).ui()` · **Example:** [notes-demo](../../../examples/extensions/notes-demo/README.md), [walkthrough](../extensions/egui-app.md)

## The idea

The widget UI is **immediate-mode**: there is no tree of widget objects to keep in sync. Each frame, you build a description of the whole interface from your current state — a **widget tree** — and hand it over. Change your state, and the next frame's tree shows it.

```mermaid
flowchart LR
    state["your state"] -- "widget tree" --> ui["ui module"]
    ui -- "events" --> state
```

Interactive widgets carry an **id** you choose. Events come back naming that id: `clicked 2`, `changed 1 "milk"`. The module remembers scroll positions, focus, and animations per id, so your state holds only what is yours.

A tree has a **root**: a `Window`, a panel floating in the window, or the `Screen`, the whole window with top, side, bottom, and central panels. Each owner may have Windows; one owner at a time holds the Screen.

The same tree works from two places: a native module hands it over in Rust through the `ui` service, and an extension publishes it on `ui/spec`.

## Try it

The notes demo is a text field, an Add button, and the notes so far. From a WASM extension:

<!-- generated: snippet examples/guide/guest/src/ui.rs#notes -->

```rust
use bones_engine_messages::ui::kinds::{Button, Label, TextEdit};
use bones_engine_messages::ui::{Changed, Clicked, Layout, Node, Root, Spec, WidgetProps};

const INPUT_ID: u32 = 1;
const ADD_ID: u32 = 2;

fn init() {
    // Events arrive under the name of the extension's .wasm file.
    bus::subscribe::<Changed>();
    bus::subscribe::<Clicked>();
}

fn on_tick(state: &State) {
    let mut widgets = vec![
        TextEdit::new(state.input.clone()).node(INPUT_ID),
        Button::new("Add").node(ADD_ID),
    ];
    for note in &state.notes {
        widgets.push(Label::new(note.clone()).node(0));
    }
    bus::publish(&Spec {
        root: Root::Window {
            title: "notes".into(),
        },
        body: Node::container(Layout::Vertical, widgets),
    });
}

fn on_message(state: &mut State, topic: &str, payload: &[u8]) {
    match Inbound::decode(topic, payload) {
        Ok(Inbound::Changed(changed)) if changed.id == INPUT_ID => {
            state.input = changed.text.to_string()
        }
        Ok(Inbound::Clicked(clicked)) if clicked.id == ADD_ID => {
            state.notes.push(std::mem::take(&mut state.input))
        }
        _ => {}
    }
}
```

<!-- /generated -->

It is the example [notes-demo](../../../examples/extensions/notes-demo/README.md). The [walkthrough](../extensions/egui-app.md) follows one click through the engine.

## How to

### Build the interface in native code

Implement `UiView` — events in, a tree out — and register it as a module with `ViewModule`:

<!-- generated: snippet examples/guide/app/src/ui.rs#view -->

```rust
use bones_engine::messages::ui::{kinds::Label, Root, Spec, WidgetProps};
use bones_engine::ui::{Event, Frame, UiView, ViewModule};

#[derive(Default)]
struct Counter {
    clicks: u32,
}

impl UiView for Counter {
    fn on_event(&mut self, event: Event) {
        if let Event::Clicked { .. } = event {
            self.clicks += 1;
        }
    }

    fn view(&mut self, _frame: &mut Frame<'_>) -> Spec {
        Spec {
            root: Root::Screen,
            body: Label::new(self.clicks.to_string()).node(0),
        }
    }
}

Kernel::new()
    .window("Counter", 640, 480)
    .ui()
    .module(ViewModule::new("app", Counter::default()))
    .run()?;
```

<!-- /generated -->

Through `frame`, a view can also show dialogs, upload images, and set the interface zoom and the light or dark theme; `frame.owner()` is the name the view is registered under.

Every other method of `UiView` does nothing until you write it:

| Method           | Called                              | Use it to                                                 |
| ---------------- | ----------------------------------- | --------------------------------------------------------- |
| `init`           | once, when the application is built | load state, subscribe, and keep a service such as `Bus`   |
| `on_message`     | for each message it subscribes to   | react to the rest of the application                      |
| `begin_shutdown` | once, while all parts still run     | [save what is not saved yet](#edit-text-of-several-lines) |
| `shutdown`       | once, at the end                    | release what the view holds                               |

### Show a long list without loading it all

A `Scroll` container with an id reports `ui/reached-end` when the user nears its end: load the next page then. A `Gallery` of `Tile` containers draws only what is on screen, and each tile reports `ui/appeared` once, the moment to load its image.

### Show pages behind tabs

A `Tabs` container shows one child at a time behind a row of tabs, each named by its page's first `Strong`. **bones** keeps the chosen page and reports a change as `ui/selected` with the container's id and the page index.

### Edit text of several lines

`TextEdit::multiline(text)` is a text field that takes the full width and holds several lines. Enter adds a line instead of publishing `ui/submitted`, and `ui/changed` carries the whole text with `\n` between lines.

This view keeps its text between runs:

<!-- generated: snippet examples/guide/app/src/ui/editor.rs#editor -->

```rust
use bones_engine::bus::{ModuleContext, Registry};
use bones_engine::messages::ui::{kinds::TextEdit, Root, Spec, WidgetProps};
use bones_engine::ui::{Event, Frame, UiView};

const NAME: &str = "editor"; // the name given to ViewModule::new
const TEXT_ID: u32 = 1;

#[derive(Default)]
struct Editor {
    text: String,
    registry: Option<Registry>,
}

impl UiView for Editor {
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        let registry = ctx.get_service::<Registry>().ok_or("no registry")?;
        let saved = registry.load_state(NAME).map_err(|e| e.to_string())?;
        self.text = String::from_utf8_lossy(&saved).into_owned();
        self.registry = Some(registry.clone());
        Ok(())
    }

    fn on_event(&mut self, event: Event) {
        if let Event::Changed { id: TEXT_ID, text } = event {
            self.text = text;
        }
    }

    fn view(&mut self, _frame: &mut Frame<'_>) -> Spec {
        Spec {
            root: Root::Screen,
            body: TextEdit::multiline(self.text.clone())
                .rows(12)
                .monospace(true)
                .node(TEXT_ID),
        }
    }

    fn begin_shutdown(&mut self) {
        if let Some(registry) = &self.registry {
            if let Err(error) = registry.save_state(NAME, self.text.as_bytes()) {
                eprintln!("the text was not saved: {error}");
            }
        }
    }
}
```

<!-- /generated -->

`.rows(n)` is the smallest height; the field grows with its text, so put it in a `Scroll` container when the text can be longer than the window. `.monospace(true)` gives every character one width, for code or a table. Tab moves the focus to the next widget, as in a one-line field.

### Use keyboard shortcuts

Every key that no widget uses arrives at the owner of the `Screen` as `KeyPressed`, with the modifiers held:

<!-- generated: snippet examples/guide/guest/src/ui.rs#shortcut -->

```rust
// in init: bus::subscribe::<KeyPressed>();
if let Ok(Inbound::KeyPressed(pressed)) = Inbound::decode(topic, payload) {
    match pressed.key {
        "S" if pressed.modifiers.primary() => save(),
        "F5" => refresh(),
        _ => {}
    }
}
```

<!-- /generated -->

`Modifiers::primary` is Ctrl on Windows and Linux, and Command on a Mac. While a text field has the focus, function keys and combinations with Ctrl, Alt, or Command still arrive, so Save works while the user types. What the field uses itself does not: copy, cut, paste, select all, undo, redo, and moving the cursor. A character typed with AltGr is text, never a shortcut. Leave out combinations with Alt that type a character on a Mac.

A key has the name printed on it, without Shift: `S`, `1`, `F5`, `Escape`, `Left`, `Enter`, `Space`, `PageUp`, `Comma`, `Plus`. The keypad has the same names. These are not the names of `input/key-down`.

### Use an icon

Icons are [Lucide](https://lucide.dev/), by name: the `Icon` and `IconButton` kinds take the name, and constants such as `ui::icons::TRASH_2` go straight into any text.

### Show an image

Upload it once with `ui/image` (or through `frame` in native code) and refer to it by handle in `Image` widgets; a tree never carries pixels. `ui/image-free` forgets it.

### Draw your own title bar

Put the `TitleBar` widget first in the Screen's top panel. The system frame goes away; dragging the bar moves the window, edges resize it, snapping works, and its buttons minimise, maximise, and close.

### Add a widget bones does not ship

Implement `Kind`: name the type of its properties, and draw one widget with the re-exported `egui`, reporting what the user did through the context it is given. Register it when composing: `.ui_kind(MyKind)`. Place it in a tree like any other kind.

### Opt out of the desktop look

By default the UI follows the desktop: system font, light or dark mode, accent colour, spacing, and corners, updated when the system changes them. `.ui_native_look(false)` uses egui's own look.

## Reference

### Events

<!-- generated: topics ui/ -->

| Topic            | Fields                                   | What it does                                                                                                                                                                                  |
| ---------------- | ---------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ui/spec`        | `root`, `body`                           | One owner's whole interface for one frame: a root and a widget tree, republished every frame it should be visible (ADR-082). Not publishing it this frame draws nothing of the owner's.       |
| `ui/clicked`     | `id`                                     | Published when a `Button` widget is clicked.                                                                                                                                                  |
| `ui/changed`     | `id`, `text`                             | Published when a `TextEdit` widget changes, with the full new text.                                                                                                                           |
| `ui/selected`    | `id`, `index`                            | A `select` widget's option was chosen.                                                                                                                                                        |
| `ui/toggled`     | `id`, `on`                               | A `checkbox` widget was clicked.                                                                                                                                                              |
| `ui/value`       | `id`, `value`                            | A `slider` widget was dragged.                                                                                                                                                                |
| `ui/image`       | `handle`, `width`, `height`, `rgba`      | Uploads an image the sender's `image` widgets show by handle, so a tree never carries pixels. Handles are per sender; a second upload under a handle replaces the first.                      |
| `ui/image-free`  | `handle`                                 | Forgets an image the sender uploaded; widgets still naming it draw an empty box.                                                                                                              |
| `ui/dropped`     | `id`, `payload`                          | A `draggable` container was dropped on a `drop-target` container.                                                                                                                             |
| `ui/submitted`   | `id`                                     | Enter was pressed in a `text-edit` widget of one line.                                                                                                                                        |
| `ui/key`         | `ctrl`, `alt`, `shift`, `command`, `key` | A key no widget uses, published to the owner of the `screen`. While a widget has the focus: function keys, and combinations with Ctrl, Alt, or Command that a text field does not use itself. |
| `ui/appeared`    | `id`                                     | A `tile` container is on screen for the first time: the moment to start loading its image.                                                                                                    |
| `ui/reached-end` | `id`                                     | A `scroll` container with a non-zero id was scrolled near its end; once each time its content grows.                                                                                          |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

Each event names the widget's id. An extension receives the events of its own widgets on `ui/<name>/<event>`, where `<name>` is the file name of its `.wasm` without the ending: `ui/notes_demo/clicked`. `bus::subscribe` subscribes to that topic of the extension that calls it, and `Inbound::decode` reads it. Nothing is published on the short topics in the table, and the log warns an extension that subscribes to one. A native `UiView` gets its events directly.

### Widget kinds

Widgets are in `bones_engine_messages::ui::kinds`. Make one with `new`, which takes what the widget cannot do without, change the rest with a method per property, and place it with `.node(id)`: `Slider::new(4.0, 0.0, 10.0).suffix(" px").node(7)`. `Separator` and `Spinner` have no properties and no `new`, and `IconButton::icon("save")` is a button without a caption.

| Group   | Kinds                                                                               |
| ------- | ----------------------------------------------------------------------------------- |
| Text    | `Label`, `Strong`, `Weak`, `Heading`, `Hyperlink`                                   |
| Actions | `Button`, `IconButton`, `Selectable`                                                |
| Input   | `TextEdit`, `Select`, `Checkbox`, `Slider`, `ColorPicker`                           |
| Display | `Icon`, `Image`, `Progress`, `Spinner`, `Toast`, `EmptyState`, `Separator`, `Space` |
| Window  | `TitleBar`                                                                          |

Containers are `Node::container(Layout::..., children)`, where `Layout` is `Vertical`, `Horizontal`, `Centred`, `Grid`, `Wrap`, `RightToLeft`, `Scroll`, `Frame`, `Panel`, `Tabs`, `Gallery`, `Tile`, `Labelled`, `Tooltip`, `ContextMenu`, `Submenu`, `Draggable`, `DropTarget`, `Fade`, or `Stage`. Each one's fields, and the `ui/spec` encoding, are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md#uispec).

## Limits

- **bones** draws its own widgets that resemble the platform's; they are not the platform's real controls.
- Game menus and HUDs in the game's art belong in [game-ui](../game-engine/game-ui.md).

## Go deeper

- [Design: presentation](../../developer-guide/design/presentation.md) — immediate mode, input claiming, the desktop look.
- Decisions: [ADR-082](../../developer-guide/architecture/adr/ADR-082-one-widget-tree-drawn-by-the-engine-for-native-modules-and-extensions.md), [ADR-049](../../developer-guide/architecture/adr/ADR-049-the-ui-module-follows-the-desktop-look.md).
- [The module](../../../crates/bones-engine/src/modules/ui/README.md) — working on the widget layer.
