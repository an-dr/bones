# Roadmap: game engine extensibility

The detailed plan behind one roadmap entry; remaining work only, deleted as phases land. It makes the game engine (ADR-059, ADR-060) open for extension: a game adds behaviours such as jumping or running, effects, components, events, widgets, and game states **without editing bones**. Built-in features are rewritten on the same extension points, as Bevy and Godot do with their own features.

This document is written so that someone with no context can carry it out. Each phase lists what to build, where, how to test it, and what proves it is done. The [roadmap](roadmap.md#an-extensible-game-engine) entry points here.

## Why

Every game feature added so far was added by editing bones. These are the points that are closed today:

| To add | You must edit today | Where |
| --- | --- | --- |
| a behaviour (jump, dash, run) | `ActorConfig` uses `deny_unknown_fields` and fixed fields, and `step`/`wanted_velocity` hard-code the priority | `bones-module-game-engine/gameplay/src/config.rs`, `actors.rs` |
| an effect (flash, trail) | a new `effects/*` topic and `EffectsState` | `bones-messages/src/effects.rs`, `effects/src/effects.rs` |
| an entity property or verb | `EntityOp`, a closed tagged union and a wire change | `bones-messages/src/game_core/entity_op.rs` |
| data on a prefab | `Prefab` uses `deny_unknown_fields` | `area/src/format.rs` |
| a gameplay event | a new typed topic per event | `bones-messages/src/area.rs`, `gameplay.rs` |
| a UI node type | the `Kind` enum | `ui/src/model.rs` |
| a game state (menu, play, pause) | each game hand-rolls it | for example Artificial Will's `src/session/menu_state.rs` |

The aim is that the next games need no bones change for a long time.

## What Godot and Bevy do

- **Godot**:
  - Everything is a node, extended by subclassing and attaching a script. **Signals** are named events, so the emitter never knows who listens.
  - Custom **Resources** are typed data any file can hold.
  - **AnimationTree** and state machines drive logic and animation from data.
  - **CharacterBody2D** has `move_and_slide`, floor detection, and gravity.
  - **Groups**, raycasts, and shape queries find things, and **Tweens** animate any property.
  - **GDExtension** registers native classes without recompiling the engine.
- **Bevy**:
  - A feature is a **component** (data) plus a **system** (logic), bundled as a **plugin**, so the engine is open by construction.
  - Typed **events**, **observers**, and component hooks react to changes.
  - **Schedules** and system sets (`PreUpdate`, `Update`, `PostUpdate`) give a defined order around physics.
  - **Reflection** loads user components from scene files by name.
  - **States** have enter and exit hooks.

The common rule, and this plan's: **built-in features use the same extension API a game uses.** Nothing is special.

## Principles

1. **Open by registration, closed to edits.** A new behaviour, effect, component, widget, or state is a registered implementation of a trait. It is never a new enum variant or a new field in a bones struct.
2. **Data names the extension.** Prefabs, actor configs, and documents refer to extensions by name with JSON parameters. Unknown names are an error at load, not silently ignored, so `Areas::check` still catches typos.
3. **Two ways in, one contract.** A native Rust implementation (registered on `GameEngine`) and a Lua implementation (registered by an area or game script) implement the same contract.
4. **Typed topics stay for the engine contract.** Generic, name-keyed messages carry the game's own vocabulary. Existing topics keep working.
5. **No regression.** Each phase keeps every existing test green and Artificial Will running unchanged, until the migration step of that phase.

## Order and dependencies

```mermaid
flowchart LR
    A1["A1 components"] --> A2["A2 behaviours"]
    A3["A3 events"] --> A2
    A5["A5 tick phases"] --> A2
    A4["A4 effects"]
    A2 --> B7["B7 state machines"]
    A1 --> B6["B6 prefab composition"]
    A2 --> C10["C10 character controller"]
    C9["C9 physics queries"] --> C10
    A1 --> D14["D14 save system"]
```

- **Phase A** (A1–A5) is the open/closed fix; do it first, as one ADR.
- **Phases B and C** follow, in any order.
- **Phase D** items are independent of each other and land when a game needs them.

One ADR per phase supersedes the parts of ADR-057, ADR-058, and ADR-060 it replaces. ADR-057–060 are integrated, so they get only a "Superseded by" line.

## Phase A: the extension points

### A1. Components by name

- **What:** game-core keeps a generic component store: entity id, then component name, then a JSON value.
  - New entity ops: `SetComponent { entity_id, name, json }` and `RemoveComponent { entity_id, name }`. They go into the tagged union once; the union then never grows for game data.
  - A direct query to `game-core` returns an entity's components, or the entities that have a component.
  - Area prefabs and placements gain `"components": { "<name>": <json> }`, sent as `SetComponent` at spawn, with placement values merged over prefab values (`format::merge`).
- **Native fast path:** a Rust plugin may register a typed component (`register_component::<Jump>("jump")`) so that it reads `&Jump` without parsing JSON each tick. The JSON stays the wire form.
- **Tests:**
  - set, get, and remove round-trip;
  - a prefab's components reach the store;
  - a placement override merges;
  - an unregistered component is stored and queryable;
  - a typed component that fails to parse is reported at load.
- **Done when:** a test area gives an entity `{"components": {"score": {"value": 3}}}` and a guest reads it back.

### A2. Behaviours as plugins

- **What:** a `Behaviour` trait in the gameplay part.

  ```rust
  pub trait Behaviour: Send {
      /// Parses its parameters from the component JSON; an error rejects the actor at load.
      fn configure(&mut self, params: &serde_json::Value) -> Result<(), String>;
      /// Called every tick in the phase it declares (A5).
      fn tick(&mut self, entity: EntityId, ctx: &mut BehaviourCtx, dt: f32);
      fn on_event(&mut self, entity: EntityId, event: &GameEvent, ctx: &mut BehaviourCtx) {}
      fn phase(&self) -> Phase { Phase::PrePhysics }
  }
  ```

- **`BehaviourCtx` gives:**
  - the entity's position and velocity, and setting velocity;
  - components of any entity (A1), and setting its own;
  - queries (C9);
  - targets;
  - emitting events (A3);
  - playing effects (A4) and sounds;
  - the active state of the entity's state machine (B7).
- **Registration:**
  - natively, `GameEngine::behaviour("jump", || Box::new(Jump::default()))`;
  - from Lua, `bones.behaviour("jump", { configure = …, tick = … })` in a game or area script, run by the Lua host through the same contract.
- **Data:** an actor is its components. Every component whose name is a registered behaviour gets an instance. Today's actor JSON keeps loading: `chase`, `melee`, `ranged`, `patrol`, and `flee` become built-in behaviours, and `health`, `rewards`, `hurt`, and `death` become a built-in `health` behaviour.
- **Arbitration:** today's priority (flee, then melee, then chase, then patrol) becomes explicit. Each movement behaviour proposes a velocity with a priority, and the highest priority wins each tick. B7 state machines can override this.
- **Migration:** rewrite `actors.rs` onto the trait. The existing `actors/tests.rs` must pass unchanged in meaning.
- **Done when:** Artificial Will adds a `dash` behaviour in its own repository, used by an enemy in `area.json`, with no bones edit.

### A3. Generic events (signals)

- **What:**
  - One topic, `game/event { name: str, entity: u32 (0 = none), data: rest JSON }`.
  - Subscription by exact name or by prefix pattern (`area.*`) through a helper on the behaviour context and in Lua (`bones.on_event("door.*", fn)`).
  - Built-ins also emit events: `area.entered`, `area.exited`, `area.picked`, `actor.defeated`, `actor.state`, and `timer.<name>` (B8). The typed topics stay for compatibility.
- **Tests:**
  - a behaviour's emitted event reaches a Lua listener and a native listener;
  - a prefix pattern matches;
  - the typed and generic forms of an area event both arrive.
- **Done when:** a trigger in an area opens a custom door behaviour by event alone.

### A4. Effects as plugins

- **What:**

  ```rust
  pub trait Effect: Send {
      fn start(&mut self, params: &serde_json::Value) -> Result<(), String>;
      /// `false` when finished.
      fn tick(&mut self, dt: f32) -> bool;
      fn draw(&self, out: &mut DrawList);
  }
  ```

  - `DrawList` holds world- or screen-space rectangles and sprites on a layer.
  - One topic, `effects/play { name, id, params }`, and `effects/stop { id }`.
  - `GameEngine::effect("flash", …)` registers one; Lua registers with `bones.effect`.
  - Fade and particles become built-in effects, and their topics stay as aliases. Camera shake moves to a camera effect through B8 tweens or stays a game-core op.
- **Done when:** the game adds a white `flash` effect on Will's damage with no bones edit.

### A5. Tick phases

- **What:** a defined order each tick: `Input → PrePhysics → Physics (game-core step) → PostPhysics → Presentation`.
  - Behaviours and effects declare their phase.
  - Native modules may subscribe to a phase signal instead of `core/tick`, so ordering relative to physics is declared, not left to bus timing.
- **Done when:** a test proves a pre-physics velocity set is used in the same tick's step, and a post-physics behaviour sees the settled position.

## Phase B: data that composes

### B6. Prefab composition

- `"extends": "<prefab>"` inherits and overrides fields and components.
- `"children": [{ "prefab": …, "offset": [x, y] }]` spawns attached entities, for example a weapon or shadow, that move with the parent through a game-core parent link (a new op or component).
- Placement overrides for any component.
- **Done when:** a "slime-king" extends "slime" with more health and a crown child, in data only.

### B7. Data-driven state machines

- **What:** a `state_machine` component.

  ```json
  {"initial": "idle",
   "states": {"idle": {"animation": "idle", "on": {"event:target.near": "walk"}},
              "attack": {"animation": "attack", "enter": [{"effect": "flash"}], "after": [0.8, "idle"]}}}
  ```

  - Transitions fire on events, on component conditions, or after a time.
  - Enter and exit actions: set animation (the prefab's `states` map), play a sound or effect, emit an event, enable or disable a behaviour.
- **Replaces:** gameplay's private `Mode` and the hard-coded `hurt`/`death` timing, which become the default machine of the `health` behaviour. Games may replace Will's hand-coded `PlayerState` with one.
- **Done when:** a new enemy with a telegraphed charge attack is written only in `area.json`.

### B8. Tweens and timers

- `tween { entity, property, to, duration, ease }` for position, scale, tint, alpha, camera zoom, and game-ui values.
- `timer { name, after, repeat }` emits `timer.<name>` events.
- Easing set: linear, quad, cubic, back, and elastic, in and out.
- **Done when:** a pickup bobs and fades in through data.

## Phase C: queries and movement

### C9. Physics queries and layers

- A direct query service on game-core, also on `BehaviourCtx` and Lua:
  - `raycast(from, to, mask)`;
  - `overlap_rect` and `overlap_circle`;
  - `entities_with(component)` and `entities_in_radius`.
- Collision **layers and masks** on spawn (a new `Spawn` field or a component), and **tile-map collision layers feeding pathfinding**: today only placed fixed bodies are obstacles (ADR-060).
- **Done when:** a ranged enemy shoots only with a clear line of sight, and slimes path around map walls.

### C10. Character controller

- **What:** a built-in `character` behaviour with move-and-slide on game-core's physics:
  - floor, wall, and ceiling contacts from collision normals;
  - gravity per world (top-down worlds have none);
  - slopes up to a maximum angle.
- **On top, as small built-ins** a game can copy and replace:
  - `run` (a speed multiplier while an action is held);
  - `jump` (impulse, variable height on release, jump buffer, coyote time);
  - `dash`.
- **Input:** driven by actions (`move` axis, `jump`, `run`) from the input part.
- **Done when:** a platformer example area where a player runs, jumps with coyote time, and lands on slopes, with no game code beyond the bindings.

## Phase D: systems games end up needing

Each item is independent. Each is done when the example named in it runs.

- **D11. Input:**
  - 2D axis actions (`move` from WASD, D-pad, or stick, normalised);
  - hold, tap, and double-tap modifiers;
  - per-player action maps for local co-op, with a device assigned per player.
  - Example: two pads move two players.
- **D12. Camera:**
  - several cameras, with a split screen or a minimap viewport;
  - confinement to map bounds or zones, look-ahead in the moving direction, and zoom tweens (B8).
  - Example: the camera stops at the map edge.
- **D13. Audio:**
  - buses (master, music, sfx, voice) with volume and mute, saved in settings;
  - positional sounds attenuated by distance from the camera, and music ducking under dialogue.
  - Example: a settings screen with three sliders.
- **D14. Save system:**
  - components marked `"save": true` and area flags are snapshot into numbered slots through persistence, and restored on load;
  - this generalises Artificial Will's `SaveRecord` and needs an `area/clear-flags` message (see its TECHDEBT).
  - Example: two save slots in a menu.
- **D15. UI:**
  - a widget registry (`GameEngine::widget("minimap", …)`) so a game adds a node type without editing `Kind`;
  - text input, scroll containers, a built-in string table with language switching, and simple enter and exit animations (B8).
  - Example: a name-entry screen and a scrolling quest log.
- **D16. Game state stack:**
  - push, pop, and replace states (menu, play, pause, cutscene) with enter and exit hooks;
  - pause propagation (game-core, gameplay, effects, audio);
  - this replaces each game's hand-rolled menu flow.
  - Example: Artificial Will's session rewritten on it, with fewer lines.
- **D17. Debug tooling:** over devtools,
  - an entity inspector (components, behaviours, state-machine state);
  - an event trace;
  - frame step and pause;
  - an on-screen overlay listing the entity under the cursor.
  - Example: inspecting a slime's state while it attacks.

## Testing strategy

- Unit tests per trait and registry, in each part's crate.
- Every new wire message gets conformance vectors and `wire-format.json` entries (`cargo xtask vectors`, `wire-format`, `ts-codec`, `plugin-docs`).
- An **extension test crate** in bones (`bones-module-game-engine/tests/extension`) registers a behaviour, effect, component, and widget from outside the engine crates, and proves they work. It is the OCP check that stays in CI.
- Artificial Will is the acceptance test for each phase: its features move onto the new extension points with its 69+ end-to-end tests green.

## Decisions to make before Phase A

- **JSON or typed components on the wire.** The proposal is JSON on the wire with an optional typed native view. Measure the cost with 500 actors before accepting it.
- **Lua behaviours per entity.** One Lua instance per behaviour type with entity ids passed in, rather than one per entity, to keep the memory cost low. Confirm with the Lua host's limits (ADR-051).
- **Where game-wide state lives.** Bevy has "resources" for this. A singleton entity with components (the proposal), or a separate store.
- **Arbitration.** Velocity proposals with a priority (proposal), or exclusive ownership by the active state-machine state.

## Handover notes

- **Build:** `CARGO_BUILD_JOBS=2` (the linker runs out of memory otherwise).
- **Gate:** `cargo xtask test` (it includes fmt, clippy, the plugin reference, and the conformance tests).
- **Formatting:** `cargo fmt --all` also reformats `vendor/pubsub-bus`; revert that with `git -C vendor/pubsub-bus checkout -- .`.
- **Where things are:** game-engine parts live under `crates/bones-kernel/bones-module-game-engine/`; each part has a README describing its format and topics.
- **Docs:** each phase updates its parts' READMEs, `docs/architecture/overview.md` and `structure.md`, the changelog, and its ADR, before or with the code.
- **Artificial Will** (`artificial-will-game-v2`, which embeds bones as `vendor/bones`) is the reference game. Its `docs/architecture.md` explains how it uses each part.
