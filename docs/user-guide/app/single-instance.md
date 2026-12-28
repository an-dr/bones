# Single instance

This page shows how to keep one running copy for each user. A second launch — double-clicking the icon again, opening a file with the application — hands its arguments and working directory to the copy already running and exits, and the running one comes to the front.

**Kernel feature:** `instance` · **Builder:** `instance::claim(...)` in `main`, then `.single_instance(primary)` · **Example:** [single-instance-app](../../../examples/embedding/single-instance-app/README.md)

## The idea

It works in two steps at two different moments:

1. **The claim, first thing in `main`.** Before any window opens, `claim` decides whether this process is *the* instance. If another one is running, it hands over this launch's arguments and returns `HandedOff`; the process exits without ever showing a window.
2. **Later launches, on the bus.** The instance that won the claim publishes each handoff as `instance/launched` and raises its window.

The claim uses no bus and no window, which is what lets it run before `Kernel::new()`: a second instance that has already opened a window has already failed.

## Try it

<!-- generated: snippet examples/guide/app/src/single_instance.rs#claim -->

```rust
use bones_engine::instance::{claim, Claim, Handoff};
use std::time::Duration;

let handoff = Handoff {
    args: std::env::args().skip(1).collect(),
    cwd: std::env::current_dir()?,
};
match claim("myapp", handoff, Duration::from_secs(2))? {
    Claim::HandedOff => return Ok(()),
    Claim::Primary(primary) => Kernel::new()
        .window("myapp", 800, 600)
        .single_instance(primary)
        .run()?,
}
```

<!-- /generated -->

Run it twice: the second run exits at once, and the first one comes to the front and publishes `instance/launched` with the second run's arguments.

## How to

### Open what a later launch asked for

Subscribe to `instance/launched`; it carries the arguments and the launching process's working directory. Your own startup arguments are not published: read them yourself.

### Choose the application id

The first argument of `claim` identifies the *application*, not one run of it: every launch passes the same value, which is how a later launch finds the running one and what keeps two **bones** applications apart. Use 1 to 64 ASCII letters, digits, `.`, `_`, or `-`, normally the executable's name. It is scoped to the current user for you.

## Reference

| Situation                                          | `claim` returns                                               |
| -------------------------------------------------- | ------------------------------------------------------------- |
| nobody holds the id                                | `Primary`, listening                                          |
| a live instance holds it                           | `HandedOff`, after the instance acknowledged the handoff      |
| the instance crashed                               | `Primary`: the stale claim is taken over                      |
| the instance does not acknowledge within `timeout` | `Primary` that is not listening: this process runs on its own |
| an invalid id, or an unusable runtime folder       | `Err`; starting normally is still a valid response            |

Dropping the `Primary` releases the claim. A handoff frame is capped at 1 MiB.

<!-- generated: topics instance/ -->

| Topic               | Fields        | What it does                                                                                           |
| ------------------- | ------------- | ------------------------------------------------------------------------------------------------------ |
| `instance/launched` | `cwd`, `args` | Published by the running instance when a later launch handed over its arguments and working directory. |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

| Platform     | Endpoint                                                                                   |
| ------------ | ------------------------------------------------------------------------------------------ |
| Windows      | a named pipe per user and application, refusing remote clients                             |
| Linux, macOS | a Unix domain socket in `$XDG_RUNTIME_DIR`, or a private folder under the temporary folder |

## Limits

- macOS is neither built nor tested.
- A working directory that is not valid UTF-8 is passed lossily.

## Go deeper

- Decision: [ADR-035](../../developer-guide/architecture/adr/ADR-035-single-instance-is-a-per-user-local-socket-claimed-before-the-engine.md).
- [The module](../../../crates/bones-engine/src/modules/single_instance/README.md) — the handshake and platform mechanism.
