# Concepts

The handful of ideas every other page of this guide relies on. Read this once; it takes ten minutes and saves guessing later.

## Your application owns the program

bones is not a program you configure. It is a library, `bones-engine`, that **your** executable links. Your `main` builds a kernel, picks the parts it needs, and runs it:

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

`bones-develop new` writes this for you in `app/src/app.rs`, together with a small **launcher** that starts the newest installed version of your application ([bones-develop](tools/bones-develop.md)).

## The kernel and its modules

The kernel is two layers:

- **Infrastructure** that is always there: the message bus, the window and input platform, logging, saved state, and the frame loop.
- **Modules** you choose: the renderer, the widget UI, web panels, audio, the game engine, the tray, and the rest. Each is a Cargo feature of `bones-engine` and a builder call, such as `.web()` or `.module(Tray::new(...))`. A module you do not add costs nothing.

You can write modules of your own: a type that implements `Module` joins the kernel exactly like a built-in one, through `.module(...)`.

## Everything talks over one bus

Modules do not call each other. They exchange **messages** on a bus, and every module, built in or yours, is an **endpoint** on it with a name, such as `audio` or `game-core`.

```mermaid
flowchart LR
    you["your module"] -- "publish audio/play-sound" --> bus(("bus"))
    bus -- "delivers to subscribers" --> audio["audio"]
    input["platform"] -- "publish input/key-down" --> bus
    bus --> you
```

A message has two shapes:

- **Publish and subscribe** — a fact with no single recipient. The platform publishes `input/key-down`; whoever subscribed to it receives it. A **topic** like `audio/play-sound` names the message, and its prefix names the owner.
- **Direct send** — a question to one endpoint that always gets an answer: the reply, or an error. Asking `game-core` what an entity carries is a direct send.

What the bus promises: per sender and topic, messages arrive in the order they were sent, at most once. A message published while handling another is delivered after the handler returns, never in the middle of it, so no part runs two handlers at once.

Messages the engine defines are **typed**: the types are in the `bones-engine-messages` crate, and every field of every topic is listed in the [wire format](../../crates/bones-engine-messages/wit/docs/wire-format.md). Messages your own parts exchange are bytes whose meaning you choose; JSON is common.

The examples in this guide publish the way an extension does, `bus::publish(&PlaySound { id, volume: 1.0 })`, and decode with `PlaySound::decode(&payload)`. Native code sends the same value as the payload of an `Envelope` with the message's topic; [writing your own module](app/composing.md#write-your-own-module) shows the three-line helper every module keeps for it.

## One frame at a time

The kernel owns the only loop. Every frame it takes input from the platform, delivers the queued messages, steps everything that subscribed to the tick (`core/tick`), draws, and presents. A game is stepped every frame; a tool that does not subscribe to the tick sleeps until a message arrives.

The game engine splits the step into ordered phases — input, pre-physics, physics, post-physics, presentation, each announced as `core/phase` — so a behaviour knows whether it sees positions before or after physics moved them ([game engine](game-engine/index.md)).

## Saved state

The `persistence` endpoint keeps each part's own state across runs, as one block of bytes keyed by who saved it, so nobody can overwrite another's. Several modules use it themselves: audio keeps its volumes there, and the game engine its save slots.

To save, publish the whole state on `persistence/save`; to restore, make a direct send to `persistence` with an empty payload, and the reply is what was saved, or empty. An extension has the two as `bus::save_state(&bytes)` and `bus::load_state()`. Granted files are read the same way: a direct send to `files` with a path, or `bus::read_file(path)`, inside the one folder the application grants with `.files_root(path)` ([composing](app/composing.md)).

## Extensions: optional guests

An application may also load **extensions**, code that runs sandboxed inside it: compiled **WASM** components, or folders of **Lua** source. An extension is an endpoint like any module, so it publishes and subscribes the same messages, but it can only reach what the bus lets it: no files, no network, no system calls. The application decides which topics each extension may use, a misbehaving one is quarantined instead of crashing the program, and both kinds reload while the program runs ([extensions](extensions/egui-app.md)).

Extensions are for behaviour you want to change without rebuilding, to let others write, or to keep untrusted. An application that needs none simply leaves the extension subsystem out.

## Two version lines

bones has two public surfaces and versions them separately:

| Line       | Tags             | Covers                                                                                 |
| ---------- | ---------------- | -------------------------------------------------------------------------------------- |
| **engine** | `v<version>`     | `bones-engine`: what your application links                                            |
| **ABI**    | `abi-v<version>` | `bones-engine-messages` and the extension contract: what an extension is built against |

An engine upgrade does not break your extensions unless the ABI line moved too. `bones-develop` and the two libraries, [deployment](../../crates/bones-engine-lib-deployment/README.md) and [AI setup](../../crates/bones-engine-lib-ai/README.md), have versions of their own, which you rarely need to know.

## Where next

- New to bones: [bones-develop](tools/bones-develop.md) gets a project running.
- Building a game: [the game engine](game-engine/index.md).
- Looking up a word: the [glossary](glossary.md).
