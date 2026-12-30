# Move to bones 7

This page shows how to bring a project from **bones** 6, or one from before that without an `app/` folder, to **bones** 7.

Most of the work is renaming: dependencies in the manifests and paths in the source. Saved data keeps working, except that a game has to [rename one file](#6-keep-the-save-slots-of-a-game). Every WASM extension needs a new build: the application refuses one made for **bones** 6, and its log says so. An extension or Lua guest also [needs grants now](#5-grant-what-each-extension-needs): without them it runs, but does nothing you can see.

`bones-develop` 1 works with **bones** 7 only and does not change your project for you. Do these steps once, by hand.

## 1. Make a project to copy from

```sh
cargo install bones-engine-develop
bones-develop new reference --extension   # leave it out if your product has no WASM extension
```

While **bones** 7 is a pre-release, add `--version <version>` to the first command. Run the second one outside your project. The result has the right dependency lines and the packages used below.

**Your project has no `app/` folder?** Then it ran on a ready-made engine, and in **bones** 7 the application is your own. Do this first:

1. Copy `app/` and `launcher/` from the reference project, and add both to `members` in the root `Cargo.toml`. Keep your `extension/`, `checks/`, and assets.
2. Give the two packages your project's name: `<name>-app` and `<name>-launcher`.
3. In `app/src/app.rs`, add the modules your product needs. An extension that opens a web page needs the kernel's `web` feature and `.web()`. Carry over what matters from the old `bones.toml` as [builder calls](../reference/kernel-builder.md), then delete that file.
4. In `app/src/main.rs`, set the name to install under, and [where releases come from](../app/deployment.md) if you offer updates.

Then continue with step 2 for your extension and its checks, and skip step 3.

## 2. Change the dependencies

| In **bones** 6                      | In **bones** 7                                                                             |
| ----------------------------------- | ------------------------------------------------------------------------------------------ |
| `bones-kernel`                      | `bones-engine`                                                                             |
| `bones-messages`, `bones-wasm-sdk`  | `bones-engine-messages`, with its `guest` feature in an extension                          |
| `bones-test`                        | `bones-engine` with `default-features = false, features = ["test"]`, in the tests' crate   |
| `bones-test` with `render`          | the same, with `test-render`                                                               |
| `bones-build`                       | `bones-engine` with `default-features = false, features = ["build"]`                       |
| `bones-execs`, `bones-versioning`   | `bones-engine-lib-deployment`                                                              |
| `bones-ai`                          | `bones-engine-lib-ai`                                                                      |
| any other, such as `bones-module-*` | `bones-engine` with the module's [feature](../reference/kernel-builder.md#kernel-features) |

- **They come from crates.io.** Replace each `git` and `tag` with the version from the reference project. The packages have versions of their own, so the numbers differ.
- **Default features are fewer.** `bones-engine` enables only `presentation`. Add `audio` and `game-core` if the application uses them, or `game` for the whole game engine with audio.
- **A submodule** keeps working: check out the engine's tag in it and change the paths, such as `bones/crates/bones-kernel` to `bones/crates/bones-engine`. **bones** has no submodules of its own any more.

## 3. Give the launcher its own package

Bones 6 built the launcher as a second program of `app/`. It is now a package, so it carries none of the application's features:

1. Move `app/src/launcher.rs` to `launcher/src/main.rs`.
2. Copy `launcher/Cargo.toml` from the reference project and put your project's name in it. The package name stays `<name>-launcher`.
3. Remove both `[[bin]]` sections and the `bones-execs` dependency from `app/Cargo.toml`.
4. Add `"launcher"` to `members` in the root `Cargo.toml`.

`bones-develop build` builds the two with separate commands. In a build script of your own, do the same.

## 4. Rename in the source

| In **bones** 6                                                    | In **bones** 7                                                                                                                      |
| ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `bones_kernel::`                                                  | `bones_engine::`                                                                                                                    |
| `bones_messages::`                                                | `bones_engine_messages::`                                                                                                           |
| `bones_test::App`, `bones_test::build`                            | `bones_engine::test::App`, `bones_engine::test::build`                                                                              |
| `bones_test::messages::`                                          | `bones_engine::messages::`                                                                                                          |
| `bones_build::`                                                   | `bones_engine::build::`                                                                                                             |
| `bones_execs::launcher::`                                         | `bones_engine_lib_deployment::launcher::`                                                                                           |
| `bones_ai::`                                                      | `bones_engine_lib_ai::`, or `bones_engine::ai::` in the engine                                                                      |
| `bones-ai` CLI executable                                         | removed; use `bones-engine-lib-ai` in Rust or `@bones-engine/lib-ai`                                                                |
| `InstallModule` / `InstallModule::new(config).install()`          | `DeploymentModule` for the bus; `Installation::new(config).install()` …                                                             |
| `bones_engine_messages::install::` / `Inbound::InstallResult`     | `bones_engine_messages::deployment::` / `Inbound::DeploymentResult`                                                                 |
| `install/request`, `install/result`, endpoint `"install"`         | `deployment/request`, `deployment/result`, endpoint `"deployment"`                                                                  |
| a message on `persistence/save`; an empty send to `persistence`   | `bus::save_state`, `bus::load_state`; `Registry::save_state`, `Registry::load_state`; in Lua `bones.save_state`, `bones.load_state` |
| `Permissions::deny([…])`, `consent.deny_list(…)`                  | [grants](../extensions/permissions.md): `Permissions::none().ui()…`, `consent.grants(…)`; `Permissions::all()` is the old default   |
| `os::Request` with `os::Action`                                   | `ClipboardRequest`, `OpenRequest`, `DialogRequest`, or `FetchRequest`, each with its own action and topic                           |
| `subscribe::<os::Reply>()`, `subscribe::<os::Result>()`           | `subscribe::<os::Reply>()`: answers come on `os/<extension>/reply`, without `requester`; `os/result` is removed                     |
| `KeyPressed { key }`, `Event::KeyPressed { key }` on `ui/key`     | the same with `modifiers`; `Ctrl+S` and function keys now arrive while a text field has the focus                                   |
| an extension named `My Game.wasm`, `Hello.wasm`, or `web.wasm`    | the same with a name of `a` to `z`, `0` to `9`, `_`, and `-` that no part of the engine has; its saved state is under the name      |
| `App::load(&wasm)`, `App::rendered(&wasm, w, h)`                  | `App::load(&wasm, permissions)`, `App::rendered(&wasm, permissions, w, h)`, with the permissions of the application                 |
| an `OsBackend` of your own                                        | the same with `save_file`                                                                                                           |
| `ui/clicked` and other `ui/*` events, subscribed to by topic      | `ui/<extension>/clicked`; `bus::subscribe::<Clicked>()` puts the name in                                                            |
| `SendError::Timeout`, `Envelope::correlation`                     | removed: a send has no deadline of its own, and a reply carries its `request_id`                                                    |
| `bones-develop plugin`, `bones-develop watch`                     | `bones-develop ai-plugin`; `bones-develop run`, which builds once and does not watch                                                |
| `schemas/area.schema.json`, `schemas/game-ui.schema.json`         | `schemas/game-engine-area.schema.json`, `schemas/game-engine-ui.schema.json`                                                        |
| a `match` on `ui::Event`, `Layout`, or another enum that may grow | the same with a `_` arm                                                                                                             |

`Installation`, in `bones_engine::deployment`, does the work that needs no running kernel. On the builder, `.install(config)` is renamed to `.deployment(config)` (feature `deployment`, and `deployment-download` for built-in HTTPS).

The modules of the game engine are now under `bones_engine::game_engine`. The first pre-releases of 7.0.0 had the modules at the root of `bones_engine`, under their old names:

| In **bones** 6                | In **bones** 7                          |
| ----------------------------- | --------------------------------------- |
| `bones_kernel::game_core`     | `bones_engine::game_engine::core`       |
| `bones_kernel::game_ui`       | `bones_engine::game_engine::ui`         |
| `bones_kernel::input_actions` | `bones_engine::game_engine::input`      |
| `bones_kernel::gameplay`      | `bones_engine::game_engine::behaviours` |
| `bones_kernel::area`          | `bones_engine::game_engine::area`       |
| `bones_kernel::effects`       | `bones_engine::game_engine::effects`    |
| `bones_kernel::inspector`     | `bones_engine::game_engine::inspector`  |
| `bones_kernel::states`        | `bones_engine::game_engine::states`     |

Every part of the game engine now has one name that starts with `game-`. It is the endpoint, the prefix of the topics, the Cargo feature, and, with `_` for `-`, the module in `bones_engine_messages`. `game-core` and `game-ui` had such names already. The others changed:

| Endpoint and topics in **bones** 6 | Feature in **bones** 6 | Endpoint, topics, and feature in **bones** 7    | Message module in **bones** 7 |
| ---------------------------------- | ---------------------- | ----------------------------------------------- | ----------------------------- |
| `actions`, `actions/*`             | `game-input`           | `game-input`, `game-input/*`                    | `game_input`                  |
| `area`, `area/*`                   | `area`, `area-scripts` | `game-area`, `game-area/*`; `game-area-scripts` | `game_area`                   |
| `effects`, `effects/*`             | `game-effects`         | `game-effects`, `game-effects/*`                | `game_effects`                |
| `gameplay`, `gameplay/*`           | `gameplay`             | `game-behaviours`, `game-behaviours/*`          | `game_behaviours`             |
| `inspector`, `inspector/*`         | `game-inspector`       | `game-inspector`, `game-inspector/*`            | `game_inspector`              |
| `states`, `states/*`               | `game-states`          | `game-states`, `game-states/*`                  | `game_states`                 |

Look for these names in Rust, in Lua and area scripts, in permissions, and where code compares a message's `sender`. `GameEngine::gameplay()` is now `GameEngine::behaviours()`, and the type `Gameplay` is `Behaviours`. The topic `game/event` and the JSON of areas and screens did not change.

A type of an internal crate that `bones_engine` does not export is private in **bones** 7. [Open an issue](https://github.com/an-dr/bones/issues) if your application needs one.

## 5. Grant what each extension needs

In **bones** 6 an extension could do everything that you did not deny. Now it can do nothing until you grant it. For each extension and Lua guest, add its [grants](../extensions/permissions.md) in `app/src/app.rs`:

```rust
.extension_permissions("notes", Permissions::none().ui().saved_state())
```

Start the application and read its log: each refused call names the grant to add. `Permissions::all()` is how **bones** 6 behaved.

Three more things behave differently without a compile error:

- **Relative folders start at the executable**, not at the folder the program was started from, for `LuaHost::guests_dir`, `Areas::new`, and `Areas::assets` too. Put the folders beside the executable, or give absolute paths.
- **Lua `require` stays in the guest's own folder**, and `package` is gone. Copy shared files into each guest.
- **Two modules with one name** make `build` return an error.

## 6. Keep the save slots of a game

Saved state is stored in a file named after its endpoint, so flags and save slots of areas move from `area.bin` to `game-area.bin`. Without this step your players start with empty slots. Rename the file before the kernel is built, in the folder you give to `.saves_dir(...)`:

```rust
let (old, new) = (saves.join("area.bin"), saves.join("game-area.bin"));
if old.is_file() && !new.exists() {
    std::fs::rename(old, new)?;
}
```

An application without areas has nothing to rename.

## 7. Check

```sh
bones-develop doctor
cargo test
bones-develop run
```

`doctor` compares the versions of your packages. Then copy `AGENTS.md` and `.mcp.json` from the reference project, and put your own additions back.
