# Concepts

This page explains the ideas that every other page of this guide relies on: who owns the program, how its parts talk, what happens in a frame, and what an extension is. Reading it takes ten minutes.

## Your application owns the program

**bones** is not a program you configure. It is a library, `bones-engine`, that **your** executable links. Your `main` builds a kernel, picks the parts it needs, and runs it:

<!-- generated: snippet examples/guide/app/src/concepts.rs#main -->

```rust
use bones_engine::Kernel;

fn main() -> bones_engine::Result<()> {
    Kernel::new()
        .window("My app", 800, 600) // a window, with the renderer that draws into it
        .ui() // the widget layer
        .run() // the frame loop, until the window closes
}
```

<!-- /generated -->

`bones-develop new` writes this for you in `app/src/app.rs`, together with a small **launcher** that starts the newest installed version of your application ([bones-develop](bones-develop/index.md)).

## The kernel and its modules

The kernel is two layers:

- **Infrastructure** that is always there: the message bus, the platform for a window and its input, logging, saved state, and the frame loop.
- **Modules** you choose: the renderer, the widget UI, web panels, audio, the game engine, the tray, and the rest. Each is a Cargo feature of `bones-engine` and a builder call, such as `.web()` or `.module(Tray::new(...))`. A module you do not add costs nothing.

Modules are the building block of **bones**: nearly every ability it has is one. Your application's own code joins the same way: a type that implements `Module`, added with `.module(...)`, has the same access as a built-in one ([native modules](extensions/modules.md)).

## Everything talks over one bus

Modules do not call each other. They exchange **messages** on a bus, and every module, built in or yours, is an **endpoint** on it with a name, such as `audio` or `game-core`.

```mermaid
flowchart LR
    input["platform"] -->|input/key-down| bus(("bus"))
    bus --> you["your module"]
    you -->|audio/play-sound| bus
    bus --> audio["audio"]
```

A message has two shapes:

- **Publish and subscribe** — a fact with no single recipient. The platform publishes `input/key-down`; whoever subscribed to it receives it. A **topic** like `audio/play-sound` names the message, and its prefix names the group it belongs to.
- **Direct send** — a question to one endpoint that always gets an answer: the reply, or an error. Asking `game-core` what an entity carries is a direct send.

What the bus promises: messages of one sender on one topic arrive in the order they were sent, at most once. A message published while handling another is delivered after the handler returns, never in the middle of it. Nothing is stored: a part that subscribes late has missed what came before.

Messages the engine defines are **typed**: the types are in the `bones-engine-messages` crate, and every field of every topic is listed in the [wire format](../../crates/bones-engine-messages/wit/docs/wire-format.md). Messages your own parts exchange are bytes whose meaning you choose; JSON is common.

The examples in this guide publish the way an extension does, `bus::publish(&PlaySound { id, volume: 1.0 })`, and decode with `PlaySound::decode(&payload)`. Native code does the same with the module's name in front: `bus.publish_message("my-module", &PlaySound { id, volume: 1.0 })`.

## One frame at a time

The kernel owns the only loop. Every frame it takes input from the platform, delivers the queued messages, steps everything that subscribed to the tick (`core/tick`), draws, and presents. A game is stepped every frame; a tool that does not subscribe to the tick sleeps until a message arrives.

The game engine splits the step into ordered phases — input, pre-physics, physics, post-physics, presentation, each announced as `core/phase` — so a behaviour knows whether it sees positions before or after physics moved them ([game engine](game-engine/index.md)).

## Saved state

The `persistence` endpoint keeps each part's own state across runs, as one block of bytes keyed by who saved it, so nobody can overwrite another's. Several modules use it themselves: audio keeps its volumes there, and the game engine its save slots.

In the same way an application can let extensions read files from one folder it names. [Saved state and files](app/saved-state.md) shows how to use both.

## Extensions: optional guests

An application may also load **extensions**, code that runs sandboxed inside it: compiled **WASM** components, or folders of **Lua** source. An extension is an endpoint like any module and uses the same messages, but the bus is all it can reach: it has no files, no network, and no system calls of its own. The application decides [which topics each extension may use](extensions/permissions.md). One that crashes, hangs, or sends too much is stopped alone, and both kinds reload while the program runs ([extensions](extensions/index.md)).

Use an extension for behaviour that you want to change without rebuilding, that others write, or that you do not trust. An application that needs none simply leaves the extension subsystem out.

## Versions

Every crate has a version of its own. Two of them matter to a product:

| Version of              | Covers                                     | When it moves                                                                        |
| ----------------------- | ------------------------------------------ | ------------------------------------------------------------------------------------ |
| `bones-engine`          | What your application links                | You choose when to upgrade; the [changelog](../../CHANGELOG.md) says what to change  |
| `bones-engine-messages` | The contract an extension is built against | When messages are added, or changed: only a changed one makes you rebuild extensions |

An engine upgrade therefore leaves your extensions working unless it changed a message or a call they use. The changelog says when it does.

## Limits

- An application has one window. Panels and widgets live inside it.
- Everything on the bus runs on one thread, so a slow handler delays the whole frame. Do long work on a thread of your own and publish the result.
- **bones** runs on Windows and Linux. macOS is neither built nor tested.

## Where next

- Starting: [bones-develop](bones-develop/index.md) gets a project running, [composing an application](app/composing.md) adds parts to it, and [native modules](extensions/modules.md) shows how to write your own.
- Making a game: [the game engine](game-engine/index.md).
- Looking up a word: the [glossary](glossary.md).
