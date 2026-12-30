# Glossary

This page defines the words that have a particular meaning in **bones**. Words with the same meaning as everywhere else are left out.

## The application

**Application**: the native program a product ships. Its `main` composes a kernel, and it owns the window, the name, and the place updates come from.

**Kernel**: what `bones_engine::Kernel` builds: the bus, the window and input, the frame loop, logging, and saved state, together with the modules the application added.

**Launcher**: the small program that users start. It runs the newest installed version of the application and passes the arguments on.

**Version folder**: a folder beside the launcher that holds one complete version of the application.

**Release source**: where an installed application looks for a newer version.

## Parts and messages

**Module**, or **native module**: a part written in Rust and compiled into the application, such as audio or the widgets. Nearly everything **bones** does is in its modules, and an application adds its own in the same way.

**Bus**: the one channel over which all parts exchange messages.

**Endpoint**: a part's address on the bus, such as `audio`. Every module and every extension is one.

**Topic**: the name of a published message, such as `input/key-down`. The part before the slash names the group it belongs to.

**Publish**: send a message to everyone who subscribed to its topic. Nobody has to be listening.

**Direct send**: ask one endpoint something and get a reply, or an error.

**Service**: a typed value that one native module offers to another, for work that messages do not fit. Extensions cannot use services.

**Frame**: one round of the loop: take input, deliver messages, step, draw, show.

**Tick**: the message `core/tick`, which announces a frame's step and says how much time it covers.

**Owner**: the endpoint that sent something, seen by the part that keeps it. A panel, a drawing, and a saved state each belong to their owner.

## Extensions

**Extension**: a feature loaded while the application runs, in a sandbox: a WebAssembly component, or a folder of Lua source.

**Guest**: the code inside an extension, as the side that runs it sees it.

**Host**: the module that runs guests: `wasm` for WebAssembly, `lua` for Lua.

**ABI**: the contract between an extension and its host: the calls and the bytes of the messages. It has versions of its own, independent of the engine's.

**Grant**: one thing an application lets an extension do, such as publishing on a topic. Without grants an extension reaches nothing.

**Controller**: the one sender whose commands a part obeys, by its endpoint name. The extension host, the areas, and the state stack can each have one.

**Consent**: asking the user which of the capabilities an extension wants it may have.

**Quarantine**: stopping an extension that crashed, hung, or sent too much, while everything else goes on.

## Interfaces

**Widget tree**: the description of an interface that the `ui` module draws: containers and widgets below a root.

**Window** and **Screen**: the two roots of a widget tree. A Window floats inside the application's window; a Screen fills it, and only one owner has it at a time.

**Widget kind**: one sort of widget, such as a button. An application can register kinds of its own.

**Web panel**: a web page shown over the whole content of the window.

**Layer**: a number that decides what is drawn above what.

**Game screen**: a menu or heads-up display drawn by the `game-ui` module from data, inside the game's own picture. It is not a widget tree.

## Games

**Entity**: one thing in the game world, such as a player, a wall, or a coin.

**Component**: a named piece of data on an entity, such as its health.

**Behaviour**: a rule that acts on every entity with a certain component.

**Area**: one level or room, described by a file.

**Prefab**: a reusable description of an entity in an area file.

**Actor**: an entity with behaviours, such as an enemy. Actors can be hit and defeated when they have health.

**Target**: an entity that actors pursue and hurt, usually the player. Your game declares it.

**Flag**: a named fact that a game remembers, such as an opened door.

**Action**: a named intention of the player, such as `jump`, that keys and buttons are bound to.

**Game state**: an entry on the stack of what the game is doing, such as playing with a pause menu on top.

## Libraries

**Portable library**: an optional crate, `bones-engine-lib-*`, that works the same with and without the engine.

**Bridge module**: the module that makes a portable library reachable over the bus.
