# Presentation design

Detailed design of the three presentation backends and input routing. Decisions: [ADR-002](../architecture/adr/ADR-002-engine-owned-rendering.md) (engine-owned rendering), [ADR-005](../architecture/adr/ADR-005-egui-ui-layer.md) (egui layer), [ADR-006](../architecture/adr/ADR-006-wry-web-panels.md) (web panels), [ADR-008](../architecture/adr/ADR-008-layered-input-focus.md) (layered focus), [ADR-048](../architecture/adr/ADR-048-one-widget-tree-for-native-modules-and-extensions.md) (one widget tree), [ADR-049](../architecture/adr/ADR-049-the-ui-module-follows-the-desktop-look.md) (desktop look).

## The three backends

| Topic prefix | Backend           | Extension sends          | Extension receives     |
| ------------ | ----------------- | ------------------------ | ---------------------- |
| `gfx/*`      | SDL renderer      | draw-command batches     | (input via `input/*`)  |
| `ui/*`       | egui widget layer | widget specs (per frame) | interaction events     |
| `web/*`      | wry web panels    | panel lifecycle + JSON   | JSON from its frontend |

One extension may use several backends at once (e.g. a game on `gfx/*` with a settings dialog on `ui/*`).

## gfx — draw commands

RGBA primitive colors use alpha blending over the scene below them, including screen-space rectangles used by fades and effects.

