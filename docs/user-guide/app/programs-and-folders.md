# Programs and folders

This page shows how your native code starts other programs, opens a terminal, and learns that files in a folder changed.

**Kernel features:** `launch`, `watch` · **No builder call:** both are plain libraries

## The idea

Two things desktop tools often need are easy to get slightly wrong. A program started the simple way can block your application or die with it, and one saved file can cause five change reports. `bones_engine::launch` and `bones_engine::watch` handle that.

Both are ordinary Rust functions, not modules on the bus. That is on purpose: an extension can never start a program or watch a folder by itself. If yours should, write a module that offers exactly the actions you want to allow.

## Try it

Open a folder in the user's editor:

<!-- generated: snippet examples/guide/app/src/programs_and_folders.rs#launch -->

```rust
use bones_engine::launch::{launch, Launched, Program};

let editor = Program {
    program: "code".into(),
    args: vec![".".into()],
    cwd: project,
    env: Vec::new(),
};
match launch(&editor)? {
    Launched::Started => {}
    Launched::NotFound { searched } => {
        println!("{searched} is not installed; choose another editor");
    }
}
```

<!-- /generated -->

`launch` returns at once. The program runs on its own and stays open when your application closes.

## How to

### Check that a program is installed

`resolve(name)` returns the full path of the program that `launch` would start, or nothing. It searches the `PATH`, and on Windows also finds `.cmd` and `.bat` files.

### Open a terminal

<!-- generated: snippet examples/guide/app/src/programs_and_folders.rs#terminal -->

```rust
bones_engine::launch::open_terminal(project, Some("git status"))?;
```

<!-- /generated -->

The second argument is a command to run in it, or `None`. It opens Windows Terminal or the command prompt on Windows, the terminal in `$TERMINAL` or the first known one on Linux, and Terminal on macOS.

### React to changes in a folder

<!-- generated: snippet examples/guide/app/src/programs_and_folders.rs#watch -->

```rust
use bones_engine::watch::{Watcher, DEFAULT_QUIET};

// The closure runs on the watcher's own thread, so it only hands over.
let mut watcher = Watcher::new(DEFAULT_QUIET, move |_id, change| {
    let _ = sender.send(change.paths);
})?;
let id = watcher.watch(pictures, true)?; // true: subfolders too

// later
watcher.unwatch(id);
```

<!-- /generated -->

The watcher waits until a folder has been quiet for a moment, 200 ms with `DEFAULT_QUIET`, and then reports everything that happened as one change. `change.paths` lists the files, and `change.kinds` says whether files were created, modified, or removed.

The closure runs on the watcher's own thread. Pass the change to your module through a channel, and handle it in the module's next frame.

### Reload Lua guests when they are edited

Watch the guests folder and call [`reload_all`](../extensions/lua.md#reload-after-an-edit) when a change arrives.

## Limits

- You learn that a program started, not when it ends or what it printed. Use Rust's own `std::process` for that.
- A renamed file is reported as one removed and one created.
- Starting to watch a large folder with its subfolders can take seconds, so do it away from the frame.
- A folder must exist before you can watch it.

## Go deeper

- [Platform design](../../developer-guide/design/platform.md): how these libraries and the window reach the operating system.
- [launch](../../../crates/bones-engine/src/support/launch/README.md) and [watch](../../../crates/bones-engine/src/support/watch/README.md): working on the libraries.
