# ADR-054: Installation is one optional module

Superseded by [ADR-068](../ADR-068-deployment-is-a-library.md).

Supersedes [ADR-036](ADR-036-desktop-registration-is-its-own-crate-and-opt-in-module.md) and [ADR-039](ADR-039-versioning-is-pure-the-launcher-launches-and-the-upgrade-module-owns-installation.md).

## Problem

Placing and updating an application and registering it with the desktop are parts of the same installed application lifecycle. Separate modules make an embedder compose two identities, two bus endpoints, and two feature choices for one application.

## Decision

- `bones-module-install` owns installation, release checks, staging, rollback, launcher refresh, desktop registration, and autostart. The kernel exposes it behind one `install` feature and `.install(config)` builder method.
- The application fixes its identity, release source, and optional desktop integration at composition. A guest chooses an action on `install/request` and receives a correlated `install/result`; it cannot choose a URL, executable, registration, or path.
- Downloading is an additional `install-download` feature. Without it, the module can place, register, inspect, roll back, and uninstall an application without a TLS stack.
- Plain registration and autostart functions remain callable before a kernel starts. The launcher and pure versioning library keep their existing responsibilities.
- The old `desktop/*` and `upgrader/*` topics and the separate `desktop` and `upgrade` kernel features are replaced by `install/*` and `install`.

## Rationale

One composition fixes the entire installed application's identity and exposes one lifecycle to guests. Keeping downloads optional avoids linking network dependencies for applications that only install and register locally. The launcher stays small enough to recover from a broken application build.

## Rejected alternatives

- Retaining two modules under a shared facade leaves two bus lifecycles and two installation identities.
- Putting registration in the launcher would make the permanent executable mutate desktop state and require platform-specific dependencies.