- An extension publishes an ordered **batch** of draw commands per frame, tagged with a **layer** number. The renderer draws layers bottom-up, and within a layer, batches in arrival order (per-sender FIFO makes each extension's own stream deterministic).
- A batch fully replaces that extension's previous batch on the same layer — retained until replaced, so a paused extension keeps its last frame visible.
- `gfx/clear-draw-batch` publishes an explicit empty batch for its sender, removing only that sender's retained draws on the next render pass.
- `renderer/logical-canvas` announces the renderer's fixed coordinate space whenever an extension loads or reloads.
- A single world-to-screen camera transform (position + zoom) applies to every draw — one viewport for the whole scene, not per-extension or per-layer.
- The command vocabulary (clear, sprite, shapes, text, …) is a versioned core API; its exact set is an implementation-increment concern.
- `renderer/capture` asks for the next presented frame, and the renderer answers on `renderer/captured` with a PNG. The canvas scope is what it composited, egui included, read back before the frame is shown. The window scope is the whole window once shown, web panels included, read from the system: `PrintWindow` on Windows, `GetImage` on X11 and Xwayland. A native Wayland window has no web panels, so its canvas is its window. Where the window cannot be read, the reply carries the canvas and says so. A window opened with `Kernel::offscreen` draws into memory through SDL's offscreen video driver, so capture works with no display at all: in tests (the `test-render` feature) and on a CI machine. It cannot have web panels, which need a visible parent window, so `build` refuses `.offscreen()` with `.web()`.
- A product may implement game menus and HUD behavior in its app or guest, using the `gfx/*` and `input/*` contracts. Bones does not prescribe a shared game UI generator (ADR-055).

## ui — widgets

- Immediate-mode: the owner rebuilds its widget tree each frame it wants UI visible; no tree this frame = no UI drawn (ADR-048).
- A tree is rooted in a **Window**, a floating panel each owner may have, or a **Screen**, the whole window with top, side, bottom, and central panels. One owner holds the Screen at a time; a second claim is refused with an error naming the holder, and Windows float above it.
- Two doors: an extension publishes the tree encoded on `ui/spec`; a native module hands it over in Rust through the `ui` service. The same tree draws the same way through either.
- Interactive widgets carry an owner-assigned id. Events name that id: published as `ui/*` to an owning extension only, returned directly to an owning native module. Scroll position, focus, and animation progress are kept by the module per id, so the owner models only its own state.
- Every widget is drawn through a registry of widget kinds. The standard set is registered first; a native application registers more when composing the engine, and an unknown kind in a tree is reported once with its name and drawn as nothing.
- Images are uploaded once and referred to by handle, so a tree never carries pixels.
- The standard set is versioned like the draw-command set; adding a widget is a minor ABI change, changing an encoding a major one.
- The look follows the desktop by default: system font, light or dark mode, accent colour, and the desktop's spacing and corners, refreshed when the system changes them (ADR-049). Icons are Lucide, picked by name.
- Trees are drawn in the order their owners first showed them; that order also decides the first Screen claim.
- egui output is drawn by the renderer above all gfx layers, at the display's scale times an interface zoom a native owner may set through the `ui` service.

## web — panels

- Panel lifecycle: an extension directly sends typed open (with inline HTML or a URL), close, or navigate commands to the `web` endpoint; the core confirms via `web/*` events. A missing optional module is therefore an immediate `UnknownEndpoint`, not a silently ignored publish.
- Each panel belongs to exactly one extension and is closed automatically when its owner unloads. Panel ids are local to that owner. Events include both the host-derived owner and panel id because bus topics are broadcast.
- Messages between the extension and its page are opaque JSON, bridged between the bus and the page's script environment. The page cannot reach the bus directly — everything passes through (and is attributable to) the owning extension.
- Panels are OS webviews composited above the SDL content as native children of the resizable SDL window on supported desktop window systems. Their bounds track the live client area.
- A service embedder may attach a temporary wry presentation to its existing headless engine's bus. Closing removes the `web` endpoint and destroys the native window; reopening creates a fresh presentation without rebuilding or restarting that engine.
- An `Html` panel is served over a custom protocol rather than set as a document string, so the page loads at a real origin and can use storage and anything else subject to a same-origin check. A `Url` panel navigates as given.
- No panel loads while the frame thread is busy. Measured on Windows, a page waits for that thread whatever serves it — a custom protocol, a `data:` URL, or a loopback HTTP server alike — so a long step on the frame thread, such as loading a large extension, leaves a newly opened panel blank until it ends ([roadmap](../roadmap.md#panels-that-paint-while-the-frame-thread-is-busy)).

The webview itself sits behind a backend interface, and the protocol half — panel ownership, command decoding, lifecycle events, closing a faulted owner's panels — does not depend on it. That is what lets its tests run without a webview, and what makes the wry implementation replaceable rather than assumed. An application without web panels leaves the `web` feature off and needs no webview system libraries.

## GTK platforms

Child web panels require an X11 SDL window and an X11 GTK display. On Linux the engine selects both when web panels are composed — SDL's video driver through an SDL hint and GTK's backend through GDK — so a Wayland session needs only Xwayland, with no variable set by the user or the application. Neither selection writes the process environment, so every program the application starts inherits the user's own `GDK_BACKEND` and `SDL_VIDEO_DRIVER`. A native Wayland GTK display cannot embed these child views. GTK initialization stays on the runner thread; an embedder that already initialized GTK must reuse that thread and an X11 display. The backend pumps GLib without blocking once per frame.

## Input routing

Per ADR-008, events traverse layers top-down; each layer consumes or passes:

```mermaid
flowchart TD
    E["OS input event"] --> W{"Web panel hit?"}
    W -- consumed --> X1["handled by page"]
    W -- pass --> U{"egui claims it?"}
    U -- consumed --> X2["ui/* interaction events"]
    U -- pass --> G["published on input/* topics"]
```

The layers in that diagram are not named anywhere in the frame loop. Each is a module overriding `filter_event`, and the top-down traversal comes from offering the event in reverse registration order (ADR-031): web is composed after ui, which is composed after the renderer, so the offer reaches them in exactly the opposite order. An embedder's own interactive overlay joins the top of the stack by being composed last, with no layer registry to enrol in.

Consequences:

- `input/*` subscribers see only what the upper layers let through — a game never receives the keystrokes typed into a settings dialog above it.
- No focus protocol exists on the bus; extensions that need "is my UI focused" information derive it from their own `ui/*` / `web/*` events.
