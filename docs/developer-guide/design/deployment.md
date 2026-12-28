# Deployment design

This page describes how an application is installed, started, updated, and registered with the desktop: the library `bones-engine-lib-deployment` and the bridge module that puts it on the bus. Using it is described in the [user guide](../../user-guide/app/deployment.md).

Decisions: [ADR-086](../architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md), [ADR-071](../architecture/adr/ADR-071-portable-libraries-and-bridge-modules.md).

## Purpose

An application outside a store has to replace itself, and no running executable can overwrite its own file. Two executables that replace each other solve it, together with a folder layout in which a failed update destroys nothing. An application that never installs itself uses none of this.

## Behaviour

### Two executables

```text
<install folder>/
├── myapp.exe            the launcher: permanent, what users and shortcuts start
├── 1.3.0/               a version folder: the application and all its files
│   └── myapp-app.exe
└── 1.2.0/               the version before it
```

**The launcher** picks the newest version folder, starts the application in it, and passes the arguments on. It reads no configuration and changes nothing, because it is the one file a running application cannot simply replace: logic there would be hard to repair on users' machines.

**The application** does everything else. It also brings the launcher that fits it and, when it runs, replaces the installed one if they differ: it renames the old file, which works even while that runs, and copies the new one into its place.

### Version folders

A new version is written completely beside the old one, and only the launcher's choice makes it current. Four properties follow, and they are the reason for the layout:

- A failed or interrupted download changes nothing. The folder appears under its name only when it is complete.
- Going back needs no download: the version before is still there.
- Versions are ordered as SemVer orders them, pre-releases included.
- Two builds with the same version can lie side by side. The second gets a suffix, so a developer can install one build after another without raising the version.

The two newest folders are kept, and the running one if it is older.

### Where releases come from

A release is an archive with one version folder's content and a manifest with the version, the archive's address, and its SHA-256. By default the manifest is a file of a fixed name for each platform in the newest GitHub release. The application chooses the source when it is composed and may let its user name another. A guest never can: whoever chooses the manifest chooses the program that is installed, and the checksum comes from the same place.

### Registration

The library can add the application to the desktop's list, start it with the session, and add an entry to a folder's menu. It writes only the current user's settings and can take all of it back.

### Companions

An application may carry the release archive of another **bones** application and install it. By default one that is already there is left alone, because it updates itself; the application may ask for an older one to be brought forward. The companion registers itself with the desktop when it runs.

### On the bus

The bridge module accepts requests to check, stage, install, register, and unregister for the one identity the application fixed, and runs each on a thread of its own. It also remembers which version ran last, so an application can tell its user that it was updated.

### Installing and updating, step by step

**Starts when** the application's own code or a `deployment/request` asks for a newer release.

```mermaid
sequenceDiagram
    participant App as Application
    participant Feed as Release feed
    participant Disk as Install folder
    participant Launcher
    App->>Feed: read manifest
    App->>Feed: download archive
    App->>Disk: new version folder
    Launcher->>Disk: pick newest
```

1. The **deployment library** reads the manifest of the release source and compares its version with the running one.
2. It downloads the archive and checks its SHA-256 before anything is written.
3. It unpacks into a temporary folder and renames that to the version's own folder, beside the running one. It keeps the two newest versions, and the running one if that is older.
4. The user starts the **launcher**, which picks the newest version folder and starts the application in it.
5. The new version replaces the launcher with the one it brought, when they differ.

A first install copies the running build into its version folder and the launcher beside it.

What happens when a step fails is under [failure cases](#failure-cases).

## Interfaces

- `launcher`, all that a launcher links.
- `Installation`, for native code: every operation, callable before a kernel exists, for commands such as `--install`.
- `deployment/request` and `deployment/result` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).
- Downloading is a feature of its own, and an application may supply its own function instead.

The layout of the install folder is a promise between versions: an old launcher must understand what a newer application writes. A test keeps it to a stored example.

## Failure cases

| What fails                                                | What happens                                                                         |
| --------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| The manifest is missing, has no checksum, or is not newer | An error, or the answer that nothing is newer; nothing is written                    |
| The archive does not match its checksum                   | It is refused before anything is unpacked                                            |
| The archive contains a path that leads outside            | It is refused, and what was unpacked is removed                                      |
| The new version does not start                            | The launcher's `--previous` starts the one before, which can then remove the new one |
| Only one version is installed and removal is asked for    | It is refused                                                                        |
| The launcher cannot be replaced                           | The old one stays, and the application runs                                          |
| There is no feed, or the download fails                   | An error; nothing on disk has changed                                                |
| Unpacking is interrupted                                  | Only the temporary folder is left, which is never treated as a version               |

## Limits

- Windows takes a program for an installer, and asks for administrator rights, when its file name contains `install`, `update`, `setup`, or `patch`. Test executables are affected too, so none here uses these words.
- A running application cannot remove itself on Windows; removal has to run from outside the install folder.
- macOS is neither built nor tested. There is no registration for it and no platform name in a release.
- Extensions installed apart from the version folder are not updated with it. An update that changes the guest contract leaves them behind, and they are refused when loaded.
