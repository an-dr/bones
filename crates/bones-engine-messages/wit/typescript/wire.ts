// The core message codec for TypeScript guests, following
// Docs: Wire format: little-endian numbers, u16-prefixed strings,
// u32-prefixed blobs, and "rest" fields that take every remaining byte.

import { LAYOUTS, PRIVATE, type Messages } from "./messages.ts";

/** A field type of Docs: Wire format that has a fixed TypeScript form. */
export type Primitive =
  | "u8" | "u16" | "u32" | "i32" | "f32" | "bool"
  | "str" | "str-rest" | "blob" | "rest";

/** A primitive, or another layout. */
export type ValueType = Primitive | { readonly type: keyof Messages };

/** One value, a list of them, or the number of items in a list. */
export type FieldType =
  | ValueType
  | { readonly list: ValueType; readonly count: string }
  | { readonly count: string };

export type Field = readonly [name: string, type: FieldType];

/** Fields in order, then for a union its tag and the fields of the variant it
 * names. */
export interface Layout {
  readonly fields: readonly Field[];
  readonly tag?: string;
  readonly variants?: { readonly [tag: number]: readonly Field[] };
}

type Values = Record<string, unknown>;

const utf8 = new TextEncoder();
const fromUtf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/**
 * The payload bytes of `message` on the topic or endpoint `name`. The
 * properties of a widget are a payload of their own:
 * `encode("ui/spec:button", { label: "Save", disabled: false })`.
 */
export function encode<N extends keyof Messages>(name: N, message: Messages[N]): Uint8Array {
  const writer = new Writer();
  writer.layout(name, message as Values);
  return writer.finish();
}

/** The message a payload of `name` carries. Throws on a malformed payload. */
export function decode<N extends keyof Messages>(name: N, bytes: Uint8Array): Messages[N] {
  const reader = new Reader(name, bytes);
  const message: Values = {};
  reader.layout(name, message);
  reader.finish();
  return message as unknown as Messages[N];
}

/**
 * The name `decode` knows a received topic by. The events of an extension's
 * own widgets and the answers to its `os` requests arrive with its name in
 * the topic: `ui/notes_demo/clicked` is `ui/clicked`, `os/notes_demo/reply` is
 * `os/reply`. Undefined for a topic that is not one of the core's.
 */
export function messageName(topic: string): keyof Messages | undefined {
  const [area, owner, event, ...more] = topic.split("/");
  const message = `${area}/${event}`;
  const own = owner && more.length === 0 && PRIVATE.has(message);
  const name = own ? message : topic;
  return Object.hasOwn(LAYOUTS, name) ? (name as keyof Messages) : undefined;
}

class Writer {
  private readonly parts: Uint8Array[] = [];

  layout(name: keyof Messages, values: Values): void {
    const { fields, tag, variants } = LAYOUTS[name];
    this.fields(name, fields, values);
    if (tag === undefined) return;
    const variant = variants?.[values[tag] as number];
    if (variant === undefined) {
      throw new Error(`${name}.${tag}: ${values[tag]} is not a variant`);
    }
    this.primitive("u8", values[tag]);
    this.fields(name, variant, values);
  }

  finish(): Uint8Array {
    const bytes = new Uint8Array(this.parts.reduce((sum, part) => sum + part.length, 0));
    let offset = 0;
    for (const part of this.parts) {
      bytes.set(part, offset);
      offset += part.length;
    }
    return bytes;
  }

  private fields(owner: string, fields: readonly Field[], values: Values): void {
    for (const [name, type] of fields) {
      // A layout written in place takes its values from the same object.
      if (typeof type === "object" && "type" in type) {
        this.layout(type.type, values);
        continue;
      }
      const from = typeof type === "object" && !("list" in type) ? type.count : name;
      const value = values[from];
      if (value === undefined) throw new Error(`${owner} needs field '${from}'`);
      if (typeof type === "string") {
        this.primitive(type, value);
      } else if (!("list" in type)) {
        const { length } = value as unknown[];
        if (length > 0xffff) throw new Error(`${owner}.${from}: too many items`);
        this.primitive("u16", length);
      } else {
        for (const item of value as unknown[]) {
          if (typeof type.list === "string") this.primitive(type.list, item);
          else this.layout(type.list.type, item as Values);
        }
      }
    }
  }

