# Design

Each page describes one subsystem: why it exists, how it behaves, how others reach it, what happens when it fails, and what it cannot do. Read [the architecture](../architecture/index.md) first; it introduces the parts and the rules they share.

| Page                                          | Read it before you change                                                |
| --------------------------------------------- | ------------------------------------------------------------------------ |
| [Messaging](messaging.md)                     | The bus, topics, direct sends, or message allowances                     |
| [Native modules](modules.md)                  | The module contract, frame hooks, or services; read it to write a module |
| [Extensions](extensions.md)                   | The WASM or Lua host, reload, quarantine, permissions, or consent        |
| [Presentation](presentation.md)               | The renderer, widgets, web panels, or how input is claimed               |
| [Platform](platform.md)                       | The window, input sources, time, starting programs, or watching folders  |
| [Game engine](game-engine.md)                 | Any of the eight game parts                                              |
| [Audio](audio.md)                             | Sound                                                                    |
| [Desktop capabilities](os.md)                 | Clipboard, dialogs, browser, or HTTPS requests                           |
| [Persistence](persistence.md)                 | Saved state or granted files                                             |
| [Window manager](window-manager.md)           | Control of other applications' windows, hotkeys, or overlays             |
| [Desktop integration](desktop-integration.md) | Single instance or the tray                                              |
| [Deployment](deployment.md)                   | The launcher, installing, updating, or desktop registration              |
| [AI setup](ai-setup.md)                       | What applications install for AI agents, or its npm package              |
| [Observation](observation.md)                 | Devtools, pausing and stepping, captures, or the test harness            |
| [Developer tools](developer-tools.md)         | `bones-develop`, its templates, the build library, or the agent plugins  |

Field layouts are not here: the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md) has them for every language. Notes that only matter while editing one module are in that module's README.
