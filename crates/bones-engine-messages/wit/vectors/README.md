# vectors

Conformance vectors for the [core message wire format](../docs/wire-format.md). If you are implementing **bones** extensions in a language other than Rust, this is what tells you your encoder is right.

## The file

[`vectors.txt`](vectors.txt) is line-oriented on purpose. An implementation checking these may be written in a language whose standard library has no JSON parser. Splitting a line on spaces is the whole parser.

Each vector is one line of three space-separated fields:

```text
<name> <payload-as-lowercase-hex> <field>=<value>;<field>=<value>
```

- Blank lines separate vectors and `#` lines are comments; skip both.
- A payload of `-` is the empty payload, zero bytes.
- Byte-slice values are written as hex themselves, so `bytes=010203` means three bytes.
- Lists of strings are comma-separated (`args=--x,y`), so an item cannot contain `,`.
- Structured values (lists of shapes and nested unions) written by `cargo wit add-vector` use compact JSON (`items=[{...}]`, `body={...}`); earlier entries may use shorter human-readable forms.
- The first field names the payload as the specification does:
  - a **topic**, for a published message;
  - an **endpoint**, for a direct send, such as `persistence`;
  - a **reply**, for what the endpoint answers, such as `persistence/reply`;
  - **`<name>:<type>`**, for a payload carried inside another one, such as `ui/spec:button` for the `props` of a `button`. Encode and decode it on its own.

## Being conformant

For every vector, both directions must hold:

- **Encode** the listed field values and get exactly the listed bytes.
- **Decode** the listed bytes and get exactly the listed field values.

Encoding alone is not enough. A decoder that ignores trailing bytes or accepts a short payload passes an encode-only check and then silently misreads the first message a future version sends.

Every payload in the specification has a vector, and so has every tag of every tagged union; `cargo wit` fails while one is missing. Both branches of the optional sprite in `game-core/entity-op`'s spawn and the empty payloads are there too. The vectors do not cover malformed input: the five failure modes are described in [wire-format.md](../docs/wire-format.md) and are worth testing against, but a vector file of valid payloads cannot express them.

## Adding one

The vectors are part of the contract, not made from an implementation: `bones-engine-messages`, the codec the engine uses, is checked against them like any other. Its tests fail when it encodes a vector to different bytes, or when a vector has no matching message there.

```sh
cargo wit add-vector input/key-down '{"key": "F12"}'
```

This works out the bytes from [`wire-format.json`](../wire-format.json) and appends the line. A duplicate (the same topic and bytes as an existing vector) is refused. It never changes an existing line: that is an ABI break for every extension in existence (ADR-092).
