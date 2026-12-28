# Desktop integration design

This page describes the two modules that make an application a good citizen of the desktop: `single_instance`, which keeps one instance per user, and `tray`, which shows an icon with a menu. Using them is described in the user guide: [single instance](../../user-guide/app/single-instance.md) and [tray](../../user-guide/app/tray.md).

Decisions: [ADR-035](../architecture/adr/ADR-035-single-instance-is-a-per-user-local-socket-claimed-before-the-engine.md), [ADR-052](../architecture/adr/ADR-052-the-tray-is-an-optional-module-on-sdl.md).

## Purpose

A user who starts a running application again expects its window, not a second copy. An application that works in the background needs a place to be reached from. Both need the desktop, and both are the application's choice.

## Behaviour

### Single instance

It works at two moments. **The claim** runs in `main`, before any window: the application asks for its id. If another instance of the same user holds it, the claim sends that instance the arguments and the working folder and tells `main` to end. The second launch therefore never shows a window.

**The module** runs in the instance that got the claim. Once per frame it takes the launches that arrived, publishes each as `instance/launched`, and raises the window.

The claim is a named pipe on Windows and a local socket elsewhere, private to the user. On Windows the ending launch first allows the running instance to take the foreground, because the system refuses otherwise.

### Tray

The owner of the application's behaviour sends the whole menu, and the module shows it and publishes the entry the user picked. A new menu replaces the old one, so the owner never patches entries. A check mark changes only when the owner sends a new menu.

The application may let closing hide the window, and may start hidden. Both hold only while an icon exists, so a window is never hidden without a way back.

## Interfaces

- Topics `instance/launched` and `tray/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).
- `bones_engine::instance::claim`, a function, because no bus exists at that moment.
- The services `window-control` and `exit-request`, used by both the modules and an application's menu ([modules design](modules.md#interfaces)).

## Failure cases

| What fails                                      | What happens                                                                       |
| ----------------------------------------------- | ---------------------------------------------------------------------------------- |
| The holder of the claim crashed                 | The next launch notices the unused socket and takes the claim                      |
| Another user's account holds the same pipe name | The application runs, receives no launches, and hands nothing to the other account |
| There is no window, in a headless composition   | Launches are published, and nothing is raised                                      |
| The desktop has no tray                         | One warning is logged; closing the window quits as usual                           |

## Limits

- The id is fixed by the application, not by the user or a guest.
- A working folder that is not valid UTF-8 arrives with replaced characters.
- A click on the tray icon itself is not reported, so the menu needs an entry that shows the window.
- macOS is neither built nor tested.
