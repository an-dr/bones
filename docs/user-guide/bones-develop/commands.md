# bones-develop commands

This page lists the commands of `bones-develop` with their options. The [guide](index.md) shows them in use.

`bones-develop --help` lists the commands, `bones-develop <command> --help` shows one of them with its options, and `bones-develop --version` prints the versions of the tool, the engine, and the extension contract.

## Work on a project

`run` and `build` work anywhere inside a project. `new` and `doctor` work everywhere.

### new

Writes a [project](project.md) that builds and passes its tests. It needs no network.

```text
bones-develop new <name> [--kind <kind>] [--extension] [--bones-path <checkout>]
```

| Option                          | Means                                                                                                                                                                |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--kind <app\|game\|egui\|web>` | what to start from; `app`, the default, is an empty window                                                                                                           |
| `--extension`                   | adds a WASM extension, its tests, and the calls that load it, to any kind. The extension gets the project's name, so a name of the engine, such as `web`, is refused |
| `--bones-path <checkout>`       | depends on a local copy of the **bones** repository instead of crates.io                                                                                             |

### run

Builds the application and its extension, starts the application with devtools on, and ends when it does. It does not watch the source: run it again after a change.

```text
bones-develop run [--offscreen] [--devtools <port>]
```

| Option              | Means                                                                                                          |
| ------------------- | -------------------------------------------------------------------------------------------------------------- |
| `--offscreen`       | draws in memory instead of a window, for a machine without a display                                           |
| `--devtools <port>` | the port that `bones-develop app` connects to; without it, [the same port](#which-application) as that command |

An application with [web pages](../app/web.md) needs its window and cannot run with `--offscreen`.

### build

Builds release versions of the application, the launcher, and the extension, and puts them in `dist/`.

```text
bones-develop build [--extension]
```

| Option        | Means                                                                                                                                                               |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--extension` | builds only the extension and puts it where the project runs it from; an application that is running replaces it without a restart, a paused one with its next step |

### doctor

Checks the machine and the project, and says how to fix what is missing. It has no options.

## Work on a running application

`bones-develop app` connects to an application that runs already, whether `run` started it or you did. Its commands build and start nothing, and each does one thing, like the commands of a debugger. The application needs [devtools](../tools/devtools.md) switched on, as in every project that `run` starts.

```text
bones-develop app [<port>] <command>
```

### Which application

An application is found by its port on this machine. The first of these that is set decides:

1. the port in the command, such as `bones-develop app 9000 pause`;
2. the variable `BONES_DEVTOOLS_PORT`;
3. the port the project remembers;
4. 8642.

A project remembers the port that `run` or the MCP tool `launch` used last, and the one you set yourself:

```text
bones-develop app default [<port>]
```

Without a port, `default` prints the one in use. The port is kept in the project's `.bones/` folder, which is not committed.

### pause, resume, and step

```text
bones-develop app pause
bones-develop app step [<frames>]
bones-develop app resume
```

`pause` stops time in any application, not only in a game: no part of it gets another tick, so games, animations, and timers in extensions stand still. The window keeps drawing and takes input, and the application reacts to it with the next `step`. `step` then runs exactly that many frames, 1 by default, and returns when they are done, however long that takes. It fails when the application finishes no frame for five seconds. `resume` lets time run again.

### press, type, and click

```text
bones-develop app press <key> [--frames <n>]
bones-develop app type <text>
bones-develop app click <x> <y> [--button <button>]
```

These act in the window as the user does. A focused text field or a button takes the input first, and what no widget takes reaches the rest of the application as an [`input/*` message](../app/drawing-and-input.md#reference). So they work on a form as well as on a game. Each returns when the application has reacted. A paused application reacts to a text or a click with the next `app step`.

`press` presses a key, holds it, and releases it. Keys have the names of the message `input/key-down`, such as `Left`, `Space`, or `A`. Join keys that are held together with `+`, as in `Ctrl+A`. `type` enters a text into the focused field; a line break in it is the Return key. Put `--` before a text that begins with two dashes, as in `type -- --help`. `click` moves the mouse to a position and clicks there. Positions are counted from the top left corner of the window and match the pixels of a screenshot while the window has the size it started with.

| Option                           | Means                                                                                    |
| -------------------------------- | ---------------------------------------------------------------------------------------- |
| `--frames <n>`                   | how long to hold the key, 1 frame by default; a paused application is stepped by as many |
| `--button <left\|right\|middle>` | the mouse button; `left` by default                                                      |

A [web page](../app/web.md) does not get this input, because the system draws it and not **bones**. Send [what the page would send](../tools/devtools.md#act-as-the-user) instead.

### screenshot

Saves what the application shows at this moment as a PNG. It presses nothing and moves no time.

```text
bones-develop app screenshot [--out <file.png>] [--window]
```

| Option             | Means                                                                          |
| ------------------ | ------------------------------------------------------------------------------ |
| `--out <file.png>` | where to save the picture; `screenshot.png` by default                         |
| `--window`         | the whole visible window, web pages included, instead of what the engine draws |

### messages, logs, and frame

```text
bones-develop app messages [<topic>] [--limit <n>]
bones-develop app logs [<part>] [--limit <n>]
bones-develop app frame
```

`messages` prints the recorded messages with their fields, oldest first; a topic or the beginning of one narrows them. `logs` prints the last log lines, of one module or extension when you name it. `frame` prints the draw commands of the last frame as text. `--limit` keeps only the newest lines.

### publish and send

```text
bones-develop app publish <topic> [<fields> | --hex <bytes>]
bones-develop app send <endpoint> [<text>]
```

`publish` publishes a message of the engine with its fields as JSON, such as `publish input/key-down '{"key": "Left"}'`. The tool does not know the fields of your application's own topics, so give their payload as hex: `publish my/topic --hex 01ff`. `send` asks one module or extension directly and prints its answer.

### extensions, load, unload, and reload

```text
bones-develop app extensions
bones-develop app load <name>
bones-develop app unload <name>
bones-develop app reload <name>
```

`extensions` prints the state of each extension. `load`, `unload`, and `reload` ask the application to change the one you name. It does so when it [allows devtools to](../tools/devtools.md#reload-an-extension), as a project made with `--extension` does; otherwise it refuses, and `logs` says so. A paused application changes it with the next `step`.

### stop

```text
bones-develop app stop
```

Asks the application to close, as the user would.

## Work with AI agents

### mcp

Offers the commands above to an AI agent over standard input and output, as [MCP tools](mcp.md). It has no options; the agent's own program starts it.

### ai-plugin

Installs, removes, or inspects the instructions that teach an AI agent to build on **bones**.

```text
bones-develop ai-plugin <install|remove|status> [<where>] [--overwrite]
```

| Option                                                   | Means                                                     |
| -------------------------------------------------------- | --------------------------------------------------------- |
| `--workspace <dir>`                                      | another folder than the current one, which is the default |
| `--global`                                               | every AI tool found on this machine                       |
| `--tool <antigravity\|claude\|codex\|copilot\|deepseek>` | one tool; may be repeated                                 |
| `--overwrite`                                            | also replaces or removes copies the user edited           |
