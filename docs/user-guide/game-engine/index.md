# The game engine

This page explains how the 2D game engine fits together and builds a first game with it. The engine is composed from parts: a simulation, input actions, behaviours, areas written as data, effects, game screens, a state stack, and an inspector. Most of a game is data, an `area.json` and a key table, and the rest is your code reacting to messages.

**Kernel features:** `game` (all parts below plus `audio`, without `game-area-scripts`) or one feature per part (table below) · **Builder:** `Kernel::game_engine(GameEngine::new()...)` · **Example:** [`platformer.rs`](../../../crates/bones-engine/examples/platformer.rs)

## The idea

The engine is not one big object. It is several [modules](../concepts.md#the-kernel-and-its-modules), each owning one kind of data and talking to the others over the bus:

```mermaid
flowchart TD
    input["game-input: keys become named actions"] --> behaviours["game-behaviours: behaviours decide"]
    area["game-area: area.json becomes entities"] --> behaviours
    area --> core["game-core: moves, collides, draws"]
    behaviours --> core
```

- **game-core** simulates entities: where they are, how they collide, what they look like, and where the camera points.
- **game-behaviours** decides what entities *do*: chase, jump, follow a state machine. Each such rule is a **behaviour**, attached to an entity by a **component** with its name.
- **area** reads a folder of data — a map, sprites, prefabs, placed entities — and builds the world from it.
- **game-input** turns keys, buttons, and sticks into named actions like `jump`, so nothing else reads raw keys.
- **game-effects**, **game-ui**, **game-states**, and **game-inspector** add fades and particles, menus and HUDs, a menu-and-pause flow, and a way to look inside a running game.

Your game is the code that gives this meaning: it listens to what happened (`game-area/picked`, `game-behaviours/defeated`, `game-input/pressed`) and decides what follows. It can be a native module, a WASM or Lua extension, or several of each.

### Components and behaviours

Every entity carries named JSON values called **components**. Some are read by the engine (`collision`, `health`, `tween`), some by behaviours, and any name you invent is yours:

```json
"components": {
  "character": {},
  "jump": {"speed": 360},
  "stamina": {"max": 100}
}
```

When a component's name is a registered **behaviour**, that behaviour runs for the entity, configured by the value. `character` and `jump` above are built in; `stamina` is just data your own code reads. Behaviours you write register the same way as the built-in ones, so you can add new ones or replace any of them ([behaviours](behaviours.md)).

### The frame

Each frame runs in ordered phases, and the bus delivers everything published in one phase before the next begins:

| Phase          | What happens                                                       |
| -------------- | ------------------------------------------------------------------ |
| `input`        | the keys become named actions; then behaviours that must act first |
| `pre-physics`  | most behaviours decide here, the default: they propose velocities  |
| `physics`      | game-core steps the world (this is when `core/tick` arrives)       |
| `post-physics` | behaviours that react to where things ended up                     |
| `presentation` | effects and tweens update what is drawn                            |

So a velocity proposed in `pre-physics` moves the entity in the same frame, and a behaviour in `post-physics` sees the result.

## Try it

The platformer example is a whole game with no game code: an area with gravity and a key table.

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo run -p bones-engine --example platformer --features game-area,game-input,devtools
```

Move with A and D, run with Shift, jump with Space, dash with J. Here is everything that makes it work.

**1. The key table** names actions and says what drives them. `move` is a two-way action; the others are buttons:

<!-- generated: snippet examples/guide/app/src/lib.rs#bindings -->

```rust
const BINDINGS: &str = r#"{
    "move": {
        "left": ["A", "Left", "pad:DPadLeft", "axis:LeftX:-"],
        "right": ["D", "Right", "pad:DPadRight", "axis:LeftX:+"]
    },
    "run": ["Left Shift", "pad:West"],
    "jump": ["Space", "pad:South"],
    "dash": ["J", "pad:East"]
}"#;
```

<!-- /generated -->

**2. The area** declares gravity, a player prefab built from behaviour components, and the level geometry (trimmed from [`hills/area.json`](../../../crates/bones-engine/examples/platformer/areas/hills/area.json)):

```json
{
  "api": 1,
  "title": "Hills",
  "spawn": [-250, 150],
  "gravity": 900,
  "player": "hero",
  "camera": {"viewport": [1280, 720], "zoom": 2.0, "smoothing": 8.0, "look_ahead": 60},
  "sprites": {"hero": {"image": "hero.png"}, "ground": {"image": "ground.png"}},
  "prefabs": {
    "hero": {
      "sprite": "hero", "collider": [6, 12], "body": "kinematic",
      "components": {"character": {}, "run": {}, "jump": {}, "dash": {}}
    },
    "ground": {"sprite": "ground", "collider": [400, 16], "draw": [800, 32]}
  },
  "entities": [{"prefab": "ground", "at": [0, 200]}]
}
```

**3. The composition** adds the parts and starts the area:

<!-- generated: snippet examples/guide/app/src/game_engine.rs#platformer -->

```rust
let areas = Areas::new("examples/platformer/areas").start("hills");
let engine = GameEngine::new()
    .actions(InputActions::new(BINDINGS)?)
    .areas(areas);
