# Extensions design

This page describes how guests run: WASM extensions in the `wasm` module and Lua guests in the `lua` module, with their limits, reload, permissions, and the user's consent. Both hosts are optional, and what is said of a guest holds for both unless a section says otherwise.

Decisions: [ADR-001](../architecture/adr/ADR-001-wasm-component-model.md), [ADR-004](../architecture/adr/ADR-004-event-driven-execution.md), [ADR-007](../architecture/adr/ADR-007-watchdog-quarantine.md), [ADR-024](../architecture/adr/ADR-024-runtime-managed-extension-activation.md), [ADR-092](../architecture/adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md), [ADR-089](../architecture/adr/ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md), [ADR-091](../architecture/adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md).

## Purpose

A guest is code the application loads at run time and does not trust: rules, content, or a plugin by someone else. A host gives each guest one endpoint on the bus and nothing more, stops it when it misbehaves, and swaps it while the application runs.

## Behaviour

### The contract

A guest has four entry points: start, stop, one message, one tick. It can call the host to subscribe, publish, send, and log. A WASM extension can also ask the application to exit, and ask for the display's resolutions. It has no files, network, clock thread, or loop. The host calls it, one call at a time.

A guest is named after its file (WASM) or its folder (Lua), and the name is its endpoint. Two guests cannot share one.

### Activation

Extensions come from a folder that is searched with its subfolders, from explicit paths, or both. Together they form the catalog. The application starts all of them or only those it names; the others can be loaded later. One guest or module may be named as the **controller**, the only sender whose `core/extensions/*` commands are obeyed. Commands take effect at the start of the next frame's tick.

```mermaid
stateDiagram-v2
    [*] --> Running: loaded
    Running --> Faulted: quarantined
    Faulted --> Running: reloaded
    Running --> Stopped: unloaded
```

Each change is published on `core/lifecycle`.

### Reload

