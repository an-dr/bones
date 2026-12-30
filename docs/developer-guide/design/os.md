# Desktop capabilities design

This page describes the `os` module, which does for a guest what the sandbox forbids: clipboard, browser, file dialogs, folders, and HTTPS requests. Using it is described in the [user guide](../../user-guide/app/os.md).

Decisions: [ADR-034](../architecture/adr/ADR-034-os-capabilities-are-an-optional-module-splittable-per-capability.md), [ADR-090](../architecture/adr/ADR-090-an-os-answer-goes-only-to-the-guest-that-asked.md).

## Purpose

A guest cannot reach the machine, and a desktop application's behaviour often lives in guests. The module is the trusted side: it holds the ability, and the guest asks. It is off by default because it brings a TLS library and dialogs, and because granting these abilities is the application's decision.

## Behaviour

Eight actions exist: read the clipboard, write it, open a URL in the browser, pick a file, pick a folder, ask where to save a file, open a folder in the file manager, and fetch a URL over HTTPS.

1. The caller publishes an id of its choice, an action, and a value on the topic of the ability: `os/clipboard`, `os/open`, `os/dialog`, or `os/fetch`. The payload is the same on all four; the topics are separate so that an application can grant one ability without the others. An action on the wrong topic does not decode and is ignored.
2. The module starts a thread for it, at most 16 at once.
3. When the work ends, the answer is published on `os/<name>/reply` with the caller's id. `<name>` is the sender the host stamped on the request, so a guest cannot ask in another's name.

Answers come in the order the work ends, not in the order of the requests: a dialog waits for a person. The id tells a caller which of its own requests was answered. A guest hears the topic under its name without a grant, and that of another guest only with one.

On shutdown the module stops accepting requests and drops later answers. It neither waits for running work nor cancels it.

## Interfaces

- Topics `os/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).
- The work sits behind a backend the application can replace: a kiosk refuses dialogs, a test answers from a list.

## Failure cases

| What fails                                      | What happens                                             |
| ----------------------------------------------- | -------------------------------------------------------- |
| A seventeenth request at once                   | An immediate error that names the limit and says to wait |
| The action fails, or the user closes the dialog | The answer says so                                       |
| A URL with a scheme the module does not trust   | It is refused, not handed to the system                  |
| The work's thread cannot start, or it panics    | The answer is an error, and the place is free again      |

## Limits

- A fetch is capped at 5 MiB and 10 seconds. It is for a manifest or a picture, not for a download; updates use the [deployment library](deployment.md).
- A grant to hear `os/*` includes the answers to every guest.
- The module is compiled as a whole: wanting only a file dialog brings the TLS library too.
