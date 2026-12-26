# bones-engine-module-install

Owns an application's installed lifecycle: placing the running build, desktop registration, optional autostart, release checks and staging, rollback, companion installation, and launcher refresh ([ADR-054](../../../docs/developer-guide/adr/ADR-054-installation-is-one-optional-module.md)). The launcher remains a separate, launch-only executable in `bones-engine-execs`. Reached through `bones-engine`'s `install` feature; `install-download` adds built-in HTTPS.

**Using it:** [Installing and updating](../../../docs/user-guide/app/install.md) in the user guide.

## Working on it

- Why two executables and version folders: [upgrading a shipped application](../../../docs/developer-guide/architecture/upgrading.md).
- A guest chooses an action, never an installation identity, executable, registration, or release URL; those are fixed by the composition. Keep it so: a guest that could choose the URL could install any binary ([ADR-037](../../../docs/developer-guide/adr/ADR-037-the-update-flow-is-functions-and-its-bus-module-owns-the-download.md)).
- Bus requests and trusted startup calls run the same implementation; filesystem and network work runs off the frame thread, so results arrive in completion order.
- `LastApplied` reads the former `upgrader` state when the `install` state is absent, then records under `install`.

### Installation handoff

Every download is checked against the manifest's `sha256`; a manifest without one is refused, so nothing is installed that TLS alone vouches for. Extraction uses an unselectable scratch directory; only a completed directory is renamed to a version-folder name. The launcher discovers the new version on its next run. The previous version remains available for recovery.

Installation mutations are serialized across module instances within the process. Retention keeps the newest two versions and preserves a running version if it is older. A process interruption can leave a scratch directory, which the launcher ignores.

The ZIP contains a version folder's contents at its root, including the application executable and, when supplied, a replacement launcher named `<launcher-stem>-launcher` with the platform executable extension. Installation gives that payload the launcher's permanent name.

### Registration

Registration writes per-user application entries on Windows and Linux, with an optional "Open in" folder action; autostart is separate. macOS reports registration as unsupported. `uninstall` refuses to delete a directory that lacks the expected launcher, and must run from a process outside the installed tree.

Run `cargo test -p bones-engine-module-install`.
