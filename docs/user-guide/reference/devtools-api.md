# Devtools routes

This page lists the HTTP routes of the devtools channel and their limits. The [devtools guide](../tools/devtools.md) explains when to use them and how to switch the channel on.

The server listens on `127.0.0.1`, at the port in the environment variable the application names.

## Messages

| Route                                                  | Does                                                                                   |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `POST /publish?topic=<topic>[&sender=<sender>]`        | publishes the body, a payload as hex; `sender=platform` stands in for real input       |
| `POST /page-message?owner=<owner>&panel=<panel>`       | publishes the JSON body as `web/page-message`, as the page would                       |
| `POST /send?endpoint=<name>`                           | makes a direct send of the hex body and answers with the reply as hex                  |
| `GET /messages[?topic=<prefix>&limit=<n>&format=json]` | the recorded traffic, oldest first: text lines, or `{ms, topic, sender, preview, hex}` |
| `POST /messages/clear`                                 | empties the recording                                                                  |

## Time and picture

| Route                            | Does                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `POST /pause`, `POST /resume`    | holds or releases the simulation; input, rendering, and devtools go on                                 |
| `POST /step?frames=<n>`          | while paused, runs `n` frames of fixed length and answers when they are done                           |
| `GET /frame`                     | the last frame's draw commands as text, grouped by sender                                              |
| `GET /screenshot[?scope=window]` | the next frame as a PNG; the header `X-Bones-Capture-Scope` says whether it shows `canvas` or `window` |

## Extensions and the application

| Route                                                     | Does                                                                                 |
| --------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `GET /health`                                             | answers `ok`                                                                         |
| `GET /logs[?category=<name>&level=<level>&limit=<n>]`     | the last log lines at info and above, as JSON                                        |
| `GET /extensions`                                         | each extension's last state                                                          |
| `POST /extensions/load?name=<name>`, `/unload`, `/reload` | changes one, when the composition names `devtools` with `.extension_controller(...)` |
| `POST /exit`                                              | shuts the application down in order                                                  |

## Limits

- The recording keeps the last 500 messages. The frame tick is kept once a second as a sign of life, and frame phases are left out.
- A request may hold 256 KiB.
- A request from a browser page, or one addressed to another host name, is refused.
