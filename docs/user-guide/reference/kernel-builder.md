# Kernel builder

This page lists every call of the builder that composes an application, with its default, and every Cargo feature of `bones-engine`. [Composing an application](../app/composing.md) explains how they fit together.

A builder call needs the feature named beside its table, and does nothing until `.run()` or `.build()`. A mistake in a call, such as a rate of zero, is reported there too.

## Window and interface

Feature `presentation`, which is on by default, unless the row names another.

| Call                              | Does                                                                                              | Without it             |
| --------------------------------- | ------------------------------------------------------------------------------------------------- | ---------------------- |
| `.window(title, width, height)`   | opens the window and brings the renderer                                                          | no window: headless    |
| `.min_window_size(width, height)` | stops the user making the window smaller                                                          | no minimum             |
| `.window_decorations(false)`      | removes the system's title bar and border                                                         | the system's own frame |
| `.app_id(id)`                     | names the window for the desktop; must equal the id of the [desktop entry](../app/deployment.md)  | no icon match on Linux |
| `.without_renderer()`             | keeps the window without the renderer, for web panels or a drawing module of your own             | the renderer draws     |
| `.offscreen()`                    | draws into memory instead of a display                                                            | a visible window       |
| `.offscreen_from_env(variable)`   | the same, only when the variable is set to anything but empty or `0`                              | a visible window       |
| `.ui()`                           | [desktop widgets](../app/ui.md)                                                                   | no widgets             |
| `.ui_kind(kind)`                  | adds a widget kind of your own, and `.ui()` with it; a kind named like a standard one replaces it | the standard kinds     |
| `.ui_native_look(false)`          | keeps the widgets' look fixed instead of following the desktop                                    | follows the desktop    |
| `.web()` (feature `web`)          | [web panels](../app/web.md); needs a visible window                                               | no panels              |

## Modules

| Call                             | Feature      | Does                                                                              |
| -------------------------------- | ------------ | --------------------------------------------------------------------------------- |
| `.module(module)`                | —            | registers any module: one **bones** ships or [your own](../extensions/modules.md) |
| `.os()`                          | `os`         | [clipboard, dialogs, browser, fetch](../app/os.md) for code on the bus            |
| `.game_engine(engine)`           | `game-core`  | the parts of the [game engine](../game-engine/index.md), after `.window(...)`     |
| `.single_instance(primary)`      | `instance`   | receives later launches; [the claim](../app/single-instance.md) comes first       |
| `.deployment(config)`            | `deployment` | [installation and updates](../app/deployment.md) over the bus                     |
| `.devtools_from_env(variable)`   | `devtools`   | opens [devtools](../tools/devtools.md) when the variable holds a port number      |
| `.devtools_redacting(predicate)` | `devtools`   | records matching messages without their content                                   |

## Storage

Always available.

| Call                       | Does                                                         | Default                                   |
| -------------------------- | ------------------------------------------------------------ | ----------------------------------------- |
| `.saves_dir(path)`         | the folder for [saved state](../app/saved-state.md)          | `states`                                  |
| `.read_only_persistence()` | loads saved state and ignores every save                     | saves are written                         |
| `.files_root(path)`        | the one folder extensions may read, at most 4 MiB for a file | none: the `files` endpoint does not exist |

