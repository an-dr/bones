# wit

The extension ABI — the one contract between the native core and every WASM extension, in any language (ADR-001). It has two halves, and an author outside Rust needs both. They are not equally WASM-specific:

- `extension.wit` matters only to an engine built with the opt-in `wasm` module, which hosts extensions ([ADR-040](../docs/developer-guide/adr/ADR-040-the-wasm-extension-host-is-an-opt-in-module.md)).
- `wire-format.json` is the format of every message on the bus. Native modules exchange exactly these bytes too; an extension is just one more party that has to produce them without sharing the Rust codec.

[`extension.wit`](extension.wit) declares **the calls**:

- **`host-api`** — what an extension may call: `log`, `subscribe`, `publish`, `send`, `request-exit`, and display queries.
- **`world extension`** — what an extension must export: `init`, `shutdown`, `on-tick`, `on-message`.

[`wire-format.json`](wire-format.json) declares **the bytes those calls carry** on core-owned topics: the primitive encodings, the framing rules, and every topic and endpoint with its payload. It is structured data, so tools read it directly. [`docs/wire-format.md`](docs/wire-format.md) is the same specification rendered for people, [`typescript/`](typescript/wire.ts) is a codec for TypeScript guests with its message types made from it, and machine-readable [conformance vectors](vectors/README.md) sit beside them.

The split is not arbitrary. WIT can describe a `list<u8>` payload but not what is inside it, so a `publish` signature alone tells a guest author nothing about how to build a `gfx/draw-sprite`. The two halves version differently. `extension.wit`'s package version, `bones:extension@<version>`, moves only when the calls change, because wasmtime matches it exactly and a bump breaks every extension. The ABI line — the `abi-v*` tag and the version of `bones-engine-messages` — moves whenever either half changes, including a new topic in `wire-format.md`.

## The specification as data

Three files here are generated from [`wire-format.json`](wire-format.json) and never edited by hand ([ADR-066](../docs/developer-guide/adr/ADR-066-the-extension-contract-is-a-self-contained-crate-on-the-abi-line.md)): [`docs/wire-format.md`](docs/wire-format.md), [`wire-format.schema.json`](wire-format.schema.json), and [`typescript/messages.ts`](typescript/messages.ts). Every other file in this directory — `extension.wit`, `wire-format.json`, `vectors/vectors.txt`, and `typescript/wire.ts` — is source.

For editing the specification, adding vectors, and regenerating these files in the bones repository, see [maintaining the wire format](../docs/developer-guide/contributing/wire-format.md).

## The crate

This directory is also the crate `bones-engine-wit`, so Rust gets the contract as a dependency instead of a path. Its version is the ABI line.

| Feature    | Provides                                                                      | Used by                                                                                |
| ---------- | ----------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| always on  | `WIRE_FORMAT` and `VECTORS`, the text of `wire-format.json` and `vectors.txt` | tests of a codec                                                                       |
| `guest`    | bindings for a Rust extension                                                 | [`bones-engine-messages`](../crates/bones-engine-messages/README.md), which re-exports them          |
| `json`     | an encoder and decoder that follows `wire-format.json`                        | [`bones-engine-messages`](../crates/bones-engine-messages/README.md), which re-exports it, and tools |
| `generate` | what makes the generated files, and the `wit` program                         | this directory, and `cargo xtask guide`, which reads the specification through it      |

Host-side `wasmtime` bindings are generated in [`bones-engine-module-wasm`](../crates/bones-engine/bones-engine-module-wasm/README.md) from a checked copy of `extension.wit`, so a `wasmtime` upgrade stays on the engine line and never moves the ABI line.

The typed Rust *implementation* of the wire format does not belong here — it lives in [`bones-engine-messages`](../crates/bones-engine-messages/README.md), so the host and Rust guests share one codec. `wire-format.json` is the specification that crate implements, not a description of it; the vectors are what hold the two together.

## Obtaining it

Extension authors outside this repository need `extension.wit` to build against, whatever language they write in.

- **Rust** — do not fetch it at all. Depend on `bones-engine-messages` with its `guest` feature, which carries this package and its bindings.
- **Any other language** — take the `wit/` directory from a distribution built by `cargo xtask dist`, which copies the contract without the crate around it, or from the repository at the revision you are targeting. You need `extension.wit` to generate bindings, `docs/wire-format.md` to build payloads (or `wire-format.json` to generate a codec), and `vectors/` to check that you built them correctly. [examples/extensions/ts-demo](../examples/extensions/ts-demo/README.md) is a worked TypeScript guest built on `typescript/`.

Pin what you took. Record the `bones:extension@<version>` line from `extension.wit`'s first line alongside your own sources, and re-check it when you update the engine.

## Why the exports sit in an interface

`world extension` exports the `extension-api` interface rather than four bare functions, so a guest's exported symbols are `bones:extension/extension-api#init` and friends.

That qualification is not decoration. A world-level export takes the **bare name** as its core WebAssembly symbol, which put `shutdown` in the same flat namespace as POSIX `shutdown(sockfd, how)` — carried by `libstd` for socket support — and made every guest link with `rust-lld: function signature mismatch: shutdown`. The interface prefix removes that collision and the three it had not hit yet.

## Changing it

This is a published ABI. Any change here breaks every extension built against the old package, including the three projects listed in the root [README](../README.md).

Enforcement is not advisory and not semver-ranged. wasmtime refuses to instantiate a component whose imported interface version differs from the host's at all, so a guest built against `bones:extension@0.2.0` fails to load on a `@0.1.0` engine even when nothing else changed. The error names the mismatch directly:

```text
component imports instance bones:extension/host-api@0.2.0, but a matching
implementation was not found in the linker
```

Structural changes are caught the same way even without a version bump, so a forgotten bump fails safe rather than silently mismatching. One exception is worth knowing: a component that imports nothing at all is version-agnostic, because unused imports are stripped before the check applies.

The practical consequence is that a bump costs every extension in existence, so prefer adding a topic and a typed message in `bones-engine-messages` — that needs no ABI change at all.
