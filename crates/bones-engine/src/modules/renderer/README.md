# Renderer

Executes `gfx/*` draw commands against one SDL window ([ADR-002](../../../../../docs/developer-guide/architecture/adr/ADR-002-engine-owned-rendering.md)). Takes the window from `platform` rather than opening its own, and decodes commands with `bones-engine-messages`.

- Behaviour, layering, and the retained-batch model: [docs/developer-guide/design/presentation.md](../../../../../docs/developer-guide/design/presentation.md).
- Command field layouts: [wit/docs/wire-format.md](../../../../bones-engine-messages/wit/docs/wire-format.md), which specifies them for every language.

`gfx/set-camera` is the main view of the world. `gfx/set-view` adds others: the scene is drawn again for each, clipped to its rectangle and through its own camera, in the order of their numbers; view `0` only places the main camera's rectangle. What is drawn in screen space is drawn once, above every view.

Implementation notes live in the source doc comments — `Renderer`'s own explains why it is wrapped in `SendWrapper` rather than being `Send` on its own.
