# ADR-086: Applications own their executables and their deployment

Supersedes [ADR-033](archived/ADR-033-self-update-is-a-crate-and-its-binaries-avoid-installer-words.md), [ADR-037](archived/ADR-037-the-update-flow-is-functions-and-its-bus-module-owns-the-download.md), [ADR-055](archived/ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md), and [ADR-068](archived/ADR-068-deployment-is-a-library.md).

## Problem

An application's modules, permissions, identity, and packaging belong to its author, and a stock executable hides them. An application that ships outside a store also has to replace itself, which no running executable can do, and every product that writes this alone meets the same traps.

## Decision

- **Every application is a native executable of its own** that composes the kernel. **bones** ships none. Guests are an option the application chooses, never a requirement.
- **`bones-engine-lib-deployment` owns the whole mechanism**: the version folders, the launcher, installation, update checks, staging, rollback, desktop registration, and autostart. It never depends on the engine, and an application may use neither half.
- **A small permanent launcher starts the newest version folder.** It selects, starts, and forwards arguments, and changes nothing: it does not install, download, delete, or register. It is a package of its own, built by its own Cargo command, so it carries none of the application's features.
- **The version folder layout is a compatibility promise.** A launcher already installed understands what a newer application writes, and a test holds it to a stored layout.
- **The mechanism is callable before a kernel starts,** and takes its download as a function. HTTPS is a feature. The bridge module runs requests off the frame thread and answers with results.
- **The application fixes identity, release source, and desktop integration when it composes.** A guest chooses an action, never a URL, executable, registration, or path.
- **Names of executables avoid `install`, `update`, `setup`, and `patch`.** Windows takes such a program for an installer and asks for elevation, test binaries included. The rule holds for the crates and test files here and for the names an application gives its launcher and itself.

## Rationale

- One composition path makes module selection, permissions, and packaging explicit where their consequences are.
- One owner of the layout means the half that writes folders and the half that reads them cannot disagree.
- The dependency graph keeps the launcher small, not care.
- A guest that could choose the manifest's URL could install any program: the checksum comes from the same manifest and protects nothing.
- The file name rule was measured, on a test binary of a crate named `updater`. A manifest that asks for no elevation cannot reach test binaries.

## Rejected alternatives

- **A stock executable beside applications.** Two paths to build, document, and release.
- **Installation inside the engine's module.** The launcher would depend on the engine or repeat the layout.
- **A library for the launcher alone.** Two crates would share the layout, with neither owning it.
- **Registration in the launcher.** The one permanent file would change the desktop.
- **Self-update left to each application.** Version comparison and replacing the entry point are easy to get subtly wrong and do not differ between products.
- **An identity file read at run time.** The launcher would have to find it before it knows where anything is.
