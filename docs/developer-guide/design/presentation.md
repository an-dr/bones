# Presentation design

This page describes how pictures, widgets, and web pages reach the window, and how input finds the layer it belongs to. Game screens are a part of the [game engine](game-engine.md).

Decisions: [ADR-002](../architecture/adr/ADR-002-engine-owned-rendering.md), [ADR-006](../architecture/adr/ADR-006-wry-web-panels.md), [ADR-008](../architecture/adr/ADR-008-layered-input-focus.md), [ADR-028](../architecture/adr/ADR-028-detachable-native-modules-and-wry-presentation.md), [ADR-049](../architecture/adr/ADR-049-the-ui-module-follows-the-desktop-look.md), [ADR-079](../architecture/adr/ADR-079-drawing-input-and-sound-belong-to-the-engine-not-to-the-game-parts.md), [ADR-082](../architecture/adr/ADR-082-one-widget-tree-drawn-by-the-engine-for-native-modules-and-extensions.md).

## Purpose

Owners describe what to show and the engine shows it. No owner touches a graphics or widget library, so a guest can draw without leaving its sandbox and a backend can be replaced without changing an owner. There are three ways to present, and one window may use all of them:

| Way              | Module   | Suits                                |
| ---------------- | -------- | ------------------------------------ |
| Drawing commands | renderer | Games and custom drawing             |
| Widgets          | ui       | Application screens, settings, tools |
| Web pages        | web      | Interfaces built with web technology |

## Behaviour

### Drawing

- The commands an owner publishes in one frame are its **batch**, whatever layers they name. Layers are drawn from the lowest number up; inside one layer, owners keep the order in which they first drew.
- A batch replaces the owner's earlier batch and stays until replaced or cleared. A paused owner therefore keeps its picture.
- One camera, with a position and a zoom, applies to world drawing. Extra views split the window. Screen-space commands ignore the camera.
- The renderer has a fixed logical canvas and scales it to the window. It announces the canvas and display changes on `renderer/*`.
- A capture request is answered with the next frame as a PNG: either the canvas with its widgets, or the window as the system shows it, web panels included.

### Widgets

- An owner shows a tree of containers and widgets each frame. A frame without a tree shows none.
- A tree is a **window**, floating, one or more per owner, or the **screen**, which fills the application's window. One owner holds the screen until it stops showing one.
- A guest publishes the tree and a native module passes it to the `ui` service. Both are drawn alike.
- The module keeps what the owner does not model, such as scroll position, focus, and animation, under the widget's id.
- Every widget is drawn by a registered **kind**. The shipped widgets are registered first, and an application may add its own or replace one.
- Images are uploaded once and named by a handle.
- Without a display, widgets are drawn by the processor. They look the same except for rare colours that only add light, which it cannot mix.
- The look follows the desktop: its font, light or dark mode, accent colour, and spacing, re-read when they change. Size follows the display's scale and a zoom a native owner may set.

### A widget event, step by step

**Starts when** an owner shows a widget tree: a guest publishes it on `ui/spec`, a native module passes it to the `ui` service.

```mermaid
sequenceDiagram
    participant Owner
    participant Ui as ui
    participant Renderer
    Owner->>Ui: widget tree
    Ui->>Renderer: meshes
    Ui-->>Owner: event
    Owner->>Ui: next tree
```

1. The **ui** module keeps the tree until the next tick.
2. Input arrives through the frame's input step. The module claims an event when the pointer or keyboard is over its widgets, so the game below does not see it. A key no widget uses also goes to the owner of the screen on `ui/key`, with the modifiers held. A focused text field keeps the keys that type, edit, and move; every other combination and the function keys pass it.
3. In render, the module lays the tree out, draws it above the scene, and collects what the user did.
4. A native owner takes its events from the service, which hands each owner only its own. A guest's events are published on `ui/<owner>/<event>` (such as `ui/notes_demo/clicked`), so each extension subscribes to its own prefix (`ui/<owner>/*`) and receives only its own widget events.
5. The owner updates its own state and shows a new tree. A tree lasts until the next tick, so an owner that stops showing one has no UI, and a paused application keeps showing what it showed.

