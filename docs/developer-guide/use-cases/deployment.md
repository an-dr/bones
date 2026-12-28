# Use cases: installing and updating

A product on **bones** can install itself, start through a small launcher, and replace itself with a newer version ([ADR-086](../architecture/adr/ADR-086-applications-own-their-executables-and-their-deployment.md)). The same library serves programs that do not use the engine.

## Installing

### UC-DEPLOY-01: Install a product for one user

- **Actor**: product user.
- **Goal**: to use an application without administrator rights.
- **Flow**: run the product's installer or its install command.
- **Success**: the application is in the user's own folder and in the start menu, and starts from there.

### UC-DEPLOY-02: Register the product with the desktop

- **Actor**: application developer.
- **Goal**: an entry in the list of applications, a start with the session, or an entry in a folder's menu.
- **Flow**: describe them once and register them.
- **Success**: the desktop offers the application in those places, and unregistering takes them all away again.

### UC-DEPLOY-03: Remove a product

- **Actor**: product user.
- **Goal**: to get rid of the application.
- **Flow**: run the removal command the product offers, from outside the installed folder.
- **Success**: its versions and registrations are gone, and a folder that is not an installation of this product is refused.

## Keeping it current

### UC-DEPLOY-08: Check for an update

- **Actor**: application developer.
- **Goal**: to tell the user that a newer version exists, without installing anything.
- **Flow**: ask for a check, at the start or when the user presses a button.
- **Success**: the answer is the newer version, that there is none, or why the check failed; nothing was downloaded but the release's manifest.

### UC-DEPLOY-04: Update from inside the application

- **Actor**: product user.
- **Goal**: the newest version without visiting a website.
- **Flow**: accept the offered update.
- **Success**: the new version is downloaded, checked, and used at the next start. A damaged download is refused and changes nothing.

### UC-DEPLOY-05: Go back after a bad update

- **Actor**: product user.
- **Goal**: a working application when the new version is broken.
- **Flow**: start the launcher with `--previous`.
- **Success**: the version before starts, and the broken one is not removed by it.

### UC-DEPLOY-06: Publish an update

- **Actor**: product developer, CI.
- **Goal**: every installed copy to find a new version.
- **Flow**: publish a release with an archive for each platform and a manifest with their checksums.
- **Success**: an installed copy of an older version reports the new one when it checks.

## Without the engine

### UC-DEPLOY-07: Use installing and updating in another program

- **Actor**: application developer.
- **Goal**: the same behaviour in a program that does not use **bones**.
- **Flow**: add `bones-engine-lib-deployment` and call it.
- **Success**: the program installs, updates, and starts through a launcher as an application on **bones** does.

## Exclusions

- **Installing for all users of a machine.** It needs administrator rights, for the first installation and for every update after it. An application in the user's own folder can update itself without asking.
- **Updating extensions that were installed apart from the application.** They come from other authors and other sources. When an update changes the contract they were built for, the application refuses them until they are rebuilt.
