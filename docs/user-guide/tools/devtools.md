# Devtools

This page shows how to drive a running application from outside: give it input or a message, read what happened, stop time, and take a picture. People use it to debug, test scripts use it for whole-application checks, and AI agents use it to prove a change.

**Kernel feature:** `devtools` · **Builder:** `.devtools_from_env("MYAPP_DEVTOOLS_PORT")` · **All routes:** [reference](../reference/devtools-api.md)

## The idea

Devtools is a small HTTP server inside the application. It drives the application in two ways. **Messages** reach the logic directly: publish what a part would hear, and read in the recording what followed. That still works after a layout changed. **Input** goes into the window as from the user, for whatever a widget has to see first.

**It has no password.** Whoever can reach the port can act as the user. So the server starts only when the environment variable you named holds a port number, it answers on this machine only, and it refuses requests from browsers. Never set the variable in an installer or a shortcut.

## Try it

In a project of `bones-develop`, `bones-develop run` starts the application with the channel open on port 8642. While it runs:

```sh
curl -s localhost:8642/health
curl -s 'localhost:8642/messages?topic=input/&limit=20'
curl -s localhost:8642/screenshot -o now.png
```

Press a few keys in the window and ask for the messages again. [`bones-develop`](../bones-develop/commands.md#work-on-a-running-application) has a command for each of these, such as `bones-develop app screenshot --out now.png`.

In an application of your own, compose it with a variable and set that when you start:

```sh
MYAPP_DEVTOOLS_PORT=8642 ./myapp
```

## How to

### Act as the user

`POST /input` puts keys, text, and the mouse into the window, as if the user had used it. Widgets take the input first, and what they leave becomes `input/*` messages:

```sh
curl -s localhost:8642/input -d '{"key": "Left", "down": true}'
curl -s localhost:8642/input -d '{"text": "Hello"}'
curl -s localhost:8642/input -d '{"button": "left", "down": true, "x": 120, "y": 80}'
```

A web page is drawn by the system and gets none of this. `POST /page-message` sends the JSON that the page would have posted:

```sh
curl -s -X POST --data-binary '{"command":"refresh"}' 'localhost:8642/page-message?owner=dashboard_demo&panel=main'
```

### See what happened

`GET /messages` lists the recorded messages; `?topic=<prefix>` narrows them, and `format=json` gives the whole payload. Send `POST /messages/clear` before the step you want to check. `GET /logs` gives the last log lines.

### Stop time and step it

`POST /pause` holds the simulation, while drawing and devtools go on. `POST /step?frames=10` runs exactly ten frames and answers when they are done, so what you read next includes their effect. One request runs at most 10,000 frames. `POST /resume` lets time run again.

### Look at the screen

`GET /frame` lists the draw commands of the last frame as text, which a test can compare. `GET /screenshot` gives a picture; add `?scope=window` to include web panels.

### Reload an extension

Name `devtools` as the extension controller when you compose: `.extension_controller("devtools")`. A project made with `--extension` does so already. Then `POST /extensions/reload?name=<name>` reloads one, and `GET /extensions` lists the state of all.

### Keep secrets out of the recording

Compose with `.devtools_redacting(predicate)`. A message for which it returns true is recorded with its topic, sender, and length only.

### Let an AI agent use it

`bones-develop mcp` offers the same channel to an agent as [tools](../bones-develop/mcp.md). A generated project registers it already.

## Limits

- While it is on, every program on this machine can connect, whoever runs it.
- `?scope=window` needs a visible window. When the window cannot be read, you get the canvas, and the log says why.
- The recording is short: it holds the last 500 messages.

## Go deeper

- [Observation design](../../developer-guide/design/observation.md): how recording, stepping, and capture work.
- [The module](../../../crates/bones-engine/src/modules/devtools/README.md): working on it.
