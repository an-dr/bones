# bones-launcher

Selects an installed version and starts the application inside it. Its only bones dependency is [bones-versioning](../bones-versioning/README.md); it links no kernel, archive handling, or HTTP client.

An application declares its own launcher binary and calls `bones_launcher::run(app_exe, install_dir, args)`. The reference `bones-launcher` binary uses its own directory as the installation root and reads the application stem from `UPGRADER_APP_STEM` at build time.

The launcher forwards application arguments unchanged. Its one selection flag, `--previous`, launches the second-newest installed version and forwards the remaining arguments. It never deletes a version. Application help, version reporting, installation, and rollback belong to the application.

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

with `winresource` as a build dependency. The reference `bones-launcher` binary embeds the `.ico` that `UPGRADER_LAUNCHER_ICON` names; that setting reaches only this crate's own binary, never an application's launcher crate that depends on it. Linux and macOS take the icon from the desktop registration instead (`desktop::Integration::icon_png`).

Run `cargo test -p bones-launcher` from the repository root. See [ADR-039](../../docs/adr/ADR-039-versioning-is-pure-the-launcher-launches-and-the-upgrade-module-owns-installation.md) for the boundary.
