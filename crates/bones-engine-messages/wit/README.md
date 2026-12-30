# wit

The extension ABI — the one contract between the native core and every WASM extension, in any language (ADR-001). It has two halves, and an author outside Rust needs both. They are not equally WASM-specific:

- `extension.wit` matters only to an engine built with the opt-in `wasm` module, which hosts extensions ([ADR-081](../../../docs/developer-guide/architecture/adr/ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md)).
- `wire-format.json` is the format of every message on the bus. Native modules exchange exactly these bytes too; an extension is just one more party that has to produce them without sharing the Rust codec.

[`extension.wit`](extension.wit) declares **the calls**:

- **`host-api`** — what an extension may call: `log`, `subscribe`, `publish`, `send`, `name`, `request-exit`, and display queries.
- **`world extension`** — what an extension must export: `init`, `shutdown`, `on-tick`, `on-message`.

[`wire-format.json`](wire-format.json) declares **the bytes those calls carry** on core-owned topics: the primitive encodings, the framing rules, and every topic and endpoint with its payload. It is structured data, so tools read it directly. [`docs/wire-format.md`](docs/wire-format.md) is the same specification rendered for people, [`typescript/`](typescript/wire.ts) is a codec for TypeScript guests with its message types made from it, and machine-readable [conformance vectors](vectors/README.md) sit beside them.

The split is not arbitrary. WIT can describe a `list<u8>` payload but not what is inside it, so a `publish` signature alone tells a guest author nothing about how to build a `gfx/draw-sprite`. Both halves have one version: `bones:extension@<version>` in `extension.wit` is the version of `bones-engine-messages` and of the `abi-v*` tag ([ADR-092](../../../docs/developer-guide/architecture/adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)). `cargo xtask copies` writes it.

## The specification as data

Three files here are generated from [`wire-format.json`](wire-format.json) and never edited by hand ([ADR-092](../../../docs/developer-guide/architecture/adr/ADR-092-three-main-crates-and-one-version-for-the-extension-contract.md)): [`docs/wire-format.md`](docs/wire-format.md), [`wire-format.schema.json`](wire-format.schema.json), and [`typescript/messages.ts`](typescript/messages.ts). Every other file in this directory — `extension.wit`, `wire-format.json`, `vectors/vectors.txt`, and `typescript/wire.ts` — is source.

For editing the specification, adding vectors, and regenerating these files in the **bones** repository, see [maintaining the wire format](../../../docs/developer-guide/contributing/wire-format.md).

## In Rust

This folder is part of the crate [`bones-engine-messages`](../README.md), which gives Rust the contract as a dependency instead of a path: the typed messages, the text of `wire-format.json` and `vectors.txt`, and the guest bindings. That crate implements the wire format; `wire-format.json` is its specification, not a description of it, and the vectors hold the two together.

Host-side `wasmtime` bindings are generated in [the `wasm` module](../../bones-engine/src/modules/wasm/README.md) from a checked copy of `extension.wit`, so a `wasmtime` upgrade stays on the engine line and never moves the ABI line.

## Obtaining it

Extension authors outside this repository need `extension.wit` to build against, whatever language they write in.

- **Rust** — do not fetch it at all. Depend on `bones-engine-messages` with its `guest` feature, which carries this package and its bindings.
- **Any other language** — take the `wit/` directory from a distribution built by `cargo xtask dist`, which copies this folder, or from the repository at the revision you are targeting. You need `extension.wit` to generate bindings, `docs/wire-format.md` to build payloads (or `wire-format.json` to generate a codec), and `vectors/` to check that you built them correctly. [examples/extensions/ts-demo](../../../examples/extensions/ts-demo/README.md) is a worked TypeScript guest built on `typescript/`.

Pin what you took. Record the `bones:extension@<version>` line from `extension.wit`'s first line alongside your own sources, and re-check it when you update the engine.

## Why the exports sit in an interface

`world extension` exports the `extension-api` interface rather than four bare functions, so a guest's exported symbols are `bones:extension/extension-api#init` and friends.

That qualification is not decoration. A world-level export takes the **bare name** as its core WebAssembly symbol, which put `shutdown` in the same flat namespace as POSIX `shutdown(sockfd, how)` — carried by `libstd` for socket support — and made every guest link with `rust-lld: function signature mismatch: shutdown`. The interface prefix removes that collision and the three it had not hit yet.

## Changing it

This is a published ABI, and the host enforces its version when it loads an extension:

| The extension was built for | The host has  | Result                                                  |
| --------------------------- | ------------- | ------------------------------------------------------- |
| `4.0.0`                     | `4.1.0`       | loads                                                   |
| `4.1.0`                     | `4.0.0`       | refused: the host may lack what the extension uses       |
| `3.0.0` or `1.0.0`          | `4.0.0`       | refused                                                 |
| `4.0.0-pre.1`               | `4.0.0-pre.2` | refused: a pre-release matches only itself              |

The log names both versions and says what to do:

```text
built for bones:extension@1.0.0, but this application has 4.0.0; rebuild the
extension with bones-engine-messages 4.0.0
```

A changed signature is refused too, even when the version was forgotten. Changed bytes of a message are not: only the version tells the host about them. So a change that breaks an extension, in the calls or in the bytes, always moves the major version. An addition moves the minor version and breaks nothing.
