# Audio

This page shows how to play sound effects and music, let the user set volumes, and place sounds in a world. It works in every application, with or without the game engine. You load a sound once under an id and play it by that id.

**Kernel feature:** `audio` · **Builder:** `.module(Audio::new())`, from `bones_engine::audio` · **Example:** [`settings.rs`](../../../crates/bones-engine/examples/settings.rs), [audio-demo](../../../examples/extensions/audio-demo/README.md)

## The idea

Like drawing, sound is something you *ask for*: your code never opens a device or decodes a file. Two kinds of sound behave differently because they are used differently:

- **Effects** — loaded once, played many times, each play fire-and-forget: a footstep, a hit.
- **Music** — one track at a time, looping; starting another replaces it.

Every sound plays on a **bus**: `sfx`, `music`, or `voice`, all under `master`. A user turns buses down separately, and the module remembers their volumes itself, so every application has persistent volume settings without writing that code.

Every volume is **linear amplitude**: `0.0` silent, `1.0` full. Not decibels.

Failures while it plays are quiet. An unknown id or a file that will not decode plays nothing and stops nothing: an application without a sound is diminished, one that stops is broken.

## Try it

The settings example is three sliders bound to the master, music, and sfx buses:

In a clone of the [**bones** repository](https://github.com/an-dr/bones):

```sh
cargo run -p bones-engine --example settings --features audio,game-ui,devtools
```

Move a slider, close the window, run it again: the volume is where you left it. Loading and playing an effect from code is two messages:

<!-- generated: snippet examples/guide/guest/src/audio.rs#play -->

```rust
use bones_engine_messages::audio::{LoadSound, PlaySound};

bus::publish(&LoadSound {
    id: 1,
    bytes: include_bytes!("hit.wav"),
});
bus::publish(&PlaySound { id: 1, volume: 0.8 });
```

<!-- /generated -->

## How to

### Play music

`PlayMusic { id, volume }` loops a loaded sound on the music bus; `StopMusic` ends it and `SetMusicVolume` changes it. An area's `music` field does this for you while the area is loaded ([area](../game-engine/area.md)).

### Build a volume screen

Set a bus with `audio/set-bus { volume, muted, bus }`. The module announces each bus as `audio/bus` at start and after every change, so a settings screen shows whatever is current by listening. That is the whole [settings example](../../../crates/bones-engine/examples/settings.rs).

### Place a sound in the world

`audio/play-at { id, volume, x, y, range }` plays a sound from a world position: quieter with distance from the listener, silent at `range`, and panned to its side. `audio/set-listener` says where the world is heard from; the game engine moves it with the camera, and an area's `hearing` sets how far its sounds carry.

### Duck the music under dialogue

Play lines on the voice bus with `audio/play-on { id, volume, bus: "voice" }`: the music drops while any voice plays. `audio/duck` lowers it for as long as you ask, for anything else.

### Pause sound

`audio/pause` holds effects and voices where they are; music plays on. In a game, the [state stack](../game-engine/states.md) sends it when a state pauses sound.

## Reference

<!-- generated: topics audio/ -->

| Topic                                  | Fields                            | What it does                                                                                      |
| -------------------------------------- | --------------------------------- | ------------------------------------------------------------------------------------------------- |
| `audio/pause`                          | `paused`                          | Holds or resumes sound effects and voices; music plays on.                                        |
| `audio/play-on`                        | `id`, `volume`, `bus`             | Plays a loaded sound once on a mixer bus.                                                         |
| `audio/play-at`                        | `id`, `volume`, `x`, `y`, `range` | Plays a loaded sound from a place in the world, quieter with distance and panned.                 |
| `audio/set-listener`                   | `x`, `y`                          | Where the world is heard from.                                                                    |
| `audio/set-bus`                        | `volume`, `muted`, `bus`          | Sets a mixer bus, remembered for the next start.                                                  |
| `audio/bus`                            | `volume`, `muted`, `bus`          | A mixer bus as it is: at start and after a change.                                                |
| `audio/duck`                           | `level`, `seconds`                | Lowers the music for a while.                                                                     |
| `audio/load-sound`                     | `id`, `bytes`                     | Decodes a WAV, MP3, OGG, or FLAC file and keeps it under an id.                                   |
| `audio/play-sound`, `audio/play-music` | `id`, `volume`                    | Plays a loaded sound once on the sfx bus (`play-sound`), or loops it as the music (`play-music`). |
| `audio/set-music-volume`               | `volume`                          | Changes the music's volume.                                                                       |
| `audio/stop-music`                     | none                              | Stops the music.                                                                                  |

Byte layouts are in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md).

<!-- /generated -->


## Limits

- One music track at a time.
- A placed sound is attenuated and panned once, when it starts; a sound already playing does not follow its source.
- Without an audio device the application does not start: `run` returns the error. Where that can happen, build the kernel again without `Audio` when it fails.

## Go deeper

- [Design: audio](../../developer-guide/design/audio.md) — the effect and music split, buses, amplitude, quiet failure.
- Decision: [ADR-079](../../developer-guide/architecture/adr/ADR-079-drawing-input-and-sound-belong-to-the-engine-not-to-the-game-parts.md).
- [The module](../../../crates/bones-engine/src/modules/audio/README.md) — working on audio.
