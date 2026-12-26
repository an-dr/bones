# Devtools

Drive a running application from outside it: post a message as if a page or a player had sent it, read back the bus traffic it caused, pause and step frames, take a screenshot. For end-to-end checks, for debugging, and for an AI agent proving a change against the real application rather than a mock.

**Kernel feature:** `devtools` · **Builder:** `.devtools_from_env("MYAPP_DEVTOOLS_PORT")` · **Shipped engine:** `BONES_DEVTOOLS_PORT`

## The idea

Devtools is a small HTTP server inside the application, on loopback only, that speaks the bus. It works at the **message** layer rather than with clicks and pixels: everything an interface does is a message, so posting that message *is* the click, and the recorded traffic is the evidence. That keeps working when a layout moves or a desktop ignores synthetic input.

**It is unauthenticated.** Anything that can reach its port can act as the user. So it listens only when the environment variable named in the composition holds a port number at startup, binds `127.0.0.1`, refuses requests from browsers, and is never set by an installer or shortcut. It is for a developer's shell and a test harness.

## Try it

```sh
BONES_DEVTOOLS_PORT=8642 ./bones
curl -s localhost:8642/health
curl -s -X POST --data-binary '{"command":"refresh"}' 'localhost:8642/page-message?owner=dashboard_demo&panel=main'
curl -s 'localhost:8642/messages?topic=git/&limit=20'
```

In a `bones-develop` project, `bones-develop dev` starts the application with devtools on port 8642 for you.

## How to

### Press a key or move the player

`POST /publish?topic=input/key-down&sender=platform` with the payload as hex stands in for real input. For a web panel's button, `POST /page-message` posts the JSON the page would have sent.

### See what happened

`GET /messages` lists the recorded traffic, oldest first; filter with `?topic=<prefix>` and add `format=json` for the full payloads. `POST /messages/clear` starts a fresh recording before the step you want to check. `GET /logs` gives the last log lines.

### Freeze time and step it

`POST /pause` holds the simulation while input, rendering, and devtools keep working. `POST /step?frames=10` runs exactly ten frames and answers once they have run, so the next read sees their effect. `POST /resume` lets it run again.

### Look at the screen

`GET /frame` lists the draw commands of the last frame as text, which compares well in a test. `GET /screenshot` returns the frame as a PNG; `?scope=window` includes web panels, which the canvas alone does not.

### Reload an extension

`GET /extensions` lists each extension's state; `POST /extensions/reload?name=<name>` reloads one. These work when the composition names `devtools` as its extension controller, which the shipped engine does.

### Keep secrets out of the recording

Compose with `.devtools_redacting(predicate)`: a matching envelope is recorded by topic, sender, and length only.

### Let an AI agent drive it

`bones-develop mcp` serves the same channel to an agent as tools: `launch`, `publish`, `send`, `messages`, `frame`, `screenshot`, `pause`, `step`, and the rest. A `bones-develop` project registers it in `.mcp.json`.

## Reference

| Route                                                     | Does                                                                        |
| --------------------------------------------------------- | --------------------------------------------------------------------------- |
| `GET /health`                                             | `ok`                                                                        |
| `POST /page-message?owner=<owner>&panel=<panel>`          | publishes the JSON body as `web/page-message`, as the page would            |
| `POST /publish?topic=<topic>[&sender=<sender>]`           | publishes the body, a payload as hex; `sender=platform` stands in for input |
| `POST /send?endpoint=<name>`                              | a direct send of the hex body; answers with the reply as hex                |
| `GET /messages[?topic=<prefix>&limit=<n>&format=json]`    | recorded traffic: text lines, or `{ms, topic, sender, preview, hex}`        |
| `POST /messages/clear`                                    | empties the recording                                                       |
| `GET /logs[?category=<name>&level=<level>&limit=<n>]`     | the last log lines at info and above, as JSON                               |
| `GET /extensions`                                         | each extension's last lifecycle state                                       |
| `POST /extensions/load?name=<name>`, `/unload`, `/reload` | runtime extension commands                                                  |
| `POST /pause`, `POST /resume`                             | holds or releases the simulation                                            |
| `POST /step?frames=<n>`                                   | while paused, runs `n` fixed-period frames                                  |
| `GET /frame`                                              | the last frame's draw commands, grouped by sender                           |
| `GET /screenshot[?scope=window]`                          | the next frame as a PNG; `X-Bones-Capture-Scope` says `canvas` or `window`  |
| `POST /exit`                                              | shuts the application down in order                                         |

The recording keeps the last 500 envelopes; the frame tick is kept once a second as a heartbeat, and frame phases are not recorded. A request is capped at 256 KiB.

## Limits

- Other local processes of any user can connect while it is on.
- `?scope=window` needs a visible window; where it cannot be read, the canvas is returned and the log says why.

## Go deeper

- [bones-develop](bones-develop.md) — `dev`, `screenshot`, and `mcp` use this channel.
- [The crate](../../../crates/bones-engine/bones-engine-module-devtools/README.md) — how screenshots are captured on each platform, and working on the module.