A relative path given to the kernel, here or in the tables below, starts at the folder of the executable, not at the folder the program was started from. The Lua host's `guests_dir` and the game engine's `Areas::new` do not follow this rule: give them an [absolute path](../game-engine/index.md#start-your-own-game).

## WASM extensions

Feature `wasm`.

| Call                                        | Does                                                                              | Default                          |
| ------------------------------------------- | --------------------------------------------------------------------------------- | -------------------------------- |
| `.extensions_dir(path)`                     | the folder searched for `.wasm` files, subfolders included                        | none: no extensions              |
| `.catalog_extension(name, path)`            | adds one file by name, from any folder                                            | —                                |
| `.startup_extension(name)`                  | starts only the extensions named this way; repeat it for each                     | all that were found start        |
| `.required_extension(name)`                 | starts it, and makes the start of the application fail when it cannot             | a failure is logged              |
| `.extension_controller(name)`               | the one sender that may load, unload, and reload extensions                       | nobody may                       |
| `.extension_permissions(name, permissions)` | the topics and endpoints an extension [may not use](../extensions/permissions.md) | everything on the bus is allowed |
| `.extension_budget(limits)`                 | messages an extension may receive and publish in one frame                        | 1,024 each                       |
| `.extension_load_timeout(duration)`         | how long loading may take                                                         | 1 s                              |
| `.extension_call_timeout(duration)`         | how long one later call may take                                                  | 50 ms                            |

The Lua host is a module with calls of its own: see the [Lua API](lua-api.md#host).

## Running

| Call              | Does                                                                                                                                                                                                | Default         |
| ----------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| `.logger(logger)` | where log lines go; modules find it as [a service](../extensions/modules.md#use-what-other-modules-offer); [create one](../app/composing.md#create-the-logger-and-write-a-log-file) to write a file | standard output |
| `.tick_hz(rate)`  | frames for each second; above zero                                                                                                                                                                  | 60              |
| `.run()`          | runs until the window closes or something asks to exit                                                                                                                                              | —               |
| `.build()`        | returns a kernel that you [step yourself](../app/composing.md#run-your-own-loop)                                                                                                                    | —               |

## Kernel features

Only `presentation` is on by default. `default-features = false` gives a headless kernel: the bus, the frame loop, saved state, and granted files.

| Feature               | Brings                                                                                    |
| --------------------- | ----------------------------------------------------------------------------------------- |
| `presentation`        | window, renderer, widgets                                                                 |
| `web`                 | [web panels](../app/web.md), and `presentation`                                           |
| `audio`               | [sound](../app/audio.md)                                                                  |
| `os`                  | [desktop capabilities](../app/os.md)                                                      |
| `tray`                | [the tray icon](../app/tray.md), and `presentation`                                       |
| `window-manager`      | [the desktop's other windows](../app/window-manager.md)                                   |
| `instance`            | [one running copy](../app/single-instance.md)                                             |
| `deployment`          | [installation and updates](../app/deployment.md)                                          |
| `deployment-download` | the same with a built-in HTTPS download                                                   |
| `ai`                  | [AI support](../ai/setup.md)                                                              |
| `launch`, `watch`     | libraries that [start programs and watch folders](../app/programs-and-folders.md)         |
| `wasm`, `lua`         | hosts for [WASM extensions](../extensions/wasm.md) and [Lua guests](../extensions/lua.md) |
| `consent`             | a library that asks the user [what a guest may do](../extensions/permissions.md)          |
| `devtools`            | [the local control channel](../tools/devtools.md)                                         |
| `test`, `test-render` | for tests only: [the test harness](../tools/testing.md), headless or with pixels          |
| `build`               | for build scripts: builds an application and its extensions                               |

The game engine:

| Feature             | Brings                                                                       |
| ------------------- | ---------------------------------------------------------------------------- |
| `game`              | every part below but `game-area-scripts`, and `audio`                        |
| `game-core`         | [entities, physics, cameras, tile maps](../game-engine/game-core.md)         |
| `game-behaviours`   | [behaviours](../game-engine/behaviours.md)                                   |
| `game-area`         | [levels as data](../game-engine/area.md), and `game-behaviours`              |
| `game-area-scripts` | a Lua script for each area, with `game-area` and `lua`                       |
| `game-ui`           | [menus and heads-up displays](../game-engine/game-ui.md), and `presentation` |
| `game-input`        | [named actions](../game-engine/input.md)                                     |
| `game-effects`      | [effects](../game-engine/effects.md)                                         |
| `game-states`       | [title, play, and pause](../game-engine/states.md)                           |
| `game-inspector`    | [the inspector](../game-engine/inspector.md), and `presentation`             |

Every part of the game engine brings `game-core`. On [docs.rs](https://docs.rs/bones-engine), each item names the feature it needs.
