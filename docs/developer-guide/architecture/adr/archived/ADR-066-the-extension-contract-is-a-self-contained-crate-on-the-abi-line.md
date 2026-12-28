# ADR-066: The extension contract is a self-contained crate on the ABI line

Superseded by [ADR-067](../ADR-067-bones-is-three-main-crates-and-optional-libraries.md).

Supersedes [ADR-041](ADR-041-the-wire-format-is-specified-as-structured-data.md).

## Problem

Under ADR-041, `wit/wire-format.json` was the structured specification, `cargo xtask wire-format` rendered `wit/wire-format.md` and `wit/wire-format.schema.json`, and `bones-messages` generated the conformance vectors. That tied the contract's tooling to the workspace's `xtask`, made the Rust codec the source of the vectors instead of a consumer checked against them, and left crates reading files outside their own folders so they could not be published to crates.io.

## Decision

- **`wit/` is the crate `bones-engine-wit` on the ABI version line.** Its version matches `bones-messages` and moves independently of the engine line (ADR-029). It exposes `WIRE_FORMAT` and `VECTORS` as compiled-in text, Rust `guest` bindings (re-exported by `bones-messages`), the `json` encoder and decoder, and the `generate` feature for contract maintenance.
- **Specification and vectors are both source.** `wit/wire-format.json` specifies every core topic and direct-send endpoint, and `wit/vectors/vectors.txt` holds the conformance vectors beside it. `cargo wit add-vector` appends new vectors from the specification; existing lines never change without an ABI bump. `bones-messages` and every other codec are tested against these vectors rather than generating them.
- **The contract generates its own derived files.** `cargo wit update` and `cargo wit check` (or `cargo run --features generate --bin wit --` in a copy of `wit/` alone) write and verify `wit/docs/wire-format.md`, `wit/wire-format.schema.json`, and `wit/typescript/messages.ts`. `wit/extension.wit`, `wit/wire-format.json`, `wit/vectors/vectors.txt`, and `wit/typescript/wire.ts` are source.
- **Host bindings stay in `bones-module-wasm`.** `bones-module-wasm` generates its `wasmtime` host bindings from a checked copy of `wit/extension.wit` kept current by `cargo xtask copies`. `bones-engine-wit` never depends on `wasmtime`, so a `wasmtime` upgrade stays on the engine line and never forces an ABI release.
- **Non-Rust consumers take the contract without the Rust crate.** `cargo xtask dist` copies the language-neutral contract files and folders (`extension.wit`, `wire-format.json`, `wire-format.schema.json`, `README.md`, `docs/`, `typescript/`, `vectors/`) without `Cargo.toml`, `LICENSE`, or `src/`.

## Rationale

Making `wit/` a self-contained crate lets `bones-messages` and every tool depend on the contract by version, both in the workspace and from crates.io, without reading paths outside their crate directories. Treating `vectors.txt` as contract source ensures the Rust implementation is validated against the same authority as every other language. Keeping `wasmtime` out of `bones-engine-wit` preserves ADR-029's guarantee that the ABI line moves only when the guest contract changes.

## Rejected alternatives

- **Keep host bindings in `bones-engine-wit` behind a `host` feature.** Exposing `wasmtime` types from the contract crate would make every breaking `wasmtime` upgrade a breaking ABI release even when no extension changes.
- **Keep generating `vectors.txt` from `bones-messages`.** That made the Rust implementation the authority for the bytes instead of the specification, and prevented `wit/` from validating itself without the rest of the workspace.
- **Keep `cargo xtask wire-format` and `cargo xtask ts-codec` in `xtask`.** The contract could not check or regenerate its own files when used outside the repository.
