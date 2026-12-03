# bones-game-engine-area

Areas written as data: a Tiled map, placed entities with gameplay behaviours, and an optional Lua script behind a versioned area API ([ADR-058](../../../../docs/adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md)).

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

```json
{
  "api": 1,
  "title": "Grass Field",
  "order": 1,
  "map": {"tmx": "grass-field.tmx", "tilesets": {"grass": {"image": "assets:grass.png"}}},
  "spawn": [464, 464],
  "camera": {"viewport": [800, 600], "zoom": 1, "smoothing": 5},
  "sprites": {"box": {"image": "assets:box.png"}},
  "prefabs": {
    "box": {"sprite": "box", "collider": [20, 28], "body": "frictionless", "actor": {"rewards": {"coins": 1}}}
  },
  "entities": [{"prefab": "box", "at": [242, 442], "name": "box-1"}]
}
```

- **`api`** is the area API major version the area is written for, `bones_messages::area::API_VERSION`. Another version is refused.
- **`map`** is a Tiled map and the image for each tileset it names; `extrude: [tile, pad]` pads tiles against seams.
- **`sprites`** are whole images (`image`, optionally `frames`, `fps`, `loop`), a sprite-sheet animation (`sheet`, `animation`, `feet`), or an asset-pack entry (`pack`, `asset`, `animation`).
- **`prefabs`** are entity templates: `sprite`, `collider` half extents, `body` (`fixed`, `dynamic`, `kinematic`, `frictionless`), per-state sprites in `states` keyed by gameplay state, a gameplay `actor`, and `interact` to answer the player's interaction.
- **`entities`** are placed at load: a `prefab`, a position, and optionally a `name`, a `collider`, and an `actor` merged over the prefab's.

Paths are relative to the area folder, or `assets:<path>` in the shared assets. Absolute paths and `..` are refused. A death drops an entity's collider; `gone` removes it.

The whole area is read before it replaces the current one, so a broken file leaves the running area in place and logs the error. Files are read on every load, so an edit takes effect the next time the area is entered.

## The area API

What a script, or any other owner, may do to the loaded area. These topics are the versioned contract.

| Topic              | Direction | Meaning                                                    |
| ------------------ | --------- | ---------------------------------------------------------- |
| `area/spawn`       | in        | spawn a prefab under a new name                            |
| `area/despawn`     | in        | remove a named entity                                      |
| `area/reward`      | in        | grant the player a reward, for the game to apply           |
| `area/transition`  | in        | ask the game to move the player to another area            |
| `area/interact`    | in        | the player's code asks what it faces                       |
| `area/interacted`  | out       | the player interacted with a named entity                  |
| `area/defeated`    | out       | a named entity with behaviours was defeated                |

`area/load`, `unload`, `loaded`, and `unloaded` belong to the application. Field layouts are in [wire-format.md](../../../../wit/wire-format.md#area).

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

`sheet` reads sprite-sheet descriptions and asset-pack manifests and cuts an animation into the single-row strip the renderer plays. A game's native code uses it for its own characters.
