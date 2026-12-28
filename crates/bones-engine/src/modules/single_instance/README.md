# Single instance

One instance per user for a desktop application ([ADR-035](../../../../../docs/developer-guide/architecture/adr/ADR-035-single-instance-is-a-per-user-local-socket-claimed-before-the-engine.md)). Reached through `bones-engine`'s `instance` feature: the claim is `bones_engine::instance::claim`, and `.single_instance(primary)` adds the module.

**Using it:** [Single instance](../../../../../docs/user-guide/app/single-instance.md) in the user guide.

## Working on it

The module has two halves that run at different moments: `claim`, which runs in `main` before any bus or window exists, and `InstanceModule`, which drains `Primary::incoming()` once per frame without blocking, publishes each handoff as `instance/launched`, and raises the window through the `window-control` service. A headless composition has no such service and only publishes.

If another account created the pipe name on Windows, the claim returns a `Primary` that is not listening, and nothing is handed to the other account.

### Mechanism

| Platform     | Endpoint                                                                                                                                                                                                                                         |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Windows      | Named pipe `\\.\pipe\bones-single-instance-<user-sid>-<app_uid>`; its first instance is the claim, created with `FILE_FLAG_FIRST_PIPE_INSTANCE` and refusing remote clients                                                                      |
| Linux, macOS | Unix domain socket `bones-single-instance-<app_uid>.sock` in `$XDG_RUNTIME_DIR`, or in a private `bones-single-instance-<uid>` folder under the temporary directory when that is unset; a `.lock` file beside it serialises stale-claim recovery |

The handshake: the instance sends its process id, the launch sends one length-prefixed frame of the working directory and the arguments, and the instance acknowledges once the handoff is queued. On Windows the launch calls `AllowSetForegroundWindow` with that process id before sending, because Windows otherwise refuses to raise another process's window. A frame is capped at 1 MiB.

A working directory that is not valid UTF-8 is passed lossily.

macOS compiles and is untested; it is not a release target.

Run `cargo test -p bones-engine --features instance --lib modules::single_instance`.