Kernel::new()
    .window("Platformer", 1280, 720)
    .game_engine(engine)
    .run()?;
```

<!-- /generated -->

What happens each frame: `game-input` publishes `move` and `jump` from the keys; the hero's `run` and `jump` behaviours hear them and propose velocities; the `character` behaviour moves the hero through the ground and hills under gravity; game-core draws everything and the camera follows the hero.

Change `"gravity": 900` to `0` and the same hero walks in four directions seen from above. That is the point of the design: the data decides what kind of game it is.

## How to

### Start your own game

This makes a game of two areas from an empty project: a door between them, an enemy that hunts the player, and a save slot.

1. Create the project. The kind `game` turns on the engine and starts from a square and a key table, which the steps below replace.

    ```sh
    bones-develop new mygame --kind game
    cd mygame
    cargo add serde_json -p mygame-app
    ```

2. Put a picture `hero.png` and a picture `slime.png` into a new folder `areas/one/`, and beside them `area.json`:

    ```json
    {
      "api": 1,
      "title": "One",
      "spawn": [100, 100],
      "player": "hero",
      "sprites": {"hero": {"image": "hero.png"}, "slime": {"image": "slime.png"}},
      "prefabs": {
        "hero": {
          "sprite": "hero", "collider": [6, 12], "body": "kinematic",
          "components": {"character": {}, "run": {}}
        },
        "slime": {
          "sprite": "slime", "collider": [10, 8], "body": "kinematic",
          "components": {
            "health": {"max": 2},
            "chase": {"speed": 50, "awareness": 160, "stop": 14},
            "melee": {"range": 20, "hit_range": 24, "duration": 0.6, "cooldown": 1.0}
          }
        }
      },
      "entities": [{"prefab": "slime", "at": [300, 100]}],
      "triggers": [{"name": "door", "at": [500, 100], "half": [16, 32], "load": "two"}]
    }
    ```

3. Copy the folder to `areas/two/`, change the title, and let its door load `one`. Entering an area always puts the player at that area's `spawn`, so keep the door away from it.

4. In `app/src/game.rs`, write the game's own logic in place of the square and its tests, a module that knows what no area can. It finds the player the area spawned, makes it a target, counts its health, and saves and loads when the player asks:

<!-- generated: snippet examples/guide/app/src/game_engine.rs#session -->

```rust
use bones_engine::bus::{Bus, Envelope, Handler, Module, ModuleContext, Registry};
use bones_engine::messages::game_area::{LoadSlot, Loaded, SaveSlot, SlotLoaded};
use bones_engine::messages::game_behaviours::{Damage, Target};
use bones_engine::messages::game_input::Pressed;
use bones_engine::messages::{DecodeMessage, EncodeMessage, Message};

