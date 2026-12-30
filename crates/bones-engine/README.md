# bones-engine

The **bones** engine: the kernel, its infrastructure, and every optional module, in the one crate an application depends on.

```sh
cargo add bones-engine
```

[Composing an application](../../docs/user-guide/app/composing.md) in the user guide shows how to use it, and [bones-develop](../../docs/user-guide/bones-develop/index.md) writes a project that does. The rest of this page is for working on the crate.

Everything reachable from `bones_engine` is public API; the infrastructure and the modules are private, and an embedder reaches what the crate root exports from them.

| Folder                            | Holds                                                                                                       |
| --------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `src/kernel/`                     | the builder and `BuiltKernel`, the only code that joins modules                                             |
| [src/infra/](src/infra/README.md) | bus, logging, platform, persistence, and the frame loop                                                     |
| `src/modules/`                    | one folder per optional module, each behind a feature; the [game engine](src/modules/game_engine/README.md) |
| `src/support/`                    | plain libraries for an application's native code: `launch`, `watch`, `consent`                              |
| [src/build/](src/build/README.md) | the `build` feature: building extensions and app/launcher pairs                                             |
| [src/test/](src/test/README.md)   | the `test` feature: running one extension in a product's tests                                              |

Which folder may name which is checked by `cargo xtask lint`; the rules are in [concepts.md](../../docs/developer-guide/architecture/concepts.md#dependency-direction).

## Public shape

- Root — `Kernel`, `BuiltKernel`, `Runner`, `read_tick_dt`, and the `Error`/`Result` pair the fallible calls return.
- `wasm` (with `wasm`) — `Wasm`, the extension host module, and `ExtensionTimeouts`. The builder's extension methods register it for you (ADR-091).
- `window_manager` (with `window-manager`) — `WindowManager`, the window management module, and `native_backend`; compose it with `.module(...)` (ADR-053).
- `ai` (with `ai`, bridge module `modules/bridge_ai`) — `AiModule`, which lets the user's AI agents work with the application: it installs the instructions the application ships, such as how to sort its downloads, organize its files, or generate a widget for it. It also re-exports [bones-engine-lib-ai](../bones-engine-lib-ai/README.md) (ADR-087, ADR-071).
- `tray` (with `tray`) — `Tray`, the tray icon module; compose it with `.module(...)` after `.window(...)` (ADR-052).
- `lua` (with `lua`) — `LuaHost`, the Lua side of the extension subsystem, and `LuaControl`; compose it with `.module(...)` (ADR-091).
- `exit`, `display` — `ExitRequest` and `DisplayInfo`, the `exit-request` and `display-info` services.
- `bus` — `Module`, `ModuleContext`, `Handler`, `Envelope`, the service registry, the budget types, and (with `presentation`) `PlatformEvent` plus `offer_event`.
- `platform` (with `presentation`) — `Platform`, and `WindowSurface` for the `window-surface` service.
- `draw_target` (with `presentation`) — `DrawTarget`, `DrawTargetService`, `UiMesh`, `UiVertex`.
- `logging` — `Logger`, `LogSink`, `Level`, and the two shipped sinks.
- `messages` — the typed core messages, re-exported from `bones-engine-messages`.
- `audio` (with `audio`) — `Audio`, the sound module.
- `game_engine` (with `game-core` and the other game features) — `GameEngine`, which registers the parts of the game engine, and one module for each part: `core`, `behaviours`, `area`, `ui`, `input`, `effects`, `states`, and `inspector` (ADR-072).
- `window_control` — `WindowControl`, the `window-control` service a module reads to bring the window to the front without owning it.
- `instance`, `deployment`, `devtools` — application-shell builder methods behind features of the same name: `.single_instance(primary)` with a `Primary` from `instance::claim`, `.deployment(config)` (bridge module `modules/bridge_deployment`, ADR-071) for placement, registration, and updates, and `.devtools_from_env(variable)`. `deployment-download` adds built-in HTTPS release downloads.
- `os` (with `os`) — `OsModule` and the `OsBackend` seam a test or an application replaces; `.os()` registers the system one.
- `web` (with `web`) — `WryPresentation`, which opens web panels on an engine that runs without a window; `.web()` adds them to an application that has one.
- `build`, `test` (with `build`, `test`) — building an application and its extensions from a build script or tool, and running a built extension in a product's tests. Neither belongs in a shipped application.
- `launch`, `watch`, `consent` — plain libraries for an application's native code, behind features of the same name: starting programs and terminals, debounced folder watching, and asking the user what a guest may do. No bus module.

The surface is curated, not a glob. Adding to it is deliberate: what appears here is what the engine promises to keep working. Every public item carries documentation, and `missing_docs` is enabled so a new one cannot arrive without it.

`BuiltKernel`'s fields are public and stable, not an accident of visibility. An embedder driving its own loop needs all of them at once and takes them by destructuring; accessors would each borrow the whole value and make that impossible.

## Constraints worth knowing

Presentation *backends* are absent on purpose. `renderer`, `ui`, and `web` are selected through the builder, so an embedder composes them without ever naming their types, and they stay private. The exception is `web::WryPresentation`, for web panels on an engine that runs without a window. With the `presentation` feature, `.window(...)` brings the renderer along; `.without_renderer()` leaves the window without one, for a window that only hosts web panels or a module of the embedder's own that provides `draw-target`. `.ui()` and `.web()` add the other two. `.offscreen()` and `.offscreen_from_env(variable)` open the window in memory instead of on a display, so a renderer runs and captures frames in a test or on a machine without one.

What an embedder must be able to *name*, it can. `bus::PlatformEvent` is the argument of the hook a custom module overrides, `platform::Platform` is a value `BuiltKernel` hands back, and `Error` is what `build` and `run` fail with — so none of them require adding `sdl3` or `wasmtime` to a consumer's manifest.

When adding a public signature that mentions a type from the infrastructure, a module, or a dependency, re-export that type here too. The crate-level and `platform` documentation carry compiled examples that name every such type through `bones_engine`, so deleting a re-export stops the doc tests building rather than surfacing later as an embedder's problem. [examples/embedding/custom-engine](../../examples/embedding/custom-engine/README.md) is the fuller check — it depends on `bones-engine` alone, so a type it cannot name is a type no embedder can name.

`messages` re-exports a crate on the **ABI version line**, not this crate's engine version. `bones-engine-messages` moves only when the guest contract changes, which is why a native module and a WASM guest can share one vocabulary.

Only `presentation` is on by default; [kernel features](../../docs/user-guide/reference/kernel-builder.md#kernel-features) lists them all. Building with `--no-default-features` yields a headless engine with no presentation stack, which is the shape ADR-014 and ADR-028 exist for.
