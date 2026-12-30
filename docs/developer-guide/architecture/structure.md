# Structure

This page shows what **bones** consists of, from the outside in: the system and its users, the pieces that are built and shipped, and the parts inside the engine. It ends with the source tree and a map from a kind of change to the folder it belongs in. Rules that hold across parts are in [concepts.md](concepts.md); how the parts act together is in [runtime.md](runtime.md).

## Context

**bones** is a set of Rust libraries and developer tools for building desktop applications and 2D games. A product team, human or AI, uses it to build an application; the people who use that application never meet **bones** itself.

```mermaid
flowchart LR
    Team["Product team"] -->|builds with| Bones["bones"]
    Bones -->|runs inside| App["Application"]
    User["Product user"] -->|uses| App
```

| Neighbour       | What passes between it and **bones**                                                                                               |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Product team    | Writes the application's `main`, its native modules, and its guests; drives and tests the running application with `bones-develop` |
| Product user    | Input, a window, sound; approval when a guest asks for a capability                                                                |
| Guest authors   | Extensions built against the message contract, possibly by people outside the product team                                         |
| Desktop system  | Windows, Linux, or macOS: window, input, audio, clipboard, dialogs, tray, webview                                                  |
| Release feed    | A manifest and an archive per platform, by default from the product's GitHub releases                                              |
| Package indexes | crates.io, npm, and GitHub releases carry what **bones** publishes ([releasing](../contributing/releasing.md))                     |

## Containers

Each piece below is built, versioned, and published by itself. A product links libraries into its own executables; **bones** ships no application of its own ([ADR-086](adr/ADR-086-applications-own-their-executables-and-their-deployment.md)).

```mermaid
flowchart TD
    Develop["bones-engine-develop"] --> Engine["bones-engine"]
    Engine --> Messages["bones-engine-messages"]
    Engine -.->|optional| AI["bones-engine-lib-ai"]
    Engine -.->|optional| Deployment["bones-engine-lib-deployment"]
```

