# Observation design

This page describes how a developer, a test, or an AI agent sees what an application does and drives it: the `devtools` module, frame control, and the test harness for guests. Using them is described in the user guide: [devtools](../../user-guide/tools/devtools.md) and [testing](../../user-guide/tools/testing.md).

Decisions: [ADR-084](../architecture/adr/ADR-084-bones-is-built-for-ai-assisted-product-development.md), [ADR-014](../architecture/adr/ADR-014-headless-runner-skeleton.md).

## Purpose

Everything in **bones** happens as a message, so messages are both the evidence and the controls. A tool that reads and posts them can prove a change against the real application without looking at pixels, and the same check still works when a layout moves.

## Behaviour

### Devtools

The module is a small HTTP server inside the application. It can put input into the window, publish any message, make a direct send, post what a web page would post, list guests and reload them, and end the application. It records the last 500 messages, the last log lines, and each guest's state. A tick is recorded once a second and frame phases not at all, so the recording is not filled with them.

Its safety is that it is not there:

- It opens a port only when the application names an environment variable and that variable holds a port at startup.
- It listens on the machine's own address only.
- It refuses requests that come from a browser, so a web page cannot use it.
- An application can mark messages as private, and then only topic, sender, and length are recorded.

There is no password. Any program of any user on the machine can act as the user while it is on, so nothing that ships sets the variable.

### Input

**Input enters where the user's input enters.** Keys, text, and mouse events go into a queue that the window layer reads together with the events of the system, so they pass the same chain: a widget may take them, and only what is left becomes an `input/*` message. Publishing `input/key-down` instead would skip the widgets, and a text field would never see it. The queue is the window layer's own, because SDL's cannot carry typed text.

The answer waits until the frames that show the effect have run, so what is read next includes it. A web page is a window of the system and gets its messages through its own route.

### Frame control

Pausing holds the simulation while input, delivery, and drawing go on, so a paused application still answers and can be captured. A step runs a chosen number of whole frames with the exact tick period, so the same steps give the same result. Its answer waits as long as frames keep finishing and gives up after five seconds without one.

### Captures

A capture is the next frame the renderer draws, as a PNG. With window scope it is the window as the system shows it, web panels included; that needs a visible window. The renderer does the work ([presentation design](presentation.md#drawing)).

### The test harness

`test` loads a built extension into a kernel without a window. Test code publishes messages, steps frames, and reads what the extension published. Endpoints the extension would use can be replaced with prepared answers. With `test-render`, the real renderer draws into memory, so a test can check a picture on a machine without a display.

## Interfaces

- HTTP on the loopback address; the routes are in the [reference](../../user-guide/reference/devtools-api.md). `bones-develop mcp` offers them to AI agents as tools ([developer tools design](developer-tools.md)).
- The service `frame-control` ([modules design](modules.md#interfaces)).
- `bones_engine::test`, a library for test code.

## Failure cases

| What fails                                               | What happens                                   |
| -------------------------------------------------------- | ---------------------------------------------- |
| The variable is not set or not a port                    | No server; nothing is recorded                 |
| Input is sent to an application without a window         | The answer is 404 and says so                  |
| The window cannot be captured                            | The canvas is returned, and the answer says so |
| The frame loop stands still during a step                | The answer is 504 and says how many are left   |
| A guest is commanded, but devtools is not the controller | The guest host refuses and logs it             |
| A test names an extension that is not built              | The harness fails with the build error         |

## Limits

- Only the newest 500 messages are kept, and a request may have at most 256 KiB.
- A runtime command for a guest, or a new build of it, waits while the application is paused, until the next step.
- `test-render` changes how the window library is built, so an application must never ship with it.
