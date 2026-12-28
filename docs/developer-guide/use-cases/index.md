# Use cases

A use case is one goal that someone reaches with **bones**, and what they observe when it worked. These pages say what must keep working; [architecture](../architecture/index.md) and [design](../design/index.md) say how. They describe only what is visible from outside, so refactoring never changes one. A change that breaks a use case is a breaking change, whatever the code looks like, and a new capability arrives with the use case it serves.

## Areas

| Area                                     | IDs         | Read it for                                                                            |
| ---------------------------------------- | ----------- | -------------------------------------------------------------------------------------- |
| [Developing a product](bones-develop.md) | `UC-DEV`    | Installing the tools, creating a product, the development loop, and diagnosing a setup |
| [Interfaces](ui.md)                      | `UC-UI`     | Screens and panels from widgets, the native look, web panels, and drawing              |
| [Desktop features](desktop.md)           | `UC-DESK`   | Sound, tray, one running copy, other windows, clipboard, files, and saved state        |
| [Games](games.md)                        | `UC-GAME`   | Areas, characters, controls, screens, save slots, and testing a game                   |
| [Extensibility](extensibility.md)        | `UC-EXT`    | Extending the engine with modules, and a running application with extensions           |
| [Installing and updating](deployment.md) | `UC-DEPLOY` | Getting a product onto a user's machine and keeping it current                         |
| [AI setup](ai.md)                        | `UC-AI`     | Giving a product's skills to its users' AI tools                                       |

## Actors

| Actor                     | What they do                                                                                           |
| ------------------------- | ------------------------------------------------------------------------------------------------------ |
| **Product developer**     | Creates, builds, and ships a product with `bones-develop`                                              |
| **Application developer** | Writes the native Rust code of an application that links `bones-engine`                                |
| **Extension author**      | Writes a sandboxed extension, in Lua or for WebAssembly, for an application that somebody else may own |
| **Product user**          | Uses the finished application and never meets **bones**                                                |
| **AI agent**              | Does the work of any developer above through commands and tools                                        |
| **CI**                    | Builds and checks without a screen or a person                                                         |
| **bones maintainer**      | Changes and releases **bones** itself                                                                  |

## Format

Each use case has an ID, `UC-<AREA>-<NN>`, that stays when the text is reworded or moved and is never used again after removal, so the numbers have gaps. Its fields are the **actor**, the **goal**, the **flow** of steps they take, and the **success** they observe.
