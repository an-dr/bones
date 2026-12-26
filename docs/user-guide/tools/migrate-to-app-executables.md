# Migrate a stock-engine project

Projects created before applications owned their executables have `extension/` and `checks/`, but no `app/`. The current `bones-develop` expects an application package and a launcher package. Migration is manual so it never rewrites product code.

1. Create a temporary project of the same kind with `bones-develop new migration-example --kind game` (use `egui` or `web` when appropriate) and the same bones tag or checkout as the existing project.
2. Copy its `app/` and `launcher/` packages into the existing project. Add `"app"` and `"launcher"` to the root workspace's `members`. Keep the old project's `extension/`, `checks/`, and product-specific assets.
3. In `app/src/app.rs`, compose the native modules the product needs. Translate useful settings from the old `bones.toml` into this source, then remove `bones.toml`. Keep `.extensions_dir(...)`, `.saves_dir(...)`, and `.install(config)` for a WASM product; add `.web()` for web panels. The package's `bones-engine` features must match the modules it composes.
4. In `app/src/main.rs`, set the product's installation identity and release source. The generated default supports local `--install` and `--rollback`, and has no remote release feed.
5. Run `cargo test`, `bones-develop build`, and `bones-develop dev`. `build` places the app, launcher, and extension in `dist/`; run the app there with `--install` to install that build.

The generated packages are `<name>-app` and `<name>-launcher`. A project whose `app/` package holds both executables moves `app/src/launcher.rs` to `launcher/src/main.rs` and gives it the generated `launcher/Cargo.toml`. The installed launcher entry is `<name>`. Rename these together if a product uses a different identity. Rust WASM guests use `bones-engine-messages` with its `guest` feature in place of `bones-wasm-sdk`.
