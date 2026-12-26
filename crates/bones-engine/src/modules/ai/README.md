# AI

The kernel's `ai` feature: the operations of [bones-ai](../../../../bones-engine-lib-ai/README.md) on the bus. The [user guide page](../../../../../docs/user-guide/ai/setup.md) describes the requests, the answers, and how an application composes it.

- All file work runs on one thread, in the order of the requests. At most 64 wait; a further one is answered with an error.
- The workspace is set by native code through the `Workspace` handle. No message can change it, because a guest that chose the path could write into any folder ([ADR-065](../../../../../docs/developer-guide/adr/ADR-065-ai-setup-is-a-library-behind-a-module-and-a-command.md)).
- The module holds no behaviour beyond queueing and publishing; what a request does is tested in `bones-ai`.

Run `cargo test -p bones-engine --features ai --lib modules::ai` from the repository root.
