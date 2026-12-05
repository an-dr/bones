# bones-game-engine-area

Areas written as data: a Tiled map, placed entities with gameplay behaviours, and an optional Lua script behind a versioned area API ([ADR-058](../../../../docs/developer-guide/adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md)).

## Quick start

Add it to the [game engine](../README.md) (kernel feature `area`, or `area-scripts` for scripts); it brings gameplay with it:

```rust
use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;

Kernel::new()
    .game_engine(GameEngine::new().areas(
        Areas::new("areas").assets("assets").controller("session").follow(1),
    ))
    .run()?;
```

- `assets` is the folder `assets:` paths resolve in.
- `controller` names the only sender allowed to load and unload areas.
- `follow` is the entity the area's camera follows, usually the player.
- `scripts(control)` starts each area's `init.lua`; pass the Lua host's `LuaControl`, with the areas folder as the host's guests folder.

Load an area by its folder name with `area/load`; the module answers `area/loaded` with the spawn point. A direct send to `"area"` returns the areas as a JSON list of `{name, title, description}`, sorted by `order`.

## The area format

An area is a folder holding `area.json`:

Prefab and placement `components` objects attach named JSON values to spawned entities. A placement merges object values recursively over its prefab; non-object values replace the prefab value.

A prefab can name `extends` to inherit another prefab. Its fields and nested component values merge over the base; arrays and non-object values replace the base. Missing bases and inheritance cycles are load errors.

Prefab `children` is a list of `{ "prefab": "name", "offset": [x, y] }`. Each entry spawns an attached entity with that offset, including its own children. Child-prefab cycles and unknown names are load errors; removing a placed parent also removes its descendants.

```json
{
  "api": 1,
  "title": "Grass Field",
  "order": 1,
  "map": {"tmx": "grass-field.tmx", "tilesets": {"grass": {"image": "assets:grass.png"}}},
  "spawn": [464, 464],
  "gravity": 0,
  "camera": {"viewport": [800, 600], "zoom": 1, "smoothing": 5, "look_ahead": 40},
  "sprites": {"box": {"image": "assets:box.png"}},
  "prefabs": {
    "box": {"sprite": "box", "collider": [20, 28], "body": "frictionless", "actor": {"rewards": {"coins": 1}}}
  },
  "entities": [{"prefab": "box", "at": [242, 442], "name": "box-1"}],
  "sounds": {"squish": "assets:squish.wav", "theme": "theme.ogg"},
  "music": {"sound": "theme", "volume": 0.6},
  "triggers": [{"name": "gate", "at": [600, 40], "half": [32, 16], "load": "ruins", "once": false}]
}
```

- **`api`** is the area API major version the area is written for, `bones_messages::area::API_VERSION`. Another version is refused.
- **`gravity`** is what characters fall under, down the screen in world units per second squared; `0`, the default, is a world seen from above.
- **`player`** names a prefab spawned at `spawn` and followed by the camera, for a game that follows no entity of its own.
- **`camera`** is how the followed entity is shown: `viewport`, `zoom`, `smoothing`, `look_ahead` (how much more is seen ahead of a moving target), `bounds` `[left, top, right, bottom]` the view stays inside (the map when absent), and `rect` `[x, y, width, height]`, the part of the screen it draws.
- **`views`** are further viewports, each `{rect, zoom, follow}`: a split screen half following another placed entity, or a minimap following the same one.
- **`hearing`** is how far the area's sounds carry from the middle of the camera, in world units; `0`, the default, plays them in full wherever they happen.
- **`map`** is a Tiled map and the image for each tileset it names; `extrude: [tile, pad]` pads tiles against seams.
- **`sprites`** are whole images (`image`, optionally `frames`, `fps`, `loop`), a sprite-sheet animation (`sheet`, `animation`, `feet`), or an asset-pack entry (`pack`, `asset`, `animation`).
- **`prefabs`** are entity templates: `save`, the components a save slot keeps, `sprite`, `collider` half extents, its `shape` (`rect`, or `triangle` for a hill characters walk over), `body` (`fixed`, `dynamic`, `kinematic`, `frictionless`), per-state sprites in `states` keyed by gameplay state, a gameplay `actor`, and `interact` to answer the player's interaction.
- **`entities`** are placed at load: a `prefab`, a position, and optionally a `name`, a `collider`, and an `actor` merged over the prefab's.
- **`sounds`** name sound files; **`music`** loops one of them while the area is loaded. A prefab's `sounds` plays one at a gameplay state, such as `{"hurt": "squish"}`.
- **`triggers`** are named regions. When the followed entity enters or leaves one, the module publishes `area/entered` or `area/exited`. With `load`, entering loads that area: a door. With `confine`, the camera stays inside the region while the followed entity is in it. With `once`, it fires only once, ever.
- A prefab's **`pickup`** `{kind, amount, reach, once}` is taken when the followed entity comes within `reach` (default `24`). The module publishes `area/picked` and `area/reward` and removes the pickup. With `once`, a placed pickup stays taken.
- A prefab's **`drops`** names a prefab spawned where it is defeated.
- A prefab's **`spawner`** `{prefab, every, max, total}` spawns `prefab` at its position every `every` seconds while fewer than `max` of its spawns are alive, up to `total` in all.

