# bones: the product-facing documentation in one file

Generated from the files named below by `cargo xtask plugin-docs`. Do not edit by hand. Relative links in them point into the bones repository.


# docs/user-guide/tools/bones-develop.md

# bones-develop manual

`bones-develop` creates and runs products built on bones. Each new product owns an editable Rust application executable and a launcher. The default project has no guest runtime; game, egui, and web starters add a WASM extension and headless checks. The application can also compose Lua guests.

## Install

Install Rust, Git, a C compiler, and CMake. On Linux, install the packages listed by `cargo xtask linux-packages` in the bones repository. Then run:

```sh
cargo install --git https://github.com/an-dr/bones bones-develop
bones-develop doctor
```

Install the `wasm32-wasip2` target with `rustup target add wasm32-wasip2` for a WASM starter. A release's notes give the same command with `--tag`. `bones-develop self-update [--tag <tag>]` reinstalls the tool later.

## Create and run a project

```sh
bones-develop new pong
cd pong
bones-develop dev
cargo test
```

`new` pins the newest release unless `--tag <tag>` selects another. `--submodule [path]` keeps bones in the project; `--bones-path <checkout>` uses a local checkout. The default `app` kind is native. The `game`, `egui`, and `web` kinds add a starter WASM extension and checks; `embed` remains an alias for the game starter. All kinds generate an app and launcher.

```text
pong/
├── app/                  editable application and launcher source
├── extension/            optional WASM guest (game, egui, web kinds)
├── checks/               optional native checks of that guest
├── Cargo.toml            workspace containing app and optional guest packages
├── AGENTS.md             product guidance for an AI agent
└── .mcp.json             bones-develop MCP server configuration
```

The app's `main.rs` holds installation identity and commands. `app.rs` composes `bones-kernel` modules and, in guest starters, selects the extension folder. The launcher selects an installed app version and forwards its arguments. The starter has local `--install` and `--rollback` commands; configure a release source before offering remote updates.

`bones-develop dev [--devtools <port>]` runs the app with devtools on port 8642 by default. It rebuilds and restarts the app when its Rust source changes. In a guest starter, it also rebuilds and hot-reloads the guest on its edits. `cargo test` runs the project's tests, including the headless guest checks when present.

`bones-develop build` builds the app and launcher as release binaries, plus the optional guest, then assembles them in `dist/`. Run `dist/<name>-app --install` to install the pair locally. The installed entry point is `<name>`; it starts the newest installed version. `bones-build` provides the shared Cargo artifact discovery used by this command.

Existing projects with only a stock engine and extensions follow the [manual migration guide](migrate-to-app-executables.md). `bones-develop` does not rewrite their product logic automatically.

## Other commands

| Command | Does |
| --- | --- |
| `doctor` | Checks the machine and product prerequisites and names fixes. |
| `screenshot [--out <file.png>] [--frames <n>] [--press <key>]... [--window]` | Runs the app, drives frames and input, and saves a PNG; `--window` captures web panels too. |
| `upgrade <tag>` | Moves release pins or a submodule and refreshes the product's agent files. |
| `add [--tag <tag>]` | Adds a `bones-kernel` dependency to an existing Rust crate. |
| `mcp` | Serves the devtools channel to an AI agent over stdio. |

The generated `.mcp.json` registers `bones-develop mcp`. Its `topics`, `launch`, `stop`, `publish`, `send`, `messages`, `extensions`, `logs`, `frame`, `screenshot`, `pause`, `resume`, and `step` tools let an agent inspect and drive the application. The `topics` tool reads the shared message contract, and `launch` starts the product's own app.

## Release pins

The app and launcher depend on the engine tag (`v*`). A Rust WASM guest depends on `bones-messages` with its `guest` feature at an ABI tag (`abi-v*`). `bones-develop upgrade <tag>` moves both pins together. A local checkout or submodule uses path dependencies instead.

`BONES_REPOSITORY` selects a mirror, fork, or local source repository. A product built with `--submodule` keeps its own source commit and can build offline after its dependencies are cached.


# crates/bones-test/README.md

# bones-test

Tests a built extension without a window: load the `.wasm`, send it input, step frames, and check what it published. For a product's own test suite, and for an agent that needs to prove a change works before anyone looks at it.

It runs the real extension host on a headless kernel, so the extension under test runs exactly as it does in the engine. Watchdog, budgets, permissions, and diagnostics all apply. Every message the extension publishes is recorded, including its `gfx/*` draw commands. An extension never draws pixels itself, so its picture is plain data, and a test can compare it as text. When the pixels matter, the `render` feature adds the real renderer in an offscreen window and returns screenshots.

## Use

A product keeps its extension (a `cdylib` built for `wasm32-wasip2`) and its tests (a native crate) side by side, because one crate cannot be both. `bones-develop new` lays them out this way. The test crate depends on this one:

```toml
[dev-dependencies]
bones-test = { git = "https://github.com/an-dr/bones", tag = "v3.1.0" }
```

```rust
use bones_test::App;
use bones_test::messages::gfx::DrawRect;
use bones_test::messages::input::KeyDown;

#[test]
fn the_paddle_moves_up() {
    let wasm = bones_test::build("../extension").unwrap();
    let mut app = App::load(&wasm).unwrap();

    app.step(1);
    let before = app.published::<DrawRect>()[0].y;
    app.clear();

    app.send(&KeyDown { key: "Up" }).step(10);
    assert!(app.published::<DrawRect>().last().unwrap().y < before);
}
```

## Public shape

- `build(dir)` runs `cargo build --release --target wasm32-wasip2` in an extension's directory and returns the path of the `.wasm` it produced.
- `App::load(path)` starts a headless kernel with that one extension, named after the file stem as in the engine. `App::with_kernel(kernel, path)` takes a `Kernel` you configured yourself, for permissions, budgets, or native modules such as `game-core`; `bones_test::kernel` re-exports the kernel crate for that.
- `send(&message)` publishes a core message, as the engine's platform would for input. `send_raw(topic, payload)` does the same for any topic.
- `request(payload)` makes a direct `send` to the extension, as another extension would, and returns its reply.
- `step(frames)` runs that many frames at a fixed 1/60 s each, so a test sees the same thing every run. A message sent before `step` arrives during the first of those frames, before its tick, and what the last frame publishes is delivered before `step` returns.
- `published::<M>()` decodes every recorded message of type `M`, oldest first. `messages()` returns every recorded envelope, from every sender. `clear()` forgets both.
- `frame_text()` is the last frame as text: a `[sender]` line, then that sender's most recent `gfx/*` batch, one `Debug`-formatted command per line, such as `DrawRect(DrawRect { x: 20, … })`. That is what the renderer would composite. Compare it with a snapshot to catch any visual change.
- `is_running()` is `false` once the extension was quarantined.
- `logs()` returns every log line so far, the extension's own included, as `LEVEL category: message`.
- `Stub::new(name).reply(bytes)` is a native module that answers every direct send to `name` with `bytes`, for an extension whose `init` sends a module the test does not compose, such as `web`. Register it with `Kernel::module` before `App::with_kernel`; a clone kept by the test reads `received()`, the `(sender, payload)` of every send.

`published` collects every message since the last `clear()`, across all the frames in between. For one frame's output, `clear()`, `step(1)`, then read.

## Pixels

Draw commands say what an extension asked for. Pixels say what the player sees: whether the sprite loaded, the text fits, and the layers stack as intended. Turn on the `render` feature for them:

```toml
[dev-dependencies]
bones-test = { git = "https://github.com/an-dr/bones", tag = "v3.1.0", features = ["render"] }
```

```rust
let mut app = App::rendered(&wasm, 800, 600).unwrap();
app.step(1);
let shot = app.screenshot().unwrap();
assert_eq!(shot.pixel(0, 0), Some([20, 20, 30, 255]));
shot.save("docs/README/title-screen.png").unwrap();
```

- `App::rendered(path, width, height)` is `App::load` with the engine's renderer drawing into an offscreen window of that size. It needs no display, so it runs in CI.
- `screenshot()` returns the frame as the renderer composites it now, without advancing the simulation. It holds the PNG, its `width` and `height`, and `pixel(x, y)` as `[r, g, b, a]`. `save(path)` writes the PNG, for documentation or for a person to judge a design.
- Rendered `App`s take turns, because SDL runs one window per process: a second waits until the first is dropped. Headless `App`s run alongside them.
- The feature builds SDL from source, as the engine does, so it needs the engine's build prerequisites (`cargo xtask doctor`).

## Constraints

- Persistence is real. `App::load` gives each `App` its own empty save directory, so tests cannot see each other's state. To test a restart, build both `App`s with `App::with_kernel(Kernel::new().saves_dir(dir), path)` and the same `dir`.

- Headless means no renderer, `ui`, `web`, or `audio` module, and `App::rendered` adds only the renderer. An extension that sends to one of their endpoints gets `unknown-endpoint`. An extension that publishes to one of their topics is still recorded.
- `step` drives `BuiltKernel::step` with a fixed `dt`, not wall-clock time. A hung call still trips the watchdog's wall-clock time budget.
- On the engine version line, consumed by git tag like `bones-kernel`.


# crates/bones-messages/README.md

# bones-messages

Typed core-defined bus messages shared by native engine components and Rust WASM guests. Each exact topic has a message type implementing the common `Message`, `EncodeMessage`, and `DecodeMessage` interfaces. Decoding uses one structured `DecodeError` and may borrow strings or large byte fields from the payload.

The crate also exposes the fixed-layout little-endian `Reader` and `Writer` used by those messages. Its default build needs no dependencies and works for native hosts and `wasm32-wasip2` guests. The encoding remains simple enough for guests in other languages to reproduce without Rust or serde.

## Rust WASM guests

Enable `guest` to generate the WIT guest bindings and get typed bus helpers and the `Inbound` decoder. Native modules use the default build and do not compile these bindings.

```toml
bones-messages = { git = "https://github.com/an-dr/bones", tag = "abi-v3.0.0", features = ["guest"] }
```

```rust
use bones_messages::guest::{bus, Guest, Inbound};
use bones_messages::tick::Tick;

struct Extension;

impl Guest for Extension {
    fn init() { bus::subscribe::<Tick>(); }
    fn shutdown() {}
    fn on_tick(_: f32) {}
    fn on_message(_: String, _: String, _: Vec<u8>) -> Option<Vec<u8>> { None }
}

bones_messages::guest::export!(Extension);
```

The raw host imports are in `guest::bindings::bones::extension::host_api`; guests in other languages generate bindings from [`wit/extension.wit`](../../wit/extension.wit).

`Writer::str` and `Writer::blob` state their length limits as preconditions and panic when one is broken, which suits the engine-controlled values the messages here carry. `try_str` and `try_blob` encode identically but report an `EncodeError` instead, for a host writing a value it did not choose -- a filesystem path, clipboard text, anything that arrived from outside the process.

