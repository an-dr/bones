# Use cases: games

A 2D game on **bones** is mostly data: areas, components, screens, and key tables in files. Code is written only for what the game does differently ([ADR-072](../architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md)).

## Building a world

### UC-GAME-01: Build a playable area without game code

- **Actor**: application developer, AI agent.
- **Goal**: a level with ground, obstacles, and things in it.
- **Flow**: write an area file that names its map, templates, and entities; name it as the starting area and run the game.
- **Success**: the area appears as written, bodies collide, and a mistake in the file is reported with the place in the file.

### UC-GAME-02: Give a character its movement and abilities

- **Actor**: application developer, AI agent.
- **Goal**: a player or an enemy that moves, fights, or follows.
- **Flow**: add behaviour components with their values to a template in the area file.
- **Success**: the character runs, jumps, takes damage, or finds its way as the values say, with no code for it.

### UC-GAME-03: Let the player choose and change the controls

- **Actor**: application developer, AI agent.
- **Goal**: the same action on a key, a button of a gamepad, or a stick, for one or several players.
- **Flow**: write a table of actions and their inputs; offer a rebinding screen that captures the next input.
- **Success**: each listed input triggers the action, each player is moved by their own device, and a changed binding is used at once.

### UC-GAME-04: Show menus and a heads-up display

- **Actor**: application developer, AI agent.
- **Goal**: screens drawn over the game in its own style and language.
- **Flow**: describe the screens as data, bind their text and values, and open or close them by name.
- **Success**: screens stack, can be used by mouse, keyboard, and gamepad, and show the current values; the game reacts to what was chosen.

## Adding what data cannot say

### UC-GAME-05: Write a behaviour the engine does not have

- **Actor**: application developer, AI agent.
- **Goal**: one rule special to the game, beside the ready ones.
- **Flow**: register it in Rust, or write it in a Lua guest; name it in a prefab like any other.
- **Success**: it runs on every entity that carries it, and wrong parameters are refused with a message that names them.

## Playing

### UC-GAME-06: Pause and resume the game

- **Actor**: product user.
- **Goal**: a menu that stops the world but not itself.
- **Flow**: open the pause menu; close it.
- **Success**: movement, effects, and game sounds stop and continue from the same place, while the menu keeps working.

### UC-GAME-07: Save and continue

- **Actor**: product user.
- **Goal**: to carry on another day where they stopped.
- **Flow**: save to a slot; start the game again and load the slot.
- **Success**: the area, the player, and what was collected or defeated are as they were.

## Checking a game

### UC-GAME-08: Test a level without a window

- **Actor**: application developer, CI, AI agent.
- **Goal**: to know that a level still works after a change.
- **Flow**: load the game in a test, press named inputs, advance a number of steps, and read positions or a picture.
- **Success**: the same steps give the same result every time, on a machine without a screen.

### UC-GAME-09: See what an entity carries while the game runs

- **Actor**: application developer, AI agent.
- **Goal**: to learn why something does not behave.
- **Flow**: open the inspector in the running game and pick an entity.
- **Success**: its components and their current values are shown and follow the game.

## Exclusions

- 3D, and custom shaders.
- Networked play: the engine sends nothing between machines.
- A visual editor: areas and screens are text files, checked in an editor by their schemas.
