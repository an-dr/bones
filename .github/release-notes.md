
## Get this release

Install [`bones-engine-develop`](https://crates.io/crates/bones-engine-develop) from crates.io, then follow the [bones-develop guide](https://github.com/an-dr/bones/blob/{tag}/docs/user-guide/bones-develop/index.md):

```sh
cargo install bones-engine-develop
bones-develop new my-game
```

While a version is a pre-release, name the tool's version explicitly using the latest entry from [crates.io](https://crates.io/crates/bones-engine-develop/versions):

```sh
cargo install bones-engine-develop --version <version>
```

To embed the engine directly in an existing Rust project, add [`bones-engine`](https://crates.io/crates/bones-engine) to `Cargo.toml`:

```toml
[dependencies]
bones-engine = "{requirement}"
```

- [User guide](https://github.com/an-dr/bones/blob/{tag}/docs/user-guide/index.md)
- [API documentation on docs.rs](https://docs.rs/bones-engine)
- [Moving from **bones** 6 to **bones** 7](https://github.com/an-dr/bones/blob/{tag}/docs/user-guide/tools/migrate-to-7.md)
