# Areas

Levels written as data. An area is a folder holding `area.json`, a Tiled map, sprites, and sounds; the area module reads it and builds the world: the map, the entities and their behaviours, the camera, the music, the doors, the pickups. It also keeps what must outlive a level: saved flags and save slots.

**Kernel feature:** `area` (`area-scripts` for Lua scripts) · **Builder:** `GameEngine::new().areas(Areas::new("areas"))` · **Example:** [`platformer`](../../../crates/bones-engine/examples/platformer/areas/hills/area.json), [`slots.rs`](../../../crates/bones-engine/examples/slots.rs)

## The idea

An area file has three layers, and most of the work is in the middle one:

- **Assets** — `sprites`, `sounds`, and a `map`, each given a name.
- **Prefabs** — entity templates: a sprite, a collider, a body kind, and components. A prefab is the *kind* of thing ("slime", "door", "coin").
- **Entities** — placements: a prefab at a position, optionally with a name and overrides. A placement is *one* thing in the level.

```mermaid
flowchart LR
    assets["sprites, sounds, map"] --> prefabs["prefabs<br/>what a slime is"]
    prefabs --> entities["entities<br/>this slime, here"]
    entities --> world["game-core + gameplay"]
```

Around them sit the level's rules: where the player starts (`spawn`), how the camera behaves, `gravity`, music, and **triggers** — named regions that report the player entering, or load another area like a door.

Your code talks to a loaded area through a small, versioned API of messages: it hears `area/picked` and `area/entered`, and it may `area/spawn` or `area/despawn`. That API is also what an area's own Lua script uses.

## Try it

The platformer example's `hills` area is complete and short. Run it, then open [`hills/area.json`](../../../crates/bones-engine/examples/platformer/areas/hills/area.json) beside it:

```sh
cargo run -p bones-engine --example platformer --features area,game-input,devtools
```

Now make a change and see it. Add a second hill by placing the existing prefab again in `entities`:

```json
{"prefab": "hill", "at": [200, 164]}
```

Run again: the hero can climb it. To skip the restarts while editing, give the composition `Areas::watch(0.5)`: the loaded area reloads whenever a file in its folder changes.

## How to

### Lay out an area

```json
{
  "api": 1,
  "title": "Grass Field",
  "order": 1,
  "map": {"tmx": "grass-field.tmx", "tilesets": {"grass": {"image": "assets:grass.png"}}},
  "spawn": [464, 464],
  "camera": {"viewport": [800, 600], "zoom": 1, "smoothing": 5, "look_ahead": 40},
  "sprites": {"box": {"image": "assets:box.png"}},
  "prefabs": {
    "box": {"sprite": "box", "collider": [20, 28], "body": "frictionless", "actor": {"rewards": {"coins": 1}}}
  },
  "entities": [{"prefab": "box", "at": [242, 442], "name": "box-1"}],
  "sounds": {"squish": "assets:squish.wav", "theme": "theme.ogg"},
  "music": {"sound": "theme", "volume": 0.6},
  "triggers": [{"name": "gate", "at": [600, 40], "half": [32, 16], "load": "ruins"}]
}
```

Paths are relative to the area folder, or `assets:<path>` for the shared folder `Areas::assets` names. Load it by folder name with `area/load`, or have the module load one at start with `Areas::start("grass-field")`.

### Give entities behaviour

Put behaviours in a prefab's `components`: `{"character": {}, "jump": {}}` makes a platformer hero, `{"health": {"max": 3}, "chase": {"speed": 60, "awareness": 200}}` a simple enemy. The [gameplay](gameplay.md) page lists them all. A prefab's `states` and `sounds` show a sprite and play a sound for each gameplay state:

```json
"slime": {
  "sprite": "slime_idle", "collider": [10, 8], "body": "kinematic",
  "states": {"walk": "slime_walk", "hurt": "slime_hurt"},
  "sounds": {"hurt": "squish"},
  "components": {"health": {"max": 2}, "chase": {"speed": 50, "awareness": 160, "stop": 12}}
}
```

