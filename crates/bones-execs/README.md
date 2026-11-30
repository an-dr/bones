# bones-execs

Generates an editable Cargo package with an application and launcher binary ([ADR-055](../../docs/adr/ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md)). `bones-develop new` uses its files; a product keeps and edits the generated source. The generated binaries do not depend on `bones-execs` at runtime.

`Spec::new` takes a product name, window title, and the `bones-kernel` and `bones-launcher` dependency lines. `files` returns `Cargo.toml`, `src/main.rs`, `src/app.rs`, and `src/launcher.rs` as in-memory strings, so the caller chooses where to write them. `with_app_source` replaces the default `src/app.rs` composition for a project that needs different modules.

The generated Cargo package and app executable are named `<name>-app`; the launcher executable is `<name>-launcher`. At installation, the launcher payload becomes the stable `<name>` entry point. The product name fixes the install directory and the application's executable name, so the two binaries agree without a runtime configuration file. The generated app supports local `--install` and `--rollback`; its owner must configure a release source before offering update checks.

The kernel dependency line must enable `install` and `presentation`. The launcher binary links `bones-launcher`, never the kernel. `bones-build::NativeBuild` builds both targets and returns their artifact paths.
