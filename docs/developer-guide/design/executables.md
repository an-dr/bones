# Application executables

Each product owns an editable application executable and a small launcher, generated together by `bones-engine-execs` ([ADR-055](../adr/ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md)).

## Generated package

`bones-engine-execs` produces source files and a manifest for one Cargo package with two binary targets. The application target owns `main`, composes `bones-engine`, and enables installation commands. The launcher target links only `bones-engine-execs`, whose `launcher` module selects an installed version and forwards the application's arguments. Applications may replace the generated application source and add modules without changing the launcher. `bones-engine-build` builds both targets and returns their artifact paths.

One generated identity names the application executable, launcher payload, per-user install folder, and install override variable. The manifest's binary names, the launcher's selected application name, and the application's `AppIdentity` derive from that identity. The app package is `<name>-app`, distinct from a WASM extension package named `<name>` in the same workspace. The generator rejects names that cannot be used as Cargo package and executable names before writing any file.

The generated launcher and install commands are present by default. A fresh application has no release feed until its owner chooses one; installation and rollback work locally. The owner supplies a release source before enabling update checks or downloads. The launcher stays independent of the kernel and never fetches or mutates a release.

`bones-engine-execs` returns the files to its caller rather than writing into a project itself. `bones-develop new` places them in the project in its own project-creation step. Existing projects migrate by following the manual guide; the generator does not rewrite user code.
