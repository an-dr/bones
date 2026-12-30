// Every conformance vector must decode, encode back to its exact bytes, and
// hold its exact values (../vectors/README.md).

import { deepStrictEqual, strictEqual, throws } from "node:assert";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { LAYOUTS, type Messages } from "./messages.ts";
import { decode, encode, messageName, type Primitive } from "./wire.ts";

const vectors = readFileSync(join(import.meta.dirname, "../vectors/vectors.txt"), "utf8")
  .split(/\r?\n/)
  .filter((line) => line !== "" && !line.startsWith("#"))
  .map((line) => {
    // Three fields on the first two spaces; a value may contain spaces.
    const [, name, hex, values] = /^(\S+) (\S+) (.*)$/.exec(line)!;
    return { line, name: name as keyof Messages, hex: hex === "-" ? "" : hex, values };
  });

const hex = (bytes: Uint8Array): string => Buffer.from(bytes).toString("hex");
const unhex = (text: string): Uint8Array => new Uint8Array(Buffer.from(text, "hex"));

/** A vector's text value as the type its field takes. */
function value(type: Primitive, text: string): unknown {
  switch (type) {
    case "bool": return text === "1" || text === "true";
    case "str": case "str-rest": return text;
    case "blob": case "rest": return unhex(text);
    case "f32": return Math.fround(Number(text));
    default: return Number(text);
  }
}

test("every vector decodes and encodes back to its bytes", () => {
  for (const { line, name, hex: payload } of vectors) {
    strictEqual(name in LAYOUTS, true, `no layout for ${line}`);
    strictEqual(hex(encode(name, decode(name, unhex(payload)))), payload, line);
  }
});

test("every vector of plain fields has its values", () => {
  let checked = 0;
  for (const { line, name, hex: payload, values } of vectors) {
    const { fields, tag } = LAYOUTS[name];
    if (tag !== undefined || fields.some(([, type]) => typeof type !== "string")) continue;
    const expected: Record<string, unknown> = {};
    for (const pair of values.split(";")) {
      const at = pair.indexOf("=");
      const field = fields.find(([name]) => name === pair.slice(0, at));
      if (field) expected[field[0]] = value(field[1] as Primitive, pair.slice(at + 1));
    }
    deepStrictEqual(decode(name, unhex(payload)), expected, line);
    checked += 1;
  }
  strictEqual(checked > 150, true, `only ${checked} vectors checked`);
});

test("a widget tree nests, and its properties are a payload of their own", () => {
  const props = encode("ui/spec:label", { text: "name" });
  const spec: Messages["ui/spec"] = {
    root: 0,
    title: "notes",
    node: 0,
    id: 0,
    layout: 0,
    children: [{ node: 1, kind: "label", id: 0, props }],
  };
  deepStrictEqual(decode("ui/spec", encode("ui/spec", spec)), spec);
});

test("a malformed payload and a missing field are errors, not a partial message", () => {
  throws(() => decode("gfx/clear", Uint8Array.of(1, 2)), /ended before/);
  throws(() => decode("gfx/clear", Uint8Array.of(1, 2, 3, 4, 5)), /bytes left/);
  throws(() => decode("persistence/reply", Uint8Array.of(9)), /unknown tag 9/);
  throws(() => encode("input/key-down", {} as never), /needs field 'key'/);
});

test("a message for one extension is known without its name", () => {
  strictEqual(messageName("ui/notes_demo/clicked"), "ui/clicked");
  strictEqual(messageName("os/notes_demo/reply"), "os/reply");
  strictEqual(messageName("os/notes_demo/dialog"), undefined);
  strictEqual(messageName("ui/notes_demo/spec"), undefined);
  strictEqual(messageName("ui//clicked"), undefined);
  strictEqual(messageName("ui/spec"), "ui/spec");
  strictEqual(messageName("my-game/score"), undefined);
});
