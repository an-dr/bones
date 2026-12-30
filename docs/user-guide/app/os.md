# Desktop capabilities

This page shows how an extension uses the clipboard, the browser, file and folder dialogs, the file manager, and the network. It cannot reach them itself, so it asks over the bus, and the `os` module does the work.

**Kernel feature:** `os` · **Builder:** `.os()`

## The idea

The sandbox that makes an extension safe also cuts it off from the desktop. The `os` module is the trusted side of that split: it holds the capability, the extension asks for it on the topic of that capability, and the answer comes back on `os/<name>/reply`, a topic with the extension's own name.

```mermaid
flowchart LR
    guest["extension"] -- "request" --> os["os module"]
    os -- "dialog" --> desktop["desktop"]
    os -- "os/reply" --> guest
```

Two things follow from how it works:

- **Answers arrive out of order.** A dialog waits for the user and a fetch for the network, so each request runs off the frame thread and is answered when it finishes. Match replies by your own request id.
- **Replies are broadcast.** Each names the requester the host stamped on the request; check that it is you before matching the id.

Granting these capabilities is the application's decision: the module is off unless compiled in and composed, and a [deny-list](../extensions/permissions.md) can keep any extension away from `os/*`.

## Try it

Ask for a file from a Rust extension, then pick its reply out of the broadcast:

<!-- generated: snippet examples/guide/guest/src/os.rs#ask -->

```rust
use bones_engine_messages::os::{DialogAction, DialogRequest, Reply};

bus::subscribe::<Reply>();
bus::publish(&DialogRequest {
    request_id: 7,
    action: DialogAction::PickFile,
    value: "Open a level",
});

// in on_message, for os/reply:
if let Ok(reply) = Reply::decode(payload) {
    if reply.requester == MY_NAME && reply.request_id == 7 && reply.accepted {
        let path = reply.value; // the chosen file
    }
}
```

<!-- /generated -->

A cancelled dialog answers with `accepted: false` and no error.

## How to

### Read or write the clipboard

A `ClipboardRequest` with `ClipboardAction::Read` answers the clipboard's text; `ClipboardAction::Write` replaces it with `value`.

### Open a link

An `OpenRequest` with `OpenAction::Url` opens `value` in the user's browser. The host refuses schemes it does not trust.

### Fetch over HTTPS

A `FetchRequest` with `FetchAction::Url` fetches `value` and answers its body in the reply's `value` as `<content type>;base64,<data>`: put `data:` in front, and it is an address a web page can show. A body above 5 MiB, or an answer that takes longer than 10 seconds, is a failure.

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

| Topic          | Fields                                                  | What it does                                                                                                                 |
| -------------- | ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `os/clipboard` | `request_id`, `action`, `value`                         | Asks the os module to read or replace the text on the clipboard; answered on `os/reply` with the same id.                    |
| `os/open`      | `request_id`, `action`, `value`                         | Asks the os module to open a URL in the browser or a directory in the file manager; answered on `os/reply` with the same id. |
| `os/dialog`    | `request_id`, `action`, `value`                         | Asks the os module to let the user choose in a dialog; answered on `os/reply` with the same id.                              |
| `os/fetch`     | `request_id`, `action`, `value`                         | Asks the os module to fetch a URL over HTTPS; answered on `os/reply` with the same id.                                       |
| `os/result`    | `request_id`, `accepted`, `value`, `error`              | The answer without the requester, kept for older callers; use `os/reply`.                                                    |
| `os/reply`     | `requester`, `request_id`, `accepted`, `value`, `error` | Published by the os module: the answer to a request, naming who asked and its id.                                            |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->


## Limits

- At most 16 requests run at once across all callers; one above that is answered at once with an error saying to wait.
- Requests still running at shutdown are not answered.

## Go deeper

- [Design: desktop capabilities](../../developer-guide/design/os.md) — correlation, outstanding work, the backend seam.
- Decisions: [ADR-034](../../developer-guide/architecture/adr/ADR-034-os-capabilities-are-an-optional-module-splittable-per-capability.md), [ADR-045](../../developer-guide/architecture/adr/ADR-045-os-replies-identify-the-caller-and-outstanding-work-is-bounded.md).
- [The module](../../../crates/bones-engine/src/modules/os/README.md) — working on the module.
