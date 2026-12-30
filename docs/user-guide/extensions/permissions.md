# Permissions

This page shows how an application limits what an extension may do, and how it asks the user before an extension gets more.

**Kernel features:** `wasm` or `lua` for the limits, `consent` for asking · **Builder:** `.extension_permissions(name, ...)`, or `.permissions(name, ...)` on the Lua host

## The idea

An extension can reach nothing but the bus: no files, no network, no other program. So the messages it may use are all that has to be controlled.

An extension gets nothing until you grant it. It runs, writes to the log, hears `core/tick`, and uses topics under its own name, such as `pong/*`. It hears the events of its own widgets and the answers to its own `os` requests, and cannot publish them. Everything else needs a **grant** from the application:

| Without a grant, the extension tries to | What happens                                    |
| --------------------------------------- | ----------------------------------------------- |
| publish on a topic                      | the message is dropped                          |
| subscribe to a topic                    | it receives nothing                             |
| send to an endpoint                     | the call fails as if the endpoint did not exist |
| close the application                   | nothing                                         |

The extension is not told. The application's log says it once and names the grant to add:

```text
WARN pong: not granted: may not publish on 'gfx/clear'; if it should, add .graphics() to the permissions the application gives 'pong'
```

## Try it

Give each extension what it needs:

<!-- generated: snippet examples/guide/app/src/wasm.rs#permissions -->

```rust
use bones_engine::wasm::Permissions;

let kernel = Kernel::new()
    .extensions_dir("extensions")
    .extension_permissions("notes", Permissions::none().ui().saved_state())
    .extension_permissions(
        "pong",
        Permissions::none()
            .graphics()
            .subscribe(["input/key-down"])
            .exit(),
    )
    // Every other extension in the folder, such as a plugin you do not know.
    .default_extension_permissions(Permissions::none().ui());
```

<!-- /generated -->

## How to

### Grant a Lua guest

<!-- generated: snippet examples/guide/app/src/lua.rs#permissions -->

```rust
use bones_engine::lua::Permissions;

let lua = LuaHost::new(logger.clone())
    .guests_dir("guests")
    .permissions("greeter", Permissions::none().ui().saved_state());
```

<!-- /generated -->

`LuaControl::set_permissions` changes them while the application runs; the guest reloads with them, and stops if that fails. The `shutdown` of the replaced instance is the last call with the old ones. `default_permissions` is for every guest without its own.

### Choose the grants

Start with `Permissions::none()` and add:

| Call                | Lets the extension                                    |
| ------------------- | ----------------------------------------------------- |
| `.ui()`             | show widgets and their images                         |
| `.graphics()`       | draw with `gfx/*`, and follow the size of the display |
| `.input()`          | hear the keyboard, the mouse, and gamepads            |
| `.audio()`          | play sounds and music                                 |
| `.saved_state()`    | load and save its own state                           |
| `.exit()`           | ask the application to close                          |
| `.publish([…])`     | publish on these topics                               |
| `.subscribe([…])`   | hear these topics                                     |
| `.send([…])`        | send to these endpoints: modules and other extensions |
| `.and(permissions)` | do everything in another list too                     |

A name is exact, such as `files`, or a prefix ending in `*`, such as `gfx/*`. A subscription must lie within one grant: with `gfx/*` granted, `*` is refused.

`Permissions::all()` grants everything. It suits an extension that you wrote and ship yourself; for one you did not write, name what it needs.

Some grants reach outside the application. Give them with care:

| Grant                                                                | Gives the extension                                           |
| -------------------------------------------------------------------- | ------------------------------------------------------------- |
| `.publish(["os/clipboard"])`                                         | reading and replacing what the user copied                    |
| `.publish(["os/open"])`                                              | opening pages in the browser, and folders in the file manager |
| `.publish(["os/dialog"])`                                            | asking the user for a file or a folder                        |
| `.publish(["os/fetch"])`                                             | the network                                                   |
| `.publish(["deployment/request"])`                                   | installing and updating the application                       |
| `.publish(["ai/request"])`                                           | placing instructions for the user's AI agents                 |
| `.send(["web"])`, `.subscribe(["web/*"])`                            | opening web panels, and reading what every page sends         |
| `.send(["files"])`                                                   | reading the granted folder                                    |
| `.publish(["window-manager/*"])`, `.subscribe(["window-manager/*"])` | seeing and moving the user's other windows                    |
| `.input()`                                                           | hearing every key, also what is typed for another extension   |

