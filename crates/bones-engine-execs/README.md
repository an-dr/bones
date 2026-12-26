# bones-engine-execs

Generates an editable Cargo package with an application and launcher binary ([ADR-055](../../docs/developer-guide/adr/ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md)). `bones-develop new` uses its files; a product keeps and edits the generated source. The generated binaries do not depend on `bones-engine-execs` at runtime.

`Spec::new` takes a product name, window title, and the `bones-engine` and `bones-engine-execs` dependency lines. `files` returns `Cargo.toml`, `src/main.rs`, `src/app.rs`, and `src/launcher.rs` as in-memory strings, so the caller chooses where to write them. `with_app_source` replaces the default `src/app.rs` composition for a project that needs different modules.

The generated Cargo package and app executable are named `<name>-app`; the launcher executable is `<name>-launcher`. At installation, the launcher payload becomes the stable `<name>` entry point. The product name fixes the install directory and the application's executable name, so the two binaries agree without a runtime configuration file. The generated app supports local `--install` and `--rollback`; its owner must configure a release source before offering update checks.

The kernel dependency line must enable `install` and `presentation`. The launcher binary links `bones-engine-execs`, never the kernel. `bones-engine-build::NativeBuild` builds both targets and returns their artifact paths.

## Launcher runtime

`bones_engine_execs::launcher` is what a generated launcher runs. Its only bones dependency is [bones-engine-lib-deployment](../bones-engine-lib-deployment/src/lib.rs); it links no kernel, archive handling, or HTTP client. The launcher calls `run(app_exe, install_dir, args)` with its own directory as the installation root.

The launcher forwards application arguments unchanged. Its one selection flag, `--previous`, launches the second-newest installed version and forwards the remaining arguments. It never deletes a version. Application help, version reporting, installation, and rollback belong to the application. `report_error` writes a failure to standard error, or on Windows to the console the launcher was started from, since a release launcher has none of its own.

## Icons

Explorer, the taskbar, and Start Menu shortcuts show the icon embedded in an executable, and SDL gives the application's window the icon of its own executable. A Windows application therefore embeds its `.ico` in both binaries it ships, the launcher and the application, from each crate's `build.rs`:

```rust
// build.rs of the launcher crate, and of the application crate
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

with `winresource` as a build dependency. Linux and macOS take the icon from the desktop registration instead (`Integration::icon_png` in the install module).

Run `cargo test -p bones-engine-execs` from the repository root. See [ADR-039](../../docs/developer-guide/adr/ADR-039-versioning-is-pure-the-launcher-launches-and-the-upgrade-module-owns-installation.md) for the launcher's boundary and [ADR-055](../../docs/developer-guide/adr/ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md) for why it lives here.