#[derive(Default)]
struct Session {
    bus: Option<Bus>,
    registry: Option<Registry>,
    health: u32,
}

impl Session {
    fn publish<M: EncodeMessage + Message>(&self, message: &M) {
        if let Some(bus) = &self.bus {
            bus.publish_message("session", message);
        }
    }

    /// The player that the area spawned: the one entity with a `character`.
    fn player(&self) -> Option<u32> {
        let query = br#"{"component": "character"}"#;
        let reply = self.registry.as_ref()?.call("session", "game-core", query);
        let ids: Vec<u32> = serde_json::from_slice(&reply.ok()?).ok()?;
        ids.first().copied()
    }
}

impl Module for Session {
    fn name(&self) -> &str {
        "session"
    }

    fn init(&mut self, ctx: &mut ModuleContext) -> Result<(), String> {
        self.health = 5;
        self.bus = ctx.get_service::<Bus>().cloned();
        self.registry = ctx.get_service::<Registry>().cloned();
        for topic in [
            Loaded::TOPIC,
            Damage::TOPIC,
            Pressed::TOPIC,
            SlotLoaded::TOPIC,
        ] {
            ctx.subscribe(topic);
        }
        Ok(())
    }
}

impl Handler for Session {
    fn handle(&mut self, envelope: &Envelope) {
        let payload = &envelope.payload;
        match envelope.topic.as_str() {
            Loaded::TOPIC => {
                // Enemies go for targets. Each area has a new player entity.
                if let Some(entity_id) = self.player() {
                    self.publish(&Target { entity_id });
                }
            }
            Damage::TOPIC => {
                if let Ok(damage) = Damage::decode(payload) {
                    self.health = self.health.saturating_sub(damage.amount.into());
                }
            }
            Pressed::TOPIC => match Pressed::decode(payload).map(|pressed| pressed.action) {
                Ok("save") => self.publish(&SaveSlot {
                    slot: 1,
                    data: &self.health.to_string(), // what only your code knows
                }),
                Ok("load") => self.publish(&LoadSlot { slot: 1 }),
                _ => {}
            },
            SlotLoaded::TOPIC => {
                if let Ok(slot) = SlotLoaded::decode(payload) {
                    self.health = slot.data.parse().unwrap_or(5);
                }
            }
            _ => {}
        }
    }
}
```

<!-- /generated -->

5. In `app/src/app.rs`, compose both, with the key table from above as `bindings` and two more lines in it, `"save": ["F5"]` and `"load": ["F9"]`. Keep the generated calls you want, such as `.saves_dir(saves)`:

<!-- generated: snippet examples/guide/app/src/game_engine.rs#first-game -->

```rust
// Beside the executable when shipped, in the project while you work.
let shipped = std::env::current_exe()?.with_file_name("areas");
let areas = if shipped.is_dir() {
    shipped
} else {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../areas").into()
};
let engine = GameEngine::new()
    .actions(InputActions::new(bindings)?)
    .areas(Areas::new(areas).start("one").controller("session"));
let kernel = Kernel::new()
    .window("My game", 1280, 720)
    .game_engine(engine)
    .module(Session::default());
```

<!-- /generated -->

6. Run it with `bones-develop run`. F5 saves the area, the player's place, and the health; F9 brings them back, also after a restart. The [slots example](../../../crates/bones-engine/examples/slots.rs) does the same from a menu.

To ship it, copy `areas/` into `dist/` after `bones-develop build`. Everything beside the application is installed and updated with it.

### Choose the parts

`GameEngine::new()` is game-core alone. Each builder call adds a part, and the kernel registers them in the order they depend on each other:

<!-- generated: snippet examples/guide/app/src/game_engine.rs#parts -->

```rust
let engine = GameEngine::new()
    .states(States::new().controller("session")) // menu, play, pause
    .actions(InputActions::new(BINDINGS)?) // named input actions
    .effects() // fades and particles
    .areas(Areas::new("areas")) // areas, and behaviours with them
    .ui() // menus and HUDs
    .inspector(Inspector::new()); // look inside, in development