What happens when a step fails is under [failure cases](#failure-cases).

### Web panels

- Each panel is a system webview inside the window, above everything the engine draws. Its area follows the window's size.
- A panel belongs to the owner that opened it. Its id only has meaning together with that owner, and the module closes it when the owner stops, reloads, or is quarantined.
- Page and owner exchange JSON through the module. The page has no other way to the bus.
- A page given as text is served from an address of its own, so storage works in it. A page given as a URL is opened as it is.
- On Linux the module selects X11 for both the window and the webview, because Wayland cannot embed one application's view in another. It does so without changing the environment that started programs inherit.
- An application without a window can attach a web presentation to its running kernel and remove it again. Removal closes the window and leaves the kernel running.

### A web panel message, step by step

**Starts when** an owner sends an open command to the `web` endpoint, and then whenever the page or the owner has something to say.

```mermaid
sequenceDiagram
    participant Owner
    participant Web as web
    participant Page
    Owner->>Web: open panel
    Web-->>Owner: opened
    Page->>Web: JSON
    Web-->>Owner: page message
    Owner->>Web: send JSON
    Web->>Page: JSON
```

1. The **web** module creates the panel as a child of the window and publishes `web/panel-opened`.
2. The page posts JSON to the script object the module gave it. The module collects those messages in the render step.
3. It publishes each with the owner and the panel's id. The page never reaches the bus itself.
4. The owner answers with a send that names its panel, and the module delivers the JSON to the page.

What happens when a step fails is under [failure cases](#failure-cases).

### Input

Each event goes from the top layer down until one claims it:

```mermaid
flowchart TD
    Event["Desktop event"] --> Web["Web panel"]
    Web -->|passed on| Ui["Widgets, game screens"]
    Ui -->|unclaimed| Game["input/* messages"]
```

The system itself delivers events over a web panel to the page. The other layers are modules, asked in reverse registration order. An application's own overlay joins the top by being registered last. No message says who has the focus; an owner knows its interface is used from the events it receives.

## Interfaces

- Topics `gfx/*`, `renderer/*`, `ui/*`, and `web/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md). Panels are controlled by direct sends to `web`, so an application without the module gives the caller an error instead of silence.
- The services `draw-target` and `ui` in the [modules design](modules.md#interfaces).
- Two seams for replacement: any module that provides `draw-target` can stand in for the renderer, and the web module works against an interface that the shipped webview library implements, which tests replace.

## Failure cases

| What fails                                             | What happens                                                   |
| ------------------------------------------------------ | -------------------------------------------------------------- |
| A widget of an unknown kind or with bad properties     | It is drawn as nothing and logged once per owner and kind      |
| A second owner shows a screen                          | It is not drawn, and the log names the holder                  |
| An image whose bytes do not match its size             | It is ignored with a warning                                   |
| A panel cannot be opened, or does not exist            | `web/panel-failed` carries the reason, and it is logged        |
| The window cannot be captured                          | The canvas is returned instead, and the answer says so         |
| Web panels and an offscreen window in one composition  | `build` refuses, because a panel needs a visible window        |
| The guest that owns a tree is quarantined              | The tree is not shown again                                    |
| A command is sent to `web` without the module          | The send returns `UnknownEndpoint` at once                     |
| An owner names a panel that is not its own             | It does not reach it: an owner can address only its own panels |
| The owner of a panel stops, reloads, or is quarantined | Its panels are closed; a reloaded guest opens them again       |

## Limits

- One window per application.
- Web panels are always on top: neither widgets nor drawing can cover one.
- A web page loads only while the frame thread is free. Every way of serving a page behaves the same, so a long step leaves a new panel blank until it ends ([roadmap](../roadmap.md)).
- On Linux, web panels need X11 or Xwayland, and an application that starts GTK itself must do it on the frame thread with an X11 display.
- Custom GPU code inside a widget (`PaintCallback`) is skipped and logged once as a warning.
