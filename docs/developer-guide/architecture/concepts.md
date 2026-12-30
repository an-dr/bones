# Concepts

These are the rules that hold for every part of **bones**. Each section gives the rule, where it applies, and the decision behind it. Parts and their folders are in [structure.md](structure.md).

## Kinds of part

A running application is made of four kinds of part, and they differ in trust and lifetime rather than in what they do.

|                       | Kernel        | Native module        | Guest                           | Support library |
| --------------------- | ------------- | -------------------- | ------------------------------- | --------------- |
| Present               | always        | when registered      | when a guest host is registered | when called     |
| Written in            | Rust          | Rust                 | any language as WASM, or Lua    | Rust            |
| Trusted               | yes           | yes                  | no                              | yes             |
| Reached through       | builder calls | the bus and services | the bus only                    | function calls  |
| Can be reloaded alive | no            | no                   | yes                             | no              |
| Reaches the desktop   | yes           | yes                  | only by asking a module         | yes             |

On the bus a module and a guest look the same: each registers a name, receives messages, and may answer a direct send. So a capability can move from one kind to the other without changing its protocol ([ADR-078](adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md), [ADR-091](adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md)).

The module is the building block. The kernel gives modules a bus, a frame, and services, and knows none of them; nearly everything an application sees is done by one. A new ability is therefore a module, unless [a better place](structure.md#where-a-new-ability-goes) exists for it.

## Trust

Native code is trusted: nothing measures it, and a module that stalls stalls the application. A guest is untrusted code inside the frame, so the engine has to survive one that is slow, stuck, or hostile. Three limits do that ([ADR-007](adr/ADR-007-watchdog-quarantine.md)):

- **Time.** Every call into a guest has a deadline, and loading has a longer one.
- **Messages.** A guest may receive and publish a limited number of messages per frame.
- **Permissions.** A guest may do only what its application grants.

A guest that exceeds a time or message limit is **quarantined**: it is removed from the bus and everything else continues. It never returns by itself; someone reloads it.

## Messages before calls

Parts talk over one bus, in two forms ([ADR-003](adr/ADR-003-hybrid-messaging.md)):

- **Publish and subscribe** for facts and commands with no single recipient. The publisher does not learn who listens.
- **Direct send** for a question that needs an answer now. It names an endpoint and returns a reply or an error, and a chain of sends that comes back to a waiting part is refused, because it would never end ([ADR-088](adr/ADR-088-messages-arrive-in-order-at-most-once-and-a-send-completes-within-the-call.md)).

Messages the engine defines have typed fields and one byte layout for every language ([ADR-016](adr/ADR-016-typed-core-messages.md)). Messages between guests are bytes the engine never interprets, so two guests can share a protocol the engine has never heard of.

Each message is copied when it crosses into a sandbox, so cost follows the *number* of messages more than their size. Send a snapshot once a frame rather than a question per object.

## Bus guarantees

| Guarantee         | Meaning                                                                                                                                                                                                                             |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Ordering**      | Messages from one sender on one topic arrive in the order they were published. Nothing is promised across senders or topics ([ADR-088](adr/ADR-088-messages-arrive-in-order-at-most-once-and-a-send-completes-within-the-call.md)). |
| **Delivery**      | At most once. A message is lost when its receiver is not running or is over its allowance; nothing is sent again.                                                                                                                   |
| **Serialization** | No part ever has two handlers running at once, so none needs a lock of its own for the bus.                                                                                                                                         |
| **Attribution**   | The engine stamps the sender's name. A guest cannot publish under another name.                                                                                                                                                     |

## Deferred publishing

`publish` only queues. Delivery happens when the runner next dispatches, never inside the handler that published. Delivering from inside a handler would lock the endpoint that is still running and stop the application, so this rule is permanent ([ADR-080](adr/ADR-080-one-bus-with-one-adapter-per-endpoint-and-deferred-dispatch.md)).

A handler can therefore publish freely, and must not expect the effect to have happened on its next line. Between two frame phases the runner dispatches until the queue is empty, so a reaction to a message is delivered in the same frame.

## Services

Native modules also share **services**: typed Rust values that one part provides while the kernel is built and others look up by type. They carry what cannot be a message, such as the window or the surface to draw on ([ADR-017](adr/ADR-017-native-module-trait-and-typed-service-registry.md)). A guest has no access to them. The complete list is in the [modules design](../design/modules.md#interfaces), and adding one is a design change.

## Dependency direction

Dependencies point towards the kernel's parts, and modules never name each other ([ADR-031](adr/ADR-031-native-modules-reach-each-other-only-through-services.md), [ADR-092](adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)):

| Code in                      | May name                                     |
| ---------------------------- | -------------------------------------------- |
| `infra`, `build`             | itself                                       |
| `support/<name>`             | itself and `infra::permissions`              |
| `modules/<name>`             | itself and `infra`                           |
| `modules/game_engine/<part>` | itself, `infra`, and the shared `components` |
| `test`                       | itself, `build`, and the public API          |
| `kernel` and the crate root  | everything                                   |
| `bones-engine-lib-*`         | nothing of the engine                        |

`infra::permissions` is only a value, the definition of what a guest may do; the hosts enforce it and `support/consent` hands it out.

This is what lets an application replace the renderer with its own: every consumer knows the service, not the module behind it. Only the bridge module of a library may name that library. `cargo xtask lint` enforces the table.

## Frame order

One loop on one thread drives everything; no guest and no module owns a loop ([ADR-004](adr/ADR-004-event-driven-execution.md)). This holds for every application: one with a game, one with widgets, and one without a window. The composition's registration order decides layering in both directions:

- Modules **draw** (the scene, widgets, or a game's screens) in registration order, so the last one registered is on top.
- Modules are **offered input** in reverse, so the one on top sees an event first, and the first to claim it ends the offer ([ADR-008](adr/ADR-008-layered-input-focus.md)).

**A web page stands outside this order.** The system's web view draws it above everything the modules draw, and gives it its input directly. An application whose whole interface is a web page still runs the loop, but only for the messages between the page and its owner ([presentation design](../design/presentation.md#web-panels)).

Between input and drawing the frame has one step, in which every part that asked for it receives the tick. The flow is in [runtime.md](runtime.md#a-frame).

## State

Each piece of state has one owner, and other parts learn about it by message:

- A module or guest keeps its own state in memory and saves what must survive through `persistence`, which stores one block of bytes per endpoint and never reads it.
- Presentation is retained by the part that shows it: the renderer keeps each sender's last batch until it is replaced, while a widget tree lasts until the next tick.
- A reload starts a guest with empty memory. State it needs must have been saved before.

## Concurrency

The frame thread runs the loop, the bus, every module hook, and every guest call. Work with no bound tight enough for a frame, such as a file dialog, a download, or watching a folder, runs on a thread of its own and publishes its answer when it is done ([ADR-090](adr/ADR-090-an-os-answer-goes-only-to-the-guest-that-asked.md)).

Consequences: answers come back in any order, so a request carries an id its caller chose; and a module's `handle` must return quickly, because nothing else runs until it does.

## Errors and logging

What an error does depends on who caused it and when:

| Where                                | What happens                                                                                                        |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------- |
| While the kernel is built            | `build` returns the error and the application does not start: an application missing a required part should not run |
| In a guest                           | The guest is quarantined or its call refused; the application continues                                             |
| In a request over the bus            | The answer carries the error, with its cause and what to do                                                         |
| In a sound that is missing or broken | It does not play, and the log says why: an application without a sound is better than a stopped one                 |
| In a file a game author wrote        | The load is refused as a whole with the file, the place, and the reason; what was running stays                     |

Log lines go through one sink the application can replace ([ADR-012](adr/ADR-012-injected-logging-sink.md)). Each has a level and names its source, and a mistake repeated every frame is reported once.

## Configuration

The engine is configured in code, when the application is built, and has no configuration file to read at run time. Builder calls in the application's `main` decide what is composed, where folders are, and which limits apply. An application that wants its users to change one of these reads its own setting before it makes the call. Three things vary outside the code, each only when the application names the environment variable: one opens devtools, one hides the window, and one moves the install folder for tests. One variable is fixed: on Linux, `BONES_WINDOW_MANAGER` chooses the window manager's backend, for trying one out.

A Cargo feature decides what is compiled, and registration decides what runs. A module compiled in and never registered does nothing.

## In a game

The [game engine](../design/game-engine.md) is a set of modules like any other, so everything above holds for it. It adds rules that concern games alone:

- **Phases.** A game cares about what happens before and after bodies move, so its parts divide the step into five phases: input, pre-physics, physics, post-physics, and presentation. The bus is emptied between them, so what one phase decides, the next one sees. The tick arrives with the physics phase. The runner announces the phases on `core/phase` in every application; one without a game leaves them unheard.
- **Data before code.** An area, a screen, or a key table is data that names behaviours, effects, and components, and code registers what each name does ([ADR-073](adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md)).
- **A broken detail does not stop play.** An effect that is unknown or does not start is left out and reported, as a sound is.

## Permissions

A guest may do only what the application grants it: which topics it publishes and hears, which endpoints it sends to, and whether it may close the application ([ADR-091](adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md)). Without a grant it runs, logs, hears the tick, and uses the topics under its own name. A new module is therefore closed to every guest until someone opens it. Grants belong to the guest's name, so they survive a reload, and an application can derive them from what the guest requests and what the user answers ([ADR-089](adr/ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md)).

A capability no guest should ever have, such as starting a program or choosing an update's address, has no topic at all. Native code calls it as a function.

## Version lines

Each crate has a version of its own, because their users differ ([ADR-092](adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)). Two matter to an application:

| Line       | Is                                            | Changes when                                                                            |
| ---------- | --------------------------------------------- | --------------------------------------------------------------------------------------- |
| **Engine** | the Rust API of `bones-engine`                | the library's surface changes                                                           |
| **ABI**    | the guest contract in `bones-engine-messages` | a message or a call is added, which older guests survive, or changed, which they do not |

A built guest outlives the engine that loaded it, so the engine checks the contract when it loads one: a guest built for another contract is refused at load with a message that names both, never run on a mismatch ([ADR-092](adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)).

## Support for AI-assisted development

**bones** supports products written by AI agents that never see the engine's source. These properties hold across parts, and a change to any part keeps them true ([ADR-084](adr/ADR-084-bones-is-built-for-ai-assisted-product-development.md)):

- The message contract is data a tool can read.
- A running application can be observed and driven from outside its process.
- A guest's behaviour can be tested without a window, with the same result every time.
- Every mistake a guest makes is reported with its cause and its fix.
- Rules that cannot be inferred from the code ship with each release and each new project.
- The application can limit what untrusted code reaches.
