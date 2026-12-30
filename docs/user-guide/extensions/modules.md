# Native modules

This page shows how to add an ability of your own to the engine, as a **module**: a Rust type that is compiled into your application and joins the kernel beside the modules **bones** ships.

**Always available** · **Builder:** `.module(...)` · **Example:** [custom-engine](../../../examples/embedding/custom-engine/README.md)

## The idea

Everything in **bones** that is not the kernel itself is a module: the renderer, the widgets, sound, each part of the game engine, and the hosts that run WebAssembly and Lua. They are written against one small contract, and your module uses the same one with the same rights. It has a name on the bus, receives messages, draws, takes input, and shares typed values with other modules.

That makes a module the way to:

- **add what the engine does not have**, such as a database, a device, or a library written in Rust or C;
- **hold your application's own logic** when it is written in Rust, one module for each area of it;
- **replace a part of bones** with your own, such as the renderer;
- **give extensions an ability** that their sandbox cannot have, by answering their messages.

A module is trusted code: nothing limits it, and a crash in it is a crash of the application. For code that you want to change without rebuilding, or that others write, take a [WASM extension or a Lua guest](index.md) instead.

## Try it

This application has no window. It logs how long it has been running, once a second:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#first -->

```rust
use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};
use bones_engine::logging::Logger;
use bones_engine::messages::tick::Tick;
use bones_engine::messages::{DecodeMessage, Message};
use bones_engine::Kernel;

/// Logs how long the application has been running.
#[derive(Default)]
struct Uptime {
    logger: Logger,
    seconds: f32,
}

impl Module for Uptime {
    fn name(&self) -> &str {
        "uptime"
    }

    // Once, while the kernel is built: subscribe, and get what you need.
    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.logger = ctx.get_service::<Logger>().cloned().unwrap_or_default();
        ctx.subscribe(Tick::TOPIC);
        Ok(())
    }
}

impl Handler for Uptime {
    // For every message you subscribed to.
    fn handle(&mut self, envelope: &Envelope) {
        let Ok(tick) = Tick::decode(&envelope.payload) else {
            return;
        };
        let before = self.seconds;
        self.seconds += tick.dt;
        if self.seconds.floor() > before.floor() {
            self.logger
                .info("uptime", &format!("{} s", self.seconds.floor()));
        }
    }
}

fn main() -> bones_engine::Result<()> {
    Kernel::new().module(Uptime::default()).run()
}
```

<!-- /generated -->

Two traits make a module. `Module` gives it a name and a start, `init`. `Handler` receives the messages that `init` subscribed to. Stop the program with Ctrl+C.

## How to

### React to a message, and publish one

Get the bus in `init` and keep it. This module opens a [game screen](../game-engine/game-ui.md) when the `menu` action is pressed:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#react -->

```rust
use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext};
use bones_engine::messages::game_input::Pressed;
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
            bus.publish_message(NAME, message);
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

`publish_message` takes the module's own name first: it is the sender that receivers see. The bus delivers after your handler returns, so do not expect an effect on the next line. Which messages exist is listed on the page of each part, and all of them are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

### Define messages of your own

A message is a type with a topic, an encoder, and a decoder. Start the topic with the module's name, so it never meets one of **bones** or of another module:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#message -->

```rust
use bones_engine::messages::{
    DecodeError, DecodeMessage, EncodeMessage, Message, Reader, Writer,
};

/// Asks for a roll of `count` dice, on behalf of `player`.
pub struct Roll<'a> {
    pub count: u32,
    pub player: &'a str,
}

impl Message for Roll<'_> {
    const TOPIC: &'static str = "dice/roll"; // start it with the module's name
}

impl EncodeMessage for Roll<'_> {
    fn encode(&self) -> Vec<u8> {
        Writer::new()
            .u32(self.count)
            .bytes(self.player.as_bytes()) // text that ends the message needs no length
            .finish()
    }
}