- `tick` — `Tick` on `core/tick`.
- `lifecycle` — `LifecycleEvent` and `Event` on `core/lifecycle`.
- `window` — `CloseRequested` on `window/close-requested`.
- `os` — `Request` and `Result` on `os/*`: clipboard, browser, native file dialogs and HTTPS fetch, performed by the trusted `os` module on a sandboxed guest's behalf.
- `instance` — `Launched` on `instance/launched`: a later launch of a single-instance application, with its arguments and working directory.
- `window_manager` — the desktop's windows, monitors, global hotkeys, overlays, and popup menus on `window-manager/*`, and the `Snapshot` a direct send to the `window-manager` endpoint answers with.
- `tray` — `Menu` on `tray/menu` sets the tray icon's tooltip and entries; `Selected` on `tray/selected` names the entry the user picked.
- `install` — `Request` and `Result` on `install/*`: register the composition-fixed application, check and stage releases, install, or ask which version ran before this one.
- `web` — direct commands to the `web` endpoint for panel lifecycle, navigation, and extension-to-page JSON; `web/*` lifecycle and page-message events back to guests.
- `input` — `KeyDown` and `KeyUp` keyboard events.
- `gfx` — `Clear`, `LoadSprite`, `DrawSprite`, `DrawRect`, `DrawLine`, `DrawCircle`, `DrawTriangle`, and `DrawText`, plus the wildcard-friendly `Command` dispatcher used by the renderer.
- `game_core` — `EntityOp` simulation/presentation operations, tilemap loads, and collision events. Existing operation tags and payloads remain stable; richer behavior is added with new tags (ADR-023). Its non-wire `ObjectFacing` helper classifies 2D velocity into either four cardinal or eight octagonal directions for host and guest gameplay code.

With the `json` feature, `json::Catalogue` encodes and decodes every core topic between payload bytes and one JSON object of named fields, read from `wit/wire-format.json`: for tools that speak to the bus in JSON and for extension hosts whose extensions read tables.

This is a standalone workspace, like each `extensions/*` crate, so both the main workspace and separately built extensions can depend on it.

## Web guest protocol

Web commands use direct send rather than broadcast topics. Encode a `web::Command`, send it to `web::ENDPOINT`, and treat `UnknownEndpoint` as the optional module being unavailable. Panel ids are local to the sender:

```rust
use bones_messages::web::{Command, OpenPanel, PanelSource, ENDPOINT};

let request = Command::Open(OpenPanel {
    panel: "status",
    source: PanelSource::Html("<main id='app'></main>"),
});
let payload = request.encode();
// bones::core::host_api::send(ENDPOINT, &payload)
```

Subscribe to `web/*` for `PanelOpened`, `PanelClosed`, `PanelFailed`, and `PageMessage`. Pub/sub is broadcast, so every event includes the host-derived `owner` as well as its owner-local `panel`; guests filter events to their own extension name. JSON strings are opaque to bones and are not validated by the codec.


# docs/developer-guide/design/extensions.md

# Extensions and the extension host

Detailed design of the extension model: the contract, state machine, and what a fault or reload does. The extension host is the opt-in `wasm` module ([ADR-040](../adr/ADR-040-the-wasm-extension-host-is-an-opt-in-module.md)): everything below applies only to an application that composes it. The default native starter does not include it. What an extension *is* and why it is sandboxed is in [architecture/overview.md](../architecture/overview.md).

Decisions: [ADR-001](../adr/ADR-001-wasm-component-model.md) (Component Model ABI), [ADR-004](../adr/ADR-004-event-driven-execution.md) (event-driven execution), [ADR-007](../adr/ADR-007-watchdog-quarantine.md) (watchdog and quarantine), [ADR-040](../adr/ADR-040-the-wasm-extension-host-is-an-opt-in-module.md) (the host is an opt-in module).

## Extension or native module

Both join the same bus and reach every other part through it, so the choice is about cost and trust, not reach:

| Choose | When |
| --- | --- |
| An extension | Product logic you want sandboxed, hot-reloadable, and replaceable; third-party plugins; code in a language other than Rust |
| A native module | Infrastructure called often or on hot paths; OS or device access; a native library such as a C logging or codec library; anything that needs direct function calls or files outside a granted directory |

An extension is reached only by messages: a call is encoded, queued, and delivered at the next dispatch, and flow-control budgets fault an extension that floods the bus. That is the price of the sandbox, and it is the wrong price for a library an application calls in a loop.

## What an extension is

A WASM **component** implementing the engine's WIT world. Its **name** (bus endpoint id) is derived from its filename today — no manifest or version yet; one may arrive via a future ADR if the need appears. The name must be unique per engine instance; the host rejects a duplicate at load.

The contract, at concept level:

- **Extension exports:** `init()`, `shutdown()`, `on-message(msg)`, `on-tick(dt)`.
- **Host imports:** `subscribe(topic)`, `publish(topic, payload)`, `send(endpoint, payload) → reply`, `log(level, text)`.

Exact signatures live in the WIT package (`wit/`) once implementation starts; this document intentionally stays above them.

## Execution model

Extensions never own a thread or loop. The host calls their exports:

- `on-message` for every delivered bus message and direct request.
- `on-tick(dt)` each frame — only for extensions subscribed to `core/tick`.
- `shutdown()` once before an orderly runtime unload or reload.
- Handler calls for one extension never overlap: `on-message` and `on-tick` are serialized per extension, so extension authors need no internal locking.

Every call runs under the ADR-007 time budget.

## Lifecycle

The full state machine, including the Faulted state:

```mermaid
stateDiagram-v2
    [*] --> Loaded: component loaded, manifest checked
    Loaded --> Running: init() ok, subscriptions registered
    Loaded --> Faulted: init() error
    Running --> Running: on-message / on-tick
    Running --> Faulted: budget violation or trap (ADR-007)
    Running --> Reloading: file changed / reload request
    Faulted --> Reloading: explicit reload (user or host policy)
    Reloading --> Running: new instance init() ok
    Reloading --> Running: replacement init() error; old instance retained
    Reloading --> Faulted: new instance init() error
    Running --> Stopped: shutdown()
    Stopped --> [*]
```

Every transition is published on `core/lifecycle`, so tooling and other extensions can observe loads, faults, and reloads.

## Runtime activation

`extensions_dir` is scanned recursively into a catalog. Directory names organize distributions but extension identity remains the globally unique file stem. An embedder with an already validated, multi-root catalog may add explicit `(name, path)` entries instead of copying components beneath one directory. Embedders either retain load-all startup behavior or provide a startup allow-list; other catalog entries remain uninstantiated. A startup extension that is missing or fails to load is logged and skipped, and the engine runs on; one named with `required_extension` is loaded at startup too, and its absence or failure fails `build` instead, for an application that is nothing without it.

The embedder may authorize one host-stamped extension sender as the runtime controller. Its typed `core/extensions/load`, `unload`, or `reload` commands are applied after bus dispatch; commands from every other sender are rejected and logged. State changes appear on `core/lifecycle`. A reload attaches its replacement before shutting down the current instance; a failed replacement is logged and leaves the current instance running. Unload calls `shutdown`, preserves messages the hook published for later dispatch, then releases the bus endpoint, direct-send registration, and component instance.

## Permissions

The embedder may deny an extension, by name, a list of topics and endpoints (ADR-042). Each entry is an exact name (`files`) or a prefix ending in `*` (`os/*`), the same syntax as a subscription.

| The extension calls | On a denied target |
| --- | --- |
| `publish` | the message is dropped |
| `subscribe` | the subscription is ignored, including a pattern that could match a denied topic (`*`, `os/*`, `os/result`) |
| `send` | the call fails with `unknown-endpoint` |

The extension is not told why. The host logs a warning once per extension and target, naming both. A deny-list survives hot reload and runtime loading, because it belongs to the name, not to the loaded instance. An extension with no deny-list may use every topic and endpoint.

## Faults and quarantine

Per ADR-007: exceeding the per-call time budget, exhausting queue/publish budgets, or trapping moves the extension to Faulted — instance dropped, subscriptions released, lifecycle event published. Reload is explicit, never an automatic retry loop.

The log line that reports a quarantine names its cause and how to change it: the budget that was exceeded, its per-frame limit, how many messages were dropped, and the setting that raises the limit. A trap or timeout is logged where it happens, with the call that faulted.

## Diagnostics

The extension host reports the mistakes an extension can make without faulting, each once per extension and topic so a mistake repeated every frame produces one line:

- **A malformed core payload.** A payload published on a core topic that does not decode is reported with the failure and the topic's section of `wit/wire-format.md`; it is still delivered.
- **A publish nobody hears.** When no endpoint subscribes to a published topic, the host says so. For a core topic, the module that handles it is probably not enabled. For any other topic close to a core one, the warning names the core topic it probably meant (`gfx/draw-rec` → `gfx/draw-rect`). Other application topics are reported at debug level only, because a topic whose receiver loads later is normal.

## Hot reload

File changes and runtime reload commands use the same replacement sequence: instantiate and initialise the replacement, attach its subscriptions, call the old running instance's `shutdown` once, then release the old instance. If replacement loading fails, the old instance stays running and its shutdown hook is not called. Three consequences extension authors must know:

- **In-memory state does not survive reload.** Persist state during normal operation if replacement `init` must read it. The old instance's shutdown runs after replacement init, so shutdown-only persistence is available to a later load, not that replacement's init.
- **Shutdown is cleanup, not a state hand-off.** Its published messages remain queued for dispatch after replacement. A dedicated state hand-off mechanism, if needed, requires a separate contract.
- The old instance remains attached while the replacement initialises. Queued deliveries addressed to the old endpoint can be dropped when it is released (at-most-once, ADR-009); no replay into the replacement is promised.


# crates/bones-kernel/bones-module-devtools/README.md

# devtools

An opt-in local channel for driving a running application from outside it: post a page message as if the page had sent it, then read back the bus traffic it caused. For end-to-end tests, and for an agent checking a change against the real application rather than a mock.

It works at the message layer because clicking does not: a webview under Xwayland ignores synthetic X input, and pixel positions drift with every layout change. Everything an interface does is a JSON message from the page to its extension, so posting that message is the click, and the recording is the screenshot.

## Security

**The channel is unauthenticated.** Anything that can reach its port can act as the user: open repositories, press any button the page has, read every message on the bus. So:

- **It is off unless asked for.** The composition root names an environment variable — the shipped engine's is `BONES_DEVTOOLS_PORT` — and the channel listens only when that variable holds a port number at startup. Unset, or not a number, the module subscribes to nothing and opens no socket. `Kernel::devtools_from_env` does not even register it then.
- **Loopback only.** It binds `127.0.0.1`, never another interface.
- **Browsers are refused.** A request with an `Origin` or `Sec-Fetch-Site` header, or a `Host` other than `localhost` or `127.0.0.1`, is dropped unanswered. That shuts out a web page posting a form to the port and DNS rebinding to a loopback address. Other local processes of any user can still connect; that is what "unauthenticated" means.
- **Never in a shipped launch.** No installer, shortcut, or launcher sets the variable, and none should. It exists for a developer's shell and a test harness.
- **Secrets can be kept out of the recording.** `Devtools::redacting(predicate)` records only the topic, sender, and length of every envelope the predicate matches — a credential prompt's answer, for example.

## Routes

