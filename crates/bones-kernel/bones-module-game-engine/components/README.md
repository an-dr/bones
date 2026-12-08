# bones-game-engine-components

Shared named component storage and its direct-query service. Game-core owns the service, and area loading validates registered types before loading.

The query service's collider snapshots mark as `solid` what a character cannot pass: map geometry and fixed bodies, which keep their declared shape.
