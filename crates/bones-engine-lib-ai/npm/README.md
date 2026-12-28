# `@bones-engine/lib-ai`

Portable WebAssembly build of [`bones-engine-lib-ai`](../README.md) with TypeScript definitions generated directly from its WIT contract ([ADR-071](../../../docs/developer-guide/architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md)). Zero runtime npm dependencies.

## Usage

```ts
import { createLibAi } from "@bones-engine/lib-ai";

const ai = await createLibAi();
const response = ai.perform(
  {
    plugins: ["/path/to/my-plugin"],
    workspace: "/path/to/workspace",
  },
  {
    tag: "install",
    val: {
      plugins: ["my-plugin"],
      targets: [{ tag: "tool", val: "claude" }, { tag: "workspace" }],
      method: "copy",
      overwriteEdited: false,
    },
  },
);

if (response.tag === "error") {
  throw new Error(response.val);
}
if (response.tag === "changed") {
  for (const outcome of response.val) {
    if (outcome.error) {
      console.error(outcome.plugin, outcome.error);
    }
  }
}
```

- **Default Node host**: `createLibAi()` uses `createNodeHost()` backed by `node:fs`, `node:os`, and `node:path`, supporting Windows junctions and POSIX symlinks.
- **Disabling folder links**: pass `{ allowLinks: false }` to reject `method: "link"` without touching any existing copy; the unsupported reason is returned in that target's `outcome.error` field while `method: "copy"` continues to work.
- **Error handling**:
  - `perform` returns top-level failures as `{ tag: "error", val: string }` and per-target failures in `outcome.error` (it does not throw for domain errors).
  - `readSections`, `setSection`, and `removeSection` throw on failure with the error message.
  - A custom `Host` must throw plain `{ kind, message }` objects matching `HostError` (for example `{ kind: "not-found", message: "..." }` when a file is missing), never raw `Error` instances without a `kind` payload, so the WIT boundary maps `not-found` and `unsupported` cleanly instead of aborting as an uncaught trap.
- **Custom host**: pass `{ host }` implementing the `Host` interface to run without touching the local filesystem.

## Building and testing from source

Requires Rust with the `wasm32-wasip2` target and Node.js 22+:

```sh
npm ci
npm run build
npm test
npm run typecheck
```