### Compose prefabs

A prefab can **extend** another: it merges its fields and component values over the base, so a variant states only what differs:

```json
"slime":     {"sprite": "slime", "collider": [10, 8], "components": {"health": {"max": 2}, "chase": {"speed": 50}}},
"big-slime": {"extends": "slime", "components": {"health": {"max": 6}}}
```

`big-slime` keeps `chase` and the sprite and gets six health. Objects merge key by key; arrays and other values replace the base's.

A prefab can list **children**, spawned attached at an offset and removed with it:

```json
"torch": {"sprite": "torch", "children": [{"prefab": "flame", "offset": [0, -10]}]}
```

A placement merges over its prefab the same way, so one entity can differ from the rest: `{"prefab": "slime", "at": [80, 40], "components": {"health": {"max": 4}}}`.

### Make a door, a pickup, or a spawner

- **Door** — a trigger with `load`: entering it loads that area.
- **Camera room** — a trigger with `confine`: the camera stays inside it while the player is.
- **Pickup** — a prefab with `"pickup": {"kind": "coins", "amount": 1}`: touching it publishes `area/picked` and `area/reward`, and removes it. With `once`, a placed pickup stays taken for good.
- **Loot** — `"drops": "coin"` spawns a coin where the entity is defeated.
- **Spawner** — `"spawner": {"prefab": "slime", "every": 3, "max": 4, "total": 10}` keeps up to four slimes alive, ten in all.

### React to what happens

Subscribe to the area API's outbound topics. A coin counter:

<!-- generated: snippet examples/guide/app/src/area.rs#reward -->

```rust
if envelope.topic == Reward::TOPIC {
    if let Ok(reward) = Reward::decode(&envelope.payload) {
        if reward.kind == "coins" {
            self.coins += reward.amount;
        }
    }
}
```

<!-- /generated -->

The module publishes `area/entered` and `area/exited` for triggers, `area/picked` for pickups, `area/defeated` for named entities with behaviours, and `area/interacted` when the player interacts with an `interact` prefab.

### Remember things between visits

Each area keeps **flags**, small saved values that outlive the area and the session. A script sets one with `area/set-flag`; taken `once` pickups and spent `once` triggers set their own. After a load, and after each change, the module sends the area's flags as `area/flags`. `area/clear-flags` forgets them all, for a new game.

### Save and load a game

A save slot keeps the loaded area, where the player stands, every area's flags, the components each prefab lists in `save`, and data your game supplies:

```json
"hero": {"sprite": "hero", "save": ["health", "inventory"], "components": {"health": {"max": 5}}}
```

<!-- generated: snippet examples/guide/guest/src/area.rs#slots -->

```rust
use bones_engine_messages::area::{LoadSlot, SaveSlot};

bus::publish(&SaveSlot {
    slot: 1,
    data: r#"{"coins": 12}"#,
});
bus::publish(&LoadSlot { slot: 1 });
```

<!-- /generated -->

`area/slots` lists the filled slots as JSON on the first frame and after each change, which is all a menu needs; `area/slot-loaded` hands back the position and your data after a load. The [slots example](../../../crates/bones-engine/examples/slots.rs) is a two-slot menu in about a hundred lines.

Only the components a prefab lists are saved: the rest is tuning that lives in `area.json`, and saving it would freeze old numbers into every save.

### Script an area in Lua

An area folder with `init.lua` has a script, started when the area loads and stopped when it unloads. It is an ordinary [Lua guest](../extensions/lua.md) that speaks the area API:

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

Pass the Lua host's control to `Areas::scripts(control)`, with the areas folder as the host's guests folder.

### Check every area in a build

`Areas::check()` loads every area into a throwaway loader and returns each one's problem, publishing nothing: wire it to a `--check-areas` flag or a test. A broken file at run time leaves the running area in place and logs why.

