# Runtime

This page follows the three flows that every application goes through and that involve all parts at once: startup, a frame, and shutdown. Their order is an architectural decision, because every part relies on it. A flow that belongs to one part is on that part's design page, listed [at the end](#flows-of-one-part). The parts are introduced in [structure.md](structure.md), the rules they share in [concepts.md](concepts.md).

## Startup

**Starts when** the application's `main` calls `run` or `build` on its composition.

1. The **builder** opens the window through the platform, or an invisible one when the composition asks for offscreen. Without `.window(...)` there is no window and no renderer.
2. The builder provides the kernel's services: the bus, the endpoint registry, the logger, the window and its input, the exit request, display facts, and frame control.
3. It registers the kernel's two storage endpoints: `persistence`, which keeps the saved state of every part, and `files`, which reads from the folder the application granted, if it granted one. They come first so that whatever starts afterwards can already load ([persistence design](../design/persistence.md)). Then come the modules, one at a time: renderer, ui, web, single instance, devtools, the application's own in the order they were added, and the WASM host last. Registering gives a module its endpoint, calls its `init`, and applies the subscriptions `init` asked for. The calls `.os()`, `.deployment(...)`, and `.game_engine(...)` add modules of the application's own, so their place is where the application wrote them.
4. The **WASM host** loads the extensions chosen for startup. It comes last so an extension's `init` can already send to every module. The **Lua host** is a module of the application's own, so its guests start at its place in the order: a guest's `init` reaches storage and the modules before it.
5. `run` starts the loop.

**When a step fails:**

- Two parts with the same name, a missing service, or any error from `init` ends `build` with an error that names the part. The application does not start.
- An extension that is missing or fails to load is logged and skipped. One named with `required_extension` ends `build` instead.
- Devtools opens no socket unless its environment variable holds a port.

## A frame

This is the loop of every application, with a game in it or not.

**Starts when** the previous frame ends. The runner owns the loop and calls each step on every module in registration order, except input, which goes the other way.

```mermaid
flowchart TD
    Input["Input: poll and offer events"] --> Before["Before tick"]
    Before --> Step["The step: the tick"]
    Step --> After["After tick"]
    After --> Render["Render, then present"]
    Render --> Sleep["Sleep to the tick rate"]
```

1. **Input.** The platform polls the desktop. Each event is offered to the modules from the topmost down; one that no module claims is published on `input/*`.
2. **Before tick.** The guest hosts apply queued load, unload, and reload commands. The WASM host also looks for changed files.
3. **The step.** The runner restores every guest's message allowance, delivers `core/tick` with the time that passed, and dispatches until the bus is empty. A game divides this step into [phases](concepts.md#in-a-game); what its parts do in each is in the [game engine design](../design/game-engine.md#a-frame).
4. **After tick.** The guest hosts quarantine a guest that failed during the step.
5. **Render and present.** Every module draws, then every module presents, so the frame is complete before it is shown.
6. The runner sleeps until the next frame is due.

**When a step fails:**

- A guest that overruns its time is stopped in the call and quarantined after the tick.
- Messages that keep causing new messages are cut off after 256 rounds with a warning, and the rest wait for the next dispatch.
- While devtools holds the simulation paused, the step and the hooks around it are skipped; input, delivery, and drawing go on.
- A slow native module delays the whole frame. Nothing limits it.

## Shutdown

**Starts when** the user closes the window, picks quit in the tray, or a part asks to exit.

1. The **runner** publishes `window/close-requested` and delivers it, so every part can save.
2. It calls `begin_shutdown` on every module. The guest hosts use it to call each guest's `shutdown`; the area module removes its area.
3. It delivers what those calls published, while every module can still hear it.
4. It calls `shutdown` on every module, and the platform closes the window.

**When a step fails:**

- A guest whose `shutdown` overruns its deadline is abandoned like any other call, and the rest goes on.
- An `os` request still running is neither waited for nor cancelled, and its answer is not published.
- A close request is not a question: no part can refuse it. An application composed to close to the tray hides its window instead, so this flow begins only with its quit entry.

## Flows of one part

| Flow                                         | Described in                                                                         |
| -------------------------------------------- | ------------------------------------------------------------------------------------ |
| A direct send and its answer                 | [Messaging](../design/messaging.md#a-direct-send-step-by-step)                       |
| Loading and reloading a guest                | [Extensions](../design/extensions.md#loading-and-reloading-step-by-step)             |
| A click in a widget                          | [Presentation](../design/presentation.md#a-widget-event-step-by-step)                |
| A message between a web page and its owner   | [Presentation](../design/presentation.md#a-web-panel-message-step-by-step)           |
| A request to a library through its bridge    | [Native modules](../design/modules.md#a-request-through-a-bridge-step-by-step)       |
| Loading and saving an area of a game         | [Game engine](../design/game-engine.md#loading-and-saving-an-area-step-by-step)      |
| Installing and updating an application       | [Deployment](../design/deployment.md#installing-and-updating-step-by-step)           |
