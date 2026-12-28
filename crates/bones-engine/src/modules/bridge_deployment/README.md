# Deployment bridge module

Puts an application's [deployment](../../../../bones-engine-lib-deployment/README.md) on the bus: `deployment/request` in, `deployment/result` out ([ADR-086](../../../../../docs/developer-guide/architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md), [ADR-071](../../../../../docs/developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)). Reached through `bones-engine`'s `deployment` feature; `deployment-download` adds built-in HTTPS.

**Using it:** [Installing and updating](../../../../../docs/user-guide/app/deployment.md) in the user guide.

## Working on it

- A guest chooses an action, never an installation identity, executable, registration, or release URL; those are fixed by the composition. Keep it so: a guest that could choose the URL could install any binary ([ADR-086](../../../../../docs/developer-guide/architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md)).
- Bus requests and trusted startup calls run the same `Installation`; filesystem and network work runs off the frame thread, so results arrive in completion order.
- `LastApplied` reads the former `install` and `upgrader` state when the `deployment` state is absent, then records under `deployment`.

Run `cargo test -p bones-engine --features deployment --lib modules::bridge_deployment`.
