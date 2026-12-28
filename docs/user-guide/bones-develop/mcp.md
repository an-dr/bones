# MCP tools

This page lists the tools that `bones-develop mcp` offers to an AI agent. They do what the [commands for a running application](commands.md#work-on-a-running-application) do, with structured fields and answers, as gdb/mi does for gdb.

A generated project registers the server in `.mcp.json`. The tools connect to [the same port](commands.md#which-application) as the commands, so they also reach an application that somebody else started.

| Tool                                     | Does                                                                                         |
| ---------------------------------------- | -------------------------------------------------------------------------------------------- |
| `topics`                                 | lists the core topics with their fields, without a running application                       |
| `launch`, `stop`                         | builds and starts the project's application, in a window or in memory; ends it               |
| `press`, `type`, `click`                 | act in the window as the user does: a key held for a number of frames, a text, a mouse click |
| `publish`, `send`                        | publishes a message; asks an endpoint and returns its reply                                  |
| `messages`, `logs`                       | the recorded messages, decoded where possible; the log                                       |
| `extensions`, `load`, `unload`, `reload` | the state of each extension; changes it                                                      |
| `frame`, `screenshot`                    | the last frame's draw commands as text; a picture                                            |
| `pause`, `resume`, `step`                | holds the simulation, lets it run, or runs an exact number of frames                         |
