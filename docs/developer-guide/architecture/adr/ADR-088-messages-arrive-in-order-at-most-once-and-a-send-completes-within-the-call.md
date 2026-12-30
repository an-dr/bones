# ADR-088: Messages arrive in order at most once, and a send completes within the call

Supersedes [ADR-009](archived/ADR-009-delivery-semantics.md) and [ADR-010](archived/ADR-010-synchronous-send.md).

## Problem

Parts build on whatever order and delivery the bus shows, so both have to be stated, or the accidental behaviour becomes the contract. ADR-009 stated them, and gave a direct request a deadline as well.

ADR-010 specified synchronous direct `send` with a wall-clock deadline that bounds every target, native modules included, and left `SendError::Timeout` in the engine while the WebAssembly extension contract (`bones:extension`) has no `timeout` error. Enforcing a wall-clock deadline against an arbitrary hanging native module requires running `Respond::respond` off the frame thread, which introduces thread overhead, thread leaks on stuck handlers, and SDL/window thread-affinity hazards, and forces a breaking ABI bump for every compiled WASM extension.

## Decision

Published messages:

- **Order:** messages from one sender on one topic reach each subscriber in the order they were published. Nothing is promised across senders or topics.
- **Delivery:** at most once. A message is lost when its receiver is not running or is over its allowance (ADR-007), and the log says so. Nothing is sent again.

Direct sends:

`send` remains **synchronous** on the calling thread, without a separate wall-clock deadline of its own:

- The registry looks up the target endpoint by name and invokes `Respond::respond` on the same thread; the reply is the return value, and a target with nothing to say returns an empty reply.
- If the chain of active callers would form a cycle (`A -> B -> A` or `A -> A`), the registry fails the call immediately with `SendError::Cycle`.
- If no endpoint has that name, the registry fails immediately with `SendError::UnknownEndpoint`.
- `SendError` has only `UnknownEndpoint` and `Cycle`, matching `enum send-error` of the `bones:extension` package with no timeout variant.
- Guests remain bounded by their own call deadline (ADR-007): a guest that overruns while answering is quarantined and returns an empty reply. Native modules are trusted code compiled into the application and are not preempted.

## Rationale

- Streams of drawing commands and widget events need the order of their sender, and one queue gives it for nothing.
- At most once is honest about hot reload: the gap is real, and hiding it would take unbounded buffers.
- Keeping dispatch single-threaded matches the trust boundary: native modules own the process and often touch frame-thread resources (such as SDL windows or web views), whereas untrusted guests already run under per-call deadlines.
- Removing the unconstructed `SendError::Timeout` variant eliminates the `unreachable!` panic arm in the WASM host and leaves one list of errors for every kind of guest.
- Cycle detection and synchronous return values preserve the zero-frame-latency query semantics that motivated ADR-010.

## Rejected alternatives

- **Guaranteed delivery with buffers and replay** — a nicer reload, for heavy machinery nothing needs yet.
- **No promise about order** — authors could not rely on the order of their own messages.
- **Run `Respond::respond` on a worker thread with `recv_timeout` and bump `bones:extension` to add `timeout`** — would preempt a hanging native module, but adds per-call thread synchronization, leaks threads when a native handler truly blocks forever, conflicts with frame-thread-affine modules, and breaks every compiled WASM extension.
- **Keep `SendError::Timeout` as an unconstructed placeholder** — leaves dead API surface in `bones-engine`, a `timeout` error documented for Lua that can never occur, and an `unreachable!` panic in the WASM host.
