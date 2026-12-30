# ADR-050: Guests request capabilities and the user grants them

Superseded by [ADR-089](../ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md).

## Problem

ADR-042 lets the composition root deny a guest topics and endpoints, and rejects a manifest that grants its own permissions, because a guard the guarded code writes guards nothing. An application that loads guests other people wrote, such as user-installed plugins, still has to decide each guest's deny-list, and only the user knows which guests they trust with what. Every such application would write the same request, prompt, and storage code.

## Decision

- **The composition root declares capabilities**: an id, a sentence the user reads, and the bus patterns it covers.
- **A guest's manifest requests capability ids.** The request asks; it grants nothing.
- **`bones-kernel-consent` asks the user and remembers the answer** per guest and request. An unchanged request keeps its answer; a changed one asks again. A guest waiting for an answer is denied every capability.
- **The answer becomes an ADR-042 deny-list**: the patterns of every capability not granted, which the composition root hands to the guest host. Hosts, the bus, and the ABI are unchanged.
- **A guest's manifest also declares its settings** (number, choice, colour, hotkey, and the like) with defaults, and the library merges the user's stored values over them for the host to hand the guest.
- **A kernel library, not a module**, behind the `consent` feature. It depends on `bones-messages` only, to build the prompt as a widget subtree; that vocabulary is the one **bones** crate a kernel library may use.

## Rationale

The manifest asks and the user decides, so the guard is still set by the composition root, on the user's behalf, and ADR-042's rule holds. The library names no guest runtime, so the WASM host and the Lua host (ADR-051) share it.

## Rejected alternatives

- **Full trust for every guest**: a downloaded plugin could do anything.
- **Enforcing the manifest without asking**: catches mistakes, not malice.
- **A bus module answering consent requests**: the prompt and its storage belong to the application's own window, and a guest must never reach them.
- **Consent inside each application**: every application loading plugins repeats it.
