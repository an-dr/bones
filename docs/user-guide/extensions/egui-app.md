# Example: notes with widgets

This page follows a small extension from start to end: a text field, an *Add* button, and the notes so far. It shows how an extension with [widgets](../app/ui.md) works with the engine. The code is [notes-demo](../../../examples/extensions/notes-demo/README.md).

## Run it

From the root of the **bones** repository:

```sh
cargo xtask example notes-demo
examples/extensions/notes-demo/dist/extension-host
```

Type a note and press *Add*.

## The parts

| Part                | Does                                                                        |
| ------------------- | --------------------------------------------------------------------------- |
| the notes extension | keeps the notes and the typed text, and describes the window in every frame |
| the `ui` module     | draws that description, and reports what the user did                       |
| the application     | loads the extension; it knows nothing about notes                           |

## Start

In `init` the extension subscribes to `core/tick`, because it describes its window in every frame, and to the two events it needs: `ui/changed` and `ui/clicked`.

## One click

```mermaid
sequenceDiagram
    participant UI as ui module
    participant N as notes
    N->>UI: ui/spec
    UI->>N: ui/changed
    N->>UI: ui/spec
    UI->>N: ui/clicked
    N->>UI: ui/spec
```

1. In each frame the extension publishes its whole window: the text field with its current text, the button, and one label for each note.
2. The user types "buy milk". The module sends the new text with the id of the field, and the extension remembers it.
3. The user clicks *Add*. The module sends the id of the button. The extension moves the text into its list and empties the field.
4. The next description contains one more label. Nothing else had to be updated.

The extension never sees single keys. The module handles typing, focus, and the cursor.

## What to know when you build your own

- **Choose your ids with care.** `ui/clicked` and `ui/changed` go to everyone who subscribed, and carry the widget's id only. When several extensions show widgets, give each its own range of ids.
- **A window that is not described is not shown.** To hide it, stop publishing. Returning early from `on_tick` is enough.
- **The notes live in memory.** They are gone after a reload or a restart, until you keep them as [saved state](../app/saved-state.md).
- **A mistake stays inside.** An extension that hangs is stopped, its window disappears, and the application runs on.
