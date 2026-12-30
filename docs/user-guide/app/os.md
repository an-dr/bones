# Desktop capabilities

This page shows how an extension uses the clipboard, the browser, file and folder dialogs, the file manager, and the network. It cannot reach them itself, so it asks over the bus, and the `os` module does the work.

**Kernel feature:** `os` · **Builder:** `.os()`

## The idea

The sandbox that makes an extension safe also cuts it off from the desktop. The `os` module is the trusted side of that split: it holds the capability, the extension asks for it on the topic of that capability, and the answer comes back on `os/<name>/reply`, a topic with the extension's own name.

```mermaid
flowchart LR
    guest["extension"] -- "request" --> os["os module"]
    os -- "dialog" --> desktop["desktop"]
    os -- "answer" --> guest
```

Two things follow from how it works:

- **Answers arrive out of order.** A dialog waits for the user and a fetch for the network, so each request runs off the frame thread and is answered when it finishes. Match replies by your own request id.
- **An answer reaches only the one who asked.** The host stamps the name on the request, so no other extension hears the answer, and ids need to be unique only among your own requests.

Giving these abilities away is the application's decision: the module is off unless compiled in and composed, and an extension reaches it only with a [grant](../extensions/permissions.md), one for each ability it asks for. Hearing its own answers needs none.

## Try it

Ask for a file from a Rust extension, then read the answer:

<!-- generated: snippet examples/guide/guest/src/os.rs#ask -->

```rust
use bones_engine_messages::os::{DialogAction, DialogRequest, Reply};

bus::subscribe::<Reply>();
bus::publish(&DialogRequest {
    request_id: 7,
    action: DialogAction::PickFile,
    value: "Open a level",
});

// in on_message, for os/<name>/reply:
if let Ok(reply) = Reply::decode(payload) {
    if reply.request_id == 7 && reply.accepted {
        let path = reply.value; // the chosen file
    }
}
```

<!-- /generated -->

`bus::subscribe::<Reply>()` subscribes to `os/<name>/reply`, where `<name>` is the file name of the `.wasm` without the ending. In another language, or in Lua, put the name into the topic yourself. A native module does the same with `os::reply_topic(name)`.

A cancelled dialog answers with `accepted: false` and no error.

## How to

### Read or write the clipboard

A `ClipboardRequest` with `ClipboardAction::Read` answers the clipboard's text; `ClipboardAction::Write` replaces it with `value`.

### Open a link

An `OpenRequest` with `OpenAction::Url` opens `value` in the user's browser. The host refuses schemes it does not trust.

### Fetch over HTTPS

A `FetchRequest` with `FetchAction::Url` fetches `value` and answers its body in the reply's `value` as `<content type>;base64,<data>`: put `data:` in front, and it is an address a web page can show. A body above 5 MiB, or an answer that takes longer than 10 seconds, is a failure.

### Ask where to save

`DialogAction::SaveFile` opens the save dialog with `value` as the suggested file name and answers the chosen path. The dialog asks before the user picks an existing file, and it writes nothing: whoever has access to the path does.

```rust
bus::publish(&DialogRequest {
    request_id: 8,
    action: DialogAction::SaveFile,
    value: "notes.md",
});
```

### Show a folder

`DialogAction::PickFolder` asks the user for a folder; `OpenAction::Directory` reveals a folder in the file manager.

## Reference

| Topic          | Action                     | `value` in the request  | `value` in the reply |
| -------------- | -------------------------- | ----------------------- | -------------------- |
| `os/clipboard` | `ClipboardAction::Read`    | ignored                 | the clipboard's text |
| `os/clipboard` | `ClipboardAction::Write`   | the text                | —                    |
| `os/open`      | `OpenAction::Url`          | the URL                 | —                    |
| `os/dialog`    | `DialogAction::PickFile`   | the dialog's title      | the chosen path      |
| `os/dialog`    | `DialogAction::PickFolder` | the dialog's title      | the chosen path      |
| `os/dialog`    | `DialogAction::SaveFile`   | the suggested file name | the chosen path      |
| `os/open`      | `OpenAction::Directory`    | the folder              | —                    |
| `os/fetch`     | `FetchAction::Url`         | the HTTPS URL           | the encoded body     |

<!-- generated: topics os/ -->

| Topic          | Fields                                     | What it does                                                                                                                        |
| -------------- | ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------- |
| `os/clipboard` | `request_id`, `action`, `value`            | Asks the os module to read or replace the text on the clipboard; answered on `os/<name>/reply` with the same id.                    |
| `os/open`      | `request_id`, `action`, `value`            | Asks the os module to open a URL in the browser or a directory in the file manager; answered on `os/<name>/reply` with the same id. |
| `os/dialog`    | `request_id`, `action`, `value`            | Asks the os module to let the user choose in a dialog; answered on `os/<name>/reply` with the same id.                              |
| `os/fetch`     | `request_id`, `action`, `value`            | Asks the os module to fetch a URL over HTTPS; answered on `os/<name>/reply` with the same id.                                       |
| `os/reply`     | `request_id`, `accepted`, `value`, `error` | Published by the os module: the answer to a request, on the topic of the one who asked, `os/<name>/reply`.                          |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->


## Limits

- At most 16 requests run at once across all callers; one above that is answered at once with an error saying to wait.
- Requests still running at shutdown are not answered.

## Go deeper

- [Design: desktop capabilities](../../developer-guide/design/os.md) — correlation, outstanding work, the backend seam.
- Decisions: [ADR-034](../../developer-guide/architecture/adr/ADR-034-os-capabilities-are-an-optional-module-splittable-per-capability.md), [ADR-090](../../developer-guide/architecture/adr/ADR-090-an-os-answer-goes-only-to-the-guest-that-asked.md).
- [The module](../../../crates/bones-engine/src/modules/os/README.md) — working on the module.
