# ADR-077: Games hear named actions and move through a stack of states

With [ADR-072](ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md), [ADR-074](ADR-074-gameplay-behaviours-and-characters-are-configured-by-data.md), [ADR-075](ADR-075-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), and [ADR-076](ADR-076-game-screens-are-a-native-module-driven-by-data.md), supersedes [ADR-060](archived/ADR-060-game-engine-parts-for-input-effects-and-world-state.md) and [ADR-064](archived/ADR-064-game-engine-systems-saves-screens-states-and-inspection.md).

## Problem

A game that reads raw keys cannot let the player rebind them, and needs separate code for a gamepad and for a second player. A game that pauses by hand forgets one of the parts, and code scattered over guests cannot tell whether the game is in a menu.

## Decision

- **Input is bound to named actions.** Keys, buttons, and stick directions are bound in a JSON table; actions are buttons or two-way vectors, with hold, tap, and double-tap. The `game-input` part publishes when an action starts and stops. Code that plays the game hears actions, not keys.
- **Rebinding is a message.** One replaces the table, another binds the next input.
- **Each local player has a binding map,** fed by one device.
- **The game's flow is a stack of named states.** Entering, leaving, and changing are messages; a hook is a subscription, not registered code. An application may name the one sender allowed to change the stack.
- **A state declares what it pauses, as bits.** The stack pauses the world, effects, and sound itself, through the parts that own them ([ADR-072](ADR-072-the-game-engine-is-one-composition-of-parts-that-own-their-data.md)).

## Rationale

- Godot's InputMap and Unity's Input System bind devices to actions.
- Actions as messages keep the bus the one interface: a script, a test, or a replay presses an action as a key does.
- A stack as a module works the same for a native game, a guest, and a test.
- Pause bits of stacked states add up without any part knowing the states' names.

## Rejected alternatives

- **Actions inside screens or the player's code.** Rebinding would become a concern of the UI, and each game would keep its own key table.
- **States as registered Rust objects.** Guests and scripts could not take part, and tools could not see transitions.
- **Each game pausing its parts.** Every game forgets one.
