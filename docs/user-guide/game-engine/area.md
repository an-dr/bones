# area

Levels written as data. An area is a folder holding `area.json`, a Tiled map, sprites, and sounds; the area module reads it and builds the world: the map, the entities and their behaviours, the camera, the music, the doors, the pickups. It also keeps what must outlive a level: saved flags and save slots.

**Kernel feature:** `area` (`area-scripts` for Lua scripts) · **Builder:** `GameEngine::new().areas(Areas::new("areas"))` · **Example:** [`platformer`](../../../crates/bones-kernel/examples/platformer/areas/hills/area.json), [`slots.rs`](../../../crates/bones-kernel/examples/slots.rs)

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

The platformer example's `hills` area is complete and short. Run it, then open [`hills/area.json`](../../../crates/bones-kernel/examples/platformer/areas/hills/area.json) beside it:

```sh
cargo run -p bones-kernel --example platformer --features area,game-input,devtools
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
use bones_messages::area::{LoadSlot, SaveSlot};

bus::publish(&SaveSlot {
    slot: 1,
    data: r#"{"coins": 12}"#,
});
bus::publish(&LoadSlot { slot: 1 });
```

<!-- /generated -->

`area/slots` lists the filled slots as JSON on the first frame and after each change, which is all a menu needs; `area/slot-loaded` hands back the position and your data after a load. The [slots example](../../../crates/bones-kernel/examples/slots.rs) is a two-slot menu in about a hundred lines.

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

| Field                           | Meaning                                                                                                                                     |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `api`                           | the area API version it is written for, `1`; another is refused                                                                             |
| `title`, `description`, `order` | what the area list shows, sorted by `order`                                                                                                 |
| `map`                           | `{tmx, tilesets: {name: {image, extrude: [tile, pad]}}}`: a Tiled map and an image per tileset                                              |
| `spawn`                         | where the player starts                                                                                                                     |
| `player`                        | a prefab spawned at `spawn` and followed, for a game with no player entity of its own                                                       |
| `gravity`                       | what characters fall under, in units per second squared, down the screen; `0`, the default, is top-down                                     |
| `camera`                        | `viewport`, `zoom`, `smoothing`, `look_ahead`, `bounds` `[left, top, right, bottom]` (the map when absent), `rect` `[x, y, w, h]` on screen |
| `views`                         | more viewports, each `{rect, zoom, follow}`: a split-screen half following a named entity, or a minimap                                     |
| `hearing`                       | how far sounds carry from the camera's centre; `0`, the default, plays them in full anywhere                                                |
| `sprites`                       | name → `{image, frames, fps, loop}`, a sheet animation `{sheet, animation, feet}`, or a pack entry `{pack, asset, animation}`               |
| `sounds`                        | name → sound file                                                                                                                           |
| `music`                         | `{sound, volume}`, looped while the area is loaded                                                                                          |
| `prefabs`                       | name → prefab (below)                                                                                                                       |
| `entities`                      | placements (below)                                                                                                                          |
| `triggers`                      | `{name, at, half, load, confine, once}`                                                                                                     |

### Prefab

| Field        | Meaning                                                                                               |
| ------------ | ----------------------------------------------------------------------------------------------------- |
| `extends`    | a prefab whose fields and components this one merges over                                             |
| `sprite`     | the sprite it shows; none is invisible                                                                |
| `draw`       | drawn size `[w, h]`; the sprite's frame size when absent                                              |
| `collider`   | half extents `[w, h]`; `[0, 0]` has no collider                                                       |
| `shape`      | `rect`, the default, or `triangle`, a slope characters walk over                                      |
| `body`       | `fixed`, the default, `dynamic`, `kinematic`, or `frictionless` ([body kinds](game-core.md#the-idea)) |
| `components` | named values; a behaviour's name attaches the behaviour                                               |
| `children`   | `[{prefab, offset}]`, spawned attached                                                                |
| `states`     | gameplay state → sprite                                                                               |
| `sounds`     | gameplay state → sound                                                                                |
| `actor`      | behaviours in the older [actor format](gameplay.md#the-actor-format)                                  |
| `interact`   | the player can interact with it                                                                       |
| `pickup`     | `{kind, amount, reach, once}`; `reach` defaults to `24`                                               |
| `drops`      | a prefab spawned where it is defeated                                                                 |
| `spawner`    | `{prefab, every, max, total}`                                                                         |
| `save`       | the components a save slot keeps for each placed entity of this prefab                                |

### Placement

| Field        | Meaning                                                  |
| ------------ | -------------------------------------------------------- |
| `prefab`     | what it is                                               |
| `at`         | where its centre stands                                  |
| `name`       | its name in the area API; `<prefab>-<index>` when absent |
| `components` | merged over the prefab's                                 |
| `collider`   | replaces the prefab's                                    |
| `actor`      | merged over the prefab's                                 |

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

Byte layouts are in the [wire format](../../../wit/wire-format.md).

<!-- /generated -->

A direct send to `area` answers the areas as a JSON list of `{name, title, description}`.

## Limits

- One area is loaded at a time; loading another replaces it.
- Paths cannot leave the area folder or the assets folder: absolute paths and `..` are refused.
- Flags and slots are saved through the persistence module, so they live wherever the application keeps its saved state.

## Go deeper

- Decisions: [ADR-058](../../developer-guide/adr/ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md) (areas as data), [ADR-062](../../developer-guide/adr/ADR-062-game-data-composes-into-prefabs-state-machines-and-tweens.md) (prefab composition), [ADR-064](../../developer-guide/adr/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md) (save slots).
- [The crate](../../../crates/bones-kernel/bones-module-game-engine/area/README.md) — working on the area module, and its sprite-sheet reader.
