# Use cases: bones-develop

`bones-develop` creates, runs, packages, and debugs products that own their application executable and launcher ([ADR-085](../architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)). The [manual](../../user-guide/bones-develop/index.md) gives exact commands.

## Getting bones

### UC-DEV-01: Install the tools

- **Actor**: product developer, AI agent.
- **Goal**: get the tools onto a machine.
- **Flow**: install `bones-engine-develop` from crates.io with `cargo install bones-engine-develop` and check the machine with `bones-develop doctor`.
- **Success**: the tool runs, missing prerequisites are reported with fixes, and no stock application binary is installed.

### UC-DEV-12: Build a product before a demo

- **Actor**: product developer.
- **Goal**: prepare the product binaries ahead of time.
- **Flow**: build the app, launcher, and optional guest with `bones-develop build`.
- **Success**: the product's `dist/` contains the executable pair and guest files, ready for installation or packaging.

### UC-DEV-15: Build a product against a local copy of bones

- **Actor**: **bones** maintainer, early adopter.
- **Goal**: try a change to **bones**, or a version that is not released yet, in a real product.
- **Flow**: create a project with `bones-develop new <name> --bones-path <checkout>` (or override dependencies with Cargo path / `[patch.crates-io]`).
- **Success**: the app, launcher, guest, and checks depend on that local checkout, and agents read `apps/bones-engine-develop/bones-user/` from it.

### UC-DEV-16: Install or remove the bundled AI plugin

- **Actor**: product developer, AI agent.
- **Goal**: give local AI tools or a workspace the `bones-user` skill and MCP server without cloning the **bones** repository.
- **Flow**: run `bones-develop ai-plugin install` (workspace by default, or `--global` / `--tool <id>`) and `bones-develop ai-plugin remove` or `status`.
- **Success**: the bundled `bones-user` skill is installed, inspectable, and cleanly removable without touching user-edited copies.

## Creating a product

### UC-DEV-02: Create an application from a template

- **Actor**: product developer.
- **Goal**: start a product with an editable native app and launcher, adding a WASM extension only when requested.
- **Flow**: create the default app project or select a game, egui, or web kind with `bones-develop new`; add `--extension` for a product that others extend.
- **Success**: the project is generated offline with crates.io version pins; the app of every kind is native and carries no guest runtime; what a kind shows has tests, and they pass; with `--extension` the starter pins the matching ABI and passes its headless checks.

### UC-DEV-04: Compose native modules in the application

- **Actor**: application developer.
- **Goal**: extend the engine with native behavior of the application's own, or enable the WASM- and Lua-based extension subsystem.
- **Flow**: write a type that implements the module contract, register it in the generated `app/src/app.rs`, and choose the kernel features.
- **Success**: the product builds and runs with the selected modules; the application's module can do what one of the engine's can, without a change to **bones**; no unused part of the extension subsystem is required.

### UC-DEV-05: Add bones to an existing Rust program

- **Actor**: application developer.
- **Goal**: use `bones-engine` in an existing executable.
- **Flow**: add `bones-engine` from crates.io with `cargo add bones-engine`, then compose it in the program's `main`.
- **Success**: the program builds and controls its own modules and identity.

## Developing a product

### UC-DEV-07: Run the product and replace its extension

- **Actor**: product developer.
- **Goal**: see a change in the application or its WASM guest when it is ready to be seen.
- **Flow**: start `bones-develop run`. After a change in `app/`, run it again; after one in `extension/`, run `bones-develop build --extension`.
- **Success**: nothing is built before the developer asks. The running application replaces the guest and keeps its own state.

### UC-DEV-08: Get visual feedback from the application

- **Actor**: product developer, AI agent, CI.
- **Goal**: see what the running application shows after a certain input.
- **Flow**: while the application runs, pause it, press keys, type, click, step frames, and take a screenshot, each with a command of its own.
- **Success**: a PNG records what the application showed at that moment; a capture of the visible window includes web pages. The application was neither built nor restarted, and goes on when resumed.

### UC-DEV-09: Let an AI agent drive the product

- **Actor**: AI agent.
- **Goal**: run, observe, and steer the application through tools.
- **Flow**: connect to the product's `bones-develop mcp` server.
- **Success**: the agent launches the app, sends messages, reads traffic and logs, steps time, and captures screenshots.

### UC-DEV-10: Find out why a product fails

- **Actor**: product developer, AI agent.
- **Goal**: learn why a product does not build, does not start, or misbehaves.
- **Flow**: run `bones-develop doctor` when it does not build or start. When it runs but misbehaves, start it with `bones-develop run` and read its log and messages, pause it, and step it, with commands or the MCP server.
- **Success**: `doctor` names missing prerequisites (Cargo, C compiler, CMake, Linux dev packages, WASM target) and mismatched pins with fixes; the log and the recorded messages show which part did what, and a stepped run repeats.

### UC-DEV-11: Work on several engine versions

- **Actor**: product developer.
- **Goal**: work on old and new products side by side.
- **Flow**: build each project from its own `Cargo.toml` dependencies.
- **Success**: their app builds do not replace each other.

## Maintaining bones

### UC-DEV-19: Check supported platforms

- **Actor**: **bones** maintainer, CI.
- **Goal**: know that the application pair and developer tools build on every supported platform.
- **Flow**: CI builds and tests the generated app and launcher plus developer-tool distribution on Windows and Linux x64 and ARM64.
- **Success**: a platform-specific failure is found before a release tag.