impl<'a> DecodeMessage<'a> for Roll<'a> {
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError> {
        let mut reader = Reader::new(payload);
        Ok(Self {
            count: reader.read_u32()?,
            player: reader.read_str_rest()?,
        })
    }
}
```

<!-- /generated -->

Bones carries such a message without looking inside. When extensions should use it too, put the type in a small crate that both sides depend on; `bones-engine-messages` is all it needs. [custom-engine](../../../examples/embedding/custom-engine/README.md) has such a crate. For something small, `bus.publish` with an `Envelope` takes any bytes, JSON for example.

### Answer a question, and offer a service

A message has no reply. There are two ways to give one:

- **`respond`** answers a direct send, from any module or extension that knows your name.
- **A service** is a typed value that later modules call directly, for what is too frequent or too large for messages. Extensions cannot use it.

This module does both:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#service -->

```rust
use std::sync::{Arc, Mutex};

use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};

/// The service: a cheap handle that others clone and keep.
#[derive(Clone, Default)]
pub struct Rolls(Arc<Mutex<Vec<String>>>);

impl Rolls {
    pub fn last(&self) -> Option<String> {
        self.0.lock().unwrap().last().cloned()
    }
}

#[derive(Default)]
pub struct Dice {
    rolls: Rolls,
}

impl Module for Dice {
    fn name(&self) -> &str {
        "dice"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        ctx.provide_service(self.rolls.clone())?; // for modules after this one
        ctx.subscribe(Roll::TOPIC);
        Ok(())
    }

    // Answers a direct send, here with the number of rolls so far.
    fn respond(&mut self, _sender: &str, _payload: &[u8]) -> Option<Vec<u8>> {
        let count = self.rolls.0.lock().unwrap().len();
        Some(count.to_string().into_bytes())
    }
}

impl Handler for Dice {
    fn handle(&mut self, envelope: &Envelope) {
        if let Ok(roll) = Roll::decode(&envelope.payload) {
            let line = format!("{} rolled {} dice", roll.player, roll.count);
            self.rolls.0.lock().unwrap().push(line);
        }
    }
}
```

<!-- /generated -->

### Use what other modules offer

`ctx.get_service::<T>()` in `init` returns a service by its type. This module gives the entries of a [tray menu](../app/tray.md) their meaning:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#use-services -->

```rust
use bones_engine::bus::{Envelope, Handler, Module, ModuleContext};
use bones_engine::exit::ExitRequest;
use bones_engine::messages::tray::Selected;
use bones_engine::messages::{DecodeMessage, Message};
use bones_engine::window_control::WindowControl;

#[derive(Default)]
struct TrayMenu {
    window: Option<WindowControl>,
    exit: Option<ExitRequest>,
}

impl Module for TrayMenu {
    fn name(&self) -> &str {
        "tray-menu"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.window = ctx.get_service::<WindowControl>().cloned();
        self.exit = ctx.get_service::<ExitRequest>().cloned();
        ctx.subscribe(Selected::TOPIC);
        Ok(())
    }
}