| Route | Does |
| --- | --- |
| `GET /health` | `ok` |
| `POST /page-message?owner=<owner>&panel=<panel>` | Publishes the body, which must be JSON, as `web/page-message` from the `web` endpoint — indistinguishable from a click, on purpose |
| `POST /publish?topic=<topic>[&sender=<sender>]` | Publishes the body, a payload as hex, on any topic. The sender defaults to `devtools`; name `platform` to stand in for real input |
| `GET /messages[?topic=<prefix>&limit=<n>&format=json]` | Recorded bus traffic, oldest first. As text, one tab-separated line per envelope: elapsed time, topic, sender, payload preview. As JSON, an array of `{ms, topic, sender, preview, hex}`, where `hex` is the whole payload, or `null` when redacted |
| `POST /messages/clear` | Empties the recording |
| `GET /extensions` | JSON: each extension's last lifecycle state (`loaded`, `faulted`, `reloading`, `reloaded`, `stopped`), from the `core/lifecycle` events recorded since startup |
| `POST /extensions/load?name=<name>`, `/unload`, `/reload` | Publishes the runtime command; it takes effect when the composition names `devtools` as its extension controller, which the shipped engine does when the channel is on |
| `GET /logs[?category=<name>&level=<level>&limit=<n>]` | JSON: the last log lines, oldest first, as `{level, category, message}`. Info and above: the per-tick debug lines would push everything else out. Only lines logged through the composition's logger, which `Kernel::devtools_from_env` taps for the channel |
| `POST /pause`, `POST /resume` | Holds the simulation still, or lets it run again. Input, bus delivery, rendering, and this channel keep working while it is paused; a runtime extension command waits for the next step |
| `POST /step?frames=<n>` | While paused, runs `n` frames at the fixed tick period and answers once they have run, so the next read sees their effect |
| `GET /frame` | The draw commands of the last frame, one per line, grouped by the sender that published them: each sender's most recent non-empty `gfx/*` batch, which is what the renderer composites |
| `GET /screenshot[?scope=window]` | The next presented frame as a PNG, through `renderer/capture`: the canvas, or the whole window with its web panels (see below). `X-Bones-Capture-Scope` says which. Fails with `503` when no renderer answers within five seconds |
| `POST /send?endpoint=<name>` | Makes a direct `send` of the body, a payload as hex, to an endpoint or extension, as `devtools`, and answers with the reply as hex |
| `POST /exit` | Asks the application to shut down in order, as closing the window would |

```text
BONES_DEVTOOLS_PORT=8642 ./bones
curl -s localhost:8642/health
curl -s -X POST --data-binary '{"command":"refresh"}' 'localhost:8642/page-message?owner=dashboard_demo&panel=main'
curl -s 'localhost:8642/messages?topic=git/&limit=20'
```

The recording keeps the last 500 envelopes. The frame tick is kept once a second as a heartbeat rather than sixty times, so a stall shows as a gap without evicting everything else. The frame phases (`core/phase`) are never recorded. A request is capped at 256 KiB.

## What a screenshot shows

`/screenshot` returns what the renderer drew: every `gfx/*` layer and the egui widgets above it. It works everywhere, an offscreen window included, but web panels are not in it: they are child windows the renderer never draws.

`/screenshot?scope=window` returns the whole window as it is shown, web panels included. The renderer reads it back from the system once the frame is on screen:

- **Windows** — `PrintWindow` with full-content rendering, which includes WebView2.
- **X11** — `GetImage` on the window. Under a Wayland session, web panels put the window on X11 through Xwayland, so the same path reads it.
- **Native Wayland** — the window holds nothing but the canvas, since web panels need X11, so the canvas is the window image.

The window must be visible: an offscreen engine cannot have web panels at all. Where the window cannot be read, the canvas is returned instead, and the log says why. The `X-Bones-Capture-Scope` header says which one the image shows, `canvas` or `window`.

Off by default. Enable the kernel's `devtools` feature, then `.devtools_from_env("MYAPP_DEVTOOLS_PORT")` on the builder, adding `.devtools_redacting(predicate)` to keep secrets out of the recording. A composition that builds the module itself gets `Devtools` and `LogHistory` from `bones_kernel::devtools`.

The shipped `bones` executable has the channel built in and reads `BONES_DEVTOOLS_PORT`. With it set, the engine also makes `devtools` its extension controller, so the `/extensions` routes can load, unload, and reload extensions.


# wit/README.md

# wit

The extension ABI — the one contract between the native core and every WASM extension, in any language (ADR-001). It has two halves, and an author outside Rust needs both. They are not equally WASM-specific:

- `extension.wit` matters only to an engine built with the opt-in `wasm` module, which hosts extensions ([ADR-040](../docs/developer-guide/adr/ADR-040-the-wasm-extension-host-is-an-opt-in-module.md)).
- `wire-format.json` is the format of every message on the bus. Native modules exchange exactly these bytes too; an extension is just one more party that has to produce them without sharing the Rust codec.

[`extension.wit`](extension.wit) declares **the calls**:

- **`host-api`** — what an extension may call: `log`, `subscribe`, `publish`, `send`, `request-exit`, and display queries.
- **`world extension`** — what an extension must export: `init`, `shutdown`, `on-tick`, `on-message`.

[`wire-format.json`](wire-format.json) declares **the bytes those calls carry** on core-owned topics: the primitive encodings, the framing rules, and every topic and endpoint with its payload. It is structured data, so tools read it directly. [`wire-format.md`](wire-format.md) is the same specification rendered for people, and machine-readable [conformance vectors](vectors/README.md) sit beside both.

The split is not arbitrary. WIT can describe a `list<u8>` payload but not what is inside it, so a `publish` signature alone tells a guest author nothing about how to build a `gfx/draw-sprite`. The two halves version differently. `extension.wit`'s package version, `bones:extension@<version>`, moves only when the calls change, because wasmtime matches it exactly and a bump breaks every extension. The ABI line — the `abi-v*` tag and the version of `bones-messages` — moves whenever either half changes, including a new topic in `wire-format.md`.

## The specification as data

`wire-format.json` is the source of the wire format, and nothing else is edited by hand ([ADR-041](../docs/developer-guide/adr/ADR-041-the-wire-format-is-specified-as-structured-data.md)). `cargo xtask wire-format` renders it as `wire-format.md` and writes [`wire-format.schema.json`](wire-format.schema.json), the JSON Schema it follows, derived from the Rust types that read it. Point an editor at the schema through the file's `$schema` key and it completes and checks every key.

Every entry names the topics or endpoints that share one payload, and the payload is a list of fields, optionally followed by a tagged union:

```json
{
  "topics": ["install/result"],
  "payload": {
    "fields": [{ "name": "request_id", "type": "u32", "meaning": "the request this answers" }],
    "union": {
      "tag": "tag",
      "variants": [
        { "tag": 0, "name": "available", "fields": [{ "name": "version", "type": "str-rest" }] },
        { "tag": 1, "name": "up-to-date", "fields": [] }
      ]
    }
  }
}
```

- **A field's `type`** is a primitive from the Primitives section, a counted list such as `{ "list": "str", "count": "count" }`, or a shape the entry defines under `types`. A defined shape with fields only is written in place: its fields follow on the wire as if listed there.
- **`values`** names what each value of an enumerated `u8` field means.
- **Every Markdown string**, such as `description`, `meaning`, and `notes`, is rendered into `wire-format.md` as written.

Generation fails when a field type names nothing, when a list's count is not an earlier `u16` field, or when a vector lists different field names, or a different order, than the specification for its topic. The vectors come from the codec, so the specification cannot fall behind it.

## What belongs here

Only the contract. No implementation and no generated code: the host side is generated from `extension.wit` by wasmtime's `bindgen!` inside [`bones-module-wasm`](../crates/bones-kernel/bones-module-wasm/README.md), and the Rust guest side by `wit_bindgen::generate!` in [`bones-messages::guest`](../crates/bones-messages/README.md).

Those two crates are the only places in the repository that name this directory. Extensions do not: a Rust extension depends on `bones-messages` with its `guest` feature, which carries the package and generates the bindings for it.

The Rust *implementation* of the wire format does not belong here either — it lives in [`bones-messages`](../crates/bones-messages/README.md), so the host and Rust guests share one codec. `wire-format.json` is the specification that crate implements, not a description of it; the vectors are what hold the two together.

## Obtaining it

Extension authors outside this repository need `extension.wit` to build against, whatever language they write in.

- **Rust** — do not fetch it at all. Depend on `bones-messages` with its `guest` feature, which carries this package and generates the bindings.
- **Any other language** — take this whole directory from a distribution built by `cargo xtask dist`, which copies it next to the engine binary it belongs to, or from the repository at the revision you are targeting. You need `extension.wit` to generate bindings, `wire-format.md` to build payloads (or `wire-format.json` to generate a codec), and `vectors/` to check that you built them correctly. [examples/extensions/ts-demo](../examples/extensions/ts-demo/README.md) is a worked TypeScript guest whose codec is generated from `wire-format.json` and checked against the vectors.

Pin what you took. Record the `bones:extension@<version>` line from `extension.wit`'s first line alongside your own sources, and re-check it when you update the engine.

## Why the exports sit in an interface

`world extension` exports the `extension-api` interface rather than four bare functions, so a guest's exported symbols are `bones:extension/extension-api#init` and friends.

That qualification is not decoration. A world-level export takes the **bare name** as its core WebAssembly symbol, which put `shutdown` in the same flat namespace as POSIX `shutdown(sockfd, how)` — carried by `libstd` for socket support — and made every guest link with `rust-lld: function signature mismatch: shutdown`. The interface prefix removes that collision and the three it had not hit yet.

## Changing it

This is a published ABI. Any change here breaks every extension built against the old package, including the three projects listed in the root [README](../README.md).

Enforcement is not advisory and not semver-ranged. wasmtime refuses to instantiate a component whose imported interface version differs from the host's at all, so a guest built against `bones:extension@0.2.0` fails to load on a `@0.1.0` engine even when nothing else changed. The error names the mismatch directly:

```text
component imports instance bones:extension/host-api@0.2.0, but a matching
implementation was not found in the linker
```

Structural changes are caught the same way even without a version bump, so a forgotten bump fails safe rather than silently mismatching. One exception is worth knowing: a component that imports nothing at all is version-agnostic, because unused imports are stripped before the check applies.

The practical consequence is that a bump costs every extension in existence, so prefer adding a topic and a typed message in `bones-messages` — that needs no ABI change at all.


# wit/wire-format.md

# bones core message wire format

<!-- Generated from wire-format.json by `cargo xtask wire-format`. Do not edit. -->

This specification and [extension.wit](extension.wit) are the two halves of the extension ABI: `extension.wit` defines the calls, this defines the bytes those calls carry on core-owned topics. It describes the ABI line of the `abi-v*` tag or build you took it from; `bones-messages` carries the same version number.

Written so an extension author in any language can produce and consume core messages without reading Rust. The Rust implementation lives in `bones-messages`; where the two ever disagree, the [conformance vectors](vectors/README.md) decide, because both this specification and that crate are checked against them.

## Scope

The bus itself is untyped. A payload is a byte string, and an extension may put anything in one for topics it owns — bones neither inspects nor constrains those (ADR-016). What is specified here is only the set of topics bones itself defines, because those are the ones both sides must agree on.