## Reference

### `Areas`

| Call                 | Does                                                                              |
| -------------------- | --------------------------------------------------------------------------------- |
| `Areas::new(folder)` | the folder of area folders                                                        |
| `.assets(folder)`    | where `assets:` paths resolve                                                     |
| `.controller(name)`  | the only sender allowed to load and unload areas, clear flags, and use save slots |
| `.follow(entity)`    | the entity of yours the camera follows and triggers watch, usually the player     |
| `.start(area)`       | loads an area on the first frame                                                  |
| `.watch(seconds)`    | reloads the loaded area when its files change                                     |
| `.scripts(control)`  | runs each area's `init.lua` on the Lua host                                       |
| `.check()`           | validates every area and returns each one's problem                               |

### `area.json`

The fields below are made from the types that read the file. [`schemas/game-engine-area.schema.json`](../../../schemas/game-engine-area.schema.json) is the same format as a JSON Schema, for an editor to check an area as you type.

<!-- generated: schema schemas/game-engine-area.schema.json -->

| Field         | Type                       | Meaning                                                                                                                             |
| ------------- | -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `api`         | integer, required          | The area API version it is written for, `1`; another is refused.                                                                    |
| `camera`      | Camera                     | How the camera follows the player and what it shows.                                                                                |
| `description` | string                     | One line about the area.                                                                                                            |
| `entities`    | list of Placement          | What the area places when it loads.                                                                                                 |
| `gravity`     | number, default `0`        | What characters fall under, in world units per second squared, down the screen; `0` is a world seen from above.                     |
| `hearing`     | number, default `0`        | How far sounds carry from the camera's centre; `0` plays them in full anywhere.                                                     |
| `map`         | Map                        | A Tiled map and an image per tileset, if the area has one.                                                                          |
| `music`       | Music                      | The sound that loops while the area is loaded.                                                                                      |
| `order`       | integer, default `0`       | Where the area sorts in a list; lower first, then by folder name. `title`, `description`, and `order` are what the area list shows. |
| `player`      | string                     | A prefab spawned at `spawn` and followed, for a game with no player entity of its own.                                              |
| `prefabs`     | name → Prefab              | Entity templates, by name. A prefab may `extends` another, whose fields and components it merges over.                              |
| `sounds`      | name → string              | Sound files, by name.                                                                                                               |
| `spawn`       | [number, number], required | Where the player starts, in world units.                                                                                            |
| `sprites`     | name → Sprite              | Images and animations, by name: a still image or strip, a sheet animation, or a pack entry.                                         |
| `title`       | string, required           | The name players see.                                                                                                               |
| `triggers`    | list of Trigger            | Regions the followed entity can enter and leave: doors, camera confines, one-off events.                                            |
| `views`       | list of View               | More viewports: a split-screen half following a named entity, or a minimap.                                                         |

<!-- /generated -->

#### Camera

<!-- generated: schema schemas/game-engine-area.schema.json#Camera -->

| Field        | Type                                   | Meaning                                                              |
| ------------ | -------------------------------------- | -------------------------------------------------------------------- |
| `bounds`     | [number, number, number, number]       | What it may show, `[left, top, right, bottom]`; the map when absent. |
| `look_ahead` | number, default `0`                    | World units shown ahead of the followed entity as it moves.          |
| `rect`       | [integer, integer, integer, integer]   | The part of the screen it draws, `[x, y, width, height]`.            |
| `smoothing`  | number, default `0`                    | How quickly it catches up; `0` follows without easing.               |
| `viewport`   | [number, number], default `[800, 600]` | The world size it shows at zoom `1`.                                 |
| `zoom`       | number, default `1`                    | World magnification.                                                 |

<!-- /generated -->

#### View

<!-- generated: schema schemas/game-engine-area.schema.json#View -->

