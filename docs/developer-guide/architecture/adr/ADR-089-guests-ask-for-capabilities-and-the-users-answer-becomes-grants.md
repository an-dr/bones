# ADR-089: Guests ask for capabilities, and the user's answer becomes grants

Supersedes [ADR-050](archived/ADR-050-guests-request-capabilities-and-the-user-grants-them.md).

## Problem

A guest may do only what its application grants ([ADR-091](ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md)). An application that loads guests other people wrote, such as plugins a user installs, cannot know what to grant: only the user knows whom they trust with what. Every such application would write the same request, prompt, and storage.

## Decision

- **The composition root declares capabilities:** an id, a sentence the user reads, and the permissions a guest gets with it.
- **A guest's manifest requests capability ids.** The request asks; it grants nothing.
- **`consent` asks the user and remembers the answer** for each guest and request. An unchanged request keeps its answer, a changed one asks again.
- **The answer becomes grants:** the permissions of every capability the user allowed, and none while the guest waits. The composition root joins them to what every guest gets and hands the result to the host.
- **A guest's manifest also declares its settings,** with defaults, and the library lays the user's stored values over them.
- **It is a library without a bus module,** behind the feature `consent`, and names no guest runtime.

## Rationale

- The manifest asks and the user decides, so the limit is still set by the composition root, on the user's behalf.
- A capability nobody declared cannot be asked for, and a module added later is closed to every guest until a capability names it.

## Rejected alternatives

- **Trusting every guest.** A downloaded plugin could do anything.
- **Granting what the manifest lists.** It catches mistakes, not malice.
- **A bus module that answers requests.** The prompt and its storage belong to the application's window, and no guest may reach them.
- **Consent written by each application.** Every application with plugins would repeat it.