**Obstacles.** After a load, the module sends `gameplay/obstacles` with the box of every placed fixed body that has a collider, so actors path around walls and props.

**Projectiles.** For each `gameplay/projectile` whose `kind` names a prefab, the module spawns that prefab moving with the shot and removes it at `gameplay/projectile-end`.

**Saved flags.** Each area keeps flags that outlive the area and the session. A script sets one with `area/set-flag` (an empty value clears it). Taken `once` pickups and spent `once` triggers set their own. The module saves every area's flags through the persistence module and sends the loaded area's flags as `area/flags` on the tick after a load, once the area's script has subscribed, and after each change. `area/clear-flags` forgets them all, for a new game.

**Save slots.** `area/save-slot {slot, data}` keeps the loaded area, where the followed entity stands, every area's flags, the components a prefab lists in `save` (such as `"save": ["health", "inventory"]`) for each named placement, and the owner's own `data`. `area/load-slot` restores the flags, loads the area, sets the saved components, moves the module's own player, and answers `area/slot-loaded` with the position and `data`, so a game that owns its player puts it back itself. `area/clear-slot` empties one. `area/slots` lists the filled slots as JSON, on the first frame and after each change, which is all a menu needs ([slots example](../../examples/slots.rs)). Slots persist with the flags; a save written before slots existed still reads.

Paths are relative to the area folder, or `assets:<path>` in the shared assets. Absolute paths and `..` are refused. A death drops an entity's collider and keeps its components; `gone` removes it and its attached children.

The whole area is read before it replaces the current one, so a broken file leaves the running area in place and logs the error. Files are read on every load, so an edit takes effect the next time the area is entered.

- **`Areas::start(area)`** loads an area on the first frame, for a game with no code that sends `area/load`.
- **`Areas::watch(seconds)`** reloads the loaded area, script included, when a file in its folder changes. Use it while editing areas.
- **`Areas::check()`** loads every area into a throwaway loader and returns each one's problem, publishing nothing: a validator for a build step or a `--check-areas` flag.

## The area API

What a script, or any other owner, may do to the loaded area. These topics are the versioned contract.

| Topic             | Direction | Meaning                                           |
| ----------------- | --------- | ------------------------------------------------- |
| `area/spawn`      | in        | spawn a prefab under a new name                   |
| `area/despawn`    | in        | remove a named entity                             |
| `area/reward`     | in        | grant the player a reward, for the game to apply  |
| `area/transition` | in        | ask the game to move the player to another area   |
| `area/interact`   | in        | the player's code asks what it faces              |
| `area/interacted` | out       | the player interacted with a named entity         |
| `area/defeated`   | out       | a named entity with behaviours was defeated       |
| `area/entered`    | out       | the followed entity entered a named trigger       |
| `area/exited`     | out       | the followed entity left a named trigger          |
| `area/picked`     | out       | the followed entity took a named pickup           |
| `area/set-flag`   | in        | set or clear one of the loaded area's saved flags |
| `area/flags`      | out       | the loaded area's saved flags, as a JSON object   |

`area/load`, `unload`, `loaded`, `unloaded`, `clear-flags`, and the save slot topics belong to the application. Field layouts are in [wire-format.md](../../../../wit/wire-format.md#area).

## Scripts

An area folder with `init.lua` has a script, started when the area loads and stopped when it unloads. It is an ordinary Lua guest (ADR-051): the application's deny-list applies, and `bones.messages` encodes and decodes the area API:

```lua
function init()
  bones.subscribe("area/interacted")
end

function on_message(topic, sender, payload)
  local event = bones.messages.decode(topic, payload)
  if event.name == "merchant" then
    bones.publish("area/reward", bones.messages.encode("area/reward", {kind = "coins", amount = 5}))
  end
end
```

## Sprite sheets

`sheet` reads sprite-sheet descriptions and asset-pack manifests. When an animation's frames sit left to right in one row, `SpriteSheet::source` gives its position in the sheet and a pivot, and the area loads the sheet once and plays every animation from it with game-core's `SetSpriteSource`. Other layouts are cut into a single-row strip. A game's native code uses it for its own characters.
