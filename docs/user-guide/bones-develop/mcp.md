# MCP tools

This page lists the tools that `bones-develop mcp` offers to an AI agent. A generated project registers the server in `.mcp.json`.

| Tool                                     | Does                                                                           |
| ---------------------------------------- | ------------------------------------------------------------------------------ |
| `topics`                                 | lists the core topics with their fields, without a running application         |
| `launch`, `stop`                         | builds and starts the project's application, in a window or in memory; ends it |
| `publish`, `send`                        | publishes a message; asks an endpoint and returns its reply                    |
| `messages`, `logs`                       | the recorded messages, decoded where possible; the log                         |
| `extensions`, `load`, `unload`, `reload` | the state of each extension; changes it                                        |
| `frame`, `screenshot`                    | the last frame's draw commands as text; a picture                              |
| `pause`, `resume`, `step`                | holds the simulation, lets it run, or runs an exact number of frames           |

The tools connect to the port in `BONES_DEVTOOLS_PORT`, or 8642.
