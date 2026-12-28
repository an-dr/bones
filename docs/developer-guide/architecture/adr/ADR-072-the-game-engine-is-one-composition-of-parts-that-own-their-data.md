# ADR-072: The game engine is one composition of parts that own their data

Supersedes [ADR-059](archived/ADR-059-the-game-engine-is-one-composed-module.md); with [ADR-074](ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), [ADR-075](ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), [ADR-076](ADR-076-game-screens-are-a-native-module-driven-by-data.md), and [ADR-077](ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md), supersedes [ADR-060](archived/ADR-060-game-engine-parts-for-input-effects-and-world-state.md) and [ADR-064](archived/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md).

## Problem

A game needs a simulation, behaviours, areas, screens, controls, effects, and a flow between menu and play. They only make sense together and depend on each other in one order. Registering them one by one invites a wrong order that fails at run time, and a system that pauses, saves, or describes a part from outside needs a second copy of that part's data.

## Decision

- **One composition.** `GameEngine` collects the parts an application picks, and the kernel's `.game_engine(...)` registers them in dependency order: the simulation, states, input actions, effects, behaviours, areas, the inspector, and screens. Screens come last, so they draw above the scene and are offered input first. The simulation is always present; every other part is a method.
- **Parts stay modules.** Each part has its own bus endpoint: `game-core`, `game-states`, `game-input`, `game-effects`, `game-behaviours`, `game-area`, `game-inspector`, and `game-ui`. Messages name the part that sent them, and an application may register a part alone with `.module(...)`.
- **Features select parts.** `game-core`, `game-states`, `game-input`, `game-effects`, `game-behaviours`, `game-area`, `game-inspector`, and `game-ui` turn on the matching parts, and every one includes the simulation. `game` turns on all of them and audio. `game-area-scripts` stays apart, because it brings the Lua host.
- **One name for each part.** Its endpoint, the prefix of its topics, its feature, and its message module are the same word and start with `game-`, so a reader knows from any of them that it belongs to the game engine. Named game events travel on `game/event`, which no part owns.
- **Public paths nest.** The types of the parts are in `bones_engine::game_engine::{core, states, input, effects, behaviours, area, inspector, ui}`, beside `GameEngine`. The crate root names no part.
- **A part owns its data, and with it its pause and its saving.** game-core owns entities, sprites (a sprite may play from a shared sheet), and the camera with its shake, bounds, look-ahead, and viewports. Effects owns fades and particles, drawn above the scene and below screens. The audio module, which is not a game part, owns volume buses, placed sounds, ducking, and its pause. No part saves, pauses, or describes another's data by copying it.
- **The inspector is an opt-in part.** It answers what an entity carries and what drives it, and draws an overlay; a behaviour describes itself. The raw event trace stays in devtools.

A new game system is a part here, not a module at the kernel's level, unless applications that are no games need it.

## Rationale

- Engines present their game layer as one engine with subsystems: Godot's servers, Unity's packages under one runtime, Bevy's `DefaultPlugins`. Grouping says what belongs together, and keeping each part a module keeps it replaceable.
- One endpoint per part keeps sender checks meaningful: the area part accepts states only from `game-behaviours`.
- Owners of data are the only parts that can save, pause, or describe it without a second copy that drifts.
- Nested paths show the grouping where a reader looks for it, in the API reference, and leave short names such as `ui` and `area` to the engine's own modules.
- An opt-in inspector costs a release build nothing and grants no power a composition root cannot withhold.

## Rejected alternatives

- **One module with one endpoint.** Every message would come from one sender, and the checks that rely on the sender would lose their meaning.
- **Folder grouping only.** Every application would still register and order the parts by hand.
- **Module paths at the crate root.** They kept old imports working, and hid eight game parts among unrelated modules.
- **Camera shake in the effects part.** Two parts would move one camera.
