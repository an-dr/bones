# Extensions

An extension is product code the application loads at run time rather than compiles in: it joins the same bus as the native modules, is sandboxed, and is replaced while the application runs. bones hosts two kinds, and they share one contract.

| Kind           | Written in                                  | Changed by                                                 | Page                       |
| -------------- | ------------------------------------------- | ---------------------------------------------------------- | -------------------------- |
| WASM extension | Rust, TypeScript, or any language with WASM | rebuilding the `.wasm` file                                | [WASM extensions](wasm.md) |
| Lua guest      | Luau, a folder of source files              | editing the source, then a reload the application triggers | [Lua guests](lua.md)       |

## Extension or native module

Both reach every other part of the application through the bus, so the choice is about cost and trust, not reach:

| Choose          | When                                                                                                                        |
| --------------- | --------------------------------------------------------------------------------------------------------------------------- |
| An extension    | product logic you want sandboxed, reloadable, and replaceable; third-party plugins; levels and scripts edited while it runs |
| A native module | code called often or on hot paths; operating system or device access; a native library; direct function calls               |

An extension is reached only by messages: every call is encoded, queued, and delivered at the next dispatch. That is the price of the sandbox, and the wrong price for a library called in a loop.

## The contract both kinds share

- **Four callbacks:** `init` once at load, `on_message` for every delivery and direct send, `on_tick(dt)` each frame if subscribed to `core/tick`, `shutdown` before unload. The host calls them; an extension never owns a thread or a loop, and its calls never overlap.
- **Four host operations:** `subscribe`, `publish`, `send`, `log`.
- **Its name is its address.** The file stem or folder name is the extension's bus endpoint, unique in the application.
- **Faults stay contained.** A call that runs too long, a flood of messages, or a crash quarantines the extension: it stops, the application runs on, and `core/lifecycle` says why. Nothing retries automatically.
- **Reload replaces it whole.** The replacement starts first; if it fails, the old one keeps running. In-memory state does not survive: keep anything that must, in persistence.
- **Permissions are per name.** The application can deny an extension any topic or endpoint, such as `os/*`; a denied publish is dropped and a denied send fails with `unknown-endpoint`.

## Worked examples

- [notes](egui-app.md) — an egui widget extension, one interaction traced through the bus.
- [dashboard](web-app.md) — a web panel extension talking to its page.

## Go deeper

- [Design: extensions](../../developer-guide/design/extensions.md) — the state machine, quarantine, diagnostics, and reload sequence.
