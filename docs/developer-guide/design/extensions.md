# Extensions design

Detailed design of the extension model: the contract, state machine, and what a fault or reload does. The extension host is the opt-in `wasm` module ([ADR-081](../architecture/adr/ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md)): everything below applies only to an application that composes it. The default native starter does not include it. What an extension *is* and why it is sandboxed is in [architecture/overview.md](../architecture/overview.md).

Decisions: [ADR-001](../architecture/adr/ADR-001-wasm-component-model.md) (Component Model ABI), [ADR-004](../architecture/adr/ADR-004-event-driven-execution.md) (event-driven execution), [ADR-007](../architecture/adr/ADR-007-watchdog-quarantine.md) (watchdog and quarantine), [ADR-081](../architecture/adr/ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md) (the host is an opt-in module).

## Extension or native module

Both join the same bus and reach every other part through it, so the choice is about cost and trust, not reach:

| Choose          | When                                                                                                                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| An extension    | Product logic you want sandboxed, hot-reloadable, and replaceable; third-party plugins; code in a language other than Rust                                                                              |
| A native module | Infrastructure called often or on hot paths; OS or device access; a native library such as a C logging or codec library; anything that needs direct function calls or files outside a granted directory |

An extension is reached only by messages: a call is encoded, queued, and delivered at the next dispatch, and flow-control budgets fault an extension that floods the bus. That is the price of the sandbox, and it is the wrong price for a library an application calls in a loop.

## What an extension is

A WASM **component** implementing the engine's WIT world. Its **name** (bus endpoint id) is derived from its filename today — no manifest or version yet; one may arrive via a future ADR if the need appears. The name must be unique per engine instance; the host rejects a duplicate at load.

The contract, at concept level:

- **Extension exports:** `init()`, `shutdown()`, `on-message(msg)`, `on-tick(dt)`.
- **Host imports:** `subscribe(topic)`, `publish(topic, payload)`, `send(endpoint, payload) → reply`, `log(level, text)`.

Exact signatures live in the WIT package (`wit/`) once implementation starts; this document intentionally stays above them.

## Execution model

Extensions never own a thread or loop. The host calls their exports:

- `on-message` for every delivered bus message and direct request.
- `on-tick(dt)` each frame — only for extensions subscribed to `core/tick`.
- `shutdown()` once before an orderly runtime unload or reload.
- Handler calls for one extension never overlap: `on-message` and `on-tick` are serialized per extension, so extension authors need no internal locking.

Every call runs under the ADR-007 time budget.

## Lifecycle

The full state machine, including the Faulted state:

```mermaid
stateDiagram-v2
    [*] --> Loaded: component loaded, manifest checked
    Loaded --> Running: init() ok, subscriptions registered
    Loaded --> Faulted: init() error
    Running --> Running: on-message / on-tick
    Running --> Faulted: budget violation or trap (ADR-007)
    Running --> Reloading: file changed / reload request
    Faulted --> Reloading: explicit reload (user or host policy)
    Reloading --> Running: new instance init() ok
    Reloading --> Running: replacement init() error; old instance retained
    Reloading --> Faulted: new instance init() error
    Running --> Stopped: shutdown()
    Stopped --> [*]
```

Every transition is published on `core/lifecycle`, so tooling and other extensions can observe loads, faults, and reloads.

## Runtime activation

`extensions_dir` is scanned recursively into a catalog. Directory names organize distributions but extension identity remains the globally unique file stem. An embedder with an already validated, multi-root catalog may add explicit `(name, path)` entries instead of copying components beneath one directory. Embedders either retain load-all startup behavior or provide a startup allow-list; other catalog entries remain uninstantiated. A startup extension that is missing or fails to load is logged and skipped, and the engine runs on; one named with `required_extension` is loaded at startup too, and its absence or failure fails `build` instead, for an application that is nothing without it.

The embedder may authorize one host-stamped extension sender as the runtime controller. Its typed `core/extensions/load`, `unload`, or `reload` commands are applied after bus dispatch; commands from every other sender are rejected and logged. State changes appear on `core/lifecycle`. A reload attaches its replacement before shutting down the current instance; a failed replacement is logged and leaves the current instance running. Unload calls `shutdown`, preserves messages the hook published for later dispatch, then releases the bus endpoint, direct-send registration, and component instance.

## Permissions

The embedder may deny an extension, by name, a list of topics and endpoints (ADR-042). Each entry is an exact name (`files`) or a prefix ending in `*` (`os/*`), the same syntax as a subscription.

| The extension calls | On a denied target                                                                                          |
| ------------------- | ----------------------------------------------------------------------------------------------------------- |
| `publish`           | the message is dropped                                                                                      |
| `subscribe`         | the subscription is ignored, including a pattern that could match a denied topic (`*`, `os/*`, `os/result`) |
| `send`              | the call fails with `unknown-endpoint`                                                                      |

The extension is not told why. The host logs a warning once per extension and target, naming both. A deny-list survives hot reload and runtime loading, because it belongs to the name, not to the loaded instance. An extension with no deny-list may use every topic and endpoint.

## Faults and quarantine

Per ADR-007: exceeding the per-call time budget, exhausting queue/publish budgets, or trapping moves the extension to Faulted — instance dropped, subscriptions released, lifecycle event published. Reload is explicit, never an automatic retry loop.

The log line that reports a quarantine names its cause and how to change it: the budget that was exceeded, its per-frame limit, how many messages were dropped, and the setting that raises the limit. A trap or timeout is logged where it happens, with the call that faulted.

## Diagnostics

The extension host reports the mistakes an extension can make without faulting, each once per extension and topic so a mistake repeated every frame produces one line:

- **A malformed core payload.** A payload published on a core topic that does not decode is reported with the failure and the topic's section of `wit/docs/wire-format.md`; it is still delivered.
- **A publish nobody hears.** When no endpoint subscribes to a published topic, the host says so. For a core topic, the module that handles it is probably not enabled. For any other topic close to a core one, the warning names the core topic it probably meant (`gfx/draw-rec` → `gfx/draw-rect`). Other application topics are reported at debug level only, because a topic whose receiver loads later is normal.

## Hot reload

File changes and runtime reload commands use the same replacement sequence: instantiate and initialise the replacement, attach its subscriptions, call the old running instance's `shutdown` once, then release the old instance. If replacement loading fails, the old instance stays running and its shutdown hook is not called. Three consequences extension authors must know:

- **In-memory state does not survive reload.** Persist state during normal operation if replacement `init` must read it. The old instance's shutdown runs after replacement init, so shutdown-only persistence is available to a later load, not that replacement's init.
- **Shutdown is cleanup, not a state hand-off.** Its published messages remain queued for dispatch after replacement. A dedicated state hand-off mechanism, if needed, requires a separate contract.
- The old instance remains attached while the replacement initialises. Queued deliveries addressed to the old endpoint can be dropped when it is released (at-most-once, ADR-009); no replay into the replacement is promised.