| Field    | Type                                           | Meaning                                                            |
| -------- | ---------------------------------------------- | ------------------------------------------------------------------ |
| `follow` | string                                         | The placed entity it follows; the camera's own target when absent. |
| `rect`   | [integer, integer, integer, integer], required | `[x, y, width, height]` on screen.                                 |
| `zoom`   | number, default `1`                            | World magnification.                                               |

<!-- /generated -->

#### Map

<!-- generated: schema schemas/game-engine-area.schema.json#Map -->

| Field      | Type             | Meaning                                              |
| ---------- | ---------------- | ---------------------------------------------------- |
| `tilesets` | name → Tileset   | Each tileset the map draws from, by its `.tmx` name. |
| `tmx`      | string, required | The `.tmx` file.                                     |

<!-- /generated -->

#### Tileset

<!-- generated: schema schemas/game-engine-area.schema.json#Tileset -->

| Field     | Type               | Meaning                                                                                                                                     |
| --------- | ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `extrude` | [integer, integer] | `[tile, pad]`: pad every `tile`-sized cell with `pad` pixels of its own edge, for a `.tmx` tileset with margin `pad` and spacing `2 * pad`. |
| `image`   | string, required   | The tileset image.                                                                                                                          |

<!-- /generated -->

#### Sprite

A sprite has one source: `image` alone, `sheet` with `animation`, or `pack` with `asset` and `animation`.

<!-- generated: schema schemas/game-engine-area.schema.json#Sprite -->

| Field       | Type                    | Meaning                                                                                           |
| ----------- | ----------------------- | ------------------------------------------------------------------------------------------------- |
| `animation` | string                  | The animation of `sheet`, or of `asset` in `pack`.                                                |
| `asset`     | string                  | The sheet in `pack`.                                                                              |
| `feet`      | [integer, integer]      | Moves a sheet's `origin_feet` to this frame point, so feet land where the entity's collider ends. |
| `fps`       | number, default `0`     | Frames per second of an `image` strip.                                                            |
| `frames`    | integer, default `1`    | Frames in an `image` strip.                                                                       |
| `image`     | string                  | A still image, or a strip of `frames` equal frames left to right.                                 |
| `loop`      | boolean, default `true` | Whether an `image` strip loops.                                                                   |
| `pack`      | string                  | An asset pack's manifest; with `asset` and `animation`, one animation of one of its sheets.       |
| `sheet`     | string                  | A sprite-sheet document; with `animation`, one of its animations.                                 |

<!-- /generated -->

#### Music

<!-- generated: schema schemas/game-engine-area.schema.json#Music -->

| Field    | Type                | Meaning               |
| -------- | ------------------- | --------------------- |
| `sound`  | string, required    | A name from `sounds`. |
| `volume` | number, default `1` | From `0` to `1`.      |

<!-- /generated -->

#### Trigger

<!-- generated: schema schemas/game-engine-area.schema.json#Trigger -->

| Field     | Type                       | Meaning                                                          |
| --------- | -------------------------- | ---------------------------------------------------------------- |
| `at`      | [number, number], required | The region's centre, in world units.                             |
| `confine` | boolean, default `false`   | Keeps the camera inside the region while the followed entity is. |
| `half`    | [number, number], required | The region's half extents.                                       |
| `load`    | string                     | An area to load on entering: a door.                             |
| `name`    | string, required           | Reported in `area/entered` and `area/exited`.                    |
| `once`    | boolean, default `false`   | Fires once, then never again; the saved flags remember it.       |

<!-- /generated -->

### Prefab

<!-- generated: schema schemas/game-engine-area.schema.json#Prefab -->

