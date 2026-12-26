# Devtools

An opt-in local HTTP channel for driving a running application from outside it: post messages, read the bus traffic they caused, pause and step, take screenshots. Reached through `bones-engine`'s `devtools` feature with `.devtools_from_env(variable)`.

**Using it:** [Devtools](../../../../../docs/user-guide/tools/devtools.md) in the user guide: the routes and what to do with them.

## Working on it

The channel is unauthenticated, so its guards are the security boundary; keep each of them when changing it:

- It listens only when the composition's environment variable holds a port number at startup; otherwise it subscribes to nothing and opens no socket.
- It binds `127.0.0.1` only.
- A request with an `Origin` or `Sec-Fetch-Site` header, or a `Host` other than `localhost` or `127.0.0.1`, is dropped unanswered, against form posts from web pages and DNS rebinding.
- `Devtools::redacting(predicate)` records a matching envelope by topic, sender, and length only.
- Nothing shipped sets the variable.

The recording keeps the last 500 envelopes, the frame tick once a second, and no `core/phase`. `/logs` reads the lines `Kernel::devtools_from_env` taps from the composition's logger. A composition that builds the module itself gets `Devtools` and `LogHistory` from `bones_engine::devtools`.

### How a screenshot is taken

`/screenshot` returns what the renderer drew: every `gfx/*` layer and the egui widgets above it. It works everywhere, an offscreen window included, but web panels are not in it: they are child windows the renderer never draws.

`/screenshot?scope=window` returns the whole window as it is shown, web panels included. The renderer reads it back from the system once the frame is on screen:

- **Windows** — `PrintWindow` with full-content rendering, which includes WebView2.
- **X11** — `GetImage` on the window. Under a Wayland session, web panels put the window on X11 through Xwayland, so the same path reads it.
- **Native Wayland** — the window holds nothing but the canvas, since web panels need X11, so the canvas is the window image.

The window must be visible: an offscreen engine cannot have web panels at all. Where the window cannot be read, the canvas is returned instead, and the log says why. The `X-Bones-Capture-Scope` header says which one the image shows, `canvas` or `window`.

Run `cargo test -p bones-engine --features devtools --lib modules::devtools`.
