# Saved state and files

This page shows how a part of your application keeps its data between runs, and how the application lets extensions read files from one folder.

**Always available** · **Builder:** `.saves_dir(path)`, `.files_root(path)`

## The idea

Extensions have no file access, and a module should not have to invent its own file. So the kernel offers two endpoints:

- **`persistence`** keeps one block of bytes for each part, stored under its name. The kernel knows who sent a message, so nobody can read or replace the state of another.
- **`files`** reads files from the one folder that the application grants. It exists only when the application names that folder.

What the bytes mean is your choice: text, JSON, or a format of your own. The modules of **bones** use the same store: audio keeps its volumes there, and areas keep their save slots.

## Try it

An extension that keeps a list of notes loads it once and saves it after each change:

<!-- generated: snippet examples/guide/guest/src/saved_state.rs#state -->

```rust
// in init
if let Ok(bytes) = bus::load_state() {
    // Empty when nothing was saved yet.
    *notes = String::from_utf8_lossy(&bytes)
        .lines()
        .map(String::from)
        .collect();
}

// after every change worth keeping
if let Err(err) = bus::save_state(notes.join("\n").as_bytes()) {
    log(Level::Warn, &format!("the notes are not saved: {err}"));
}
```

<!-- /generated -->

Close the application and start it again: the notes are still there. The file is `<name of the extension>.bin` in the folder for saved state.

## How to

### Choose where it is stored

Without a choice of yours, the state goes to a `states` folder beside the executable. An installed application should store it outside its version folder, or an update starts with empty state. `Installation::shared_path` names a folder beside the versions:

<!-- generated: snippet examples/guide/app/src/saved_state.rs#folders -->

```rust
// Beside the version folders, so an update keeps it.
let states = Installation::new(config)
    .shared_path("states")
    .ok_or("no home folder")?;
let kernel = Kernel::new().saves_dir(states).files_root("levels");
```

<!-- /generated -->

A project made by `bones-develop new` already does this.

### Save from a native module

`Registry::load_state` and `Registry::save_state` take your module's name. Load in `init`:

<!-- generated: snippet examples/guide/app/src/saved_state.rs#native -->

```rust
use bones_engine::bus::{Envelope, Handler, Module, ModuleContext, Registry};

const NAME: &str = "score";

#[derive(Default)]
struct Score {
    registry: Option<Registry>,
    best: u32,
}

impl Module for Score {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        ctx.subscribe("score/reached");
        let registry = ctx.get_service::<Registry>().ok_or("no registry")?;
        let saved = registry
            .load_state(NAME)
            .map_err(|error| error.to_string())?;
        // Empty when nothing was saved yet.
        self.best = String::from_utf8_lossy(&saved).parse().unwrap_or(0);
        self.registry = Some(registry.clone());
        Ok(())
    }
}

impl Handler for Score {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == "score/reached" {
            let reached = std::str::from_utf8(&envelope.payload).unwrap_or("0");
            self.best = self.best.max(reached.parse().unwrap_or(0));
            if let Some(registry) = &self.registry {
                // A failure is in the log already.
                let _ = registry.save_state(NAME, self.best.to_string().as_bytes());
            }
        }
    }
}
```

<!-- /generated -->

A Lua guest does [the same](../extensions/lua.md#keep-state-between-runs).

### Save before the application closes

Save after each change worth keeping. For the rest, `window/close-requested` arrives while every part still runs; `shutdown` is the last call to an extension. Do not rely on `shutdown` for a reload: the new instance has already loaded by then.

### Change your format later

Put a version number into your data from the start. The store keeps only the last block of bytes, and an updated extension must recognise what an older one wrote.

### Keep a run from writing

`.read_only_persistence()` loads state and refuses every save, for a demonstration or a test.

### Read files from an extension

Grant the folder with `.files_root(path)`, and read with a path relative to it:

<!-- generated: snippet examples/guide/guest/src/saved_state.rs#file -->

```rust
match bus::read_file("first/area.json") {
    Ok(bytes) if bytes.is_empty() => { /* missing, too large, or outside the folder */ }
    Ok(bytes) => { /* the file's content */ }
    Err(_) => { /* the application granted no folder */ }
}
```

<!-- /generated -->

To let the user pick any file instead, ask for a [file dialog](os.md).

## Reference

| Direct send to | Request                           | Reply                                                                           |
| -------------- | --------------------------------- | ------------------------------------------------------------------------------- |
| `persistence`  | `load`: tag 0                     | tag 0 and the saved bytes, none when nothing was saved; or tag 2 and the reason |
| `persistence`  | `save`: tag 1 and the whole state | tag 1 when written; or tag 2 and the reason                                     |
| `files`        | a path in the granted folder      | the content, or empty; `UnknownEndpoint` when none is granted                   |

The bytes of the replies are specified as `persistence/reply` and `files/reply`.

| Call                                                              | In               | Returns                                     |
| ----------------------------------------------------------------- | ---------------- | ------------------------------------------- |
| `bus::load_state()`, `bus::save_state(bytes)`                     | a WASM extension | the bytes, or `StateError`                  |
| `Registry::load_state(name)`, `Registry::save_state(name, bytes)` | a native module  | the bytes, or `StateError`                  |
| `bones.load_state()`, `bones.save_state(text)`                    | a Lua guest      | the text or `true`; or `nil` and the reason |

`StateError` is `Failed(reason)` when a file cannot be read or written, and `Unavailable(error)` when `persistence` did not take the call, as for an extension the application gave no saved state.

## Limits

- A read or write holds up the frame, so keep the state small. Large data belongs in a native module with a thread of its own.
- An unreadable state is an error, not an empty one. Do not save over it before you know why.
- A file above 4 MiB, one outside the folder, and a missing one all give an empty answer.
- `files` cannot list a folder or write.

## Go deeper

- [Persistence design](../../developer-guide/design/persistence.md): how the two endpoints work and what happens when they fail.
