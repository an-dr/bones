# Releasing

This page is the procedure for publishing a version of **bones**: crates on crates.io, the AI setup library on npm, tags, and the GitHub release. Each crate has a version line of its own ([ADR-085](../architecture/adr/ADR-085-three-main-crates-optional-libraries-and-a-version-line-for-each.md)), so the first step decides which lines this release moves. A release publishes source, never binaries.

**What was uploaded can never be replaced.** A version on crates.io or npm is final, even when its upload was a mistake. Every step before the first upload exists to find the mistake earlier.

## The version lines

| Published as                                        | Version is set in                                                                        | Tag                         |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------- | --------------------------- |
| `bones-engine`                                      | `[workspace.package]` in the root `Cargo.toml`                                           | `v<version>`                |
| `bones-engine-messages`, the extension contract     | its `Cargo.toml`                                                                         | `abi-v<version>`            |
| `bones-engine-develop`, the `bones-develop` command | its `Cargo.toml`                                                                         | `develop-v<version>`        |
| `bones-engine-lib-ai` and `@bones-engine/lib-ai`    | its `Cargo.toml`, and the same version in `npm/package.json` and `npm/package-lock.json` | `lib-ai-v<version>`         |
| `bones-engine-lib-deployment`                       | its `Cargo.toml`                                                                         | `lib-deployment-v<version>` |

- The version of every crate but `bones-engine-develop` is repeated under `[workspace.dependencies]` in the root `Cargo.toml`. A pre-release is required exactly there (`=1.0.0-pre.1`), a release as a compatible version (`1.0.0`).
- The lines move independently. Never raise one to match another.
- `bones:extension@` in [extension.wit](../../../crates/bones-engine-messages/wit/extension.wit) moves only when a call of the interface changes, not for a new topic. It is a different number from the version of the crate `bones-engine-messages`: that one also moves for a new topic, as an addition that breaks no extension.

## Order of the crates

A crate can be uploaded only after the versions it requires are on crates.io.

| Tier | Crates                                                                        | Requires |
| ---- | ----------------------------------------------------------------------------- | -------- |
| 1    | `bones-engine-messages`, `bones-engine-lib-deployment`, `bones-engine-lib-ai` | nothing  |
| 2    | `bones-engine`                                                                | tier 1   |
| 3    | `bones-engine-develop`                                                        | tier 2   |

The npm package needs no crate and no crate needs it, so it is published after them. A line that did not change is skipped; the version already published serves the next tier. When a library or the contract moves, the engine that requires it exactly has to move too, and the developer tool pins the engine and contract it was built with.

## Prepare

