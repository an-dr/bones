# Use cases: desktop features

An application on **bones** uses the desktop it runs on without code for each system: its sound, tray, windows, clipboard, files, and programs. What the application shows in its own window is in [interfaces](ui.md). Windows and Linux are supported; a feature that a system lacks is reported instead of ignored.

## Playing sound

### UC-DESK-03: Play sounds and music

- **Actor**: application developer, AI agent.
- **Goal**: effects, music, and voices whose loudness the user can set.
- **Flow**: register the sounds; play them; change the volume of a group.
- **Success**: sound plays, and the volumes are the same after a restart.

## Interacting with the desktop system

### UC-DESK-04: Stay available in the tray

- **Actor**: application developer.
- **Goal**: an application that can be reached while its window is hidden.
- **Flow**: add a tray icon with a menu, and handle the chosen item and the closing of the window.
- **Success**: the icon is shown, its items report back, and closing the window can hide it instead of ending the application.

### UC-DESK-05: Keep one running copy

- **Actor**: product user.
- **Goal**: to open a second file in the application that is already open.
- **Flow**: start the application again, with or without an argument.
- **Success**: no second window opens; the running one comes to the front and receives the argument.

### UC-DESK-06: Move and find other windows

- **Actor**: application developer.
- **Goal**: a launcher, a window switcher, or a tiling tool.
- **Flow**: ask for the list of windows, move or focus one, and register a system-wide hotkey.
- **Success**: windows are listed and moved as asked, the hotkey works while another application has the focus, and what a system does not support is reported as such.

### UC-DESK-07: Use the clipboard, dialogs, and the network

- **Actor**: application developer, AI agent.
- **Goal**: to copy, open a link, let the user pick a file, or fetch a document.
- **Flow**: send a request with a number of its own.
- **Success**: a reply with that number brings the result or the reason it failed, and the window stays responsive meanwhile.

## Working with files and programs

### UC-DESK-08: Remember state between runs

- **Actor**: application developer, AI agent.
- **Goal**: settings or progress that survive a restart.
- **Flow**: save a block of bytes; read it at the next start.
- **Success**: the bytes come back unchanged, and no other part can read or replace them.

### UC-DESK-09: Start another program or a terminal

- **Actor**: application developer.
- **Goal**: to open the user's editor, or a terminal in a folder.
- **Flow**: ask the engine to find the program and start it.
- **Success**: it runs on its own and stays open when the application closes; a missing program is reported.

### UC-DESK-10: React to changed files

- **Actor**: application developer.
- **Goal**: a view that follows a folder that other programs change.
- **Flow**: watch the folder.
- **Success**: changes are reported shortly after they happen, several quick ones together.

## Exclusions

- Several windows of one application.
- macOS, which is neither built nor tested.
- Printing, notifications, and accessibility services.
