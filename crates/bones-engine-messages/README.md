# bones-engine-messages

The messages of the [**bones** engine](https://github.com/an-dr/bones), typed, for native modules and for extensions written in Rust. [WASM extensions](../../docs/user-guide/extensions/wasm.md) in the user guide shows how to write one.

Each exact topic has a message type implementing the common `Message`, `EncodeMessage`, and `DecodeMessage` interfaces. Decoding uses one structured `DecodeError` and may borrow strings or large byte fields from the payload.

The crate also exposes the fixed-layout little-endian `Reader` and `Writer` used by those messages. Its default build needs no dependencies and works for native hosts and `wasm32-wasip2` guests. The encoding remains simple enough for guests in other languages to reproduce without Rust or serde.

## Rust WASM guests

Enable `guest` to get the guest bindings of the [WIT package](wit/README.md), typed bus helpers, and the `Inbound` decoder. Native modules use the default build and do not compile these bindings.

```sh
cargo add bones-engine-messages --features guest
```

Use the version that your application's `bones-engine` depends on; `bones-develop doctor` compares them.

```rust
use bones_engine_messages::guest::{bus, Guest, Inbound};
use bones_engine_messages::tick::Tick;

struct Extension;

impl Guest for Extension {
    fn init() { bus::subscribe::<Tick>(); }
    fn shutdown() {}
    fn on_tick(_: f32) {}
    fn on_message(_: String, _: String, _: Vec<u8>) -> Option<Vec<u8>> { None }
}

bones_engine_messages::guest::export!(Extension);
```

The raw host imports are in `guest::bindings::bones::extension::host_api`; guests in other languages generate bindings from [`wit/extension.wit`](wit/extension.wit).

`Writer::str` and `Writer::blob` state their length limits as preconditions and panic when one is broken, which suits the engine-controlled values the messages here carry. `try_str` and `try_blob` encode identically but report an `EncodeError` instead, for a host writing a value it did not choose -- a filesystem path, clipboard text, anything that arrived from outside the process.

- `tick` — `Tick` on `core/tick`.
- `lifecycle` — `LifecycleEvent` and `Event` on `core/lifecycle`.
- `window` — `CloseRequested` on `window/close-requested`.
- `os` — `Request` and `Result` on `os/*`: clipboard, browser, native file dialogs and HTTPS fetch, performed by the trusted `os` module on a sandboxed guest's behalf.
- `instance` — `Launched` on `instance/launched`: a later launch of a single-instance application, with its arguments and working directory.
- `window_manager` — the desktop's windows, monitors, global hotkeys, overlays, and popup menus on `window-manager/*`, and the `Snapshot` a direct send to the `window-manager` endpoint answers with.
- `ai` — `Request` on `ai/request` installs or inspects the instructions an application ships for its users' AI agents, and `Result` on `ai/result` answers it. The payloads are JSON documents.
- `tray` — `Menu` on `tray/menu` sets the tray icon's tooltip and entries; `Selected` on `tray/selected` names the entry the user picked.
- `deployment` — `Request` and `Result` on `deployment/*`: register the composition-fixed application, check and stage releases, install, or ask which version ran before this one.
- `web` — direct commands to the `web` endpoint for panel lifecycle, navigation, and extension-to-page JSON; `web/*` lifecycle and page-message events back to guests.
- `input` — `KeyDown` and `KeyUp` keyboard events.
- `gfx` — `Clear`, `LoadSprite`, `DrawSprite`, `DrawRect`, `DrawLine`, `DrawCircle`, `DrawTriangle`, and `DrawText`, plus the wildcard-friendly `Command` dispatcher used by the renderer.
- `game_core` — `EntityOp` simulation/presentation operations, tilemap loads, and collision events. Existing operation tags and payloads remain stable; richer behavior is added with new tags (ADR-023). Its non-wire `ObjectFacing` helper classifies 2D velocity into either four cardinal or eight octagonal directions for host and guest gameplay code.

With the `json` feature, `json::Catalogue` encodes and decodes every core topic, direct send, reply, and widget (`ui/spec:<kind>`) between payload bytes and one JSON object of named fields, read from `wit/wire-format.json`: for tools that speak to the bus in JSON and for extension hosts whose extensions read tables.

`ABI_VERSION` is the version of the ABI line: what an extension built with this crate is built against.

## The contract

[`wit/`](wit/README.md) is the contract itself, for guests in any language: `extension.wit`, `wire-format.json`, and the conformance vectors. `WIRE_FORMAT` and `VECTORS` are the text of the last two, for tests of another codec. The `generate` feature is for maintaining the folder: it makes the generated files, and the `wit` program behind `cargo wit`.

## Web guest protocol

Web commands use direct send rather than broadcast topics. Encode a `web::Command`, send it to `web::ENDPOINT`, and treat `UnknownEndpoint` as the optional module being unavailable. Panel ids are local to the sender:

```rust
use bones_engine_messages::web::{Command, OpenPanel, PanelSource, ENDPOINT};

let request = Command::Open(OpenPanel {
    panel: "status",
    source: PanelSource::Html("<main id='app'></main>"),
});
let payload = request.encode();
// bones::core::host_api::send(ENDPOINT, &payload)
```

Subscribe to `web/*` for `PanelOpened`, `PanelClosed`, `PanelFailed`, and `PageMessage`. Pub/sub is broadcast, so every event includes the host-derived `owner` as well as its owner-local `panel`; guests filter events to their own extension name. JSON strings are opaque to **bones** and are not validated by the codec.