| Field        | Type                               | Meaning                                                                                  |
| ------------ | ---------------------------------- | ---------------------------------------------------------------------------------------- |
| `actor`      | any                                | Behaviours in the older `gameplay` actor format.                                         |
| `body`       | Body                               | How its body moves and blocks; `fixed` when absent.                                      |
| `children`   | list of Child                      | Attached child prefabs, spawned recursively.                                             |
| `collider`   | [number, number], default `[0, 0]` | Collider half extents; `[0, 0]` has no collider.                                         |
| `components` | object                             | Named values attached when the prefab spawns; a behaviour's name attaches the behaviour. |
| `draw`       | [integer, integer]                 | Drawn size; the sprite's frame size when left out.                                       |
| `drops`      | string                             | A prefab spawned where it is defeated.                                                   |
| `extends`    | string                             | A prefab whose fields and components this one merges over, object by object.             |
| `interact`   | boolean, default `false`           | Whether the player can interact with it.                                                 |
| `pickup`     | Pickup                             | Picked up when the followed entity touches it.                                           |
| `save`       | list of string                     | Components a save slot keeps for each placed entity of this prefab.                      |
| `shape`      | Shape                              | The collider's outline; `rect` when absent.                                              |
| `sounds`     | name → string                      | The sound to play at each `gameplay/state`, such as `{"hurt": "squish"}`.                |
| `spawner`    | Spawner                            | Spawns another prefab over time.                                                         |
| `sprite`     | string                             | The sprite it shows; none is an invisible entity.                                        |
| `states`     | name → string                      | The sprite to show for each `gameplay/state`, such as `{"walk": "slime_walk"}`.          |

<!-- /generated -->

#### Child

<!-- generated: schema schemas/game-engine-area.schema.json#Child -->

| Field    | Type                       | Meaning                             |
| -------- | -------------------------- | ----------------------------------- |
| `offset` | [number, number], required | World-space offset from its parent. |
| `prefab` | string, required           | Name of the child prefab.           |

<!-- /generated -->

#### Pickup

<!-- generated: schema schemas/game-engine-area.schema.json#Pickup -->

| Field    | Type                     | Meaning                                                              |
| -------- | ------------------------ | -------------------------------------------------------------------- |
| `amount` | integer, default `1`     | Sent as `area/reward`'s amount.                                      |
| `kind`   | string, required         | Sent as `area/reward`'s kind, such as `coins`.                       |
| `once`   | boolean, default `false` | A placed pickup taken once stays taken: the saved flags remember it. |
| `reach`  | number, default `24`     | Distance from the pickup's centre that counts as touching it.        |

<!-- /generated -->

#### Spawner

<!-- generated: schema schemas/game-engine-area.schema.json#Spawner -->

| Field    | Type                 | Meaning                                                   |
| -------- | -------------------- | --------------------------------------------------------- |
| `every`  | number, required     | Seconds between spawns.                                   |
| `max`    | integer, default `1` | Most spawned entities alive at once.                      |
| `prefab` | string, required     | What it spawns.                                           |
| `total`  | integer              | Spawns stop after this many in total; absent means never. |

<!-- /generated -->

#### Shape

<!-- generated: schema schemas/game-engine-area.schema.json#Shape -->

| Value      | Meaning                                                       |
| ---------- | ------------------------------------------------------------- |
| `rect`     | The box itself.                                               |
| `triangle` | The isosceles triangle inscribed in the box, apex up: a hill. |

<!-- /generated -->

#### Body