| Piece                         | Responsibility                                                                                                        | Used by                                      | Behaviour                                              |
| ----------------------------- | --------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- | ------------------------------------------------------ |
| `bones-engine`                | The kernel, its modules, and the libraries for native code; the only crate an application needs                       | Applications                                 | [Components](#components)                              |
| `bones-engine-messages`       | Every message the engine defines, the WIT contract, the wire format, and bindings for Rust guests                     | The engine, guests in any language           | [Wire format](../contributing/wire-format.md)          |
| `bones-engine-lib-deployment` | The launcher's work, and installing, updating, and registering an application                                         | Launchers, applications, any other program   | [Deployment design](../design/deployment.md)           |
| `bones-engine-lib-ai`         | Installing instructions, skills, and tool servers for a user's AI agents; also the npm package `@bones-engine/lib-ai` | Applications, any Rust or TypeScript program | [AI setup design](../design/ai-setup.md)               |
| `bones-engine-develop`        | The `bones-develop` command: create, build, run, inspect, and drive a product                                         | Product developers and their agents          | [Developer tools design](../design/developer-tools.md) |
| `agent-plugins/`              | Skills that teach AI agents to use **bones** (`bones-user`) and to change it (`bones-dev`)                            | AI agents                                    | [Developer tools design](../design/developer-tools.md) |

The two `bones-engine-lib-*` crates never depend on the engine, so a program that is not a **bones** application can use them ([ADR-092](adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)).

A product built with **bones** has pieces of its own:

| Product piece | Contains                                                                                                                |
| ------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Application   | The program the user runs: its `main` function, which composes a kernel from `bones-engine`, and its native modules     |
| Launcher      | The small permanent executable a user starts; links only `bones-engine-lib-deployment`                                  |
| Guests        | Optional sandboxed parts: WASM extensions, linking `bones-engine-messages` when they are Rust, or folders of Lua source |

## Components

Inside `bones-engine`, parts belong to one of four groups. The kernel is always there; modules are composed by the application; the game engine is one module made of eight parts; the support libraries are plain functions for native code.

```mermaid
flowchart TD
    App["Application"] -->|composes| Kernel["kernel"]
    Kernel --> Modules["modules"]
    Kernel --> Infra["infra"]
    Modules --> Infra
    App -->|calls| Support["support"]
```

### Where a new ability goes

**Modules are the building block of the engine, and most work on it is work in a module.** About 85 percent of the engine's code is in modules, and the kernel exists to run them. So a new ability is a module unless one of the other rows fits better ([ADR-078](adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md)):

| The ability                                                                                            | Goes into                                                    | Because                                                                                                |
| ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------ |
| needs the desktop, a device, a library, or work in every frame, and more than one application wants it | **a new module**                                             | it can be left out, tested, and replaced alone                                                         |
| extends what a module already owns, such as a widget or a behaviour                                    | that module                                                  | one part owns each thing                                                                               |
| is useful without the engine too                                                                       | a library crate, and a bridge module that puts it on the bus | the library stays free of the engine ([ADR-071](adr/ADR-071-portable-libraries-and-bridge-modules.md)) |
| is wanted by one application                                                                           | a module in that application, not in **bones**               | it has the same contract, and can move here later                                                      |
| is content or a rule that should change while the application runs                                     | a guest                                                      | modules are compiled in                                                                                |
| is a function that only native code may call                                                           | `support`                                                    | it must not be reachable from a guest                                                                  |
| is what every module needs, without a dependency or hardware of its own                                | the kernel's infrastructure                                  | everything depends on it, so this is a decision of its own                                             |

[Add a module](../design/modules.md#add-a-module) lists the steps.

### Kernel

Every composition has these, with or without a window ([ADR-078](adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md)).

| Part                    | Responsibility                                                                                        | Behaviour                                                |
| ----------------------- | ----------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| builder                 | Turns the application's composition into a running kernel, in a fixed order                           | [Startup](runtime.md#startup)                            |
| runner                  | Owns the only loop and calls every module's frame hooks, naming none of them                          | [A frame](runtime.md#a-frame)                            |
| bus                     | Topics, direct sends, delivery, per-endpoint message allowances, and the module and service contracts | [Messaging design](../design/messaging.md)               |
| platform                | The window, input sources, pacing, and the offscreen mode                                             | [Platform design](../design/platform.md)                 |
| persistence and `files` | Saves each endpoint's own bytes; reads files under one granted folder                                 | [Persistence design](../design/persistence.md)           |
| permissions             | Checks a guest's calls against its grants                                                             | [Extensions design](../design/extensions.md#permissions) |
| logging                 | One replaceable sink with levels; every line names its source                                         | [Errors and logging](concepts.md#errors-and-logging)     |
| frame control           | Pauses, resumes, and steps the simulation from development tools                                      | [Observation design](../design/observation.md)           |

### Modules

Each is a folder of `bones-engine` behind a Cargo feature. An application uses one by enabling the feature and registering the module, and may register modules of its own. The endpoint is the name other parts address it by.

| Module            | Endpoint            | Responsibility                                                                                        | Behaviour                                                      |
| ----------------- | ------------------- | ----------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| renderer          | `renderer`          | Draws the `gfx/*` commands of every sender and presents the frame                                     | [Presentation design](../design/presentation.md)               |
| ui                | `ui`                | Draws widget trees with egui and reports what the user did to them                                    | [Presentation design](../design/presentation.md)               |
| web               | `web`               | Opens web pages as panels in the window and carries JSON to and from them                             | [Presentation design](../design/presentation.md)               |
| audio             | `audio`             | Plays effects, music, and voices on volume buses it saves                                             | [Audio design](../design/audio.md)                             |
| os                | `os`                | Clipboard, browser, file dialogs, folders, and HTTPS requests for parts that cannot reach the desktop | [Desktop capabilities design](../design/os.md)                 |
| window manager    | `window-manager`    | Reports and moves the desktop's windows; hotkeys, overlays, and popup menus                           | [Window manager design](../design/window-manager.md)           |
| tray              | `tray`              | The tray icon and its menu                                                                            | [Desktop integration design](../design/desktop-integration.md) |
| single instance   | `instance`          | Hands a second launch to the application already running                                              | [Desktop integration design](../design/desktop-integration.md) |
| wasm              | `extension-manager` | Loads, limits, reloads, and stops WASM extensions                                                     | [Extensions design](../design/extensions.md)                   |
| lua               | `lua-host`          | The same for guests written in Lua                                                                    | [Extensions design](../design/extensions.md)                   |
| devtools          | `devtools`          | Lets a tool on the same machine observe and drive the application                                     | [Observation design](../design/observation.md)                 |
| deployment bridge | `deployment`        | Puts the deployment library on the bus for one fixed application                                      | [Deployment design](../design/deployment.md)                   |
| AI setup bridge   | `ai`                | Puts the AI setup library on the bus with plugins fixed by native code                                | [AI setup design](../design/ai-setup.md)                       |

A **bridge module**, in a folder named `bridge_<name>`, joins an optional library to the bus and adds no rules of its own: it translates messages, runs the work off the frame thread, and decides what a guest may ask for ([ADR-071](adr/ADR-071-portable-libraries-and-bridge-modules.md)).

### Game engine

`GameEngine` registers eight parts in dependency order, each optional except the core. A part has one name everywhere: its endpoint, its topics, its Cargo feature, and its message module start with `game-` ([ADR-072](adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md)). Their behaviour is in the [game engine design](../design/game-engine.md).

| Part       | Endpoint          | Owns                                                                                  |
| ---------- | ----------------- | ------------------------------------------------------------------------------------- |
| core       | `game-core`       | Entities and their components, physics, tile maps, sprite animation, cameras          |
| states     | `game-states`     | The stack of game states and what each one pauses                                     |
| input      | `game-input`      | Which keys, buttons, and sticks mean which named action                               |
| effects    | `game-effects`    | Fades, particles, and effects a game registers                                        |
| behaviours | `game-behaviours` | Behaviours that run on entities: health, combat, movement, state machines, characters |
| area       | `game-area`       | The loaded area, its placed entities, flags, and save slots                           |
| inspector  | `game-inspector`  | Nothing; reads the others and shows what an entity carries                            |
| ui         | `game-ui`         | The stack of game screens, focus, and string tables                                   |

### Support libraries

Functions an application's native code calls directly. They have no endpoint on purpose: a guest that could start any program would leave its sandbox. `launch` and `watch` name nothing else of the engine, so each could become a library crate of its own; `consent` names only the permissions it grants. That happens when a program without the kernel needs it, not before ([ADR-071](adr/ADR-071-portable-libraries-and-bridge-modules.md)).

| Library | Responsibility                                                           | Behaviour                                              |
| ------- | ------------------------------------------------------------------------ | ------------------------------------------------------ |
| launch  | Find a program, start it detached, open a terminal at a folder           | [Platform design](../design/platform.md)               |
| watch   | Report changes under watched folders                                     | [Platform design](../design/platform.md)               |
| consent | Turn what a guest requests and the user's answer into the guest's grants | [Extensions design](../design/extensions.md#consent)   |
| build   | Build an application, its launcher, and its extensions with Cargo        | [Developer tools design](../design/developer-tools.md) |
| test    | Run a built extension on a kernel without a window                       | [Observation design](../design/observation.md)         |

## Source tree

```text
crates/
├── bones-engine/                 the engine
│   ├── src/infra/                the kernel's parts: bus, platform, runner, persistence, …
│   ├── src/kernel/               the builder and the running kernel; the only code that joins modules
│   ├── src/modules/              one folder per module; game_engine/ holds one per game part
│   ├── src/support/              launch, watch, consent
│   ├── src/build/, src/test/     the build and test libraries
│   ├── examples/, tests/         small compositions, and tests through the public API
├── bones-engine-messages/        messages, generators, and wit/ with the contract
├── bones-engine-lib-deployment/  launcher, install, update, registration
└── bones-engine-lib-ai/          AI setup, and npm/ with its TypeScript package
apps/bones-engine-develop/        the bones-develop command, its templates, the bones-user plugin
agent-plugins/                    the marketplace and the bones-dev plugin
examples/                         products, guests, and the code shown in the user guide
schemas/                          generated JSON schemas for areas and game screens
docs/                             the user guide and this guide
xtask/                            the repository's own checks and generators
```

`cargo xtask lint` reads the engine's source and refuses a name that crosses a border: a module may name `infra` and itself, never another module, and only `kernel/` joins modules ([concepts](concepts.md#dependency-direction)).

## Change map

Find the kind of change, then the folder, the contract it touches, and what must change with it. A change to any contract also needs its use case and user page checked.

| Change                          | Where                                                                                     | Contract it touches                                      | Update and check                                                                                                                                                                                                                                            |
| ------------------------------- | ----------------------------------------------------------------------------------------- | -------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A new topic or field            | `crates/bones-engine-messages/src/<area>/`, then the module that handles it               | The guest contract, on its own version line              | [Adding a topic](../contributing/wire-format.md#add-a-topic) lists the steps                                                                                                                                                                                |
| A new module                    | `crates/bones-engine/src/modules/<name>/`, a feature, and its public name in `src/lib.rs` | [Module contract](../design/modules.md)                  | [Adding a module](../design/modules.md#add-a-module) lists the steps                                                                                                                                                                                        |
| A new widget kind for everyone  | `crates/bones-engine/src/modules/ui/standard/` and the message in `bones-engine-messages` | The widget tree                                          | The list of kinds on the [widget page](../../user-guide/app/ui.md); `cargo wit update`; the ui module's tests                                                                                                                                               |
| A new behaviour for every game  | `crates/bones-engine/src/modules/game_engine/behaviours/`                                 | Component names and their JSON                           | [Game engine design](../design/game-engine.md), the [behaviours](../../user-guide/reference/behaviours.md) reference; the behaviours tests                                                                                                                  |
| A field in area or screen data  | `modules/game_engine/area/format*` or `modules/game_engine/ui/`                           | The JSON a game ships                                    | The field's doc comment is its description; `cargo xtask schemas`, `cargo xtask guide`. An optional field leaves an area's `api` alone, a breaking change raises it ([ADR-075](adr/ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md)) |
| A new builder call              | `crates/bones-engine/src/kernel/`                                                         | The public Rust API                                      | The [kernel builder](../../user-guide/reference/kernel-builder.md) reference; an integration test in `crates/bones-engine/tests/`                                                                                                                           |
| Support for another desktop     | The module's backend: `modules/window_manager/`, `modules/os/`, `infra/platform`          | None: the backend sits behind the module's own interface | The module's README says how a backend is chosen and tested; the tables of desktops on the module's design page and user page                                                                                                                               |
| A desktop registration detail   | `crates/bones-engine-lib-deployment/src/install/registration/`                            | None                                                     | [Deployment design](../design/deployment.md); the library's tests                                                                                                                                                                                           |
| A `bones-develop` command       | `apps/bones-engine-develop/src/`, `templates/` for generated projects                     | The command line and its MCP tools                       | The [commands](../../user-guide/bones-develop/commands.md), the use cases; an MCP tool only when an agent needs it while the application runs; the tool's tests, which build a generated project                                                            |
| A repository check or generator | `xtask/src/`                                                                              | None outside the repository                              | [Building](../contributing/building.md); a test beside the check                                                                                                                                                                                            |
| A generated file                | Never by hand: change its source and run its generator                                    | As its source                                            | [Documentation](../contributing/documentation.md) lists the generators; `cargo xtask test` fails while one is stale                                                                                                                                         |
| An agent skill                  | `apps/bones-engine-develop/bones-user/` or `agent-plugins/bones-dev/`                     | None                                                     | `cargo xtask plugin-docs`, `cargo xtask plugins`                                                                                                                                                                                                            |
