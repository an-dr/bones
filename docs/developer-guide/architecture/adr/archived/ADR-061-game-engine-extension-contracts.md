# ADR-061: Game engine extension contracts

Superseded by [ADR-073](../ADR-073-entities-carry-named-components-and-names-in-data-select-registered-code.md).

Supersedes parts of [ADR-057](ADR-057-gameplay-behaviours-are-a-module-configured-by-data.md), [ADR-058](ADR-058-areas-are-data-with-optional-scripts-behind-a-versioned-api.md), and [ADR-060](ADR-060-game-engine-parts-for-input-effects-and-world-state.md).

## Problem

Games cannot add entity data or behavior without modifying the engine's closed configuration and implementation. They need a stable extension boundary that also remains inspectable by tools and guests.

## Decision

Game entities carry named JSON components. Native code may register a type for a component name, validating data when an area loads and caching a typed view. Game-core owns the values and publishes a direct-query service whose contract is shared independently of the game-core module. Area placements merge over prefab component values. Entity operations set and remove components; despawn and reset remove values.

Behaviors and effects are registered implementations identified by names in data. Generic named events carry game vocabulary while existing typed engine topics remain available. Ordered tick phases state when behavior observes and affects physics.

A script implements a behaviour or an effect by announcing its name on the bus; the module that runs it then calls the script's endpoint directly for each instance and applies the reply. The script host needs no knowledge of the engine's crates, a script's permissions cover the announcement, and a script that fails is quarantined like any other guest.

## Rationale

Named data lets content and extensions grow without changing the engine's wire union for every game concept. A shared service makes native queries inexpensive while retaining JSON at the guest boundary. A 500-actor microbenchmark found repeated deserialization substantially more expensive than reading cached typed values, though it does not measure a complete engine frame.

## Rejected alternatives

Fixed engine fields require engine changes for every game concept. Parsing JSON on every tick wastes work. Per-module private stores would duplicate entity data and allow them to disagree.
