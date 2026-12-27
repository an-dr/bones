# Composing the kernel

Your application's `main` builds a `Kernel`, picks the modules it needs, and runs it. This page covers that builder and how to write a module of your own, which is how most application code joins the bus.

**Crate:** `bones-engine` · **Builder:** `Kernel::new()` · **Examples:** [examples/embedding/](../../../examples/README.md)

## The idea

Building a kernel is two decisions, and they are independent:

- **Compile it in** — a Cargo feature of `bones-engine`, such as `web` or `game-ui`. Only what you enable is built and linked.
- **Register it** — a builder call, such as `.web()`. A module compiled in but never registered costs nothing at run time.

The builder calls read like a description of the program:

<!-- generated: snippet examples/guide/app/src/composing.rs#chain -->

```rust
Kernel::new()
    .window("Notes", 900, 600) // a window and the renderer that draws into it
    .ui() // desktop widgets
    .module(Tray::new(logger, icon, "Notes")) // any module, built in or yours
    .run()?; // the frame loop, until the window closes
```

<!-- /generated -->

Order matters in one way: modules draw in the order they are registered and are offered input in reverse, so the last one composed draws on top and sees input first.

## Try it

`bones-develop new` writes a working composition in `app/src/app.rs`. To start from nothing, a window with desktop widgets is three calls:

<!-- generated: snippet examples/guide/app/src/composing.rs#hello -->

```rust
fn main() -> bones_engine::Result<()> {
    bones_engine::Kernel::new()
        .window("Hello", 800, 600)
        .ui()
        .run()
}
```

<!-- /generated -->

Then add your own module (below) and publish a widget tree from it ([widget UI](ui.md)).

## How to

### Write your own module

A module is a type that implements `Module` (its name and setup) and `Handler` (what it does with each message). This one opens a menu when the `menu` action is pressed, trimmed from the [slots example](../../../crates/bones-engine/examples/slots.rs):

<!-- generated: snippet examples/guide/app/src/composing.rs#module -->

```rust
use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine::messages::actions::Pressed;
use bones_engine::messages::game_ui::Show;
use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};

const NAME: &str = "menu";

#[derive(Default)]
struct Menu {
    bus: Option<Bus>,
}

impl Menu {
    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish(Envelope {
                topic: M::TOPIC.into(),
                sender: NAME.into(),
                correlation: None,
                payload: message.encode(),
            });
        }
    }
}

impl Module for Menu {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned(); // to publish later
        ctx.subscribe(Pressed::TOPIC);
        Ok(())
    }
}

impl Handler for Menu {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == Pressed::TOPIC
            && Pressed::decode(&envelope.payload).is_ok_and(|pressed| pressed.action == "menu")
        {
            self.publish(&Show {
                screen: NAME,
                document: MENU,
            });
        }
    }
}
```

<!-- /generated -->

Register it with `.module(Menu::default())`. Its name is its bus endpoint: other parts can send to it, and an area or a state stack can name it as their controller.

### Run without a window

Leave out `.window(...)` and the kernel runs headless: the bus, the frame loop, and every module that does not draw. That is the shape of a test, a server, or a tool that only hosts extensions. `.offscreen()` keeps a window and a renderer but draws into memory, so screenshots work on a machine with no display; `.offscreen_from_env("MY_OFFSCREEN")` does that only when the variable is set.

### Keep saved state somewhere specific

`.saves_dir(path)` chooses where the `persistence` endpoint keeps each endpoint's saved state. `.read_only_persistence()` reads it without writing, for a second instance or a test.

### Give extensions a folder to read

`.files_root(path)` lets extensions read files inside that one folder through the `files` endpoint, and nowhere else.

### Run your own loop

`.build()` returns a `BuiltKernel` instead of running: `kernel.step(dt)` runs one frame, `kernel.runner.bus()` publishes, and `kernel.registry` answers direct sends. Tests use this to drive a kernel frame by frame.

## Reference

### Builder

| Call                                                  | Does                                                                                      |
| ----------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `.window(title, w, h)`, `.min_window_size(w, h)`      | opens the window, with the renderer                                                       |
| `.without_renderer()`                                 | a window with no renderer, for web panels or your own drawing module                      |
| `.offscreen()`, `.offscreen_from_env(var)`            | draws into memory instead of a display                                                    |
| `.ui()`, `.ui_kind(kind)`, `.ui_native_look(bool)`    | [desktop widgets](ui.md), a widget kind of your own, the desktop look                     |
| `.web()`                                              | [web panels](web.md)                                                                      |
| `.os()`                                               | [clipboard, browser, dialogs, fetch](os.md) for extensions                                |
| `.game_engine(engine)`                                | [the game engine](../game-engine/index.md)                                                |
| `.module(module)`                                     | any module: audio, [AI support](../ai/setup.md), tray, window manager, Lua host, your own |
| `.single_instance(primary)`                           | [one instance per user](single-instance.md)                                               |
| `.deployment(config)`, `.app_id(id)`                  | [installation and updates](install.md)                                                    |
| `.devtools_from_env(var)`, `.devtools_redacting(f)`   | [devtools](../tools/devtools.md), when the variable holds a port                          |
| `.extensions_dir(path)` and the other extension calls | [WASM extensions](../extensions/wasm.md)                                                  |
| `.saves_dir(path)`, `.read_only_persistence()`        | saved state                                                                               |
| `.files_root(path)`                                   | the folder extensions may read                                                            |
| `.logger(logger)`, `.tick_hz(hz)`                     | where logs go; the fixed tick rate                                                        |
| `.build()`, `.run()`                                  | a kernel to drive yourself; or run it until it exits                                      |

### Kernel features

| Feature                                                                                                                   | Brings                                                                     |
| ------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `presentation`                                                                                                            | window, renderer, widgets                                                  |
| `web`                                                                                                                     | web panels                                                                 |
| `audio`                                                                                                                   | sound                                                                      |
| `os`                                                                                                                      | desktop capabilities for extensions                                        |
| `wasm`, `lua`                                                                                                             | the extension hosts                                                        |
| `game`                                                                                                                    | all 2D game engine parts plus `audio` (leaves `area-scripts` opt-in)       |
| `game-core`, `game-ui`, `gameplay`, `area`, `area-scripts`, `game-input`, `game-effects`, `game-states`, `game-inspector` | individual game engine parts                                               |
| `tray`, `window-manager`                                                                                                  | the tray icon; the desktop's windows                                       |
| `instance`, `deployment`, `deployment-download`                                                                           | single instance; installation and updates                                  |
| `ai`                                                                                                                      | [AI support](../ai/setup.md) and agents' progress                          |
| `devtools`                                                                                                                | the local control channel                                                  |
| `launch`, `watch`, `consent`                                                                                              | libraries: start programs, watch folders, ask the user what a guest may do |
| `test`, `test-render`                                                                                                     | for tests only: [the extension test harness](../tools/testing.md)          |
| `build`                                                                                                                   | for build scripts and tools: builds an application and its extensions      |

Only `presentation` is on by default; the rest are off. `--no-default-features` builds a headless kernel.

## Go deeper

- [bones-engine](../../../crates/bones-engine/README.md) — the crate's public API, module by module.
- [Design: modules](../../developer-guide/design/modules.md) — the module contract, frame phases, and services.
- [examples/embedding/custom-engine](../../../examples/embedding/custom-engine/README.md) — a composition that names every type an application needs.
