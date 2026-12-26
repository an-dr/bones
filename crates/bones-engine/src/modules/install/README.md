# Install

Puts an application's [installation](../../../../bones-engine-lib-deployment/README.md) on the bus: `install/request` in, `install/result` out ([ADR-068](../../../../../docs/developer-guide/adr/ADR-068-deployment-is-a-library.md)). Reached through `bones-engine`'s `install` feature; `install-download` adds built-in HTTPS.

**Using it:** [Installing and updating](../../../../../docs/user-guide/app/install.md) in the user guide.

## Working on it

- A guest chooses an action, never an installation identity, executable, registration, or release URL; those are fixed by the composition. Keep it so: a guest that could choose the URL could install any binary ([ADR-037](../../../../../docs/developer-guide/adr/ADR-037-the-update-flow-is-functions-and-its-bus-module-owns-the-download.md)).
- Bus requests and trusted startup calls run the same `Installation`; filesystem and network work runs off the frame thread, so results arrive in completion order.
- `LastApplied` reads the former `upgrader` state when the `install` state is absent, then records under `install`.

Run `cargo test -p bones-engine --features install --lib modules::install`.
