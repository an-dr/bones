# Composing an application

This page shows how your application's `main` puts together the parts it needs, and how to log, run without a window, or drive the loop yourself.

**Crate:** `bones-engine` · **Builder:** `Kernel::new()`, with [all its calls](../reference/kernel-builder.md) · **Examples:** [examples/embedding/](../../../examples/README.md)

## The idea

Building a kernel is two decisions, and they are independent:

- **Compile it in** — a Cargo feature of `bones-engine`, such as `web` or `game-ui`. Only what you enable is built and linked.
- **Register it** — a builder call, such as `.web()`. A module compiled in but never registered costs nothing at run time. The [reference](../reference/kernel-builder.md) lists every feature and every call.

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

Order matters in two ways. Modules draw in the order they are registered and are offered input in reverse, so the last one composed draws on top and sees input first. And a part can reach only what was registered before it while it starts: put a module before the Lua host when a guest asks it something in `init`. WASM extensions start after everything else.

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

Then add [a module of your own](../extensions/modules.md) and publish a widget tree from it ([widget UI](ui.md)).

## How to

### Add a module of your own

Your application's own code joins the bus as a module too: a type that you register with `.module(...)`, beside the ones **bones** ships. [Native modules](../extensions/modules.md) shows how to write one, from the first message to a crate of its own.

A module's name is its address on the bus. Other parts can send to it, and an area or a state stack can name it as their **controller**, the one sender whose commands they obey.

### Create the logger, and write a log file

Without a logger of your own, log lines go to the terminal. An installed application usually has none, so keep them in a file as well. A sink is a type that takes lines:

<!-- generated: snippet examples/guide/app/src/composing.rs#log-file -->

```rust
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};

use bones_engine::logging::{Level, LevelFilter, LogSink, Logger};

struct LogFile(Mutex<File>);

impl LogSink for LogFile {
    fn log(&self, level: Level, category: &str, message: &str) {
        if let Ok(mut file) = self.0.lock() {
            let _ = writeln!(file, "{level:?} {category}: {message}");
        }
    }
}
```

<!-- /generated -->

<!-- generated: snippet examples/guide/app/src/composing.rs#logger -->

```rust
// To the terminal, as without a logger of your own, and to the file.
// The debug level is left out: an extension may log every frame in it.
let file = LogFile(Mutex::new(File::create(path)?));
let file = LevelFilter::new(Arc::new(file), Level::Info);
let logger = Logger::default().tee(Arc::new(file));
let kernel = Kernel::new().logger(logger); // modules find it as a service
```

<!-- /generated -->

`File::create` starts a new log at every start. Put the file beside the version folders, where [`shared_path`](saved-state.md#choose-where-it-is-stored) points, so an update keeps it. `Logger::default()` alone is what the examples of this guide mean by `logger`.

### Run without a window

Leave out `.window(...)` and the kernel runs headless: the bus, the frame loop, and every module that does not draw. That is the shape of a test, a server, or a tool that only hosts extensions. `.offscreen()` keeps a window and a renderer but draws into memory, so screenshots work on a machine with no display; `.offscreen_from_env("MY_OFFSCREEN")` does that only when the variable is set.

### Keep state, and give extensions a folder

`.saves_dir(path)` chooses where parts keep their state between runs, and `.files_root(path)` lets extensions read one folder. [Saved state and files](saved-state.md) shows both.

### Run your own loop

`.build()` returns a `BuiltKernel` instead of running: `kernel.step(dt)` runs one frame, `kernel.runner.bus()` publishes, and `kernel.registry` answers direct sends. Tests use this to drive a kernel frame by frame.

## Limits

- The parts are fixed once the kernel is built. Only extensions can be added, replaced, or removed while it runs.
- Modules run one after another on the main thread, so a slow `handle` delays the frame. Do long work on a thread of your own, and publish the result.
- A module that cannot start stops the whole application from starting, and `run` returns the reason. An extension that cannot start is only logged.
- An application has one window.

## Go deeper

- [bones-engine](../../../crates/bones-engine/README.md) — the crate's public API, module by module.
- [Design: modules](../../developer-guide/design/modules.md) — the module contract, frame phases, and services.
- [custom-engine](../../../examples/embedding/custom-engine/README.md) — an application with a module and messages of its own, and an extension that uses them.
