# Audio design

This page describes the `audio` module, which plays effects, music, and voices on request. Using it is described in the [user guide](../../user-guide/app/audio.md).

Decision: [ADR-079](../architecture/adr/ADR-079-drawing-input-and-sound-belong-to-the-engine-not-to-the-game-parts.md).

## Purpose

Like drawing, sound is requested and never performed by the requester: no guest opens a device, decodes a file, or mixes. The module is not part of the game engine, because applications that are not games play sounds too. It wraps `kira`, which it could replace without changing a message.

## Behaviour

- **Effects** are decoded once, under an id the caller chooses, and played any number of times. A play runs to its end by itself.
- **Music** is one track that loops. Starting another replaces it.
- **Buses.** Effects, music, and voices each play on a bus below `master`. The module saves the volumes and publishes them, so a settings screen can follow them and every application keeps them across restarts.
- **Places.** A sound with a position is turned down and moved to a side once, when it starts. Where the world is heard from is a message, so the module does not depend on any camera.
- **Ducking.** Music becomes quieter while a voice plays.
- **Pausing** holds effects and voices; music goes on.
- **Volume** is linear amplitude: 0.0 is silent, 1.0 is unchanged. It is never decibels.

Playback runs on the audio library's own thread, so a slow frame does not interrupt a sound.

## Interfaces

Topics `audio/*` in the [wire format](../../../crates/bones-engine-messages/wit/docs/wire-format.md). The volumes are saved through [persistence](persistence.md) under the module's name.

## Failure cases

| What fails                                | What happens                                                                |
| ----------------------------------------- | --------------------------------------------------------------------------- |
| No output device when the kernel is built | `build` returns an error, so a composition for such a machine leaves it out |
| An unknown sound id                       | Nothing plays, and the log says so once                                     |
| A file that cannot be decoded             | It is not loaded, and the log says why; later plays do nothing              |

After a successful start nothing in this module stops the application: an application without a sound is better than one that stops.

## Limits

- One music track at a time, without layers or cross-fades.
- A sound already playing does not move with its source.
- Decoding happens when a sound is loaded, on the frame thread. Load before play begins.
