# ADR-064: Game engine systems: saves, screens, states, and inspection

Superseded by [ADR-072](../ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md), [ADR-074](../ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), [ADR-075](../ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), [ADR-076](../ADR-076-game-screens-are-a-native-module-driven-by-data.md), and [ADR-077](../ADR-077-games-hear-named-actions-and-move-through-a-stack-of-states.md).

Supersedes parts of [ADR-056](ADR-056-game-screens-are-a-native-module-driven-by-data.md), [ADR-058](ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), and [ADR-060](ADR-060-game-engine-parts-for-input-effects-and-world-state.md).

## Problem

Games on the engine still wrote the systems every game ends up with: two-way and per-player controls, split screens, volume settings, save slots, name entry and scrolling lists, localisation, a menu-and-pause flow, and ways to see why an enemy does what it does. Earlier decisions left several of these out explicitly.

## Decision

Each system belongs to the part that already owns its data, and every one is driven by typed messages.

- **Input** adds vector actions, hold, tap, and double-tap, and a binding map per local player fed by one device.
- **game-core** owns the camera: bounds, look-ahead, and further viewports. **audio** owns volume buses it persists, placed sounds, ducking, and pause.
- **area** owns save slots, because it already owns flags and knows what it placed. A slot holds the area, the followed entity's position, flags, the components a prefab lists in `save`, and data the owner supplies.
- **game-ui** gains a registry of widgets a game writes in Rust, text inputs, scroll containers, string tables per language, and screen transitions.
- **A new states part** keeps a stack of named states. Each state declares what it pauses as bits, the stack pauses those parts itself, and entering, leaving, and changing are messages. States are not registered as code: a hook is a subscription.
- **A new inspector part** answers what an entity carries and what drives it and draws an overlay. Behaviours describe themselves through `Behaviour::inspect`. The raw event trace stays in devtools.

## Rationale

- Owners of data are the only parts that can save, pause, or describe it without a second copy.
- A state stack as a module works the same for a native game, a guest, and a test, and a controller or a deny-list limits who may change it, as with areas.
- Pause as bits lets states stacked over each other add up without any part knowing the states' names.
- An inspector as an opt-in part costs a release build nothing and adds no power a composition root cannot withhold.

## Consequences

- A game's menu flow is calls on one stack; showing each state's screen stays its own work.
- New wire messages across `actions`, `audio`, `area`, `effects`, `game-ui`, `input`, `states`, `gameplay`, and `inspector`. All are additive.
- Text is still rasterised at the canvas's scale, an input has no cursor, and scrolling is vertical only.

## Rejected alternatives

- **A separate save module.** It would have to ask the area module for everything it saves.
- **Saving every component.** Most are configuration the area file already holds; saving them would freeze old tuning into every save.
- **States as registered Rust trait objects.** Guests and scripts could not take part, and tools could not see transitions.
- **Pause handled by each game.** Every game forgets one of the parts to pause.
