# ADR-075: Areas are data with optional scripts behind a versioned API

Supersedes [ADR-058](archived/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md); with [ADR-072](ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md), [ADR-074](ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), [ADR-076](ADR-076-game-screens-are-a-native-module-driven-by-data.md), and [ADR-077](ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md), supersedes [ADR-060](archived/ADR-060-game-engine-parts-for-input-effects-and-world-state.md) and [ADR-064](archived/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md); with [ADR-074](ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), supersedes [ADR-062](archived/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md).

## Problem

A level written as a program embeds its map, spawns its entities, and repeats behaviour. It cannot be shipped apart from the game or checked against a contract, and what the player changed in it is lost on reload unless every game writes save code.

## Decision

- **An area is a folder.** `area.json` names a Tiled map, tilesets, sprites, sounds, music, triggers, prefabs, placed entities, the player's spawn, the camera, and gravity. Paths are relative to the folder, or `assets:` for shared assets. Absolute paths and `..` are refused.
- **The module owns the area's entities.** `game-area/load` reads the whole area before it replaces the current one, so a broken file leaves the running area in place. Unloading removes what the area placed. An application may name the one sender allowed to load and unload.
- **Prefabs compose.** A prefab may extend another, merging fields and component values over it, and may list child prefabs that spawn attached and leave with their parent.
- **Scripts are optional and sandboxed.** With the `game-area-scripts` feature, the Lua host runs an area's `init.lua` while the area is loaded ([ADR-091](ADR-091-a-guest-does-only-what-the-application-grants-under-a-name-of-its-own.md)).
- **The area API is versioned.** What a script or another owner may do to an area is the `game-area/*` topics. `area.json` declares the major version it was written for, and an area written for another is refused. A breaking change of the format or the topics raises the version; an optional addition does not.
- **An area keeps flags.** Scripts set them, and taken pickups and spent triggers set them too. They are saved through persistence and sent after a load, so a one-time reward survives a reload, a script restart, and a new session.
- **Save slots belong to the area part.** A slot holds the area, the followed entity's position, the flags, the components a prefab lists in `save`, and data the game supplies.
- **Areas are checked and reloaded in place.** Every area can be loaded without publishing anything, and the loaded area can be watched and reloaded when its files change.

## Rationale

- Unity scenes, Unreal levels, and Godot scenes treat a level as an asset with a small script for what is particular to it. Prefab variants and inherited scenes compose the same way, and merging JSON needs no new format.
- A versioned contract lets areas be written apart from the game, by designers, agents, or third parties, as Roblox's Luau API and WoW's addon API do.
- The Lua host already has a sandbox, a watchdog, and deny-lists; area scripts need no trust model of their own.
- The area part already owns flags and knows what it placed, so it is the one part that can save a game without asking for everything first.

## Rejected alternatives

- **Levels as WASM guests.** Every level is a program, and shared behaviour is copied into each.
- **Area scripts in WASM.** An area would stop being a folder of text that is edited and reloaded.
- **A map format of our own.** Tiled is the editor 2D games already use.
- **Flags in the script.** A script variable dies with the script.
- **A separate save module.** It would ask the area part for everything it saves.
- **Saving every component.** Most are configuration of the area file, and a save would freeze old tuning.