### Let the user decide

With the `consent` feature, a guest asks for what it needs, and the user answers once. It has three parts.

First, name the powers your application guards. Each has an id, a text for the user, and the permissions that come with it:

<!-- generated: snippet examples/guide/app/src/permissions.rs#capabilities -->

```rust
use bones_engine::consent::{Capability, Consent, Permissions};

let consent = Consent::open(
    data.join("consent.json"),
    vec![
        Capability::new(
            "windows",
            "see and move your windows",
            Permissions::none()
                .publish(["window-manager/*"])
                .subscribe(["window-manager/*"]),
        ),
        Capability::new(
            "files",
            "read the folder you opened",
            Permissions::none().send(["files"]),
        ),
    ],
);
```

<!-- /generated -->

Second, the guest asks for them in a `manifest.toml` in its folder:

```toml
description = "Tiles windows"
requests = ["windows"]
```

Third, join the answer to what every guest gets. A guest that is still waiting has none of the powers, so it can start before the user has answered:

<!-- generated: snippet examples/guide/app/src/permissions.rs#start -->

```rust
let manifest = Manifest::read(&guests.join("tiler"))?;
let every_guest = Permissions::none().ui().saved_state();
control.set_permissions("tiler", every_guest.and(consent.grants("tiler", &manifest)));

// Some(prompt) while the user has not answered: place it in your widget tree.
let prompt = match consent.status("tiler", &manifest) {
    Status::Pending => Some(consent.prompt("tiler", &manifest, 100)),
    Status::Answered { .. } => None,
};
```

<!-- /generated -->

`prompt` is a ready [widget tree](../app/ui.md) with the request and two buttons. When the user clicks one, store the answer and give the guest its new permissions:

<!-- generated: snippet examples/guide/app/src/permissions.rs#answer -->

```rust
if let Some(answer) = PromptAnswer::from_event(100, event) {
    let granted = match answer {
        PromptAnswer::Allow => manifest.requests.clone(),
        PromptAnswer::Refuse => Vec::new(),
    };
    consent.answer("tiler", manifest, &granted)?;
    let every_guest = Permissions::none().ui().saved_state();
    control.set_permissions("tiler", every_guest.and(consent.grants("tiler", manifest)));
}
```

<!-- /generated -->

The answer is kept in the file you named. The user is asked again only when the guest's requests change.

### Offer settings for a guest

The same manifest can declare settings, which your application shows and passes on:

```toml
[[settings]]
key = "gap"
type = "int"
label = "Gap between windows"
default = 8
min = 0
max = 64
```

`consent::values` combines the defaults with what the user chose, and `consent::nest` makes the table for the guest's `config`. The types are `bool`, `int`, `number`, `string`, `color`, `choice`, and `keys`.

## Limits

- A grant applies to a name. Take care who may put a file with that name into the extensions folder. It cannot take the name of a part of the engine, such as `os.wasm`, or of a module you registered before the extension host: such a file is not loaded.
- A topic or an endpoint is the smallest unit. A grant to fetch allows every address, not only yours.
- A grant to hear `os/*` includes the answers the `os` module gives to other extensions, such as clipboard text. An extension hears its own answers without a grant.
- `consent` reads the manifest from a folder, so it suits Lua guests, which are folders. For a WASM file, keep a manifest in a folder of your own choosing.
- The time and message limits of an extension are separate: see the [kernel builder](../reference/kernel-builder.md#wasm-extensions).

## Go deeper

- [Extensions design](../../developer-guide/design/extensions.md): where the check happens.
- Decisions: [ADR-089](../../developer-guide/architecture/adr/ADR-089-guests-ask-for-capabilities-and-the-users-answer-becomes-grants.md), [ADR-091](../../developer-guide/architecture/adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md).
