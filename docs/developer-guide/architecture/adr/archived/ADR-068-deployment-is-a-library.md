# ADR-068: Deployment is a library

Superseded by [ADR-086](../ADR-086-applications-own-their-executables-and-their-deployment.md).

Supersedes [ADR-054](ADR-054-installation-is-one-optional-module.md), and in [ADR-055](ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md) the `bones-execs` crate and its one package for both executables. That every application owns its executables stands.

## Problem

The launcher and the install module are two halves of one mechanism: installation creates version folders, and the launcher starts the newest. They lived in separate crates that shared only version rules, so the code that reads the folder layout existed twice. Neither half is useful alone, while an application may well do without both.

The launcher must also stay small and independent of the engine, because it is the one file an application cannot replace while it runs.

## Decision

- **`bones-engine-lib-deployment` owns the whole mechanism**: the version-folder layout, the launcher, installation, release checks, staging, rollback, launcher refresh, companion installation, desktop registration, and autostart. It never depends on `bones-engine`.
- **Its default is the launcher and the version folders.** The `install` feature adds the rest without a network stack, and `download` adds HTTPS.
- **`bones-engine` connects it to the bus.** Its `install` feature holds only the module that serves `install/request` and `install/result`, and re-exports the library's types. `install-download` turns on `download`.
- **The application fixes its identity, release source, and desktop integration when it composes the module.** A guest chooses an action. It cannot choose a URL, executable, registration, or path.
- **Installation, registration, and autostart are callable before a kernel starts.**
- **The launcher selects and starts a version, and changes nothing.** It does not install, delete, download, or register.
- **A generated project has a separate launcher package, built by its own Cargo command.** In one package or one command, Cargo would compile the library for the launcher with the application's features.
- **The version-folder layout is a compatibility promise.** A launcher already installed understands the folders a newer application writes. A test holds it to a stored layout.

## Rationale

One owner for the layout means the half that writes folders and the half that reads them cannot disagree. Keeping the library free of the engine keeps the launcher so through its dependency graph, not through care. Most of the install module never used the bus, so the split follows a line that was already there.

## Rejected alternatives

- **Keep installation private to the module.** The launcher cannot depend on the module without depending on the engine, so the layout code stays duplicated.
- **A library for the launcher only.** The layout would be shared between two crates, with neither owning it.
- **Registration in the launcher.** The permanent executable would change desktop state and need platform-specific dependencies.
- **A name with "install" or "update".** Windows asks for elevation when an executable's name contains either, test binaries included.
