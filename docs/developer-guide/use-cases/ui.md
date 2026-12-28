# Use cases: interfaces

An interface is everything an application shows in its window: widgets, web pages, and drawings of its own, alone or together. **bones** draws application interfaces from widgets it ships, so a product never writes its own widget code to get an ordinary desktop screen ([ADR-082](../architecture/adr/ADR-082-one-widget-tree-drawn-by-the-engine-for-native-modules-and-extensions.md)). Both kinds of product in [bones-develop.md](bones-develop.md) use the same widgets: an extension product describes them in messages, and a native application hands them to the engine in Rust.

## Building an interface from widgets

### UC-UI-01: Build a desktop application screen from bones widgets

- **Actor**: application developer, AI agent.
- **Goal**: a whole-window application interface (title bar, panels, lists, image grids, forms, dialogs) without writing widgets.
- **Flow**: each frame, build the screen from the application's state out of **bones** widgets and layouts, then handle the events **bones** returns, each naming the widget that produced it.
- **Success**: the window shows the screen, and clicks, edits, selections, and drops arrive as events for the named widgets.

### UC-UI-02: Show a panel from an extension

- **Actor**: extension author, AI agent.
- **Goal**: a tool, inspector, or settings panel from a WASM extension, in any language.
- **Flow**: publish the panel's widgets on `ui/spec` each frame it should be visible; read the interaction events published back.
- **Success**: the panel floats in the window with the same widgets a native application gets, and what the user does in it is published with the ids of the panel's widgets.

### UC-UI-03: Pick an icon by name

- **Actor**: application developer, product developer, AI agent.
- **Goal**: put a recognisable icon on a button or label without drawing or bundling one.
- **Flow**: name the icon from the bundled set (for example trash, folder-open, settings).
- **Success**: the icon is drawn in the current text colour at the widget's size.

### UC-UI-04: Add a widget bones does not ship

- **Actor**: application developer.
- **Goal**: one widget specific to the product, used next to the standard ones.
- **Flow**: register a widget kind with the engine when composing it, then place that kind in the screen like any other widget.
- **Success**: the widget is drawn and reports events like the standard ones; no **bones** source was changed.

## Looking native

### UC-UI-05: Follow the desktop's look

- **Actor**: application developer.
- **Goal**: the interface resembles the desktop it runs on: Windows, KDE, GNOME, or COSMIC.
- **Flow**: compose the ui module with the native look (the default).
- **Success**: the interface uses the system font, light or dark mode, the accent colour, and the desktop's spacing and corners, and follows a change of mode or accent while running. Opting out gives egui's own look.

### UC-UI-06: Draw the window's own title bar

- **Actor**: application developer.
- **Goal**: a title bar drawn by the application, as modern desktop applications have, without losing window management.
- **Flow**: put the title bar widget first in the screen's top panel.
- **Success**: the system frame is gone; dragging the bar moves the window, edges resize it, the desktop's snapping works, and the caption buttons minimise, maximise, and close.

## Other ways to show something

### UC-UI-07: Use web technology for an interface

- **Actor**: application developer, AI agent.
- **Goal**: a panel or a whole window made of HTML, with logic in Rust or in an extension.
- **Flow**: open a web panel with the page's files; exchange JSON with the page.
- **Success**: the page is shown inside the window, messages arrive on both sides, and the page has no other access to the application.

### UC-UI-08: Draw an interface of its own

- **Actor**: application developer, AI agent.
- **Goal**: an interface, or a part of one, that looks like nothing the widgets offer.
- **Flow**: load images; each frame, draw any shapes, pictures, and text, each on a layer; read the mouse and the keys to react to the user.
- **Success**: the drawing appears in the order of its layers and keeps its proportions when the window is resized, and input that no widget took reaches the application.
