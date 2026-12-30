# Building

This page says what a machine needs to build **bones**, and which commands build, check, and regenerate it.

## What you need

- A **Rust toolchain**, plus the `wasm32-wasip2` target for extensions: `rustup target add wasm32-wasip2`.
- **A C compiler and CMake.** `crates/bones-engine` builds SDL3 from source. Any compiler works — MSVC, clang, clang-cl, gcc; nothing here is MSVC-specific. Ninja is used when present.
- **On Linux, the development packages SDL3, audio, and the web panels link against** — X11, Wayland, ALSA, PulseAudio, GTK 3, and webkit2gtk among them. On Debian and Ubuntu, `cargo xtask doctor` checks each one, and `sudo apt-get install $(cargo xtask linux-packages)` installs them all; on other distributions, install the equivalents of the names that command prints.

Nothing else. The automation is a Rust program in [xtask/](../../../xtask/), run through a cargo alias, so the toolchain that builds the engine also runs its build scripts.

## The commands

```sh
cargo xtask doctor          # check every prerequisite and say how to install what is missing
cargo xtask dist            # developer tool, ABI, and agent guidance into dist/, plus an archive
cargo xtask test            # fixtures, gates, and every test
cargo xtask lint            # formatting and lints only
cargo xtask fixtures        # the .wasm extensions some tests load
cargo xtask starters        # a project with each starter extension, and its checks
cargo xtask example <name>  # build one example into its own dist/ and say how to run it
cargo xtask check-commits <range>  # reject commits that credit an AI tool as an author
cargo xtask check-docs <range>     # warn when user-facing code changes but the user guide does not
cargo xtask check-packages     # compile every crate from the archive crates.io would get
cargo xtask linux-packages     # the Debian/Ubuntu packages a Linux build needs
cargo wit update               # rewrite the generated files of wit/ that are out of date
cargo wit check                # list them instead, and fail if there are any
cargo xtask schemas            # regenerate schemas/ from the types that read each data format
cargo xtask copies             # refresh the contract's version and the licence and extension.wit files that crates ship
cargo xtask guide              # refill the user guide's generated tables and code blocks
```

`cargo xtask dist --no-archive` stops after `dist/`. Product applications select the `web` kernel feature themselves and build their own binaries. `cargo xtask example` with no name lists the examples.

### Short names

The list above covers the everyday commands; run `cargo xtask` with no arguments for every subcommand. With [just](https://just.systems) installed, `just` lists all recipes — including `plugins`, `plugin-docs`, `lucide`, `bench`, and `test-ts-codec` — under names that say what they do: `just test-all`, `just check-code`, or `just build-example hello-demo`. `just update-all` rewrites every generated file. The [justfile](../../../justfile) only forwards to cargo and npm, so just is optional and CI does not use it.

## Checking prerequisites

Every command checks what it needs before it starts and stops at the first missing tool with what is missing, why it is needed, and where to get it. It never installs anything: a toolchain is the developer's choice, and a build script that silently provisions one hides what the build depends on. `cargo xtask doctor` runs every check at once and reports all of them.

## Prefer xtask over bare cargo

For anything touching `crates/bones-engine`, use xtask. It configures the compiler and the cmake generator for the cargo it runs — preferring a compiler already on `PATH`, and on Windows falling back to loading MSVC through `vcvarsall.bat`. A bare `cargo build` on a machine with no generator configured fails deep inside SDL's cmake with an error that does not point at the cause.

Testing, and the traps specific to it, are in [testing.md](testing.md).
