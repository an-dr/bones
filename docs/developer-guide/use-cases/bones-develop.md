# Use cases: bones-develop

`bones-develop` creates, runs, builds, and upgrades products that own their application executable and launcher. The [manual](../../user-guide/tools/bones-develop.md) gives exact commands.

## Getting bones

### UC-DEV-01: Install the tools

- **Actor**: product developer, AI agent.
- **Goal**: get the tools onto a machine.
- **Flow**: install `bones-develop` from a source tag.
- **Success**: the tool runs and a product can select the same release; no stock application binary is installed.

### UC-DEV-12: Build a product before a demo

- **Actor**: product developer.
- **Goal**: prepare the product binaries ahead of time.
- **Flow**: build the app, launcher, and optional guest with `bones-develop build`.
- **Success**: the product's `dist/` contains the executable pair and guest files, ready for installation or packaging.

### UC-DEV-16: Work from a mirror, fork, or local source

- **Actor**: product developer, CI.
- **Goal**: use a bones source other than the default repository.
- **Flow**: select `BONES_REPOSITORY` or create the project from a checkout path.
- **Success**: templates, dependencies, and agent files come from the selected source.

### UC-DEV-18: Keep the tool current

- **Actor**: product developer.
- **Goal**: use a newer or chosen `bones-develop` release.
- **Flow**: run the tool's self-update command.
- **Success**: the new tool runs; a failed reinstall leaves the old one usable.

## Creating a product

### UC-DEV-02: Create an application

- **Actor**: product developer.
- **Goal**: start a product with an editable native app and launcher, adding a WASM starter only when requested.
- **Flow**: create the default app project or select a game, egui, or web kind.
- **Success**: the app builds and runs without a guest runtime by default; guest starters pin the matching ABI and pass their headless checks.

### UC-DEV-03: Vendor bones with the product

- **Actor**: product developer.
- **Goal**: build against a bones commit kept in the product repository.
- **Flow**: create a project with a bones submodule.
- **Success**: the app, launcher, and guest use path dependencies into the submodule and build without a shared engine cache.

### UC-DEV-04: Compose native modules in the application

- **Actor**: application developer.
- **Goal**: add native behavior or enable the WASM- and Lua-based extension subsystem.
- **Flow**: edit the generated `app/src/app.rs` composition and its kernel features.
- **Success**: the product builds and runs with the selected modules; no unused part of the extension subsystem is required.

### UC-DEV-05: Add bones to an existing Rust program

- **Actor**: application developer.
- **Goal**: use `bones-kernel` in an existing executable.
- **Flow**: add a pinned kernel dependency, then compose it in the program's `main`.
- **Success**: the program builds and controls its own modules and identity.

## Developing a product

### UC-DEV-07: Rebuild and hot-reload a guest

- **Actor**: product developer.
- **Goal**: see a WASM guest change while the application runs.
- **Flow**: start the product dev loop and edit the guest.
- **Success**: the guest rebuilds and reloads in the running product app.

### UC-DEV-08: Take a screenshot

- **Actor**: product developer, CI.
- **Goal**: inspect what the product shows after input and frames.
- **Flow**: run the screenshot command with input and frame options.
- **Success**: a PNG records the app's output; a visible-window capture includes web panels.

### UC-DEV-09: Let an AI agent drive the product

- **Actor**: AI agent.
- **Goal**: run, observe, and steer the application through tools.
- **Flow**: connect to the product's `bones-develop mcp` server.
- **Success**: the agent launches the app, sends messages, reads traffic and logs, steps time, and captures screenshots.

### UC-DEV-10: Diagnose setup

- **Actor**: product developer, AI agent.
- **Goal**: learn why a product does not build or run.
- **Flow**: run `bones-develop doctor`.
- **Success**: missing prerequisites and mismatched pins are named with fixes.

### UC-DEV-11: Work on several engine versions

- **Actor**: product developer.
- **Goal**: work on old and new products side by side.
- **Flow**: build each project from its own pinned dependencies.
- **Success**: their app builds do not replace each other.

## Keeping a project current

### UC-DEV-13: Move to a newer release

- **Actor**: product developer.
- **Goal**: adopt a newer bones API and matching guest ABI.
- **Flow**: run `bones-develop upgrade <tag>`.
- **Success**: app, launcher, check, and guest pins move together; agent files match the selected release.

### UC-DEV-15: Try unreleased bones

- **Actor**: bones maintainer, early adopter.
- **Goal**: build a product against an unreleased checkout.
- **Flow**: create a project with `--bones-path <checkout>`.
- **Success**: the app, launcher, guest, and checks depend on that checkout.

## Maintaining bones

### UC-DEV-19: Check supported platforms

- **Actor**: bones maintainer, CI.
- **Goal**: know that the application pair and developer tools build on every supported platform.
- **Flow**: CI builds and tests the generated app and launcher plus developer-tool distribution on Windows and Linux x64 and ARM64.
- **Success**: a platform-specific failure is found before a release tag.
