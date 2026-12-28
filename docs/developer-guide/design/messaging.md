# Messaging design

This page describes the bus: how a message is addressed, queued, delivered, and limited. The guarantees every part may rely on are in [concepts](../architecture/concepts.md#bus-guarantees).

Decisions: [ADR-003](../architecture/adr/ADR-003-hybrid-messaging.md), [ADR-009](../architecture/adr/ADR-009-delivery-semantics.md), [ADR-010](../architecture/adr/ADR-010-synchronous-send.md), [ADR-016](../architecture/adr/ADR-016-typed-core-messages.md), [ADR-080](../architecture/adr/ADR-080-one-bus-with-one-adapter-per-endpoint-and-deferred-dispatch.md).

## Purpose

The bus is the only way modules and guests reach each other. It carries messages without knowing what they mean, so a part can be added, replaced, or left out without the others changing. It holds two directories: who subscribed to which topics, and which name answers direct sends.

## Behaviour

### Published messages

1. A part publishes a topic and a payload. The bus stamps the sender's name and puts the message at the end of one queue.
2. At the next dispatch the runner takes the queue in order and hands each message to every endpoint with a matching pattern.
3. Each endpoint has one adapter for its whole life. Its lock keeps two deliveries from overlapping, and it holds the patterns, so subscribing and releasing are changes to a list.
4. Messages published during the dispatch join the queue. Between frame phases the runner repeats until the queue is empty.

A pattern is an exact topic or a prefix ending in `*`, such as `input/*`.

### Direct sends

A send skips the queue. The registry finds the endpoint by name and calls it on the same thread, and the reply is the return value. It keeps the chain of endpoints now waiting, which is how it recognises a cycle before entering it.

### A direct send, step by step

**Starts when** a part needs an answer and names the endpoint that has it.

```mermaid
sequenceDiagram
    participant Caller
    participant Registry
    participant Target
    Caller->>Registry: send
    Registry->>Target: the payload
    Target-->>Registry: reply
    Registry-->>Caller: reply
```

1. The caller passes the endpoint's name and a payload. For a guest, the host checks its permissions and stamps its name first.
2. The registry checks that the name exists and is not already part of the running chain of calls.
3. The registry calls the target's `respond` with the payload. The target answers on the same thread, and the reply is the return value of `send`. A target with nothing to say returns an empty reply.

What happens when a step fails is under [failure cases](#failure-cases).

### Allowances

A guest's endpoint has two counters for each frame: messages delivered to it and messages it published, 1,024 each unless the application sets others. The runner resets them when a frame starts. A message over the allowance is dropped and counted, and the guest host then quarantines the guest. Native modules have no counters.

## Interfaces

A message carries a topic, the sender's name, an optional correlation number the engine's own answers use, and a payload. A direct send has a sender and a payload but no topic.

A topic's prefix says who owns its meaning:

| Prefix                                                                              | Owner                                       | Direction                                            |
| ----------------------------------------------------------------------------------- | ------------------------------------------- | ---------------------------------------------------- |
| `core/*`                                                                            | runner and guest hosts                      | out: tick, phases, lifecycle; in: extension commands |
| `window/*`, `input/*`                                                               | platform                                    | out                                                  |
| `gfx/*`                                                                             | renderer                                    | in                                                   |
| `renderer/*`                                                                        | renderer                                    | out: canvas, display, captures; in: capture requests |
| `ui/*`                                                                              | ui                                          | in: trees and images; out: what the user did         |
| `web/*`                                                                             | web                                         | out; commands are direct sends to `web`              |
| `audio/*`                                                                           | audio                                       | in: sounds and volumes; out: volumes                 |
| `os/*`, `deployment/*`, `ai/*`                                                      | the module of that name                     | in: requests; out: results                           |
| `tray/*`, `instance/*`, `window-manager/*`                                          | the module of that name                     | both, except `instance/*`, which is out only         |
| `persistence/save`                                                                  | persistence                                 | in; loading is a direct send to `persistence`        |
| `game-core/*`, `game-behaviours/*`, `game-area/*`, `game-input/*`, `game-effects/*` | that game engine part                       | both                                                 |
| `game-states/*`, `game-inspector/*`, `game-ui/*`                                    | that game engine part                       | both                                                 |
| `game/event`                                                                        | nobody: named events between a game's parts | both                                                 |
| anything else                                                                       | the application and its guests              | theirs                                               |

The fields and bytes of each topic are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md), generated from the message library. The payload of every other topic is private to the parts that use it.

## Failure cases

| What fails                                                                                     | What happens                                                                                           |
| ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| Nobody subscribes to a published topic                                                         | The message disappears. For a guest's message the host says so in the log                              |
| A payload does not decode                                                                      | The receiver ignores it; the guest host reports it with the section of the wire format                 |
| A message is queued for an endpoint that has left                                              | It is dropped                                                                                          |
| Parts keep answering each other within one dispatch                                            | After 256 rounds the runner logs a warning and goes on; what is left is delivered at the next dispatch |
| A send names an unknown, denied, or quarantined endpoint, or a module the application left out | The caller gets `UnknownEndpoint` at once                                                              |
| A chain of sends returns to a part already waiting in it, or a part sends to itself            | The caller gets `Cycle` at once, because waiting would never end                                       |
| A target fails while answering                                                                 | The reply is empty, and a guest is quarantined afterwards                                              |

## Limits

- Delivery is on the frame thread only, so a slow receiver delays every other one.
- A payload is copied when it enters and leaves a sandbox. Large data belongs in a one-time load, not in a message per frame.
- There is no replay: a part that subscribes late has missed what was published before.
- A chain of sends has no deadline as a whole; each guest in it has its own.
- Any subscriber sees a published answer. Do not put a secret in one.