So there are three kinds of traffic, and only the first is in scope:

- **Core-owned topics** — `core/*`, `input/*`, `gfx/*`, `ui/*`, `audio/*`, `game-core/*`, `web/*`, `renderer/*`, `window/*`, `persistence/*`, `instance/*`, `tray/*`, `window-manager/*`, `install/*`, `os/*`. Encoded exactly as below.
- **Direct sends to core endpoints** — `persistence`, `files`, `web`. Their request and reply shapes are in [Direct-send endpoints](#direct-send-endpoints).
- **Everything else** — opaque application payloads between extensions. Not specified, deliberately.

## Versioning

This specification carries the **ABI version line**, not the engine's (ADR-029). It moves when the encoding of an existing message changes or a core topic is removed — both of which break every extension built against the previous version — and not when the engine's Rust API changes.

Adding a new core topic does not break a decoder that does not subscribe to it, and adding a new variant to a tagged union does not break a decoder that never receives one. Both are additive and do not force a major bump on their own. Removing or renumbering a tag does.

There is no version field in a payload. The version is established out of band, by the `bones:extension@<version>` import in the component itself, which the host refuses to instantiate on a mismatch — see [README.md](README.md) for how that check behaves.

## Primitives

Every multi-byte number is **little-endian**, two's complement where signed. There is no alignment or padding anywhere: a field starts at the byte after the previous field ends.

| Type | Size | Encoding |
| --- | --- | --- |
| `u8` | 1 | unsigned byte |
| `u16` | 2 | unsigned, little-endian |
| `u32` | 4 | unsigned, little-endian |
| `i32` | 4 | signed two's complement, little-endian |
| `f32` | 4 | IEEE 754 binary32, little-endian |
| `bool` | 1 | `0` is false; **any non-zero byte is true**. Encoders write `1` |
| `str` | 2 + n | `u16` byte length, then that many bytes of UTF-8. Not NUL-terminated |
| `blob` | 4 + n | `u32` byte length, then that many raw bytes |
| `rest` | — | every remaining byte of the payload, raw. Only ever the final field |
| `str-rest` | — | every remaining byte, as UTF-8. Only ever the final field |

`str` and `blob` differ only in the width of their length prefix and whether the content is required to be UTF-8. A field is written as `str`/`blob` rather than `rest` precisely when something follows it.

A length prefix counts **bytes, not characters**. A `str` cannot exceed 65535 bytes and a `blob` cannot exceed 4294967295; an encoder that is handed more must fail rather than truncate.

## Framing

A payload is the concatenation of its fields, in the order the topic lists them. There is no envelope, no length prefix on the payload as a whole, no type tag, and no field names — the topic determines the shape completely.

Three rules make that unambiguous:

- **Fixed-shape messages must be consumed exactly.** If any byte remains after the last field, the payload is invalid (`trailing-bytes`). Decoders must check this rather than ignore the tail; it is what catches a version skew that happens to parse.
- **`rest` and `str-rest` may appear only as the final field**, and consume whatever is left, including nothing. A message whose only variable field is last uses `rest`; one with a variable field before another field uses `str` or `blob`.
- **A tagged union leads with a `u8` tag**, and the fields that follow depend on it. An unrecognised tag is invalid (`invalid-tag`), not skippable — a payload does not carry the length of its own variant, so a decoder that does not know the tag cannot find the end of it.

Counted sequences are a `u16` count followed by that many elements back to back, each encoded as its element shape says. There is no separator and no terminator.

## Decoding failures

Five failures are distinguishable, and an implementation should report them separately because they mean different things:

| Failure | Meaning |
| --- | --- |
| `truncated` | the payload ended before a field could be read in full |
| `trailing-bytes` | a fixed-shape payload had bytes left after its final field |
| `invalid-tag` | a tagged union carried a tag the contract does not define |
| `invalid-utf8` | a `str`, `str-rest`, or string field was not valid UTF-8 |
| `too-deep` | a nested structure exceeded its depth limit (a `ui/spec` tree deeper than 64) |

A malformed payload is dropped by the receiver, not reported back to the sender. The bus is at-most-once and has no negative acknowledgement (ADR-009).

The extension host checks every core-topic payload an extension publishes against this specification before delivering it. When one fails, it logs a warning naming the extension, the topic, the failure, the payload's length and leading bytes, and this specification's section for the topic. It warns once per extension and topic, so a malformed message published every frame produces one line. The payload is still delivered, and its receiver drops it as above.

## Core topics

### `core/tick`

Published by the engine each frame to `core/tick` subscribers (ADR-004).

| Field | Type | Meaning |
| --- | --- | --- |
| `dt` | `f32` | seconds since the previous tick |

### `core/phase`

Ordered game frame phase; tick runs during physics.

| Field | Type | Meaning |
| --- | --- | --- |
| `phase` | `u8` | `0` input, `1` pre-physics, `2` physics, `3` post-physics, `4` presentation |
| `dt` | `f32` | |

### `core/lifecycle`

Published by the engine when an extension's state changes.

| Field | Type | Meaning |
| --- | --- | --- |
| `event` | `u8` | what happened: `0` loaded, `1` faulted, `2` reloading, `3` reloaded, `4` stopped |
| `extension` | `str-rest` | the extension's host-stamped name |

### `core/extensions/load`, `core/extensions/unload`, `core/extensions/reload`

Runtime activation commands (ADR-024), honoured only from the sender the embedder authorised as the extension controller.

| Field | Type | Meaning |
| --- | --- | --- |
| `extension` | `str-rest` | catalog name to act on |

All three share one shape; the topic is the verb.

### `window/close-requested`

Empty payload, zero bytes.

The topic is the whole message.

## `input/*`

### `input/key-down`, `input/key-up`

| Field | Type | Meaning |
| --- | --- | --- |
| `key` | `str-rest` | key name, e.g. `"A"`, `"Space"`, `"Left"` |

`key` is SDL's name for the key, the same on every platform and layout-independent. Letters are upper case, `A` to `Z`, and digits are `0` to `9`. The arrows are `Left`, `Right`, `Up`, and `Down`. Other common names are `Space`, `Return`, `Escape`, `Backspace`, `Tab`, `Left Shift`, `Left Ctrl`, `F1` to `F12`, and `Keypad Enter`.

### `input/mouse-down`, `input/mouse-up`

| Field | Type | Meaning |
| --- | --- | --- |
| `button` | `u8` | platform button index; 1 is left |
| `x`, `y` | `f32` each | window coordinate |

### `input/mouse-move`

| Field | Type | Meaning |
| --- | --- | --- |
| `x`, `y` | `f32` each | window coordinate |
| `dx`, `dy` | `f32` each | movement since the previous event |

### `states/push`, `states/replace`, `states/reset`

Changes the game's state stack: puts a state on top, replaces the top one, or leaves them all for this one.

| Field | Type | Meaning |
| --- | --- | --- |
| `pauses` | `u8` | what the state pauses, as bits: 1 the world, 2 effects, 4 sound |
| `name` | `str-rest` | the state's name |

### `states/pop`

Removes the top state if it has this name; an empty name removes any.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `states/entered`, `states/exited`

A state joined or left the stack.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `states/changed`

The state stack after a change.

| Field | Type | Meaning |
| --- | --- | --- |
| `paused` | `u8` | what the stack pauses, as bits |
| `stack` | `str-rest` | the names bottom to top, one per line |

### `effects/pause`, `audio/pause`

Freezes effects and particles, or holds sound effects and voices; music plays on.

| Field | Type |
| --- | --- |
| `paused` | `bool` |

### `inspector/overlay`

Shows or hides the inspector's overlay describing the entity under the cursor.

| Field | Type |
| --- | --- |
| `on` | `bool` |

### `input/text`

Characters the player typed, as the keyboard layout and input method make them.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str-rest` | the typed characters |

### `input/mouse-wheel`

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | horizontal scroll |
| `y` | `f32` | vertical scroll |

### `input/gamepad-connected`, `input/gamepad-disconnected`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | gamepad instance id |

### `input/gamepad-button-down`, `input/gamepad-button-up`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | gamepad instance id |
| `button` | `str` | button name |

`button` is `str`, not `str-rest`, because the fixed-shape check still applies after it — a decoder must find no bytes beyond it.

### `input/gamepad-axis`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | gamepad instance id |
| `axis` | `str` | axis name |
| `value` | `f32` | normalised position |

## `gfx/*`

Draw commands an extension publishes and the renderer executes (ADR-002). Colors are four `u8` channels in `r`, `g`, `b`, `a` order, straight (non-premultiplied) alpha. `layer` is a `u8`; the renderer draws layers bottom-up and, within a layer, in arrival order.

### `gfx/clear`

| Field | Type | Meaning |
| --- | --- | --- |
| `r`, `g`, `b`, `a` | `u8` each | the color to clear to |

### `gfx/clear-draw-batch`

Empty payload, zero bytes.

### `gfx/load-sprite`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | sprite id this image is addressed by afterwards |
| `png_bytes` | `rest` | a PNG image |

### `gfx/draw-sprite`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | a previously loaded sprite id |
| `dst_x`, `dst_y` | `i32` each | destination rectangle |
| `dst_w`, `dst_h` | `u32` each | destination rectangle |
| `src_x`, `src_y` | `i32` each | source rectangle within the sprite |
| `src_w`, `src_h` | `u32` each | source rectangle within the sprite |
| `layer` | `u8` | |
| `angle` | `f32` | rotation in degrees |
| `flip_h` | `bool` | |
| `flip_v` | `bool` | |
| `tint_r`, `tint_g`, `tint_b`, `tint_a` | `u8` each | tint color, multiplied into the image |

### `gfx/draw-rect`

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `i32` | |
| `y` | `i32` | |
| `w` | `u32` | |
| `h` | `u32` | |
| `filled` | `bool` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |
| `screen_space` | `bool` | |

### `gfx/draw-line`

| Field | Type | Meaning |
| --- | --- | --- |
| `x1` | `i32` | |
| `y1` | `i32` | |
| `x2` | `i32` | |
| `y2` | `i32` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |

### `gfx/draw-circle`

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `i32` | |
| `y` | `i32` | |
| `radius` | `u32` | |
| `filled` | `bool` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |

### `gfx/draw-triangle`

| Field | Type | Meaning |
| --- | --- | --- |
| `x1` | `i32` | |
| `y1` | `i32` | |
| `x2` | `i32` | |
| `y2` | `i32` | |
| `x3` | `i32` | |
| `y3` | `i32` | |
| `filled` | `bool` | |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |

### `gfx/draw-text`

`text` comes **first** and is length-prefixed, because fixed fields follow it.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str` | |
| `x` | `i32` | |
| `y` | `i32` | |
| `size` | `u16` | point size |
| `r`, `g`, `b`, `a` | `u8` each | color |
| `layer` | `u8` | |
| `screen_space` | `bool` | |
| `align` | `u8` | `0` left, `1` center, `2` right |

### `gfx/set-camera`

| Field | Type |
| --- | --- |
| `x` | `f32` |
| `y` | `f32` |
| `zoom` | `f32` |

### `gfx/set-view`

A viewport onto the world with its own camera; view 0 places the main one, and a zero width removes a view.

| Field | Type |
| --- | --- |
| `view` | `u8` |
| `x` | `u32` |
| `y` | `u32` |
| `w` | `u32` |
| `h` | `u32` |
| `camera_x` | `f32` |
| `camera_y` | `f32` |
| `zoom` | `f32` |

### `gfx/set-display`

| Field | Type |
| --- | --- |
| `width` | `u32` |
| `height` | `u32` |
| `fullscreen` | `bool` |

## `renderer/*`

Published by the renderer, except `renderer/capture`, which asks it for an image.

### `renderer/display-changed`, `renderer/logical-canvas`

| Field | Type |
| --- | --- |
| `width` | `u32` |
| `height` | `u32` |

### `renderer/capture`

Asks the renderer for an image of the next frame it presents. Published to the renderer, unlike the rest of `renderer/*`.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the reply |
| `scope` | `u8` | what to capture: `0` canvas: what the renderer drew, `gfx/*` and egui; works everywhere, an offscreen window included, `1` window: the whole window once shown, web panels included; needs a visible window on Windows or X11 |

### `renderer/captured`

The reply to `renderer/capture`: for the canvas, published once that frame is drawn and before it is shown; for the window, once it is shown.

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | the request this answers |
| `scope` | `u8` | what the image shows, as in `renderer/capture`; a window capture the platform cannot make is answered with the canvas |
| `width` | `u32` | image width in physical pixels; `0` when the capture failed |
| `height` | `u32` | image height in physical pixels; `0` when the capture failed |
| `png` | `rest` | the frame as a PNG file; empty when the capture failed |

## `ui/*`

### `ui/spec`

One owner's whole interface for one frame: a root and a widget tree, republished every frame it should be visible (ADR-048). Not publishing it this frame draws nothing of the owner's.

| Field | Type | Meaning |
| --- | --- | --- |
| `root` | root | |
| `body` | node | the tree; usually a container |

#### root

Where the tree is drawn.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | window | `title`: `str` — a floating panel's title; each owner may show one |
| 1 | screen | none |
| 2 | modal | `title`: `str` — a dialog above everything, dimming the window, until the owner stops showing it |

A `screen` is the whole window, held by one owner at a time; its direct children are usually `panel` containers. A second owner's `screen` is refused, and windows float above it.

#### node

A layout container or a widget; containers nest, at most 64 deep.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | container | `id`: `u32` — owner-assigned; the ui module keeps scroll position and similar state under it. `0` when unused; layout (below); `count`: `u16` — number of children that follow; `children`: `count` × node |
| 1 | widget | `kind`: `str` — the registered widget kind, e.g. `button`; `id`: `u32` — owner-assigned; events name it; `props`: `blob` — the kind's properties, encoded as that kind specifies below |

A widget names its kind rather than taking a tag, so adding a kind never changes this encoding. A kind the ui module has not registered is reported once by name and drawn as nothing. A tree nested deeper than 64 is malformed.

#### layout

How a container arranges its children.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | vertical | none |
| 1 | horizontal | none |
| 2 | centred | none |
| 3 | scroll | none |
| 4 | frame: a card, the look's faint fill with rounded corners; give it a `strong` first child as its title | none |
| 5 | grid | `columns`: `u16` — children per row |
| 6 | panel | `side`: `u8` — `0` top, `1` bottom, `2` left, `3` right, `4` central: what the other panels leave |
| 7 | draggable: its children drag as one, carrying this container's id | none |
| 8 | drop-target: highlights while a draggable hovers; a drop publishes `ui/dropped` | none |
| 9 | context-menu: the first child is drawn, the rest is the menu a right click opens | none |
| 10 | tooltip: the first child is drawn, the rest appears while the pointer rests on it | none |
| 11 | fade: top to bottom; when anything inside changes, the new content fades in and rises into place (not on first appearance) | none |
| 12 | tile: an uploaded image cover-cropped into the box, pulsing until it arrives; the children appear in a bar along the bottom on hover; a click elsewhere publishes `ui/clicked` with this id | `image`: `u32` — the owner's image handle; `width`, `height`: `u16` — in points; `badge`: `u32` — a Unicode code point shown top-right while not hovered, such as a Lucide glyph; `0` for none |
| 13 | stage: a full-window preview, the image fitted on a dark backdrop with the children in a bottom bar; close publishes `ui/clicked`, previous and next `ui/selected` with index 0 and 1, all with this id | `image`: `u32` — the owner's image handle; `previous`, `next`: `bool` |
| 14 | wrap: left to right, continuing on the next line when the width runs out | none |
| 15 | right-to-left: aligned to the right edge, the first child rightmost | none |
| 16 | submenu: inside a context-menu, named by its first child, a `label`; the others are its items | none |
| 17 | gallery: justified rows; children keep their shape (a tile's width and height give it), full rows fill the width, and only rows on screen are drawn | `row_height`: `u16` — the height rows aim for, in points; `gap`: `u16` — between items and rows, in points |
| 18 | tabs: pages behind a row of tabs; each child is a page whose `strong` or `label` first child names its tab; choosing one reports `ui/selected` with this id and the page index | none |
| 19 | labelled: a settings row, the first child as its caption on the left and the others aligned to the right edge | none |

#### label

`props` of kind `label`: static text, no events.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### text-edit

`props` of kind `text-edit`: a one-line field; an edit publishes `ui/changed`, Enter `ui/submitted`.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str` | |
| `hint` | `str` | shown while empty; empty for none |
| `disabled` | `bool` | |
| `focused` | `bool` | takes the keyboard focus |
| `error` | `str` | why the text is refused, shown below a red outline; empty while valid |

#### button

`props` of kind `button`: a push button; a click publishes `ui/clicked`.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `disabled` | `bool` |

#### heading

`props` of kind `heading`: a section title.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### weak

`props` of kind `weak`: de-emphasised text.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### strong

`props` of kind `strong`: emphasised text.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### selectable

`props` of kind `selectable`: a label drawn as chosen or not; a click publishes `ui/clicked`.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `selected` | `bool` |

#### select

`props` of kind `select`: a drop-down of options; choosing one publishes `ui/selected`.

| Field | Type | Meaning |
| --- | --- | --- |
| `selected` | `u32` | index of the chosen option; `4294967295` when none is |
| `placeholder` | `str` | shown when none is chosen |
| `count` | `u16` | number of options |
| `options` | `count` × `str` | |

#### checkbox

`props` of kind `checkbox`: a labelled on/off box; a click publishes `ui/toggled`.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `checked` | `bool` |

#### slider

`props` of kind `slider`: a value between bounds, with an optional unit after it; a drag publishes `ui/value`.

| Field | Type | Meaning |
| --- | --- | --- |
| `value` | `f32` | |
| `min` | `f32` | |
| `max` | `f32` | |
| `suffix` | `str` | drawn after the value, such as a unit; empty for none |

#### color-picker

`props` of kind `color-picker`: a colour swatch that opens a picker; a change publishes `ui/changed` with the colour as `#rrggbb`, or `#rrggbbaa` when `alpha` is on.

| Field | Type | Meaning |
| --- | --- | --- |
| `color` | `str` | #rrggbb or #rrggbbaa |
| `alpha` | `bool` | offer an opacity slider as well |

#### separator

`props` of kind `separator`: a thin line; empty.

Empty payload, zero bytes.

#### hyperlink

`props` of kind `hyperlink`: a link the ui module opens in the system browser.

| Field | Type |
| --- | --- |
| `label` | `str` |
| `url` | `str` |

#### spinner

`props` of kind `spinner`: a busy indicator; empty.

Empty payload, zero bytes.

#### space

`props` of kind `space`: empty room between neighbours.

| Field | Type | Meaning |
| --- | --- | --- |
| `amount` | `f32` | in points |

#### image

`props` of kind `image`: an image the owner uploaded with `ui/image`; a click publishes `ui/clicked` when the id is not `0`. A handle with no image draws an empty box of the same size.

| Field | Type | Meaning |
| --- | --- | --- |
| `handle` | `u32` | |
| `width` | `f32` | box width in points; `0` takes the image's own |
| `height` | `f32` | box height in points; `0` takes the image's own |
| `fit` | `u8` | `0` fill: stretched to the box, `1` cover: covers the box, the overflow cropped evenly, `2` contain: fits inside the box, centred |
| `corner` | `f32` | corner radius in points |

#### icon

`props` of kind `icon`: one bundled Lucide icon by its lucide.dev name, e.g. `trash-2`; a click publishes `ui/clicked` when the id is not `0`. An unknown name draws nothing.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | |
| `size` | `f32` | height in points; `0` takes the body text size |

#### empty-state

`props` of kind `empty-state`: a centred icon, title, and detail where a screen has nothing to show.

| Field | Type | Meaning |
| --- | --- | --- |
| `icon` | `str` | a lucide.dev name |
| `title` | `str` | |
| `detail` | `str` | |

#### progress

`props` of kind `progress`: a bar with an optional caption.

| Field | Type | Meaning |
| --- | --- | --- |
| `fraction` | `f32` | done, 0 to 1; negative for work of unknown length, drawn as a sweep |
| `text` | `str` | caption; empty for none |

#### icon-button

`props` of kind `icon-button`: a button with a leading icon; a click publishes `ui/clicked`.

| Field | Type | Meaning |
| --- | --- | --- |
| `icon` | `str` | a lucide.dev name; empty for none |
| `label` | `str` | |
| `primary` | `bool` | filled with the accent colour, for the main action |
| `disabled` | `bool` | |

#### toast

`props` of kind `toast`: a message floating at the bottom of the window; its close button publishes `ui/clicked`.

| Field | Type |
| --- | --- |
| `text` | `str` |

#### title-bar

`props` of kind `title-bar`: the window's own title bar with minimise, maximise, and close; place it first in a `screen`'s top panel. The first one drawn removes the system frame, which moving, resizing, and snapping then keep working without; where the platform refuses, the system frame stays and this draws nothing.

| Field | Type | Meaning |
| --- | --- | --- |
| `title` | `str` | |
| `icon` | `u32` | handle of an uploaded image before the title; one with no image shows none |

### `ui/clicked`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |

### `ui/changed`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `text` | `str-rest` | the field's new contents |

### `ui/selected`

A `select` widget's option was chosen.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `index` | `u32` | the chosen option |

### `ui/toggled`

A `checkbox` widget was clicked.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `on` | `bool` | the new state |

### `ui/value`

A `slider` widget was dragged.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |
| `value` | `f32` | the new value |

### `ui/image`

Uploads an image the sender's `image` widgets show by handle, so a tree never carries pixels. Handles are per sender; a second upload under a handle replaces the first.

| Field | Type | Meaning |
| --- | --- | --- |
| `handle` | `u32` | |
| `width`, `height` | `u32` each | in pixels |
| `rgba` | `rest` | `width * height` straight RGBA8 pixels, row by row |

### `ui/image-free`

Forgets an image the sender uploaded; widgets still naming it draw an empty box.

| Field | Type |
| --- | --- |
| `handle` | `u32` |

### `ui/dropped`

A `draggable` container was dropped on a `drop-target` container.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the drop target's id |
| `payload` | `u32` | the dropped container's id |

### `ui/submitted`

Enter was pressed in a `text-edit` widget.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the widget id from the spec |

### `ui/key`

A key no widget took, published to the owner of the `screen`: Escape or an arrow key while nothing has focus.

| Field | Type | Meaning |
| --- | --- | --- |
| `key` | `str-rest` | egui's name for the key: `Escape`, `ArrowLeft`, `Enter`, `A` |

### `ui/appeared`

A `tile` container is on screen for the first time: the moment to start loading its image.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the tile's id |

### `ui/reached-end`

A `scroll` container with a non-zero id was scrolled near its end; once each time its content grows.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the scroll container's id |

## `game-ui/*`

### `game-ui/show`

Shows a screen, or replaces the document of a screen the sender already shows. The sender owns the screen.

| Field | Type | Meaning |
| --- | --- | --- |
| `screen` | `str` | the owner's name for the screen |
| `document` | `str-rest` | the screen document as JSON, in the `game-ui` document format |

### `game-ui/hide`

Removes one of the sender's screens; hiding a screen that is not shown does nothing.

| Field | Type | Meaning |
| --- | --- | --- |
| `screen` | `str-rest` | the name the screen was shown under |

### `game-ui/strings`

Gives the sender's screens their strings in one language; documents insert one with `{@key}`.

| Field | Type | Meaning |
| --- | --- | --- |
| `language` | `str` | the language code, such as `en` |
| `table` | `str-rest` | a JSON object from key to string |

### `game-ui/language`

Switches the language every screen shows its strings in.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | `str-rest` | the language code |

### `game-ui/image`

Gives the sender's screens an image by name, drawn by `image` nodes that name it; sending a name again replaces it.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | the name documents use |
| `png_bytes` | `rest` | a PNG image |

### `game-ui/set`

Sets a value one of the sender's screens binds by name. It may arrive before the screen is shown.

| Field | Type | Meaning |
| --- | --- | --- |
| `screen` | `str` | |
| `name` | `str` | the binding name, such as `player.lives` |
| `tag` | `u8` | which variant follows, below |

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | bool | `flag`: `bool` |
| 1 | number | `number`: `f32` |
| 2 | text | `text`: `str-rest` |
| 3 | list | `records`: `str-rest` — a JSON array of objects whose fields are booleans, numbers, or strings |

### `game-ui/action`

A button was activated, or Back was pressed on a screen whose document names a `back` action. Owners keep the actions of the screens they showed.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the sender that showed the screen |
| `screen` | `str` | |
| `action` | `str-rest` | the document's action string, bindings resolved |

### `game-ui/frame`

What is on screen, published whenever it changes: every shown screen's layout dump, bottom screen first.

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | `str-rest` | one line per visible node |

## `game/*`

### `game/event`

A named game event with optional entity and JSON data.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | |
| `entity` | `u32` | zero when no entity is associated |
| `data` | `str-rest` | JSON event data |

## `gameplay/*`

### `gameplay/actor`

Declares, or replaces, the behaviours of a game-core entity the sender spawned: health, rewards, chasing, and melee.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `config` | `str-rest` | the behaviours as JSON, in the `gameplay` actor format |

### `gameplay/remove`

Removes an actor's behaviours; the entity stays in game-core.

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |

### `gameplay/target`

Adds an entity that actors pursue and hurt, such as a player; each actor goes for the nearest target.

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |

### `gameplay/pause`

Freezes or resumes every actor.

| Field | Type |
| --- | --- |
| `paused` | `bool` |

### `gameplay/script-behaviour`

The sender implements behaviours for components of this name; gameplay calls it directly for every entity that carries one.

| Field | Type | Meaning |
| --- | --- | --- |
| `phase` | `u8` | the frame phase it ticks in, as core/phase numbers them |
| `priority` | `i32` | tick order within the phase: higher runs first |
| `moves` | `bool` | its entities walk: stopped when nothing proposes |
| `name` | `str-rest` | the component name |

### `gameplay/tween`

Attaches tweens to an entity, replacing those this topic set before.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | zero for the camera's zoom or a value |
| `spec` | `str-rest` | one tween, or an array of them, as JSON |

### `gameplay/timer`

Attaches timers to an entity, replacing those this topic set before.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | zero for none |
| `spec` | `str-rest` | one timer, or an array of them, as JSON |

### `gameplay/gravity`

The world's gravity for characters, down the screen; zero is a world seen from above.

| Field | Type | Meaning |
| --- | --- | --- |
| `y` | `f32` | world units per second squared |

### `gameplay/attack`

One melee swing. The module strikes at most the nearest living actor in the swing's lane; a repeated sequence is ignored.

| Field | Type | Meaning |
| --- | --- | --- |
| `sequence` | `u32` | |
| `x`, `y` | `f32` each | the swing's origin |
| `direction` | `u8` | `0` up, `1` down, `2` left, `3` right |
| `reach` | `f32` | how far forward the lane reaches |
| `half_width` | `f32` | half the lane's width |
| `damage` | `u8` | health the struck actor loses |

### `gameplay/hit`

The actor a swing struck, where it stood.

| Field | Type |
| --- | --- |
| `sequence` | `u32` |
| `entity_id` | `u32` |
| `x` | `f32` |
| `y` | `f32` |

### `gameplay/damage`

An actor's attack landed on the target.

| Field | Type | Meaning |
| --- | --- | --- |
| `target` | `u32` | |
| `amount` | `u8` | |
| `source_x`, `source_y` | `f32` each | where the attacker stood |

### `gameplay/state`

What an actor does now, published when it changes, so its owner can animate it.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `state` | `str-rest` | `idle`, `walk`, `attack`, `hurt`, `death`, or `gone` once a death has played out |

### `gameplay/defeated`

An actor lost its last health.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `x` | `f32` | |
| `y` | `f32` | |
| `rewards` | `str-rest` | a JSON object of counts, such as `{"coins":2}` |

### `gameplay/untarget`

Removes an entity from the targets actors pursue and hurt.

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |

### `gameplay/obstacles`

The static obstacles actors walk around, replacing earlier ones.

| Field | Type | Meaning |
| --- | --- | --- |
| `rects` | `str-rest` | a JSON list of `[centre_x, centre_y, half_w, half_h]` boxes |

### `gameplay/projectile`

An actor fired a projectile; the module moves it and resolves what it hits.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | unique while it flies |
| `owner` | `u32` | the actor that fired it |
| `x` | `f32` | |
| `y` | `f32` | |
| `vx` | `f32` | world pixels per second |
| `vy` | `f32` | |
| `kind` | `str-rest` | what the actor's configuration calls it |

### `gameplay/projectile-end`

A projectile stopped: it hit a target or an obstacle, or ran out of range.

| Field | Type |
| --- | --- |
| `id` | `u32` |
| `x` | `f32` |
| `y` | `f32` |

## `area/*`

### `area/clear-flags`

Forgets every area's saved flags.

Empty payload, zero bytes.

### `area/save-slot`

Saves the game into a numbered slot.

| Field | Type | Meaning |
| --- | --- | --- |
| `slot` | `u32` | |
| `data` | `str-rest` | the owner's own |

### `area/load-slot`

Brings a saved slot back.

| Field | Type |
| --- | --- |
| `slot` | `u32` |

### `area/clear-slot`

Empties a slot.

| Field | Type |
| --- | --- |
| `slot` | `u32` |

### `area/slot-loaded`

A slot was brought back.

| Field | Type | Meaning |
| --- | --- | --- |
| `slot` | `u32` | |
| `x` | `f32` | where the followed entity was |
| `y` | `f32` | |
| `area` | `str` | |
| `data` | `str-rest` | |

### `area/slots`

The filled slots, at start and after each change.

| Field | Type | Meaning |
| --- | --- | --- |
| `list` | `str-rest` | a JSON array of {slot, area, title, data} |

### `area/load`

Loads an area by its folder name, unloading the current one first.

| Field | Type |
| --- | --- |
| `area` | `str-rest` |

### `area/unload`

Unloads the current area.

Empty payload, zero bytes.

### `area/loaded`

An area finished loading.

| Field | Type | Meaning |
| --- | --- | --- |
| `api` | `u32` | the area API major version the area was written for |
| `spawn_x`, `spawn_y` | `f32` each | where the player enters |
| `area` | `str-rest` | |

### `area/unloaded`

The current area was unloaded.

| Field | Type |
| --- | --- |
| `area` | `str-rest` |

### `area/spawn`

Area API: spawns one of the area's prefabs under a new name; a name already in use is refused.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | |
| `y` | `f32` | |
| `name` | `str` | |
| `prefab` | `str-rest` | the prefab, as the area file names it |

### `area/despawn`

Area API: removes a named entity of the area.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `area/reward`

Area API: grants the player a reward.

| Field | Type | Meaning |
| --- | --- | --- |
| `amount` | `u32` | |
| `kind` | `str-rest` | what, such as `coins` or `experience` |

### `area/transition`

Area API: asks the game to move the player to another area.

| Field | Type |
| --- | --- |
| `area` | `str-rest` |

### `area/interact`

Asks which interactable entity the player faces; the module answers with `area/interacted`.

| Field | Type | Meaning |
| --- | --- | --- |
| `x`, `y` | `f32` each | the player's position |
| `reach` | `f32` | |

### `area/interacted`

Area API: the player interacted with a named entity that declares `interact`.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `area/defeated`

Area API: a named entity with behaviours was defeated.

| Field | Type |
| --- | --- |
| `name` | `str` |
| `prefab` | `str-rest` |

### `area/entered`

Area API: the player entered a named trigger region.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `area/exited`

Area API: the player left a named trigger region.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

### `area/picked`

Area API: the player picked up a named pickup; its reward follows as `area/reward`.

| Field | Type |
| --- | --- |
| `name` | `str` |
| `prefab` | `str-rest` |

### `area/set-flag`

Area API: sets one of the current area's saved flags; an empty value clears it. Flags outlive the area and the session.

| Field | Type |
| --- | --- |
| `key` | `str` |
| `value` | `str-rest` |

### `area/flags`

Area API: the current area's saved flags, published when its script starts and after each change.

| Field | Type | Meaning |
| --- | --- | --- |
| `area` | `str` | |
| `flags` | `str-rest` | a JSON object from flag to value |

## `actions/*`

### `actions/bind`

Replaces every binding of the input part. A binding is a key name as `input/key-down` gives it, `pad:<button>`, or `axis:<axis>:+` / `axis:<axis>:-`.

| Field | Type | Meaning |
| --- | --- | --- |
| `bindings` | `str-rest` | a JSON object from action name to a list of bindings |

### `actions/capture`

Binds the next key, button, or stick direction pressed to an action, replacing its bindings; answered by `actions/bound`.

| Field | Type |
| --- | --- |
| `action` | `str-rest` |

### `actions/bound`

A capture finished: the action and the binding it now has.

| Field | Type |
| --- | --- |
| `action` | `str` |
| `binding` | `str-rest` |

### `actions/pressed`

An action started: one of its bindings went down while none was held.

| Field | Type |
| --- | --- |
| `action` | `str-rest` |

### `actions/released`

An action stopped: its last held binding went up.

| Field | Type |
| --- | --- |
| `action` | `str-rest` |

### `actions/axis`

A two-way action moved: a vector no longer than 1.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | right of 0, in -1..=1 |
| `y` | `f32` | down the screen, in -1..=1 |
| `action` | `str-rest` | |

### `actions/player`

Gives a local player a device and optionally bindings; its actions are published as p<number>:<action>.

| Field | Type | Meaning |
| --- | --- | --- |
| `player` | `u32` | from 1 |
| `config` | `str-rest` | JSON with device (keyboard, pad:<n>, any) and optional bindings; empty removes the player |

## `effects/*`

### `effects/fade`

Fades a full-screen colour to opacity `a` over `duration` seconds, above the scene and below game screens; `a = 0` fades it out.

| Field | Type | Meaning |
| --- | --- | --- |
| `r` | `u8` | |
| `g` | `u8` | |
| `b` | `u8` | |
| `a` | `u8` | the opacity to reach |
| `duration` | `f32` | seconds; `0` is immediate |

### `effects/particles`

A burst of square particles in world space, flying outward and fading over `life` seconds.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | |
| `y` | `f32` | |
| `count` | `u8` | |
| `speed` | `f32` | world pixels per second |
| `life` | `f32` | seconds |
| `size` | `f32` | world pixels |
| `r` | `u8` | |
| `g` | `u8` | |
| `b` | `u8` | |
| `a` | `u8` | starting opacity |

### `effects/play`

Starts or replaces an effect instance.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `str` | |
| `id` | `u32` | |
| `params` | `str-rest` | JSON parameters |

### `effects/stop`

Stops an effect instance by id.

| Field | Type |
| --- | --- |
| `id` | `u32` |

### `effects/script-effect`

The sender implements the effect of this name; effects calls it directly to start and advance each instance.

| Field | Type |
| --- | --- |
| `name` | `str-rest` |

## `audio/*`

### `audio/play-on`

Plays a loaded sound once on a mixer bus.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `volume` | `f32` | |
| `bus` | `str-rest` | sfx, voice, or music |

### `audio/play-at`

Plays a loaded sound from a place in the world, quieter with distance and panned.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `volume` | `f32` | |
| `x` | `f32` | |
| `y` | `f32` | |
| `range` | `f32` | world units |

### `audio/set-listener`

Where the world is heard from.

| Field | Type |
| --- | --- |
| `x` | `f32` |
| `y` | `f32` |

### `audio/set-bus`

Sets a mixer bus, remembered for the next start.

| Field | Type | Meaning |
| --- | --- | --- |
| `volume` | `f32` | 0 to 1 |
| `muted` | `bool` | |
| `bus` | `str-rest` | master, music, sfx, or voice |

### `audio/bus`

A mixer bus as it is: at start and after a change.

| Field | Type |
| --- | --- |
| `volume` | `f32` |
| `muted` | `bool` |
| `bus` | `str-rest` |

### `audio/duck`

Lowers the music for a while.

| Field | Type | Meaning |
| --- | --- | --- |
| `level` | `f32` | 0 to 1 |
| `seconds` | `f32` | |

### `audio/load-sound`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | sound id this clip is addressed by afterwards |
| `bytes` | `rest` | encoded audio |

### `audio/play-sound`, `audio/play-music`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | a previously loaded sound id |
| `volume` | `f32` | `0.0` to `1.0` |

### `audio/set-music-volume`

| Field | Type | Meaning |
| --- | --- | --- |
| `volume` | `f32` | `0.0` to `1.0` |

### `audio/stop-music`

Empty payload, zero bytes.

## `game-core/*`

### `game-core/entity-op`

One tagged union, the whole payload (ADR-023 — the operation set grows additively, so a decoder must expect tags it does not know).

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | spawn | spawn (below) |
| 1 | set-velocity | `entity_id`: `u32`; `vx`, `vy`: `f32` |
| 2 | despawn | `entity_id`: `u32` |
| 3 | set-color | `entity_id`: `u32`; `r`, `g`, `b`, `a`: `u8` |
| 4 | set-debug-hitboxes | `enabled`: `bool` |
| 5 | set-paused | `paused`: `bool` |
| 6 | set-camera-follow | `entity_id`: `u32`; `viewport_w`, `viewport_h`, `zoom`: `f32` |
| 7 | set-sprite | `entity_id`: `u32`; sprite presentation (below) |
| 8 | set-camera-smoothing | `responsiveness`: `f32` |
| 9 | reset | none |
| 10 | set-sprite-tint | `entity_id`: `u32`; `r`, `g`, `b`, `a`: `u8` |
| 11 | set-sprite-source | `entity_id`, `source_x`, `source_y`: `u32`; `pivot_x`, `pivot_y`: `f32` |
| 12 | shake-camera | `amplitude`, `duration`: `f32` |
| 13 | set-component | `entity_id`: `u32`; `name`: `str`; `json`: `str-rest` |
| 14 | remove-component | `entity_id`: `u32`; `name`: `str-rest` |
| 15 | clear-tilemap | none |
| 16 | remove-collider | `entity_id`: `u32` |
| 17 | set-position | `entity_id`: `u32`; `x`, `y`: `f32` |
| 18 | set-camera-zoom | `zoom`: `f32` — screen pixels per world unit |
| 19 | set-camera-bounds | `min_x`, `min_y`, `max_x`, `max_y`: `f32` |
| 20 | set-camera-look-ahead | `distance`: `f32` — world units shown ahead of a moving target |
| 21 | set-camera-view | `view`: `u8`; `entity_id`, `left`, `top`: `u32`; `width`: `u32` — 0 removes the view; `height`: `u32`; `zoom`: `f32` |

#### spawn

The fields of tag 0.

| Field | Type | Meaning |
| --- | --- | --- |
| `entity_id` | `u32` | |
| `x` | `f32` | |
| `y` | `f32` | |
| `has_sprite` | `bool` | whether the sprite fields are meaningful |
| `sprite_id` | `u32` | present regardless; zeroed when `has_sprite` is false |
| `frame_w` | `u32` | |
| `frame_h` | `u32` | |
| `frame_count` | `u32` | |
| `frame_duration` | `f32` | seconds per frame |
| `r`, `g`, `b`, `a` | `u8` each | square color, used when there is no sprite |
| `shape` | `u8` | `0` rect, `1` triangle |
| `collider_half_w` | `f32` | |
| `collider_half_h` | `f32` | |
| `body_kind` | `u8` | `0` dynamic, `1` kinematic, `2` frictionless, `3` fixed |
| `worlds` | `u8` | bit flags: `0b01` rapier2d, `0b10` retro |

The five sprite fields are **always present**, zero-filled when `has_sprite` is false, so the variant has one fixed length rather than two. An encoder must write the zeros; a decoder must read past them.

#### sprite presentation

The fields of tag 7 after `entity_id`.

| Field | Type | Meaning |
| --- | --- | --- |
| `sprite_id` | `u32` | |
| `frame_w` | `u32` | |
| `frame_h` | `u32` | |
| `frame_count` | `u32` | |
| `frame_duration` | `f32` | seconds per frame |
| `frames_per_row` | `u32` | |
| `draw_w` | `u32` | |
| `draw_h` | `u32` | |
| `looping` | `bool` | |
| `advance_while_stopped` | `bool` | |
| `flip_h` | `bool` | |
| `flip_v` | `bool` | |

### `game-core/entity-transform`

Authoritative position, published by game-core each frame (ADR-026).

| Field | Type |
| --- | --- |
| `entity_id` | `u32` |
| `x` | `f32` |
| `y` | `f32` |

### `game-core/collision`

| Field | Type |
| --- | --- |
| `entity_id_a` | `u32` |
| `entity_id_b` | `u32` |

### `game-core/load-tilemap`

| Field | Type | Meaning |
| --- | --- | --- |
| `tmx_bytes` | `blob` | a Tiled TMX document |
| `count` | `u16` | number of tileset images that follow |
| `images` | `count` × image | back to back |

#### image

One tileset image.

| Field | Type |
| --- | --- |
| `name` | `str` |
| `sprite_id` | `u32` |
| `png_bytes` | `blob` |

`tmx_bytes` is a `blob` rather than `rest` because the tileset images follow it.

## `web/*`

Published by the web module, not to it — panels are opened by a direct `send` to the `web` endpoint, below.

### `web/panel-opened`, `web/panel-closed`

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the extension that owns the panel |
| `panel` | `str-rest` | owner-local panel id |

### `web/panel-failed`

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the extension that owns the panel |
| `panel` | `str` | owner-local panel id |
| `reason` | `str-rest` | human-readable failure |

### `web/page-message`

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the extension that owns the panel |
| `panel` | `str` | owner-local panel id |
| `json` | `str-rest` | the page's message, as JSON text |

The JSON is not parsed by the engine. It is carried verbatim between the page and the owning extension.

## `instance/*`

Published by the instance module when a later launch of a single-instance application hands its arguments to the running one (ADR-035). The application's own startup arguments are never published here.

### `instance/launched`

| Field | Type | Meaning |
| --- | --- | --- |
| `cwd` | `str` | the launching process's working directory |
| `count` | `u16` | number of arguments that follow |
| `args` | `count` × `str` | the arguments, without the program name, in order |

## `tray/*`

The application's tray icon menu (ADR-052). Whoever owns the menu publishes `tray/menu`; the tray module shows it and publishes `tray/selected` when the user picks an entry. The icon is fixed when the module is built.

### `tray/menu`

| Field | Type | Meaning |
| --- | --- | --- |
| `tooltip` | `str` | shown when the pointer rests on the icon |
| `count` | `u16` | number of entries that follow |
| `items` | `count` × item | the entries, top to bottom; each message replaces the whole menu |

#### item

One menu entry.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | echoed by `tray/selected` |
| `label` | `str` | |
| `kind` | `u8` | 0 an action, 1 an entry with a check mark, 2 a separator, whose other fields are ignored |
| `checked` | `bool` | the check mark, for kind 1 |
| `enabled` | `bool` | a disabled entry is greyed and cannot be picked |

### `tray/selected`

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the picked entry's id |

## `window-manager/*`

The desktop's windows, monitors, global hotkeys, overlays, and popup menus, as the `window-manager` module reports and controls them (ADR-053). Ids are `u32`, and 0 means none. A request the desktop does not allow is ignored; the snapshot's capabilities say which.

### `window-manager/window-opened`

A window appeared, or came back from being minimized.

| Field | Type |
| --- | --- |
| `window` | window |

#### window

One top-level window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | stable while the window exists |
| `title` | `str` | |
| `class` | `str` | the program's window class, or app id on Wayland |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `monitor` | `u32` | the monitor holding most of it |
| `minimized` | `bool` | |
| `maximized` | `bool` | |

### `window-manager/window-closed`, `window-manager/window-focused`, `window-manager/window-minimized`

A window closed, took the focus, or was minimized.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |

### `window-manager/window-moved`

A window's position or size changed, for any reason.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |

### `window-manager/window-settled`

The frame a window took after a requested move, sent whether or not it matches: a window may refuse a size.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `requested_x` | `i32` | the frame it was asked to take: left edge, in screen pixels |
| `requested_y` | `i32` | top edge |
| `requested_w` | `i32` | width |
| `requested_h` | `i32` | height |

### `window-manager/window-maximized`

A window was maximized or restored from maximized.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `maximized` | `bool` | |

### `window-manager/drag-started`

The user started dragging or resizing a window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `cursor_x` | `i32` | the pointer, in screen pixels |
| `cursor_y` | `i32` | |

### `window-manager/dragging`, `window-manager/drag-ended`

A drag or resize in progress, at most once a frame, and its end.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `cursor_x` | `i32` | the pointer, in screen pixels |
| `cursor_y` | `i32` | |

### `window-manager/monitors-changed`

A monitor was connected, removed, moved, or rescaled.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | `u16` | number of monitors that follow |
| `monitors` | `count` × monitor | every monitor now |

#### monitor

One monitor.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `x` | `i32` | the whole monitor: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `work_x` | `i32` | the part panels and taskbars leave free |
| `work_y` | `i32` | |
| `work_w` | `i32` | |
| `work_h` | `i32` | |
| `corner_radius` | `i32` | how round the desktop draws window corners here, in pixels; 0 where square |

### `window-manager/hotkey-pressed`, `window-manager/overlay-clicked`

A registered hotkey was pressed, or an overlay's badge clicked.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the endpoint that registered it |
| `id` | `str` | the id it chose |

### `window-manager/menu-chosen`

A popup menu closed.

| Field | Type | Meaning |
| --- | --- | --- |
| `owner` | `str` | the endpoint that opened it |
| `id` | `str` | the id it gave the menu |
| `chosen` | `bool` | false when the menu was dismissed |
| `item` | `u32` | the picked entry's id; 0 when dismissed |

### `window-manager/focus`, `window-manager/minimize`, `window-manager/restore`

Gives a window the focus, bringing it to the front; minimizes it; or shows it at its normal size without the focus.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |

### `window-manager/move`

Moves and resizes a window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | the window |
| `x` | `i32` | the frame to give it: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `raise` | `bool` | also bring it to the front |
| `delay` | `u32` | milliseconds to wait first; 0 moves it at once |

### `window-manager/trace`

Turns the module's trace file on or off for the sender; it records what it sees and does while any sender has it on.

| Field | Type |
| --- | --- |
| `on` | `bool` |

### `window-manager/register-hotkey`

Registers a global hotkey for the sender, or replaces its keys.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's name for it |
| `keys` | `str` | such as alt+shift+left or capslock |

### `window-manager/unregister-hotkey`, `window-manager/clear-overlay`

Removes one of the sender's hotkeys or overlays.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's id for it |

### `window-manager/set-overlay`

Draws or replaces one of the sender's overlays: a border, optionally filled, or a round badge, above the windows, taking no input but a badge's click.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's id for it |
| `x` | `i32` | where; a height of 0 draws a horizontal line: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `color` | `str` | #rrggbb |
| `width` | `i32` | border thickness in pixels |
| `fill` | `f32` | opacity of a fill inside the border, 0 to 1; 0 draws none |
| `radius` | `i32` | corner radius of the border's inner edge; 0 is square |
| `badge` | `str` | text in a filled circle that takes clicks; empty draws a border |
| `attach` | `u32` | the window it sits just above, so windows in front of it cover it too; 0 floats it above every window |
| `fade_in` | `u32` | fades a new border in over this many milliseconds; 0 shows it at once |

### `window-manager/menu`

Opens a popup menu for the sender at a screen position.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `str` | the sender's id for it |
| `at_x` | `i32` | where its top-left corner goes |
| `at_y` | `i32` | |
| `accent` | `str` | #rrggbb marking the checked entry and the one under the pointer; empty for the desktop's own |
| `count` | `u16` | number of entries that follow |
| `items` | `count` × item | the entries, top to bottom |

#### item

One menu entry.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | echoed by window-manager/menu-chosen |
| `label` | `str` | |
| `checked` | `bool` | marked as the current choice |
| `window` | `u32` | the window it stands for, whose icon and program it shows; 0 for none |

### `window-manager/snapshot`

The reply to a direct send to the `window-manager` endpoint with an empty payload: everything at once, for a guest starting up. Never published.

| Field | Type | Meaning |
| --- | --- | --- |
| `list` | `bool` | capability: reports windows |
| `move_windows` | `bool` | capability: moves and resizes windows |
| `focus` | `bool` | capability: gives a window the focus |
| `minimize` | `bool` | capability: minimizes and restores |
| `hotkeys` | `bool` | capability: global hotkeys |
| `overlays` | `bool` | capability: overlays |
| `menus` | `bool` | capability: popup menus |
| `platform` | `str` | the backend, such as windows, x11, kde, or cosmic; none with every capability off |
| `window_count` | `u16` | |
| `windows` | `window_count` × window | every top-level window |
| `monitor_count` | `u16` | |
| `monitors` | `monitor_count` × monitor | every monitor |
| `focused` | `u32` | the focused window; 0 for none |

#### window

One top-level window.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | stable while the window exists |
| `title` | `str` | |
| `class` | `str` | the program's window class, or app id on Wayland |
| `x` | `i32` | the frame: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `monitor` | `u32` | the monitor holding most of it |
| `minimized` | `bool` | |
| `maximized` | `bool` | |

#### monitor

One monitor.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `u32` | |
| `x` | `i32` | the whole monitor: left edge, in screen pixels |
| `y` | `i32` | top edge |
| `w` | `i32` | width |
| `h` | `i32` | height |
| `work_x` | `i32` | the part panels and taskbars leave free |
| `work_y` | `i32` | |
| `work_w` | `i32` | |
| `work_h` | `i32` | |
| `corner_radius` | `i32` | how round the desktop draws window corners here, in pixels; 0 where square |

## `os/*`

Desktop OS capabilities. Every completion is broadcast on os/reply with host-stamped requester and caller-chosen request_id; match both. The same completion is also sent on legacy os/result, whose IDs need application-wide coordination. Replies may arrive out of order. At most 16 requests run at once, with no queue; excess requests receive an actionable busy error. Shutdown suppresses late replies without waiting for native operations.

### `os/request`

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the result |
| `action` | `u8` | `0` read clipboard, `1` write clipboard, `2` open URL, `3` pick file, `4` pick folder, `5` open directory, `6` fetch URL |
| `value` | `str` | the action's argument: text to copy, a URL, a dialog title, or a directory; empty when it takes none |

### `os/result`

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | the request this answers |
| `accepted` | `bool` | whether the action produced an answer; a cancelled dialog is `false` with an empty `error` |
| `value` | `str` | the answer: clipboard text, a chosen path, or for a fetch `{content-type};base64,{data}` |
| `error` | `str` | why the action failed; empty unless it did |

### `os/reply`

| Field | Type | Meaning |
| --- | --- | --- |
| `requester` | `str` | host-stamped sender of the request; match this and request_id |
| `request_id` | `u32` | the request this answers |
| `accepted` | `bool` | whether the action produced an answer; a cancelled dialog is `false` with an empty `error` |
| `value` | `str` | the answer: clipboard text, a chosen path, or for a fetch `{content-type};base64,{data}` |
| `error` | `str` | why the action failed; empty unless it did |

## `install/*`

Request and result for the application's installation on this machine: placing it, keeping it updated, and registering it with the desktop (ADR-054). What is installed, where releases come from, and the names it registers under are fixed by whoever composed the engine; a request only chooses the action. Replies arrive in the order the work finishes, so `request_id` pairs each result with its request.

### `install/request`

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | chosen by the caller, echoed on the result |
| `action` | `u8` | `0` check, `1` stage, `2` install, `3` last-applied, `4` register, `5` unregister, `6` registration-status |

- **check** reads the release manifest and reports whether it is newer than the running version.
- **stage** downloads and verifies a newer release into its own version folder; the launcher starts it next time.
- **install** copies the running build into the install location — the "install this portable copy" action.
- **last-applied** reports the version that ran before this one, so an application can say it was just updated.
- **register** writes the application's desktop registration: its entry in the application list and, when configured, its folder action.
- **unregister** removes every part of it.
- **registration-status** reports whether every part is present.

### `install/result`

| Field | Type | Meaning |
| --- | --- | --- |
| `request_id` | `u32` | the request this answers |
| `tag` | `u8` | which variant follows, below |

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | available | `version`: `str-rest` — a newer release exists |
| 1 | up-to-date | none |
| 2 | staged | `version`: `str-rest` — staged for the next start |
| 3 | installed | `fresh`: `bool` — true when nothing was installed before, so the files went straight to the install location |
| 4 | last-applied | `has_previous`: `bool`; `previous`: `str`; `current`: `str-rest` |
| 5 | failed | `reason`: `str-rest` |
| 6 | registered | `registered`: `bool` — whether every part of the registration is now present |

`has_previous` is false on the first run of an installed application and on every run outside an install; `previous` is then empty. An application shows "updated" only when `has_previous` is true and `previous` differs from `current`.

## Direct-send endpoints

A direct `send` (ADR-010) names an endpoint rather than a topic, and completes within the call with a reply.

### `game-core`

Queries named entity components and world geometry.

| Field | Type | Meaning |
| --- | --- | --- |
| `query` | `str-rest` | JSON query object |

An entity query returns a JSON object of components; a component query returns a sorted JSON array of entity ids. Raycast, overlap_rect, overlap_circle and entities_in_radius query the world snapshot. See the game-core README for their parameters. Invalid requests return an object containing an error string.

### `persistence`, `persistence/save`

| Field | Type | Meaning |
| --- | --- | --- |
| `bytes` | `rest` | the whole state to keep, opaque to the engine |

- **Save** — publish to the topic `persistence/save` with the payload above. The sender's own name selects the slot; an extension cannot write another's.
- **Load** — `send` to `persistence` with an empty payload. The reply is the previously saved bytes, or empty if there is nothing saved.

An empty reply is not distinguishable from an empty saved state. That is deliberate: the caller's next move is the same either way.

### `files`

`send` to `files` with a path.

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | `str-rest` | relative to a directory the embedder granted |

The reply is the file's raw bytes, or empty.

Empty covers every failure — no such file, not a file, over the size limit, or a path that resolved outside the granted root — for the same reason as `persistence`. The extension is never told the root and cannot escape it.

### `web`

`send` to `web` with a tagged-union payload. Panels report back on `web/*`, above.

| Tag | Variant | Fields after the tag |
| ---: | --- | --- |
| 0 | open | `panel`: `str`; `source_kind`: `u8` — `0` inline HTML, `1` URL; `source`: `str-rest` — the HTML text or the URL, as `source_kind` says |
| 1 | close | `panel`: `str-rest` |
| 2 | navigate | `panel`: `str`; `url`: `str-rest` |
| 3 | send-json | `panel`: `str`; `json`: `str-rest` |

## Conformance

[vectors/](vectors/README.md) holds machine-readable test vectors: for each topic, a payload as hex and the field values it decodes to. An implementation is conformant when it decodes every vector to the stated values and re-encodes those values to the identical bytes.

The vectors are generated from `bones-messages` and checked against it by its own test suite, so they cannot drift from the engine. Check against the vectors rather than against this prose — the prose is here to be understood, the vectors to be executed.
