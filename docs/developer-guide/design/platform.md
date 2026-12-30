# Platform design

This page describes the parts that touch the operating system for the kernel and for an application's native code: the window, input sources, time, starting programs, and watching folders. What guests may ask of the desktop is the [`os` module](os.md).

Decisions: [ADR-004](../architecture/adr/ADR-004-event-driven-execution.md), [ADR-008](../architecture/adr/ADR-008-layered-input-focus.md), [ADR-014](../architecture/adr/ADR-014-headless-runner-skeleton.md), [ADR-027](../architecture/adr/ADR-027-feature-gate-native-presentation.md), [ADR-079](../architecture/adr/ADR-079-drawing-input-and-sound-belong-to-the-engine-not-to-the-game-parts.md).

## Purpose

The platform layer keeps SDL and system calls in one place. Everything above it sees messages and services, so the same modules and guests run in a window, in an invisible one, and without any.

## Behaviour

### The window

The builder opens one centred, resizable window when the composition asks for one. It can start without the system's frame; the `ui` module then hands moving, resizing, and snapping back to the desktop through its title bar. The window goes to the renderer as a service, and `window-control` lets other modules show and raise it.

Three forms of one composition exist:

| Form      | Window            | Used for                                           |
| --------- | ----------------- | -------------------------------------------------- |
| Windowed  | visible           | The application                                    |
| Offscreen | drawn into memory | Tests and screenshots on a machine without display |
| Headless  | none              | Services, and tests of guests                      |

A build without the `presentation` feature links no window library at all.

### Input

The platform polls events once per frame. Closing the window and connecting or removing a gamepad always get through; every other event is offered to the modules and published on `input/*` only if none claims it ([presentation design](presentation.md#input)).

Typed text needs the system's text input, which may open an input method or an on-screen keyboard, so it is on only while someone can use it. The runner decides after each frame:

- A module answers `wants_text_input` with yes or no, and that answer replaces its subscriptions: `ui` and `game-ui` say yes while a text field has the focus.
- Every other endpoint, a guest or a module without an answer, turns text input on by subscribing to `input/text`, by name or with a prefix such as `input/*`. The pattern `*` does not count, because it observes everything and types nothing.

### Time

The runner measures the time since the last frame and gives it to the tick, then sleeps until the period set by the tick rate, 60 per second by default, has passed. A step ordered by devtools uses the exact period instead, so a stepped run repeats.

### Closing

The system's close request and a part's exit request both end the loop and start the [shutdown flow](../architecture/runtime.md#shutdown).

### Starting programs

`launch` finds a program on the search path, starts it without tying it to the application, and reports whether it was started or not found. It can also open the user's terminal at a folder.

### Watching folders

`watch` reports changed, created, and removed files under the folders it was given. It gathers the bursts editors cause into one report and calls the application from a thread of its own.

## Interfaces

- Topics `window/close-requested` and `input/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).
- The services `window-surface`, `window-control`, `exit-request`, and `display-info` in the [modules design](modules.md#interfaces).
- `bones_engine::launch` and `bones_engine::watch`: functions for native code, with no topic. A guest that could start a program would leave its sandbox.

## Failure cases

| What fails                               | What happens                                                           |
| ---------------------------------------- | ---------------------------------------------------------------------- |
| The window cannot be opened              | `build` returns the error                                              |
| A gamepad cannot be opened               | It is ignored; the game never hears of it                              |
| The display's resolutions are unknown    | The list is empty, and a guest that asks falls back to its own default |
| A program is not found or does not start | The caller gets an answer that says which                              |
| A watched folder does not exist          | `watch` returns an error                                               |

## Limits

- One window. A second would need a new decision.
- Resizing and changes of display scale are not published as `window/*` messages; the renderer reports the canvas it draws on.
- macOS is neither built nor tested, though parts of the code allow for it.
