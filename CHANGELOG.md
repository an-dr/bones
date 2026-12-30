# Changelog

bones is three main crates and optional libraries (ADR-085). Each has its own version line, so each entry says which one it belongs to:

- **engine** — `bones-engine`, tagged `v<version>`. What an application links.
- **ABI** — `bones:extension` and `bones-engine-messages`, tagged `abi-v<version>`. What a `.wasm` extension is built against.
- **develop** — `bones-engine-develop`, tagged `develop-v<version>`. The `bones-develop` command.
- **lib-deployment** and **lib-ai** — `bones-engine-lib-deployment` and `bones-engine-lib-ai`, tagged `lib-deployment-v<version>` and `lib-ai-v<version>`. Optional libraries that work without the engine.

An ABI entry concerns every extension in existence, in any language. An engine entry concerns only projects that link the library. Through engine 6.3.0, the engine line covered the developer tool and both libraries as well.

## engine 7.0.0-pre.3 - 2026-12-30

### Changed

- **An extension may do only what the application grants.** `Permissions::deny` is gone; `Permissions::none()` with `.ui()`, `.graphics()`, `.input()`, `.audio()`, `.saved_state()`, `.exit()`, `.publish([…])`, `.subscribe([…])`, and `.send([…])` says what a WASM extension or a Lua guest may do, and `Kernel::default_extension_permissions` and `LuaHost::default_permissions` say it for those without an entry. Without a grant an extension runs, logs, hears the tick, and uses the topics under its own name; the log names each missing grant. `Permissions::all()` is the old default. `request-exit`, which no list covered, needs a grant too.
- **The name of an extension is checked.** It holds only `a` to `z`, `0` to `9`, `_`, and `-`, and an extension named like a part of the engine, a module, another extension, or a Windows device such as `con` is not loaded. Before, `persistence.wasm` replaced the engine's own endpoint, and two names that differ in case shared one file of saved state on Windows.
- **A Lua guest that cannot load with changed permissions stops.** Before, the old instance kept running with the permissions it had.
- **engine, ABI: each desktop ability has a topic of its own.** `os/clipboard`, `os/open`, `os/dialog`, and `os/fetch` replace `os/request`, with the same payload, so an application can grant the clipboard without the network.
- **engine, ABI: an answer of the `os` module goes only to the one who asked.** It comes on `os/<name>/reply`, which an extension hears without a grant, instead of `os/reply`, where every extension with that grant could read clipboard text another asked for. `bus::subscribe::<os::Reply>()` subscribes to it. `Reply` has no `requester`, and `os/result` with `os::Result` is removed ([ADR-090](docs/developer-guide/architecture/adr/ADR-090-an-os-answer-goes-only-to-the-guest-that-asked.md)).
- **engine, ABI: `ui/key` works for shortcuts.** It carries the modifiers held and every common key, not only the few a text field needs, and `Ctrl+S` or `F5` arrive while a text field has the focus. AltGr characters stay text. Ctrl+H, K, U, and W no longer delete text on Windows and Linux.
- **all libraries: enums that may gain variants are `#[non_exhaustive]`.** A `match` on one, such as `ui::Event`, `Layout`, or `Inbound`, needs a `_` arm, and in return a later 7.x or 4.x may add variants. Closed ones, such as `PanelSide` and `Level`, stay as they are.
- **A consent capability carries permissions,** and `Consent::grants` replaces `Consent::deny_list`.
- **`test::App::load` and `App::rendered` take the permissions of the extension,** so a check fails where the application would refuse a call.
- **The terminal no longer shows a debug line for every tick.** The tick itself is still on the bus as `core/tick`.
- **The game engine's modules nest under `bones_engine::game_engine`.** `game_core` becomes `game_engine::core`, `game_ui` becomes `game_engine::ui`, and `input_actions` becomes `game_engine::input`; `gameplay` becomes `game_engine::behaviours`; `area`, `effects`, `inspector`, and `states` keep their names there. [Move from bones 6 to bones 7](docs/user-guide/tools/migrate-to-7.md) lists every path.
- **engine, ABI: every part of the game engine has one name that starts with `game-`.** The endpoints and topics `actions`, `area`, `effects`, `gameplay`, `inspector`, and `states` become `game-input`, `game-area`, `game-effects`, `game-behaviours`, `game-inspector`, and `game-states`, and the modules of `bones_engine_messages` follow them, such as `game_area`. The features `gameplay`, `area`, and `area-scripts` become `game-behaviours`, `game-area`, and `game-area-scripts`; `GameEngine::gameplay()` becomes `behaviours()`. Extensions that use these topics need a new build, and a game has to rename its saved `area.bin` to `game-area.bin` to keep its save slots ([Move to bones 7](docs/user-guide/tools/migrate-to-7.md#6-keep-the-save-slots-of-a-game)).
- **The data format schemas are renamed.** `schemas/area.schema.json` is `schemas/game-engine-area.schema.json`, and `schemas/game-ui.schema.json` is `schemas/game-engine-ui.schema.json`. An editor takes them by URL from the tag of the engine version ([schemas](schemas/README.md)).
- **Widgets stay on screen while the simulation is paused,** those of native code and of extensions. Before, they disappeared until the next step, and a click on one was lost.
- **Offscreen pictures show text and shadows as in a window.** SDL's software renderer drew them as solid black blocks.
- **engine, develop: a long `step` or `press --frames` runs to its end.** `/step` gave up five seconds after it began; now it does so only when no frame finishes for five seconds.
- **Two modules with one name make `build` fail.** Before, both received messages and only the last one answered direct sends. The names of kernel endpoints, such as `persistence`, are taken as well.
- **Saved state and granted files answer in `init`.** `persistence` and `files` register before every module, so a native module and a Lua guest load while they start, as a WASM extension always could. In `BuiltKernel::modules` they now come first.
- **An extension that is stopped or reloaded frees its memory,** WASM or Lua. Before, the old instance stayed in memory until the application ended.
- **`SendError::Timeout` is removed (ADR-088).** Direct sends remain single-threaded and synchronous without a separate native deadline, and fail only with `UnknownEndpoint` and `Cycle`.
- **`Envelope::correlation` is removed.** Async replies already carry `request_id` in their payloads, and guests never saw envelope correlation. `BridgePublisher::publish` now takes only the payload.
- **engine, ABI: saved state has one path, and it reports failures.** `bus::load_state` and `bus::save_state` return `StateError`, so a part learns when a file cannot be written or read; before, an unreadable file looked like one that was never saved. The topic `persistence/save` is removed. A native module uses `Registry::load_state` and `save_state`, and a Lua guest `bones.load_state` and `bones.save_state`.
- **engine, ABI: extension widget events publish on per-owner topics `ui/<owner>/<event>`.** Extensions subscribe to their own prefix (`bus::subscribe::<Clicked>()` puts the name in, or `ui/<owner>/*`) instead of shared `ui/*` topics; `Inbound::decode` decodes per-owner topics automatically. The log names the right topic when an extension subscribes to another one, and `App::send` in tests delivers a widget event on the extension's own topic.
- **Lua `require` is confined to each guest's folder.** `package` is removed and `require` rejects `..`, absolute paths, and links escaping the guest directory.
- **`LuaHost::guests_dir`, `Areas::new`, and `Areas::assets` resolve relative paths against the executable folder,** matching `Kernel::extensions_dir`, `saves_dir`, and `files_root`.
- **engine, ABI: a text field can have several lines.** `TextEdit::multiline(text)` with `.rows(n)` and `.monospace(true)`; Enter adds a line, and the field grows with its text. The props of `text-edit` end with `rows` and `monospace`.
- **engine, ABI: a save dialog.** `DialogAction::SaveFile` on `os/dialog` suggests a file name and answers the chosen path; an `OsBackend` of your own needs `save_file`.

### Added

- **A `UiView` hears the shutdown and may call the ui from an event.** `begin_shutdown` is the place to save, `Frame::owner` says the view's name, and the ui service is free during `on_event`; before, a view that locked it there hung.
- **docs: [native modules](docs/user-guide/extensions/modules.md) are a way to extend the engine,** explained beside WASM extensions and Lua guests: from a first module to messages, services, tests, and a crate of its own.
- **Devtools gives input to the window.** `POST /input` presses keys, types text, and uses the mouse as the user does, so widgets and text fields get it before it becomes an `input/*` message. A message published on `input/*` still skips them.
- **The application's logger is a service.** A module gets it in `init` with `ctx.get_service::<Logger>()`, so its constructor need not take one. Audio now logs a sound that does not load or was never loaded, and `persistence` a save that fails.
- **`Bus::publish_message(sender, &message)`** publishes a typed message without building an `Envelope`.
- **Game-UI labels wrap to their width.** A `label` breaks into lines between words and at `\n`, growing vertically a line at a time, while buttons and inputs stay on one line.
- **WASM extensions can subscribe after `init`.** Calls to `subscribe` during `on_tick` or `on_message` attach immediately to the extension's live endpoint with pattern deduplication.
- **The system's text input is on only while something uses it.** `ui` and `game-ui` turn it on while a text field has the focus, through `Module::wants_text_input`, and any other endpoint by subscribing to `input/text`. `ui` logs a one-time warning when a widget emits an unsupported `PaintCallback`.

### Fixed

- **Ctrl with Alt types a character instead of copying, cutting, or pasting,** as AltGr does on many keyboards.

## ABI 4.0.0-pre.2 - 2026-12-30

The entries of engine 7.0.0-pre.3 marked **ABI** or **all libraries** belong to this version as well. Every extension needs a new build.

### Changed

- **`bones:extension` carries the version of `bones-engine-messages`.** It is 4.0.0 instead of 1.0.0, so an extension built for bones 6 is refused at load, with a log line that says to rebuild it. Before, it loaded and misread messages. An extension runs on its own 4.x version and every later one; a pre-release fits only itself ([ADR-092](docs/developer-guide/architecture/adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)).
- **`window_manager::Snapshot` is a reply, not a topic.** It has `encode` and `decode` of its own and is no longer in `TOPICS`.

### Added

- **The specification covers every reply and widget.** `wire-format.json` names what each endpoint answers (`persistence/reply`, `files/reply`, `web/reply`, `game-core/reply`, `window-manager/snapshot`) and the properties of each widget kind (`ui/spec:button`), and every payload has a conformance vector.
- **Private topics are part of the specification.** `wire-format.json` marks the messages that arrive with an extension's name in the topic, and `private_topic` in `bones-engine-messages` converts between the two forms. Lua's `messages.decode`, the MCP server, and `App::published` read them as well.
- **The TypeScript codec covers every message,** tagged unions, lists, and widget trees included. `messageName(topic)` names a received topic for `decode`.
- **Every widget kind has a `new`** and a method for each optional property, and `IconButton::icon` makes a button without a caption.
- **An extension can ask for its own name** with the host call `name`, so `bus::subscribe` finds the topics addressed to it and a renamed `.wasm` keeps its widget events.

## develop 1.0.0-pre.2 - 2026-12-30

### Changed

- **Every kind of project is native, and `--extension` adds a WASM extension to any of them.** `bones-develop new --kind game`, `egui`, and `web` put their content into the application itself instead of a WASM extension, so they need no `wasm32-wasip2` target. `game` now composes the game engine. The kind `embed`, another name for `game`, is gone.
- **`bones-develop app` works on a running application, as a debugger does.** Its commands `pause`, `resume`, `step`, `press`, `type`, `click`, `screenshot`, `messages`, `logs`, `frame`, `publish`, `send`, `extensions`, `load`, `unload`, `reload`, and `stop` attach to an application with devtools on, wherever it was started: `bones-develop app step 10`, or `bones-develop app 9000 step 10` for one on another port. A project remembers the port of its last run, and `app default <port>` sets it. `publish --hex` sends a topic of the application's own. `screenshot` no longer builds or starts anything, so its options `--press` and `--frames` are gone: use `app press` and `app step`. The MCP server gains the tools `press`, `type`, and `click`.
- **`run` replaces `watch`.** It builds the application once and starts it with devtools; it does not rebuild or restart on a save. `run --offscreen` needs no display. `build --extension` builds only the extension, and a running application replaces it.
- **A project with `--extension` lets devtools control its extensions,** so `app load`, `unload`, and `reload` work in it.
- **`plugin` is now `ai-plugin`.**

### Added

- **The rules for agents follow version 7** in what they say of extension names, private topics, and `os` answers.
- **The agent skills say that native behavior goes into a module,** and where a new ability of the engine belongs. Spec-driven development is mandatory for changes to bones: documents first, then code built from them.

## lib-ai 1.0.0-pre.3 - 2026-12-30

### Changed

- **Enums that may gain variants are `#[non_exhaustive]`.** A `match` on one needs a `_` arm.
- **`wit-bindgen` is a dependency only for WebAssembly.** A native build no longer compiles it.

## lib-deployment 1.0.0-pre.2 - 2026-12-30

### Changed

- **Enums that may gain variants are `#[non_exhaustive]`.** A `match` on one needs a `_` arm.

### Added

- **`InstallConfig` is `Clone`,** so an application can ask for its data folder and hand the same configuration to `.deployment(...)`.

### Fixed

- **Registering an application from two threads at once no longer crashes it** on Windows, which happened now and then.

## engine 7.0.0-pre.2 - 2026-12-27

### Changed

- **Bridge modules and `deployment` capability naming (ADR-071).** `bones-engine` renames features `install` / `install-download` to `deployment` / `deployment-download`, `InstallModule` to `DeploymentModule`, `Kernel::install` to `Kernel::deployment`, and internal bridge folders to `modules/bridge_ai` and `modules/bridge_deployment`. Bridge modules now implement `BridgeModule` wrapped in the sealed `Bridge<B>` adapter, enforced by `cargo xtask lint`.

## ABI 4.0.0-pre.1 - 2026-12-27

### Changed

- **`install/*` topics renamed to `deployment/*`.** `install/request` and `install/result` become `deployment/request` and `deployment/result`, `bones_engine_messages::install` becomes `bones_engine_messages::deployment`, `Inbound::InstallResult` becomes `Inbound::DeploymentResult`, and the endpoint name becomes `"deployment"`. Applications sandboxing guests must deny `deployment/*` instead of `install/*`.

## lib-ai 1.0.0-pre.2 - 2026-12-27

### Changed

- **Portable across native and `wasm32-wasip2`; `bones-ai` CLI removed (ADR-071).** All OS and filesystem calls go behind `Host` (with `NativeHost` behind the default `native` feature) and `PathStyle`-aware path helpers; the standalone `bones-ai` executable is removed in favour of the Rust crate, `bones-engine`'s `ai` bridge module, and `@bones-engine/lib-ai`.

### Added

- **`@bones-engine/lib-ai` WebAssembly/TypeScript package.** Ships the `bones:lib-ai@1.0.0` WIT contract, `wasm` feature adapter, zero-dependency Node/WASM package under `crates/bones-engine-lib-ai/npm/`, and WIT-generated TypeScript definitions.

## engine 7.0.0-pre.1 - 2026-12-26

[Move from bones 6 to bones 7](docs/user-guide/tools/migrate-to-7.md) goes through these changes in order.

### Changed

- **`bones-kernel` is now `bones-engine`, and it is the only engine crate.** Every `bones-module-*`, `bones-game-engine-*`, and plain library crate is a part of it, behind the feature it already had (ADR-085). An application that depended on `bones-kernel` alone changes the name; one that named an internal crate uses `bones_engine`'s export of it. Without a public export are the web backend types, `Renderer`, `InstanceModule`, and the infrastructure behind the `files` and `persistence` endpoints.
- **`bones-build` and `bones-test` are the features `build` and `test`.** `bones_build::` becomes `bones_engine::build::` and `bones_test::` becomes `bones_engine::test::`; the harness's `render` feature is `test-render`. Depend on it with `default-features = false`, and enable the test features only where tests are: `test-render` turns off a safety check of SDL.
- **A launcher links `bones-engine-lib-deployment`** in place of `bones-execs`: `bones_execs::launcher` becomes `bones_engine_lib_deployment::launcher`.
- **What an installation does without a kernel is `bones_engine::install::Installation`.** `install`, `rollback`, `register`, and the other methods moved there from `InstallModule`, which now only serves the bus.
- **Only `presentation` is enabled by default.** Add `audio` and `game-core`, or `game` for the whole game engine, where an application relied on them.
- **`pubsub-bus` comes from crates.io.** A clone of bones, or a project that keeps bones as a submodule, no longer needs its submodules.

### Added

- **`game` feature**, which enables all parts of the game engine and `audio`; `area-scripts` stays opt-in.
- **`bones_engine::os`** exports `OsModule`, `OsBackend`, and `SystemOsBackend`, so an application can supply its own backend.

## ABI 3.1.0-pre.2 - 2026-12-26

The contract itself is unchanged since 3.0.0: an extension needs no rebuild.

### Changed

- **The contract is a folder of `bones-engine-messages`.** `bones-engine-wit`, new in 3.1.0-pre.1, is gone; `crates/bones-engine-messages/wit/` holds the WIT package, wire format, and vectors, and still works when copied alone. The Rust guest bindings stay at `bones_engine_messages::guest`.

## develop 1.0.0-pre.1 - 2026-12-26

### Changed

- **`bones-develop` is the crate `bones-engine-develop`, with its own version.** Install it with `cargo install --git https://github.com/an-dr/bones bones-engine-develop`.
- **It works with engine 7.0 and newer.** In a project on an older engine, every command stops and links to the repository, where that release has its own tools; `doctor` reports it.
- **`new` and `add` pin the newest release they support**, and the newest pre-release while 7.0 has none.
- **A new project's launcher is a package of its own**, `launcher/`, beside `app/`, so it carries none of the application's features.

### Fixed

- **`self-update` installs the crate under its current name.**

## lib-deployment 1.0.0-pre.1 - 2026-12-26

### Added

- **`bones-engine-lib-deployment`, how an application installs and updates itself, as a library** (ADR-068). It holds the launcher of `bones-execs`, the version rules of `bones-versioning`, and, with its `install` feature, the placement, updates, rollback, and desktop registration of the engine's install module. A program that does not run on bones can use it alone.

## lib-ai 1.0.0-pre.1 - 2026-12-26

### Changed

- **`bones-ai` is the crate `bones-engine-lib-ai`, an optional library with its own version** (ADR-069). The command stays `bones-ai`.

## ABI 3.1.0-pre.1 - 2026-12-26

### Changed

- **`bones-messages` is now `bones-engine-messages`.**
- **`wit/` generates its own files.** `cargo wit update` and `cargo wit check` replace `cargo xtask wire-format`; in a copy of `wit/` alone, run `cargo run --features generate --bin wit -- update`.
- **`wit/wire-format.md` is now `wit/docs/wire-format.md`.** When a core payload does not decode, the log links to that page on the web, at the ABI version the program was built with.

### Added

- **`cargo wit add-vector <topic> '<values as JSON>'`** appends a conformance vector with its bytes worked out from `wire-format.json`. The vectors are now part of the contract and `bones-engine-messages` is tested against them; `cargo xtask vectors`, which wrote them from its codec, is gone.
- **The TypeScript message codec is part of the contract.** `wit/typescript/` holds what was in `examples/extensions/ts-demo/src/`, and `cargo xtask dist` ships it. `cargo wit update` replaces `cargo xtask ts-codec`.
- **`bones-engine-wit`, the extension contract as a crate.** `wit/` holds the WIT package, the wire format, and the vectors as before, and is now also the crate that gives Rust their text and the guest bindings. `bones-engine-messages` re-exports the guest bindings at the same path, so an extension changes nothing.
- **`bones_engine_messages::ABI_VERSION`**, the version of the ABI line a program is built with.

## engine 6.3.0 - 2026-12-17

### Added

- **AI support.** With the `ai` kernel feature, an application teaches its users' AI agents to work with it: to sort its downloads, organize its files, generate a widget, or whatever its instructions say. It installs the skills and MCP servers the application ships in Claude Code, Codex, GitHub Copilot CLI, Antigravity, and DeepSeek Harness, or in one folder through its `AGENTS.md`. What an agent must know at every start, it puts into the file the tool always loads. It copies or links, tells an outdated, edited, or renamed skill apart, updates and uninstalls, checks for what is broken, and edits permanent and temporary sections of `AGENTS.md` and `CLAUDE.md`. The `bones-ai` crate and command do the same without the kernel; `ai/request` and `ai/result` are new messages.
- **Guidance for agents.** The `bones-dev` plugin says how to review a change to bones, and `bones-user` how to give a product AI support.

## engine 6.2.0 - 2026-12-13

### Added

- **Webview background colour.** The `__bonesWindowAction` message `background:#rrggbb` sets the colour shown wherever the page has not painted yet. Send it whenever the page's background changes. On Linux, a growing frameless window then shows that colour, not black, while WebKit catches up with the new size: `WryBackend` applies it to the webview, to the GDK windows GTK clears before each repaint, and to the X windows of the SDL parent and its webviews.

### Fixed

- **Frameless webview window moves on Linux.** A title-bar `drag` action did nothing on X11 and Xwayland: GTK 3 ignores `begin_move_drag` on foreign windows such as the SDL parent. `WryBackend` now sends the EWMH `_NET_WM_MOVERESIZE` move request itself, the same request GDK sends for an edge resize.

## engine 6.1.1 - 2026-12-13

### Fixed

- **Frameless webview dragging and resizing on Linux.** `WryBackend` now initiates native X11 window moves and edge resizes via `gdk_x11_window_foreign_new_for_display` (`begin_move_drag` / `begin_resize_drag`) when handling `__bonesWindowAction` `drag` and `resize:<edge>` messages, and flushes pending GTK teardown events on panel close so closing a webview before destroying the parent SDL window no longer triggers an asynchronous `BadWindow` X11 error.

## engine 6.1.0 - 2026-12-12

### Added

- **Frameless windows and webview window controls.** `KernelBuilder::window_decorations(false)` opens a borderless SDL3 window, and `WryBackend` handles `__bonesWindowAction` IPC messages (`minimize`, `toggleMaximize`, `close`, `drag`, and `resize:<edge>`) with live `SDL_AddEventWatch` bounds syncing during native Windows modal resize loops.
- **Generated reference in the user guide.** `cargo xtask guide` fills each page's topic tables from `wit/wire-format.json`, which now describes every topic, each code block from a compiled crate in `examples/guide/`, and the `area.json` and game-ui document tables from JSON Schemas in `schemas/`, made by `cargo xtask schemas` from the types that read them, so a page's facts come from their source and its examples from code that builds; the workspace tests fail while a block is stale. An editor can check an area or a screen against those schemas.
- **The user guide is checked.** The workspace tests fail when a core topic, endpoint, or `bones-kernel` feature is named on no user guide page, and `cargo xtask check-docs`, run in CI, warns when commits change user-facing code but no guide page.
- **An inspector.** The opt-in `game-inspector` part answers what any entity of a running game carries and what drives it, keeps recent game events, and draws an overlay describing the entity under the cursor (`inspector/overlay`, F4); behaviours show themselves through `Behaviour::inspect`.
- **A game state stack.** The opt-in `game-states` part keeps menu, play, pause, and cutscene states that the controller pushes, pops, replaces, and resets, announces what entered and left, and pauses the world, effects, and sound as the states in it ask; `states/*`, `effects/pause`, and `audio/pause` are new messages.
- **Richer game screens.** Games register their own node types with `GameEngine::widget`, screens gain text inputs, scroll containers, per-language string tables, and enter and exit transitions, and the platform publishes typed characters; `input/text`, `game-ui/strings`, and `game-ui/language` are new messages. The quests example is a name entry and a quest log.
- **Save slots.** The area module keeps numbered slots of the loaded area, the player's place, area flags, the components prefabs mark to save, and the owner's data; `area/save-slot`, `load-slot`, `clear-slot`, `slot-loaded`, `slots`, and `clear-flags` are new messages. The slots example is a menu of two.
- **A mixer, placed sounds, and sliders.** Audio gains master, music, sfx, and voice buses whose volumes persist, sounds placed in the world, and music that ducks under voices; `audio/play-on`, `play-at`, `set-listener`, `set-bus`, `bus`, and `duck` are new messages, areas set how far sounds carry, and game screens gain a `slider`. The settings example is a screen of three.
- **Cameras.** The camera can be confined to a rectangle or a region of an area and look ahead of a moving target, and further viewports draw a split screen or a minimap; `gfx/set-view` and the `SetCameraBounds`, `SetCameraLookAhead`, and `SetCameraView` entity ops are new, and areas configure them as data.
- **Two-way actions and local players.** An input action may be a normalised vector from keys, buttons, or a stick, or need a hold, tap, or double tap, and each local player has a map fed by its own device; `actions/axis` and `actions/player` are new messages, and a `controls` component gives an entity to a player.
- **A character controller.** The built-in `character` behaviour moves a kinematic entity through solid colliders with gravity, steps, and slopes, and `run`, `jump` (buffered, with coyote time and variable height), and `dash` drive it from input actions; areas gain `gravity`, a `player` prefab, triangle colliders, and `Areas::start`, and `gameplay/gravity` is a new message. The platformer example is made of an area and a key table.
- **Tweens and timers.** The built-in `tween` and `timer` behaviours animate tint, alpha, scale, offset, position, camera zoom, and an owner's values, and announce named timers; game-core gains the `scale` and `offset` components and the `SetPosition` and `SetCameraZoom` entity ops.
- **State machines as data.** The built-in `state_machine` behaviour runs an entity's states, actions, movement, strikes, and transitions from its component, and `sense` announces its target coming near.
- **The game engine is extended by registration.** Components are named JSON on game-core entities, optionally typed natively; behaviours and effects register under a name, natively with `GameEngine::behaviour` and `GameEngine::effect` or from Lua with `bones.behaviour` and `bones.effect`; `game/event` carries a game's own events; the runner publishes ordered frame phases; and `game-core` answers physics queries (ADR-061). The built-in actor behaviours are written on the same contract and may be replaced.
- **One Rust version.** `rust-toolchain.toml` pins Rust 1.100.1 for local builds and CI; CI reads the version from it, and its actions are pinned to commits.

- **Game screens.** The opt-in `game-ui` feature adds `bones_kernel::game_ui::GameUi`, a module that shows menus, HUDs, and dialogs described as JSON documents: flexbox layout, bindings, a screen stack with input routing, keyboard, mouse, and gamepad focus, shared themes, and drawing above the gfx scene (ADR-056).
- **One game engine.** `bones-module-game-engine` holds game-core, game-ui, gameplay, and area as subcrates, and `Kernel::game_engine(GameEngine::new()...)` registers the parts an application picks in dependency order (ADR-059). The kernel's `game_core`, `game_ui`, `gameplay`, and `area` paths are unchanged.
- **Gameplay behaviours.** The opt-in `gameplay` feature adds `bones_kernel::gameplay::Gameplay`, a module that gives game-core entities health, rewards, chasing, and a wind-up melee attack from a JSON configuration, resolves the player's swings, and publishes damage, state changes, and defeats (ADR-057).
- **Areas as data.** The opt-in `area` feature adds `bones_kernel::area::Areas`, which loads an area folder — a Tiled map, sprites, prefabs, and placed entities in `area.json` — through game-core and gameplay, and `area-scripts` runs an area's optional `init.lua` on the Lua host (ADR-058). `bones_kernel::area::sheet` reads sprite sheets and asset-pack manifests.
- **`gameplay/*` and `area/*` topics.** Typed messages for actors, swings, hits, damage, states, and defeats, and for loading areas and the versioned area API: spawn, despawn, rewards, transitions, interactions, and defeats. `bones_messages::area::API_VERSION` is the area API's major version.
- **Input actions.** The opt-in `game-input` feature adds `bones_kernel::input_actions::InputActions`, a game engine part that binds keys, gamepad buttons, and stick directions to named actions from a JSON table, publishes `actions/pressed` and `actions/released`, and rebinds an action to the next input on `actions/capture` (ADR-060).
- **Effects.** The opt-in `game-effects` feature adds `bones_kernel::effects::Effects`, a game engine part that draws screen fades and world-space particle bursts; game-core's new `ShakeCamera` op shakes the camera (ADR-060).
- **Smarter actors.** Gameplay actors go for the nearest of several targets (`gameplay/target` adds, `gameplay/untarget` removes), walk around the boxes `gameplay/obstacles` sets with grid A*, and gain `ranged` shots the module moves and resolves, `patrol`, and `flee` (ADR-060).
- **World state in areas.** `area.json` gains `sounds`, `music`, and `triggers` (regions, doors), and prefabs gain state `sounds`, `pickup`, `drops`, and `spawner`. The area part sends gameplay its fixed bodies as obstacles, shows projectiles, keeps per-area flags saved through the persistence module, reloads an area on change with `Areas::watch`, and checks every area with `Areas::check` (ADR-060).
- **Images on game screens.** `game-ui/image` gives an owner's screens a PNG by name, drawn by `image` nodes (ADR-060).
- **Sprites from one sheet.** game-core's `SetSpriteSource` op plays an animation from a point in a shared sheet with a pivot, so the area part loads a sprite sheet once instead of cutting a strip per animation. Sprite corners round to whole pixels, and sampling stays inside each frame, so neighbouring frames and tiles no longer bleed in.
- **New wire messages.** `actions/bind`, `capture`, `bound`, `pressed`, `released`; `effects/fade`, `particles`; `gameplay/untarget`, `obstacles`, `projectile`, `projectile-end`; `area/entered`, `exited`, `picked`, `set-flag`, `flags`; `game-ui/image`; and the entity ops `SetSpriteSource` and `ShakeCamera`. All are additive.
- **`game-ui/*` topics.** `game-ui/show`, `hide`, `set`, `action`, and `frame` carry game screens between their owners and the `game-ui` module: a screen document as JSON, bound values as a tagged union, the actions buttons send, and a text dump of what is on screen.

### Changed

- **Documentation by audience.** [docs/](docs/index.md) is split into a [user guide](docs/user-guide/index.md), for people building on bones, with one page per module, tool, and extension host that teaches it with an example, recipes, and its full reference, and a [developer guide](docs/developer-guide/index.md) for people changing bones. Crate READMEs keep what working on the crate needs, and an image sits beside the page that shows it.
- **The `bones-user` plugin carries the user guide by topic.** Its one `docs.md` reference is replaced by `start`, `app`, `game-engine`, `extensions`, `testing`, and `wire-format` references that `cargo xtask plugin-docs` generates from the guide, and the skill routes a task to the one it needs. The `bones-dev` skill makes updating the user guide page part of finishing any change a user can see, and `AGENTS.md` names which skill serves which audience.

- **Breaking:** **game crates moved.** `bones-module-game-core` is now `bones-game-engine-core`, under `crates/bones-kernel/bones-module-game-engine/core`. Code that uses `bones_kernel::game_core` needs no change; code that depends on the crate by name renames it.

- **Breaking:** **`draw-target` is shared.** `DrawTarget` gains `share`, which returns a handle onto the same surface with its own texture namespace. Consumers borrow the service and keep a share instead of consuming it, so `ui` and other modules can draw above the gfx scene together. Implementors of `DrawTarget` add `share`.

## engine 6.0.0 / ABI 3.0.0

Applications own their executable and launcher (ADR-055), install, registration, and updates become one module (ADR-054), and the kernel gains tray, window management, consent, and Lua guests. A major release on both lines; `bones:extension` stays at 1.0.0.

### Added

- **Application-owned executables.** `bones-execs` generates editable app and launcher source from one product identity. `bones-build::NativeBuild` builds both and returns Cargo's artifact paths; new `bones-develop` projects include both binaries and local install and rollback commands. The default starter is native, with no WASM runtime (ADR-055).

- **One installation module.** The `install` feature composes placement, desktop registration, autostart, release checks, rollback, and trusted uninstall as `bones_kernel::install` and `.install(config)` (ADR-054). `install-download` adds built-in HTTPS downloads.

- **A colour picker.** The `color-picker` kind shows a swatch that opens a picker, with optional opacity, and reports a change as `ui/changed` with `#rrggbb` text.
- **Refused text and units.** A `TextEdit` with `.error(...)` draws a red outline and the reason below it, and a `Slider` shows its `suffix` after the value.
- **Settings rows.** A `Labelled` layout puts its first child, a caption, on the left and its controls on the right edge.
- **Tabs.** A `Tabs` layout shows one page at a time behind a row of tabs named by each page's first `strong` or `label`, keeps the chosen page, and reports a change as `ui/selected`.
- **Window management.** The `window-manager` feature adds `bones_kernel::window_manager`, a module that reports the desktop's windows and monitors and moves, focuses, minimizes, and restores windows, registers global hotkeys, and draws overlays and popup menus for guests, with backends for Windows, X11 sessions on Linux, KDE Plasma 6 on Wayland, and COSMIC, which reports windows and focuses, minimizes, and restores them but places them itself (ADR-053).
- **The window's app id.** `Kernel::app_id` sets the Wayland app id and X11 window class, which GNOME, KDE Plasma, and COSMIC match with the application's desktop entry to show its icon; `Kernel::install` sets it from the registration's id.
- **Start with the session.** `install::set_autostart` starts an application at login with the arguments it chooses, such as one that keeps it in the tray, and `install::is_autostart` reports it: the per-user `Run` key on Windows, an XDG autostart entry on Linux.
- **A tray icon.** The `tray` feature adds `bones_kernel::tray::Tray`, a module on SDL's tray API for Windows, macOS, and Linux desktops with a StatusNotifierItem tray. Its menu is set over `tray/menu` and picks arrive on `tray/selected`; it can keep the application running with the window closed or started hidden, and without a tray on the desktop it does nothing (ADR-052).
- **`window-control` shows a hidden window.** `WindowControl::raise` shows the window before restoring and raising it.
- **Lua guests.** The `lua` feature adds `bones_kernel::lua`: guests as folders of Luau source, edited in any text editor and reloaded in place, with the WASM host's contract — lifecycle, watchdog, quarantine, hot reload, and deny-lists (ADR-051). `bones.messages.encode` and `bones.messages.decode` turn a core topic's payload into a table of its named fields and back with the shared `bones-messages` codec, checked against the conformance vectors.
- **Consent for guests.** The `consent` feature adds `bones_kernel::consent`: a guest's manifest requests capabilities the composition root declares, the user approves them in a prompt the library builds, and the answer becomes the guest's deny-list (ADR-050). A manifest also declares settings, with an optional unit for numbers, merged with the user's stored values.

### Changed

- **Update manifests need a checksum.** The install module refuses a release manifest without `sha256` instead of installing an unverified download.
- **The window brings its renderer.** With the `presentation` feature, `.window(...)` adds the renderer, so `.renderer()` is no longer needed and is deprecated. `.without_renderer()` opens a window without one, for web panels alone or an embedder's own `draw-target` module.
- **App-first development.** `bones-develop new`, `dev`, and `build` use the product's app; `build` assembles an app, launcher, and extension in `dist/`. `cargo xtask dist` bundles developer tools and contracts without a stock application binary. Existing stock-engine projects use the manual migration guide.
- **No stock executable in the workspace.** The former `bones` binary crate is `examples/embedding/extension-host`, an example application the extension examples run on, never released. `bones-launcher` is merged into `bones-execs`: a launcher calls `bones_execs::launcher::run` and depends on `bones-execs`, and the stock `bones-launcher` binary with its `UPGRADER_LAUNCHER_ICON` setting is gone. `bones-develop` moved to `apps/bones-develop`, as the one binary bones ships; `cargo install --git … bones-develop` is unchanged.

- **Installation composition.** `bones-module-desktop` and `bones-module-upgrade` are replaced by `bones-module-install`; `desktop` and `upgrade` kernel features and builder methods are replaced by `install`. Applications migrate to `InstallConfig` and `InstallModule`.

- **The folder action is optional.** `install::Integration::open_label` is an `Option<&str>`: `None` registers no "Open in" folder action, removes one an earlier registration wrote, and on Linux leaves the app out of the folder "Open With" list. Existing callers wrap their label in `Some`.
- **The `draw-target` contract is premultiplied.** `UiVertex` colours and `set_ui_texture` and `update_ui_texture_region` pixels are premultiplied-alpha RGBA, egui's own form, and the renderer blends them with SDL's premultiplied mode. A custom `DrawTarget` blends them that way too.

### Fixed

- **Rounded corners.** Buttons, check boxes, and every other rounded ui shape no longer show grey arcs at their corners: edges faded toward transparent black instead of toward the shape's colour.

### Changed (ABI)

- **Rust guest package.** `bones-messages` now offers `guest` with the WIT bindings, typed bus calls, and inbound decoding. Rust extensions replace `bones-wasm-sdk` with `bones-messages` and enable `guest`; the wire contract does not change. The former shared `game_ui` helper lives in the game demo.
- **Breaking:** `desktop/*` and `upgrader/*` become one `install/request` and `install/result` contract. Check, stage, install, last-applied, register, unregister, and registration-status share one correlated request.

- **Breaking:** `text-edit` props end with `error`, the reason the text is refused: the field draws a red outline and shows it below. Empty keeps the field as before; rebuild extensions against the new SDK.
- **Breaking:** `slider` props end with `suffix`, drawn after the value, such as a unit. Empty keeps the slider as before.

### Added (ABI)

- **`color-picker`.** A new widget kind. Additive.
- **`Layout::Tabs` and `Layout::Labelled`.** New layout tags, 18 and 19. Additive.
- **`window-manager/*`.** The desktop's windows, monitors, global hotkeys, overlays, and popup menus: what happens to windows and monitors, hotkey presses, badge clicks, and menu choices, and requests to move, focus, minimize, restore, register hotkeys, and draw overlays and menus; `window-manager/snapshot` is the reply a direct send to the `window-manager` endpoint gets (ADR-053). Additive.
- **`tray/*`.** `tray/menu` sets the tray icon's tooltip and entries, and `tray/selected` names the entry the user picked (ADR-052). Additive: no existing message changes.

## engine 5.1.0

Animated, steadier standard widgets, and agents that verify visual work by looking at it; the ABI stays at 2.0.0.

### Added

- **Animated highlights.** Buttons, icon buttons, selects, and selectables fade their hover highlight, and a selection fades between entries.
- **Sliding side panels.** A side panel is as wide as its entries on one line and slides to a new width, such as when a navigation collapses to icons.
- **An idle progress bar.** A `Progress` with a NaN fraction draws nothing but keeps its room; the bar is one height in every state, so what is below it never moves.

### Fixed

- **Drag and drop.** Only the primary button drags, and only once the pointer moves, so a right-click opens a context menu and a button inside a draggable gets its click.
- **Flicker.** A `Fade` plays when its node appears or comes back, no longer whenever anything inside it changes.
- **Tiles.** Their actions no longer reflow a gallery on hover; those that do not fit are left out, and the badge shows at all times in the accent colour.
- **Drop targets** paint nothing until a drag hovers them.
- **Icon-only buttons** stay square in a stretched layout.
- **Tooltips** show over a clickable widget and keep their text on one line.

### Changed

- **Agents verify visual work by looking at it.** The agent instructions make visual verification a rule: a visual change is checked by driving each state it touches and looking at a capture of the running engine, and every visual feature must offer a way to capture it and drive it into each state during development.

## engine 5.0.1

A fix release; the ABI stays at 2.0.0.

### Fixed

- **Linux launcher no longer loses the app inside a systemd service.** On Unix `bones-launcher` waits for the application to exit instead of returning at once, so a desktop that starts it as a service (COSMIC) does not kill the app when the service ends. Windows still returns at once.

## engine 5.0.0 / ABI 2.0.0

Applications build their interfaces from widgets bones ships, drawn from one widget tree for native modules and extensions (ADR-048), in the desktop's look (ADR-049). A major release on both lines: `ui/spec` changed encoding, and `UiView::view` takes a `Frame`; `bones:extension` stays at 1.0.0.

### Added

- **Bones ships the widgets desktop applications need** (ADR-048): text, buttons, inputs, selection, images, icons, cards, progress, toasts, media tiles, a full-window image stage, drag and drop, context menus, tooltips, fades, and the window's own title bar. A native module shows them through the new `ui` service (`bones_kernel::ui::ViewModule` runs a view described from state); `Kernel::ui_kind` adds a widget kind of the product's own.
- **The ui module follows the desktop's look** (ADR-049): system font, light or dark mode, accent colour, and each desktop's spacing on Windows, KDE, GNOME, and COSMIC, followed while running. `Kernel::ui_native_look(false)` keeps egui's look.
- Lucide icons are bundled; `cargo xtask lucide` brings in a newer release.
- The ui draws at the display's scale, forwards the mouse wheel, opens links, and uses the clipboard.

### Changed

- `UiView::view` takes a `Frame`, through which a view shows extra trees such as dialogs, uploads images, and sets zoom and theme.

### Changed (ABI)

- **`ui/spec` is a widget tree** (ADR-048): a root, `Window` or `Screen`, over layout containers and widgets named by kind with their own properties. The flat label, text-edit, and button list is gone; extensions publishing `ui/spec` need rebuilding against the new `bones-messages`.

### Added (ABI)

- Layouts for wrapping and right-aligned rows, submenus, justified galleries that draw only what is on screen, and a `Modal` root; hints, focus, and disabled states on inputs.
- `ui/selected`, `ui/toggled`, `ui/value`, `ui/submitted`, `ui/dropped`, `ui/key`, `ui/appeared`, and `ui/reached-end` events; `ui/image` and `ui/image-free` to upload images once; the standard widget kinds in `ui::kinds` and every Lucide icon in `ui::icons`.

## engine 4.0.0 / ABI 1.4.0

Releases are source, and `bones-develop` is how bones is installed and used (ADR-046, ADR-047). A major version because `bones-cli` is renamed `bones-develop` with no alias and releases no longer carry binary archives; `bones:extension` stays at 1.0.0.

### Added (ABI)

- Caller-aware OS completions on `os/reply` carry the host-stamped requester and request ID. Existing `os/request` and `os/result` bytes and the WIT interface version are unchanged.

### Fixed

- An extension that misses its load deadline is reported as exactly that, with the fix: raise `extension_load_timeout_ms` in `bones.toml` or `Kernel::extension_load_timeout`. It used to read as a trap in whatever host call `init` was making, such as `subscribe`.
- File-triggered reload calls the old extension's shutdown hook exactly once, through the same replacement path as commanded reload. Replacement init precedes old shutdown; state needed during init must be persisted during normal operation.
- OS work is bounded to 16 active requests without a waiting queue. Busy, worker-creation and backend-panic errors name the caller and remedy. Shutdown suppresses late replies without waiting for blocked native operations.

### Added

### Changed

- **`bones-develop` installs the engine** (ADR-047). `cargo install --git https://github.com/an-dr/bones bones-develop` is the one install step: `engine install/list/remove` builds engines from a tag into `~/.bones`; `dev`, `screenshot`, and MCP's `launch` run the engine the project pins, building it on first use; `new --tag` writes a project from that tag's templates and agent files, and `--submodule` vendors bones in it instead; `upgrade <tag>` moves a project, and its agent files, to another tag; `add` makes an existing program an embedder; `self-update` reinstalls the tool. CI checks the engine builds through `engine install` on every platform.
- **A bones-develop manual and a standard release footer.** [docs/user-guide/tools/bones-develop.md](docs/user-guide/bones-develop/index.md) is the user manual; every GitHub Release ends with this release's install command and a link to the manual at its tag. The crate README is now for working on the tool.
- **`bones-cli` is now `bones-develop`.** The crate, the binary, and the `command` in a new project's `.mcp.json` are renamed; there is no `bones-cli` alias. Edit `bones-cli` to `bones-develop` in an existing project's `.mcp.json`.
- **Releases publish source, not binary archives** (ADR-046). A GitHub Release carries the tag's changelog section and GitHub's source archives. Build the engine and `bones-cli` at a tag with `cargo xtask dist`; CI still builds every platform and variant on every push and uploads nothing.
- **`Kernel::devtools_redacting(predicate)`** keeps matching envelopes' payloads out of the channel `devtools_from_env` opens, and **`bones_kernel::devtools::LogHistory`** is re-exported, so an application that redacts secrets no longer builds the channel by hand or depends on `bones-module-devtools` directly.
- **`bones_test::Stub`** answers the direct sends an extension makes in `init` with a fixed reply and records them, so a test no longer writes a native module for each endpoint it does not compose.
- **`Kernel::required_extension(name)`** loads that extension at startup and fails `build` when it is not in the catalog or does not load, so an app whose window the extension drives reports the error instead of opening blank.

## engine 3.1.0 / ABI 1.3.0

bones becomes an engine an AI agent can build a product on by itself (ADR-044). Everything is additive: `bones:extension` stays at 1.0.0, no existing message changes its bytes, and every existing extension and embedder builds and loads unmodified.

### Added: the contract as data (ABI)

- **`wit/wire-format.json`** is the wire format specification, as data: every core topic and endpoint, with tagged unions, counted lists, and enumerated values spelled out (ADR-041). `wire-format.md` and `wire-format.schema.json` are generated from it by `cargo xtask wire-format`, which fails when a field name disagrees with the conformance vectors.
- **`os/request` and `os/result`** are specified with vectors; `persistence/save` and the `files` endpoint get field lists.
- **`renderer/capture` and `renderer/captured`**: ask the renderer for the next frame as a PNG, either the canvas or the whole window with its web panels (Windows, X11, and Xwayland).
- **`bones_messages::catalogue`**: every core topic, payload validation by topic, and the closest core topic to a misspelt one.
- **Typed SDK calls**: `bones_wasm_sdk::bus` (`publish`, `subscribe`, `load_state`, `save_state`, `read_file`, `web`) and `Inbound`, which decodes any receivable core topic in `on_message`. Every example uses them.
- **Every public item of `bones-messages` and `bones-wasm-sdk` is documented**, and `missing_docs` keeps it so.

### Added: an observable, testable engine (engine)

- **The shipped engine opens the devtools channel** when `BONES_DEVTOOLS_PORT` is set. New routes: `/publish`, `/messages?format=json`, `/extensions` with runtime load, unload, and reload, `/logs`, `/pause`, `/resume`, `/step`, `/frame` (the last frame as text), `/screenshot`, `/send` (a direct send), and `/exit`.
- **The `frame-control` service** pauses the simulation and steps it at the fixed tick period; `BuiltKernel::frame_control` is the same control.
- **`bones-test`**, a new crate: run a built extension headless, send it input, step frames, and read what it published, including its frame as text. Each `App` saves into its own directory. Its `render` feature adds `App::rendered` and `App::screenshot`: the real renderer in an offscreen window, and the frame as a PNG with readable pixels.
- **`Kernel::offscreen`** opens the window in memory through SDL's offscreen video driver, so a renderer runs, and captures frames, on a machine with no display. `Kernel::offscreen_from_env` does so when a variable is set; the shipped engine reads `BONES_OFFSCREEN`.
- **Diagnostics that name the fix.** The extension host reports, once per extension and topic:
  - a malformed core payload;
  - a publish nobody hears, or a subscription to a near-miss of a core topic, with the topic meant;
  - a refused permission.
  Quarantine messages name the exceeded budget and the `bones.toml` key, and trap messages name the extension and the call.
- **Per-extension permissions** (ADR-042): `Kernel::extension_permissions`, and a `[deny]` table in `bones.toml`.
- **`bones.toml`** gains `extension_load_timeout_ms` and `extension_call_timeout_ms`. `BONES_LOG_FORMAT=json` writes JSON lines, and `BONES_LOG_LEVEL` sets the quietest level written. The default is now `info`, so the per-tick debug line no longer reaches the console.
- **`Logger::tee`, `LevelFilter`, and `JsonSink`** in `bones_kernel::logging`.

### Added: tools and context for agents

- **`bones-cli`**, a new binary in every release archive (ADR-043):
  - `new` writes a project (`game`, `egui`, `web`, or `embed`) that builds and passes its checks;
  - `doctor` checks the toolchain and the ABI pin;
  - `build` builds the extension;
  - `dev` rebuilds it and hot-reloads the engine on every save;
  - `screenshot` runs the project offscreen, presses keys, steps frames, and saves the frame as a PNG; `--window` captures the visible window whole, web panels included;
  - `mcp` is an MCP server over the devtools channel, which encodes and decodes every core topic as JSON fields; its `launch` can run offscreen.
- **Agent plugins** (`agent-plugins/`, [Agent Plugins](https://agent-plugins.org/) 1.0.0): `bones-user` holds the product rules, the `bones` skill with the product documentation in one file, and the `bones-cli` MCP server. `bones-dev` holds a skill for working on the engine. Every archive carries `bones-user`, and `bones-cli new` generates a project's `AGENTS.md` and `.mcp.json` from it. The plugins are the one home of AI-specific material, so there is no separate `llms.txt`.
- **A TypeScript guest example** (`examples/extensions/ts-demo`), whose codec is generated by `cargo xtask ts-codec` and checked against the vectors in CI.
- **The agent benchmark** (`tests/agent/`), run with `cargo xtask bench`. The baseline run passed all four tasks.

## engine 3.0.1

### Fixed

- **A bare program name on Windows finds its `PATHEXT` match first.** `bones_kernel_launch::resolve("code")` returned VS Code's extensionless shell script `bin\code` instead of `code.cmd`, and starting it failed with "not a valid Win32 application". A name without an extension now tries each `PATHEXT` extension before the name as given, the way `cmd` does.

## engine 3.0.0

Extensions become optional. The extension host leaves the kernel infrastructure for its own opt-in module, so an application with no extensions links no WASM runtime (ADR-040). The bus stays in the kernel and stays universal: an extension still reaches every module, and every module reaches it.

The ABI line does not move: it stays at 1.2.0, `bones:extension` stays at 1.0.0, and nothing in `wit/` changed, so every existing extension loads unmodified. The shipped `bones` executable hosts extensions exactly as before.

### Breaking: extensions need the `wasm` feature

- **Enable `wasm` to keep extensions.** `bones-kernel = { ..., features = ["wasm"] }`. Without it, `extensions_dir`, `catalog_extension`, `startup_extension`, `extension_controller`, `extension_budget`, and the extension timeouts do not exist, and no extension loads.
- **`BuiltKernel.supervisor` is gone.** Use `BuiltKernel.registry` for direct calls (`registry.call(...)`, `registry.contains(...)`), and `BuiltKernel::step(dt)` instead of `runner.step(dt)` plus `supervisor.check()`, so the extension host's reloads and quarantine still run.
- **`bones_kernel::Supervisor` is gone.** The host is `bones_kernel::wasm::Wasm`, which the builder's extension methods register for you.
- **`BuiltKernel.exit_requested` is an `ExitRequest`.** Read it with `is_requested()`; any module can set it through the `exit-request` service.
- **`bones_kernel::Error` is `anyhow::Error`.** It was wasmtime's re-export of the same type, so code that only uses `bones_kernel::Result` is unaffected.

### Added

- **Module hooks `before_tick`, `after_tick`, and `begin_shutdown`.** The kernel names no module any more; the extension host uses these, and any module may.
- **The `exit-request` and `display-info` services** (`bones_kernel::exit`, `bones_kernel::display`).
- **`cargo xtask test` checks that `bones-kernel` builds and tests without `wasm`,** with no wasmtime in its dependency tree.

## engine 2.1.0

A new way to build the repository; the engine's API and the extension ABI are unchanged, and `bones:extension` stays at 1.0.0.

- **The build is `cargo xtask`.** `test.ps1`, `dist.ps1`, `scripts/native-build-env.ps1`, and every example's `build.ps1` are replaced by `cargo xtask test`, `cargo xtask dist`, and `cargo xtask example <name>`. PowerShell is no longer a prerequisite; the Rust toolchain that builds the engine runs its automation.
- **Prerequisites are checked, never installed.** Every command stops at the first missing tool with where to get it, and `cargo xtask doctor` reports them all at once.
- **`dashboard-demo` packages `metrics_demo.wasm`.** Its old script still built a `metrics` crate that no longer existed.

## engine 2.0.0 / ABI 1.2.0

What a desktop application built on bones needs around the engine, and should not write again: one window per user, a place in the application list, self-update on a page's request, starting programs and terminals, watching folders, and a channel a test can drive the real application through. Each is a leaf library an application's own code calls, plus a bus module only where a page or guest needs one.

`bones:extension` stays at 1.0.0. Nothing in `wit/` changed; the ABI line moves because `bones-messages` gained three modules.

### Breaking: separate launching from upgrading

`bones-upgrader` is removed. `bones-versioning` owns pure version semantics, `bones-launcher` selects and starts an installed version, and `bones-module-upgrade` owns downloading and installation (ADR-039). Enable the kernel's `upgrade` feature, use `bones_kernel::upgrade`, and compose `.upgrade(UpgradeConfig::new(identity, source, version))`. Trusted startup operations are methods of `UpgradeModule`; the internal update helpers are not a standalone library API. The `upgrader/*` wire contract is unchanged.

The launcher forwards application flags and never deletes versions. `--previous` selects a previous build for recovery; the application's upgrade module performs rollback. Hosts supply installation identity explicitly rather than reading it from a shared updater crate.

Versioning delegates strict SemVer parsing, precedence, and Cargo-style requirements to `semver`. Versions require all three core numbers. Collision folders now use `version~instance`; legacy `version-hash` folders are interpreted as prereleases. Build metadata alone does not trigger an update.

### Breaking: the kernel and the kernel infrastructure

"Engine" named both the product and its library, so the library and its core are renamed (ADR-038). Package boundaries are unchanged; only names move.

| Was                                                         | Is                                                          |
| ----------------------------------------------------------- | ----------------------------------------------------------- |
| `bones-engine` crate, `bones_engine::Engine`, `BuiltEngine` | `bones-kernel` crate, `bones_kernel::Kernel`, `BuiltKernel` |
| `bones-kernel` (the always-present core)                    | `bones-kernel-infra`                                        |
| `crates/bones-engine/`                                      | `crates/bones-kernel/`                                      |

To adopt: depend on `bones-kernel` instead of `bones-engine`, replace `bones_engine::` with `bones_kernel::` and `Engine`/`BuiltEngine` with `Kernel`/`BuiltKernel`. Feature names and builder methods are unchanged. Nothing changes for extensions: the ABI line is not affected by the rename, and bus sender names stay as they were.

**The release archive ships no extension.** The former reference extension, `bones-extension-hello`, is now the example `examples/extensions/hello-demo`, where it remains the first-extension tutorial and the extension-host test fixture. `dist.ps1` ships the engine, the ABI, and an empty `extensions/` folder.

### Engine

Every new module is off by default: each is something an application chooses to be.

- **Single instance** (ADR-035). `bones-module-single-instance` holds both halves: `claim`, which claims the application's per-user `app_uid` in `main`, or hands the launch's arguments and working directory to the process that holds it — a named pipe on Windows, a Unix domain socket elsewhere. A crashed instance is taken over; one that does not answer within the timeout is given up on. Its module publishes each later launch as `instance/launched` and raises the window. To adopt: enable the `instance` feature, claim in `main`, and pass the `Primary` to `.single_instance(primary)`:

  ```rust
  let handoff = Handoff { args: std::env::args().skip(1).collect(), cwd: std::env::current_dir()? };
  match bones_kernel::instance::claim("myapp", handoff, Duration::from_secs(2))? {
      Claim::HandedOff => return Ok(()),
      Claim::Primary(primary) => Kernel::new().window("myapp", 800, 600).web().single_instance(primary).run()?,
  }
  ```

- **The `window-control` service.** The platform provides `WindowControl::raise()` beside `window-surface`, so a module can bring the window forward without owning it. Re-exported as `bones_kernel::window_control`.
- **Desktop registration** (ADR-036). `bones-module-desktop` is Commits' `desktop-integration`, moved: the same files, registry keys, and labels, so an existing registration still reads as registered. `Integration` gains `categories`, the freedesktop menu categories that were hard-coded. Its plain functions serve an installer and its module answers `desktop/*` for one `Integration` the composition fixes. To adopt: enable `desktop` and call `bones_kernel::desktop::register` from `--install`, after `bones-upgrader` placed the files; for a page's "Register with system", enable `desktop` and add `.desktop(integration)`.
- **The update flow and release convention** (ADR-037). `bones_upgrader::updater` holds `check`, `stage`, `install`, and `mark_executables` as plain functions; `ReleaseSource` names the latest GitHub release's `<app>-<platform>.json`, or an override URL. `bones-module-upgrader` answers `upgrader/*` off the frame thread with its own HTTPS download (256 MB, per-read timeouts), and reports the version that ran before this one. The source is fixed at composition; a guest chooses the action, never the URL. To adopt: enable `upgrader` and add `.upgrader(UpgraderConfig::new(ReleaseSource::with_override(github, &settings.override), VERSION))`.
- **Companion installs.** `bones_upgrader::install_companion` installs another bones application from its own release archive, unless it is already there (`Policy::IfAbsent`) or unless it is older (`Policy::IfNewer`). `install_fresh` now also finds a launcher under its payload name, which is how an unpacked release archive carries it.
- **Launching programs.** `bones-kernel-launch` resolves a program on `PATH` (and `PATHEXT` on Windows), starts it detached in a folder, and opens terminals from a table of known ones. No bus. To adopt: enable the kernel's `launch` feature and call `bones_kernel::launch::{resolve, launch, open_terminal}` from native code.
- **Watching folders.** `bones-kernel-watch` reports one debounced `Change` per watch per burst, drops access events on every platform, and runs on its own threads. No bus. To adopt: enable the kernel's `watch` feature and use `bones_kernel::watch::Watcher`.
- **Devtools channel.** `bones-module-devtools` is Commits' loopback HTTP channel, moved: post a page message, read the recorded bus. Inert unless the variable the composition names holds a port; `redacting(predicate)` keeps secrets out of the recording. To adopt: enable `control` and add `.devtools_from_env("MYAPP_DEVTOOLS_PORT")`.
- **X11 without touching the environment.** With `.web()` on Linux, the engine selects SDL's X11 video driver through an SDL hint, as GTK's backend already was through GDK, so an application no longer exports `SDL_VIDEO_DRIVER` or `GDK_BACKEND` for itself and children inherit the user's own values. Not yet measured on a Wayland session.
- **Examples.** [single-instance-app](examples/embedding/single-instance-app/README.md) is new. [self-updating-app](examples/embedding/self-updating-app/README.md) now updates through the `upgrader` module and has an `--install` that registers with the desktop.

Not in this release: serving an `Html` panel while the frame thread is busy. Measured on Windows, no way of serving the page loads before the thread resumes; [roadmap.md](docs/developer-guide/roadmap.md) has the evidence and the two ways forward.

### ABI

- `bones-messages::instance`: `Launched` on `instance/launched`.
- `bones-messages::desktop`: `Request` and `Result` on `desktop/*`.
- `bones-messages::upgrader`: `Request` and `Result` on `upgrader/*`.

All three are specified in [wit/wire-format.md](crates/bones-engine-messages/wit/docs/wire-format.md) and carry conformance vectors.

## engine 1.1.1

`bones:extension` and `bones-messages` are unchanged, so there is no ABI entry.

### Engine

- `bones-module-web`: fixed linux webview crashes and black windows -- initialize GTK on the SDL runner thread before wry creates child views, select X11 through GDK APIs without changing the process environment, reject incompatible GTK threads and displays before wry can panic, and drain bounded GLib work each frame so pages render and exchange IPC.

## engine 1.1.0 / ABI 1.1.0

Two capabilities every desktop application needs and none of them should write again: self-update, and the OS surface a sandboxed extension cannot reach.

`bones:extension` stays at 1.0.0. Nothing in `wit/` changed, so every extension in the field still instantiates -- the ABI line moves because `bones-messages` gained a module, not because the guest contract did.

### Engine

- `bones-upgrader`: self-update for an application shipping outside a store -- manifest fetch, version comparison, version folders, a permanent launcher, staged installs and rollback. The four host-specific names arrive at compile time through `option_env!`, so the crate spells no application into itself. Its one host requirement is `Fetch::fetch_url`; everything else is filesystem and version arithmetic. It is called `upgrader` because Windows auto-elevates executables whose filename contains `update`, `install`, `setup` or `patch` (ADR-033).
- `bones-module-os`, behind the engine's `os` feature and `.os()` on the builder: clipboard, browser, native file dialogs and HTTPS fetch, performed on a guest's behalf. Off by default, because it pulls in a TLS stack and native dialogs a headless build has no use for. `OsBackend` is the seam, so a host can substitute one that opens no dialogs.
- [examples/embedding/self-updating-app](examples/embedding/self-updating-app/README.md): an application that replaces itself, and the launcher that starts whichever version is current. It builds two versions so the update is real rather than a check reporting "up to date", and covers rollback.

### ABI

- `bones-messages::os`: `Request` and `Result` on `os/*`, the typed vocabulary for the module above.
- `Writer::try_str` and `Writer::try_blob`: `str` and `blob` state their length limits as preconditions and panic, which suits the engine-controlled values the other messages carry. A host encoding a filesystem path or clipboard text did not choose the length, and needs it reported rather than asserted. They encode identical bytes.

## engine 1.0.0 / ABI 1.0.0

First tagged release. Both lines start at 1.0.0 (ADR-029) because the interfaces are settled, not because they arrived together; they are expected to diverge from here.

### The two public surfaces

- `bones-engine` is the one crate an embedder depends on, and the dependency graph enforces it: `bones`, the shipped executable, depends on nothing else, so it has no access an embedder lacks (ADR-030).
- Every type the facade's own signatures mention is reachable through it — the raw platform event, the error and result, the platform value, the window and draw-target services — so an embedder never adds `sdl3`, `wasmtime`, or `bones-kernel` to a manifest to satisfy a signature.
- Every public item on `bones-engine` is documented, and `missing_docs` is enabled so a new one cannot arrive without it.
- `BuiltEngine`'s fields are public and stable. A custom driver needs them all at once and takes them by destructuring.

### The extension ABI

- [wit/extension.wit](crates/bones-engine-messages/wit/extension.wit) defines the calls; [wit/wire-format.md](crates/bones-engine-messages/wit/docs/wire-format.md) defines the bytes those calls carry on core-owned topics, with machine-readable [conformance vectors](crates/bones-engine-messages/wit/vectors/README.md) generated from the engine's own encoder. An extension author outside Rust no longer has to read Rust source to build a payload.
- A distribution ships the whole `wit/` directory beside the binary that implements it.
- Version enforcement is not advisory: wasmtime refuses to instantiate a component whose imported interface version differs from the host's.

### Behaviour

- **Input is offered topmost-first.** Modules are offered raw platform events in reverse registration order, so the module drawn above another is asked first, as ADR-008 requires (ADR-031). Previously the earliest-registered module — the renderer, drawn underneath everything — got the first look, so an interactive overlay could not claim a click landing on it.
- **An invalid `tick_hz` is an error, not a panic.** Zero, negative, NaN, infinity, and rates too small to have a representable frame period are rejected by `build` and `run` through the `Result` they already return.

### Distribution

- 1.0 is distributed by git tag. Every package carries `publish = false` and states why it cannot produce a self-contained registry archive; crates.io stays open as a later decision rather than an implied promise.
- `dist.ps1` produces a versioned, per-platform archive with a SHA256 beside it, containing the engine, the reference extension, the ABI, a sample `bones.toml`, `LICENSE`, and generated third-party notices.

### Examples

- `examples/` splits into `extensions/` and `embedding/`, so which of the two ways to use bones an example demonstrates is visible before opening it.
- Every example is kebab-case ending in `-demo`. The suffix is load-bearing rather than decorative: an extension's bus endpoint name is the stem of its `.wasm`, and `audio`, `game-core`, and `persistence` are already native module endpoints.
- The thin `embedding-demo` is replaced by `embedding/custom-engine`, which produces an actual executable: the shipped composition plus a native module, a message vocabulary bones does not own, and a WASM extension speaking it from the other side of the sandbox. It is the first example of defining custom messages at all.

### Development

- `test.ps1` is the whole suite: fixtures, formatting, clippy with warnings denied, the default and all-feature test runs, and the documentation build.
- The web-enabled integration tests pass as a suite. They previously aborted when run together, because SDL treats the first thread to initialise it as its main thread and libtest gives every test a fresh one; the SDL-touching tests now share one owning thread.

## Before 1.0

The granular pre-release history — 176 commits from 2026-07-10 to 2026-08-09 — is archived at the tag `compat-main-2026-08-09`. The phase commits on `main` are squashed from it, and no version line existed before this release.
