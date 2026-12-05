# bones-module-install

Owns an application's installed lifecycle: placing the running build, desktop registration, optional autostart, release checks and staging, rollback, companion installation, and launcher refresh. The launcher remains a separate, launch-only executable.

Enable `bones-kernel`'s `install` feature and compose `InstallModule` with an `InstallConfig` using `.install(config)`. The application fixes its `AppIdentity`, current version, release source, and optional desktop `Integration` when it builds the kernel. Trusted startup code can call the module's methods before attaching it to a bus. Plain registration and autostart functions are also available without a kernel.

Enable `install-download` for built-in HTTPS release downloads. Without it, local installation, registration, and rollback remain available. A host may supply a `Fetch` implementation for another transport or for tests.

## Bus contract

`install/request` and `install/result` carry a caller-chosen request id. A guest chooses an action, never an installation identity, executable, registration, or release URL. Check and stage use the composition-fixed source; register and unregister use the composition-fixed integration. Results repeat the request id and may arrive in completion order because filesystem and network work runs off the frame thread.

Last-applied reads the version saved by the previous installed run and records the current one. A first run or a run outside an installed version folder reports no previous version.
For an existing installation, it reads the former `upgrader` state when the new `install` state is absent, then records under `install`.

## Installation handoff

Every download is checked against the manifest's `sha256`; a manifest without one is refused, so nothing is installed that TLS alone vouches for. Extraction uses an unselectable scratch directory; only a completed directory is renamed to a version-folder name. The launcher discovers the new version on its next run. The previous version remains available for recovery.

Installation mutations are serialized across module instances within the process. Retention keeps the newest two versions and preserves a running version if it is older. A process interruption can leave a scratch directory, which the launcher ignores.

The ZIP contains a version folder's contents at its root, including the application executable and, when supplied, a replacement launcher named `<launcher-stem>-launcher` with the platform executable extension. Installation gives that payload the launcher's permanent name.

## Desktop registration

Registration writes per-user application entries on Windows and Linux. It may add an "Open in" folder action when `Integration::open_label` is set. Autostart is a separate choice. Removing registration leaves the installed files intact. macOS reports registration as unsupported.

`InstallModule::uninstall` removes registration, autostart, and the installed tree when called from a process outside that tree. It refuses to delete a directory that lacks the expected launcher. A running installed application cannot remove its own executable on Windows, so its external removal step calls this method.

Run `cargo test -p bones-module-install` from the repository root. See [ADR-054](../../../docs/developer-guide/adr/ADR-054-installation-is-one-optional-module.md) for the boundary.
