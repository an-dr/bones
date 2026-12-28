# ADR-060: Game engine parts for input, effects, and world state

Superseded by [ADR-072](../ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md), [ADR-074](../ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), [ADR-075](../ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), [ADR-076](../ADR-076-game-screens-are-a-native-module-driven-by-data.md), and [ADR-077](../ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md).

## Problem

A game built on the game engine (ADR-059) still wrote engine work by hand. It read raw keys, so controls could not be rebound and a gamepad needed its own code. It had no screen fades, particles, or camera shake. Enemies could only walk straight at one target, so walls stopped them. Areas could not play sounds, mark regions, or hold pickups, and nothing they changed survived a reload. Screens could not show images. Each game would solve these again, differently.

## Decision

The game engine gains two parts and grows three, each driven by data or typed messages like the parts before it.

- **Input actions** (`input`, endpoint `actions`). Keys, gamepad buttons, and stick directions are bound to named actions in a JSON table. The part publishes `actions/pressed` and `actions/released` when an action starts and stops, with no repeat while it is held. `actions/bind` replaces the table, and `actions/capture` binds the next input, which is how a game rebinds a control. Code that plays the game hears actions, not keys.
- **Effects** (`effects`, endpoint `effects`). `effects/fade` fades a full-screen colour and `effects/particles` bursts square particles in world space. The part draws them above the scene and below game screens. Camera shake is a game-core entity op, `ShakeCamera`, because game-core owns the camera.
- **Smarter actors** (gameplay). `gameplay/target` adds a target, `gameplay/untarget` removes one, and each actor goes for the nearest. `gameplay/obstacles` gives the boxes actors path around with a grid A*. New actor behaviours are `ranged` (projectiles that gameplay moves and resolves, announced as `gameplay/projectile` and `projectile-end`), `patrol`, and `flee`.
- **World state in areas** (area). `area.json` gains `sounds`, `music`, and `triggers`; prefabs gain state `sounds`, `pickup`, `drops`, and `spawner`. The area part sends gameplay the obstacles of its fixed bodies, shows a projectile as the prefab its `kind` names, and reports `area/entered`, `exited`, and `picked`. Each area keeps saved **flags**: scripts set them with `area/set-flag`, taken pickups and spent triggers set them too, and the part saves them through the persistence module and sends them as `area/flags` after a load. `Areas::check` loads every area without publishing anything, and `Areas::watch` reloads the loaded area when its files change.
- **Images on screens** (game-ui). `game-ui/image` gives the sender's screens a PNG by name. The part uploads it as its own UI texture, because the draw-target cannot reach the renderer's sprites.
- **Sprites from one sheet** (game-core). `SetSpriteSource` plays an entity's animation from a point in a shared sheet, with a pivot, so a whole sheet is loaded once and its frames are not cut into strips.

## Rationale

- Engines put this layer in the engine. Godot's InputMap and Unity's Input System bind devices to actions. Particles, tweens, and shake are standard engine services. Navigation, trigger volumes, and pickups are what level data describes. Each game writing its own is the cost the game engine exists to remove.
- Actions as messages keep the bus the one interface: a script, a test, or a replay presses an action the same way a key does, and rebinding changes no code.
- Flags owned by the area part make world state data rather than script variables. A one-time reward, a taken pickup, or a door that opened once survives an area reload, a script restart, and a new session, with no save code in the game.
- Pathfinding on a grid around boxes is enough for top-down action areas. The boxes come from data the area already holds, so no level needs a separate navigation mesh.
- Images through the UI's own textures keep game-ui independent of the renderer's sprite cache, just as glyph atlases are.

## Consequences

- A game composes `GameEngine::new().actions(...).effects()` beside its areas and screens, and its player code subscribes to actions.
- Area folders can describe more of a level, and `--check`-style validation is one call. The area API stays at major version 1: everything added is optional and additive.
- New wire messages: `actions/*`, `effects/*`, `gameplay/untarget`, `obstacles`, `projectile`, `projectile-end`, `area/entered`, `exited`, `picked`, `set-flag`, `flags`, and `game-ui/image`, plus the entity ops `SetSpriteSource` and `ShakeCamera`. All are additive.
- Obstacles are only fixed bodies the area places. Tile-map collision layers do not feed pathfinding yet.
- Hit-stop, text input, scrolling, crisp text at the window's scale, UI animation, and a localisation table are not part of this decision. A game localises today by binding every visible string.

## Rejected alternatives

- **Actions inside game-ui or the player's code.** Screens already read keys for focus; tying gameplay actions to them would make rebinding a UI concern, and each game's code would keep its own key table.
- **Flags in each area's script.** A script variable dies with the script: the one-time merchant reward paid again after every reload.
- **A navigation mesh.** It suits free-form 3D levels; top-down areas built from boxes get the same paths from a grid, with nothing extra to author.
- **Images through the renderer's sprite cache.** The draw-target cannot sample those sprites, and reaching across would couple game-ui to the renderer's internals.