```

<!-- /generated -->

`.behaviours()` adds behaviours without areas, for a game that spawns its own entities.

### Write your game's own logic

Your game is usually a native module that subscribes to what it cares about and publishes what it decides. The [slots example](../../../crates/bones-engine/examples/slots.rs) is a complete one: it listens for `game-input/pressed`, shows a menu with game-ui, and saves with the area module. Register it next to the engine with `.module(...)`.

When a rule belongs to an entity rather than to the game — how a slime moves, when a door opens — write it as a [behaviour](behaviours.md#write-your-own-behaviour) instead, or as a [state machine](behaviours.md#state-machines) in data.

### Add your own entity data

Name a component and use it; no registration is needed. To have the engine check the value when an area loads and give native code a typed copy, register a Rust type for the name:

<!-- generated: snippet examples/guide/app/src/game_engine.rs#component -->

```rust
#[derive(serde::Deserialize)]
struct Stamina {
    max: f32,
}

let engine = GameEngine::new().register_component::<Stamina>("stamina")?;
```

<!-- /generated -->

A value that does not deserialize fails the area check with the component's name.

## Reference

| Part          | Kernel feature                   | Builder                               | Page                        |
| ------------- | -------------------------------- | ------------------------------------- | --------------------------- |
| simulation    | `game-core`                      | `GameEngine::new()`                   | [game-core](game-core.md)   |
| state stack   | `game-states`                    | `.states(States::new())`              | [states](states.md)         |
| input actions | `game-input`                     | `.actions(InputActions::new())`       | [input](input.md)           |
| effects       | `game-effects`                   | `.effects()`                          | [effects](effects.md)       |
| behaviours    | `game-behaviours`                | `.behaviours()`                       | [behaviours](behaviours.md) |
| areas         | `game-area`, `game-area-scripts` | `.areas(Areas::new())`                | [area](area.md)             |
| inspector     | `game-inspector`                 | `.inspector(Inspector::new())`        | [inspector](inspector.md)   |
| game screens  | `game-ui`                        | `.ui()`                               | [game-ui](game-ui.md)       |
| sound         | `audio`                          | `.module(Audio::new())` on the kernel | [audio](../app/audio.md)    |

They register in the order `game-core`, `game-states`, `game-input`, `game-effects`, `game-behaviours`, `game-area`, `game-inspector`, `game-ui`. Each keeps its own bus endpoint, and an application may register one alone with `.module(...)`.

| `GameEngine` call               | Does                                                                     |
| ------------------------------- | ------------------------------------------------------------------------ |
| `register_component::<T>(name)` | checks the component's values against `T` at load and keeps a typed copy |
| `behaviour(name, factory)`      | registers a behaviour, or replaces a built-in one                        |
| `effect(name, factory)`         | registers an effect                                                      |
| `widget(name, widget)`          | registers a game screen node type                                        |

## Limits

- 2D only, with box and triangle colliders.
- One area is loaded at a time.
- The engine has no networking.

## Go deeper

- [Game engine design](../../developer-guide/design/game-engine.md): which part owns what, the order inside a frame, and what happens when something fails.
- Decisions: [ADR-072](../../developer-guide/architecture/adr/ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md) (one composition of parts), [ADR-073](../../developer-guide/architecture/adr/ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md) (components, behaviours, phases), [ADR-074](../../developer-guide/architecture/adr/ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md) (gameplay and characters), [ADR-075](../../developer-guide/architecture/adr/ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md) (areas).
- [The module](../../../crates/bones-engine/src/modules/game_engine/README.md) — working on the engine itself.
