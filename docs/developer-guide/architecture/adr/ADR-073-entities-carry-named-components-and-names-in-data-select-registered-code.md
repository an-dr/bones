# ADR-073: Entities carry named components, and names in data select registered code

Supersedes [ADR-061](archived/ADR-061-game-engine-extension-contracts.md).

## Problem

A game adds data and behaviour the engine does not know. With closed configuration types, each addition changes the engine, and data the engine cannot see is invisible to tools, saves, and guests.

## Decision

- **Entities carry named JSON components.** game-core owns the values. Area placements merge over a prefab's values, entity operations set and remove components, and despawn and reset remove them.
- **Native code registers types for names.** A registered type validates data when an area loads and gives a cached typed view of it.
- **Components and world queries are services.** Their contract is independent of the game-core module, so gameplay and area read them without naming it ([ADR-031](ADR-031-native-modules-reach-each-other-only-through-services.md)).
- **Behaviours and effects are registered implementations.** Data names them; registering a built-in's name replaces it.
- **Events are named and carry JSON.** A game's own vocabulary travels in generic named events, beside the engine's typed topics.
- **Ticks have ordered phases.** A behaviour states whether it acts before physics, after it, or late.
- **A script implements a behaviour or an effect over the bus.** It announces the name; the part that runs it calls the script's endpoint for each instance and applies the reply. The script host knows nothing of the engine's parts, a script's permissions cover the announcement, and a failing script is quarantined like any other guest.

## Rationale

- Named data lets content and extensions grow without a change to the wire format for each game concept.
- A shared service makes native queries cheap, while guests keep JSON. Reading cached typed values was much faster than parsing JSON again in a microbenchmark with 500 actors; a whole frame was not measured.

## Rejected alternatives

- **Fixed engine fields.** Every game concept would change the engine.
- **Parsing JSON on every tick.** The same work again for every actor and frame.
- **A private store in each module.** Two copies of an entity's data can disagree.
