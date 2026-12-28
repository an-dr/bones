# Move from bones 6 to bones 7

Bones 7 is the same engine in fewer packages. Most of the move is renaming: dependencies in the manifests, and paths in the source. Extension files and saved data keep working, and most core messages are unchanged; the one wire break is `install/*` moving to `deployment/*` in ABI `4.0.0-pre.1`, so extensions that exchange update messages rebuild against the new ABI.

`bones-develop` 1.0 works with bones 7 only, and `bones-develop upgrade` cannot cross this step. Do it by hand once; `upgrade` works again afterwards. A project without an `app/` folder is older still: follow [Migrate to application executables](migrate-to-app-executables.md) instead.

## 1. Make a project to copy from

```sh
cargo install --git https://github.com/an-dr/bones bones-engine-develop
bones-develop new reference --kind game   # or app, egui, web: what your project is
```

Run this outside your project. The result has the dependency lines, with matching engine and ABI tags, and the `launcher/` package used below.

## 2. Change the dependencies

| In bones 6                          | In bones 7                                                                               |
| ----------------------------------- | ---------------------------------------------------------------------------------------- |
| `bones-kernel`                      | `bones-engine`                                                                           |
| `bones-messages`                    | `bones-engine-messages`                                                                  |
| `bones-test`                        | `bones-engine` with `default-features = false, features = ["test"]`, in the tests' crate |
| `bones-test` with `render`          | the same, with `test-render`                                                             |
| `bones-build`                       | `bones-engine` with `default-features = false, features = ["build"]`                     |
| `bones-execs`, `bones-versioning`   | `bones-engine-lib-deployment`                                                            |
| `bones-ai`                          | `bones-engine-lib-ai`                                                                    |
| any other, such as `bones-module-*` | `bones-engine` with the module's feature                                                 |

- **Default features are fewer.** `bones-engine` enables only `presentation`. Add `audio` and `game-core` if the application uses them, or `game` for the whole game engine with audio.
- **Tags.** The engine and the libraries use the engine tag (`v7…`); `bones-engine-messages` in an extension uses the ABI tag (`abi-v4.0…`). Copy both from the reference project.
- **A submodule** keeps working: check out the engine tag in it and change the paths, such as `bones/crates/bones-kernel` to `bones/crates/bones-engine`. Bones has no submodules of its own any more.

## 3. Give the launcher its own package

Bones 6 built the launcher as a second program of `app/`. It is now a package, so it carries none of the application's features:

1. Move `app/src/launcher.rs` to `launcher/src/main.rs`.
2. Copy `launcher/Cargo.toml` from the reference project and put your project's name in it. The package name stays `<name>-launcher`.
3. Remove both `[[bin]]` sections and the `bones-execs` dependency from `app/Cargo.toml`.
4. Add `"launcher"` to `members` in the root `Cargo.toml`.

`bones-develop build` builds the two with separate commands. In a build script of your own, do the same.

## 4. Rename in the source

| In bones 6                                                    | In bones 7                                                              |
| ------------------------------------------------------------- | ----------------------------------------------------------------------- |
| `bones_kernel::`                                              | `bones_engine::`                                                        |
| `bones_messages::`                                            | `bones_engine_messages::`                                               |
| `bones_test::App`, `bones_test::build`                        | `bones_engine::test::App`, `bones_engine::test::build`                  |
| `bones_test::messages::`                                      | `bones_engine::messages::`                                              |
| `bones_build::`                                               | `bones_engine::build::`                                                 |
| `bones_execs::launcher::`                                     | `bones_engine_lib_deployment::launcher::`                               |
| `bones_ai::`                                                  | `bones_engine_lib_ai::`, or `bones_engine::ai::` in the engine          |
| `bones-ai` CLI executable                                     | removed; use `bones-engine-lib-ai` in Rust or `@bones-engine/lib-ai`    |
| `InstallModule` / `InstallModule::new(config).install()`      | `DeploymentModule` for the bus; `Installation::new(config).install()` … |
| `bones_engine_messages::install::` / `Inbound::InstallResult` | `bones_engine_messages::deployment::` / `Inbound::DeploymentResult`     |
| `install/request`, `install/result`, endpoint `"install"`     | `deployment/request`, `deployment/result`, endpoint `"deployment"`      |
| `Permissions::deny(["install/*"])`                            | `Permissions::deny(["deployment/*"])`                                   |

`Installation`, in `bones_engine::deployment`, does the work that needs no running kernel. On the builder, `.install(config)` is renamed to `.deployment(config)` (feature `deployment`, and `deployment-download` for built-in HTTPS).

The game engine's modules nest under `bones_engine::game_engine`. The 7.0.0 pre-releases had them at the root of `bones_engine`, under the names of bones 6. Features and endpoints keep their names:

| In bones 6                    | In bones 7                             |
| ----------------------------- | -------------------------------------- |
| `bones_kernel::game_core`     | `bones_engine::game_engine::core`      |
| `bones_kernel::game_ui`       | `bones_engine::game_engine::ui`        |
| `bones_kernel::input_actions` | `bones_engine::game_engine::input`     |
| `bones_kernel::gameplay`      | `bones_engine::game_engine::gameplay`  |
| `bones_kernel::area`          | `bones_engine::game_engine::area`      |
| `bones_kernel::effects`       | `bones_engine::game_engine::effects`   |
| `bones_kernel::inspector`     | `bones_engine::game_engine::inspector` |
| `bones_kernel::states`        | `bones_engine::game_engine::states`    |

A type of an internal crate that `bones_engine` does not export is private in bones 7. [Open an issue](https://github.com/an-dr/bones/issues) if your application needs one.

## 5. Check

```sh
cargo test
bones-develop doctor
bones-develop watch
```

Then run `bones-develop upgrade <tag>` with the tag you pinned: it changes no pin and refreshes `AGENTS.md` and `.mcp.json`.
