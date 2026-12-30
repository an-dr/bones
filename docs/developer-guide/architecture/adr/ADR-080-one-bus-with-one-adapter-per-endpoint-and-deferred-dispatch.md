# ADR-080: One bus with one adapter per endpoint and deferred dispatch

Supersedes [ADR-013](archived/ADR-013-bus-on-pubsub-bus.md) and [ADR-015](archived/ADR-015-deferred-dispatch-remains-mandatory.md).

## Problem

A handler that publishes in response to a message is normal here. If delivery happens inside that call, the bus calls back into a handler that is still running: a deadlock, or state seen half changed.

## Decision

- **The bus wraps `pubsub-bus`.** Topics are strings; prefix patterns are matched on the **bones** side.
- **Each endpoint has one persistent adapter,** registered for the endpoint's lifetime. Subscribing and releasing change the adapter's pattern set. The adapter's lock serialises the endpoint's handler.
- **A handler never publishes directly.** Its messages are queued, and the frame loop's dispatch is the only caller of the underlying `publish`, outside any handler. This is permanent, whatever `pubsub-bus` does.
- **An envelope names its sender** by the endpoint's registered name, stamped by the bus and not by the sender.

## Rationale

- The lock an endpoint holds while it handles a message is the one a nested delivery would need. Making that safe takes a reentrant lock and lets a handler observe itself half way through a change; a queue makes it impossible instead.
- One queue drained in arrival order is also where per-sender order comes from ([ADR-088](ADR-088-messages-arrive-in-order-at-most-once-and-a-send-completes-within-the-call.md)).
- One adapter keeps release simple, "stop matching", and gives a handler one caller at a time.

## Rejected alternatives

- **Publishing from inside a handler** once the library allows it. The deadlock is in the endpoint's own lock, not in the library's.
- **A subscriber per subscription.** Release would depend on removal in the library, and one endpoint's handlers could run at once.