The new instance starts before the old one stops, so a broken build never replaces a working one, as the [steps](#loading-and-reloading-step-by-step) below show. What a guest's author has to know:

- Memory does not survive. State the new instance needs must be saved while the old one runs; what the old one saves in its stop call comes too late for the new one's start.
- The WASM host looks at the files of running and quarantined extensions four times a second, so saving a repaired file brings the extension back. The Lua host reloads only when the application asks.

### Loading and reloading, step by step

**Starts when** the application starts, a loaded file changes, or the one authorised controller sends a `core/extensions/*` command.

```mermaid
sequenceDiagram
    participant Host as WASM host
    participant New as New instance
    participant Old as Old instance
    Host->>New: instantiate
    Host->>New: init
    Host->>New: subscribe
    Host->>Old: shutdown
```

1. The **WASM host** publishes `reloading` on `core/lifecycle`.
2. It instantiates the new file and calls `init`, both under the load deadline, while the old instance keeps running.
3. It gives the new instance the endpoint's name and its subscriptions.
4. It calls `shutdown` on the old instance and releases it, which frees its memory. Messages `shutdown` published are still delivered.
5. It publishes `reloaded`. A first load skips the old instance and publishes `loaded`.

What happens when a step fails is under [failure cases](#failure-cases).

The Lua host follows the same steps, except that it does not watch files: the application asks for the reload.

### Limits and quarantine

| Limit                     | Default                                  | Covers                                    |
| ------------------------- | ---------------------------------------- | ----------------------------------------- |
| Loading                   | 1 second for WASM, half a second for Lua | Compiling, creating, and starting a guest |
| One call                  | 50 ms                                    | One message, one tick, or one answer      |
| Messages in, messages out | 1,024 a frame                            | See [allowances](messaging.md#allowances) |

A guest over a limit, or one that traps, is quarantined: its endpoint disappears from the bus and the registry, `faulted` is published, and the log names the limit, the count, and the builder call that raises it. It is not retried, because the same input would usually break it again.

### Permissions

A guest may do only what the application grants, by exact name or by prefix. Both hosts ask the same check before every call:

| The guest calls | Without a grant                                                            |
| --------------- | -------------------------------------------------------------------------- |
| publish         | The message is dropped                                                     |
| subscribe       | The subscription is ignored, also when the pattern is wider than the grant |
| send            | It fails as if the endpoint did not exist                                  |
| request-exit    | Nothing happens                                                            |

The guest is not told. The host logs each refusal once, with the grant to add.

Three things need no grant: the log and the guest's own name, the clock (`core/tick`, `core/phase`), and the topics under the guest's name, `<name>/*`. It may also hear, but not publish, what the engine addresses to it: its widget events on `ui/<name>/*` and the answers to its own requests on `os/<name>/*`.

Grants belong to the name, so they hold after a reload. A guest without its own gets the default of the host, which is nothing unless the application sets it.

When the application changes the permissions of a running Lua guest, the guest is reloaded. If the new instance does not load, the old one is quarantined, because it holds the permissions it was started with.

### Names

A name is an address on the bus, the key of the grants, and the name of the file with the saved state. So both hosts check it before they load a guest, and refuse one that

- holds anything but `a` to `z`, `0` to `9`, `_`, and `-`, because file systems that ignore case would give two guests one file;
- belongs to the engine: an endpoint, a sender, or the first part of a core topic, also when the application does not use that part;
- names a device on Windows, such as `con` or `com1`, because no state can be saved in a file of that name;
- is in use by a module or by another guest, whatever the case of its letters.

A reload keeps its own name.

### Consent

`consent` lets the user decide instead of the developer. The application declares capabilities, each with a sentence for the user and the permissions a guest gets with it. A guest's manifest requests capabilities and may declare settings. The library compares the request with the stored answer and gives the permissions of every capability the user allowed, and none until the user has answered. The application joins them to what every guest gets. A changed request asks again.

### Diagnostics

The WASM host reports mistakes that break nothing, each once per guest and topic: a payload that does not decode, a published topic nobody subscribes to, a topic one typing mistake away from a core one, and a subscription to a private message without the extension's name in the topic.

## Interfaces

- The WASM contract is the `bones:extension` package in the [`wit` folder](../../../crates/bones-engine-messages/wit/README.md). It has the version of `bones-engine-messages`, and the host checks it when a guest is loaded: the same major version with the same or an older minor one fits, a pre-release only itself.
- A Lua guest gets the same calls as the `bones` table, except asking the application to exit and listing resolutions, and `bones.messages` encodes and decodes with the engine's own message library.
- Topics `core/lifecycle` and `core/extensions/*`; the endpoints `extension-manager` and `lua-host` for the hosts themselves.
- `LuaControl`, for the application's native code: load, stop, and reload guests, and read their states and log.
- Game engine parts call a guest that announced a behaviour or an effect, by direct send, once per instance ([game engine design](game-engine.md)).

## Failure cases

| What fails                                             | What happens                                                                                      |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------- |
| A startup extension is missing or does not load        | It is logged and skipped, or ends `build` when the application marked it as required              |
| The file was built for another contract                | Loading is refused, and the log names both versions and says to rebuild                           |
| Two extensions have the same name                      | The second is skipped with a log line that names both files' shared name                          |
| The new file of a reload does not load                 | The running instance stays, unless the reload was for changed permissions: then it is quarantined |
| A guest's name is not allowed or in use                | It is not loaded, `faulted` is published, and the log says why                                    |
| A guest traps, overruns, or floods                     | Quarantine; everything else continues                                                             |
| A command comes from someone other than the controller | It is refused and logged                                                                          |
| `consent` cannot read a manifest                       | The application gets the error and decides                                                        |
| The file of a first load does not load                 | `faulted` is published, and there is no older instance to keep                                    |

## Limits

- Every message to or from a guest is copied, so a library called in a loop does not belong in one.
- A guest cannot start a thread, and a call that waits holds up the frame until its deadline.
- Permissions name topics, not their content: a guest allowed to publish `os/fetch` may fetch any address.
- A message queued for an instance that is being replaced can be lost.