impl Handler for TrayMenu {
    fn handle(&mut self, envelope: &Envelope) {
        let Ok(selected) = Selected::decode(&envelope.payload) else {
            return;
        };
        match (selected.id, &self.window, &self.exit) {
            ("show", Some(window), _) => drop(window.raise()),
            ("quit", _, Some(exit)) => exit.request(),
            _ => {}
        }
    }
}
```

<!-- /generated -->

| Service, by its type                  | For                                                                                          |
| ------------------------------------- | -------------------------------------------------------------------------------------------- |
| `bus::Bus`                            | publishing                                                                                   |
| `bus::Registry`                       | [direct sends](../app/saved-state.md#save-from-a-native-module)                              |
| `logging::Logger`                     | writing to the application's log                                                             |
| `exit::ExitRequest`                   | closing the application                                                                      |
| `window_control::WindowControl`       | showing the window and bringing it to the front                                              |
| `draw_target::DrawTargetService`      | drawing textures and meshes above the scene                                                  |
| `game_engine::core::ComponentService` | reading the [components](../game-engine/game-core.md) of entities, after `.game_engine(...)` |
| `game_engine::core::QueryService`     | asking about the game world, after `.game_engine(...)`                                       |

It is `None` when the part that provides it is missing or is registered later. A `UiView` has the same `init`, so a [native interface](../app/ui.md#build-the-interface-in-native-code) can keep a `Bus` and publish when a button is clicked.

### Take part in the frame

Each of these methods of `Module` does nothing until you write it:

| Method              | Called                                              | Use it to                                                                              |
| ------------------- | --------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `filter_event`      | for each desktop event, before it becomes a message | take a click that belongs to you; return `true` to keep it from the parts below        |
| `before_tick`       | each frame, before the game's step                  | apply a change the step must see                                                       |
| `after_tick`        | each frame, after it                                | react to what the step did                                                             |
| `render`, `present` | each frame, last                                    | draw with a library of your own                                                        |
| `wants_text_input`  | each frame of a window, after drawing               | turn typing on only while your text field has the focus: `Some(true)` or `Some(false)` |
| `begin_shutdown`    | once, while all parts still run                     | tell others that you stop                                                              |
| `shutdown`          | once, at the end                                    | release what you hold                                                                  |

`filter_event` and `wants_text_input` exist with the `presentation` feature, which is on by default. For something that happens in time, subscribe to `core/tick`, as the first example does. To draw simple things, publish [`gfx/*`](../app/drawing-and-input.md) messages; `render` is for a drawing library of your own. A module that does not write `wants_text_input` gets [typed text](../app/drawing-and-input.md#let-the-player-type) for as long as it subscribes to `input/text`.

### Do slow work

All modules share one thread, so a slow `handle` delays the frame. Start a thread, and publish the result from it:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#slow -->

```rust
use bones_engine::bus::Bus;
use bones_engine::messages::game::Event;

fn count_files(bus: Bus, folder: std::path::PathBuf) {
    std::thread::spawn(move || {
        let count = std::fs::read_dir(folder).map_or(0, |entries| entries.count());
        let data = format!(r#"{{"count": {count}}}"#);
        bus.publish_message(
            "files-counter",
            &Event {
                name: "files.counted",
                entity: 0,
                data: &data,
            },
        );
    });
}
```

<!-- /generated -->

### Keep state between runs

Load it in `init` with `Registry::load_state`, and save it with `Registry::save_state` when it changes: [saved state](../app/saved-state.md#save-from-a-native-module) has a complete module.

### Test it

A kernel without a window runs in an ordinary `cargo test`. Build one with your module, publish, step a frame, and look at what happened:

<!-- generated: snippet examples/guide/app/src/native_modules.rs#test -->

```rust
use bones_engine::Kernel;
use dice::{Dice, Roll, Rolls};

#[test]
fn a_roll_is_counted() {
    let dice = Dice::default();
    let saves = std::env::temp_dir().join("dice-test");
    let mut kernel = Kernel::new().saves_dir(saves).module(dice).build().unwrap();

    kernel.runner.bus().publish_message(
        "test",
        &Roll {
            count: 2,
            player: "Ann",
        },
    );
    kernel.step(1.0 / 60.0); // one frame delivers it

    let answer = kernel.registry.call("test", "dice", b"").unwrap();
    assert_eq!(answer, b"1");
}
```

<!-- /generated -->

To see how an extension and your module work together, give the kernel to [`App::with_kernel`](../tools/testing.md#test-with-game-core-or-other-modules).

### Put it in a crate of its own

A module that several applications use is an ordinary library crate. It needs only the kernel, so it leaves the window out unless it uses it:

```toml
[dependencies]
bones-engine = { version = "=7.0.0-pre.3", default-features = false }
```

The application adds the crate and registers the module like any other, `.module(Dice::default())`. Both must use the same version of `bones-engine`.

### Replace a module of bones

Other parts know a module by its name, its messages, and its services, never by its type. Leave the original out and register one that offers the same:

- **the renderer:** `.without_renderer()`, then a module that takes the window with `ctx.consume_service::<WindowSurface>()` and executes `gfx/*`. `.ui()` does not work with it, because the widgets start before your modules and draw through the renderer;
- **the desktop:** `OsModule` takes an `OsBackend` of your own;
- **anything else:** do not add its feature or its builder call, and give your module its name.

## Limits

- A module is fixed once the kernel is built: it cannot be added, reloaded, or removed while the application runs.
- `init` finds only the services of modules registered before it. Register a provider first.
- Two modules cannot have the same name, and `persistence` and `files` are taken: `build` returns an error.
- A module whose `init` fails stops the application from starting. A panic later ends it.
- Modules are written in Rust and linked in. There are no binary plugins; that is what extensions are for.

## Go deeper

- [bones-engine on docs.rs](https://docs.rs/bones-engine): every method of `Module` and every service.
- [Design: native modules](../../developer-guide/design/modules.md): the contract, bridge modules, and how **bones** adds one.
- [Composing an application](../app/composing.md): the order of modules, and running a kernel yourself.
