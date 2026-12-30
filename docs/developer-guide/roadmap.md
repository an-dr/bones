# Roadmap

This page holds planned work in the order it will be done, each entry with the result that shows it is finished. Finished work leaves the page: the [changelog](../../CHANGELOG.md) and the other pages describe it. Known problems are in [technical debt](techdebt.md); one that was chosen for fixing has an entry here that names its ID.

## Version 7

The next breaking release puts **bones** on crates.io, so that an application needs no copy of the repository. Its measure is the best foundation for the versions after it, not compatibility with version 6: a contract that would be wrong later is changed now. Pre-releases are published; the entries below stand between them and the final version.

### 1. Harden what exists

These problems change no contract, but a public release must not ship with them. An application loads extensions it does not trust, so the first group is about security.

| Area                 | Done when                                                                                                                                                                                                                                               |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Guest boundary       | A guest cannot open a local file or program through a link, forge a lifecycle event, crash the application with an image size, or use memory without a limit, each shown by a test                                                                      |
| Web and network      | A web panel opens only the address schemes its page documents, only the application's own pages can control the window, and an HTTPS request never follows a redirect to plain HTTP                                                                     |
| Module calls         | A direct send to `window-manager` is answered in a composed kernel, and a dropped kernel leaves no thread behind                                                                                                                                        |
| Windows              | A batch file is started without `cmd /C`, and `bones-develop doctor` warns when the project's path is too long for the native build                                                                                                                     |
| Linux                | Autostart entries are valid, copied text stays on the clipboard, and the KDE script is written where no other user can replace it                                                                                                                       |
| Release checks       | A release waits for every CI job, CI builds every shipped example and the supported feature combinations, tests leave the user's home folder and registry untouched and do not race for SDL, and `cargo xtask bench score` works on a version 7 project |
| Package descriptions | Every crate has keywords and categories, and no crate pulls in a dependency that its features do not use                                                                                                                                                |

**Done when** every row holds with a regression test where a test can show it.

### 2. Publish the final version

`bones-engine` 7.0.0, `bones-engine-messages` 4.0.0, version 1.0.0 of `bones-engine-develop`, `bones-engine-lib-ai`, and `bones-engine-lib-deployment`, and the npm package.

A last pre-release comes first, because the contracts changed after the previous one. A text editor with tabs is built from its published crates.

**Done when** that editor needs no workaround for shortcuts, multiline text, or saving, and both paths below work on clean Windows and Linux machines that have only the documented prerequisites and no copy of **bones**:

```sh
cargo install bones-engine-develop
bones-develop doctor
bones-develop new pong
cd pong
bones-develop run
bones-develop build
```

```toml
# An existing Rust project
[dependencies]
bones-engine = { version = "7", features = ["web", "deployment"] }
```

## Version 7.1

Only what applications need and cannot reasonably do themselves. Each entry is independent and breaks nothing.

| Addition                                | Why                                                                                                  | Done when                                                                                                                                                                                            |
| --------------------------------------- | ---------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A log file and a startup error window   | An application without a console fails without a trace                                               | A **bones** application that fails to start shows why, and the file holds the same lines as the log                                                                                                  |
| A web panel's data survives an update   | An update probably resets what a page stored; reproduce it before designing a setting for the folder | A page's stored value survives an update in a test, or the report is shown to be wrong                                                                                                               |
| Watching that skips ignored folders     | Watching 5,921 folders, of which 834 matter, takes about 20 s on Linux                               | A watch on that tree starts in under 3 s and reports nothing from an ignored folder                                                                                                                  |
| A packaging test for every project kind | What a new user does first is checked by hand before each release                                    | CI creates every kind with `bones-develop new`, builds it against the packaged crates, installs it, and starts it on Windows and Linux; the [release guide](contributing/releasing.md) names the job |

## Later

### 1. Supply-chain checks and the rest of the platform matrix

