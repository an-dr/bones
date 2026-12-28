# Area format

This page lists every field of `area.json`, the file that describes one [area](../game-engine/area.md) of a game. The tables are made from the types that read the file.

A type named in a table, such as Camera, has a table of its own below. For checks while you type, point your editor at the JSON Schema [`game-engine-area.schema.json`](../../../schemas/game-engine-area.schema.json); `Areas::check()` reports the same mistakes and also names that do not exist.

## The document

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

## Camera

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

## View

<!-- generated: schema schemas/game-engine-area.schema.json#View -->

| Field    | Type                                           | Meaning                                                            |
| -------- | ---------------------------------------------- | ------------------------------------------------------------------ |
| `follow` | string                                         | The placed entity it follows; the camera's own target when absent. |
| `rect`   | [integer, integer, integer, integer], required | `[x, y, width, height]` on screen.                                 |
| `zoom`   | number, default `1`                            | World magnification.                                               |

<!-- /generated -->

## Map

<!-- generated: schema schemas/game-engine-area.schema.json#Map -->

| Field      | Type             | Meaning                                              |
| ---------- | ---------------- | ---------------------------------------------------- |
| `tilesets` | name → Tileset   | Each tileset the map draws from, by its `.tmx` name. |
| `tmx`      | string, required | The `.tmx` file.                                     |

<!-- /generated -->

## Tileset

<!-- generated: schema schemas/game-engine-area.schema.json#Tileset -->

| Field     | Type               | Meaning                                                                                                                                     |
| --------- | ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `extrude` | [integer, integer] | `[tile, pad]`: pad every `tile`-sized cell with `pad` pixels of its own edge, for a `.tmx` tileset with margin `pad` and spacing `2 * pad`. |
| `image`   | string, required   | The tileset image.                                                                                                                          |

<!-- /generated -->

## Sprite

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

## Music

<!-- generated: schema schemas/game-engine-area.schema.json#Music -->

| Field    | Type                | Meaning               |
| -------- | ------------------- | --------------------- |
| `sound`  | string, required    | A name from `sounds`. |
| `volume` | number, default `1` | From `0` to `1`.      |

<!-- /generated -->

## Trigger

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

## Prefab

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

## Child

<!-- generated: schema schemas/game-engine-area.schema.json#Child -->

| Field    | Type                       | Meaning                             |
| -------- | -------------------------- | ----------------------------------- |
| `offset` | [number, number], required | World-space offset from its parent. |
| `prefab` | string, required           | Name of the child prefab.           |

<!-- /generated -->

## Pickup

<!-- generated: schema schemas/game-engine-area.schema.json#Pickup -->

| Field    | Type                     | Meaning                                                              |
| -------- | ------------------------ | -------------------------------------------------------------------- |
| `amount` | integer, default `1`     | Sent as `area/reward`'s amount.                                      |
| `kind`   | string, required         | Sent as `area/reward`'s kind, such as `coins`.                       |
| `once`   | boolean, default `false` | A placed pickup taken once stays taken: the saved flags remember it. |
| `reach`  | number, default `24`     | Distance from the pickup's centre that counts as touching it.        |

<!-- /generated -->

## Spawner

<!-- generated: schema schemas/game-engine-area.schema.json#Spawner -->

| Field    | Type                 | Meaning                                                   |
| -------- | -------------------- | --------------------------------------------------------- |
| `every`  | number, required     | Seconds between spawns.                                   |
| `max`    | integer, default `1` | Most spawned entities alive at once.                      |
| `prefab` | string, required     | What it spawns.                                           |
| `total`  | integer              | Spawns stop after this many in total; absent means never. |

<!-- /generated -->

## Shape

<!-- generated: schema schemas/game-engine-area.schema.json#Shape -->

| Value      | Meaning                                                       |
| ---------- | ------------------------------------------------------------- |
| `rect`     | The box itself.                                               |
| `triangle` | The isosceles triangle inscribed in the box, apex up: a hill. |

<!-- /generated -->

## Body

See [body kinds](../game-engine/game-core.md#the-idea).

<!-- generated: schema schemas/game-engine-area.schema.json#Body -->

| Value          | Meaning                                                   |
| -------------- | --------------------------------------------------------- |
| `fixed`        | Never moves; blocks others.                               |
| `dynamic`      | Pushed by others.                                         |
| `kinematic`    | Moves only as commanded; pushes others.                   |
| `frictionless` | Pushed by others, but stops as soon as nothing pushes it. |

<!-- /generated -->

## Placement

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
