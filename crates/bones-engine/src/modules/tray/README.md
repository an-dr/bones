# Tray

The application's tray icon, on SDL's own tray API ([ADR-052](../../../../../docs/developer-guide/architecture/adr/ADR-052-the-tray-is-an-optional-module-on-sdl.md)). Reached through `bones-engine`'s `tray` feature as `bones_engine::tray::Tray`.

**Using it:** [Tray icon](../../../../../docs/user-guide/app/tray.md) in the user guide.

## Working on it

- On Linux, SDL loads AppIndicator at run time to reach the StatusNotifierItem tray; where the desktop has no tray, the module logs one warning and does nothing.
- `close_to_tray` and `start_hidden` apply only once the icon exists, so a window is never hidden with no way back.
- The module shows the window through the `window-control` service and quits through `exit-request`; it owns neither.
- SDL's tray reports no click on the icon itself, so the menu is the only way in.

Run `cargo test -p bones-engine --features tray --lib tray`.
