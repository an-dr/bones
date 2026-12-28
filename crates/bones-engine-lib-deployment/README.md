# bones-engine-lib-deployment

Ships a desktop application that upgrades itself: a small permanent launcher, one folder per installed version, and the installation, update, rollback, and desktop registration around them ([ADR-086](../../docs/developer-guide/architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md)). It works without the engine, so any Rust program can use it. In a **bones** application, `bones-engine`'s `deployment` feature puts it on the bus; [installing and updating](../../docs/user-guide/app/deployment.md) in the user guide shows that.

| Feature    | Provides                                                                       | Used by                                |
| ---------- | ------------------------------------------------------------------------------ | -------------------------------------- |
| always on  | `launcher`, `folders`, `versions`: which version is installed, and starting it | the launcher                           |
| `install`  | `install`: placement, update checks, staging, rollback, desktop registration   | the application                        |
| `download` | `install`, with release downloads over HTTPS                                   | an application that updates from a URL |

```sh
cargo add bones-engine-lib-deployment --features download   # the application
cargo add bones-engine-lib-deployment                       # the launcher
```

In the application:

```rust
use bones_engine_lib_deployment::install::{AppIdentity, InstallConfig, Installation, ReleaseSource};

let installation = Installation::new(InstallConfig::new(
    AppIdentity {
        install_dir_name: ".myapp",
        install_env_var: "MYAPP_INSTALL_DIR",
        launcher_stem: "myapp",
        app_stem: "myapp-app",
    },
    ReleaseSource::GitHub { owner: "me".into(), repo: "myapp".into(), app: "myapp".into() },
    env!("CARGO_PKG_VERSION"),
));
if let Some(version) = installation.stage()? {
    println!("{version} starts next time");
}
```

With `install` alone, give `InstallConfig::fetch` a `Fetch` of your own. Placement, rollback, and registration need none.

## Release manifest

A release is a ZIP per platform and a JSON manifest beside it. `ReleaseSource::GitHub` reads `myapp-<platform>.json` from the latest release, for `windows-x64`, `windows-arm64`, and `linux-x64`; `ReleaseSource::Url` reads the manifest at that address.

```json
{
  "version": "1.3.0",
  "url": "https://github.com/me/myapp/releases/download/v1.3.0/myapp-windows-x64.zip",
  "sha256": "<the ZIP's SHA-256 in hexadecimal>"
}
```

All three are required.

## The launcher

A launcher calls `launcher::run(app_exe, install_dir, args)` with its own directory as the installation. It starts the newest version and forwards the arguments unchanged. Its one flag, `--previous`, starts the second newest instead. It changes nothing on disk. `launcher::report_error` writes a failure to standard error, or on Windows to the console the launcher was started from, since a release launcher has none of its own.

**Give the launcher a package of its own and build it with its own Cargo command.** It then links the default features only: no archive or network code, and never the engine. In one command with the application, Cargo would compile this crate once, with the application's features.

### Icons

Explorer, the taskbar, and Start Menu shortcuts show the icon embedded in an executable, and SDL gives the application's window the icon of its own executable. A Windows application therefore embeds its `.ico` in both binaries it ships, the launcher and the application, from each package's `build.rs`:

```rust
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .compile()
            .expect("failed to embed the Windows icon");
    }
}
```

with `winresource` as a build dependency. Linux takes the icon from the desktop registration instead (`Integration::icon_png`).

## Version folders

- A folder is named by its SemVer version, with an optional `~instance` that tells two builds of one version apart: `1.2.3-rc.1+build.7~abcdef`. Anything else in the installation is ignored.
- SemVer precedence decides which is newest, so build metadata does not count. Equal versions are ordered by modification time, then by path.
- Versions need `major.minor.patch`. `versions` re-exports `Version` and `Error` from `semver`, and never touches the filesystem.
- **The layout is a compatibility promise.** An installed launcher starts what a newer application writes. `tests/stored_layout.rs` holds both halves to a stored layout; add a layout there, never edit one.

## Working on it

- Why two executables and version folders: [deployment design](../../docs/developer-guide/design/deployment.md).
- **Downloads.** Every one is checked against the manifest's `sha256`, and a manifest without one is refused. Extraction uses a scratch directory; only a completed one is renamed to a version folder. An interruption can leave a scratch directory, which the launcher ignores.
- **Archives.** The ZIP holds a version folder's contents at its root: the application executable and, when supplied, a replacement launcher named `<launcher-stem>-launcher` with the platform's extension. Installing gives that payload the launcher's permanent name.
- **Changes** to an installation take turns within the process. The newest two versions are kept, and a running one if it is older.
- **Registration** writes per-user entries on Windows and Linux, with an optional "Open in" folder action; autostart is separate. macOS reports it as unsupported. `uninstall` refuses a directory without the expected launcher, and must run from outside the installation.
- **File names.** Windows asks for elevation when an executable's name contains `install`, `update`, `setup`, or `patch`, so no test file here may.

Run `cargo test -p bones-engine-lib-deployment` and again with `--all-features`.
