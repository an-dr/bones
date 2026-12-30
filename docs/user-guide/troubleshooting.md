# Troubleshooting

This page lists problems you may meet, each with its cause and its remedy. Look at the log first: most of the causes below are named there. **bones** writes it to the terminal the application runs in. An installed application has none, so let yours [write a log file](app/composing.md#create-the-logger-and-write-a-log-file).

`bones-develop doctor` finds a missing tool and says how to install it. Start there when something does not build.

## Installing and building

| What you see                                                 | Cause                                                 | Remedy                                                                                                             |
| ------------------------------------------------------------ | ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `cargo install bones-engine-develop` finds no version        | only pre-releases are published, and Cargo skips them | add `--version <version>` with the newest from [crates.io](https://crates.io/crates/bones-engine-develop/versions) |
| the build of `sdl3-sys` fails                                | a C compiler or CMake is missing                      | run `bones-develop doctor`                                                                                         |
| on Linux, the linker or `pkg-config` misses a library        | development packages are missing                      | install the packages that `doctor` lists                                                                           |
| `can't find crate for std`, with `wasm32-wasip2`             | the WebAssembly target is missing                     | `rustup target add wasm32-wasip2`                                                                                  |
| building an extension gives a `.dll` or `.so`, not a `.wasm` | the target was not named                              | `cargo build --release --target wasm32-wasip2`                                                                     |
| `bones-develop` refuses the project                          | the project is from **bones** 6 or older              | [move it to **bones** 7](tools/migrate-to-7.md)                                                                    |
| a type or call from this guide does not exist                | its feature is off                                    | find it in the [feature list](reference/kernel-builder.md#kernel-features)                                         |

## Extensions

| What you see                                   | Cause                                                                       | Remedy                                                                                                                                                                                                                        |
| ---------------------------------------------- | --------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| the log says `failed to load`                  | the file is broken, or built for another version of the extension contract  | rebuild it with the `bones-engine-messages` version that fits; `doctor` compares them                                                                                                                                         |
| the log says `is not in the catalog`           | no file with that name is in the extensions folder                          | the name is the file name without `.wasm`; Cargo turns `-` into `_`                                                                                                                                                           |
| the log says `is already cataloged`            | two files have the same name                                                | rename or remove one                                                                                                                                                                                                          |
| the log says `quarantined`                     | the extension crashed, took too long, or sent or received too many messages | the line names the limit and the call that raises it; fix it and save the file, which reloads a WASM extension; a Lua guest needs `reload_all`. Raise a limit with the [builder](reference/kernel-builder.md#wasm-extensions) |
| an edit does not show                          | the new version failed to start, so the old one still runs                  | read the reason in the log                                                                                                                                                                                                    |
| an extension runs, but shows and hears nothing | it has no permissions                                                       | the log names each missing grant ([permissions](extensions/permissions.md))                                                                                                                                                   |
| `on_tick` never runs                           | it needs a subscription                                                     | subscribe to `core/tick` in `init`                                                                                                                                                                                            |
| memory is empty after a reload                 | a reload starts a new instance                                              | keep it as [saved state](app/saved-state.md)                                                                                                                                                                                  |

## Messages

| What you see                                                                                 | Cause                                                                           | Remedy                                                                                                         |
| -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| a message has no effect, and the log says the module that handles it is probably not enabled | the module is not composed                                                      | add its feature and its builder call                                                                           |
| the application stops at start with `two modules are named`                                  | a module is registered twice, or yours has the name of one that **bones** ships | rename yours, or leave the other out                                                                           |
| the log asks `did you mean`                                                                  | the topic is misspelt                                                           | use the name it suggests                                                                                       |
| the log says `not granted`                                                                   | the application did not grant the call                                          | add the grant the line names to the extension's [permissions](extensions/permissions.md), if it should have it |
| a direct send fails with `UnknownEndpoint`                                                   | the module or extension is missing, stopped, or not granted                     | check the composition and the log                                                                              |
| a direct send fails with `Cycle`                                                             | the endpoint is waiting for you already                                         | publish a message instead, or answer first                                                                     |

## Window, widgets, and sound

| What you see                                              | Cause                                                                   | Remedy                                                                           |
| --------------------------------------------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| the window is empty                                       | nobody draws: the extension that should did not start                   | read the log; `.required_extension(name)` turns this into an error at start      |
| a widget tree does not appear                             | it was not published this frame, or another part holds the whole window | publish it every frame; only one part may use `Root::Screen`                     |
| a picture stays on screen after its owner stopped drawing | a batch stays until it is replaced                                      | publish `gfx/clear-draw-batch`                                                   |
| a web panel does not open on Linux                        | WebKitGTK is missing                                                    | install the packages that `doctor` lists                                         |
| there is no sound                                         | the module is not composed, or the sound could not be decoded           | add `audio` and `.module(Audio::new())`; the log names a file that does not load |
| the application does not start on a machine without sound | `Audio` needs an output device when it starts                           | see the [limits of audio](app/audio.md#limits)                                   |
| there is no tray icon on GNOME                            | GNOME shows none without an extension                                   | install an AppIndicator extension                                                |

## Installed applications

| What you see                                        | Cause                                                                      | Remedy                                                                              |
| --------------------------------------------------- | -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| saved state is gone after an update                 | it was stored in the version folder                                        | [store it beside the versions](app/saved-state.md#choose-where-it-is-stored)        |
| saved state is missing after a restart              | the write failed, on a full disk for example; the log says so              | check that the folder can be written                                                |
| areas or Lua guests are not found                   | a relative path starts at the folder of the executable, not of the project | put the folder beside the executable, or give an absolute path                      |
| an update is refused                                | the release manifest has no `sha256`, or the archive does not match it     | publish the manifest again with the archive's checksum                              |
| the application starts, but a new version is broken | —                                                                          | start the launcher with `--previous`, then [roll back](app/deployment.md#roll-back) |
| the icon is missing in the Linux task bar           | the window's id differs from the desktop entry                             | give `.app_id(id)` the id the application registers with                            |

## Devtools

| What you see                     | Cause                                                 | Remedy                                                    |
| -------------------------------- | ----------------------------------------------------- | --------------------------------------------------------- |
| nothing answers at the port      | the variable was not set when the application started | start it with the variable, or use `bones-develop run`    |
| the port is already used         | another application runs with devtools                | `bones-develop run --devtools <port>`                     |
| a screenshot lacks the web panel | the canvas does not contain panels                    | use the window: `?scope=window`, or `screenshot --window` |

## Report a problem

If the cause is not here, [open an issue](https://github.com/an-dr/bones/issues) with the log, the output of `bones-develop doctor`, and the versions of the **bones** packages in your `Cargo.lock`. Known problems of **bones** itself are in the [list of known problems](../developer-guide/techdebt.md).
