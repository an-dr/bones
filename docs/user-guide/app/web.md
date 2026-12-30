# Web panels

This page shows how to put an HTML page inside your window, in the system's own web view, and exchange data with it. It suits an interface that is easier to build with web technology, such as a rich editor or a chart, while the logic stays in your module or extension.

**Kernel feature:** `web` · **Builder:** `.window(...).web()` · **Example:** [dashboard-demo](../../../examples/extensions/dashboard-demo/README.md), [walkthrough](../extensions/web-app.md)

## The idea

A **panel** is a web page owned by one module or extension. The owner opens it, sends it JSON, and receives JSON back; the page never reaches the bus itself:

```mermaid
flowchart LR
    owner["your code"] -- "commands" --> web["web module"]
    web --> page["page (JS)"]
    page -- "postMessage" --> web
    web -- "web/page-message" --> owner
```

That boundary is the point: the page is a view, and your code decides what it may see and do. If the owner stops or faults, its panels close.

Panels are OS web views (WebView2 on Windows, WebKitGTK on Linux) placed over the window's content and following its size.

## Try it

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo xtask example dashboard-demo
examples/extensions/dashboard-demo/dist/extension-host
```

A dashboard page shows numbers another extension publishes, and asks for history when you click. The extension opens its page in `init`:

<!-- generated: snippet examples/guide/guest/src/web.rs#open -->

```rust
use bones_engine_messages::guest::bindings::bones::extension::host_api::subscribe;
use bones_engine_messages::web::{Command, OpenPanel, PanelSource};

subscribe("web/*"); // every web/* event, a prefix pattern
let opened = bus::web(&Command::Open(OpenPanel {
    panel: "main",
    source: PanelSource::Html(PAGE),
}));
if opened.is_err() {
    // the application was composed without web panels
}
```

<!-- /generated -->

and the page talks back with `window.ipc.postMessage` and listens for `bones-message` events:

```js
const post = value => window.ipc.postMessage(JSON.stringify(value));
window.addEventListener("bones-message", event => {
  const message = JSON.parse(event.detail);
  // update the page from message
});
post({ready: true});
```

The [walkthrough](../extensions/web-app.md) follows a request from the page to another extension and back.

## How to

### Send data to the page

`Command::SendJson(SendJson { panel, json })` delivers the JSON to the page as a `bones-message` event. Wait for the page to say it is ready before the first send.

### Hear the page

Subscribe to `web/page-message`. Each message names the owner and the panel, because bus topics are broadcast: check both before acting.

### Load a URL instead of inline HTML

`PanelSource::Url(...)` navigates to an address; `Command::Navigate` moves an open panel. An inline `Html` page is served from a real origin, so local storage and other same-origin features work.

### Drive the page from a test

With [devtools](../tools/devtools.md) on, `POST /page-message?owner=<owner>&panel=<panel>` publishes JSON exactly as the page would, and `GET /screenshot?scope=window` captures the window with its panels.

## Reference

<!-- generated: topics web/ web -->

| Topic                                  | Fields                                        | What it does                                                                                                                                                                       |
| -------------------------------------- | --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `web/panel-opened`, `web/panel-closed` | `owner`, `panel`                              | Published by the web module when one of the owner's panels is ready, or has closed.                                                                                                |
| `web/panel-failed`                     | `owner`, `panel`, `reason`                    | Published by the web module when opening or operating one of the owner's panels failed.                                                                                            |
| `web/page-message`                     | `owner`, `panel`, `json`                      | Published by the web module with JSON a panel's page posted to its owner.                                                                                                          |
| `web`                                  | then one of: open, close, navigate, send-json | Commands to the web module, by direct send with a tagged-union payload: open, close, or navigate one of the sender's panels, or send its page JSON. Panels report back on `web/*`. |
| `web/reply`                            | none                                          | The reply of `web`: it carries nothing, and a failure is published on `web/panel-failed`.                                                                                          |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

Opening sends directly to the `web` endpoint, so a kernel built without web panels answers `UnknownEndpoint` at once instead of dropping the request.

## Limits

- Linux needs WebKitGTK 4.1 and GTK 3; panels use X11, through Xwayland in a Wayland session.
- A panel always covers the whole window and follows its size. To show several things, put them on one page.
- An offscreen window cannot have panels, and canvas screenshots do not include them.
- A panel opened while the frame thread is busy stays blank until the work ends.

## Go deeper

- [Design: presentation](../../developer-guide/design/presentation.md#web-panels) — panel lifecycle, the page bridge, the backend seam.
- Decision: [ADR-006](../../developer-guide/architecture/adr/ADR-006-wry-web-panels.md).
- [The module](../../../crates/bones-engine/src/modules/web/README.md) — working on web panels.
