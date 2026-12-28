# Changing the wire format

`crates/bones-engine-messages/wit/wire-format.json` is the specification of every core topic and endpoint (ADR-041, ADR-085). The conformance vectors beside it are sample messages with their exact bytes, and `bones-engine-messages` implements it: its tests fail until its codec produces every vector.

## First, decide whether the ABI line moves

| Change                                             | ABI line (ADR-029)                                     |
| -------------------------------------------------- | ------------------------------------------------------ |
| A new core topic                                   | minor: a decoder that does not subscribe never sees it |
| A new variant of a tagged union                    | minor: a decoder that never receives it is unaffected  |
| A changed field, a removed topic, a renumbered tag | major: every extension built before breaks             |

A major change costs every extension in existence. Look for an additive alternative first, usually a new topic. A topic added on the current, unreleased line may still change freely.

## Then, in order

1. **Specify it** in `crates/bones-engine-messages/wit/wire-format.json`: the entry with its topics, description, payload fields, and notes, in the right group. Write what the message is for on the user page and the design page of the part that owns it, before any code. The JSON Schema beside it (`wire-format.schema.json`) gives an editor completion for every key.
2. **Add a vector** for every shape, every tag of a union included: `cargo wit add-vector <topic> '<values as a JSON object>'` works out the bytes from the specification and appends the line to `vectors/vectors.txt` beside it. Never edit an existing line.
3. **Regenerate** with `cargo wit update`. It fails when a field name or order disagrees with a vector, or a type names nothing. It also rewrites the TypeScript message types.
4. **Implement it** in `crates/bones-engine-messages`: a type with `Message`, `EncodeMessage`, and `DecodeMessage`, and its unit tests. Add the topic to `catalogue::TOPICS` and to `validate`, and the same messages as the vectors to `tests/conformance.rs`, which fails until the codec produces their exact bytes. For a topic a guest can receive, add a case to `guest::Inbound` in the same crate.
5. **Use it** where the engine publishes or consumes it, through the typed message, never hand-built bytes.
6. **Record it** in `CHANGELOG.md` under the ABI line, and in `bones-engine-messages::guest`'s typed calls if a guest sends it.

`bones-develop` encodes and decodes the new topic from JSON fields with no code of its own, because it reads `wire-format.json` directly.