[CI](../../.github/workflows/ci.yml) tests on Windows and Linux, x64 and ARM64. It has no scan of dependencies for advisories and licences, which matters because an application links the whole tree statically. No minimum Rust version is stated. macOS is not compiled or tested at all.

**Done when** CI scans advisories and licences on every pull request, `cargo xtask test` passes on macOS, and a `rust-version` or a documented policy is enforced by CI.

### 2. Panels that paint while the frame thread is busy

A web panel opened just before a long step on the frame thread, such as loading a large extension, stays blank until the step ends. On Windows this was measured with every way of serving a page, a `data:` address included, so the likely cause is the panel's child window waiting for the thread that owns its parent. Either long work leaves the frame thread, or the panel is hosted by composition, which the `wry` library does not offer.

**Done when** a test opens a panel, blocks the frame thread for 3 s, and receives a timestamp from the page earlier than the end of the block.

### 3. The extension contract as packages for other languages

Rust authors get the contract from crates.io. Others copy the `wit/` folder by hand.

- **npm**: `extension.wit` with the TypeScript messages.
- **CMake**: `extension.wit`, generated C headers, and a C codec, once a real C or C++ extension needs them.

**Done when** [ts-demo](../../examples/extensions/ts-demo/README.md) builds against the npm package, and, for CMake, an example in C or C++ passes the conformance vectors.

### 4. Message documentation from one source

The meaning of a message field is written twice, in `wit/wire-format.json` and in the Rust documentation, and nothing compares them.

**Done when** a test fails on a disagreement, or one is generated from the other.

### 5. Android

**bones** runs as a library inside an application's own APK, for `arm64-v8a` and API level 26 and up. As on the desktop, the application owns its executable and extensions are optional.

- **Packaging**: SDL3 brings the Android activity and loads the application as `libmain.so`. A new crate provides the entry point around the same kernel builder.
- **Modules**: renderer, input, ui, audio, game engine, and persistence. Web panels, tray, updates, single instance, desktop registration, and the os module stay on the desktop.
- **First step**: the desktop-only dependencies are left out when compiling for `aarch64-linux-android`.
- **Build**: `cargo xtask android` checks its prerequisites, says where to get a missing one, and produces a debug APK.

**Done when** that command, on a clean clone, produces an APK of a native example that runs on an arm64 device.

### 6. An Android example that manages extensions

An example application that bundles extensions or lets its user add them, and offers a screen to enable, disable, and reload them. It uses the messages that exist; the engine gets no extension manager.

**Done when** the APK adds an extension on a device while running and toggles it from its own screen.

### 7. Test coverage

[CI](../../.github/workflows/ci.yml) reports coverage but sets no threshold. Audio is not tested on machines without a sound device, and the web panel tests of a composed kernel run on Windows only.

**Done when** audio has a test backend, those web panel tests also run on Linux, and the largest untested paths in the coverage report have tests.

### 8. Shared release packaging

Every product writes the archive, the checksum manifest, and the architecture check again, and copies the folder layout of the deployment library to install a local build. A script does both today.

**Done when** `bones-develop` writes a release that the update of the example [self-updating-app](../../examples/embedding/self-updating-app/README.md) accepts, and a product installs its own `dist/` through the library.

## Out of scope

| Not planned                                                    | Why                                                                    |
| -------------------------------------------------------------- | ---------------------------------------------------------------------- |
| The kernel compiled to WebAssembly, and VS Code in the browser | No known user                                                          |
| A native **bones** process that TypeScript talks to            | No known user; a portable library covers the shared logic              |
| Prebuilt binaries of `bones-develop`                           | Its users have a Rust toolchain, and `cargo install` is enough         |
| A general bridge from Rust to TypeScript                       | One library needs it, and its own contract is smaller than a framework |
| A 3D renderer, or custom shaders                               | **bones** is for desktop applications and 2D games                     |
| Android on other processors, and signing for the Play Store    | Left out of the first Android version                                  |
