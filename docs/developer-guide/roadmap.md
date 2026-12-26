# Roadmap

Add future work here only when it has a demonstrable completion artifact; completed work belongs in git history.

## v7

The next breaking release. It starts from engine 6.3.0 and ABI 3.0.0, and every dependency line changes. An item leaves this section when it is done, and a lasting decision becomes an ADR. The examples of what products need come from [Commits](https://github.com/an-dr/commits), a Git client with a desktop app built on bones and a VS Code extension.

### Goals

1. **bones on crates.io**: an app adds `bones-engine` like any Rust dependency, and the developer tool installs with `cargo install`. No submodule.
2. **Portable libraries**: logic shared by bones applications and programs that cannot run bones. `bones-ai` is the first and only one.
3. **Documentation**: review it all, and rework what needs it.

### The main use case

The guides, the README, and the acceptance test of v7 all follow this path:

```sh
cargo install bones-engine-develop
bones-develop doctor
bones-develop new pong
cd pong
bones-develop dev
bones-develop build
```

An existing Rust project adds the engine alone:

```toml
[dependencies]
bones-engine = { version = "7", features = ["web", "install"] }
```

### 1. bones on crates.io

#### One crate for users, many underneath

`bones-engine` is the umbrella crate. It re-exports every module behind a feature, as `bones-engine` does today. Cargo builds only what the enabled features need, so the umbrella does not mean building everything.

The crates underneath stay separate ([ADR-030](adr/ADR-030-package-structure-follows-consumer-use-cases.md)): a disabled module never compiles, and modules cannot depend on each other. crates.io requires each of them to be published, but users do not name them.

#### Crates

Naming rule: `bones-` becomes `bones-engine-`, and `bones-game-engine-` becomes `bones-engine-game-`. `bones-engine` becomes `bones-engine`.

**Used directly (7):**

| Published name          | Today            | For                                                   |
| ----------------------- | ---------------- | ----------------------------------------------------- |
| `bones-engine`          | `bones-engine`   | every application                                     |
| `bones-engine-develop`  | `bones-develop`  | the developer tool; its command stays `bones-develop` |
| `bones-engine-messages` | `bones-engine-messages` | authors of WASM extensions                            |
| `bones-engine-ai`       | `bones-ai`       | programs that do not run the kernel                   |
| `bones-engine-test`     | `bones-engine-test`     | tests of an extension                                 |
| `bones-engine-build`    | `bones-engine-build`    | a product's own build tasks                           |
| `bones-engine-execs`    | `bones-engine-execs`    | the generated launcher                                |

**Internal (29):** published, with "Internal part of bones-engine; depend on that instead" in the description.

| Group                 | Published names                                                                                                                                                                                                                                                            |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Kernel (4)            | `bones-engine-kernel-infra`, `-kernel-launch`, `-kernel-watch`, `-kernel-consent`                                                                                                                                                                                          |
| Modules (14)          | `bones-engine-module-ai`, `-module-audio`, `-module-devtools`, `-module-game-engine`, `-module-install`, `-module-lua`, `-module-os`, `-module-renderer`, `-module-single-instance`, `-module-tray`, `-module-ui`, `-module-wasm`, `-module-web`, `-module-window-manager` |
| Game engine parts (9) | `bones-engine-game-area`, `-game-components`, `-game-core`, `-game-effects`, `-game-gameplay`, `-game-input`, `-game-inspector`, `-game-states`, `-game-ui`                                                                                                                |
| Contract (1)          | `bones-engine-wit`                                                                                                                                                                                                                                                         |
| Versions (1)          | `bones-engine-versioning`                                                                                                                                                                                                                                                  |

All 36 names were free on 2026-12-25. `bones` is taken. `bones-engine-wit` has its final name already. `pubsub-bus` is published from [its own repository](https://github.com/an-dr/pubsub-bus).

Not published: `xtask`, the examples, and the guide crates. Every other crate compiles from its archive, which `cargo xtask check-packages` and CI check.

#### Work

- [ ] Release the ABI line before any engine release (Git tag or crates.io), starting with `3.1.0-pre.1` (`abi-v3.1.0-pre.1`) for the pre-release and `3.1.0` for the final release. The log message for a payload that does not decode links to `wit/docs/wire-format.md` at the `abi-v` tag of the build, and `abi-v3.0.0` was tagged before that page existed. The version in `extension.wit` stays, so no extension breaks.
- [ ] Rename the remaining 35 crates in one mechanical commit (`bones-engine-wit` already has its final name). Decide whether folders are renamed too: today the folder name matches the crate name.
- [ ] Review the features of `bones-engine`: the defaults (now `presentation`, `audio`, `game-core`), and whether a `game` feature should enable all game parts at once.
- [ ] Publish the crates as pre-releases (`3.1.0-pre.1` on the ABI line, `7.0.0-pre.1` on the engine line): start with the non-kernel crates (`bones-engine-wit`, `versioning`, `messages`, `build`, `execs`, `develop`), then publish the rest. crates.io limits how fast one account adds new crates: ask for a higher limit or spread the first release. Later releases use `cargo publish --workspace`.
- [ ] Add a CI job that builds a new project from the packaged crates.
- [ ] Write an ADR that replaces the distribution rules: Git tags as the way to get bones. Check [ADR-029](adr/ADR-029-the-two-version-lines-are-the-two-public-surfaces.md), [ADR-046](adr/ADR-046-releases-publish-source-not-binary-archives.md), and [ADR-047](adr/ADR-047-bones-develop-installs-engines-by-tag.md) against it. The two version lines stay: `bones-engine-wit` and `bones-engine-messages` on the ABI line ([ADR-066](adr/ADR-066-the-extension-contract-is-a-self-contained-crate-on-the-abi-line.md)), the rest on the engine line.
- [ ] Write the migration guide from 6.x: old and new crate names, and leaving the submodule.

#### bones-develop

- The app's `Cargo.toml` decides the engine version. The tool reads it and never overrides it.
- [ ] Write crates.io versions from `new`, `add`, and `upgrade`, instead of Git tags.
- [ ] Use the built-in templates for the tool's own version; download sources only for an older one.
- [ ] State which engine versions the tool supports. `doctor` warns outside them and prints the fix.
- [ ] Make `self-update` run `cargo install bones-engine-develop`.
- [ ] Decide whether `--submodule` stays for offline work or goes. `--bones-path` stays.
- [ ] Write a one-line install script for PowerShell and for sh: check for Rust and the other prerequisites, run `cargo install`, then `doctor`. It explains what is missing and installs no system software itself.

Not planned: a launcher for `bones-develop`, a `~/.bones-engine` installation, and a crate that finds bones. Cargo covers all three.

### 2. Portable libraries

#### Definition

**Portable library**: a Rust library with product-independent logic that works the same in an application that runs the bones kernel and in a program that does not, such as a VS Code extension. It reaches the system only through an interface its host implements, so it can be linked natively or compiled to WASM.

#### Why

Some products have a part that cannot run on bones: an extension inside VS Code, or a program on a system bones does not support. That part often needs the same logic as the bones application beside it. Writing the logic again gives two copies that drift apart. Shipping it as a native program needs a build for every platform, and the feature is missing where there is none.

Commits shows both: three bugs that each existed in only one of its products (its ADR-028), and an extension without AI setup on macOS and Linux ARM64.

A portable library shares logic, not bones itself: windows, rendering, and the bus stay in the kernel.

#### Rules

1. It depends on no kernel crate, module, or bus message.
2. It reaches files, processes, the network, the clock, and the environment only through its host interface. A native implementation may ship with it, but is left out of the WASM build.
3. Its tests pass natively and as WASM, with the same results.
4. Its callers only translate: a bones module, a command, or a TypeScript package.

Create one only when a real program without the kernel needs the logic.

#### How it is delivered

One separate crate per library, never part of the kernel crates, so that a program without the kernel can depend on it alone.

| Consumer                          | Gets `bones-ai` through                                                       |
| --------------------------------- | ----------------------------------------------------------------------------- |
| A bones application               | `bones-engine` with the `ai` feature, which re-exports it and adds the module |
| A Rust program without the kernel | the `bones-engine-ai` crate                                                   |
| A TypeScript program              | an npm package with the WASM build and generated types                        |

#### Rust to TypeScript

The contract is language-neutral, and only the last step is for TypeScript: a WIT interface describes the library and its host, and `jco` generates the JavaScript and the types. This is a proposal until the trial below succeeds. If it fails, use a small JSON boundary like the one in Commits (`crates/core-wasm`).

There is no general Rust-to-TypeScript bridge in v7. Commits keeps its own, which handles asynchronous Git calls.

#### Work

- [ ] Trial: one real `bones-ai` operation through WIT and `jco` in Node. Check package size, Windows paths, folder links, and how long the extension host waits.
- [ ] Write the ADR and the glossary entry for portable libraries, and update the structure page. The ADR also covers how TypeScript gets the library.
- [ ] Put the file access of `bones-ai` behind an interface, with the present behaviour as the default. It is spread over about 16 source files.
- [ ] Handle what is not plain file access: the home folder (`operations/setup.rs`), folder links (`directory_link.rs`), and Windows paths, which Rust does not understand when built for WASM.
- [ ] Links: proposed as an optional host capability. A host without it reports them as unsupported; copying works everywhere.
- [ ] Fix the WASM build: `std::os::unix` is used on every non-Windows target.
- [ ] Generate the TypeScript types from the Rust ones, so they cannot drift.
- [ ] Run the tests against the WASM build in CI, on Windows and Linux.
- [ ] Decide the npm package name, and check that it is free.
- [ ] Use the package in the Commits extension, and delete its three native programs and their CI job.

### 3. Documentation

- [ ] Replace the partly superseded game engine ADRs ([056](adr/ADR-056-game-screens-are-a-native-module-driven-by-data.md), [057](adr/ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md), [058](adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), [060](adr/ADR-060-game-engine-parts-for-input-effects-and-world-state.md)) and the ADRs that amend them ([061](adr/ADR-061-game-engine-extension-contracts.md), [062](adr/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md), [063](adr/ADR-063-characters-are-moved-by-a-built-in-controller.md), [064](adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md)) with a consolidated set, so each current rule is in one place.
- [ ] Check the other partial supersessions: [011](adr/ADR-011-native-core-modules.md) and [030](adr/ADR-030-package-structure-follows-consumer-use-cases.md).
- [ ] Decide where known limits are listed. Today several are only in ADR consequences.
- [ ] Rewrite the README and the start of the user guide around the main use case above.
- [ ] Review the user guide page by page: is it correct, findable, and free of repetition? Longest pages first: `area.md`, `gameplay.md`, `game-ui.md`.
- [ ] Review the developer guide: architecture, design pages, and use cases.
- [ ] Add a page on using `bones-ai` from TypeScript.
- [ ] Update the agent plugins with the new names and install steps.

### Not in v7

**Proposed for 6.x**, because Commits needs them and they may not need a breaking change. Commits' `techdebt.md` lists the last three as "To upstream".

| Addition                                                                         | Why                                                                                                        |
| -------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Watching that skips ignored folders                                              | Commits' BUG-008: about 20 s on Linux to watch 5,921 folders, of which 834 matter                          |
| A setting for the web panel data folder                                          | An update probably resets what a page stores (Commits' BUG-017). Reproduce it before designing the setting |
| Log file and startup error window                                                | Commits has its own in `diagnostics.rs`                                                                    |
| Release packaging in `bones-develop`: ZIP, checksum manifest, architecture check | Commits has its own in `xtask/src/package.rs`                                                              |
| Install from a local build                                                       | Commits' `scripts/install.ps1` copies the folder layout of the install module by hand                      |

**No known user:** the kernel as WASM, a native bones process that TypeScript talks to, web VS Code, and prebuilt binaries of `bones-develop`.

### Order

1. Rename the remaining 35 crates, settle `bones-engine` features, and publish pre-releases (`3.1.0-pre.1` on the ABI line and `7.0.0-pre.1` on the engine line).
2. Move `bones-develop` to crates.io versions and add the packaged-project CI job.
3. Trial the WIT route for `bones-ai`, write the portable library ADR, make `bones-ai` portable, and use it in Commits.
4. Consolidate the game engine ADRs, at any time.
5. Publish the final `7.0.0` engine crates, `3.1.0` ABI crates, and the npm package.
6. Review the guides last, against the final names.

Names and crate boundaries must be settled before step 1 publishes: a published version can be withdrawn from new use, but not replaced.

### Also to decide

- [ ] `feature/label-wrap`: one unmerged commit that wraps game-ui labels. Take it into v7 or drop it?

Completion artifact: the main use case above, both the new project and the existing one, working on clean Windows and Linux machines that have only the documented prerequisites and no bones checkout; and the Commits extension setting up AI tools through the npm package, with no native program inside.

## The extension contract for other languages

Rust authors get the contract from the `bones-engine-wit` crate. Authors in other languages copy `wit/` or an example by hand. The same folder can also be published for them, one package at a time.

- **npm**: `extension.wit` with the message types and codec in `wit/typescript/`. The codec covers only messages whose payload is a plain field list, so the rest must be added or listed as missing. This package is for extensions that run inside bones, unlike the `bones-ai` package, which is for programs without the kernel.
- **CMake**: `extension.wit` and C headers generated from it, once a real C or C++ extension needs them. It also needs a C codec, because the WIT file does not describe the bytes inside a message.

**Completion artifact:** `ts-demo` building against the npm package instead of the repository folder; and, for CMake, a C or C++ example extension passing the conformance vectors.

## Android

bones runs on Android as a library inside an application's own APK: arm64-v8a, API level 26 and up. There is no Android release of the `bones` executable. An Android user installs apps rather than dropping files into a folder, and since extensions are optional ([ADR-040](adr/ADR-040-the-wasm-extension-host-is-an-opt-in-module.md)), the binary-plus-extensions model is not one the engine has to offer there. Other ABIs and Play Store signing are out of scope for the first version.

- **Packaging.** SDL3 ships Android support — a Java `SDLActivity` plus a native `SDL_main` — and the engine already sits on SDL3, so an application's APK is SDL's activity loading the application as `libmain.so`. A `bones-android` crate provides the `SDL_main` glue around the same `Kernel` builder an embedder uses on the desktop.
- **Modules.** Only what works on Android out of the box: renderer, input, egui UI, kira audio, game-core, and persistence. wry web panels stay desktop-only — wry needs its own Android activity and cannot share SDL's. Tray, self-update, single-instance, desktop registration, and the OS module are desktop concepts. The `wasm` module is the application's choice, as on the desktop.
- **Portability work first.** The kernel and the enabled modules must compile for `aarch64-linux-android`, which means gating the desktop-only dependencies (single-instance, the file watcher, desktop paths) behind `cfg`.
- **Build.** `cargo xtask android` builds `libmain.so` with `cargo-ndk` and produces a debug APK from an example's Gradle project, optionally installing it over `adb`. Its prerequisite checks cover JDK 17, the Android SDK (platform 35 and build-tools), the NDK, the `aarch64-linux-android` Rust target, `cargo-ndk`, and `adb`, each failing with where to install it; nothing is installed automatically.

Completion artifact: `cargo xtask android` producing an APK of a native example application from a clean clone on a machine with the prerequisites, running on an arm64 device.

## An Android example that manages its extensions

Once the library runs on Android, an example APK showing an application that hosts extensions there: it enables the `wasm` module, bundles extensions in its assets or lets the user add them, and gives the user a screen to enable, disable, and reload them. It is an example of what an application builds on the existing runtime activation (startup allow-list, `core/extensions/load`, `unload`, `reload`, and `core/lifecycle`), not an extension manager inside the engine.

Completion artifact: the example APK on an arm64 device, adding an extension at runtime and toggling it from its own screen.

## Supply-chain checks and the rest of the platform matrix

[CI](../../.github/workflows/ci.yml) runs `cargo xtask test` on Windows and Linux, x64 and ARM64, and builds every release variant there. Three gaps remain, and they are separable:

- **A dependency advisory and licence scan.** It matters more than usual here because the engine links its whole dependency tree statically and ships generated third-party notices.
- **An MSRV policy**, or an explicit, documented decision that the policy is current-stable-only. Today there is neither.
- **Web panels on Linux, and macOS.** The wry web-panel tests are gated to Windows, so the Linux `-web` builds are compiled but their panels have never been exercised by a test. macOS has no runner at all.

Completion artifact: CI running an advisory and licence scan on every push, the wry tests running on Linux, and a `rust-version` in `[workspace.package]` or a documented policy that CI enforces.

## Message rustdoc checked against the specification

`bones-engine-messages` documents the shared and guest API, and `wit/wire-format.json` ties each topic's field names to the codec. The field descriptions themselves are written twice, once in `wire-format.json` and once in rustdoc, and nothing compares them.

Completion artifact: a test that fails when a message field's rustdoc and its `wire-format.md` meaning disagree, or rustdoc generated from the catalogue.

## Panels that paint while the frame thread is busy

A web panel opened just before a long step on the frame thread — loading a large extension at startup — stays blank until the step ends. Measured on Windows with a test that opens a panel and then blocks the frame thread for 3 s: the page's script runs only after the thread resumes, whether the page is served through the custom protocol, a WebView2 virtual-host folder mapping, a `data:` URL, or a loopback HTTP server, and whether or not the window had settled first. Serving the page differently does not fix it. Since even a `data:` URL waits, the likely cause is the webview's child window waiting on the thread that owns its parent window, not the page request.

Two ways out remain, and each is a design decision rather than a patch: move long work such as extension instantiation off the frame thread, or host the webview by composition (WebView2's composition controller) rather than as a child window, which wry does not offer.

Completion artifact: a test that opens an `Html` panel, blocks the frame thread for 3 s, and receives a timestamp from the page earlier than the end of the block.