  private primitive(type: Primitive, value: unknown): void {
    switch (type) {
      case "u8": this.parts.push(Uint8Array.of(Number(value))); break;
      case "bool": this.parts.push(Uint8Array.of(value ? 1 : 0)); break;
      case "u16": this.fixed(2, (view) => view.setUint16(0, Number(value), true)); break;
      case "u32": this.fixed(4, (view) => view.setUint32(0, Number(value), true)); break;
      case "i32": this.fixed(4, (view) => view.setInt32(0, Number(value), true)); break;
      case "f32": this.fixed(4, (view) => view.setFloat32(0, Number(value), true)); break;
      case "str": {
        const text = utf8.encode(String(value));
        if (text.length > 0xffff) throw new Error("a string is longer than 65535 bytes");
        this.primitive("u16", text.length);
        this.parts.push(text);
        break;
      }
      case "blob": {
        const bytes = value as Uint8Array;
        this.primitive("u32", bytes.length);
        this.parts.push(bytes);
        break;
      }
      case "str-rest": this.parts.push(utf8.encode(String(value))); break;
      case "rest": this.parts.push(value as Uint8Array); break;
    }
  }

  private fixed(length: number, write: (view: DataView) => void): void {
    const bytes = new Uint8Array(length);
    write(new DataView(bytes.buffer));
    this.parts.push(bytes);
  }
}

class Reader {
  private offset = 0;
  private readonly name: string;
  private readonly bytes: Uint8Array;
  private readonly view: DataView;

  constructor(name: string, bytes: Uint8Array) {
    this.name = name;
    this.bytes = bytes;
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  }

  layout(name: keyof Messages, values: Values): void {
    const { fields, tag, variants } = LAYOUTS[name];
    this.fields(fields, values);
    if (tag === undefined) return;
    const found = this.primitive("u8") as number;
    const variant = variants?.[found];
    if (variant === undefined) throw new Error(`${this.name}: unknown ${tag} ${found}`);
    values[tag] = found;
    this.fields(variant, values);
  }

  finish(): void {
    if (this.offset !== this.bytes.length) {
      throw new Error(`${this.name}: payload has bytes left after decoding`);
    }
  }

  private fields(fields: readonly Field[], values: Values): void {
    const counts: Record<string, number> = {};
    for (const [name, type] of fields) {
      if (typeof type === "string") {
        values[name] = this.primitive(type);
      } else if ("type" in type) {
        this.layout(type.type, values);
      } else if ("list" in type) {
        const items: unknown[] = [];
        for (let left = counts[type.count]; left > 0; left -= 1) {
          items.push(this.value(type.list));
        }
        values[name] = items;
      } else {
        counts[name] = this.primitive("u16") as number;
      }
    }
  }

  private value(type: ValueType): unknown {
    if (typeof type === "string") return this.primitive(type);
    const values: Values = {};
    this.layout(type.type, values);
    return values;
  }

  private primitive(type: Primitive): unknown {
    switch (type) {
      case "u8": return this.take(1)[0];
      case "bool": return this.take(1)[0] !== 0;
      case "u16": return this.view.getUint16(this.skip(2), true);
      case "u32": return this.view.getUint32(this.skip(4), true);
      case "i32": return this.view.getInt32(this.skip(4), true);
      case "f32": return this.view.getFloat32(this.skip(4), true);
      case "str": return fromUtf8.decode(this.take(this.primitive("u16") as number));
      case "blob": return this.take(this.primitive("u32") as number).slice();
      case "str-rest": return fromUtf8.decode(this.take(this.bytes.length - this.offset));
      case "rest": return this.take(this.bytes.length - this.offset).slice();
    }
  }

  private take(length: number): Uint8Array {
    const start = this.skip(length);
    return this.bytes.subarray(start, start + length);
  }

  /** Moves past `length` bytes and returns where they start. */
  private skip(length: number): number {
    const start = this.offset;
    if (start + length > this.bytes.length) {
      throw new Error(`${this.name}: payload ended before an expected field`);
    }
    this.offset += length;
    return start;
  }
}
