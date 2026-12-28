# Audio

Plays sound effects and music via `audio/*` commands, backed by `kira` ([ADR-079](../../../../../docs/developer-guide/architecture/adr/ADR-079-drawing-input-and-sound-belong-to-the-engine-not-to-the-game-parts.md)).

**Using it:** [Audio](../../../../../docs/user-guide/app/audio.md) in the user guide.

- Behaviour — the effect/music split, the volume convention, and why failures are silent: [docs/developer-guide/design/audio.md](../../../../../docs/developer-guide/design/audio.md).
- Message field layouts: [wit/docs/wire-format.md](../../../../bones-engine-messages/wit/docs/wire-format.md).

- **Buses.** `master`, `music`, `sfx`, and `voice`. `audio/set-bus` sets a bus's volume and mute; the module saves them through persistence, restores them at the next start, and announces each as `audio/bus`, which is all a settings screen needs ([settings example](../../../examples/settings.rs)).
- **Places.** `audio/play-at` plays a sound from a point in the world, fading to nothing at its range and panned to its side of the listener, which `audio/set-listener` moves; the game engine moves it with the camera.
- **Ducking.** The music drops while anything plays on the `voice` bus (`audio/play-on`), or for as long as `audio/duck` asks.
- **Pause.** `audio/pause` holds sound effects and voices where they are; music plays on.

Compiled in with the `audio` feature, registered only when the composition asks for it: not every deployment target has a working audio device. Implementation notes are in the source doc comments — the linear-amplitude to decibel conversion has its own module.
