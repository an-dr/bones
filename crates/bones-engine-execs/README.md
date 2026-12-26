# bones-engine-execs

Generates an editable Cargo package with an application and launcher binary ([ADR-055](../../docs/developer-guide/adr/ADR-055-applications-own-executables-and-choose-the-extension-subsystem.md)). `bones-develop new` uses its files; a product keeps and edits the generated source. The generated binaries do not depend on `bones-engine-execs` at runtime.

`Spec::new` takes a product name, window title, and the `bones-engine` and `bones-engine-execs` dependency lines. `files` returns `Cargo.toml`, `src/main.rs`, `src/app.rs`, and `src/launcher.rs` as in-memory strings, so the caller chooses where to write them. `with_app_source` replaces the default `src/app.rs` composition for a project that needs different modules.

The generated Cargo package and app executable are named `<name>-app`; the launcher executable is `<name>-launcher`. At installation, the launcher payload becomes the stable `<name>` entry point. The product name fixes the install directory and the application's executable name, so the two binaries agree without a runtime configuration file. The generated app supports local `--install` and `--rollback`; its owner must configure a release source before offering update checks.

The kernel dependency line must enable `install` and `presentation`. The launcher binary links `bones-engine-execs`, never the kernel. `bones-engine-build::NativeBuild` builds both targets and returns their artifact paths.

`launcher` is re-exported from [bones-engine-lib-deployment](../bones-engine-lib-deployment/README.md), which describes it.

Run `cargo test -p bones-engine-execs` from the repository root.
