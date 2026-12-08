//! Typed `audio/*` commands shared by extensions and the audio module.

mod command;
mod load_sound;
mod play_music;
mod play_sound;
mod set_music_volume;
mod stop_music;

pub use command::Command;
pub use load_sound::LoadSound;
pub use play_music::PlayMusic;
pub use play_sound::PlaySound;
pub use set_music_volume::SetMusicVolume;
pub use stop_music::StopMusic;

wire_message!(
    /// Plays a loaded sound once on a mixer bus.
    PlayOn<'a>, "audio/play-on",
    {
        /// The loaded sound.
        id: u32,
        /// Linear amplitude, before the buses.
        volume: f32,
        /// `sfx`, `voice`, or `music`.
        bus: rest,
    }
);

wire_message!(
    /// Plays a loaded sound from a place in the world: quieter with its
    /// distance from the listener, silent at `range`, and panned to its side.
    PlayAt, "audio/play-at",
    {
        /// The loaded sound.
        id: u32,
        /// Linear amplitude right at the listener.
        volume: f32,
        /// World x.
        x: f32,
        /// World y.
        y: f32,
        /// Where it can no longer be heard, in world units.
        range: f32,
    }
);

wire_message!(
    /// Where the world is heard from, usually the middle of the camera.
    SetListener, "audio/set-listener",
    {
        /// World x.
        x: f32,
        /// World y.
        y: f32,
    }
);

wire_message!(
    /// Sets a mixer bus. The module remembers it for the next start.
    SetBus<'a>, "audio/set-bus",
    {
        /// Linear amplitude from 0 to 1.
        volume: f32,
        /// Silences the bus and keeps its volume.
        muted: bool,
        /// `master`, `music`, `sfx`, or `voice`.
        bus: rest,
    }
);

wire_message!(
    /// A mixer bus as it is: sent for each at start and after a change.
    Bus<'a>, "audio/bus",
    {
        /// Linear amplitude from 0 to 1.
        volume: f32,
        /// Whether it is silenced.
        muted: bool,
        /// The bus.
        bus: rest,
    }
);

wire_message!(
    /// Holds sound effects and voices where they are, or resumes them.
    /// Music plays on.
    Pause, "audio/pause",
    {
        /// Whether they are held.
        paused: bool,
    }
);

wire_message!(
    /// Lowers the music for a while, as under a line of dialogue.
    Duck, "audio/duck",
    {
        /// What is left of the music's volume, from 0 to 1.
        level: f32,
        /// For how long.
        seconds: f32,
    }
);

#[cfg(test)]
mod tests;
