# Maintaining the wire format

How maintainers of bones itself edit `wit/wire-format.json`, add conformance vectors, and regenerate the derived contract files ([ADR-066](../adr/ADR-066-the-extension-contract-is-a-self-contained-crate-on-the-abi-line.md)). For what a guest author needs to use the contract, see [wit/README.md](../../../crates/bones-engine-messages/wit/README.md).

## Source and generated files

Three files under `wit/` are generated and never edited by hand:

- `wit/docs/wire-format.md` — rendered specification for people
- `wit/wire-format.schema.json` — JSON Schema derived from the Rust types that read `wire-format.json`
- `wit/typescript/messages.ts` — TypeScript message encoders and decoders

Everything else in `wit/` — `extension.wit`, `wire-format.json`, `vectors/vectors.txt`, `typescript/wire.ts`, and the crate's own Rust source — is source.

## Commands

| Run                                                    | What it does                                                               |
| ------------------------------------------------------ | -------------------------------------------------------------------------- |
| `cargo wit update`                                     | rewrites every generated file that is out of date, and names it            |
| `cargo wit check`                                      | changes nothing; lists the files that are out of date, and fails           |
| `cargo wit add-vector <topic> '<values as JSON>'`      | encodes values from `wire-format.json` and appends a line to `vectors.txt` |
| `cargo test --all-features` inside `wit/`              | checks generated files for staleness and tests the JSON codec and vectors  |

`cargo wit` is this repository's alias in `.cargo/config.toml`. In a standalone copy of `wit/` without the workspace, run `cargo run --features generate --bin wit -- update` (or `check` / `add-vector`) and `cargo test --all-features`. Running bare `cargo test` inside `wit/` without `--all-features` runs zero tests because the codec and generator tests are feature-gated.

`wit/`'s own checks verify that every field type resolves, every list count is an earlier `u16`, and every vector's field names and order match the specification, and they round-trip non-list vectors through the JSON codec. List values in `vectors.txt` are checked by `bones-engine-messages` only (`cargo test -p bones-engine-messages --all-features`).

## Editing `wire-format.json`

Every entry names the topics or endpoints that share one payload, and the payload is a list of fields, optionally followed by a tagged union:

```json
{
  "topics": ["install/result"],
  "payload": {
    "fields": [{ "name": "request_id", "type": "u32", "meaning": "the request this answers" }],
    "union": {
      "tag": "tag",
      "variants": [
        { "tag": 0, "name": "available", "fields": [{ "name": "version", "type": "str-rest" }] },
        { "tag": 1, "name": "up-to-date", "fields": [] }
      ]
    }
  }
}
```

- **A field's `type`** is a primitive from the Primitives section, a counted list such as `{ "list": "str", "count": "count" }`, or a shape the entry defines under `types`. A defined shape with fields only is written in place: its fields follow on the wire as if listed there.
- **`values`** names what each value of an enumerated `u8` field means.
- **Every Markdown string**, such as `description`, `meaning`, and `notes`, is rendered into `wit/docs/wire-format.md` as written, so a link in one is relative to `wit/docs/`.

After changing `wit/extension.wit`, run `cargo xtask copies` so `bones-engine-module-wasm`'s checked copy stays current.
