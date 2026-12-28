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
bus::save_state(notes.join("\n").as_bytes());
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

Publish `persistence/save` with the whole state as the payload and your module's name as the sender. To load, send an empty payload to the endpoint `persistence`; the reply is the saved bytes. Load it in `init`:

<!-- generated: snippet examples/guide/app/src/saved_state.rs#native -->

```rust
use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine::messages::persistence::Save;

const NAME: &str = "score";

#[derive(Default)]
struct Score {
    bus: Option<Bus>,
    best: u32,
}

impl Module for Score {
    fn name(&self) -> &str {
        NAME
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.bus = ctx.get_service::<Bus>().cloned(); // to publish
        ctx.subscribe("score/reached");
        let saved = ctx
            .get_service::<Registry>() // for direct sends
            .and_then(|registry| registry.call(NAME, "persistence", &[]).ok());
        self.best = saved
            .and_then(|bytes| String::from_utf8(bytes).ok()?.parse().ok())
            .unwrap_or(0); // nothing was saved yet
        Ok(())
    }
}

impl Handler for Score {
    fn handle(&mut self, envelope: &Envelope) {
        if envelope.topic == "score/reached" {
            let reached = std::str::from_utf8(&envelope.payload).unwrap_or("0");
            self.best = self.best.max(reached.parse().unwrap_or(0));
            if let Some(bus) = &self.bus {
                let bytes = self.best.to_string();
                bus.publish_message(
                    NAME, // whose state it is
                    &Save {
                        bytes: bytes.as_bytes(),
                    },
                );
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

`.read_only_persistence()` loads state and ignores every save, for a demonstration or a test.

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

| Endpoint or topic            | Payload                      | Answer                                                        |
| ---------------------------- | ---------------------------- | ------------------------------------------------------------- |
| `persistence/save`, a topic  | the whole state, any bytes   | none                                                          |
| `persistence`, a direct send | empty                        | the saved bytes, or empty when there are none                 |
| `files`, a direct send       | a path in the granted folder | the content, or empty; `UnknownEndpoint` when none is granted |

## Limits

- A save that fails, on a full disk for example, is not reported.
- A read or write holds up the frame, so keep the state small. Large data belongs in a native module with a thread of its own.
- A file above 4 MiB, one outside the folder, and a missing one all give an empty answer.
- `files` cannot list a folder or write.

## Go deeper

- [Persistence design](../../developer-guide/design/persistence.md): how the two endpoints work and what happens when they fail.
