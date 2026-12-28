# UI

egui integration ([ADR-005](../../../../../docs/developer-guide/architecture/adr/ADR-005-egui-ui-layer.md), [ADR-048](../../../../../docs/developer-guide/architecture/adr/ADR-048-one-widget-tree-for-native-modules-and-extensions.md)): draws each owner's widget tree in an embedded egui context, reports interaction events back, and submits the tessellated output to `renderer` through the `draw-target` service.

**Using it:** [Widget UI](../../../../../docs/user-guide/app/ui.md) in the user guide.

Every widget is drawn through a registry of kinds. `standard/` holds the standard ones; an embedder adds its own by implementing `Kind` and calling `Ui::register`, and the re-exported `egui` is the version to draw with.

- Immediate-mode behaviour, the widget vocabulary, and input claiming: [docs/developer-guide/design/presentation.md](../../../../../docs/developer-guide/design/presentation.md).
- Message field layouts: [wit/docs/wire-format.md](../../../../bones-engine-messages/wit/docs/wire-format.md).

The service wiring and frame phases are in [docs/developer-guide/design/modules.md](../../../../../docs/developer-guide/design/modules.md).
