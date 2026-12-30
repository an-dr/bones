# Maintaining the wire format

How maintainers of **bones** itself edit `wire-format.json`, add conformance vectors, and regenerate the derived contract files (ADR-092). They are in `crates/bones-engine-messages/wit/`, called `wit/` here. For what a guest author needs to use the contract, see [wit/README.md](../../../crates/bones-engine-messages/wit/README.md).

## Source and generated files

Three files under `wit/` are generated and never edited by hand:

- `wit/docs/wire-format.md` — rendered specification for people
- `wit/wire-format.schema.json` — JSON Schema derived from the Rust types that read `wire-format.json`
- `wit/typescript/messages.ts` — TypeScript message encoders and decoders

Everything else in `wit/` — `extension.wit`, `wire-format.json`, `vectors/vectors.txt`, and `typescript/wire.ts` — is source.

## Commands

| Run                                                  | What it does                                                               |
| ---------------------------------------------------- | -------------------------------------------------------------------------- |
| `cargo wit update`                                   | rewrites every generated file that is out of date, and names it            |
| `cargo wit check`                                    | changes nothing; lists the files that are out of date, and fails           |
| `cargo wit add-vector <name> '<values as JSON>'`     | encodes values from `wire-format.json` and appends a line to `vectors.txt` |
| `cargo test -p bones-engine-messages --all-features` | checks generated files for staleness and tests both codecs and the vectors |

`cargo wit` is this repository's alias in `.cargo/config.toml`. In a standalone copy of the crate, run `cargo run --features generate --bin wit -- update` (or `check` / `add-vector`) and `cargo test --all-features`. Without `--all-features`, the tests of the JSON codec and the generator do not run.

`cargo wit` itself verifies that every field type resolves, every list count is an earlier `u16`, every payload and every union tag has a vector, and every vector's field names and order match the specification. The tests round-trip non-list vectors through the JSON codec. List values in `vectors.txt` are checked by the typed messages only (`tests/conformance.rs`).

## Add a topic

A message is written twice by hand, in the specification and as a Rust type, and tests hold the two together.

1. **Specify it.** Add an entry to `wit/wire-format.json`. Its `description` is what the user guide will show. Describe what the message is for on the user page and the design page of the part that owns it, before any code.
2. **Write the Rust type** in `src/<area>/` of `bones-engine-messages`, with its topic, encoder, and decoder. Add the topic to `TOPICS` in `src/catalogue.rs`, and a variant to `Inbound` in `src/guest/inbound.rs` when extensions receive it.
3. **Pin the bytes** with `cargo wit add-vector <topic> '<values as JSON>'`, then run `cargo wit update` (it names every payload that still has no vector) and `cargo test -p bones-engine-messages --all-features`.
4. **Handle it** in the module that owns it, with a test there.
5. **Fill the guide's topic table.** A page whose `topics` block covers the prefix picks it up with `cargo xtask guide`; a new prefix needs a block. A test fails while a topic is on no page.
6. **Compare** the pages with what was built, then run `cargo xtask test`.

A field cannot be added to an existing message without breaking built extensions, except at the end of a tagged union as a new variant. The crate's version moves at the [release](releasing.md), not with the change.

## Editing `wire-format.json`

Every entry names the `topics`, `endpoints`, or `replies` that share one payload, and the payload is a list of fields, optionally followed by a tagged union:

```json
{
  "topics": ["deployment/result"],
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

- **`replies`** names what an endpoint answers to a direct send. It is the endpoint's name with `/reply`, such as `files/reply`, or a word for what comes back, such as `window-manager/snapshot`. Nobody publishes or subscribes to it.
- **A payload inside another**, such as the `props` of a widget, is a shape under the entry's `types`. Its name in vectors and codecs is `<name>:<type>`, such as `ui/spec:button`.
- **A field's `type`** is a primitive from the [Primitives](../../../crates/bones-engine-messages/wit/docs/wire-format.md#primitives) section, a counted list such as `{ "list": "str", "count": "count" }`, or a shape the entry defines under `types`. A defined shape with fields only is written in place: its fields follow on the wire as if listed there.
- **`values`** names what each value of an enumerated `u8` field means.
- **Every Markdown string**, such as `description`, `meaning`, and `notes`, is rendered into `wit/docs/wire-format.md` as written, so a link in one is relative to `wit/docs/`.

After changing `wit/extension.wit` or the version of `bones-engine-messages`, run `cargo xtask copies`. It writes the crate's version into the package line and refreshes the `wasm` module's checked copy.
