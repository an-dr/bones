# Building on bones

This product owns an application executable and launcher built on bones. Its optional WebAssembly extension communicates with native modules through the message bus. These rules are what an agent needs and cannot guess.

## The loop

- `bones-develop new <name>` starts a native app and launcher. `--kind game|egui|web` starts from a native game, widget screen, or web page with tests. `--extension` adds a WASM extension and headless checks to any kind; add it only when the product needs a sandbox or plugins.
- `bones-develop run` builds the application and starts it with devtools. It watches nothing: run it again after a change in `app/`. After a change in a guest, `bones-develop build --extension` replaces it in the running application.
- `bones-develop build` packages the app, launcher, and optional extension in `dist/`.
- `cargo test` runs the project's tests. With a guest, `checks/` uses `bones_engine::test`; `App::request(payload)` makes a direct send to the guest and returns its reply.
- While the application runs, `bones-develop app pause`, `step <n>`, `press <key> --frames <n>`, `type <text>`, `click <x> <y>`, `messages`, `logs`, and `screenshot --out <file>.png` each do one thing to it; they build and start nothing. `bones-develop run --offscreen` runs it without a window. With a guest, `bones-engine`'s `test-render` feature gives `App::rendered` and `screenshot()`, which do the same inside a check, and `pixel(x, y)` reads the result.
- `bones-develop doctor` names anything missing on the machine and how to fix it.
- The `bones` MCP server (`bones-develop mcp`, registered by `.mcp.json`) lets you launch the engine, send input, step frames, and read messages, logs, the frame as text, and a screenshot.

A change is done when `cargo test` passes and includes a meaningful check for the behaviour you added. For visible changes, drive the affected states through MCP or the app, capture screenshots, and inspect them. With a guest, compare draw commands in headless checks; look at pixels when the question is how it looks. When the tools cannot reach or capture a state, report that gap and recommend it upstream (rule 13).

## Rules

Edit `app/src/app.rs` to compose native modules and choose whether to enable the WASM- and Lua-based extension subsystem. The generated `app/src/main.rs` owns installation identity and release configuration; `launcher/` is the stable entry point. The rules below apply when the product has a WASM guest in `extension/`.

1. **Look the contract up.** The MCP `topics` tool lists every core topic and its payload. The `bones-engine-messages` crate carries the same as `wit/wire-format.json`, and as prose in `wit/docs/wire-format.md`. Do not guess a topic name or a field order.
2. **Use the typed calls.** `bus::publish(&message)`, `bus::subscribe::<Message>()`, and `Inbound::decode(&topic, &payload)` take the topic from the type. Use the raw `publish` and `subscribe` imports only for your own topics or a prefix pattern such as `web/*`. The Rust structs group some wire fields: `r`, `g`, `b`, `a` are one `color: (u8, u8, u8, u8)`, `align` is a `TextAlign`, and string fields borrow as `&str`. `bus::load_state` and `bus::read_file` return `Result<Vec<u8>, SendError>`.
3. **Subscribe in `init`.** Nothing is delivered until you subscribe, and `init` is the only place subscriptions are made. Key names are SDL's (`A`, `Left`, `Space`, `Return`); `wit/docs/wire-format.md` lists the common ones under `input/key-down`.
4. **Draw the whole frame every tick.** The renderer keeps each sender's most recent batch of `gfx/*` commands. Publish `gfx/clear` and every draw in `on_tick`; whatever you stop publishing stays on screen.
5. **An empty topic is a direct `send`.** In `on_message` it has a sender and a payload but no topic, and the `Some(bytes)` you return is the reply. A published message has a topic, and your return value is ignored.
6. **Your extension's name is its `.wasm` file stem.** It shares one namespace with the application's native endpoints: `renderer`, `ui`, `web`, `audio`, `game-core`, `persistence`, `files`, `os`, `deployment`, `instance`, `ai`, `devtools`, and `extension-manager`. Do not reuse one, and do not use `engine`, the sender name lifecycle events are trusted by.
7. **Stay inside the budgets.** By default an extension may publish and receive 1024 messages per frame each. Going over quarantines it, and the log names the limit. The application may change it with `.extension_budget(...)` in `app/src/app.rs`.
8. **There is no OS in the sandbox.** No files, network, clipboard, or threads. Save state with `bus::save_state` and load it with `bus::load_state`. Read granted files with `bus::read_file`. Clipboard, browser, dialogs, and HTTPS go through `os/request` when the application enables the `os` module. Subscribe to `os/reply` and match both `requester` (your extension name) and `request_id`; ignore the duplicate legacy `os/result`. On a busy error, wait for outstanding work to complete before retrying.
9. **Read the warnings.** The engine reports a malformed core payload, a topic nobody subscribes to, a subscription to a topic that is not a core one but nearly is (with the core topic you probably meant), a refused permission, and the cause of a quarantine. Each comes once per extension and topic, under your extension's name, in `logs` and the terminal. Make your checks fail on them: assert `app.is_running()` and that `app.logs()` holds no `WARN` or `ERROR` line.
10. **Keep the pins matched.** The extension depends on `bones-engine-messages` with its `guest` feature at the ABI version matching the app's `bones-engine` version (exact `=` for pre-releases). A web product enables the kernel's `web` feature and composes `.web()` in `app/src/app.rs`.
11. **Prefer the local checkout's plugin when not using crates.io.** If the product depends on a local bones checkout (`path = "..."` or `[patch.crates-io]`), ignore any globally installed `bones-user` plugin and read `apps/bones-engine-develop/bones-user/` (and `docs/user-guide/`) from that local bones checkout instead.
12. **Persist before reload.** Save state during normal operation when replacement `init` needs it. Replacement init runs before the old instance's `shutdown`, so shutdown-only persistence cannot initialise that replacement.
13. **Recommend reusable improvements upstream.** When a feature or fix would help other bones products, recommend contributing it to bones and describe the reusable behavior. Keep product-specific behavior in the extension.
