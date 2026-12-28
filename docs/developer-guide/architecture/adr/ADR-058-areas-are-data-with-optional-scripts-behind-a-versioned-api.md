# ADR-058: Areas are data with optional scripts behind a versioned API

Superseded in part by [ADR-061](ADR-061-game-engine-extension-contracts.md), [ADR-062](ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md), and [ADR-064](ADR-064-game-engine-systems-saves-screens-states-and-inspection.md).

## Problem

A game's levels were programs: each embedded its map, spawned its entities, and contained its own behaviour. Adding a level meant writing and compiling code, a level could not be shipped apart from the game, and nothing a level did was checked against a contract.

## Decision

Areas are data, loaded by a native module behind the kernel's opt-in `area` feature, part of the game engine (ADR-059) as `GameEngine::areas`, registered after game-core and gameplay (ADR-057).

- **An area is a folder.** `area.json` names a Tiled map and its tileset images, the sprites the area uses, prefabs (entity templates with a body, a collider, per-state sprites, gameplay behaviours, and an optional interaction), the entities placed at load, the player's spawn, and the camera. Paths are relative to the folder, or `assets:` for the application's shared assets; absolute paths and `..` are refused.
- **The module owns the area's entities.** `area/load` reads the whole area before it replaces the current one, so a broken file leaves the running area in place. The module spawns and removes the entities, declares actors to gameplay, switches sprites on `gameplay/state`, and removes what it placed on unload. An application may name the one sender allowed to load and unload.
- **Scripts are optional and sandboxed.** An area folder with an `init.lua` has a script, run by the Lua host (ADR-051) while the area is loaded. With the kernel's `area-scripts` feature, the application gives the module the Lua host's control.
- **The area API is versioned.** What a script, or any other owner, may do to an area is the `area/*` topics: spawn and despawn named entities, grant rewards, ask for a transition, and hear interactions and defeats. `area.json` declares the API major version it was written for, `bones_messages::area::API_VERSION`; the module refuses an area written for another, and `area/loaded` reports the version.

## Rationale

- Established engines treat levels as assets: a map plus placed entities and settings, loaded and unloaded, with a small script for what is particular to the level. Unity scenes, Unreal levels with level blueprints, and Godot scenes all follow it.
- A versioned contract is what lets areas be written apart from the game, by designers, agents, or third parties: Roblox's Luau API and WoW's addon API are the model.
- Luau through the existing Lua host reuses its sandbox, watchdog, and deny-lists; area scripts need no new trust model.

## Consequences

- Most areas need no code; a new area is a folder.
- An area's files are read when it is loaded, so an edit takes effect the next time the area is entered; reloading the running area on change is follow-up work.
- Sprites are whole images, strips, sprite-sheet animations, or asset-pack entries; the module cuts sheets into strips because the renderer draws whole images.
- A breaking change to the area format or the `area/*` topics raises `API_VERSION`, and every area declares the version it needs.

## Rejected alternatives

- **Levels as WASM guests.** The previous shape. Every level is a program, and shared behaviour is copied into each.
- **Area scripts in WASM.** Any language and stronger isolation, but compiled: an area would stop being a folder of text an agent or designer edits and reloads.
- **A custom map format.** Tiled is the editor 2D games already use, and game-core already loads it.
