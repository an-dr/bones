# AI bridge module

The kernel's `ai` feature (`modules/bridge_ai`): a bridge module putting [bones-engine-lib-ai](../../../../bones-engine-lib-ai/README.md) on the bus ([ADR-087](../../../../../docs/developer-guide/architecture/adr/ADR-087-ai-setup-is-an-optional-library.md), [ADR-071](../../../../../docs/developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)). The [user guide page](../../../../../docs/user-guide/ai/setup.md) describes the requests, the answers, and how an application composes it.

- All file work runs on one thread, in the order of the requests. At most 64 wait; a further one is answered with an error.
- The workspace is set by native code through the `Workspace` handle. No message can change it, because a guest that chose the path could write into any folder ([ADR-087](../../../../../docs/developer-guide/architecture/adr/ADR-087-ai-setup-is-an-optional-library.md)).
- The bridge module holds no domain behaviour beyond queueing and publishing; what a request does is tested in `bones-engine-lib-ai`.

Run `cargo test -p bones-engine --features ai --lib modules::bridge_ai` from the repository root.
