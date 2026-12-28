# Installing and updating

This page shows how to ship an application outside a store: it installs itself for the current user, appears in the desktop's application list, checks for a newer release, downloads it safely, and can go back when a release is broken.

**Kernel feature:** `deployment` (plus `deployment-download` for built-in HTTPS) · **Builder:** `.deployment(config)` · **Example:** [self-updating-app](../../../examples/embedding/self-updating-app/README.md)

## The idea

A running program cannot overwrite its own executable, so an installed **bones** application is **two executables**:

```text
~/.myapp/
├── myapp.exe        ← the launcher: permanent, the name users run
├── 1.3.0/           ← a version folder: the application and its files
│   └── myapp-app.exe
└── 1.2.0/           ← the previous version, kept for rollback
```

- **The launcher** starts the newest version folder and exits. It reads no configuration and makes no decisions, so it almost never needs fixing.
- **The application** does the work: it checks a release manifest, downloads the archive, verifies its checksum, and unpacks it into a *new* version folder beside the running one. The launcher starts it on the next run.

An update only ever adds a folder. A failed download leaves the installation as it was, and the previous version stays on disk for rollback.

## Try it

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo xtask example self-updating-app
```

It builds the application at 1.0.0 and 1.1.0, installs 1.0.0, and publishes 1.1.0 beside it. Run the launcher it prints once to stage the update, again to see 1.1.0, then `--previous --rollback` to go back.

## How to

### Compose the module

The application fixes who it is and where its releases come from when it builds the kernel:

<!-- generated: snippet examples/guide/app/src/install.rs#compose -->

```rust
use bones_engine::deployment::{AppIdentity, InstallConfig, ReleaseSource};

const IDENTITY: AppIdentity = AppIdentity {
    install_dir_name: ".myapp",           // under the user's home
    install_env_var: "MYAPP_INSTALL_DIR", // overrides that location
    launcher_stem: "myapp",               // what users run
    app_stem: "myapp-app",                // inside each version folder
};

let source = ReleaseSource::GitHub {
    owner: "me".into(),
    repo: "myapp".into(),
    app: "myapp".into(),
};
Kernel::new()
    .deployment(InstallConfig::new(
        IDENTITY,
        source,
        env!("CARGO_PKG_VERSION"),
    ))
    .run()?;
```

<!-- /generated -->

### Write the launcher

`bones-develop new` writes a `launcher/` package beside `app/`, and `bones-develop build` builds both. By hand, the launcher is a few lines around `bones_engine_lib_deployment::launcher::run`, which picks the version folder and forwards the arguments. Copy [the example's launcher](../../../examples/embedding/self-updating-app/launcher/src/main.rs), and build both executables with matching names.

Keep the launcher in a package of its own and build it with its own `cargo` command (`cargo build --release -p myapp-launcher`). Built together with the application, it gains the application's archive and network code.

### Check for and stage an update

Publish `deployment/request` with an action and your own id; the answer comes back on `deployment/result` with the same id, once the work off the frame thread finishes:

<!-- generated: snippet examples/guide/guest/src/install.rs#request -->

```rust
use bones_engine_messages::deployment::{Action, Request};

bus::publish(&Request {
    request_id: 1,
    action: Action::Check,
});
// deployment/result, id 1: Outcome::Available { version } → ask the player, then
bus::publish(&Request {
    request_id: 2,
    action: Action::Stage,
});
// deployment/result, id 2: Outcome::Staged { version } → "restart to update"
```

<!-- /generated -->

A guest chooses only the action. The release URL, the identity, and the registration are fixed by the application, so an extension cannot make it install an arbitrary binary.

### Publish a release

A release is two files per platform: a ZIP holding a version folder's contents, and a manifest beside it:

```json
{ "version": "1.3.0", "url": "https://…/myapp-windows-x64.zip", "sha256": "…" }
```

Without the feature `deployment-download`, `Check` and `Stage` fail with a reason that names it, unless you give `InstallConfig::fetch` a downloader of your own.

With `ReleaseSource::GitHub`, the manifest is the latest release's `myapp-<platform>.json` asset, for `windows-x64`, `windows-arm64`, or `linux-x64`. A manifest without `sha256` is refused. To let a user point at another source, use `ReleaseSource::with_override(default, user_value)`.

### Install and register

`Action::Install` copies the running build into the install location; `Action::Register` adds it to the application list and, when `Integration::open_label` is set, an "Open in" action on folders. Give the integration with `InstallConfig::integration`. Unregistering leaves the files in place.

### Roll back

Start the previous version with `myapp --previous`, and let its application remove the broken newest one with `Installation::rollback`. Two versions are kept.

## Reference

| Action               | `Outcome`                             |
| -------------------- | ------------------------------------- |
| `Check`              | `Available { version }` or `UpToDate` |
| `Stage`              | `Staged { version }`                  |
| `Install`            | `Installed { fresh }`                 |
| `LastApplied`        | `LastApplied { previous, current }`   |
| `Register`           | `Registered { registered }`           |
| `Unregister`         | `Registered { registered }`           |
| `RegistrationStatus` | `Registered { registered }`           |
| any                  | `Failed { reason }`                   |

`LastApplied` tells the first run after an update, to show what changed.

<!-- generated: topics deployment/ -->

| Topic                | Fields                                                                                                | What it does                                                                                                              |
| -------------------- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `deployment/request` | `request_id`, `action`                                                                                | Asks the deployment bridge module to act on the application it runs in; answered on `deployment/result` with the same id. |
| `deployment/result`  | `request_id`, then one of: available, up-to-date, staged, installed, last-applied, failed, registered | Published by the deployment bridge module: how one request ended, with its id.                                            |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

Startup code that runs before the kernel uses the same operations as methods of `deployment::Installation`, made from the same `InstallConfig`: `check`, `stage`, `install`, `register`, `unregister`, `set_autostart`, `rollback`, `refresh_launcher`, `uninstall`, `installed_version`, `install_dir`.

## Limits

- `bones-develop` finds the two packages by name, so keep them `<name>-app` and `<name>-launcher`.
- What the application writes beside its executable stays with the old version. Keep [saved state](saved-state.md#choose-where-it-is-stored) beside the version folders.
- macOS is neither built nor tested, and has no desktop registration.
- On Windows, avoid `install`, `update`, `setup`, and `patch` in the names of your executables. The system takes such a program for an installer and asks for administrator rights.
- An extension the user added apart from the version folder is not updated with the application. When an update changes the extension contract, the application refuses the old one until it is rebuilt.
- A running application cannot delete itself on Windows: call `uninstall` from another process.

## Go deeper

- [Deployment design](../../developer-guide/design/deployment.md) — why two executables and version folders.
- Decisions: [ADR-086](../../developer-guide/architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md).
- [bones-engine-lib-deployment](../../../crates/bones-engine-lib-deployment/README.md) — the library, which also works in a program without **bones**.
