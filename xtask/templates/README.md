# bones developer tools {version}

For {os}-{arch}. The Rust kernel line is {version}; the optional WASM guest ABI is bones:extension@{abi}.

## Start an application

```sh
./{exe} new my-game --kind game
cd my-game
../{exe} run
```

The new project owns an editable app executable and a launcher. `bones-develop build` builds the product into its `dist/` folder. This archive contains no stock application executable.

## Contents

- `{exe}` — project creation, builds, commands for a running application, checks, and MCP tools.
- `agent-plugins/bones-user/` — guidance for an AI agent building a product.
- `wit/` — WIT package, wire format, and conformance vectors for WASM guests in any language.
- `LICENSE` and `THIRD-PARTY-NOTICES.txt` — licences for this tool bundle.

Rust WASM guests use `bones-engine-messages` with its `guest` feature. A product can also compose Lua guests or native modules in `app/src/app.rs`.

Source: https://github.com/an-dr/bones
