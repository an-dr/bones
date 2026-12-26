# xtask

The repository's build automation, run as `cargo xtask <command>` through the alias in [.cargo/config.toml](../.cargo/config.toml). Written in Rust, so the toolchain that builds the engine is the only thing the build needs, on every platform.

- `check-commits <git-log-args>` fails when a commit in the range credits an AI tool as an author; CI runs it on every push and pull request.
- `check-packages` packs every crate meant for crates.io and compiles each from its archive, with default and with all features, and for an extension. It uploads nothing; CI runs it on Linux.
- `copies` refreshes the agent plugin files that `bones-develop` ships, `apps/bones-engine-develop/templates/plugin/`. Edit the original in `agent-plugins/bones-user/`. It also gives every crate for crates.io its copy of the root `LICENSE`.
- `doctor` checks every prerequisite and reports what is missing with where to install it.
- `test` builds the extension fixtures and runs every gate and the whole test matrix.
- `lint` and `fixtures` run two parts of `test` alone: the formatting and lint gates, and building the fixtures.
- `dist` builds the engine into `dist/` and a checksummed release archive; `--no-archive` stops after `dist/`.
- `example <name>` builds one example into a runnable `dist/` inside its directory; with no name it lists them.
- `plugin-docs` regenerates the `bones-user` plugin's documentation reference from the product-facing documents.
- `plugins` checks every package in `agent-plugins/` against Agent Plugins 1.0.0 and its skills' frontmatter.

The root [justfile](../justfile) gives every command a short name, and a test fails when one is missing there.

Each command checks its prerequisites before doing any work and stops at the first missing one. Nothing is installed automatically.

- `prereq.rs` — the checks and their install hints.
- `native.rs` — the compiler and cmake generator setup SDL3's source build needs.
- `process.rs` — running cargo and probing `PATH`.
- `check_packages.rs`, `commits.rs`, `copies.rs`, `dist.rs`, `example.rs`, `fixtures.rs`, `lint.rs`, `test.rs` — one file per command; `example.rs` holds the example table.
- `standalone.rs` — running a gate in the crates that have a workspace of their own.
- `metadata.rs` — versions and facts read from cargo and `wit/`, never repeated.
- `archive.rs`, `files.rs`, `reuse_archive.rs` — zip, checksum, and copy steps the packaging commands share.
- `templates/` — the sample `bones.toml` and release README that `dist` ships.

Not part of either version line: it ships in no release and nothing depends on it. [docs/developer-guide/contributing/building.md](../docs/developer-guide/contributing/building.md) is the user-facing guide.
