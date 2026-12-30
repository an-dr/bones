# Permissions

This page shows how an application limits what an extension may do, and how it asks the user before an extension gets more.

**Kernel features:** `wasm` or `lua` for the limits, `consent` for asking · **Builder:** `.extension_permissions(name, ...)`, or `.permissions(name, ...)` on the Lua host

## The idea

An extension can reach nothing but the bus: no files, no network, no other program. So the messages it may use are all that has to be controlled.

An extension may use the whole bus unless you say otherwise. For each one you can set a **deny-list**: topics and endpoints it may not use, by exact name or by a prefix ending in `*`. Deny what your composition offers and the extension does not need. A capability your application never composed needs no entry.

| The extension tries to      | What happens                                    |
| --------------------------- | ----------------------------------------------- |
| publish on a denied topic   | the message is dropped                          |
| subscribe to a denied topic | it receives nothing                             |
| send to a denied endpoint   | the call fails as if the endpoint did not exist |

The extension is not told that it was refused. The application's log says it once for each extension and name.

## Try it

Keep a plugin away from the desktop and the updater:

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

### Limit a Lua guest

<!-- generated: snippet examples/guide/app/src/lua.rs#permissions -->

```rust
use bones_engine::lua::Permissions;

let lua = LuaHost::new(logger.clone())
    .guests_dir("guests")
    .permissions("greeter", Permissions::none().ui().saved_state());
```

<!-- /generated -->

`LuaControl::set_permissions` changes the list while the application runs; the guest reloads with it.

### Decide what to deny

| Entry                                | Keeps the extension from                                  |
| ------------------------------------ | --------------------------------------------------------- |
| `os/*`                               | the clipboard, file dialogs, the browser, and the network |
| `deployment/*`                       | installing and updating the application                   |
| `ai/*`                               | placing instructions for the user's AI agents             |
| `web`, `web/*`                       | opening web panels, and reading what pages send           |
| `files`                              | reading the granted folder                                |
| `window-manager`, `window-manager/*` | seeing and moving the user's other windows                |
| `input/*`                            | reading keys and the mouse                                |

### Let the user decide

With the `consent` feature, a guest asks for what it needs, and the user answers once. It has three parts.

First, name the powers your application guards. Each has an id, a text for the user, and the names it covers:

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
requests = ["desktop"]
```

Third, apply the answer. A guest that is still waiting is denied every guarded power, so it can start before the user has answered:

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

`prompt` is a ready [widget tree](../app/ui.md) with the request and two buttons. When the user clicks one, store the answer and give the guest its new list:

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

- A Lua guest can still load Lua source from any folder with `require`, which no list covers ([TD-010](../../developer-guide/techdebt.md)).
- A list applies to a name. Take care who may put a file with that name into the extensions folder.
- No rule covers every extension at once. To deny something to all, start only extensions you name, with `.startup_extension(name)`, and give each of them the list. Or leave out the module: without `.os()` nobody has the clipboard.
- A topic is the smallest unit. `os/*` covers the clipboard, dialogs, the browser, and the network together, because they share one topic.
- A deny-list is not a list of what is allowed. A module you add later is open to every extension until you deny it.
- A topic or an endpoint is the smallest unit. A grant to fetch allows every address, not only yours.
- A grant to hear `os/*` includes the answers the `os` module gives to other extensions, such as clipboard text. An extension hears its own answers without a grant.
- `consent` reads the manifest from a folder, so it suits Lua guests, which are folders. For a WASM file, keep a manifest in a folder of your own choosing.
- The time and message limits of an extension are separate: see the [kernel builder](../reference/kernel-builder.md#wasm-extensions).

## Go deeper

- [Extensions design](../../developer-guide/design/extensions.md): where the check happens.
- Decisions: [ADR-050](../../developer-guide/architecture/adr/ADR-050-guests-request-capabilities-and-the-user-grants-them.md), [ADR-081](../../developer-guide/architecture/adr/ADR-081-guest-hosts-are-opt-in-modules-and-the-application-limits-their-guests.md).
