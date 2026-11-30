# ADR-053: Window management is mechanism in a module

## Problem

A product that manages other applications' windows, such as a tiler or a window switcher, needs the desktop's windows, monitors, global hotkeys, and drawing above the windows. Each desktop exposes these differently, and some refuse parts of them. Guests cannot reach the operating system, and policy such as a layout changes far more often than the mechanisms it rests on.

## Decision

- **`bones-module-window-manager` offers mechanisms on the bus**, behind the `window-manager` feature: it reports windows, focus, drags, and monitors, and acts on requests to move, focus, minimize, and restore windows, register global hotkeys, and draw overlays and popup menus. Decisions such as layout belong to guests.
- **Its messages are core messages**, `window-manager/*` in `bones-messages`, encoded like every other core topic. Lua guests read them as tables through `bones.decode` and `bones.encode`.
- **Capabilities are separate**: list, move, focus, minimize, hotkeys, overlays, and menus. A backend reports what its desktop allows, and a request it does not allow is ignored.
- **One backend per desktop** behind one `Backend` trait, chosen at run time; a desktop without one reports every capability off.
- **What a guest registered is its own**: hotkeys, overlays, and menus are released when it stops, faults, or reloads without asking for them again.

## Rationale

Mechanism in Rust and policy in guests means a layout change is a guest edit, never an engine release, and one module serves every window-managing product. Encoding the messages like every other core topic keeps one wire format, one specification, and one set of conformance tools. Separate capabilities let a guest adapt to a desktop that reports windows but keeps their placement to itself.

## Rejected alternatives

- **Each product binds the operating system itself**: every product would repeat the hardest platform code.
- **JSON payloads for this module**: a second encoding inside the core, outside the specification and its tools.
- **One `windows` capability**: hides which requests a desktop refuses.
