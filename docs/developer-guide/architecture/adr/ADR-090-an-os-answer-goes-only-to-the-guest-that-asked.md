# ADR-090: An OS answer goes only to the guest that asked

Supersedes [ADR-045](archived/ADR-045-os-replies-identify-the-caller-and-outstanding-work-is-bounded.md).

## Problem

An answer of the `os` module can hold clipboard text, a path, or a fetched page. ADR-045 broadcast every answer on one topic with the name of the caller in it, so each guest that was allowed to hear its own answers also read those of all others. A permission to use the clipboard was a permission to read what another guest copied.

## Decision

- The answer to a request is published on `os/<name>/reply`, where `<name>` is the sender the host stamped on the request.
- A guest hears the topic under its own name without a grant. Hearing that of another guest needs one.
- The payload does not repeat the name. A caller matches the answer to its request by the id alone, and ids need to be unique only within one caller.
- There is no topic that carries the answers of everyone.
- At most 16 requests run at once, with no queue. One above that is answered at once with an error that says to wait.
- Shutdown refuses new requests and drops later answers, and does not wait for running work.

## Rationale

Widget events already reach a guest on a topic with its name, and the permission check already knows which topics are a guest's own. The same rule gives confidentiality without a new mechanism. The bound on running work keeps blocked dialogs from piling up, and native calls cannot be cancelled safely at shutdown.

## Rejected alternatives

- Keeping the broadcast and telling guests to compare the name: it protects against mistakes, not against a guest that wants to read.
- Answering with a direct send: it arrives without a topic, so a guest could not tell an answer from any other send.
- Keeping the shared topic beside the new one for older guests: guests built for bones 6 are refused at load, so nobody would need it, and it would keep the leak.
