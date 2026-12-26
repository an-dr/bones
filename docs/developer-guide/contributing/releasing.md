# Cutting a release

The two version lines are released independently ([ADR-029](../adr/ADR-029-the-two-version-lines-are-the-two-public-surfaces.md)), so the first step decides which of them this release is. A release publishes source, not binaries ([ADR-046](../adr/ADR-046-releases-publish-source-not-binary-archives.md)).

1. **Decide which line moves.** The engine line is `[workspace.package]`'s `version` in the root `Cargo.toml`, repeated as `=<version>` for every engine crate under `[workspace.dependencies]` there; cargo refuses to build when one is missed. The ABI line is the `abi-v<version>` tag and the explicit versions of `bones-engine-messages` and `bones-engine-wit`, which are always equal, together with their entries under `[workspace.dependencies]`. `bones:extension@` in [wit/extension.wit](../../../crates/bones-engine-messages/wit/extension.wit) moves only when a WIT call changes, not for a new topic or wire-format addition. The two lines move independently — never bump one to match the other.
2. **If the ABI moved, read what changed in `wit/`** since the last `abi-v` tag. A changed or removed line in [vectors.txt](../../../crates/bones-engine-messages/wit/vectors/vectors.txt) is a message you broke; an added one breaks nothing.
3. **Run `cargo xtask test`** and `cargo xtask check-packages`. All gates, both feature sets, green, and every crate compiling from its archive. CI runs both too, the tests on every platform, but a red CI on a release commit is a release you have to redo.
4. **Update [CHANGELOG.md](../../../CHANGELOG.md)** and commit.
5. **Tag and push the tag** — `v<version>` for the engine line, `abi-v<version>` for the ABI line.

A pushed `v*` tag is the whole manual release step: [CI](../../../.github/workflows/ci.yml) tests the tagged commit and builds the developer tools and a sample application pair on Windows and Linux x64 and ARM64. It publishes a GitHub Release whose notes are the tag's `## engine <version>` section of `CHANGELOG.md`. It uploads no binaries; GitHub attaches the source archives. An `abi-v*` tag publishes nothing.

An application pins the engine tag in its native dependencies and the ABI tag in optional guest dependencies. `cargo xtask dist` at a tag bundles the developer tool, WIT contract, and product agent guidance for the machine it runs on. Each product builds its own executable pair.

## Two things that will bite

**A tag is immutable.** A fix is a new tag, never a moved one. A git dependency has no checksum a consumer can verify against, so moving a tag silently changes what someone already built against.

**The changelog section names the release.** The release notes come from the tag's `## engine <version>` heading; write it before tagging by hand, or the release job fails.

**The decode error links to `wit/docs/wire-format.md` at `abi-v<version>`.** `abi-v3.0.0` was tagged before that page existed, so cut an ABI release (3.1.0 or later) before any engine release — Git tag or crates.io — that ships this link.

## Before you move the ABI line

An ABI bump breaks every extension built against the previous version — including bumps that change nothing else, because the check is structural rather than semver-ranged. [wit/README.md](../../../crates/bones-engine-messages/wit/README.md) has what that costs and how to avoid paying it; the usual answer is to add a topic and a typed message instead, which needs no ABI change at all.
