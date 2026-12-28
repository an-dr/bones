# Web

Optional native web-panel module ([ADR-006](../../../../../docs/developer-guide/architecture/adr/ADR-006-wry-web-panels.md)): owns panels per extension, bridges bus messages and page JSON, and closes an owner's panels when it faults, reloads, or stops.

**Using it:** [Web panels](../../../../../docs/user-guide/app/web.md) in the user guide.

- Panel lifecycle, the page bridge, the backend seam, and the detachable presentation: [docs/developer-guide/design/presentation.md](../../../../../docs/developer-guide/design/presentation.md).
- Message field layouts: [wit/docs/wire-format.md](../../../../bones-engine-messages/wit/docs/wire-format.md).

The `web` feature constructs the wry backend from the application's SDL window, before that window moves into the renderer.
