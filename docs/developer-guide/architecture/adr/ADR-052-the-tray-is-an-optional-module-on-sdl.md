# ADR-052: The tray is an optional module on SDL

## Problem

An application that keeps running with its window closed needs a tray icon to come back from. The platform design named a tray with `tray/*` events, but none existed, so each application wrote its own with a separate library, one desktop at a time. Those libraries need event loops of their own, such as GTK's on Linux, which the engine does not run.

## Decision

- **A native module, `bones-module-tray`, behind the `tray` feature**, off by default. The platform is no bus endpoint, so the tray is a module beside it rather than part of it.
- **On SDL's own tray API**, which SDL drives from the event pump the engine already runs: the Windows notification area, the macOS menu bar, and on Linux the StatusNotifierItem tray through AppIndicator, which SDL loads at run time.
- **The icon is the composition's**, given as a PNG when the module is built. **The menu is the bus's**: `tray/menu` replaces the tooltip and every entry (actions, check marks, separators, disabled entries), and the module publishes `tray/selected` with the picked entry's id.
- **Running in the tray is the tray's to decide.** Optionally, closing the window hides it and the window opens hidden. The module applies both only when its icon exists, so a desktop without a tray never loses the window; `window-control` shows it again.
- **Optional at run time.** Where the desktop has no tray, the module logs once and does nothing, so no application depends on one.

## Rationale

SDL already owns the window, input, and event pump, so its tray needs no second loop, works on every desktop SDL supports, and adds no dependency. A menu set by message lets a native module or an extension own it with the same contract.

## Consequences

SDL's tray has no event for clicking the icon itself, so the menu is the only way in; an application offers "Show" as an entry.

## Rejected alternatives

- **A separate tray library**: a second event loop on Linux, and no tray there without GTK.
- **The tray inside the platform**: it would need a bus endpoint the platform does not have.
- **The menu fixed at build time**: entries such as a check mark change while running.
- **Close-to-tray as a window option**: the platform cannot know whether a tray exists, so a desktop without one would lose the window.
