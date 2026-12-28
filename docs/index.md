# bones documentation

**bones** is a set of Rust libraries and developer tools for building desktop applications and 2D games. These pages explain how to build on it and how to change it.

## What bones is for

An application links the `bones-engine` crate, turns on the parts it needs, and owns its executable. The parts give it a window, drawing, widgets, web panels, sound, access to the desktop, a data-driven game engine, installing and updating, and tools that let a person or an AI agent watch and drive the running application. Features can also be added while it runs, as sandboxed extensions written in Lua or in any language that compiles to a WebAssembly component.

It suits:

- **a desktop tool or application** in Rust, drawn with widgets or with web technology;
- **a 2D game** described mostly by data: areas, behaviours, screens, and key tables;
- **an application that others extend**, where an extension must not be able to harm the host;
- **work done with AI agents**, which can create, run, inspect, and test the product through the same tools a person uses.

It is the wrong choice for:

- 3D games, or games that need custom shaders;
- phones, consoles, and the browser: **bones** runs on Windows and Linux, and macOS is neither built nor tested;
- applications with several windows of their own, because **bones** has one;
- applications whose native code is not Rust. Extensions may use another language, the application may not.

## Which guide to read

| You want to                                                                     | Read                                            |
| ------------------------------------------------------------------------------- | ----------------------------------------------- |
| build an application, a tool, or a game on **bones**, or write an extension     | the [user guide](user-guide/index.md)           |
| change **bones** itself: its crates, the wire format, the tools, or the release | the [developer guide](developer-guide/index.md) |

Both use the words of one [glossary](user-guide/glossary.md). Runnable programs are in [examples](../examples/README.md), and what changed in each version is in the [changelog](../CHANGELOG.md).