1. **Decide which lines move** and set their versions. Cargo refuses to build when a copy was missed.
2. **If the contract moved**, read what changed in `wit/` since the last `abi-v` tag. A changed or removed line in [vectors.txt](../../../crates/bones-engine-messages/wit/vectors/vectors.txt) is a message you broke; an added one breaks nothing. See [before you move the contract](#before-you-move-the-contract).
3. **Update the [changelog](../../../CHANGELOG.md).** The heading for the engine must be `## engine <version> - <date>`, because the release job copies that section into the release.
4. **Run the gates**: `cargo xtask test` and `cargo xtask check-packages`. The second one packs every crate and compiles it from its archive against the others, which finds a file missing from an archive.
5. **Merge** and wait for CI on the pull request. No tag but the engine's starts a CI run, so this is the last time the other crates are tested.

## Tag

6. **Tag the merged commit and push the tags**, the contract's before the engine's. A decoding error printed by the engine links to `wit/docs/wire-format.md` at `abi-v<version>`, so that tag has to exist.

Pushing `v<version>` starts [CI](../../../.github/workflows/ci.yml). It tests the commit on every platform and creates the GitHub release with the changelog section and [how to get it](../../../.github/release-notes.md). A version with a hyphen is marked as a pre-release. Upload nothing before this run is green.

## Publish to crates.io

Work from a clean checkout of the tag, signed in with `cargo login`.

7. **Rehearse** with all crates that move, in one command:

    ```sh
    cargo publish --dry-run -p bones-engine-messages -p bones-engine -p bones-engine-develop
    ```

    Named together, each crate is checked against the others' new archives. A crate rehearsed alone fails when it requires a version that is not on crates.io yet; that is the order of the tiers, not a defect. The rehearsal proves that the archives compile with default features. It does not check your rights to a crate, and it only warns when a version is already taken.

8. **Upload** with the same command without `--dry-run`. Cargo sorts the crates by dependency and waits for each to appear in the index before the next. One command for each tier does the same with a pause to look in between.

9. **Check as a user would**, in an empty folder outside the repository:

    ```sh
    cargo install bones-engine-develop --version <version>
    bones-develop new trial
    cd trial
    bones-develop build
    ```

### A pre-release has to be named

`cargo install bones-engine-develop` installs the newest *release*, or fails when there is none, and the requirement `bones-engine = "7"` does not match `7.0.0-pre.2`. Only `cargo add` helps itself: while a crate has nothing but pre-releases, it writes the newest one. Until the final version is out, instructions name the version: `--version 1.0.0-pre.1` for the tool, and `=7.0.0-pre.2` for the engine.

### When an upload fails halfway

Several uploads are not one transaction: the crates before the failure are published and stay so.

| What happened                                       | What to do                                                                                                                                                                            |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The connection broke, or crates.io limited the rate | Wait, look on crates.io which versions exist, and run the command again with only the missing crates                                                                                  |
| The message says that the version already exists    | That crate is done. Leave it out and go on                                                                                                                                            |
| A crate does not compile from its archive           | Fix it, raise the version of that crate and of each published crate that requires it exactly, and start again from step 1. Crates of a lower tier that are correct keep their version |
| A published version is broken                       | Publish a fixed version first, then `cargo yank --version <version> <crate>`                                                                                                          |

Yanking hides a version from new projects and keeps existing lock files working. It deletes nothing, does not free the number, and never removes a secret: a leaked key has to be revoked.

## Publish to npm

`@bones-engine/lib-ai` is the same library compiled to WebAssembly, so it is published from the same commit and with the same version as the crate. It needs Node.js 22 or newer, and an npm account with rights to the `@bones-engine` scope.

```sh
cd crates/bones-engine-lib-ai/npm
npm ci
npm run build && npm test && npm run typecheck
npm pack --dry-run        # lists the files: dist/, README.md, package.json
npm publish --tag next    # a pre-release
npm publish               # a release
```

`npm install @bones-engine/lib-ai` takes whatever the tag `latest` names. Without `--tag next`, npm refuses a pre-release or offers it to everybody, depending on its version. After the first real release, check with `npm view @bones-engine/lib-ai dist-tags` that `latest` names it.

A broken version is marked with `npm deprecate @bones-engine/lib-ai@<version> "<what to use instead>"`. Its number cannot be used again, even after `npm unpublish`.

## Check docs.rs

docs.rs builds the documentation of each uploaded crate by itself, without network access and within limits of time and memory. A failed build does not affect the crate, so nobody is told.

1. Open `https://docs.rs/crate/<crate>/<version>/builds` for each of the four libraries. `bones-engine` may wait in the queue for a while.
2. When a build failed, read the end of its log. A missing system library, a download from a build script, and a time or memory limit are the usual causes.
3. Open the crate's page and check that gated items name their feature. `game_engine` in `bones-engine` is a good example.

The settings are under `[package.metadata.docs.rs]` in each crate, and a correction there needs a new version.

## Rules that prevent trouble

- **A tag is never moved.** A fix is a new version with a new tag. A project that depends on a tag has no checksum to notice the change.
- **Only an engine tag starts with `v`.** CI and `bones-develop` read every `v*` tag as an engine release.

## Before you move the contract

Raising the version of the contract stops every extension built against the previous one, even when nothing else changed, because the check compares structure and not version ranges. [wit/README.md](../../../crates/bones-engine-messages/wit/README.md) explains the cost. The usual way around it is a new topic with a typed message, which changes nothing for existing extensions.
