# ADR-082: One widget tree, drawn by the engine, for native modules and extensions

Supersedes [ADR-005](archived/ADR-005-egui-ui-layer.md) and [ADR-048](archived/ADR-048-one-widget-tree-for-native-modules-and-extensions.md).

## Problem

An extension cannot call a widget toolkit through the sandbox, and a native application that owns one writes its own widgets, theme, and title bar. Products should build interfaces from widgets **bones** ships, the same ones from both sides.

## Decision

- **The `ui` module embeds egui** and draws through the renderer's surface, so there is no second rendering path. Owners name widgets, never egui objects.
- **An interface is one tree** of containers and widgets, rooted in a window or in a screen that fills the application's window, with one owner at a time.
- **Two doors, one model.** A native module hands the tree over in Rust through a service. An extension publishes the same tree on `ui/spec`. Both draw identically.
- **The owner rebuilds the tree from its state every frame.** Interactive widgets carry an ID the owner assigns, and events name it. What the owner does not model, such as scroll position, focus, and animation, the module keeps for each ID.
- **A widget names its kind,** and its properties are bytes the kind defines, so adding a kind changes neither the encoding nor the module. The shipped widgets are registered kinds like any other, and an application registers its own.
- **The shipped set is broad:** what ordinary desktop applications need, the title bar included. It grows by addition.

## Rationale

- Immediate mode fits execution driven by events and ticks ([ADR-004](ADR-004-event-driven-execution.md)).
- One model keeps extensions and native code equal, and keeps captures, tests, and agent tools the same for both.
- A registry gives products an escape without a fork.
- egui is Rust, mature, and independent of a backend, and can still be replaced behind `ui/*`.

## Rejected alternatives

- **Dear ImGui.** A C++ dependency for no gain.
- **Interfaces from `gfx/*`.** Every extension reinvents widgets, layout, and input.
- **A retained tree with differences.** A larger protocol, for a cost nobody has measured.
- **Encoded messages for native code too.** Native screens would encode and decode every frame for nothing.
- **A native widget library beside a small vocabulary.** Extensions and applications would get different widgets.
- **Callbacks in the tree.** An extension cannot send closures.
