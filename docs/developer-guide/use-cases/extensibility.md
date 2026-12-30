# Use cases: extensibility

**bones** can be extended in two ways. A **module** is native Rust code compiled into the application; it extends the engine itself, with the same rights as the modules that **bones** ships ([ADR-078](../architecture/adr/ADR-078-a-kernel-optional-native-modules-and-one-public-facade.md)). An **extension** adds a feature to an application that is already built. It runs in a sandbox, so the application can accept one it did not write ([ADR-091](../architecture/adr/ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md)).

## Extending the engine with modules

### UC-EXT-09: Add an ability the engine does not have

- **Actor**: application developer, AI agent.
- **Goal**: something **bones** does not ship, such as a device, a protocol, or a library, as a part of the engine like any other.
- **Flow**: write a module with a name, messages of its own, and what it does in a frame; register it when composing the application.
- **Success**: other modules and extensions reach it by its messages as they reach a module of **bones**, it takes part in every frame, and no source of **bones** was changed.

### UC-EXT-10: Replace a module that bones ships

- **Actor**: application developer.
- **Goal**: another implementation of a stock part, such as a renderer on another graphics library.
- **Flow**: leave the stock module out, and register one that answers to the same messages and offers the same services.
- **Success**: the parts that use those messages and services work with the new module unchanged.

### UC-EXT-11: Use one module in several applications

- **Actor**: application developer.
- **Goal**: to write an ability once and share it, also with other people.
- **Flow**: put the module into a library crate that depends on `bones-engine`; add the crate to each application and register its module.
- **Success**: every application gets the ability with one dependency and one line, and tests it without a window.

## Writing an extension

### UC-EXT-01: Write an extension for WebAssembly

- **Actor**: extension author, AI agent.
- **Goal**: a feature in the language they know, such as Rust or TypeScript.
- **Flow**: implement the published contract, build a component, and put the file into the application's extension folder.
- **Success**: the application loads it at the next start, and it draws, plays sound, reads input, and exchanges messages.

### UC-EXT-02: Write an extension in Lua

- **Actor**: extension author, AI agent.
- **Goal**: a small feature without a compiler.
- **Flow**: write a folder with an `init.lua` and put it into the application's Lua folder.
- **Success**: it runs with the same messages as a compiled one, and an error names the file and line.

### UC-EXT-03: Change an extension while the application runs

- **Actor**: extension author, AI agent.
- **Goal**: to see an edit without losing what is on the screen.
- **Flow**: rebuild the WebAssembly file, or ask the running application to reload a Lua extension.
- **Success**: the new version takes over without a restart. If it does not start, the old one keeps running and the log says why.

### UC-EXT-04: Test an extension on its own

- **Actor**: extension author, CI, AI agent.
- **Goal**: to check it without the application or a screen.
- **Flow**: load the built file in the test harness, send it messages, advance frames, and read what it published and drew.
- **Success**: the test passes or fails the same way every time.

## Accepting extensions

### UC-EXT-05: Let extensions into an application

- **Actor**: application developer.
- **Goal**: an application that others can extend, or none of this when it is not needed.
- **Flow**: enable the WebAssembly or Lua feature, name the folder, and choose which extensions start.
- **Success**: the chosen extensions run; an application without the feature contains no extension runtime.

### UC-EXT-06: Survive a broken extension

- **Actor**: product user.
- **Goal**: to keep working when an extension crashes, hangs, or floods the application.
- **Flow**: use the application while the extension misbehaves.
- **Success**: that extension alone stops, the application and the others go on, and the log names the extension, the reason, and the limit it broke.

### UC-EXT-07: Limit what an extension may do

- **Actor**: application developer.
- **Goal**: an extension from a stranger that cannot read the clipboard or reach the network unless allowed.
- **Flow**: list what the extension asks for, ask the user, and grant the kernel's extension only what the user allowed.
- **Success**: whatever was not granted does not happen, and the log names the extension and the missing grant.

### UC-EXT-08: Turn an extension on and off

- **Actor**: application developer.
- **Goal**: a settings page for extensions.
- **Flow**: load, unload, or reload one by name.
- **Success**: it starts or stops at once, everything it showed disappears with it, and other parts are told.