See [body kinds](game-core.md#the-idea).

<!-- generated: schema schemas/game-engine-area.schema.json#Body -->

| Value          | Meaning                                         |
| -------------- | ----------------------------------------------- |
| `fixed`        | Never moves; blocks others.                     |
| `dynamic`      | Pushed by others.                               |
| `kinematic`    | Moves only as commanded; pushes others.         |
| `frictionless` | Moves as commanded or pushed, without friction. |

<!-- /generated -->

### Placement

<!-- generated: schema schemas/game-engine-area.schema.json#Placement -->

| Field        | Type                       | Meaning                                                 |
| ------------ | -------------------------- | ------------------------------------------------------- |
| `actor`      | any                        | Merged over the prefab's actor, object by object.       |
| `at`         | [number, number], required | Where its centre stands.                                |
| `collider`   | [number, number]           | Replaces the prefab's collider.                         |
| `components` | object                     | Named values merged over prefab components.             |
| `name`       | string                     | Its name for scripts; `<prefab>-<index>` when left out. |
| `prefab`     | string, required           | What it is: a name from `prefabs`.                      |

<!-- /generated -->

### Topics

The topics marked "Area API" are what a script or any other owner may use, versioned by `api`; the rest — loading, unloading, flags, and save slots — belong to the application, limited to the controller.

<!-- generated: topics area/ -->

| Topic              | Fields                              | What it does                                                                                                            |
| ------------------ | ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `area/clear-flags` | none                                | Forgets every area's saved flags.                                                                                       |
| `area/save-slot`   | `slot`, `data`                      | Saves the game into a numbered slot.                                                                                    |
| `area/load-slot`   | `slot`                              | Brings a saved slot back.                                                                                               |
| `area/clear-slot`  | `slot`                              | Empties a slot.                                                                                                         |
| `area/slot-loaded` | `slot`, `x`, `y`, `area`, `data`    | A slot was brought back.                                                                                                |
| `area/slots`       | `list`                              | The filled slots, at start and after each change.                                                                       |
| `area/load`        | `area`                              | Loads an area by its folder name, unloading the current one first.                                                      |
| `area/unload`      | none                                | Unloads the current area.                                                                                               |
| `area/loaded`      | `api`, `spawn_x`, `spawn_y`, `area` | An area finished loading.                                                                                               |
| `area/unloaded`    | `area`                              | The current area was unloaded.                                                                                          |
| `area/spawn`       | `x`, `y`, `name`, `prefab`          | Area API: spawns one of the area's prefabs under a new name; a name already in use is refused.                          |
| `area/despawn`     | `name`                              | Area API: removes a named entity of the area.                                                                           |
| `area/reward`      | `amount`, `kind`                    | Area API: grants the player a reward.                                                                                   |
| `area/transition`  | `area`                              | Area API: asks the game to move the player to another area.                                                             |
| `area/interact`    | `x`, `y`, `reach`                   | Asks which interactable entity the player faces; the module answers with `area/interacted`.                             |
| `area/interacted`  | `name`                              | Area API: the player interacted with a named entity that declares `interact`.                                           |
| `area/defeated`    | `name`, `prefab`                    | Area API: a named entity with behaviours was defeated.                                                                  |
| `area/entered`     | `name`                              | Area API: the player entered a named trigger region.                                                                    |
| `area/exited`      | `name`                              | Area API: the player left a named trigger region.                                                                       |
| `area/picked`      | `name`, `prefab`                    | Area API: the player picked up a named pickup; its reward follows as `area/reward`.                                     |
| `area/set-flag`    | `key`, `value`                      | Area API: sets one of the current area's saved flags; an empty value clears it. Flags outlive the area and the session. |
| `area/flags`       | `area`, `flags`                     | Area API: the current area's saved flags, published when its script starts and after each change.                       |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->

A direct send to `area` answers the areas as a JSON list of `{name, title, description}`.

## Limits

- One area is loaded at a time; loading another replaces it.
- Paths cannot leave the area folder or the assets folder: absolute paths and `..` are refused.
- Flags and slots are saved through the persistence module, so they live wherever the application keeps its saved state.

## Go deeper

- Decisions: [ADR-058](../../developer-guide/architecture/adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md) (areas as data), [ADR-062](../../developer-guide/architecture/adr/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md) (prefab composition), [ADR-064](../../developer-guide/architecture/adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md) (save slots).
- [The module](../../../crates/bones-engine/src/modules/game_engine/area/README.md) — working on the area module, and its sprite-sheet reader.
